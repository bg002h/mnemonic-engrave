//! The version rule (SPEC_versioning_v0_1), part E rows that drive the `me`
//! binary. Every string comes from the shared vector file.

use assert_cmd::Command;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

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
    let digest = Sha256::digest(VECTORS.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, b| {
            write!(hex, "{b:02x}").unwrap();
            hex
        });
    assert_eq!(
        digest,
        "ab877659162df91fbe45bff4b5eea9fbe99ceb47568d317cd6328190d2ca514c"
    );
    for (format, rows) in [
        ("md1", 122),
        ("mr1", 114),
        ("mk1", 120),
        ("mt1", 65),
        ("ms1", 57),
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
        "mk1-version-0-set",
        "mk1-content-version-0",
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
        "mk1-version-0-set",
        "mk1-content-version-0",
        "mk1-content-reserved-0d",
        "mk1-tie-count-0-tied",
        "mk1-ties-descending",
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
        } else if ["mk1-version-0-set", "mk1-type-2", "mt1-version-2-set"].contains(&id.as_str()) {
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
        for (i, string) in strings.iter().enumerate() {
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
            // An unread md1 or mk1 is never called engraveable; an mt1 keeps
            // its words.
            let card = string.starts_with("md1") || string.starts_with("mk1");
            assert_eq!(
                line.contains("md1/mk1 — unconfirmed; "),
                card,
                "{id}: {line:?}"
            );
            assert!(!line.contains("does not engrave"), "{id}: {line:?}");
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
         mnemonic, not an md1/mk1/mr1/ms1/mt1 string, and not a `text:`/`pass:`/`tx:`/\
         `parent:`/`key:`/`hash:`/`now:`/`phrase:` record. Addresses are not classifiable here, and neither is \
         a wallet descriptor `me` refuses — see sysw::classify\n"
    );
    let (ok, _) = row("md1-ok-pkh");
    let mut damaged = ok[0].to_string();
    let last = if damaged.pop() == Some('q') { 'p' } else { 'q' };
    damaged.push(last);
    let (code, err, written) = pack(&[&damaged]);
    assert_eq!(err, unplaced, "{damaged}");
    assert_eq!((code, written), (2, false), "{damaged}: {err}");
    // In capitals it is the same card.
    let (capitals, sentence) = row("md1-version-2-single");
    let (code, err, written) = pack(&[&capitals[0].to_uppercase()]);
    assert_eq!(err, format!("me: record 0, as given {R}: {sentence}\n"));
    assert_eq!((code, written), (2, false), "{err}");
    let unconfirmed = format!(
        "me: record 0, as given {R}: an md1/mk1 this tool could not decode; the device will \
         treat it as a SECRET\n"
    );
    // One chunk of a set cannot show the set's fault.
    for id in ["mk1-content-version-0", "md1-field-4-set"] {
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
        (
            43,
            1,
            "me: payload: iv must be zero when nothing is encrypted\n".to_string(),
        ),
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
        let stdin: String = refs[public..].iter().flat_map(|s| [s, "\n"]).collect();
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
        with_mk1_ok_set_id(&owned("mk1-content-reserved-0d")),
        row("mk1-content-reserved-0d").1,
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

/// One `md1` chunk string with this header over `payload`.
fn md_chunk(header: &md_codec::chunk::ChunkHeader, payload: &[u8]) -> String {
    let mut w = md_codec::bitstream::BitWriter::new();
    header.write(&mut w).unwrap();
    for &b in payload {
        w.write_bits(u64::from(b), 8);
    }
    let bits = w.bit_len();
    md_codec::codex32::wrap_payload(&w.into_bytes(), bits).unwrap()
}

/// The header and payload bytes of an `md1` chunk string.
fn md_parts(s: &str) -> (md_codec::chunk::ChunkHeader, Vec<u8>) {
    let (bytes, bits) = md_codec::codex32::unwrap_string(s).unwrap();
    let mut r = md_codec::bitstream::BitReader::with_bit_limit(&bytes, bits);
    let header = md_codec::chunk::ChunkHeader::read(&mut r).unwrap();
    let payload = (0..(bits - 38) / 8)
        .map(|_| r.read_bits(8).unwrap() as u8)
        .collect();
    (header, payload)
}

/// The last chunk of `good` with an unknown field 4 after the card's content.
fn md_field_4_stray(good: &[String]) -> String {
    let refs: Vec<&str> = good.iter().map(String::as_str).collect();
    let card = md_codec::reassemble(&refs).unwrap();
    let (bytes, bits) = md_codec::encode_payload(&card).unwrap();
    let mut w = md_codec::bitstream::BitWriter::new();
    md_codec::bitstream::re_emit_bits(&mut w, &bytes, bits).unwrap();
    w.write_bits(4, 5);
    md_codec::varint::write_varint(&mut w, 8).unwrap();
    w.write_bits(0xa5, 8);
    let full = w.into_bytes();
    let before: usize = good[..good.len() - 1]
        .iter()
        .map(|s| md_parts(s).1.len())
        .sum();
    md_chunk(&md_parts(good.last().unwrap()).0, &full[before..])
}

/// `stray` (an `mr1` chunk) under the chunk-set id of `of`, checksum made
/// again. The id is bits 6 to 26 of the data symbols. `flip` changes one symbol
/// of the body, to make a second stray.
fn mr_under_the_set_id_of(stray: &str, of: &str, flip: u8) -> String {
    const ALPHABET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let symbols = |s: &str| -> Vec<u8> {
        s[3..s.len() - 13]
            .chars()
            .map(|c| ALPHABET.find(c).unwrap() as u8)
            .collect()
    };
    let (mut data, id) = (symbols(stray), symbols(of));
    for bit in 6..26 {
        let mask = 1 << (4 - bit % 5);
        data[bit / 5] = (data[bit / 5] & !mask) | (id[bit / 5] & mask);
    }
    let at = data.len() - 4;
    data[at] ^= flip;
    let mut input = md_codec::bch::hrp_expand("mr");
    input.extend_from_slice(&data);
    input.extend_from_slice(&[0; 13]);
    // `mr-codec` `MR_REGULAR_CONST`.
    let r = md_codec::bch::polymod_run(&input) ^ 0x0_85d2_1404_aee1_5059;
    let sum = (0..13).map(|i| ((r >> (5 * (12 - i))) & 31) as u8);
    let mut out = String::from("mr1");
    for v in data.iter().copied().chain(sum) {
        out.push(ALPHABET.as_bytes()[usize::from(v)] as char);
    }
    out
}

fn owned(id: &str) -> (Vec<String>, String) {
    let (strings, sentence) = row(id);
    (
        strings.iter().map(|s| s.to_string()).collect(),
        sentence.to_string(),
    )
}

/// A good card and the strays beside it: the card's id, each stray with its
/// sentence.
type Stray = (String, String);
fn stray_cases() -> Vec<(&'static str, Vec<String>, Vec<Stray>)> {
    let (md, _) = owned("md1-ok-seven-leaves");
    let (md_v, v2) = owned("md1-content-version-2");
    let (_, field4) = owned("md1-field-4-set");
    let ver = (md_v[0].clone(), v2);
    let tlv = (md_field_4_stray(&md), field4);
    let (mr, _) = owned("mr1-ok-two-chunks");
    let (mr_v, mr_v2) = owned("mr1-content-version-2");
    // The second chunk of that card is the good card's second chunk, so both
    // strays are first chunks.
    let mr_stray = |flip: u8| {
        (
            mr_under_the_set_id_of(&mr_v[0], &mr[0], flip),
            mr_v2.clone(),
        )
    };
    vec![
        ("md1 content version", md.clone(), vec![ver.clone()]),
        ("md1 unknown field", md.clone(), vec![tlv.clone()]),
        ("md1 two strays", md, vec![ver, tlv]),
        ("mr1 content version", mr.clone(), vec![mr_stray(0)]),
        ("mr1 the other stray", mr.clone(), vec![mr_stray(1)]),
        ("mr1 two strays", mr.clone(), vec![mr_stray(0), mr_stray(1)]),
    ]
}

/// `good` with the strays before it, after its first string, and after it.
/// Gives the list and where each stray sits.
fn placed(good: &[String], strays: &[Stray], at: usize) -> (Vec<String>, Vec<usize>) {
    let mut records = good.to_vec();
    for (k, (s, _)) in strays.iter().enumerate() {
        records.insert(at + k, s.clone());
    }
    (records, (at..at + strays.len()).collect())
}

fn named(records: &[String]) -> Vec<(usize, String)> {
    mnemonic_engrave::card_fault::faults(records, true)
        .into_iter()
        .map(|f| (f.record.unwrap(), f.sentence))
        .collect()
}

/// R49: only a string that is in no good card carries the fault.
#[test]
fn versioning_me_stray_is_named() {
    for (name, good, strays) in stray_cases() {
        for at in [0, 1, good.len()] {
            let (records, where_) = placed(&good, &strays, at);
            let want: Vec<(usize, String)> = where_
                .iter()
                .zip(&strays)
                .map(|(&i, (_, sentence))| (i, sentence.clone()))
                .collect();
            assert_eq!(named(&records), want, "{name}, strays at {at}");
            let refs: Vec<&str> = records.iter().map(String::as_str).collect();
            let (code, err, written) = pack(&refs);
            let end = format!("record {at}, as given {R}: {}\n", strays[0].1);
            assert!(err.ends_with(&end), "{name}, strays at {at}: {err}");
            assert_eq!((code, written), (2, false), "{name}: {err}");
        }
    }
    // One `mk1` chunk of another card with reserved bits set: no choice with it
    // passes the card's hash, so no fault is seen and the card is not blamed.
    let (mk, _) = owned("mk1-ok-set");
    let (other, reserved) = owned("mk1-content-reserved-0d");
    let other = with_mk1_ok_set_id(&other);
    for at in [0, 1, mk.len()] {
        for stray in &other {
            let (records, _) = placed(&mk, &[(stray.clone(), String::new())], at);
            assert_eq!(named(&records), [], "mk1 one stray at {at}");
        }
        // Both chunks of it are a whole faulty card.
        let strays: Vec<Stray> = other
            .iter()
            .map(|s| (s.clone(), reserved.clone()))
            .collect();
        let (records, where_) = placed(&mk, &strays, at);
        let want: Vec<(usize, String)> = where_.iter().map(|&i| (i, reserved.clone())).collect();
        assert_eq!(named(&records), want, "mk1 two strays at {at}");
    }
}

/// R49: `sysw show` puts the sentence on the stray's line alone.
#[test]
fn versioning_me_stray_show() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("old.bin");
    for (name, good, strays) in stray_cases() {
        for at in [0, 1, good.len()] {
            let (records, where_) = placed(&good, &strays, at);
            std::fs::write(&blob, old_payload(&records)).unwrap();
            let (code, out, err) = me(&["sysw", "show", blob.to_str().unwrap()], "");
            assert_eq!(code, 0, "{name}: {err}");
            for i in 0..records.len() {
                let start = format!("public record {i}: ");
                let line = out.lines().find(|l| l.starts_with(&start)).unwrap();
                match where_.iter().position(|&w| w == i) {
                    Some(k) => assert!(line.ends_with(&strays[k].1), "{name}: {line}"),
                    None => assert!(
                        strays.iter().all(|(_, s)| !line.contains(s.as_str())),
                        "{name}: the good card is blamed: {line}"
                    ),
                }
            }
        }
    }
}

/// Another string with the same header as `chunk`.
fn junk(chunk: &str, k: u8) -> String {
    use mk_codec::string_layer::{bch::encode_5bit_to_string, decode_string};
    match &chunk[..3] {
        "md1" => {
            let (header, mut payload) = md_parts(chunk);
            *payload.last_mut().unwrap() ^= k;
            md_chunk(&header, &payload)
        }
        "mk1" => {
            let mut data = decode_string(chunk).unwrap().data().to_vec();
            *data.last_mut().unwrap() ^= k;
            encode_5bit_to_string(&data).unwrap()
        }
        _ => mr_under_the_set_id_of(chunk, chunk, k),
    }
}

/// The two chunks of `card`, then other strings until the two indexes hold
/// `per_index` different strings.
fn junked(card: &[String], per_index: [u8; 2]) -> Vec<String> {
    let mut records = card.to_vec();
    for (chunk, n) in card.iter().zip(per_index) {
        records.extend((1..n).map(|k| junk(chunk, k)));
    }
    records
}

fn set_id(chunk: &str) -> u32 {
    use mnemonic_engrave::sysw::mr;
    match &chunk[..3] {
        "md1" => md_parts(chunk).0.chunk_set_id,
        "mk1" => mk_codec::string_layer::decode_string(chunk).unwrap().data()[2..6]
            .iter()
            .fold(0, |id, &v| (id << 5) | u32::from(v)),
        _ => mr::check_string(chunk).unwrap().chunk.unwrap().csid,
    }
}

/// A two-chunk faulty card of each format, with its sentence.
fn two_chunk_faults() -> Vec<(&'static str, Vec<String>, String)> {
    [
        "md1-field-4-set",
        "mk1-content-reserved-0d",
        "mr1-content-version-2",
    ]
    .into_iter()
    .map(|id| {
        let (strings, sentence) = owned(id);
        (id, strings, sentence)
    })
    .collect()
}

/// R49: the strings of one set id that make more than 256 sets are refused,
/// unread.
#[test]
fn versioning_me_too_many_sets_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("out");
    let file_arg = file.to_str().unwrap();
    for (id, card, _) in two_chunk_faults() {
        // 17 * 16 = 272.
        let records = junked(&card, [17, 16]);
        let sentence = format!(
            "too many different strings have the set id {:05x} to check them: \
             give the strings of one card at a time",
            set_id(&card[0])
        );
        let want: Vec<(usize, String)> =
            (0..records.len()).map(|i| (i, sentence.clone())).collect();
        assert_eq!(named(&records), want, "{id}");
        refused_by_pack_and_seal(id, &records, &sentence);
        let refs: Vec<&str> = records.iter().map(String::as_str).collect();
        let (_, err, _) = pack(&refs);
        let line = format!("me: record 0, as given {R}: {sentence}\n");
        assert!(err.ends_with(&line), "{id}: {err}");

        let input = records.join("\n") + "\n";
        let (code, _, err) = me(&["bundle", "--manifest", file_arg], &input);
        assert_eq!(err, format!("me: {sentence}\n"), "{id} bundle");
        assert_eq!((code, file.exists()), (2, false), "{id} bundle: {err}");
        let (code, _, err) = me(&["ndef", "--out", file_arg], &input);
        assert_eq!((code, file.exists()), (2, false), "{id} ndef: {err}");

        std::fs::write(&file, old_payload(&records)).unwrap();
        let (code, out, err) = me(&["sysw", "show", file_arg], "");
        assert_eq!(code, 0, "{id}: {err}");
        for (i, record) in records.iter().enumerate() {
            let start = format!("public record {i}: ");
            let line = out.lines().find(|l| l.starts_with(&start)).unwrap();
            assert!(line.ends_with(&sentence), "{id}: {line}");
            assert_eq!(
                line.contains("md1/mk1 — unconfirmed; "),
                !record.starts_with("mr1"),
                "{id}: {line}"
            );
        }
        std::fs::remove_file(&file).unwrap();
    }
}

/// R49: 256 sets are still read, so the faulty card is named by its own fault.
#[test]
fn versioning_me_256_sets_are_read() {
    for (id, card, sentence) in two_chunk_faults() {
        let records = junked(&card, [16, 16]);
        let first = named(&records).into_iter().next();
        assert_eq!(first, Some((0, sentence.clone())), "{id}");
        refused_by_pack_and_seal(id, &records, &sentence);
    }
}

/// R49: the sets of one set id are counted over every chunk count.
#[test]
fn versioning_me_sets_counted_over_all_counts() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("out");
    let file_arg = file.to_str().unwrap();
    let (good, _) = owned("md1-ok-seven-leaves");
    let two: Vec<String> = good[..2]
        .iter()
        .map(|s| {
            let (mut header, mut payload) = md_parts(s);
            header.count = 2;
            // Content that fails before its fields: an unknown field (T3)
            // would be named first.
            if header.index == 0 {
                payload[1..].fill(0xff);
            }
            md_chunk(&header, &payload)
        })
        .collect();
    let sentence = format!(
        "too many different strings have the set id {:05x} to check them: \
         give the strings of one card at a time",
        set_id(&good[0])
    );
    let bundle = |records: &[String]| {
        let input = records.join("\n") + "\n";
        me(&["bundle", "--manifest", file_arg], &input)
    };

    // 15 * 17 sets of two chunks and one of three: 256, so they are read.
    let mut records = good.clone();
    records.extend(junked(&two, [15, 17]));
    assert_eq!(named(&records), [], "256");
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let (code, err, written) = pack(&refs);
    assert_eq!((code, written), (0, true), "256 pack: {err}");
    let stdin = records.join("\n") + "\n";
    let (code, _, err) = me(&["seal", "--out", file_arg], &stdin);
    assert_eq!((code, file.exists()), (0, true), "256 seal: {err}");
    std::fs::remove_file(&file).unwrap();
    let (code, _, err) = bundle(&records);
    assert!(!err.contains(&sentence), "256 bundle: {err}");
    assert_eq!((code, file.exists()), (2, false), "256 bundle: {err}");

    // 16 * 16 sets of two chunks and one of three: 257.
    let mut records = good.clone();
    records.extend(junked(&two, [16, 16]));
    refused_by_pack_and_seal("counts", &records, &sentence);
    let (code, _, err) = bundle(&records);
    assert_eq!(err, format!("me: {sentence}\n"), "257 bundle");
    assert_eq!((code, file.exists()), (2, false), "257 bundle: {err}");
    let want: Vec<(usize, String)> = (0..records.len()).map(|i| (i, sentence.clone())).collect();
    assert_eq!(named(&records), want);

    // `sysw show`: the three chunks of the good card read as a card by their
    // run, and are still not called confirmed: the device reads none of them.
    std::fs::write(&file, old_payload(&records)).unwrap();
    let (code, out, err) = me(&["sysw", "show", file_arg], "");
    assert_eq!(code, 0, "{err}");
    for i in 0..records.len() {
        let line = format!("public record {i}: md1/mk1 — unconfirmed; {sentence}");
        assert!(out.lines().any(|l| l == line), "{i}: {out}");
    }
}

/// The payload of `good` cut into its three chunks at `x` and `m`.
fn cut(good: &[String], x: usize, m: usize) -> Option<Vec<String>> {
    let payload: Vec<u8> = good.iter().flat_map(|s| md_parts(s).1).collect();
    let pieces = [&payload[..x], &payload[x..m], &payload[m..]];
    // A chunk string holds at most 45 payload bytes.
    pieces.iter().all(|p| (1..=45).contains(&p.len())).then(|| {
        good.iter()
            .zip(pieces)
            .map(|(s, p)| md_chunk(&md_parts(s).0, p))
            .collect()
    })
}

/// Two cuts of one good card, so two good cards with one set id, where the set
/// made of the first and third chunk of one and the second of the other gives
/// `want`.
fn two_good_cards(want: fn(Option<md_codec::Error>) -> bool) -> (Vec<String>, Option<String>) {
    let (md, _) = owned("md1-ok-seven-leaves");
    let p: Vec<u8> = md.iter().flat_map(|s| md_parts(s).1).collect();
    for (x, m) in (1..=45).flat_map(|x| (x + 1..p.len()).map(move |m| (x, m))) {
        let Some(a) = cut(&md, x, m) else { continue };
        for (y, n) in (1..=45).flat_map(|y| (y + 1..p.len()).map(move |n| (y, n))) {
            // The payload of the mix, tried before any string is built.
            let bytes = [&p[..x], &p[y..n], &p[m..]].concat();
            if (x, m) == (y, n)
                || !want(md_codec::decode::decode_payload(&bytes, bytes.len() * 8).err())
            {
                continue;
            }
            let Some(b) = cut(&md, y, n) else { continue };
            let mixed = [a[0].as_str(), b[1].as_str(), a[2].as_str()];
            let err = md_codec::reassemble(&mixed).err();
            let sentence = err.as_ref().map(ToString::to_string);
            // No other mix has a fault of the version rule with another text.
            let other = (1..7u8).any(|pick| {
                let mix: Vec<&str> = (0..3)
                    .map(|i| if (pick >> i) & 1 == 0 { &a[i] } else { &b[i] }.as_str())
                    .collect();
                let e = md_codec::reassemble(&mix).err();
                e.is_some_and(|e| is_unread(&e) && Some(e.to_string()) != sentence)
            });
            if want(err) && !other {
                return ([a, b].concat(), sentence);
            }
        }
    }
    panic!("no such pair of cuts");
}

fn is_unread(e: &md_codec::Error) -> bool {
    matches!(
        e,
        md_codec::Error::WireVersionMismatch { .. }
            | md_codec::Error::VersionDisagrees { .. }
            | md_codec::Error::UnknownTlv { .. }
    )
}

/// R49: two good cards with one set id are written.
#[test]
fn versioning_me_two_good_cards_one_set_id() {
    let (records, _) = two_good_cards(|e| e.is_some_and(|e| !is_unread(&e)));
    assert_eq!(named(&records), []);
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let (code, err, written) = pack(&refs);
    assert_eq!((code, written), (0, true), "{err}");
}

/// R49: a set with a fault that can be laid on no string still refuses the
/// whole list.
#[test]
fn versioning_me_fault_with_no_string_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("out");
    let file_arg = file.to_str().unwrap();
    // Every string is in a good card, and one mix of them has an unknown field.
    let (records, sentence) =
        two_good_cards(|e| matches!(e, Some(md_codec::Error::UnknownTlv { .. })));
    let sentence = sentence.unwrap();
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let line = format!("me: {sentence} Give the strings of one card at a time.\n");

    let (code, err, written) = pack(&refs);
    assert!(err.ends_with(&line), "pack: {err}");
    assert_eq!((code, written), (2, false), "pack: {err}");

    let input = records.join("\n") + "\n";
    let mut public = vec!["seal", "--out", file_arg];
    for s in &refs {
        public.extend(["--plaintext", s]);
    }
    for (args, stdin) in [
        (public, ""),
        (vec!["seal", "--out", file_arg], input.as_str()),
        (vec!["bundle", "--manifest", file_arg], input.as_str()),
    ] {
        let (code, _, err) = me(&args, stdin);
        assert_eq!(err, line, "{}", args[0]);
        assert_eq!((code, file.exists()), (2, false), "{}: {err}", args[0]);
    }
    let mut args = vec!["hash", "--unsealed"];
    args.extend(&refs);
    let (code, out, err) = me(&args, "");
    assert_eq!((code, out.as_str(), err), (2, "", line.clone()));

    std::fs::write(&file, old_payload(&records)).unwrap();
    let (code, out, err) = me(&["sysw", "show", file_arg], "");
    assert_eq!(code, 0, "{err}");
    assert!(err.ends_with(&format!("me: {sentence}\n")), "show: {err}");
    assert!(
        !out.contains(&sentence),
        "a good card's line is blamed: {out}"
    );
}

#[test]
fn public_unread_seed_names_only_the_version_or_kind() {
    let dir = tempfile::tempdir().unwrap();
    let blob = dir.path().join("old.bin");
    for id in [
        "ms1-version-1-length-33",
        "ms1-version-1-length-40",
        "ms1-kind-1-length-40",
    ] {
        let (strings, sentence) = row(id);
        std::fs::write(&blob, old_payload(&[strings[0].to_owned()])).unwrap();
        let (code, out, err) = me(&["sysw", "show", blob.to_str().unwrap()], "");
        assert_eq!(code, 0);
        assert!(!out.contains(strings[0]) && !err.contains(strings[0]));
        assert!(
            out.lines()
                .any(|l| l.starts_with("public record 0: ") && l.ends_with(sentence)),
            "{id}: missing fixed version or kind refusal"
        );
    }
}
