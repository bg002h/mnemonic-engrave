//! `me bundle` says "backup needs ..." only of a set of md1 and mk1 cards that md
//! seats. `vectors/bundle_seating.json` holds sets with the verdict of md 0.27.0
//! on each (`md address MD1 --from-mk1 MK1`); `scripts/bundle-seating-table.py`
//! makes it. Published test words only.

use assert_cmd::Command;

const FLAG: &str = "--accept-coin-type-mismatch";

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn me(args: &[&str], lines: &[String]) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(format!("{}\n", lines.join("\n")))
        .output()
        .unwrap();
    Run {
        code: o.status.code(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

fn rows() -> Vec<serde_json::Value> {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/bundle_seating.json")).unwrap();
    assert_eq!(v["md"], "md 0.27.0");
    v["rows"].as_array().unwrap().clone()
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    let all = v.as_array().unwrap().iter();
    all.map(|s| s.as_str().unwrap().to_string()).collect()
}

/// The strings of a row, md1 first.
fn set(name: &str) -> Vec<String> {
    let rows = rows();
    let row = rows.iter().find(|r| r["name"] == name).expect(name);
    [strings(&row["md1"]), strings(&row["mk1"])].concat()
}

/// Every set: the verdict of `me` is md's, also with the coin-type flag.
#[test]
fn me_bundle_paths_not_compared() {
    let rows = rows();
    assert!(rows.len() > 150, "{}", rows.len());
    let mut wrong = Vec::new();
    for r in &rows {
        let input = [strings(&r["md1"]), strings(&r["mk1"])].concat();
        let seats = r["seats"].as_bool().unwrap();
        for args in [&["bundle"][..], &["bundle", FLAG][..]] {
            let got = me(args, &input);
            let backup = got.stderr.contains("me: backup needs ");
            let ok = if seats {
                got.code == Some(0) && backup && got.stdout.contains("wallet_plates")
            } else {
                got.code == Some(8) && !backup && got.stdout.is_empty()
            };
            if !ok {
                wrong.push(format!(
                    "{} {args:?}: md seats={seats}, me exit {:?}: {}",
                    r["name"],
                    got.code,
                    got.stderr.lines().last().unwrap_or("")
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The refusal of a set, whole.
fn refused(args: &[&str], lines: &[String], fact: &str, remedy: &str) {
    let got = me(args, lines);
    let want = format!(
        "me: {fact}. Nothing was written. {remedy} --accept-coin-type-mismatch does not lift this."
    );
    assert_eq!(got.code, Some(8), "{}", got.stderr);
    assert!(got.stdout.is_empty(), "{}", got.stdout);
    assert!(
        got.stderr.lines().any(|l| l == want),
        "want:\n{want}\ngot:\n{}",
        got.stderr
    );
    assert!(!got.stderr.contains("backup needs"), "{}", got.stderr);
}

const TOGETHER: &str = "the md1 card and the mk1 cards do not restore a wallet together";
const MISMATCH: &str = "Look up the fingerprint and the path of each key named here in the wallet software or, for a new wallet, on the signer. If the md1 card is wrong, make it again, and then every mk1 card for the new md1. If an mk1 card is wrong, export its key at the right path and make that mk1 card again from it, with its fingerprint and path. If an mk1 card is of another wallet, give this wallet's card.";
const ADD: &str = "Add this wallet's mk1 card for each key that has none, and run this again.";
const OTHER_WALLET: &str = "Leave out a card of another wallet: run this once for each wallet, with its own md1 and mk1 cards.";

/// The first finding: the line names the card, both paths and the way out.
#[test]
fn me_bundle_path_differs_silent() {
    refused(
        &["bundle"],
        &set("mainnet-single-path-differs"),
        &format!("{TOGETHER}: the md1 card has key @0 with fingerprint 73c5da0a at m/84h/0h/5h, but the mk1 card for it (set 0x04e11) has fingerprint 73c5da0a at m/84h/0h/0h"),
        MISMATCH,
    );
}

/// The second: an md1 without a fingerprint.
#[test]
fn me_bundle_md1_nofp_coin_type() {
    refused(
        &["bundle"],
        &set("mainnet-single-coin-type-differs-no-fingerprint"),
        &format!("{TOGETHER}: the md1 card has key @0 with no fingerprint at m/84h/1h/0h, but the mk1 card for it (set 0x04e11) has fingerprint 73c5da0a at m/84h/0h/0h"),
        MISMATCH,
    );
}

/// A cosigner's card is not there; one card too many.
#[test]
fn me_bundle_missing_and_extra_cards() {
    refused(
        &["bundle"],
        &set("mainnet-2of3-own-path-one-missing"),
        &format!("{TOGETHER}: no mk1 card fits key @2 (fingerprint 28645006 at m/48h/0h/2h/2h)"),
        ADD,
    );
    refused(
        &["bundle"],
        &set("mainnet-single-two-cards"),
        &format!("{TOGETHER}: the md1 card has no free key for the mk1 card with fingerprint 73c5da0a at m/84h/0h/1h (set 0xb5581)"),
        OTHER_WALLET,
    );
    // No fingerprint and two wrong paths: no card can be told to be a slot's.
    refused(
        &["bundle"],
        &set("mainnet-3of5-own-path-no-fingerprint-two-paths-differ"),
        &format!("{TOGETHER}: no mk1 card fits keys @0 (no fingerprint at m/48h/0h/0h/2h), @1 (no fingerprint at m/48h/0h/1h/2h); the md1 card has no free key for the mk1 card with fingerprint 73c5da0a at m/48h/0h/7h/2h (set 0x1f53a); the md1 card has no free key for the mk1 card with fingerprint b8688df1 at m/48h/0h/7h/2h (set 0xe5b3f)"),
        MISMATCH,
    );
}

/// Nothing is written: no manifest, no preview.
#[test]
fn me_bundle_conflict_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("m.json");
    let plates = dir.path().join("plates");
    std::fs::create_dir(&plates).unwrap();
    let (o, p) = (out.to_str().unwrap(), plates.to_str().unwrap());
    let got = me(
        &["bundle", "--manifest", o, "--preview", p],
        &set("mainnet-single-path-differs"),
    );
    assert_eq!(got.code, Some(8), "{}", got.stderr);
    assert!(!out.exists());
    assert_eq!(std::fs::read_dir(&plates).unwrap().count(), 0);
}

/// Two wallets in one bundle: each card goes to the md1 its stub names, and each
/// wallet is judged alone.
#[test]
fn me_bundle_judges_each_wallet_of_two() {
    let two = |a: &str, b: &str| [set(a), set(b)].concat();
    let ok = me(&["bundle"], &two("mainnet-single", "mainnet-2of3-own-path"));
    assert_eq!(ok.code, Some(0), "{}", ok.stderr);
    let got = me(
        &["bundle"],
        &two("mainnet-single", "mainnet-2of3-own-path-one-path-differs"),
    );
    assert_eq!(got.code, Some(8), "{}", got.stderr);
    assert!(
        got.stderr
            .contains("me: md1 card 2 of 2 and the mk1 cards do not restore a wallet"),
        "{}",
        got.stderr
    );
}

/// `me sysw pack` states no completeness of its own, but `--expect
/// descriptor,cosigner` does: every set gets md's verdict there too.
#[test]
fn me_pack_expect_paths_not_compared() {
    let dir = tempfile::tempdir().unwrap();
    let pack = |name: &str, extra: &[&str]| {
        let out = dir.path().join(name);
        let mut args = vec![
            "sysw",
            "pack",
            "--no-now",
            FLAG,
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        (me(&args, &set(name)), out.exists())
    };
    let mut wrong = Vec::new();
    for r in rows() {
        let name = r["name"].as_str().unwrap();
        let seats = r["seats"].as_bool().unwrap();
        let (got, written) = pack(name, &["--expect", "descriptor,cosigner"]);
        if got.code != Some(if seats { 0 } else { 8 }) || written != seats {
            wrong.push(format!(
                "{name}: md seats={seats}: {:?} {}",
                got.code, got.stderr
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // Without the claim, or with half of it, the payload is only its records.
    for extra in [&[][..], &["--expect", "descriptor"][..]] {
        let (got, written) = pack("signet-single-path-differs", extra);
        assert_eq!(got.code, Some(0), "{}", got.stderr);
        assert!(written);
    }
}
