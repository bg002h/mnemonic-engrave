//! `me` refuses a secret on argv and prints how to take it out of the shell history. No printed
//! step rewrites the main history: a person takes the line out in an editor. So the test takes the line
//! for bash and zsh from the binary's own refusal and runs it in a real interactive shell, with a
//! stand-in named `nano` in place of the person, and a control that shows that the secret had
//! reached the history. The library's tests hold the text, and run the line for fish.
#![cfg(unix)]

use mnemonic_engrave::io::remedy;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// The repo's own ms1 fixture, as `tests/cli.rs` uses it.
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// Deletes the lines with the command and writes the file in place, as nano does.
const NANO: &str = "#!/bin/sh\n[ -f \"$1\" ] || exit 0\nsed '/me sysw pack/d' \"$1\" > \"$HOME/edit\" && cat \"$HOME/edit\" > \"$1\" && rm \"$HOME/edit\"\n";

/// One terminal: an interactive shell with a HOME of its own reads `lines` and exits. Returns the
/// history file.
fn terminal(shell: &str, home: &Path, lines: &[&str]) -> String {
    let history = home.join("histfile");
    let bin = home.join("bin");
    if !bin.exists() {
        std::fs::create_dir(&bin).unwrap();
        std::fs::write(bin.join("nano"), NANO).unwrap();
        std::fs::set_permissions(bin.join("nano"), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let programs: [String; 2] = [format!("/bin/{shell}"), format!("/usr/bin/{shell}")];
    let program = programs
        .iter()
        .find(|p| Path::new(p).exists())
        .unwrap_or_else(|| panic!("{shell} is required: the printed line is run in it"));
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("HOME", home)
        .env("ZDOTDIR", home)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("TERM", "dumb")
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if shell == "bash" {
        command
            .args(["--norc", "--noprofile", "-i"])
            .env("HISTFILE", &history);
    } else {
        std::fs::write(
            home.join(".zshrc"),
            format!(
                "HISTFILE='{}'\nHISTSIZE=1000\nSAVEHIST=1000\n",
                history.display()
            ),
        )
        .unwrap();
        command.args(["-d", "-i"]);
    }
    let mut child = command.spawn().unwrap();
    let input = format!("{}\nexit\n", lines.join("\n"));
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap();
    String::from_utf8_lossy(&std::fs::read(&history).unwrap_or_default()).into_owned()
}

#[test]
fn the_refusal_prints_the_librarys_block_and_its_line_takes_the_entry_out() {
    let out = Command::new(assert_cmd::cargo::cargo_bin("me"))
        .args(["sysw", "pack", MS1])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    let block = remedy::history_purge_block("me sysw pack");
    assert_eq!(err.matches("If your zsh history file").count(), 1);
    assert!(
        err.contains(&block),
        "expected to find:\n{block}\nin:\n{err}"
    );
    let line = err
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("bash or zsh:  "))
        .expect("a line for bash and zsh");

    let secret = format!("me sysw pack {MS1}");
    for shell in ["bash", "zsh"] {
        let home = tempfile::tempdir().unwrap();
        let control = terminal(shell, home.path(), &["echo keep-one", &secret]);
        assert!(control.contains(MS1), "{shell} CONTROL:\n{control}");
        terminal(shell, home.path(), &[line]);
        let after = terminal(shell, home.path(), &["true"]);
        assert!(!after.contains(MS1), "{shell}:\n{after}");
        assert!(after.contains("keep-one"), "{shell}:\n{after}");
    }
}
