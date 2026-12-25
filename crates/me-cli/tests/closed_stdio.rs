//! A closed stdout is a failed write, not success (exit-code survey §8,
//! 2026-11-26).
//!
//! std's runtime puts a read-write `/dev/null` on a closed fd 1 before `main`,
//! so the output vanished at exit 0. `me` detects that at startup and reports
//! the write the way it reports a read-only stdout (EBADF, exit 32: IO).
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MD1: &str = "md1pqqgqpsqw3qj3kpgceney";
const EBADF: &str = "me: cannot write the output: Bad file descriptor (os error 9)";

fn me() -> PathBuf {
    assert_cmd::cargo::cargo_bin("me")
}

struct Run {
    rc: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Run {
    fn err(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }
    fn dump(&self) -> String {
        format!("rc {:?}, stderr:\n{}", self.rc, self.err())
    }
}

/// Run `sh -c <script>` in `dir`, `$ME` the binary, stdin `/dev/null`.
fn sh(dir: &Path, script: &str) -> Run {
    let o = Command::new("sh")
        .arg("-c")
        .arg(script)
        .current_dir(dir)
        .env("ME", me())
        .env_remove("ME_PREVIEW_BIN")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    Run {
        rc: o.status.code(),
        stdout: o.stdout,
        stderr: o.stderr,
    }
}

/// The passphrase `me` makes is shown on stderr only. When that write fails, the
/// command fails: no exit 0 for a payload nobody can open.
#[cfg(target_os = "linux")]
#[test]
fn a_passphrase_that_cannot_be_shown_is_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let ms = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw\n";
    fs::write(dir.path().join("ms"), ms).unwrap();
    let pack = sh(
        dir.path(),
        "\"$ME\" sysw pack --in ms --out p.bin 2>/dev/full",
    );
    assert_eq!(pack.rc, Some(32), "{}", pack.dump());
    assert!(!dir.path().join("p.bin").exists());
    let seal = sh(
        dir.path(),
        "\"$ME\" seal --seal-secret --in ms --out p.uf2 2>/dev/full",
    );
    assert_eq!(seal.rc, Some(32), "{}", seal.dump());
}

/// The same when the payload goes to stdout: a full device, or no stdout at
/// all. What reached it may be part of a payload, so nothing is said of that.
#[cfg(target_os = "linux")]
#[test]
fn a_failed_stdout_write_says_the_shown_passphrase_opens_nothing() {
    let ms = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw\n";
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("ms"), ms).unwrap();
    fs::write(dir.path().join("m.txt"), format!("{MD1}\n")).unwrap();
    for redirect in [">/dev/full", ">&-"] {
        let r = sh(dir.path(), &format!("\"$ME\" sysw pack --in ms {redirect}"));
        assert_eq!(r.rc, Some(32), "{}", r.dump());
        assert!(r.err().contains("write this down"), "{}", r.dump());
        let last = r.err().lines().last().unwrap().to_string();
        assert!(last.starts_with("me: cannot write the output: "), "{last}");
        assert!(
            last.ends_with("). The passphrase above opens nothing: cross it out."),
            "{last}"
        );
        // THE CONTROL: no passphrase was shown, so none is spoken of.
        let r = sh(
            dir.path(),
            &format!("\"$ME\" sysw pack --in m.txt --no-passphrase {redirect}"),
        );
        assert_eq!(r.rc, Some(32), "{}", r.dump());
        assert!(r.err().ends_with(")\n"), "{}", r.dump());
    }
}

/// The passphrase is shown before the write, so a write that fails leaves the
/// holder with words for no payload, perhaps beside an older payload that has
/// its own. The last line says so.
#[cfg(target_os = "linux")]
#[test]
fn a_failed_write_says_the_shown_passphrase_opens_nothing() {
    let ms = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw\n";
    for verb in ["sysw pack", "seal --seal-secret"] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("ms"), ms).unwrap();
        let r = sh(
            dir.path(),
            &format!("\"$ME\" {verb} --in ms --out no/such/p"),
        );
        assert_eq!(r.rc, Some(32), "{}", r.dump());
        assert!(r.err().contains("write this down"), "{}", r.dump());
        assert!(
            r.err().ends_with(
                ". Nothing was written. The passphrase above opens nothing: cross it out.\n"
            ),
            "{}",
            r.dump()
        );
        // THE CONTROL: no passphrase was shown, so none is spoken of.
        fs::write(dir.path().join("m.txt"), format!("{MD1}\n")).unwrap();
        let r = sh(
            dir.path(),
            "\"$ME\" sysw pack --in m.txt --no-passphrase --out no/such/p",
        );
        assert!(
            r.err().ends_with(". Nothing was written.\n"),
            "{}",
            r.dump()
        );
    }
}

/// Row me-passphrase-closed-stderr. A passphrase `me` made and cannot show (a
/// closed, read-only or full stderr) is a failed write: exit 32, no payload, and
/// no part of one, in a file or on stdout.
#[cfg(target_os = "linux")]
#[test]
fn me_passphrase_closed_stderr_writes_no_payload() {
    let ms = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw\n";
    for redirect in ["2>&-", "2</dev/null", "2>/dev/full"] {
        for verb in [
            "sysw pack --in ms --out p.bin",
            "sysw pack --in ms",
            "seal --seal-secret --in ms --out p.uf2",
        ] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join("ms"), ms).unwrap();
            let r = sh(dir.path(), &format!("exec \"$ME\" {verb} {redirect}"));
            assert_eq!(r.rc, Some(32), "{verb} {redirect}: {}", r.dump());
            assert!(r.stdout.is_empty(), "{verb} {redirect}: {:?}", r.stdout);
            assert_eq!(names(dir.path()), ["ms"], "{verb} {redirect}");
        }
    }
    // THE CONTROL: no passphrase is made, so a closed stderr costs nothing.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("m.txt"), format!("{MD1}\n")).unwrap();
    let r = sh(
        dir.path(),
        "exec \"$ME\" sysw pack --in m.txt --no-passphrase --out p.bin 2>&-",
    );
    assert_eq!(r.rc, Some(0), "{}", r.dump());
    assert!(dir.path().join("p.bin").exists());
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("m.txt"), format!("{MD1}\n")).unwrap();
    dir
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn closed_stdout_hex_exits_32() {
    let d = fixture();
    let r = sh(d.path(), "exec \"$ME\" --in m.txt --hex >&-");
    assert_eq!(r.rc, Some(32), "{}", r.dump());
    assert_eq!(r.err(), format!("{EBADF}\n"), "{}", r.dump());
}

#[test]
fn closed_stdout_help_and_version_exit_32() {
    let d = fixture();
    for flag in ["--help", "--version", "bundle --help"] {
        let r = sh(d.path(), &format!("exec \"$ME\" {flag} >&-"));
        assert_eq!(r.rc, Some(32), "{flag}: {}", r.dump());
        assert_eq!(r.err(), format!("{EBADF}\n"), "{flag}: {}", r.dump());
    }
}

#[test]
fn closed_stdout_with_out_file_succeeds_and_nothing_goes_astray() {
    let d = fixture();
    let want = sh(d.path(), "exec \"$ME\" --in m.txt --out ref.ndef");
    assert_eq!(want.rc, Some(0), "{}", want.dump());
    let r = sh(d.path(), "exec \"$ME\" --in m.txt --out o.ndef >&-");
    assert_eq!(r.rc, Some(0), "{}", r.dump());
    let a = fs::read(d.path().join("o.ndef")).unwrap();
    let b = fs::read(d.path().join("ref.ndef")).unwrap();
    assert_eq!(a, b, "the --out file holds exactly the output");
    assert_eq!(names(d.path()), ["m.txt", "o.ndef", "ref.ndef"]);
}

#[test]
fn closed_stdout_out_dev_stdout_fails() {
    let d = fixture();
    let r = sh(d.path(), "exec \"$ME\" --in m.txt --out /dev/stdout >&-");
    // IO (32) with the EBADF line, not merely non-zero (review M6).
    assert_eq!(r.rc, Some(32), "{}", r.dump());
    assert!(
        r.err().contains(
            "me: cannot write the output: the --out file: Bad file descriptor (os error 9)"
        ),
        "{}",
        r.dump()
    );
    assert!(!r.err().contains("panicked"), "{}", r.dump());
}

#[test]
fn closed_stdin_and_stderr_do_not_panic() {
    let d = fixture();
    // Closed stdin: nothing to read is empty input, INVALID (2).
    let r = sh(d.path(), "exec \"$ME\" --hex <&-");
    assert_eq!(r.rc, Some(2), "{}", r.dump());
    // Closed stderr: the conversion still succeeds on stdout.
    let r = sh(d.path(), "exec \"$ME\" --in m.txt --hex 2>&-");
    assert_eq!(r.rc, Some(0), "{}", r.dump());
    assert!(!r.stdout.is_empty());
}

#[test]
fn stdout_to_dev_null_still_succeeds() {
    // A shell's `>/dev/null` (O_WRONLY) is a real destination, not a closed fd.
    let d = fixture();
    let r = sh(d.path(), "exec \"$ME\" --in m.txt --hex >/dev/null");
    assert_eq!(r.rc, Some(0), "{}", r.dump());
    assert!(r.stderr.is_empty(), "{}", r.dump());
}

#[test]
fn broken_diagnostic_pipe_preserves_status_and_stdout() {
    let run = |stderr: Stdio| {
        Command::new(me())
            .arg("--hex")
            .stdin(Stdio::null())
            .stderr(stderr)
            .output()
            .unwrap()
    };
    let normal = run(Stdio::piped());
    assert_eq!(normal.status.code(), Some(2));
    assert!(!normal.stderr.is_empty());
    let (reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
    drop(reader);
    let broken = run(std::os::fd::OwnedFd::from(writer).into());
    assert_eq!(broken.status, normal.status);
    assert_eq!(broken.stdout, normal.stdout);
}
