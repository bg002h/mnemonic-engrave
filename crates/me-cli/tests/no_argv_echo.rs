//! **`me` never prints back the text of an argument it could not use**
//! (architect-me-clap-echo-1208; secret row me-argv-guard-phrase-residue-2).
//!
//! The pre-parser guard (`argv_secret_guard`, MBG-W1..W6) refuses the secrets
//! it can classify. Four rulings each closed one more shape and each found the
//! next (two or more words off the list, words cut below four letters, words
//! glued with no mark): whatever the guard does not classify reached clap,
//! which printed it back in its error, or a reader, which printed it as a path.
//! These rows close the CLASS at its source instead: a parse error names an
//! argument by its position and the flag by its declared name (MBG-W7), and a
//! file `me` cannot read or write is named by its flag (MBG-W8, MBG-W9 for the
//! `--fill` and `--expect` values).
//!
//! Out of these rows by ruling (Q1): a file `me` has just written is named as
//! typed (`wrote … to <FILE>`, `re-print it with: me sysw show <FILE>`), so the
//! printed follow-up commands run as printed.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MD1: &str = "md1pqqgqpsqw3qj3kpgceney";

fn me() -> PathBuf {
    assert_cmd::cargo::cargo_bin("me")
}

struct Run {
    rc: Option<i32>,
    text: String,
    stderr: String,
}

fn run_in(dir: &Path, args: &[String]) -> Run {
    let o = Command::new(me())
        .args(args)
        .current_dir(dir)
        .env_remove("ME_PREVIEW_BIN")
        .stdin(Stdio::null())
        .output()
        .expect("me should run");
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    Run {
        rc: o.status.code(),
        text: format!("{}{stderr}", String::from_utf8_lossy(&o.stdout)),
        stderr,
    }
}

/// Whether `text` holds `t`, or (for 12 or more characters) any 12 characters
/// of it in a row, ignoring case.
fn echoes(text: &str, t: &str) -> bool {
    let text = text.to_lowercase();
    let t: Vec<char> = t.to_lowercase().chars().collect();
    if t.len() < 12 {
        return text.contains(&t.iter().collect::<String>());
    }
    t.windows(12)
        .any(|w| text.contains(&w.iter().collect::<String>()))
}

/// Every argv slot a rejected argument can sit in, with `{T}` the argument.
/// Each one fails: clap rejects it, a reader cannot open it, a writer cannot
/// create it, or a value check refuses it.
const SLOTS: &[&str] = &[
    "{T}",
    "--{T}",
    "--{T}={T}",
    "help {T}",
    "--echo={T}",
    "--stdout {T}",
    "--in {T} --stdout",
    "--in={T} --hex",
    "--in good.txt --out nodir/{T}",
    "ndef {T}",
    "ndef --in {T} --stdout",
    "bundle {T}",
    "bundle --{T}",
    "bundle --in {T}",
    "bundle --in good.txt --manifest nodir/{T}",
    "bundle --png={T}",
    "sysw {T}",
    "sysw help {T}",
    "sysw pack --{T}",
    "sysw pack --no-passphrase --in {T} --out p.bin",
    "sysw pack --no-passphrase --in good.txt --out nodir/{T}",
    "sysw pack --no-passphrase --in good.txt --out p.bin --expect {T}",
    "sysw pack --no-passphrase --in good.txt --out p.bin --as {T}",
    "sysw pack --no-passphrase --in good.txt --out p.bin --iterations {T}",
    "sysw pack --passphrase-words {T} --in good.txt --out p.bin",
    "sysw pack --no-passphrase --region={T} --in good.txt --out p.bin",
    "sysw wipe {T}",
    "sysw wipe --fill {T} --out w.bin",
    "sysw wipe --out nodir/{T}",
    "sysw show {T}",
    "sysw show good.txt {T}",
    "seal --in {T} --out s.uf2",
    "seal --iterations {T} --out s.uf2",
    "seal --out nodir/{T} md1pqqgqpsqw3qj3kpgceney",
    "seal --{T}",
    "hash --{T}",
    "gui-schema {T}",
];

/// Run every slot with `t`; return the rows that echoed it, or that exited 0
/// or wrote a file (each slot fails, and fails closed).
fn bad_rows(t: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for slot in SLOTS {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("good.txt"), format!("{MD1}\n")).unwrap();
        let args: Vec<String> = slot.split(' ').map(|w| w.replace("{T}", t)).collect();
        let r = run_in(dir.path(), &args);
        let wrote: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n != "good.txt")
            .collect();
        if echoes(&r.text, t) || r.rc == Some(0) || !wrote.is_empty() {
            bad.push(format!(
                "me {slot} with T = {t:?}: rc {:?}, echoed {}, wrote {wrote:?}: {}",
                r.rc,
                echoes(&r.text, t),
                r.stderr.lines().next().unwrap_or("")
            ));
        }
    }
    bad
}

/// The forms me-argv-guard-phrase-residue-2 found still echoed after the four
/// residue patches (architect-me-phrase-residue-1208, residue-forms.log): two
/// words off the list, glued words in two cases, words cut below four letters,
/// and hyphen-joined words with two off.
fn residue_forms() -> [&'static str; 5] {
    [
        "abnadon abandon abandon abandon abandon abandn abandon abandon abandon abandon abandon about",
        "abandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabout",
        "AbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbout",
        "aba aba aba aba aba aba aba aba aba aba aba abo",
        "abandon-abandon-abandon-abandon-abandon-abandn-abandon-abandon-abandon-abandon-abndon-about",
    ]
}

#[test]
fn the_phrase_residue_forms_are_never_printed_back_in_any_slot() {
    let mut bad = Vec::new();
    let mut rows = 0;
    for t in residue_forms() {
        bad.extend(bad_rows(t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 5 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The property, over tokens nothing classifies: letters, digits, spaces and
/// punctuation from a fixed xorshift stream (seed printed on failure), every
/// one of them in every slot.
#[test]
fn no_argument_me_rejects_is_printed_back() {
    const SEED: u64 = 0x1208_c1a9_ec40;
    const ALPHABET: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789     .,_+:@%^";
    let mut x = SEED;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut bad = Vec::new();
    let mut rows = 0;
    for _ in 0..24 {
        let n = 12 + (next() % 40) as usize;
        let body: String = (0..n)
            .map(|_| ALPHABET[(next() % ALPHABET.len() as u64) as usize] as char)
            .collect();
        // `zq` first and `q` last: never a flag's dash, never edge whitespace.
        let t = format!("zq{}q", body.trim());
        bad.extend(bad_rows(&t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 24 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "seed {SEED:#x}: {} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|a| (*a).to_string()).collect()
}

const FOOTER: &str = "\nFor more information, try '--help'.\n";

/// MBG-W7, exact: the kind, the position (`me` is 0, and a removed `ndef`
/// word still counts), the declared names, clap's usage line and footer.
#[test]
fn a_parse_error_names_the_position_and_never_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let rows: Vec<(Vec<String>, String)> = vec![
        (
            args(&["zqhunter2"]),
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: me [OPTIONS] [COMMAND]\n{FOOTER}"),
        ),
        (
            args(&["sysw", "paxk"]),
            format!("error: unrecognized subcommand at position 2 (not echoed)\n\n  tip: a similar subcommand exists: 'pack'\n\nUsage: me sysw <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["--zqhunter2=x"]),
            format!("error: unexpected argument at position 1 (not echoed)\n\nUsage: me [OPTIONS] [COMMAND]\n{FOOTER}"),
        ),
        (
            args(&["ndef", "--hex", "zqhunter2"]),
            format!("error: unexpected argument at position 3 (not echoed)\n\nUsage: me ndef [OPTIONS]\n{FOOTER}"),
        ),
        (
            args(&["sysw", "wipe", "--as", "md1"]),
            format!("error: unexpected argument '--as' found\n\nUsage: me sysw wipe [OPTIONS]\n{FOOTER}"),
        ),
        (
            args(&["sysw", "pack", "--passphrase-word", "3"]),
            format!("error: unexpected argument at position 3 (not echoed)\n\n  tip: a similar argument exists: '--passphrase-words'\n\nUsage: me sysw pack --passphrase-words <N> [RECORDS]...\n{FOOTER}"),
        ),
        (
            // Even a value that is a grammar word is named by its place only.
            args(&["sysw", "pack", "--as", "pack"]),
            format!("error: invalid value for '--as <descriptor|md1>' at position 4 (not echoed)\n  [possible values: descriptor, md1]\n{FOOTER}"),
        ),
        (
            args(&["sysw", "pack", "--as", "md"]),
            format!("error: invalid value for '--as <descriptor|md1>' at position 4 (not echoed)\n  [possible values: descriptor, md1]\n\n  tip: a similar value exists: 'md1'\n{FOOTER}"),
        ),
        (
            args(&["seal", "--iterations=zqhunter2"]),
            format!("error: invalid value for '--iterations <ITERATIONS>' at position 2 (not echoed): invalid digit found in string\n{FOOTER}"),
        ),
        (
            args(&["--echo=zqhunter2"]),
            format!("error: unexpected value for '--echo' at position 1 (not echoed); no more were expected\n\nUsage: me --echo\n{FOOTER}"),
        ),
        (
            args(&["sysw", "pack", "--iterations", "99999999999"]),
            format!("error: invalid value for '--iterations <ITERATIONS>' at position 4 (not echoed): not in 0..=4294967295\n{FOOTER}"),
        ),
        (
            // The same text, accepted earlier on the line, is not the one named.
            args(&["sysw", "show", "c.bin", "c.bin"]),
            format!("error: unexpected argument at position 4 (not echoed)\n\nUsage: me sysw show [OPTIONS] [FILE]\n{FOOTER}"),
        ),
        (
            args(&["ndef", "--hex", "--in", "a.txt", "a.txt"]),
            format!("error: unexpected argument at position 5 (not echoed)\n\nUsage: me ndef [OPTIONS]\n{FOOTER}"),
        ),
    ];
    let mut bad = Vec::new();
    for (a, want) in &rows {
        let r = run_in(dir.path(), a);
        if r.rc != Some(64) || r.stderr != *want {
            bad.push(format!(
                "me {}: rc {:?}\n--- got\n{}--- want\n{want}",
                a.join(" "),
                r.rc,
                r.stderr
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A kind that quotes only `me`'s own names keeps clap's text byte for byte.
#[test]
fn a_parse_error_that_quotes_only_declared_names_keeps_claps_text() {
    let dir = tempfile::tempdir().unwrap();
    let r = run_in(dir.path(), &args(&["--hex", "--base64"]));
    assert_eq!(r.rc, Some(64));
    assert_eq!(
        r.stderr,
        format!("error: the argument '--hex' cannot be used with '--base64'\n\nUsage: me --hex\n{FOOTER}")
    );
    let r = run_in(
        dir.path(),
        &args(&["sysw", "pack", "--in", "a", "--in", "b"]),
    );
    assert_eq!(r.rc, Some(64));
    assert_eq!(
        r.stderr,
        format!("error: the argument '--in <FILE>' cannot be used multiple times\n\nUsage: me sysw pack [OPTIONS] [RECORDS]...\n{FOOTER}")
    );
}

/// MBG-W8 and MBG-W9, exact: a file `me` cannot read is named by its flag or
/// slot, and a `--fill` or `--expect` value it does not know is not printed.
#[test]
fn a_file_or_value_me_cannot_use_is_named_by_its_flag() {
    const T: &str = "zqhunter2 abandon abandn";
    const ENOENT: &str = "No such file or directory (os error 2)";
    let rows: Vec<(Vec<String>, i32, String)> = vec![
        (args(&["--in", T, "--stdout"]), 32, format!("me: cannot read the --in file: {ENOENT}\n")),
        (args(&["ndef", "--in", T, "--hex"]), 32, format!("me: cannot read the --in file: {ENOENT}\n")),
        (args(&["bundle", "--in", T]), 32, format!("me: cannot read the --in file: {ENOENT}\n")),
        (args(&["seal", "--in", T, "--out", "s.uf2"]), 32, format!("me: cannot read the --in file: {ENOENT}\n")),
        (
            args(&["sysw", "pack", "--no-passphrase", "--in", T, "--out", "p.bin"]),
            32,
            format!("me: cannot read the --in file: {ENOENT}\n"),
        ),
        (args(&["sysw", "show", T]), 32, format!("me: cannot read the FILE argument: {ENOENT}\n")),
        (
            args(&["sysw", "wipe", "--fill", T, "--out", "w.bin"]),
            64,
            "me: unknown --fill value (not echoed); want random, zeros or ones\n".to_string(),
        ),
        (
            args(&["sysw", "pack", "--no-passphrase", "--in", "good.txt", "--out", "p.bin", "--expect", T]),
            64,
            "me: unknown --expect kind (not echoed); want one or more of descriptor, cosigner, transaction, mnemonic, secret\n".to_string(),
        ),
    ];
    let mut bad = Vec::new();
    for (a, rc, want) in &rows {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("good.txt"), format!("{MD1}\n")).unwrap();
        let r = run_in(dir.path(), a);
        if r.rc != Some(*rc) || r.stderr != *want {
            bad.push(format!(
                "me {}: rc {:?}\n--- got\n{}--- want\n{want}",
                a.join(" "),
                r.rc,
                r.stderr
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    // An empty --in file: named by its flag too.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(T), "").unwrap();
    let r = run_in(
        dir.path(),
        &args(&[
            "sysw",
            "pack",
            "--no-passphrase",
            "--in",
            T,
            "--out",
            "p.bin",
        ]),
    );
    assert_eq!(r.rc, Some(2), "{}", r.stderr);
    assert!(
        r.stderr
            .starts_with("me: no records in the --in file: pass them"),
        "{}",
        r.stderr
    );
    assert!(!echoes(&r.text, T), "{}", r.stderr);
}

/// MBG-W8 for `--preview`: a directory that is not one is named by its flag
/// (a stub sidecar of this crate's version, so the check is reached).
#[test]
fn a_preview_directory_me_cannot_use_is_named_by_its_flag() {
    use std::os::unix::fs::PermissionsExt;
    const T: &str = "zqhunter2 abandon abandn";
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("good.txt"), format!("{MD1}\n")).unwrap();
    let bin = dir.path().join("me-preview");
    std::fs::write(
        &bin,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'me-preview {}'; exit 0; fi\nexit 1\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let o = Command::new(me())
        .args(["bundle", "--in", "good.txt", "--preview", T])
        .current_dir(dir.path())
        .env("ME_PREVIEW_BIN", &bin)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(32), "{err}");
    assert_eq!(
        err,
        "me: the --preview directory does not exist or is not a directory. Make it first \
         (`mkdir`), then run the command again\n"
    );

    // A directory me may enter but not list (root reads it anyway: skipped).
    let id = Command::new("id").arg("-u").output().unwrap();
    if String::from_utf8_lossy(&id.stdout).trim() == "0" {
        return;
    }
    let shut = dir.path().join(T);
    std::fs::create_dir(&shut).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o300)).unwrap();
    let o = Command::new(me())
        .args(["bundle", "--in", "good.txt", "--preview", T])
        .current_dir(dir.path())
        .env("ME_PREVIEW_BIN", &bin)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o700)).unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(32), "{err}");
    assert_eq!(
        err,
        "me: cannot scan the --preview directory: Permission denied (os error 13)\n"
    );
}

/// Review I1 (me#91): a preview sidecar that fails after `me` handed it the
/// `--out` path must not make `me` print the typed `--preview` text, either in
/// `me`'s own error or through the sidecar's stderr (`me` relays none of it). A fake sidecar
/// (version matches) takes the two failure paths: a render that exits non-zero
/// after echoing its arguments, and a render that exits 0 with an empty file.
#[test]
fn a_failing_preview_sidecar_never_prints_the_preview_directory() {
    use std::os::unix::fs::PermissionsExt;
    const T: &str = "zqhunter2d";
    let version = env!("CARGO_PKG_VERSION");
    let echoing_fail = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'me-preview {version}'; exit 0; fi\n\
         if [ \"$1\" = \"render\" ]; then cat >/dev/null; echo \"bad $*\" >&2; exit 3; fi\nexit 1\n"
    );
    let empty_out = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'me-preview {version}'; exit 0; fi\n\
         if [ \"$1\" = \"render\" ]; then out=\"\"; while [ \"$#\" -gt 0 ]; do \
         if [ \"$1\" = \"--out\" ]; then out=\"$2\"; fi; shift; done; cat >/dev/null; : > \"$out\"; exit 0; fi\nexit 1\n"
    );
    let rows = [
        (
            echoing_fail,
            "me: me-preview render failed for plate-1.svg in the --preview directory (exit 3); \
             its own message is not shown because it can name the directory\n",
        ),
        (
            empty_out,
            "me: me-preview produced no usable render for plate-1.svg in the --preview directory: output is empty\n",
        ),
    ];
    for (script, want) in rows {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("good.txt"), format!("{MD1}\n")).unwrap();
        std::fs::create_dir(dir.path().join(T)).unwrap();
        let bin = dir.path().join("me-preview");
        std::fs::write(&bin, script).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        let o = Command::new(me())
            .args(["bundle", "--in", "good.txt", "--preview", T])
            .current_dir(dir.path())
            .env("ME_PREVIEW_BIN", &bin)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(32), "{err}");
        assert_eq!(err, want);
        assert!(!echoes(&err, T), "{err}");
    }
}

/// Secret row me91-preview-dir-bare (architect-me91-preview-relay-1208): a
/// failing sidecar can name the `--preview` directory in a form `me` cannot
/// match (its dirname, its resolved path through a symlink or `..`). `me`
/// relays none of the sidecar's stderr, so no form of the typed text is
/// printed, whichever form was typed.
#[test]
fn a_failing_preview_sidecar_s_own_message_is_never_relayed() {
    use std::os::unix::fs::PermissionsExt;
    const T: &str = "zqhunter2d";
    let version = env!("CARGO_PKG_VERSION");
    let naming_fail = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'me-preview {version}'; exit 0; fi\n\
         if [ \"$1\" = \"render\" ]; then out=\"\"; while [ \"$#\" -gt 0 ]; do \
         if [ \"$1\" = \"--out\" ]; then out=\"$2\"; fi; shift; done; cat >/dev/null; \
         d=$(dirname \"$out\"); echo \"me-preview: cannot write in $d ($(cd \"$d\" && pwd -P))\" >&2; \
         exit 3; fi\nexit 1\n"
    );
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("good.txt"), format!("{MD1}\n")).unwrap();
    std::fs::create_dir(dir.path().join(T)).unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::os::unix::fs::symlink(T, dir.path().join("lnk")).unwrap();
    let bin = dir.path().join("me-preview");
    std::fs::write(&bin, naming_fail).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let absolute = dir.path().join(T).to_string_lossy().into_owned();
    let typed = [
        T.to_string(),
        format!("./{T}"),
        format!("{T}/"),
        format!("sub/../{T}"),
        absolute,
        "lnk".to_string(),
    ];
    for preview in typed {
        let o = Command::new(me())
            .args(["bundle", "--in", "good.txt", "--preview", &preview])
            .current_dir(dir.path())
            .env("ME_PREVIEW_BIN", &bin)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(!echoes(&err, T), "--preview {preview}: {err}");
        assert!(!err.contains(&preview), "--preview {preview}: {err}");
        assert_eq!(o.status.code(), Some(32), "{err}");
        assert_eq!(
            err,
            "me: me-preview render failed for plate-1.svg in the --preview directory (exit 3); \
             its own message is not shown because it can name the directory\n"
        );
    }
}
