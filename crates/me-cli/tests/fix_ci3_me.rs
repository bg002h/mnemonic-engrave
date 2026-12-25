//! Rows for `bh1125-e3-originless-implied-path`.
#![cfg(unix)]

use std::process::Output;
use std::str::FromStr;

use bitcoin::bip32::{ChildNumber, Xpub};
use mnemonic_engrave::descriptor::as_flag::{self, Decision};
use mnemonic_engrave::descriptor::Form;

/// A depth-3 mainnet xpub whose own child number is `0h`.
const E3_XPUB: &str = "xpub6CUGRUonZSQ4TWtTMmzXdrXDtypWKiKrhko4egpiMZbpiaQL2jkwSB1icqYh2cfDfVxdx4df189oLKnC5fSwqPfgyP3hooxujYzAu3fDVmz";

/// [`E3_XPUB`]'s key material under another header.
fn key(test: bool, depth: u8, child: u32) -> String {
    let mut k = Xpub::from_str(E3_XPUB).unwrap();
    if test {
        k.network = bitcoin::NetworkKind::Test;
    }
    k.depth = depth;
    k.child_number = ChildNumber::from_hardened_idx(child).unwrap();
    k.to_string()
}

fn pack(document: &str, extra: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("document.txt");
    std::fs::write(&path, document).unwrap();
    assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase", "--no-now"])
        .args(extra)
        .arg("--in")
        .arg(&path)
        .output()
        .unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// The paths on the md1 card `--as md1` makes, one per key.
fn card_paths(document: &str) -> Vec<String> {
    let Decision::Pack(strings) = as_flag::run(Form::Md1, document).decision else {
        panic!("{document}: did not pack");
    };
    let strings: Vec<&str> = strings.iter().map(String::as_str).collect();
    let d = if strings.len() == 1 {
        md_codec::decode::decode_md1_string(strings[0]).unwrap()
    } else {
        md_codec::chunk::reassemble(&strings).unwrap()
    };
    md_codec::canonicalize::expand_per_at_n(&d)
        .unwrap()
        .iter()
        .map(|k| {
            let steps = k.origin_path.components.iter();
            steps.fold(String::new(), |path, c| {
                path + "/" + &c.value.to_string() + if c.hardened { "h" } else { "" }
            })
        })
        .collect()
}

/// A test-network key with no `[…]` origin gets no mainnet path on a card.
#[test]
fn bh1125_e3_originless_implied_path_test_key_is_refused() {
    let tpub = key(true, 3, 0);
    for doc in [
        format!("wpkh({tpub}/<0;1>/*)"),
        format!("pkh({tpub}/<0;1>/*)"),
        format!("sh(wpkh({tpub}/<0;1>/*))"),
        format!("tr({tpub}/<0;1>/*)"),
    ] {
        let out = pack(&doc, &["--as", "md1"]);
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(2), "{doc}\n{err}");
        assert!(out.stdout.is_empty(), "{doc}: a refusal wrote bytes");
        for want in [
            "key @0 (tpub",
            "is a test-network key, but the path",
            "implied by the script; the input gave no `[…]` origin",
            "is a mainnet path (coin type 0h)",
            "write the path yourself before the key, as `[00000000/<path>]`",
        ] {
            assert!(err.contains(want), "{doc}: no {want:?} in\n{err}");
        }
        assert!(!err.contains("template:"), "{err}");
        assert!(err.contains("wallet-id: none"), "{err}");
    }
}

/// Each key of a multisig is named.
#[test]
fn bh1125_e3_originless_implied_path_multisig_names_each_key() {
    let a = key(true, 4, 2);
    let mut b = Xpub::from_str(&other_key()).unwrap();
    b.network = bitcoin::NetworkKind::Test;
    let doc = format!("wsh(sortedmulti(2,{a}/<0;1>/*,{b}/<0;1>/*))");
    let main = key(false, 4, 2);
    let good = format!("wsh(sortedmulti(2,{main}/<0;1>/*,{}/<0;1>/*))", other_key());
    let out = pack(&good, &["--as", "md1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    for want in [
        "warning: key @0 (xpub",
        "warning: key @1 (xpub",
        "`me` filled in m/48h/0h/0h/2h from the script",
    ] {
        assert!(err.contains(want), "no {want:?} in\n{err}");
    }
    assert_eq!(card_paths(&good), ["/48h/0h/0h/2h", "/48h/0h/0h/2h"]);

    let out = pack(&doc, &["--as", "md1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(out.stdout.is_empty(), "{err}");
    for want in ["key @0 (tpub", "key @1 (tpub", "`48h/0h/0h/2h`"] {
        assert!(err.contains(want), "no {want:?} in\n{err}");
    }
}

/// A second depth-4, child-`2h` mainnet key.
fn other_key() -> String {
    let mut k = Xpub::from_str(E3_XPUB).unwrap();
    k.depth = 4;
    k.child_number = ChildNumber::from_hardened_idx(2).unwrap();
    k.chain_code = bitcoin::bip32::ChainCode::from([9u8; 32]);
    k.to_string()
}

/// Where the header and the network agree, the path is filled and NAMED.
#[test]
fn bh1125_e3_originless_implied_path_filled_path_is_named() {
    let doc = format!("wpkh({E3_XPUB}/<0;1>/*)");
    let out = pack(&doc, &["--as", "md1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    for want in [
        "warning: key @0 (xpub",
        "has no `[…]` origin in your input, so `me` filled in m/84h/0h/0h from the script",
        "the md1 card states it",
        "If it differs, do not engrave these cards",
        "`[00000000/<path>]`",
    ] {
        assert!(err.contains(want), "no {want:?} in\n{err}");
    }
    assert_eq!(card_paths(&doc), ["/84h/0h/0h"]);

    // A bare key, promoted: the path comes from the key's version.
    let out = pack(E3_XPUB, &["--as", "md1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let want = "filled in m/44h/0h/0h from the key's version";
    assert!(err.contains(want), "{err}");

    // `--as descriptor` writes no path, so it says nothing of one.
    let out = pack(&doc, &["--as", "descriptor"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stderr(&out).contains("filled in"), "{}", stderr(&out));
}

/// The way the refusal gives to state the path works, and warns of nothing.
#[test]
fn bh1125_e3_originless_implied_path_written_path_packs() {
    let tpub = key(true, 3, 0);
    let doc = format!("wpkh([00000000/84h/1h/0h]{tpub}/<0;1>/*)");
    let out = pack(&doc, &["--as", "md1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(!err.contains("filled in"), "{err}");
    assert_eq!(card_paths(&doc), ["/84h/1h/0h"]);
}
