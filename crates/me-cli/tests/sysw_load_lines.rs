//! What `me` says about putting a payload into the machine's flash: the load
//! line, the erase that goes before it, and what an image read back holds
//! behind the container.
//!
//! The picotool commands are pinned as text here: a run needs a machine in
//! BOOTSEL. Test seeds only.

use assert_cmd::Command;
use std::path::Path;

const SEED12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const TEXT: &str = "text:48656c6c6f2c20576f726c6421";
const LEN: usize = 65_536;

struct Run {
    code: i32,
    stdout: String,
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
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

const PLAIN: [&str; 4] = ["sysw", "pack", "--no-passphrase", "--no-now"];

fn plain<'a>(rest: &[&'a str]) -> Vec<&'a str> {
    PLAIN.iter().copied().chain(rest.iter().copied()).collect()
}

/// A payload that does not fill the region: the erase comes before the load, and
/// the reason is said.
#[test]
fn pack_prints_the_load_line_and_the_erase_that_goes_first() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &plain(&["--out", "my payload.bin"]), TEXT);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "\
me: to load it, with the machine in BOOTSEL:
          picotool erase -r 0x10D00000 0x10D10000
          picotool load --verify 'my payload.bin' -t bin -o 0x10D00000
    Erase first: a load writes only this payload's own bytes, so the end of an older,
    longer payload stays in flash. If the older one was packed with --no-passphrase, that
    end can hold a seed in clear.
";
    assert!(r.stderr.contains(want), "{}", r.stderr);
}

/// A region image covers the whole region, so nothing older stays.
#[test]
fn a_region_image_needs_no_erase() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &plain(&["--region", "--out", "p.bin"]), TEXT);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "\
me: to load it, with the machine in BOOTSEL:
          picotool load --verify p.bin -t bin -o 0x10D00000
    It fills the whole region, so nothing of an older payload stays.
";
    assert!(r.stderr.contains(want), "{}", r.stderr);
    assert!(!r.stderr.contains("picotool erase"), "{}", r.stderr);
}

/// Bytes sent to a stream leave no file to load.
#[test]
fn a_payload_sent_to_a_stream_names_a_placeholder() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &plain(&[]), TEXT);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("picotool load --verify <the file you just wrote> -t bin -o 0x10D00000\n"),
        "{}",
        r.stderr
    );
}

#[test]
fn wipe_prints_its_load_line() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &["sysw", "wipe", "--out", "w.bin"], "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "\
me: to wipe the region with it, with the machine in BOOTSEL:
          picotool load --verify w.bin -t bin -o 0x10D00000
";
    assert!(r.stderr.contains(want), "{}", r.stderr);
}

/// `me seal` has a region of its own and the same flash.
#[test]
fn seal_says_that_a_shorter_payload_leaves_the_end_of_an_older_one() {
    let d = tempfile::tempdir().unwrap();
    let r = me(
        d.path(),
        &["seal", "--seal-secret", "--out", "s.uf2"],
        SEED12,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "\
load:  picotool load --verify s.uf2   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
Wipe before you load: a load writes only this payload's own bytes, so the end of an
older, longer payload stays in flash.
";
    assert!(r.stderr.ends_with(want), "{}", r.stderr);
}

/// picotool goes by the name: `.bin` is written as it stands to 0x10000000, over the
/// firmware, and a name without an ending is refused. So any name but `.uf2` gets the
/// type said.
#[test]
fn the_load_line_of_seal_says_the_type_when_the_name_does_not() {
    let d = tempfile::tempdir().unwrap();
    for (args, want) in [
        (&["--out", "s.UF2"][..], "s.UF2   ("),
        (&["--out", "s.bin"], "s.bin -t uf2   ("),
        (&["--out", "my s"], "'my s' -t uf2   ("),
    ] {
        let args = [&["seal", "--seal-secret"], args].concat();
        let o = Command::cargo_bin("me")
            .unwrap()
            .current_dir(d.path())
            .args(&args)
            .write_stdin(SEED12)
            .output()
            .unwrap();
        let e = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {e}");
        let want = format!("load:  picotool load --verify {want}machine in BOOTSEL)\n");
        assert!(e.contains(&want), "{args:?}: {e}");
    }
}

/// `show` on an image read back from the machine: what follows the container is
/// counted, and 0xFF up to the end of the region is only padding.
#[test]
fn show_reports_what_follows_the_container() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &plain(&["--out", "long.bin"]), SEED12);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let r = me(d.path(), &plain(&["--region", "--out", "short.bin"]), TEXT);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let long = std::fs::read(d.path().join("long.bin")).unwrap();
    let mut flash = std::fs::read(d.path().join("short.bin")).unwrap();
    let own = 52 + TEXT.len();
    assert!(own < long.len() && flash.len() == LEN);

    let clean = me(d.path(), &["sysw", "show", "short.bin"], "");
    assert_eq!(clean.code, 0, "{}", clean.stderr);
    assert!(!clean.stderr.contains("follow"), "{}", clean.stderr);

    // The short payload loaded over the long one.
    flash[own..long.len()].copy_from_slice(&long[own..]);
    std::fs::write(d.path().join("flash.bin"), &flash).unwrap();
    let r = me(d.path(), &["sysw", "show", "flash.bin"], "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, clean.stdout);
    let want = format!(
        "me: {} bytes follow the container in this file (0xFF padding at the end not counted). \
         They are no part of the payload, and the device does not read them. In an image read \
         back from the machine they are the rest of an older, longer payload, and can hold a \
         seed in clear: erase the region before you load a new one.\n",
        long.len() - own
    );
    assert!(r.stderr.contains(&want), "{}", r.stderr);
    assert!(!r.stderr.contains("abandon"), "{}", r.stderr);

    // The padding of a whole flash dump is no finding.
    let mut dump = std::fs::read(d.path().join("short.bin")).unwrap();
    dump.resize(LEN * 2, 0xFF);
    std::fs::write(d.path().join("dump.bin"), &dump).unwrap();
    let r = me(d.path(), &["sysw", "show", "dump.bin"], "");
    assert!(!r.stderr.contains("follow"), "{}", r.stderr);
}
