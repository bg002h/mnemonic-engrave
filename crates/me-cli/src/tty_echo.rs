//! Echo off for a secret read from a terminal (secret `me-sysw-pack-tty-echo`).
//!
//! Ported from `ms-cli`'s `passphrase_input::EchoOff` / `echo_off_or_warn`
//! (mnemonic-secret): the saved mode is restored on drop (including an error
//! return) AND, while the guard is live, by a handler for
//! SIGINT/SIGTERM/SIGHUP/SIGQUIT that restores the mode, resets the signal to
//! its default and re-raises it, so Ctrl-C mid-read exits with the conventional
//! signal status and a working terminal. A signal the process inherited as
//! IGNORED stays ignored. `ECHONL` keeps Enter visible so the cursor moves on
//! without showing the record.

/// The line printed, before the read, when a terminal's echo cannot be turned
/// off (the same text `ms` prints). The read goes on with the echo on.
pub(crate) const ECHO_SHOWN_WARNING: &str =
    "warning: the terminal's echo cannot be turned off here: what you type will be shown as it is typed";

pub(crate) struct EchoOff {
    #[cfg(unix)]
    fd: libc::c_int,
    #[cfg(unix)]
    saved: Option<libc::termios>,
    #[cfg(unix)]
    old_actions: Option<[libc::sigaction; 4]>,
}

#[cfg(unix)]
mod echo_signal {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    /// The mode to restore from the handler. Written BEFORE `ACTIVE` is set
    /// and read only while it is set.
    static mut SAVED: std::mem::MaybeUninit<libc::termios> = std::mem::MaybeUninit::uninit();
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    /// The fd whose mode to restore from the handler; written with SAVED.
    static FD: AtomicI32 = AtomicI32::new(0);
    pub(super) const SIGNALS: [libc::c_int; 4] =
        [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

    /// Async-signal-safe: tcsetattr, signal and raise only.
    extern "C" fn restore_and_reraise(sig: libc::c_int) {
        if ACTIVE.swap(false, Ordering::SeqCst) {
            // SAFETY: SAVED was fully written before ACTIVE was set.
            unsafe {
                libc::tcsetattr(
                    FD.load(Ordering::SeqCst),
                    libc::TCSANOW,
                    (*std::ptr::addr_of!(SAVED)).as_ptr(),
                );
            }
        }
        // SAFETY: default disposition, then deliver the same signal again.
        unsafe {
            libc::signal(sig, libc::SIG_DFL);
            libc::raise(sig);
        }
    }

    /// Install the handlers; returns the previous actions.
    ///
    /// # Safety
    /// Single-threaded use around one read at a time.
    pub(super) unsafe fn arm(fd: libc::c_int, saved: &libc::termios) -> [libc::sigaction; 4] {
        (*std::ptr::addr_of_mut!(SAVED)).write(*saved);
        FD.store(fd, Ordering::SeqCst);
        ACTIVE.store(true, Ordering::SeqCst);
        let mut old: [libc::sigaction; 4] = std::mem::zeroed();
        for (i, s) in SIGNALS.iter().enumerate() {
            libc::sigaction(*s, std::ptr::null(), &mut old[i]);
            if old[i].sa_sigaction == libc::SIG_IGN {
                continue;
            }
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = restore_and_reraise as extern "C" fn(libc::c_int) as usize;
            libc::sigemptyset(&mut sa.sa_mask);
            libc::sigaction(*s, &sa, std::ptr::null_mut());
        }
        old
    }

    /// Put the previous actions back.
    ///
    /// # Safety
    /// `old` is what [`arm`] returned.
    pub(super) unsafe fn disarm(old: &[libc::sigaction; 4]) {
        ACTIVE.store(false, Ordering::SeqCst);
        for (i, s) in SIGNALS.iter().enumerate() {
            libc::sigaction(*s, &old[i], std::ptr::null_mut());
        }
    }
}

impl EchoOff {
    /// `(guard, echo_disabled)` on terminal `fd`, which must stay open for the
    /// guard's life.
    pub(crate) fn new_on(fd: i32) -> (Self, bool) {
        #[cfg(not(unix))]
        let _ = fd;
        #[cfg(unix)]
        {
            // SAFETY: tcgetattr/tcsetattr on `fd` with a zeroed, then
            // kernel-filled, termios; the handlers are armed before echo goes
            // off, so no window exists with echo off and no handler.
            unsafe {
                let mut t: libc::termios = std::mem::zeroed();
                if libc::tcgetattr(fd, &mut t) == 0 {
                    let saved = t;
                    let old = echo_signal::arm(fd, &saved);
                    t.c_lflag &= !libc::ECHO;
                    t.c_lflag |= libc::ECHONL;
                    if libc::tcsetattr(fd, libc::TCSANOW, &t) == 0 {
                        return (
                            Self {
                                fd,
                                saved: Some(saved),
                                old_actions: Some(old),
                            },
                            true,
                        );
                    }
                    echo_signal::disarm(&old);
                }
            }
            (
                Self {
                    fd,
                    saved: None,
                    old_actions: None,
                },
                false,
            )
        }
        #[cfg(not(unix))]
        {
            (Self {}, false)
        }
    }
}

impl Drop for EchoOff {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            if let Some(t) = self.saved.take() {
                // SAFETY: restores the attributes read in `new_on`. Restore
                // FIRST, then disarm: a signal in between restores again.
                unsafe {
                    libc::tcsetattr(self.fd, libc::TCSANOW, &t);
                }
            }
            if let Some(old) = self.old_actions.take() {
                // SAFETY: `old` came from `arm`.
                unsafe { echo_signal::disarm(&old) };
            }
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A pipe is not a terminal, so tcgetattr fails on it: echo cannot be
    /// disabled and the guard reports it.
    #[test]
    fn echo_off_on_a_pipe_reports_not_disabled() {
        let mut fds = [0i32; 2];
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
        let (g, off) = EchoOff::new_on(fds[0]);
        drop(g);
        unsafe {
            libc::close(fds[0]);
            libc::close(fds[1]);
        }
        assert!(!off);
    }
}
