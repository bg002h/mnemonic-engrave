//! The version rule (SPEC_versioning_v0_1), part E rows that drive the `me`
//! binary. Every string comes from the shared vector file.

use assert_cmd::Command;
use sha2::{Digest, Sha256};

const VECTORS: &str = include_str!("../../../testdata/version-rule.tsv");
const R: &str = "(records count from 0)";

/// The strings and the codec sentence of one vector row.
fn row(id: &str) -> (Vec<&'static str>, &'static str) {
    let line = VECTORS
        .lines()
        .find(|l| l.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("no vector row {id}"));
    let f: Vec<&str> = line.split('\t').collect();
    (f[3].split(',').collect(), f.get(4).copied().unwrap_or(""))
}

/// `me sysw pack` over `records`: (exit, stderr, whether the file was written).
fn pack(records: &[&str]) -> (i32, String, bool) {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.txt");
    std::fs::write(&input, records.join("\n") + "\n").unwrap();
    let blob = dir.path().join("out.bin");
    let out = Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase", "--in"])
        .arg(&input)
        .arg("--out")
        .arg(&blob)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        blob.exists(),
    )
}

/// R58: the copy is the pinned file, byte for byte.
#[test]
fn versioning_vector_file_is_the_pinned_one() {
    let digest: String = Sha256::digest(VECTORS.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        digest,
        "acae84cf7d24cb7f734db8ee235c38f9aac615fb361daae49ec44af3f9ab2b23"
    );
    for (format, rows) in [
        ("md1", 109),
        ("mr1", 105),
        ("mk1", 98),
        ("mt1", 64),
        ("ms1", 44),
    ] {
        let n = VECTORS
            .lines()
            .filter(|l| !l.starts_with('#') && l.split('\t').nth(1) == Some(format))
            .count();
        assert_eq!(n, rows, "{format}");
    }
}

/// R49: a kit with an unread `md1`, `mk1` or `mr1` names the codec's reason.
#[test]
fn versioning_me_kit_reasons() {
    // Two mr1 chunks that make a card; the card under test follows them.
    let set: Vec<String> = {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../design/vectors/sysw_mr_v1_vectors.json"
        ))
        .unwrap();
        let kit = v["kit_vectors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|k| k["name"] == "kit-mk1-alone")
            .unwrap();
        kit["records"].as_array().unwrap()[..2]
            .iter()
            .map(|r| r.as_str().unwrap().to_string())
            .collect()
    };
    for id in [
        "md1-version-2-single",
        "md1-version-2-set",
        "md1-field-4-single",
        "md1-field-4-set",
        "md1-content-version-2",
        "mk1-version-1-set",
        "mk1-content-version-1",
        "mr1-version-2-single",
    ] {
        let (strings, sentence) = row(id);
        let mut records: Vec<&str> = set.iter().map(String::as_str).collect();
        records.extend(&strings);
        let (code, err, _) = pack(&records);
        let want = format!("record 2, as given {R}: {sentence}");
        assert!(err.contains(&want), "{id}: wanted {want:?} in {err}");
        assert!(!err.contains("incomplete or damaged"), "{id}: {err}");
        // An mr1 string that is not read refuses the pack; a card warns.
        assert_eq!(
            code,
            if id.starts_with("mr1") { 2 } else { 0 },
            "{id}: {err}"
        );
    }
}

/// R69, R70: an `ms1` whose version or kind is not read is refused by name,
/// not called a plain seed.
#[test]
fn versioning_me_ms1_unread() {
    for id in [
        "ms1-version-1-length-33",
        "ms1-version-1-length-40",
        "ms1-kind-1-length-40",
    ] {
        let (strings, sentence) = row(id);
        let (code, err, written) = pack(&strings);
        let want = format!("me: record 0, as given {R}: {sentence}\n");
        assert!(err.ends_with(&want), "{id}: wanted {want:?}, got {err}");
        assert!(!err.contains("BIP-93"), "{id}: {err}");
        assert_eq!(code, 2, "{id}: {err}");
        assert!(!written, "{id} wrote a file");
    }
    let (strings, _) = row("ms1-bip93-seed");
    let (code, err, written) = pack(&strings);
    assert!(err.contains("is a VALID BIP-93 codex32 string"), "{err}");
    assert_eq!(code, 2, "{err}");
    assert!(!written);
}

/// R51: another container version, and a reserved byte that is not 0.
#[test]
fn versioning_me_container() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.txt");
    std::fs::write(&input, "text:68656c6c6f\n").unwrap();
    let blob = dir.path().join("c.bin");
    Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase", "--in"])
        .arg(&input)
        .arg("--out")
        .arg(&blob)
        .assert()
        .success();
    let good = std::fs::read(&blob).unwrap();
    assert_eq!((good[8], good[11]), (1, 0), "writers write version 1 and 0");
    let show = |bytes: &[u8]| {
        std::fs::write(&blob, bytes).unwrap();
        Command::cargo_bin("me")
            .unwrap()
            .args(["sysw", "show"])
            .arg(&blob)
            .output()
            .unwrap()
    };
    let version =
        |n: u8| format!("me: payload version {n} is not one this release reads (it reads 1)\n");
    for (offset, value, want) in [
        (8, 0, version(0)),
        (8, 2, version(2)),
        (8, 255, version(255)),
        (11, 1, "me: payload: reserved bits are not 0\n".to_string()),
    ] {
        let mut bad = good.clone();
        bad[offset] = value;
        let out = show(&bad);
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            want,
            "{offset}={value}"
        );
        assert_eq!(out.status.code(), Some(2), "{offset}={value}");
        assert!(out.stdout.is_empty(), "{offset}={value}");
    }
}
