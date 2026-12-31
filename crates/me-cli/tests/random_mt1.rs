//! Signed transactions of many script kinds, whole and damaged, against what Bitcoin
//! Core said of each. The fixture is a small stored form of a random comparison, so
//! no node is needed here.

use assert_cmd::Command;
use mnemonic_engrave::sysw::{mt, tx};
use serde_json::Value;

fn cases() -> Vec<Value> {
    let v: Value = serde_json::from_str(include_str!("vectors/mt1_random_cases_v1.json")).unwrap();
    v["cases"].as_array().unwrap().clone()
}

fn texts(v: &Value) -> Vec<String> {
    let all = v.as_array().unwrap().iter();
    all.map(|s| s.as_str().unwrap().to_owned()).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .concat()
}

fn flat(b: &[u8]) -> String {
    let s = String::from_utf8_lossy(b);
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `pack` of these records: the exit code, stderr, the container if one was written,
/// and what `show` prints of it.
fn pack(records: &[String], parents: &[String]) -> (i32, String, Option<Vec<u8>>, String) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let mut c = Command::cargo_bin("me").unwrap();
    c.args(["sysw", "pack", "--no-passphrase", "--out"])
        .arg(&out);
    for (i, p) in parents.iter().enumerate() {
        let file = dir.path().join(format!("parent{i}"));
        std::fs::write(&file, p).unwrap();
        c.arg("--parent").arg(file);
    }
    let o = c.write_stdin(records.join("\n")).output().unwrap();
    let blob = std::fs::read(&out).ok();
    let mut shown = String::new();
    if blob.is_some() {
        let mut c = Command::cargo_bin("me").unwrap();
        let o = c.args(["sysw", "show"]).arg(&out).output().unwrap();
        assert_eq!(o.status.code(), Some(0));
        shown = flat(&o.stdout);
    }
    (o.status.code().unwrap(), flat(&o.stderr), blob, shown)
}

fn holds(blob: &[u8], record: &str) -> bool {
    blob.windows(record.len()).any(|w| w == record.as_bytes())
}

#[test]
fn a_whole_set_is_packed_as_the_transaction_that_core_decoded() {
    let mut seen = 0;
    for case in cases().iter().filter(|c| c["damage"].is_null()) {
        let strings = texts(&case["strings"]);
        let parents = texts(&case["parents"]);
        let raw = case["hex"].as_str().unwrap();
        let core = &case["core"];
        let (txid, wtxid) = (
            core["txid"].as_str().unwrap(),
            core["wtxid"].as_str().unwrap(),
        );
        let (size, inputs, outputs) = (&core["size"], &core["inputs"], &core["outputs"]);

        // The bytes, byte for byte, and what `me` reads in them.
        let records: Vec<String> = parents
            .iter()
            .map(|p| {
                let bare = tx::without_witnesses(&unhex(p)).unwrap();
                format!("parent:{}", hex(&bare))
            })
            .collect();
        let (bytes, summary) =
            mt::decode_confirmed(&strings, &tx::Parents::of(&records)).expect("confirms");
        assert_eq!(hex(&bytes), raw);
        assert_eq!(summary.txid_display, txid);
        assert_eq!(summary.wtxid_display, wtxid);
        assert_eq!(&Value::from(summary.size), size);
        assert_eq!(&Value::from(summary.inputs), inputs);
        assert_eq!(&Value::from(summary.outputs), outputs);

        // The strings as `mt` gave them.
        let (code, err, blob, shown) = pack(&strings, &parents);
        assert_eq!(code, 0, "{err}");
        let blob = blob.unwrap();
        assert!(strings.iter().all(|s| holds(&blob, s)));
        let line = format!(
            "mt set {}: txid {txid} — {size} bytes, {inputs} input(s), {outputs} output(s), \
             {} string(s)",
            &wtxid[..5],
            strings.len()
        );
        assert!(shown.contains(&line), "{shown}");

        // The same transaction as a `tx:` record.
        let (code, err, blob, shown) = pack(&[format!("tx:{raw}")], &parents);
        assert_eq!(code, 0, "{err}");
        assert!(holds(&blob.unwrap(), &format!("tx:{raw}")));
        let line = format!("txid {txid}, {size} bytes");
        assert!(shown.contains(&line), "{shown}");
        seen += 1;
    }
    assert!(seen >= 4, "{seen}");
}

#[test]
fn a_damaged_set_is_never_packed_and_the_refusal_says_why() {
    let mut seen = 0;
    for case in cases().iter().filter(|c| !c["damage"].is_null()) {
        let (code, err, blob, _) = pack(&texts(&case["strings"]), &texts(&case["parents"]));
        let damage = case["damage"].as_str().unwrap();
        assert_eq!(Value::from(code), case["exit"], "{damage}: {err}");
        assert!(blob.is_none(), "{damage}");
        let words = case["words"].as_str().unwrap();
        assert!(err.contains(words), "{damage}: {err}");
        seen += 1;
    }
    assert_eq!(seen, 10);
}
