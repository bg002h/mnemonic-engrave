//! Process-level secret-exposure hardening.
//!
//! `set_non_dumpable()` calls `prctl(PR_SET_DUMPABLE, 0)` on Linux: a crash writes
//! no core file, no other process of the same user can attach to read the memory,
//! and `/proc/$PID/mem` and `environ` belong to root. On FreeBSD
//! `procctl(PROC_TRACE_CTL)` does the like. On every Unix the core limit is set to 0.
//! Windows is a documented no-op. The file follows mk-cli's and ms-cli's.
//!
//! It does NOT hide the command line: `/proc/$PID/cmdline` stays readable for every
//! user, so a secret there is refused by the argv guard, not covered by this. Swap is
//! not covered either. Best effort: a failure is ignored.

/// No core dump of this process, and no reading of its memory by another.
/// A documented no-op on Windows.
pub fn set_non_dumpable() {
    #[cfg(target_os = "linux")]
    unsafe {
        // SAFETY: prctl(PR_SET_DUMPABLE, 0) takes no pointers; always sound.
        let _ = libc::prctl(libc::PR_SET_DUMPABLE, 0);
    }

    // FreeBSD: procctl(PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE) disables
    // ptrace/ktrace/dtrace introspection and core dumping for this process.
    // Every Unix: setrlimit(RLIMIT_CORE, {0,0}), so no core file is written
    // whatever the system's own setting is.
    #[cfg(unix)]
    unsafe {
        // (i) FreeBSD trace-disable (best-effort; ignored on failure).
        #[cfg(target_os = "freebsd")]
        {
            // SAFETY: procctl with P_PID/id=0 (calling process) and a pointer
            // to a valid c_int `data`. The kernel reads sizeof(int) at `data`;
            // `ctl` outlives the call. No aliasing. Return value ignored.
            let mut ctl: libc::c_int = libc::PROC_TRACE_CTL_DISABLE;
            let _ = libc::procctl(
                libc::P_PID,
                0,
                libc::PROC_TRACE_CTL,
                &mut ctl as *mut libc::c_int as *mut libc::c_void,
            );
        }
        // (ii) The core limit.
        // SAFETY: setrlimit reads sizeof(rlimit) at the pointer; `lim` is a
        // fully-initialized stack value that outlives the call. The `0` field
        // literals coerce to whichever signedness `rlim_t` has on the target
        // (i64 on freebsdlike, u64 elsewhere).
        let lim = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        let _ = libc::setrlimit(libc::RLIMIT_CORE, &lim);
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    #[test]
    fn set_non_dumpable_clears_dumpable_flag() {
        super::set_non_dumpable();
        // SAFETY: PR_GET_DUMPABLE takes no pointers.
        let d = unsafe { libc::prctl(libc::PR_GET_DUMPABLE) };
        assert_eq!(d, 0, "PR_SET_DUMPABLE(0) should leave dumpable == 0");
    }

    #[cfg(unix)]
    #[test]
    fn set_non_dumpable_zeros_the_core_limit() {
        super::set_non_dumpable();
        // SAFETY: getrlimit writes sizeof(rlimit) into the zeroed stack value.
        let lim = unsafe {
            let mut lim = std::mem::zeroed::<libc::rlimit>();
            libc::getrlimit(libc::RLIMIT_CORE, &mut lim);
            lim
        };
        assert_eq!((lim.rlim_cur, lim.rlim_max), (0, 0));
    }
}
