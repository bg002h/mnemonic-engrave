//! What `me` says when a secret got out or a shown passphrase is worth nothing:
//! a passphrase without a payload, a seed or a passphrase on the command line,
//! a reader that has gone, and a process that leaves no core dump. Test seeds
//! only. The recipe for the shell's history: `history_purge.rs`.

use assert_cmd::Command;
use std::path::Path;

const SEED12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const VOID: &str = "The passphrase above opens nothing: cross it out.";

struct Run {
    code: i32,
    stderr: String,
}

fn me(dir: &Path, args: &[&str], stdin: &str) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .current_dir(dir)
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap();
    Run {
        code: o.status.code().unwrap(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// The passphrase is shown before the payload is written. Where no payload
/// comes of it, that is said.
#[test]
fn a_shown_passphrase_that_opens_nothing_is_called_so() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("folder")).unwrap();
    let shown = |r: &Run| r.stderr.contains("passphrase — write this down");

    // Too long for a section.
    let long = format!("{SEED12}\ntext:{}", "41".repeat(16_400));
    let r = me(
        d.path(),
        &["sysw", "pack", "--no-now", "--out", "p.bin"],
        &long,
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(shown(&r), "{}", r.stderr);
    assert!(r.stderr.ends_with(&format!(" {VOID}\n")), "{}", r.stderr);

    // An --out that is a folder, for both containers.
    for args in [
        &["sysw", "pack", "--no-now", "--out", "folder"][..],
        &["sysw", "pack", "--no-now", "--region", "--out", "folder"],
        &["seal", "--seal-secret", "--out", "folder"],
    ] {
        let r = me(d.path(), args, SEED12);
        assert_eq!(r.code, 32, "{args:?}: {}", r.stderr);
        assert!(shown(&r), "{args:?}: {}", r.stderr);
        assert!(
            r.stderr
                .ends_with(&format!(". Nothing was written. {VOID}\n")),
            "{args:?}: {}",
            r.stderr
        );
    }

    // The control: without a passphrase nothing is said of one.
    let r = me(
        d.path(),
        &["sysw", "pack", "--no-passphrase", "--out", "folder"],
        "text:4141",
    );
    assert_eq!(r.code, 32, "{}", r.stderr);
    assert!(!r.stderr.contains("passphrase above"), "{}", r.stderr);
}

/// `--allow-argv-secret` lets the record in, and says where it is now.
#[test]
fn allow_argv_secret_says_that_the_seed_is_in_the_history() {
    let d = tempfile::tempdir().unwrap();
    let said = "me: WARNING -- a secret or a signed transaction was passed on the COMMAND LINE.\n    \
                /proc/<pid>/cmdline is world-readable without hidepid, `ps` shows it, and your\n    \
                shell has already written it to history. Treat it as EXPOSED.\n    \
                For real material use --in <file> or stdin instead.\n";
    let pack = [
        "sysw",
        "pack",
        "--allow-argv-secret",
        "--no-now",
        "--out",
        "p.bin",
    ];
    let mut args = pack.to_vec();
    args.push(SEED12);
    let r = me(d.path(), &args, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stderr.matches(said).count(), 1, "{}", r.stderr);
    assert!(!r.stderr.contains("abandon"), "{}", r.stderr);
    // The controls: nothing secret, and a secret by the private way.
    let mut args = pack.to_vec();
    args.push("text:4141");
    let r = me(d.path(), &args, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("COMMAND LINE"), "{}", r.stderr);
    let r = me(d.path(), &pack, SEED12);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("COMMAND LINE"), "{}", r.stderr);
}

/// There is no flag that takes a passphrase. The refusal does not point to the
/// flag that leaves the encryption out.
#[test]
fn a_typed_passphrase_is_refused_without_the_tip_to_drop_it() {
    let d = tempfile::tempdir().unwrap();
    for (args, own) in [
        (
            &["sysw", "pack", "--passphrase", "my own words", "text:4141"][..],
            true,
        ),
        (&["sysw", "pack", "--passphrase=my own words"], true),
        (&["sysw", "pack", "--password", "my own words"], true),
        (
            &["seal", "--passphrase", "my own words", "--out", "x.uf2"],
            false,
        ),
    ] {
        let r = me(d.path(), args, "");
        assert_eq!(r.code, 64, "{args:?}: {}", r.stderr);
        assert!(
            r.stderr.contains(
                "No flag takes a passphrase, and nothing was read or written. If you typed one \
                 on this command line, it is in your shell's history now: do not use it."
            ),
            "{args:?}: {}",
            r.stderr
        );
        assert!(
            !r.stderr.contains("--no-passphrase"),
            "{args:?}: {}",
            r.stderr
        );
        assert!(!r.stderr.contains("own words"), "{args:?}: {}", r.stderr);
        assert_eq!(
            r.stderr.contains("--passphrase-ask asks for your own"),
            own,
            "{args:?}: {}",
            r.stderr
        );
    }
    // Any other unknown flag keeps clap's words, without that one tip.
    let r = me(d.path(), &["sysw", "pack", "--no-passphras"], "");
    assert_eq!(r.code, 64, "{}", r.stderr);
    assert!(!r.stderr.contains("'--no-passphrase'"), "{}", r.stderr);
}

/// A payload for a reader that has gone reached nobody: exit 32, and the shown
/// passphrase is called void.
#[cfg(unix)]
#[test]
fn a_payload_for_a_reader_that_has_gone_is_no_success() {
    let me = assert_cmd::cargo::cargo_bin("me").display().to_string();
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("seed.txt"), SEED12).unwrap();
    for (args, void) in [
        ("sysw pack --in seed.txt", true),
        ("sysw pack --region --no-passphrase --in seed.txt", false),
        ("sysw wipe", false),
    ] {
        let script =
            format!("{{ sleep 0.4; '{me}' {args} 2>err; echo $? >rc; }} | true; sleep 0.8; cat rc");
        let o = std::process::Command::new("bash")
            .args(["-c", &script])
            .current_dir(d.path())
            .output()
            .unwrap();
        let err = std::fs::read_to_string(d.path().join("err")).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&o.stdout).trim(),
            "32",
            "{args}: {err}"
        );
        let want =
            "me: cannot write the output: the program that was to read it has closed the pipe, \
                    so no payload arrived";
        assert!(err.contains(want), "{args}: {err}");
        assert_eq!(err.contains(VOID), void, "{args}: {err}");
        assert!(!err.contains("re-print it"), "{args}: {err}");
    }
}

/// While `me` runs no other process of the same user reads its memory, and a
/// crash writes no core file.
#[cfg(target_os = "linux")]
#[test]
fn the_process_is_not_dumpable() {
    use std::os::unix::fs::MetadataExt;
    if std::fs::metadata("/proc/self").unwrap().uid() == 0 {
        eprintln!("skipping: root owns every process here");
        return;
    }
    let mut c = std::process::Command::new(assert_cmd::cargo::cargo_bin("me"))
        .args(["sysw", "pack", "--out", "/dev/null"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    // The files of a process that is not dumpable belong to root.
    let environ = format!("/proc/{}/environ", c.id());
    let mut owner = u32::MAX;
    for _ in 0..100 {
        owner = std::fs::metadata(&environ).unwrap().uid();
        if owner == 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    drop(c.stdin.take());
    c.wait().unwrap();
    assert_eq!(owner, 0, "a core dump of `me` can hold a seed");
}

/// A passphrase typed after any flag of that kind: the answer says that it is in the
/// history, and no line of it names `--no-passphrase`, the way to a payload in clear.
#[test]
fn a_passphrase_after_a_flag_that_does_not_exist_is_told_of_the_history() {
    for typed in [
        &["--pasphrase", "zqhunter2"][..],
        &["--pass-phrase", "zqhunter2"],
        &["--passphrases=zqhunter2"],
        &["--Passphrase", "zqhunter2"],
        &["--pwd=zqhunter2"],
        &["--passphrase-ask=zqhunter2"],
        &["--passphrase-exact=zqhunter2"],
        &["--no-passphrase=zqhunter2"],
    ] {
        let d = tempfile::tempdir().unwrap();
        let o = assert_cmd::Command::cargo_bin("me")
            .unwrap()
            .current_dir(d.path())
            .args(["sysw", "pack", "--out", "p.bin"])
            .args(typed)
            .write_stdin("text:48656c6c6f")
            .output()
            .unwrap();
        let e = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(64), "{typed:?}: {e}");
        assert!(e.contains("No flag takes a passphrase"), "{typed:?}: {e}");
        assert!(
            e.contains("YOUR SHELL MAY HAVE KEPT THIS COMMAND"),
            "{typed:?}: {e}"
        );
        assert!(!e.contains("--no-passphrase"), "{typed:?}: {e}");
        assert!(!e.contains("zqhunter2"), "{typed:?}: {e}");
        assert!(!d.path().join("p.bin").exists(), "{typed:?}");
    }
    // A flag that is near `--no-passphrase` only.
    let o = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-pasphrase"])
        .write_stdin("text:48656c6c6f")
        .output()
        .unwrap();
    let e = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(64), "{e}");
    assert!(!e.contains("--no-passphrase"), "{e}");
    assert!(
        e.contains("Usage: me sysw pack [OPTIONS] [RECORDS]...\n"),
        "{e}"
    );
}
