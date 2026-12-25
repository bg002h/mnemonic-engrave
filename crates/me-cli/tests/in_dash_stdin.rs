//! **FIX_in_dash_stdin (§6j J1): `--in -` reads stdin; `me sysw show -` and
//! `me sysw show --path-stdin`.** One test per row of
//! `design/FIX_in_dash_stdin.rows.tsv` (R1-R24; O rows are the same input by
//! the existing channel, and an R row equals its O row after the fix).
//!
//! Each row runs under `bash -c` in a fresh empty directory with the built
//! `me` first on PATH and stdin `/dev/null` unless the row redirects it, as
//! the FIX doc's runner does.
#![cfg(unix)]

use std::process::{Command, Stdio};

struct Row {
    rc: Option<i32>,
    out: String,
    err: String,
}

fn run(cmd: &str) -> Row {
    let dir = tempfile::tempdir().unwrap();
    let bin = assert_cmd::cargo::cargo_bin("me");
    let path = format!(
        "{}:{}",
        bin.parent().unwrap().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let o = Command::new("bash")
        .arg("-c")
        .arg(cmd)
        .current_dir(dir.path())
        .env("PATH", path)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Row {
        rc: o.status.code(),
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

const MD1: &str = "md1pqqgqpsqw3qj3kpgceney";
const PF: &str = "set -o pipefail; ";
const PACK: &str = "printf 'text:6869\\n' > p.txt; me sysw pack --in p.txt --no-passphrase";
/// What `me sysw show` prints on stdout for the `text:6869` container.
const SHOWN: &str = "sealed:   false\npub_len:  9\nct_len:   0\nidentity: a9b719a8752a32991e0a8a33cfe96234bacb148666efef48cfc90c4089d48ada\nrecords:  1\npublic record 0: free text\n";

fn same(r: &Row, o: &Row) {
    assert_eq!(r.rc, o.rc, "exit: R err {:?} / O err {:?}", r.err, o.err);
    assert_eq!(r.out, o.out, "stdout");
    assert_eq!(r.err, o.err, "stderr");
}

#[test]
fn in_dash_r1_converter() {
    let r = run(&format!("{PF}printf '%s\\n' {MD1} | me --in - --hex | cat"));
    let o = run(&format!("{PF}printf '%s\\n' {MD1} | me --hex | cat"));
    assert_eq!(o.rc, Some(0));
    same(&r, &o);
}

#[test]
fn in_dash_r2_ndef() {
    let r = run(&format!(
        "{PF}printf '%s\\n' {MD1} | me ndef --in - --hex | cat"
    ));
    let o = run(&format!("{PF}printf '%s\\n' {MD1} | me ndef --hex | cat"));
    assert_eq!(o.rc, Some(0));
    same(&r, &o);
}

#[test]
fn in_dash_r3_bundle() {
    let r = run(&format!(
        "{PF}printf '%s\\n' {MD1} | me bundle --in - | head -4"
    ));
    let o = run(&format!("{PF}printf '%s\\n' {MD1} | me bundle | head -4"));
    assert_eq!(o.rc, Some(0));
    same(&r, &o);
}

#[test]
fn in_dash_r4_seal() {
    let g = "{ me seal --OUT s.bin 2>&1 1>&3 | grep -v \"^    [a-z]\"; } 3>&1; r=$?; ls; exit $r";
    let r = run(&format!(
        "{PF}printf '%s\\n' {MD1} | {}",
        g.replace("--OUT", "--in - --out")
    ));
    let o = run(&format!(
        "{PF}printf '%s\\n' {MD1} | {}",
        g.replace("--OUT", "--out")
    ));
    assert_eq!(o.rc, Some(0), "{}", o.out);
    assert!(o.out.contains("me: wrote 512 bytes to s.bin"));
    same(&r, &o);
}

#[test]
fn in_dash_r5_sysw_pack() {
    let r = run(&format!(
        "{PF}printf 'text:6869\\n' | me sysw pack --in - --no-passphrase --out a.bin && me sysw show a.bin"
    ));
    let o = run(&format!(
        "{PF}printf 'text:6869\\n' | me sysw pack --no-passphrase --out a.bin && me sysw show a.bin"
    ));
    assert_eq!(o.rc, Some(0));
    same(&r, &o);
}

#[test]
fn in_dash_r6_pack_dash_record_still_refused() {
    let r = run(&format!(
        "{PF}printf 'text:6869\\n' | me sysw pack --in - --no-passphrase --out a.bin -; r=$?; ls; exit $r"
    ));
    assert_eq!(r.rc, Some(64), "{}", r.err);
    assert_eq!(r.err, "me: pass records on argv OR via --in, not both\n");
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r7_pack_empty_stdin() {
    let r = run(&format!(
        "{PF}me sysw pack --in - --no-passphrase --out a.bin < /dev/null; r=$?; ls; exit $r"
    ));
    let o = run(&format!(
        "{PF}me sysw pack --no-passphrase --out a.bin < /dev/null; r=$?; ls; exit $r"
    ));
    assert_eq!(o.rc, Some(2));
    assert!(o.err.starts_with("me: no records on stdin:"), "{}", o.err);
    same(&r, &o);
}

#[test]
fn in_dash_r8_show_dash() {
    let r = run(&format!(
        "{PF}{PACK} --out a.bin 2>/dev/null; me sysw show - < a.bin"
    ));
    let o = run(&format!(
        "{PF}{PACK} --out a.bin 2>/dev/null; me sysw show ./a.bin"
    ));
    assert_eq!(o.rc, Some(0));
    assert_eq!(o.out, SHOWN);
    same(&r, &o);
}

#[test]
fn in_dash_r9_path_stdin() {
    let r = run(&format!(
        "{PF}{PACK} --out a.bin 2>/dev/null; printf './a.bin\\n\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    let file = run(&format!(
        "{PF}{PACK} --out a.bin 2>/dev/null; me sysw show a.bin"
    ));
    same(&r, &file);
    assert_eq!(r.out, SHOWN);
    assert!(r.err.contains("digest:"), "{}", r.err);
}

#[test]
fn in_dash_r10_path_stdin_empty() {
    let r = run(&format!(
        "{PF}printf '\\n\\r\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(2), "{}", r.err);
    assert_eq!(r.err, "me: --path-stdin read an empty file name.\n");
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r11_path_stdin_two_lines() {
    let r = run(&format!(
        "{PF}printf 'a.bin\\nb.bin\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(2), "{}", r.err);
    assert_eq!(
        r.err,
        "me: --path-stdin reads one file name; stdin held 2 lines. Run one per name, for example: while IFS= read -r f; do printf '%s\\n' \"$f\" | me sysw show --path-stdin; done\n"
    );
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r12_path_stdin_conflicts_file() {
    let r = run(&format!(
        "{PF}{PACK} --out a.bin 2>/dev/null; printf 'a.bin\\n' | me sysw show --path-stdin a.bin"
    ));
    assert_eq!(r.rc, Some(64), "{}", r.err);
    assert!(r.err.contains("--path-stdin"), "{}", r.err);
    assert!(r.err.contains("cannot be used with"), "{}", r.err);
    assert!(!r.err.contains("a.bin"), "{}", r.err);
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r13_path_stdin_conflicts_dash() {
    let r = run(&format!(
        "{PF}printf 'a.bin\\n' | me sysw show --path-stdin -"
    ));
    assert_eq!(r.rc, Some(64), "{}", r.err);
    assert!(r.err.contains("--path-stdin"), "{}", r.err);
    assert!(r.err.contains("cannot be used with"), "{}", r.err);
    assert!(!r.err.contains("a.bin"), "{}", r.err);
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r14_path_stdin_name_dash() {
    let r = run(&format!(
        "{PF}{PACK} --out ./- 2>/dev/null; printf -- '-\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    let file = run(&format!(
        "{PF}{PACK} --out ./- 2>/dev/null; me sysw show ./-"
    ));
    same(&r, &file);
    assert_eq!(r.out, SHOWN);
}

#[test]
fn in_dash_r15_path_stdin_missing_file_not_named() {
    let r = run(&format!(
        "{PF}printf 'nope.bin\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(32), "{}", r.err);
    assert_eq!(
        r.err,
        "me: cannot read the file named on stdin: No such file or directory (os error 2)\n"
    );
    assert!(!r.err.contains("nope.bin"));
    assert_eq!(r.out, "");
}

#[test]
fn in_dash_r16_show_dot_slash_dash() {
    let r = run(&format!(
        "{PF}{PACK} --out ./- 2>/dev/null; me sysw show ./-"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    assert_eq!(r.out, SHOWN);
}

#[test]
fn in_dash_r17_show_dash_empty() {
    let r = run(&format!("{PF}me sysw show - < /dev/null"));
    let o = run(&format!("{PF}: > e.bin; me sysw show e.bin"));
    assert_eq!(o.rc, Some(2));
    assert_eq!(o.err, "me: not a systemwide container: TooShort(0)\n");
    same(&r, &o);
}

#[test]
fn in_dash_r18_path_stdin_spaces_crlf() {
    let r = run(&format!(
        "{PF}{PACK} --out 'a b.bin' 2>/dev/null; printf 'a b.bin\\r\\n' | me sysw show --path-stdin"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    let file = run(&format!(
        "{PF}{PACK} --out 'a b.bin' 2>/dev/null; me sysw show 'a b.bin'"
    ));
    same(&r, &file);
    assert_eq!(r.out, SHOWN);
}

#[test]
fn in_dash_r19_bundle_dash_unchanged() {
    let r = run(&format!("{PF}printf '%s\\n' {MD1} | me bundle -"));
    assert_eq!(r.rc, Some(64), "{}", r.err);
    assert!(r
        .err
        .contains("unexpected argument at position 2 (not echoed)"));
    assert!(r.err.contains("Usage: me bundle [OPTIONS]"));
}

#[test]
fn in_dash_r20_in_dot_slash_dash() {
    let r = run(&format!(
        "{PF}printf '%s\\n' {MD1} > ./-; me --in ./- --hex | cat"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    assert_eq!(
        r.out,
        "031dd1011954006d643170717167717073717733716a336b706763656e6579fe\n"
    );
}

#[test]
fn in_dash_r21_seal_argv_and_in_dash_refused() {
    let r = run(&format!(
        "{PF}printf '%s\\n' {MD1} | {{ me seal --in - --out s.bin {MD1} 2>&1 1>&3 | grep -v \"^    [a-z]\"; }} 3>&1; r=$?; ls; exit $r"
    ));
    assert_eq!(r.rc, Some(64), "{}", r.out);
    assert_eq!(r.out, "me: pass records on argv OR via --in, not both\n");
}

#[test]
fn in_dash_r22_converter_empty_stdin() {
    let r = run(&format!("{PF}me --in - --hex < /dev/null | cat"));
    let o = run(&format!("{PF}me --hex < /dev/null | cat"));
    assert_eq!(o.rc, Some(2));
    assert!(o.err.starts_with("me: no input given"), "{}", o.err);
    same(&r, &o);
}

#[test]
fn in_dash_r23_show_dash_sealed_container() {
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let r = run(&format!(
        "{PF}printf '{phrase}\\n' | me sysw pack --out s.bin >/dev/null 2>&1; me sysw show - < s.bin > r.txt && me sysw show ./s.bin | cmp - r.txt && head -1 r.txt"
    ));
    assert_eq!(r.rc, Some(0), "{}", r.err);
    assert_eq!(r.out, "sealed:   true\n");
}

#[test]
fn in_dash_r24_show_neither_input_unchanged() {
    let r = run(&format!("{PF}me sysw show 2>&1 | head -2"));
    assert_eq!(
        r.out,
        "error: the following required arguments were not provided:\n  <FILE>\n"
    );
}
