//! `sysw pack --parent` and the `parent:` record: the empty input that spends a
//! pay-to-anchor output, told apart from an input that nobody signed. The pair in the
//! fixture is one that Bitcoin Core accepted as a package (`mt-cli` holds a copy).

use assert_cmd::Command;
use std::path::PathBuf;

struct Pair {
    dir: tempfile::TempDir,
    parent: String,
    bare: String,
    parent_txid: String,
    payment: String,
    strings: String,
}

impl Pair {
    fn new() -> Self {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("vectors/anchor_parent_v1.json")).unwrap();
        let s = |k: &str| v[k].as_str().unwrap().to_owned();
        let strings = v["strings"].as_array().unwrap().iter();
        let strings: Vec<&str> = strings.map(|s| s.as_str().unwrap()).collect();
        Self {
            dir: tempfile::tempdir().unwrap(),
            parent: s("parent"),
            bare: s("parent_without_witness"),
            parent_txid: s("parent_txid"),
            payment: s("payment"),
            strings: strings.join("\n"),
        }
    }

    fn file(&self, name: &str, body: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        std::fs::write(&path, body).unwrap();
        path
    }

    /// `pack` of these records with a file of `parent` for each `--parent`: the exit
    /// code, stderr on one line, and what `show` prints of the payload.
    fn pack(&self, records: &str, parents: &[&str], more: &[&str]) -> (i32, String, String) {
        let out = self.dir.path().join("p.bin");
        let _ = std::fs::remove_file(&out);
        let mut c = Command::cargo_bin("me").unwrap();
        c.args(["sysw", "pack", "--no-passphrase", "--out"])
            .arg(&out);
        for (i, p) in parents.iter().enumerate() {
            c.arg("--parent").arg(self.file(&format!("parent{i}"), p));
        }
        let o = c
            .args(more)
            .write_stdin(records.to_owned())
            .output()
            .unwrap();
        let code = o.status.code().unwrap();
        assert_eq!(out.exists(), code == 0, "written only when it is packed");
        let shown = if code == 0 {
            let mut c = Command::cargo_bin("me").unwrap();
            let o = c.args(["sysw", "show"]).arg(&out).output().unwrap();
            String::from_utf8(o.stdout).unwrap()
        } else {
            String::new()
        };
        let err = String::from_utf8(o.stderr).unwrap();
        (code, flat(&err), flat(&shown))
    }

    fn tx(&self) -> String {
        format!("tx:{}", self.payment)
    }
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

const PROVED: &str = "input 0 spends a pay-to-anchor output and needs no signature: a \
`parent:` record here proves it";

const KEEP_IT: &str = "keep the parent too, signed, until it is in a block";

#[test]
fn a_parent_lets_the_spend_of_its_anchor_through() {
    let p = Pair::new();
    for records in [p.strings.clone(), p.tx()] {
        let (code, err, _) = p.pack(&records, &[], &[]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("made that output with --parent"), "{err}");
        // Signed or not, and in either case of hex.
        for parent in [&p.parent, &p.bare, &p.parent.to_uppercase()] {
            let (code, err, shown) = p.pack(&records, &[parent], &["--expect", "transaction"]);
            assert_eq!(code, 0, "{err}");
            assert!(shown.contains(PROVED), "{shown}");
            for said in [&err, &shown] {
                assert!(said.contains(KEEP_IT), "{said}");
            }
            assert!(!shown.contains("UNSIGNED"), "{shown}");
            let line = "parent transaction (parent:), 95 bytes, not cut";
            assert!(err.contains(line), "{err}");
            assert!(shown.contains("no plate is cut from it"), "{shown}");
        }
    }
}

/// What the device gets is the record without witnesses, once.
#[test]
fn the_record_is_the_same_from_a_file_and_by_hand() {
    let p = Pair::new();
    let by_hand = format!("{}\nparent:{}", p.tx(), p.bare);
    let (code, err, from_hand) = p.pack(&by_hand, &[], &[]);
    assert_eq!(code, 0, "{err}");
    let (_, _, from_file) = p.pack(&p.tx(), &[&p.parent, &p.bare], &[]);
    assert_eq!(from_hand, from_file);
    let (code, _, both) = p.pack(&by_hand, &[&p.parent], &[]);
    assert_eq!((code, &both), (0, &from_hand));
}

/// Both payments of the package in one payload: the first is cut too.
#[test]
fn the_parent_can_be_cut_beside_it() {
    let p = Pair::new();
    let both = format!("{}\ntx:{}", p.strings, p.parent);
    let (code, err, shown) = p.pack(&both, &[&p.parent], &[]);
    assert_eq!(code, 0, "{err}");
    assert!(shown.contains("raw signed transaction"), "{shown}");
    // It is not evidence by itself: the device reads `parent:` records only.
    let (code, _, _) = p.pack(&both, &[], &[]);
    assert_eq!(code, 2);
}

#[test]
fn an_unsigned_input_is_still_refused() {
    let p = Pair::new();
    // The witness of input 1 is taken away, so the whole payment is bare.
    let bare = |hex: &str| {
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let bare = mnemonic_engrave::sysw::tx::without_witnesses(&bytes).unwrap();
        bare.iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .concat()
    };
    let unsigned = format!("tx:{}", bare(&p.payment));
    let (code, err, _) = p.pack(&unsigned, &[&p.parent], &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("whose input 1 is not fully signed"), "{err}");
    let (code, err, _) = p.pack(&unsigned, &[&p.parent], &["--expect", "transaction"]);
    assert_eq!(code, 1, "{err}");
    // Output 0 of the same parent is no anchor.
    let id = &p.payment[14..78];
    let other = p
        .tx()
        .replacen(&format!("{id}01000000"), &format!("{id}00000000"), 1);
    assert_ne!(other, p.tx());
    let (code, err, _) = p.pack(&other, &[&p.parent], &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("whose input 0 is not fully signed"), "{err}");
}

/// The id is what binds: one changed digit is another transaction.
#[test]
fn a_changed_parent_proves_nothing() {
    let p = Pair::new();
    // The amount of the anchor, 0 sat, becomes 1.
    let changed = p.bare.replacen(
        "00000000000000000451024e73",
        "01000000000000000451024e73",
        1,
    );
    assert_ne!(changed, p.bare);
    let wanted = format!(
        "me: input 0 spends output 1 of the transaction {}, and no `parent:` record here \
         shows that output to be a pay-to-anchor one.",
        p.parent_txid
    );
    for records in [p.tx(), p.strings.clone()] {
        let (code, err, _) = p.pack(&records, &[&changed], &[]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("input 0 is not fully signed"), "{err}");
        assert_eq!(err.matches(&wanted).count(), 1, "{err}");
        // No parent was given: the refusal alone says how.
        let (code, err, _) = p.pack(&records, &[], &[]);
        assert_eq!(code, 2, "{err}");
        assert!(!err.contains("spends output 1"), "{err}");
    }
}

/// No node takes a transaction that names one output twice.
#[test]
fn one_anchor_settles_one_input() {
    let p = Pair::new();
    // Version, two inputs, one output, lock time.
    let (inputs, rest) = p.payment[14..].split_at(164);
    let (anchor, output) = (&inputs[..82], &rest[..64]);
    let once = format!("tx:0300000001{anchor}{output}00000000");
    let (code, err, _) = p.pack(&once, &[&p.parent], &[]);
    assert_eq!(code, 0, "{err}");
    let twice = format!("tx:0300000002{anchor}{anchor}{output}00000000");
    let (code, err, _) = p.pack(&twice, &[&p.parent], &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("whose input 1 is not fully signed"), "{err}");
    let want = "input 1 spends an output that an input before it spends too, which no node takes";
    assert!(err.contains(want), "{err}");
}

/// The id of a parent with a legacy or nested segwit input changes when it is signed.
#[test]
fn a_parent_that_is_not_signed_is_warned_of() {
    let p = Pair::new();
    let warning = format!(
        "me: warning: the --parent transaction {} is perhaps not signed: its input 0 is empty.",
        p.parent_txid
    );
    // Once, though the file is given twice.
    let (code, err, _) = p.pack(&p.tx(), &[&p.bare, &p.bare], &[]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(err.matches(&warning).count(), 1, "{err}");
    let (code, err, _) = p.pack(&p.tx(), &[&p.parent], &[]);
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("perhaps not signed"), "{err}");
}

/// `--out` would replace the only signed copy of the parent.
#[test]
fn the_parent_is_never_the_output() {
    let p = Pair::new();
    let parent = p.file("signed", &p.parent);
    let link = p.dir.path().join("link");
    std::fs::hard_link(&parent, &link).unwrap();
    for out in [&parent, &link] {
        let o = Command::cargo_bin("me")
            .unwrap()
            .args(["sysw", "pack", "--no-passphrase", "--parent"])
            .arg(&parent)
            .arg("--out")
            .arg(out)
            .write_stdin(p.tx())
            .output()
            .unwrap();
        let err = flat(&String::from_utf8(o.stderr).unwrap());
        assert_eq!(o.status.code(), Some(8), "{err}");
        let want = "the --out file and a --parent file are the same file";
        assert!(err.contains(want), "{err}");
        assert_eq!(std::fs::read_to_string(&parent).unwrap(), p.parent);
    }
}

#[test]
fn a_parent_that_nothing_needs_is_refused() {
    let p = Pair::new();
    let signed = format!("tx:{}", p.parent);
    let (code, err, _) = p.pack(&signed, &[&p.parent], &[]);
    assert_eq!(code, 2, "{err}");
    let want = "record 1 (records count from 0; those of --parent stand last) is a parent";
    assert!(err.contains(want), "{err}");
    let (code, err, _) = p.pack(&p.strings, &[&p.parent, &p.payment], &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("record 7 (records count from 0"), "{err}");
}

#[test]
fn a_parent_record_holds_one_bare_transaction() {
    let p = Pair::new();
    for (body, why) in [
        (p.parent.clone(), "holds witnesses"),
        (
            p.bare[2..].to_owned(),
            "are not one serialized Bitcoin transaction",
        ),
        (p.bare.to_uppercase(), "is not lowercase hex"),
        (String::new(), "are not one serialized Bitcoin transaction"),
    ] {
        let (code, err, _) = p.pack(&format!("{}\nparent:{body}", p.tx()), &[], &[]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains(why) || err.contains("input 0"), "{why}: {err}");
        let (code, err, _) = p.pack(&format!("parent:{body}"), &[], &[]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains(why), "{why}: {err}");
    }
}

#[test]
fn a_bad_parent_file_is_refused() {
    let p = Pair::new();
    for body in ["", "tx", &p.strings, &format!("{0}{0}", p.bare)] {
        let (code, err, _) = p.pack(&p.tx(), &[body], &[]);
        assert_eq!(code, 2, "{err}");
        let want = "the --parent file is not one raw transaction in hex";
        assert!(err.contains(want), "{err}");
    }
    let (code, err, _) = p.pack(&p.tx(), &[], &["--parent", "/nonexistent/parent"]);
    assert_eq!(code, 32, "{err}");
    assert!(err.contains("cannot read the --parent file"), "{err}");
    let (code, err, _) = p.pack(&p.tx(), &[], &["--parent", "-"]);
    assert_eq!(code, 64, "{err}");
    assert!(err.contains("--parent takes a file"), "{err}");
}

/// A parent holds its signatures, so argv is no place for one: whatever the body is.
#[test]
fn a_parent_record_on_argv_is_refused() {
    let p = Pair::new();
    for body in [&p.bare, &p.parent, "zz"] {
        let o = Command::cargo_bin("me")
            .unwrap()
            .args(["sysw", "pack", "--no-passphrase"])
            .arg(format!("parent:{body}"))
            .output()
            .unwrap();
        let err = flat(&String::from_utf8(o.stderr).unwrap());
        assert_eq!(o.status.code(), Some(8), "{err}");
        // `me` looks at every argument before it reads them; one that is no good record
        // is seen when the records are judged.
        let first = err.contains("BEARER material");
        let second =
            err.contains("is a `parent:` record on ARGV") && err.contains("--parent parent.hex");
        assert!(first || second, "{err}");
        assert!(!err.contains(body), "{err}");
    }
}
