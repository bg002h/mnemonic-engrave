//! Row for `me-text-remedy-xxd-wrap`.
#![cfg(unix)]

use std::process::{Command, Output};

fn pack(record: &str) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("record.txt");
    std::fs::write(&path, record).unwrap();
    assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase", "--no-now", "--in"])
        .arg(&path)
        .output()
        .unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Run a command `me` printed, on 300 bytes of text, and pack what it gives.
fn assert_remedy_packs(command: &str) {
    let text = "x".repeat(300);
    assert!(command.contains("your text here") || command.contains("correct horse"));
    let command = command
        .replace("your text here", &text)
        .replace("correct horse battery staple", &text);
    let hex = Command::new("sh").arg("-c").arg(&command).output().unwrap();
    assert!(hex.status.success(), "{command}");
    let body = String::from_utf8(hex.stdout).unwrap();
    let out = pack(&format!("text:{body}"));
    assert_eq!(out.status.code(), Some(0), "{command}\n{}", stderr(&out));
}

#[test]
fn me_text_remedy_xxd_wrap_every_printed_command_packs_300_bytes() {
    let mut commands = Vec::new();
    for bad in ["text:hello world", "text:ff"] {
        let err = stderr(&pack(bad));
        let line = err
            .lines()
            .find(|l| l.trim_start().starts_with("printf"))
            .unwrap_or_else(|| panic!("no command in\n{err}"));
        commands.push(line.trim().to_string());
    }
    let help = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8(help.stdout).unwrap();
    let after = help.split("To encode one: `").nth(1).expect("help command");
    commands.push(after.split('`').next().unwrap().to_string());
    for c in &commands {
        assert_remedy_packs(c);
    }
}
