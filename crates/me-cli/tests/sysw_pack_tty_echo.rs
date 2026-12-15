//! `me sysw pack` reading records from a TERMINAL leaves echo on (owner ruling
//! of 2026-12-09, FIX_stdio_contract D10: "A user must be able to see a seed
//! they type anywhere and everywhere."): a typed seed is shown, and no line
//! says typing is hidden. This reverses me#92's echo-off read.
//!
//! The technique is the one `terminal_destination.rs` uses: `script -qec CMD
//! /dev/null` (util-linux) runs CMD with a pty on fds 0, 1 and 2, and the pty's
//! line discipline echoes typed input into the combined output unless echo is
//! off. Feed the pty only after seeing the actual input prompt.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// Marker typed as the record. Valid hex text record; distinctive so a
/// substring search of the pty output cannot hit anything `me` prints.
const TYPED: &str = "text:7365637265746d61726b6572";

/// The shell traps INT so it can inspect the same pty after the child
/// receives Ctrl-C. An external command inherits the default disposition.
fn typed_under_pty(interrupt: bool) -> String {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.bin");
    let inner = r#"
        trap ':' INT
        before=$(stty -g) || exit 1
        "$ME" sysw pack --no-passphrase --out "$OUT"
        rc=$?
        echo "RC=$rc"
        stty -a
        [ "$before" = "$(stty -g)" ] && echo MODE_UNCHANGED
    "#;
    let mut child = Command::new("script")
        .args(["-qec", inner, "/dev/null"])
        .env("SHELL", "/bin/sh")
        .env("ME", assert_cmd::cargo::cargo_bin("me"))
        .env("OUT", &out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("script (util-linux) is required");
    let mut input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut transcript = String::new();
        for line in BufReader::new(output).lines() {
            let line = line.unwrap();
            if line.contains("me: reading the records, one per line, from stdin") {
                if interrupt {
                    input.write_all(b"\x03").unwrap();
                } else {
                    write!(input, "{TYPED}\n\x04").unwrap();
                }
            }
            transcript.push_str(&line);
            transcript.push('\n');
        }
        let _ = tx.send(transcript);
    });
    let result = rx.recv_timeout(Duration::from_secs(15));
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().unwrap();
    let transcript = result.expect("timed out waiting for the pack prompt or exit");
    assert!(status.success(), "{transcript}");
    assert!(transcript.contains("MODE_UNCHANGED"), "{transcript}");
    assert_eq!(out.exists(), !interrupt, "{transcript}");
    transcript
}

#[test]
fn me_sysw_pack_ctrl_c_preserves_terminal_and_writes_nothing() {
    let out = typed_under_pty(true);
    assert!(out.contains("RC=130"), "{out}");
}

/// RED on the base (me#92 hid the typed record); GREEN once the read leaves echo
/// on: the typed record is shown and nothing says typing is hidden.
#[test]
fn me_sysw_pack_tty_typed_record_is_echoed() {
    let out = typed_under_pty(false);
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
    let out = typed_under_pty(false);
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
