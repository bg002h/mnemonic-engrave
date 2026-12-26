//! Rows for find F2 of the promise hunt: `--as descriptor` writes the path it
//! shows the address of, says so, and says when the record fits no plate.

use bitcoin::bip32::{ChildNumber, Xpub};
use bitcoin::secp256k1::Secp256k1;

/// BIP-84's published account key and its first receive and change addresses.
const ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
const RECEIVE_0: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
const CHANGE_0: &str = "bc1q8c6fshw2dlwun7ekn9qwf37cu2rn755upcp6el";
const RECEIVE_1: &str = "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g";

const TAIL: &str = "/<0;1>/*";
const ADDED: &str = "your input names no path after key";
const NO_PLATE: &str = "too long for any descriptor plate";
const MAY_NOT_FIT: &str = "The device may refuse it as too large for one plate";

/// The key of [`ZPUB`] as an xpub or tpub, made different by `n`.
fn key(test: bool, n: u8) -> String {
    let mut k: Xpub = xpub().parse().unwrap();
    k.chain_code = [n; 32].into();
    if test {
        k.network = bitcoin::NetworkKind::Test;
    }
    k.to_string()
}

/// [`ZPUB`] with the version bytes of an xpub.
fn xpub() -> String {
    let mut b = bitcoin::base58::decode_check(ZPUB).unwrap();
    b[..4].copy_from_slice(&[0x04, 0x88, 0xb2, 0x1e]);
    bitcoin::base58::encode_check(&b)
}

struct Packed {
    record: String,
    err: String,
}

impl Packed {
    /// The words after this label in the identification block.
    fn shown(&self, label: &str) -> &str {
        let line = self.err.lines().find_map(|l| {
            l.trim_start_matches("me: ")
                .trim_start()
                .strip_prefix(label)
        });
        line.unwrap_or_else(|| panic!("no {label:?} in\n{}", self.err))
            .trim()
    }
}

/// `me sysw pack --as FORM` on this document.
fn run(form: &str, document: &str) -> (Option<i32>, String, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let (doc, bin) = (dir.path().join("in.txt"), dir.path().join("p.bin"));
    std::fs::write(&doc, document).unwrap();
    let out = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase", "--as", form, "--in"])
        .arg(&doc)
        .arg("--out")
        .arg(&bin)
        .output()
        .unwrap();
    let records = std::fs::read(&bin)
        .map(|b| {
            mnemonic_engrave::sysw::open(&b, None)
                .unwrap()
                .public
                .clone()
        })
        .unwrap_or_default();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code(), err, records)
}

fn pack(document: &str) -> Packed {
    let (code, err, records) = run("descriptor", document);
    assert_eq!(code, Some(0), "{document}\n{err}");
    assert_eq!(records.len(), 1, "{err}");
    Packed {
        record: records[0].clone(),
        err,
    }
}

fn with_checksum(body: &str) -> String {
    let sum = mnemonic_engrave::descriptor::checksum::compute(body).unwrap();
    format!("{body}#{sum}")
}

/// Every form with a bare key: the record is the input with the path after each
/// key, it is the text shown, and one line names the keys.
#[test]
fn hunt_f2_a_bare_key_gets_the_shown_path_written() {
    let (a, b) = (
        key(false, 1),
        format!("[4bbaa801/48h/0h/0h/2h]{}", key(false, 2)),
    );
    for form in [
        "wpkh({A})",
        "pkh({A})",
        "sh(wpkh({A}))",
        "tr({A})",
        "wsh(sortedmulti(2,{A},{B}))",
        "sh(wsh(sortedmulti(2,{A},{B})))",
        "sh(sortedmulti(2,{A},{B}))",
    ] {
        let put = |tail: &str| {
            form.replace("{A}", &format!("{a}{tail}"))
                .replace("{B}", &format!("{b}{tail}"))
        };
        let want = with_checksum(&put(TAIL));
        for document in [
            put(""),
            format!("{{\"label\":\"x\",\"descriptor\":\"{}\"}}", put("")),
        ] {
            let p = pack(&document);
            assert_eq!(p.record, want, "{form}");
            assert_eq!(p.shown("descriptor:"), p.record, "{form}");
            assert_eq!(p.err.matches(ADDED).count(), 1, "{form}\n{}", p.err);
            assert!(p.err.contains("`me` wrote `/<0;1>/*`"), "{}", p.err);
            let multi = form.contains("{B}");
            assert_eq!(p.err.contains("after keys @0 (xpub"), multi, "{}", p.err);
            assert!(
                p.err
                    .contains("receive and change addresses, as wallets do")
                    && p.err
                        .contains("means the key itself, do not use this record"),
                "{}",
                p.err
            );
            // What was written packs to itself, without the line.
            let again = pack(&p.record);
            assert_eq!(again.record, p.record);
            assert_eq!(again.shown("address 0:"), p.shown("address 0:"));
            assert_eq!(again.shown("address 1:"), p.shown("address 1:"));
            assert!(!again.err.contains(ADDED), "{}", again.err);
        }
    }
}

/// A BlueWallet file never names a path.
#[test]
fn hunt_f2_a_bluewallet_file_gets_the_path() {
    let (a, b) = (key(true, 1), key(true, 2));
    let p = pack(&format!(
        "Name: t\nPolicy: 2 of 2\nDerivation: m/48'/1'/0'/2'\nFormat: P2WSH\n\n\
         4bbaa801: {a}\n4bbaa802: {b}\n"
    ));
    let o = "48h/1h/0h/2h";
    let want = format!("wsh(sortedmulti(2,[4bbaa801/{o}]{a}{TAIL},[4bbaa802/{o}]{b}{TAIL}))");
    assert_eq!(p.record, with_checksum(&want));
    assert!(p.err.contains(ADDED), "{}", p.err);
}

/// BIP-84's own vector: the record's two chains, derived here from its text,
/// are the published receive and change addresses.
#[test]
fn hunt_f2_the_bip84_key_gives_the_published_addresses() {
    let p = pack(ZPUB);
    assert_eq!(p.shown("address 0:"), RECEIVE_0);
    assert_eq!(p.shown("address 1:"), RECEIVE_1);
    assert_eq!(p.shown("inferred wallet:"), p.record);
    let body = p.record.split('#').next().unwrap();
    assert_eq!(p.record, with_checksum(body));
    let key = body
        .strip_prefix("wpkh(")
        .and_then(|s| s.strip_suffix("/<0;1>/*)"))
        .unwrap_or_else(|| panic!("{body}"));
    let key: Xpub = key.rsplit(']').next().unwrap().parse().unwrap();
    for (chain, want) in [(0, RECEIVE_0), (1, CHANGE_0)] {
        let path = [chain, 0].map(|index| ChildNumber::Normal { index });
        let k = key.derive_pub(&Secp256k1::new(), &path).unwrap();
        let a = bitcoin::Address::p2wpkh(&k.to_pub(), bitcoin::Network::Bitcoin);
        assert_eq!(a.to_string(), want);
    }
}

/// A named path is never widened, and only the bare key of a mixture is.
#[test]
fn hunt_f2_a_named_path_keeps_its_meaning() {
    let (a, b) = (key(false, 1), key(false, 2));
    for tail in ["/0/*", "/1/*", "/*", "/<0;1>/*", "/<2;3>/*", "/<0;1>"] {
        let body = format!("wpkh({a}{tail})");
        let p = pack(&body);
        assert_eq!(p.record, with_checksum(&body));
        assert!(!p.err.contains(ADDED), "{}", p.err);

        let p = pack(&format!("wsh(sortedmulti(2,{a}{tail},{b}))"));
        let want = format!("wsh(sortedmulti(2,{a}{tail},{b}{TAIL}))");
        assert_eq!(p.record, with_checksum(&want));
        assert!(p.err.contains("after key @1 (xpub"), "{}", p.err);
        assert!(!p.err.contains("@0 (xpub"), "{}", p.err);
    }
    // Steps without `*` are one fixed key. Still refused, never widened.
    for tail in ["/0", "/0/5"] {
        let (code, err, records) = run("descriptor", &format!("wpkh({a}{tail})"));
        assert_eq!((code, records.len()), (Some(2), 0), "{err}");
    }
}

/// The md1 cards state the path too, and the line says so of them.
#[test]
fn hunt_f2_as_md1_says_it_of_the_cards() {
    let (code, err, _) = run("md1", ZPUB);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(err.matches(ADDED).count(), 1, "{err}");
    assert!(err.contains("do not use these cards"), "{err}");
}

/// A `wsh` wallet of five keys whose record is exactly `len` characters.
fn five_keys(test: bool, len: usize, tail: &str) -> String {
    let coin = if test { "1h" } else { "0h" };
    let body = |origin: &str| {
        let keys: Vec<String> = (1..=5)
            .map(|n| {
                let o = if n == 1 { origin } else { "" };
                format!("{o}{}{tail}", key(test, n))
            })
            .collect();
        format!("wsh(sortedmulti(2,{}))", keys.join(","))
    };
    let start = body("").len() + "#12345678".len();
    let steps = len - start - "[4bbaa801/48h/0h]".len();
    // `/1` is two characters; `/11` takes up an odd one.
    let odd = if steps % 2 == 1 { "/11" } else { "" };
    let pad = "/1".repeat((steps - odd.len()) / 2);
    let doc = with_checksum(&body(&format!("[4bbaa801/48h/{coin}{odd}{pad}]")));
    assert_eq!(doc.len(), len);
    doc
}

/// The limits measured with the device's own plate code (seedhammer 3f11d13).
/// `Some(true)`: no plate. `Some(false)`: `me` cannot tell. `None`: a QR fits.
#[test]
fn hunt_f2_a_record_too_long_for_a_plate_is_named() {
    for (test, len, want) in [
        (false, 653, None),
        (false, 654, Some(false)),
        (false, 674, Some(false)),
        (false, 675, Some(true)),
        (true, 653, None),
        (true, 654, Some(true)),
    ] {
        let p = pack(&five_keys(test, len, TAIL));
        assert_eq!(p.record.len(), len);
        assert_eq!(
            p.err.contains(NO_PLATE),
            want == Some(true),
            "{len}\n{}",
            p.err
        );
        assert_eq!(
            p.err.contains(MAY_NOT_FIT),
            want == Some(false),
            "{len}\n{}",
            p.err
        );
        assert_eq!(p.err.contains("`--as md1`"), want.is_some(), "{}", p.err);
        if want.is_some() {
            assert!(p.err.contains(&format!("{len} characters")), "{}", p.err);
        }
    }
}

/// `--as md1` is named as the way only where it carries the wallet.
#[test]
fn hunt_f2_no_plate_and_no_md1_is_said() {
    let keys: Vec<String> = (1..=6).map(|n| format!("{}/0/*", key(false, n))).collect();
    let p = pack(&format!("wsh(sortedmulti(2,{}))", keys.join(",")));
    assert!(p.err.contains(NO_PLATE), "{}", p.err);
    assert!(
        p.err
            .contains("`--as md1` cannot carry this wallet as written; run it to see why."),
        "{}",
        p.err
    );
}

/// Six keys that both forms carry: the way is `--as md1`, and it packs.
#[test]
fn hunt_f2_no_plate_names_md1_and_md1_packs() {
    let keys: Vec<String> = (1..=6)
        .map(|n| format!("[4bbaa80{n}/48h/0h/0h]{}", key(false, n)))
        .collect();
    let document = format!("wsh(sortedmulti(2,{}))", keys.join(","));
    let p = pack(&document);
    assert!(p.err.contains(NO_PLATE), "{}", p.err);
    assert!(p.err.contains("Use `--as md1` instead"), "{}", p.err);
    let (code, err, cards) = run("md1", &document);
    assert_eq!(code, Some(0), "{err}");
    assert!(cards.len() > 1, "{cards:?}");
}

/// `me sysw show` of a payload made before the path was written: the shown text
/// is not the record, and it says so. The advice, followed, gives a whole record.
#[test]
fn review_142_show_says_when_the_record_names_no_path() {
    const NOTE: &str = "the record in this payload is not the text above";
    let show = |record: &str| {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("old.bin");
        let blob = mnemonic_engrave::sysw::pack(vec![record.to_string()], None, 100_000);
        std::fs::write(&bin, blob.unwrap()).unwrap();
        let out = assert_cmd::Command::cargo_bin("me")
            .unwrap()
            .args(["sysw", "show"])
            .arg(&bin)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        String::from_utf8(out.stdout).unwrap()
    };
    let old = with_checksum(&format!("wpkh({})", xpub()));
    let shown = show(&old);
    assert!(shown.contains(NOTE), "{shown}");
    let text = shown
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("descriptor: "))
        .unwrap();
    let again = pack(text);
    assert_eq!(again.record, text);
    assert!(!again.err.contains(ADDED), "{}", again.err);
    assert!(!show(&again.record).contains(NOTE));
}
