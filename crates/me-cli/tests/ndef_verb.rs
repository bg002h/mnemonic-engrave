//! GUI tabs spec §3.2 / §6 (mnemonic-gui `design/SPEC_gui_mr_mt_me_tabs.md`,
//! Brian 2026-12-02 ruling C): `me ndef` is the converter's verb, and bare `me`
//! stays its alias. Every converter flag must mean the same on both spellings,
//! so each test runs the SAME arguments through `me …` and `me ndef …` in two
//! fresh directories and compares exit code, stdout, stderr and written files.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const MD1: &str = "md1pesneqsqyq802gggqpsq95zdx5fvqz4qs54vgsgsf4nc6u4s946ka89vmlgdhsmq";
const MS1: &str = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw";

const ME: &str = env!("CARGO_BIN_EXE_me");

fn run_in(dir: &Path, args: &[&str], stdin: &[u8]) -> Output {
    use std::io::Write;
    let mut child = Command::new(ME)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn me");
    let mut si = child.stdin.take().unwrap();
    let _ = si.write_all(stdin);
    drop(si);
    child.wait_with_output().expect("wait me")
}

/// Run `args` as bare `me` and as `me ndef` + `args`, in two fresh directories
/// that both hold `in.txt` (the input string) and an empty `out.ndef`-free
/// workspace, and assert the two agree on everything observable.
/// `ndef`'s stderr with each "at position N" read as N - 1.
fn one_position_back(s: &str) -> String {
    const AT: &str = "at position ";
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(AT) {
        out.push_str(&rest[..i + AT.len()]);
        rest = &rest[i + AT.len()..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let n: usize = rest[..end].parse().expect("a position number");
        out.push_str(&(n - 1).to_string());
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn assert_agree(args: &[&str], stdin: &[u8]) -> Output {
    let bare_dir = tempfile::tempdir().unwrap();
    let ndef_dir = tempfile::tempdir().unwrap();
    for d in [bare_dir.path(), ndef_dir.path()] {
        fs::write(d.join("in.txt"), format!("{MD1}\n")).unwrap();
        fs::write(d.join("ms1.txt"), format!("{MS1}\n")).unwrap();
    }
    let bare = run_in(bare_dir.path(), args, stdin);
    let mut with_verb: Vec<&str> = vec!["ndef"];
    with_verb.extend_from_slice(args);
    let ndef = run_in(ndef_dir.path(), &with_verb, stdin);
    assert_eq!(bare.status.code(), ndef.status.code(), "exit: me {args:?}");
    assert_eq!(bare.stdout, ndef.stdout, "stdout: me {args:?}");
    // MBG-W7: a parse error names the argument's place in the argv the user
    // typed, so under `ndef` it is one further on; nothing else differs.
    assert_eq!(
        String::from_utf8_lossy(&bare.stderr),
        one_position_back(&String::from_utf8_lossy(&ndef.stderr)),
        "stderr: me {args:?}"
    );
    let a = fs::read(bare_dir.path().join("out.ndef")).ok();
    let b = fs::read(ndef_dir.path().join("out.ndef")).ok();
    assert_eq!(a, b, "file out.ndef: me {args:?}");
    if args.contains(&"--out") && bare.status.code() == Some(0) {
        assert!(
            a.is_some_and(|v| !v.is_empty()),
            "out.ndef written: me {args:?}"
        );
    }
    bare
}

#[test]
fn me_ndef_hex_agrees_with_bare_me() {
    let o = assert_agree(&["--hex"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
    assert!(!o.stdout.is_empty());
}

#[test]
fn me_ndef_base64_agrees_with_bare_me() {
    let o = assert_agree(&["--base64"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn me_ndef_stdout_agrees_with_bare_me() {
    // Raw bytes on a pipe: the world-readable check does not fire on a pipe.
    let o = assert_agree(&["--stdout"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
    assert!(!o.stdout.is_empty());
}

#[test]
fn me_ndef_out_agrees_with_bare_me() {
    let o = assert_agree(&["--out", "out.ndef"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn me_ndef_in_agrees_with_bare_me() {
    let o = assert_agree(&["--in", "in.txt", "--hex"], b"");
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn me_ndef_echo_agrees_with_bare_me() {
    let o = assert_agree(&["--hex", "--echo"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stderr).contains("validated md1"));
}

#[test]
fn me_ndef_allow_world_readable_agrees_with_bare_me() {
    let o = assert_agree(&["--hex", "--allow-world-readable"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn me_ndef_no_output_mode_agrees_with_bare_me() {
    let o = assert_agree(&[], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(64));
}

#[test]
fn me_ndef_flag_conflicts_agree_with_bare_me() {
    for args in [
        &["--hex", "--base64"][..],
        &["--hex", "--out", "out.ndef"],
        &["--stdout", "--hex"],
        &["--base64", "--out", "out.ndef"],
        &["--stdout", "--out", "out.ndef"],
    ] {
        let o = assert_agree(args, MD1.as_bytes());
        assert_eq!(o.status.code(), Some(64), "{args:?}");
    }
}

#[test]
fn me_ndef_refuses_ms1_like_bare_me() {
    let o = assert_agree(&["--in", "ms1.txt", "--hex"], b"");
    assert_ne!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stderr).contains("refusing to emit ms1"));
}

#[test]
fn me_ndef_empty_input_agrees_with_bare_me() {
    let o = assert_agree(&["--hex"], b"");
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn me_ndef_missing_in_file_agrees_with_bare_me() {
    assert_agree(&["--in", "no-such-file.txt", "--hex"], b"");
}

#[test]
fn me_ndef_unknown_flag_agrees_with_bare_me() {
    let o = assert_agree(&["--nosuchflag"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(64));
}

#[test]
fn me_ndef_root_options_before_the_verb_are_honoured() {
    // `me --hex ndef` and `me --in f ndef --hex` mean what `me --hex` and
    // `me --in f --hex` mean: the verb is a spelling, not a new scope.
    let d1 = tempfile::tempdir().unwrap();
    let d2 = tempfile::tempdir().unwrap();
    for d in [d1.path(), d2.path()] {
        fs::write(d.join("in.txt"), format!("{MD1}\n")).unwrap();
    }
    let a = run_in(d1.path(), &["--hex"], MD1.as_bytes());
    let b = run_in(d2.path(), &["--hex", "ndef"], MD1.as_bytes());
    assert_eq!(a.status.code(), Some(0));
    assert_eq!(a.stdout, b.stdout);
    let a = run_in(d1.path(), &["--in", "in.txt", "--hex"], b"");
    let b = run_in(d2.path(), &["--in", "in.txt", "ndef", "--hex"], b"");
    assert_eq!(a.status.code(), Some(0));
    assert_eq!(a.stdout, b.stdout);
}

/// The long flags a help page lists under `Options:` (not `--help`/`--version`).
fn option_flags(help: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut in_opts = false;
    for line in help.lines() {
        if line.starts_with("Options:") {
            in_opts = true;
            continue;
        }
        if in_opts && !line.starts_with(' ') && !line.is_empty() {
            in_opts = false;
        }
        if in_opts {
            let t = line.trim_start();
            if t.starts_with('-') {
                for tok in t.split_whitespace() {
                    let tok = tok.trim_end_matches(',');
                    if let Some(l) = tok.strip_prefix("--") {
                        if l != "help" && l != "version" {
                            v.push(l.to_string());
                        }
                        break;
                    }
                }
            }
        }
    }
    v.sort();
    v
}

#[test]
fn me_ndef_declares_exactly_the_converter_flags() {
    let d = tempfile::tempdir().unwrap();
    let root = run_in(d.path(), &["--help"], b"");
    let ndef = run_in(d.path(), &["ndef", "--help"], b"");
    assert_eq!(ndef.status.code(), Some(0));
    let root_flags = option_flags(&String::from_utf8(root.stdout).unwrap());
    let ndef_flags = option_flags(&String::from_utf8(ndef.stdout).unwrap());
    assert_eq!(
        root_flags,
        [
            "allow-world-readable",
            "base64",
            "echo",
            "hex",
            "in",
            "out",
            "stdout"
        ]
    );
    assert_eq!(root_flags, ndef_flags);
}

#[test]
fn me_help_lists_ndef_as_a_verb() {
    let d = tempfile::tempdir().unwrap();
    let o = run_in(d.path(), &["--help"], b"");
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(
        text.lines().any(|l| l.trim_start().starts_with("ndef ")),
        "{text}"
    );
}

#[test]
fn me_ndef_on_argv_secret_is_refused_before_the_parser() {
    // The pre-parser guard names `me ndef`, never the secret.
    let d = tempfile::tempdir().unwrap();
    let o = run_in(d.path(), &["ndef", MS1], b"");
    assert_eq!(o.status.code(), Some(8));
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(!err.contains(MS1), "{err}");
    assert!(err.contains(r"\bme[[:space:]\\]\+ndef\b"), "{err}");
}

#[test]
fn me_ndef_never_reads_a_following_word_as_another_verb() {
    // `me ndef bundle` is not `me bundle`: the verb takes options only.
    let d = tempfile::tempdir().unwrap();
    for word in ["bundle", "seal", "hash", "help", "sysw", "gui-schema"] {
        let o = run_in(d.path(), &["ndef", word], MD1.as_bytes());
        assert_eq!(o.status.code(), Some(64), "me ndef {word}");
        assert!(o.stdout.is_empty(), "me ndef {word}");
    }
}

#[test]
fn me_ndef_help_is_the_verbs_own_page() {
    let d = tempfile::tempdir().unwrap();
    let o = run_in(d.path(), &["ndef", "--help"], b"");
    assert_eq!(o.status.code(), Some(0));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("Usage: me ndef"), "{text}");
}

#[test]
fn me_ndef_end_of_options_agrees_with_bare_me() {
    let o = assert_agree(&["--hex", "--"], MD1.as_bytes());
    assert_eq!(o.status.code(), Some(0));
    assert_agree(&["--"], MD1.as_bytes());
}
