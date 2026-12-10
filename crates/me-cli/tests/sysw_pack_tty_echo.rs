//! `me sysw pack` reading records from a TERMINAL leaves echo on (owner ruling
//! of 2026-12-09, FIX_stdio_contract D10: "A user must be able to see a seed
//! they type anywhere and everywhere."): a typed seed is shown, and no line
//! says typing is hidden. This reverses me#92's echo-off read.
//!
//! The technique is the one `terminal_destination.rs` uses: `script -qec CMD
//! /dev/null` (util-linux) runs CMD with a pty on fds 0, 1 and 2, and the pty's
//! line discipline echoes typed input into the combined output unless echo is
//! off. The typed input is fed through a pipe after a pause long enough for
//! `me` to have set its mode.

#![cfg(unix)]

use std::process::Command;

/// Marker typed as the record. Valid hex text record; distinctive so a
/// substring search of the pty output cannot hit anything `me` prints.
const TYPED: &str = "text:7365637265746d61726b6572";

/// Run `me sysw pack --no-passphrase --out FILE` under a pty, type `TYPED`
/// and Ctrl-D, then run `stty -a` in the same pty. Returns the combined pty
/// output.
fn typed_under_pty() -> String {
    let me = assert_cmd::cargo::cargo_bin("me");
    let me = me.display().to_string();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.bin").display().to_string();
    for p in [&me, &out] {
        assert!(
            !p.contains('\'') && !p.contains(' ') && !p.contains('"'),
            "path is interpolated into a shell command: {p}"
        );
    }
    let inner = format!("'{me}' sysw pack --no-passphrase --out '{out}'; echo RC=$?; stty -a");
    let cmd = format!(
        "(sleep 1; printf '{TYPED}\\n'; sleep 1; printf '\\004') | script -qec \"{inner}\" /dev/null"
    );
    let o = Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .output()
        .expect("`sh` runs; `script` (util-linux) is required, not optional");
    let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&o.stderr));
    s
}

/// RED on the base (me#92 hid the typed record); GREEN once the read leaves echo
/// on: the typed record is shown and nothing says typing is hidden.
#[test]
fn me_sysw_pack_tty_typed_record_is_echoed() {
    let out = typed_under_pty();
    assert!(
        out.contains("RC=0"),
        "pack of the typed record must succeed: {out}"
    );
    assert!(
        out.contains(TYPED),
        "the typed record must be shown on the terminal: {out}"
    );
    assert!(
        !out.contains("typing is hidden"),
        "no line may say typing is hidden: {out}"
    );
}

/// Echo is back on after `me` exits: `stty -a` run next in the same pty lists
/// `echo`, not `-echo`.
#[test]
fn me_sysw_pack_tty_echo_is_restored_after_the_read() {
    let out = typed_under_pty();
    let toks: Vec<&str> = out.split_whitespace().collect();
    assert!(
        toks.contains(&"echo") || toks.contains(&"echo;"),
        "echo is on after me exits (stty -a lists `echo`): {out}"
    );
    assert!(
        !toks.contains(&"-echo") && !toks.contains(&"-echo;"),
        "echo left off after me exits: {out}"
    );
}
