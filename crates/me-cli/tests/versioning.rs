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
        let (code, err, written) = pack(&records);
        let want = format!("record 2, as given {R}: {sentence}");
        assert!(err.contains(&want), "{id}: wanted {want:?} in {err}");
        assert!(!err.contains("incomplete or damaged"), "{id}: {err}");
        // Ruled 12-22: every writer refuses, and writes nothing.
        assert_eq!(code, 2, "{id}: {err}");
        assert!(!written, "{id} wrote a file");
    }
}

/// One fault per format and number: (name, strings, sentence). All but the
/// `mk1` type come from the vector file.
fn faults() -> Vec<(String, Vec<String>, String)> {
    let mut out: Vec<(String, Vec<String>, String)> = [
        "md1-version-2-single",
        "md1-version-2-set",
        "md1-field-4-single",
        "md1-field-4-set",
        "md1-content-version-2",
        "mk1-version-1-set",
        "mk1-content-version-1",
        "mk1-content-reserved-1",
        "mt1-version-2-set",
        "mr1-version-2-single",
        "mr1-version-2-set",
        "mr1-content-version-2",
    ]
    .iter()
    .map(|id| {
        let (strings, sentence) = row(id);
        let strings = strings.iter().map(|s| s.to_string()).collect();
        (id.to_string(), strings, sentence.to_string())
    })
    .collect();
    out.push((
        "mk1-type-2".into(),
        mk1_type_2(),
        "mk1 type 2 is not one this release reads (it reads 0, 1)".into(),
    ));
    out
}

/// The strings of `mk1-ok-set` with the type symbol set to 2 and the checksum
/// written again by the codec (the vector file has no such row).
fn mk1_type_2() -> Vec<String> {
    use mk_codec::string_layer::{bch::encode_5bit_to_string, decode_string};
    row("mk1-ok-set")
        .0
        .iter()
        .map(|s| {
            let mut data = decode_string(s).unwrap().data().to_vec();
            data[1] = 2;
            encode_5bit_to_string(&data).unwrap()
        })
        .collect()
}

/// `me` with `args` and `stdin`: (exit, stdout, stderr).
fn me(args: &[&str], stdin: &str) -> (i32, String, String) {
    let out = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Ruled 12-22: `sysw pack` refuses every fault, and writes nothing.
#[test]
fn versioning_me_pack_refuses() {
    for (id, strings, sentence) in faults() {
        let records: Vec<&str> = strings.iter().map(String::as_str).collect();
        let (code, err, written) = pack(&records);
        let want = format!("me: record 0, as given {R}: {sentence}\n");
        assert!(err.ends_with(&want), "{id}: wanted {want:?}, got {err}");
        assert_eq!(code, 2, "{id}: {err}");
        assert!(!written, "{id} wrote a file");
    }
}

/// Ruled 12-22: `bundle` refuses every fault with the sentence alone (it does
/// not count records).
#[test]
fn versioning_me_bundle_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("manifest.json");
    let manifest_arg = manifest.to_str().unwrap();
    for (id, strings, sentence) in faults() {
        let (code, out, err) = me(
            &["bundle", "--manifest", manifest_arg],
            &(strings.join("\n") + "\n"),
        );
        assert_eq!(err, format!("me: {sentence}\n"), "{id}");
        assert_eq!(code, 2, "{id}: {err}");
        assert!(out.is_empty(), "{id}: {out}");
        assert!(!manifest.exists(), "{id} wrote a file");
    }
}

/// Ruled 12-22: `ndef` (and bare `me`) refuses a single string with a fault.
/// A lone chunk of a set cannot show a fault of the set, so only the faults one
/// string carries are here. Capital letters are read as before, then the
/// version.
#[test]
fn versioning_me_ndef_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("out.ndef");
    let blob_arg = blob.to_str().unwrap();
    let mut cases = Vec::new();
    for (id, strings, sentence) in faults() {
        if [
            "md1-version-2-single",
            "md1-field-4-single",
            "mr1-version-2-single",
        ]
        .contains(&id.as_str())
        {
            cases.push((id, strings[0].clone(), sentence));
        } else if ["mk1-version-1-set", "mk1-type-2", "mt1-version-2-set"].contains(&id.as_str()) {
            cases.push((format!("{id}[0]"), strings[0].clone(), sentence));
        }
    }
    let (strings, sentence) = row("md1-version-2-single");
    cases.push((
        "capitals".into(),
        strings[0].to_uppercase(),
        sentence.to_string(),
    ));
    assert_eq!(cases.len(), 7);
    for (id, string, sentence) in cases {
        for args in [&["ndef", "--out", blob_arg][..], &["--out", blob_arg]] {
            let (code, out, err) = me(args, &format!("{string}\n"));
            assert_eq!(err, format!("me: {sentence}\n"), "{id} {args:?}");
            assert_eq!(code, 2, "{id}: {err}");
            assert!(out.is_empty(), "{id}: {out}");
            assert!(!blob.exists(), "{id} wrote a file");
        }
    }
}

/// Ruled 12-22: `seal` refuses every fault, in either list, and writes
/// nothing. The record is counted in its own list, as `seal` counts.
#[test]
fn versioning_me_seal_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("out.uf2");
    let blob_arg = blob.to_str().unwrap();
    for (id, strings, sentence) in faults() {
        let want = format!("me: record 0, as given {R}: {sentence}\n");
        let mut public = vec!["seal", "--out", blob_arg];
        for s in &strings {
            public.extend(["--plaintext", s]);
        }
        let secret = strings.join("\n") + "\n";
        for (list, args, stdin) in [
            ("public", public, ""),
            ("secret", vec!["seal", "--out", blob_arg], secret.as_str()),
        ] {
            let (code, _, err) = me(&args, stdin);
            assert_eq!(err, want, "{id} {list}");
            assert_eq!(code, 2, "{id} {list}: {err}");
            assert!(!blob.exists(), "{id} {list} wrote a file");
        }
    }
}

/// Ruled 12-22: `hash` counts records and takes cards, so it refuses in the
/// same form.
#[test]
fn versioning_me_hash_refuses() {
    for (id, strings, sentence) in faults() {
        let mut args = vec!["hash", "--unsealed"];
        args.extend(strings.iter().map(String::as_str));
        let (code, out, err) = me(&args, "");
        let want = format!("me: record 0, as given {R}: {sentence}\n");
        assert_eq!(err, want, "{id}");
        assert_eq!(code, 2, "{id}: {err}");
        assert!(out.is_empty(), "{id}: {out}");
    }
}

/// An unsealed payload as a writer before this rule made it.
fn old_payload(records: &[String]) -> Vec<u8> {
    use mnemonic_engrave::sysw::wire::Header;
    let body = records.join("\n").into_bytes();
    let header = Header {
        pub_len: body.len() as u32,
        ..Default::default()
    };
    let mut blob = header.encode().to_vec();
    blob.extend_from_slice(&body);
    blob
}

/// Ruled 12-22: `sysw show` still shows a payload that holds an unread card,
/// prints the sentence on each of its records, and keeps its exit code.
#[test]
fn versioning_me_show_names() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("old.bin");
    for (id, strings, sentence) in faults() {
        std::fs::write(&blob, old_payload(&strings)).unwrap();
        let (code, out, err) = me(&["sysw", "show", blob.to_str().unwrap()], "");
        assert_eq!(code, 0, "{id}: {err}");
        for i in 0..strings.len() {
            let start = format!("public record {i}: ");
            let line = out
                .lines()
                .find(|l| l.starts_with(&start))
                .unwrap_or_else(|| panic!("{id}: no line for record {i} in {out}"));
            // A note may have its own words before the sentence, none after.
            assert!(
                line.ends_with(&sentence),
                "{id}: wanted {sentence:?} at the end of {line:?}"
            );
        }
    }
}

/// The `mr1` content version has the reason the device gives it.
#[test]
fn versioning_me_mr_content_version() {
    use mnemonic_engrave::sysw::mr::{check_sets, check_string};
    let (strings, _) = row("mr1-content-version-2");
    let mut records: Vec<String> = strings.iter().map(|s| s.to_string()).collect();
    for r in &records {
        assert!(check_string(r).is_ok(), "the strings say version 1: {r}");
    }
    for _ in 0..2 {
        let refusal = check_sets(&records).unwrap_err();
        assert_eq!(refusal.reason.name(), "MR_VERSION");
        records.reverse();
    }
    let ok: Vec<String> = row("mr1-ok-two-chunks")
        .0
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert!(check_sets(&ok).is_ok());
}

/// Guard: a card that is damaged or incomplete, with none of the faults, keeps
/// the text and the exit code it had.
#[test]
fn versioning_me_damaged_keeps_today() {
    let unplaced = format!(
        "me: record 0, as given {R} is not a form this container can place: not a BIP-39 \
         mnemonic, not an md1/mk1/mr1/ms1/mt1 string, and not a `text:`/`pass:`/`tx:`/`key:`/\
         `hash:`/`now:`/`phrase:` record. Addresses are not classifiable here, and neither is \
         a wallet descriptor `me` refuses — see sysw::classify\n"
    );
    let (ok, _) = row("md1-ok-pkh");
    let mut damaged = ok[0].to_string();
    let last = if damaged.pop() == Some('q') { 'p' } else { 'q' };
    damaged.push(last);
    let (capitals, _) = row("md1-version-2-single");
    for r in [damaged, capitals[0].to_uppercase()] {
        let (code, err, written) = pack(&[&r]);
        assert_eq!(err, unplaced, "{r}");
        assert_eq!((code, written), (2, false), "{r}: {err}");
    }
    let unconfirmed = format!(
        "me: record 0, as given {R}: an md1/mk1 this tool could not decode; the device will \
         treat it as a SECRET\n"
    );
    // One chunk of a set cannot show the set's fault.
    for id in ["mk1-content-version-1", "md1-field-4-set"] {
        let (strings, _) = row(id);
        let (code, err, written) = pack(&strings[..1]);
        assert!(err.contains(&unconfirmed), "{id}: {err}");
        assert_eq!((code, written), (0, true), "{id}: {err}");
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

/// `strings` with the chunk-set id of the strings of `mk1-ok-set`, the checksum
/// written again by the codec.
fn with_mk1_ok_set_id(strings: &[String]) -> Vec<String> {
    use mk_codec::string_layer::{bch::encode_5bit_to_string, decode_string};
    let id = decode_string(row("mk1-ok-set").0[0]).unwrap().data()[2..6].to_vec();
    strings
        .iter()
        .map(|s| {
            let mut data = decode_string(s).unwrap().data().to_vec();
            data[2..6].copy_from_slice(&id);
            encode_5bit_to_string(&data).unwrap()
        })
        .collect()
}

/// `records` through `sysw pack`, and through `seal` in each list and split
/// across the two: each is refused with `sentence` and writes nothing.
fn refused_by_pack_and_seal(id: &str, records: &[String], sentence: &str) {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("out.uf2");
    let blob_arg = blob.to_str().unwrap();
    let want = format!("{R}: {sentence}\n");
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let (code, err, written) = pack(&refs);
    assert!(
        err.ends_with(&want),
        "{id} pack: wanted {want:?}, got {err}"
    );
    assert_eq!(code, 2, "{id} pack: {err}");
    assert!(!written, "{id} pack wrote a file");
    // `public` records come by `--plaintext`, the rest by stdin.
    for public in [0, records.len(), 1, records.len() - 1] {
        let mut args = vec!["seal", "--out", blob_arg];
        for s in &refs[..public] {
            args.extend(["--plaintext", s]);
        }
        let stdin: String = refs[public..].iter().map(|s| format!("{s}\n")).collect();
        let (code, _, err) = me(&args, &stdin);
        assert!(err.ends_with(&want), "{id} seal {public}: got {err}");
        assert_eq!(code, 2, "{id} seal {public}: {err}");
        assert!(!blob.exists(), "{id} seal {public} wrote a file");
    }
}

/// A card with a string given twice is refused as the card alone is, whatever
/// else is given with it.
#[test]
fn versioning_me_repeated_string_refuses() {
    for (id, strings, sentence) in faults() {
        let c0 = strings[0].clone();
        let other = if id.starts_with("mk1") {
            row("md1-ok-seven-leaves").0[0]
        } else {
            row("mk1-ok-set").0[0]
        };
        let with = |head: &[&str], tail: &[String]| -> Vec<String> {
            head.iter()
                .map(|s| s.to_string())
                .chain(tail.iter().cloned())
                .collect()
        };
        let upper = c0.to_ascii_uppercase();
        let dashed = format!("{}-{}", &c0[..8], &c0[8..]);
        let each: Vec<String> = strings
            .iter()
            .flat_map(|s| [s.clone(), s.clone()])
            .collect();
        for (shape, records) in [
            ("first twice", with(&[&c0], &strings)),
            ("each twice", each),
            ("first thrice", with(&[&c0, &c0], &strings)),
            ("capitals copy", with(&[&upper], &strings)),
            ("dashed copy", with(&[&dashed], &strings)),
            ("another set between", with(&[&c0, other], &strings)),
        ] {
            refused_by_pack_and_seal(&format!("{id}, {shape}"), &records, &sentence);
        }
    }
}

/// A good set and a faulty set with one chunk-set id, so one index has two
/// strings: refused in either order and interleaved.
#[test]
fn versioning_me_same_set_id_refuses() {
    let owned = |id: &str| -> Vec<String> { row(id).0.iter().map(|s| s.to_string()).collect() };
    let md = (
        owned("md1-ok-seven-leaves"),
        owned("md1-content-version-2"),
        row("md1-content-version-2").1,
    );
    let mk = (
        owned("mk1-ok-set"),
        with_mk1_ok_set_id(&owned("mk1-content-reserved-1")),
        row("mk1-content-reserved-1").1,
    );
    for (id, (good, bad, sentence)) in [("md1", md), ("mk1", mk)] {
        let good_first = [good.clone(), bad.clone()].concat();
        let bad_first = [bad.clone(), good.clone()].concat();
        let interleaved: Vec<String> = good
            .iter()
            .zip(&bad)
            .flat_map(|(g, b)| [g.clone(), b.clone()])
            .collect();
        for (shape, records) in [
            ("good first", good_first),
            ("faulty first", bad_first),
            ("interleaved", interleaved),
        ] {
            refused_by_pack_and_seal(&format!("{id}, {shape}"), &records, sentence);
        }
    }
}

/// Guard: a good card with a string given twice keeps the verdict it had.
#[test]
fn versioning_me_good_repeated_string_keeps_today() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("out.uf2");
    let blob_arg = blob.to_str().unwrap();
    for (id, pack_code, seal_code) in [
        ("md1-ok-seven-leaves", 0, 0),
        ("mk1-ok-set", 0, 0),
        // A second copy of one mr1 chunk is a set rule, not a fault, and
        // `seal` takes no mr1 and no mt1.
        ("mr1-ok-two-chunks", 2, 2),
        ("mt1-ok-set", 0, 2),
    ] {
        let strings = row(id).0;
        let mut records = vec![strings[0]];
        records.extend(&strings);
        let (code, err, written) = pack(&records);
        assert_eq!((code, written), (pack_code, pack_code == 0), "{id}: {err}");
        let stdin = records.join("\n") + "\n";
        let (code, _, err) = me(&["seal", "--out", blob_arg], &stdin);
        assert_eq!(code, seal_code, "{id} seal: {err}");
        let _ = std::fs::remove_file(&blob);
    }
}

/// R22: `me bundle` refuses an unread `md1`, single or set, in the codec's
/// words. Asked of `run_bundle`: the binary refuses these before it gets there.
#[test]
fn versioning_me_bundle_unread() {
    for id in [
        "md1-version-2-single",
        "md1-version-2-set",
        "md1-field-4-single",
        "md1-field-4-set",
        "md1-content-version-2",
    ] {
        let (strings, sentence) = row(id);
        let err = mnemonic_engrave::bundle::run_bundle(&(strings.join("\n") + "\n")).expect_err(id);
        assert_eq!(err.to_string(), sentence, "{id}");
        assert_eq!(err.exit_code(), 2, "{id}");
    }
}
