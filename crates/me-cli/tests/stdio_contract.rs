//! FIX_stdio_contract (me): the §6j script contract (J3 hint, J4 BOM and CRLF, J6 `--out -`,
//! J8 same file and replace notice) plus the owner ruling of 2026-12-09 that no read turns echo
//! off for a seed.
//!
//! One test per R row of `design/FIX_stdio_contract.rows.tsv`, named as the doc's section 6 names
//! it. Each test runs the row's printed command, byte for byte, through `bash -c` in a fresh
//! empty directory with the `me` binary first on PATH and stdin `/dev/null` (the runner's form),
//! and asserts the row's GREEN column. An O row (the oracle) is run in the same test and must
//! match its R row in stdout, stderr and exit. The tty rows use `script(1)` inside the row's own
//! command, as the runner does.

#![cfg(unix)]

use std::process::{Command, Stdio};

#[derive(Debug, PartialEq)]
struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn row_command(id: &str) -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/FIX_stdio_contract.rows.tsv"
    );
    let text = std::fs::read_to_string(path).expect("rows.tsv is committed");
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        if let Some((rid, cmd)) = line.split_once('\t') {
            if rid == id {
                return cmd.to_string();
            }
        }
    }
    panic!("row {id} is not in the rows file");
}

fn run(id: &str) -> Out {
    let cmd = row_command(id);
    let dir = tempfile::tempdir().unwrap();
    let me = assert_cmd::cargo::cargo_bin("me");
    let bindir = me.parent().unwrap().to_path_buf();
    let path = format!(
        "{}:{}",
        bindir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let o = Command::new("bash")
        .arg("-c")
        .arg(&cmd)
        .current_dir(dir.path())
        .env("PATH", path)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        // script(1) runs its command under $SHELL; a fish login shell moves ~/.cargo/bin first
        // and the row would run the installed `me` (G-1).
        .env("SHELL", "/bin/bash")
        .env_remove("BASH_ENV")
        .stdin(Stdio::null())
        .output()
        .expect("bash runs");
    Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// The J8 refusal text, `<D>` of the doc, for `flag` (`--out` or `--manifest`).
fn same_file_text(flag: &str) -> String {
    format!(
        "me: the {flag} file and the --in file are the same file (the same path, a symlink or a hard link), and me does not write into a file it reads its input from. Write to a new name."
    )
}

const D_SEAL_DASH: &str = "me: seal needs --out FILE: the UF2 is never written to stdout (--out - is stdout and does not count)";
const NO_FILE: &str = "a file ./- exists";

/// R row equals its oracle row in stdout, stderr and exit, and says no file `-` exists.
fn equals_oracle(r: &str, o: &str) {
    let (rr, oo) = (run(r), run(o));
    assert_eq!(rr, oo, "{r} must equal {o}");
    assert!(!rr.stdout.contains(NO_FILE), "{r}: {}", rr.stdout);
}

// ---------------------------------------------------------------- J6 `--out -`

#[test]
fn stdio_r1_out_dash_card_names_no_file() {
    let r = run("R1");
    assert_eq!(r.stdout, "1\n", "{r:?}");
}

#[test]
fn stdio_r2_out_dash_is_stdout_pack() {
    equals_oracle("R2", "O2");
}

#[test]
fn stdio_r3_out_dash_is_stdout_region() {
    equals_oracle("R3", "O3");
    assert_eq!(run("R3").stdout, "65536\n");
}

#[test]
fn stdio_r4_out_dash_is_no_out_converter() {
    equals_oracle("R4", "O4");
    assert_eq!(run("R4").code, 64);
}

#[test]
fn stdio_r5_out_dash_is_no_out_ndef() {
    equals_oracle("R5", "O5");
    assert_eq!(run("R5").code, 64);
}

#[test]
fn stdio_r6_seal_out_dash_refused() {
    let r = run("R6");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stdout, format!("{D_SEAL_DASH}\n"), "{r:?}");
}

#[test]
fn stdio_r7_seal_root_out_dash_refused() {
    let r = run("R7");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stdout, format!("{D_SEAL_DASH}\n"), "{r:?}");
}

#[test]
fn stdio_r8_out_dash_is_stdout_wipe() {
    equals_oracle("R8", "O8");
    assert_eq!(run("R8").stdout, "65536\n");
}

#[test]
fn stdio_r9_dot_slash_dash_is_a_file() {
    let r = run("R9");
    assert_eq!(
        r.stdout,
        format!("          re-print it with: me sysw show ./-\n{NO_FILE}\n"),
        "{r:?}"
    );
}

#[test]
fn stdio_r10_out_dash_keeps_the_terminal_gate() {
    equals_oracle("R10", "O10");
    assert_eq!(
        run("R10").stdout,
        "me: stdout is a TERMINAL, and this payload is BEARER.\n"
    );
}

#[test]
fn stdio_r11_manifest_dash_is_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input");
    std::fs::write(&input, "md1pqqgqpsqw3qj3kpgceney\n").unwrap();
    let me = assert_cmd::cargo::cargo_bin("me");
    let call = |args: &[&str]| {
        Command::new(&me)
            .current_dir(dir.path())
            .args(args)
            .arg("--in")
            .arg(&input)
            .output()
            .unwrap()
    };
    let normal = call(&["bundle"]);
    assert!(normal.status.success());
    assert!(!normal.stdout.is_empty());
    let dash = call(&["bundle", "--manifest", "-"]);
    assert_eq!(dash, normal);
    assert!(!dir.path().join("-").exists());
    let literal = call(&["bundle", "--manifest", "./-"]);
    assert!(literal.status.success());
    assert!(literal.stdout.is_empty());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("-")).unwrap(),
        String::from_utf8(normal.stdout).unwrap().trim_end()
    );
}

#[test]
fn root_dash_out_is_absent_before_a_verb() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input");
    std::fs::write(&input, "md1pqqgqpsqw3qj3kpgceney\n").unwrap();
    let me = assert_cmd::cargo::cargo_bin("me");
    let call = |args: &[&str]| {
        Command::new(&me)
            .current_dir(dir.path())
            .args(args)
            .arg("--in")
            .arg(&input)
            .output()
            .unwrap()
    };
    assert_eq!(call(&["--out", "-", "bundle"]), call(&["bundle"]));
    assert_eq!(call(&["--out", "file", "bundle"]).status.code(), Some(64));
    let sealed = call(&["--out", "-", "seal", "--out", "wallet.uf2"]);
    assert!(sealed.status.success(), "{:?}", sealed.stderr);
    assert!(dir.path().join("wallet.uf2").is_file());
    assert!(!dir.path().join("-").exists());
}

#[test]
fn stream_alias_is_not_reported_as_a_saved_file() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input");
    std::fs::write(&input, "md1pqqgqpsqw3qj3kpgceney\n").unwrap();
    let path = dir.path().join("stream");
    std::os::unix::fs::symlink("/dev/stdout", &path).unwrap();
    for output in [std::path::Path::new("/dev/stdout"), path.as_path()] {
        let r = Command::new(assert_cmd::cargo::cargo_bin("me"))
            .arg("--out")
            .arg(output)
            .arg("--in")
            .arg(&input)
            .output()
            .unwrap();
        assert!(r.status.success());
        assert!(!r.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&r.stderr).contains("NDEF bytes to"));
        let r = Command::new(assert_cmd::cargo::cargo_bin("me"))
            .args(["bundle", "--in"])
            .arg(&input)
            .arg("--manifest")
            .arg(output)
            .output()
            .unwrap();
        assert!(r.status.success());
        assert!(!r.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&r.stderr).contains("wrote manifest to"));
    }
}

#[test]
fn stdio_x1_out_dash_with_hex_is_hex() {
    let (r, o) = (run("X1"), run("OX1"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0);
    assert_eq!(
        r.stdout,
        "031dd1011954006d643170717167717073717733716a336b706763656e6579fe\n"
    );
}

#[test]
fn stdio_x2_out_dash_with_stdout_is_stdout() {
    let (r, o) = (run("X2"), run("OX2"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0);
    assert_eq!(
        r.stdout,
        " 03 1d d1 01 19 54 00 6d 64 31 70 71 71 67 71 70\n"
    );
}

#[test]
fn stdio_x4_out_then_hex_still_conflicts() {
    let r = run("X4");
    assert_eq!(r.code, 64, "{r:?}");
    assert!(
        r.stderr
            .contains("error: the argument '--out <FILE>' cannot be used with '--hex'"),
        "{r:?}"
    );
    assert!(r.stderr.contains("Usage: me --out <FILE>"), "{r:?}");
    assert!(!r.stdout.contains("a file x exists"), "{r:?}");
}

#[test]
fn stdio_x5_hex_then_out_still_conflicts() {
    let r = run("X5");
    assert_eq!(r.code, 64, "{r:?}");
    assert!(
        r.stderr
            .contains("error: the argument '--hex' cannot be used with '--out <FILE>'"),
        "{r:?}"
    );
    assert!(r.stderr.contains("Usage: me --hex"), "{r:?}");
    assert!(!r.stdout.contains("a file x exists"), "{r:?}");
}

// ---------------------------------------------------------------- J8 same file

#[test]
fn stdio_r20_same_file_refused_pack_sealed() {
    let r = run("R20");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stdout,
        format!("{}\ns unchanged\n", same_file_text("--out")),
        "{r:?}"
    );
}

#[test]
fn stdio_r21_same_file_refused_pack() {
    let r = run("R21");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stderr, format!("{}\n", same_file_text("--out")), "{r:?}");
    assert_eq!(r.stdout, "s unchanged\n");
}

#[test]
fn stdio_r22_same_file_refused_symlink() {
    let r = run("R22");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stderr, format!("{}\n", same_file_text("--out")), "{r:?}");
    assert_eq!(r.stdout, "s unchanged\n");
}

#[test]
fn stdio_r23_same_file_refused_hard_link() {
    let r = run("R23");
    assert_eq!(
        r.stdout,
        format!("{}\nh\ns\n", same_file_text("--out")),
        "{r:?}"
    );
}

#[test]
fn stdio_r24_same_file_refused_converter() {
    let r = run("R24");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stderr, format!("{}\n", same_file_text("--out")), "{r:?}");
    assert_eq!(r.stdout, "m.txt unchanged\n");
}

#[test]
fn stdio_r25_same_file_refused_seal() {
    let r = run("R25");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stdout,
        format!("{}\nt.txt unchanged\n", same_file_text("--out")),
        "{r:?}"
    );
}

#[test]
fn stdio_r26_same_file_refused_manifest() {
    let r = run("R26");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stderr,
        format!("{}\n", same_file_text("--manifest")),
        "{r:?}"
    );
    assert_eq!(r.stdout, "m.txt unchanged\n");
}

#[test]
fn stdio_r27_stdin_is_never_the_same_file() {
    let r = run("R27");
    assert_eq!(
        r.stdout, "me: replaced s\n          re-print it with: me sysw show s\n",
        "{r:?}"
    );
}

#[test]
fn stdio_r27b_stdin_is_never_a_file_named_dash() {
    let r = run("R27b");
    assert_eq!(
        r.stdout, "me: replaced ./-\n          re-print it with: me sysw show ./-\n",
        "{r:?}"
    );
}

// ---------------------------------------------------------------- J8 replace notice

#[test]
fn stdio_r30_replaced_line_spec_row() {
    assert_eq!(run("R30").stdout, "1\n");
}

#[test]
fn stdio_r31_replaced_line_before_packed() {
    let r = run("R31");
    let lines: Vec<&str> = r.stderr.lines().collect();
    let at = |p: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(p))
            .unwrap_or_else(|| panic!("no line starts with {p:?}: {r:?}"))
    };
    assert_eq!(
        lines.iter().filter(|l| **l == "me: replaced r.bin").count(),
        1,
        "{r:?}"
    );
    let rep = at("me: replaced r.bin");
    assert!(at("strength:") < rep, "after strength: {r:?}");
    assert_eq!(rep + 1, at("packed:"), "right before packed: {r:?}");
    at("          re-print it with: me sysw show r.bin");
}

#[test]
fn stdio_r32_replaced_line_converter() {
    assert_eq!(
        run("R32").stderr,
        "me: replaced r.ndef\nme: wrote 32 NDEF bytes to r.ndef\n"
    );
}

#[test]
fn stdio_r33_replaced_line_seal() {
    // Row me-passphrase-closed-stderr: the passphrase is shown before the
    // write, so its notice comes before the replaced line.
    assert_eq!(
        run("R33").stdout,
        "passphrase — write this down and store it APART from the machine:\n\n\n\
         me: replaced r.uf2\nme: wrote 512 bytes to r.uf2\n\n"
    );
}

#[test]
fn stdio_r34_replaced_line_wipe() {
    let r = run("R34");
    assert_eq!(
        r.stderr,
        "me: replaced w.bin\nme: to wipe the region with it, with the machine in BOOTSEL:\n          \
         picotool load --verify w.bin -t bin -o 0x10D00000\n",
        "{r:?}"
    );
    assert_eq!(r.stdout.trim(), "65536");
}

#[test]
fn stdio_r35_replaced_line_manifest() {
    assert_eq!(
        run("R35").stdout,
        "me: replaced m.json\nme: wrote manifest to m.json\n"
    );
}

#[test]
fn stdio_r36_no_replaced_line_for_a_new_file() {
    assert_eq!(run("R36").stdout, "0\n");
}

#[test]
fn stdio_r37_replaced_path_single_quoted() {
    assert_eq!(
        run("R37").stdout,
        "me: replaced 'a b.bin'\n          re-print it with: me sysw show 'a b.bin'\n"
    );
}

#[test]
fn stdio_r38_replaced_leading_dash_gets_dot_slash() {
    assert_eq!(
        run("R38").stdout,
        "me: replaced ./-r.bin\n          re-print it with: me sysw show ./-r.bin\n"
    );
}

#[test]
fn stdio_r39_replaced_unprintable_path_named_by_flag() {
    assert_eq!(
        run("R39").stdout,
        "me: replaced the --out file\n          re-print it with: me sysw show <the file you just wrote>\n"
    );
}

#[test]
fn stdio_r40_replaced_symlink_named_as_given() {
    assert_eq!(
        run("R40").stdout,
        "me: replaced l.bin\n          re-print it with: me sysw show l.bin\n"
    );
}

#[test]
fn stdio_r41_no_replaced_line_on_a_failed_write() {
    // A pin; also true when the test runs as root (a 0500 directory does not stop root).
    let r = run("R41");
    assert!(r.stdout.starts_with("0\n"), "{r:?}");
}

// ---------------------------------------------------------------- J4 BOM and CRLF

#[test]
fn stdio_r50_bom_bundle_stdin() {
    let (r, o) = (run("R50"), run("O50"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r51_bom_bundle_in_file() {
    let (r, o) = (run("R51"), run("O51"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r52_bom_converter_stdin() {
    let (r, o) = (run("R52"), run("O52"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r53_bom_converter_in_file() {
    let (r, o) = (run("R53"), run("O53"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r54_bom_seal_stdin() {
    let (r, o) = (run("R54"), run("O54"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r55_bom_seal_in_file() {
    let (r, o) = (run("R55"), run("O55"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r56_second_bom_kept() {
    let r = run("R56");
    assert_eq!(r.code, 2, "{r:?}");
    assert!(
        r.stderr
            .starts_with("me: line 1: cannot classify input: unrecognized HRP"),
        "{r:?}"
    );
}

#[test]
fn stdio_r57_seal_crlf_accepted() {
    let (r, o) = (run("R57"), run("OC1"));
    assert_eq!(r, o);
    assert_eq!(r.code, 0, "{r:?}");
    assert!(
        r.stdout.starts_with("passphrase — ")
            && r.stdout.contains("\nme: wrote 512 bytes to a.uf2\n"),
        "{r:?}"
    );
}

#[test]
fn stdio_r58_bom_pack_unchanged() {
    let r = run("R58");
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r59_seal_lone_cr_still_refused() {
    let r = run("R59");
    assert_eq!(r.code, 2, "{r:?}");
    assert!(
        r.stdout
            .contains("mnemonic has a non-canonical word separator at byte 24"),
        "{r:?}"
    );
}

#[test]
fn stdio_r59b_seal_cr_without_lf_still_refused() {
    let want = "me: record 0 contains a carriage return (CR); only one CR directly before a line end is removed\nrc=2\n";
    for id in ["R59b", "R59c"] {
        let r = run(id);
        assert_eq!(r.code, 0, "{id}: {r:?}");
        assert!(
            r.stdout
                .contains("record 0 contains a carriage return (CR)"),
            "{id}: {r:?}"
        );
        assert!(r.stdout.contains("rc=2"), "{id}: {r:?}");
        assert_eq!(r.stdout, want, "{id}: {r:?}");
    }
}

// ---------------------------------------------------------------- J3 terminal hint

fn one(id: &str) {
    let r = run(id);
    assert_eq!(r.stdout, "1\n", "{id}: {r:?}");
}

fn zero(id: &str) {
    let r = run(id);
    assert_eq!(r.stdout, "0\n", "{id}: {r:?}");
}

#[test]
fn stdio_r60_tty_hint_spec_row() {
    one("R60");
}

#[test]
fn stdio_r61_tty_hint_bundle() {
    one("R61");
}

#[test]
fn stdio_r62_tty_hint_converter() {
    one("R62");
}

#[test]
fn stdio_r63_tty_hint_ndef() {
    one("R63");
}

#[test]
fn stdio_r64_tty_hint_seal() {
    one("R64");
}

/// Ruling of 2026-12-09: what is typed is shown (a pin; `seal`).
#[test]
fn stdio_r65_seal_typed_record_is_echoed() {
    one("R65");
}

#[test]
fn stdio_r66_converter_typed_string_is_echoed() {
    one("R66");
}

#[test]
fn stdio_r67_bundle_typed_string_is_echoed() {
    one("R67");
}

#[test]
fn stdio_r68_tty_hint_pack() {
    one("R68");
}

#[test]
fn stdio_r69_tty_hint_show_dash() {
    one("R69");
}

#[test]
fn stdio_r70_tty_hint_path_stdin() {
    one("R70");
}

#[test]
fn stdio_r71_no_hint_off_a_terminal() {
    zero("R71");
}

#[test]
fn stdio_r73_show_dash_typed_is_echoed() {
    one("R73");
}

#[test]
fn stdio_r74_tty_hint_pack_as() {
    one("R74");
}

/// Row 17 reversed by the ruling: `sysw pack` shows the typed seed too.
#[test]
fn stdio_d17_pack_typed_record_is_echoed() {
    one("D17");
}

#[test]
fn stdio_e4_pack_line_never_says_typing_is_hidden() {
    zero("E4");
}

#[test]
fn stdio_runner_pins_bash_for_rows() {
    let dir = tempfile::tempdir().unwrap();
    let rows = dir.path().join("rows");
    let out = dir.path().join("out");
    std::fs::write(&rows, "probe\tprintf '%s\\n' \"$SHELL\"\n").unwrap();
    let runner = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../design/FIX_stdio_contract.run-rows.sh");
    let status = Command::new("bash")
        .arg(runner)
        .arg(rows)
        .arg(dir.path())
        .arg(&out)
        .env("ROWTMP", dir.path())
        .env("SHELL", "/bin/false")
        .status()
        .unwrap();
    assert!(status.success());
    let result = std::fs::read_to_string(out).unwrap();
    assert!(
        result.contains("exit=0\n--- stdout\n/bin/bash\n--- stderr"),
        "{result}"
    );
}
