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

/// md refuses the row only because key cards are missing: none is left over.
fn only_lacks(r: &serde_json::Value) -> bool {
    r["seats"] == false
        && r["md_says"]
            .as_str()
            .unwrap()
            .contains(" 0 card(s) left over")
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
    assert!(rows.iter().filter(|r| only_lacks(r)).count() > 15);
    let mut wrong = Vec::new();
    for r in &rows {
        let input = [strings(&r["md1"]), strings(&r["mk1"])].concat();
        let seats = r["seats"].as_bool().unwrap();
        for args in [&["bundle"][..], &["bundle", FLAG][..]] {
            let got = me(args, &input);
            let backup = got.stderr.contains("me: backup needs ");
            let ok = if seats {
                got.code == Some(0) && backup && got.stdout.contains("wallet_plates")
            } else if only_lacks(r) {
                got.code == Some(0)
                    && !backup
                    && got
                        .stderr
                        .contains("the wallet cannot be restored from these plates alone")
                    && got.stdout.contains("wallet_plates")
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

/// One card too many. A cosigner's card that is not there stops only the run that
/// claims the whole wallet.
#[test]
fn me_bundle_missing_and_extra_cards() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p");
    let out = out.to_str().unwrap();
    refused(
        &[
            "sysw",
            "pack",
            "--no-now",
            "--out",
            out,
            "--expect",
            "descriptor,cosigner",
        ],
        &set("mainnet-2of3-own-path-one-missing"),
        &format!(
            "{TOGETHER}: no mk1 card is given for key @2 (fingerprint 28645006 at m/48h/0h/2h/2h)"
        ),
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
    // Without the claim, or with half of it, the payload is only its records: a
    // conflict is named once, missing cards are not.
    for extra in [&[][..], &["--expect", "descriptor"][..]] {
        for (name, warnings) in [
            ("signet-single-path-differs", 1),
            ("signet-2of3-own-path-one-missing", 0),
            ("signet-2of3-own-path", 0),
        ] {
            let (got, written) = pack(name, extra);
            assert_eq!(got.code, Some(0), "{}", got.stderr);
            assert!(written);
            let told = format!("warning: {TOGETHER}: the md1 card has key @0 ");
            assert_eq!(
                got.stderr.matches(&told).count(),
                warnings,
                "{}",
                got.stderr
            );
            assert_eq!(got.stderr.matches("restore a wallet").count(), warnings);
            assert!(
                !got.stderr.contains("Nothing was written"),
                "{}",
                got.stderr
            );
        }
    }
}

fn incomplete(name: &str) -> Vec<String> {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/bundle_incomplete.json")).unwrap();
    let all = strings(&v["sets"][name]);
    assert!(!all.is_empty(), "{name}");
    all
}

/// Exit 0 with a plan, and these lines in place of "backup needs".
fn planned(lines: &[String], plates: usize, warnings: &[&str]) -> Run {
    let got = me(&["bundle"], lines);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.stdout.contains("wallet_plates"));
    assert!(!got.stderr.contains("backup needs"), "{}", got.stderr);
    let mut want = String::new();
    for w in warnings {
        want.push_str(&format!("me: WARNING — {w}\n"));
    }
    let s = if plates == 1 { "" } else { "s" };
    let want = format!("{want}me: {plates} public plate{s} for these cards (what is missing is not counted), plus one ms1 plate per seed you hold:\n");
    assert!(
        got.stderr.starts_with(&want),
        "want:\n{want}\ngot:\n{}",
        got.stderr
    );
    got
}

const ALONE: &str = "so the wallet cannot be restored from these plates alone.";
const WHOLE: &str =
    "To plan the whole backup, add the mk1 card of each such key and run `me bundle` again.";
const PARTIAL: &str = "For the whole backup, make the md1 card again with the keys of all its signers; or make it with no keys, and then an mk1 card of every key for the new md1.";

/// A co-signer's own card beside the wallet card: a plan, never a backup.
#[test]
fn me_bundle_names_the_keys_without_a_card() {
    let got = planned(
        &set("mainnet-2of3-own-path-one-missing"),
        6,
        &[&format!("no mk1 card is given for key @2 (fingerprint 28645006 at m/48h/0h/2h/2h), {ALONE} {WHOLE}")],
    );
    assert!(!got.stderr.contains("TEMPLATE"), "{}", got.stderr);
    // B's card can be the card of @1 or @2, so neither is said to be the one.
    planned(
        &incomplete("one-of-two"),
        5,
        &[&format!("no mk1 card is given for 1 of the keys @1 (no fingerprint at m/48h/1h/0h/2h), @2 (no fingerprint at m/48h/1h/0h/2h), {ALONE} {WHOLE}")],
    );
    planned(
        &incomplete("order-known"),
        5,
        &[&format!(
            "no mk1 card is given for key @0 (no fingerprint at m/48h/1h/0h/2h), {ALONE} {WHOLE}"
        )],
    );
    // With every card there md would still refuse this one, also from no card on.
    for name in ["order-unknown", "order-unknown-no-card"] {
        refused(
        &["bundle"],
        &incomplete(name),
        &format!("{TOGETHER}: the md1 card names no fingerprint for the keys @0, @1, @2, so an mk1 card fits more than one of them, and another order of the keys can be another wallet"),
        "Make the md1 card again with the fingerprint of every key (md encode --fingerprint), and then every mk1 card for the new md1, each with its fingerprint.",
    );
    }
    let twice = me(&["bundle"], &incomplete("same-origin-twice-no-card"));
    assert_eq!(twice.code, Some(8), "{}", twice.stderr);
    assert!(twice.stderr.contains("the same origin"), "{}", twice.stderr);
}

/// Two policies over the same keys: a card whose stub names one serves both.
#[test]
fn me_bundle_one_card_serves_two_policies() {
    let got = me(&["bundle"], &incomplete("two-policies-shared-cards"));
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(
        got.stderr.starts_with("me: backup needs 6 "),
        "{}",
        got.stderr
    );
    let lacks = |n: u8| {
        format!("no mk1 card is given for key @1 (fingerprint b8688df1 at m/48h/1h/0h/2h) of md1 card {n} of 2, {ALONE} {WHOLE}")
    };
    planned(
        &incomplete("two-policies-one-lacks"),
        4,
        &[&lacks(1), &lacks(2)],
    );
}

/// A card made for another wallet fills no key by its path alone: the md1 card must
/// name its fingerprint. Else a set without a key card would be called a backup.
#[test]
fn me_bundle_other_wallets_card_fills_no_nameless_key() {
    let lines = incomplete("other-wallet-same-path");
    let fact =
        "no mk1 card is given for key @1 (no fingerprint at m/48h/1h/0h/2h) of md1 card 1 of 2";
    let other = "the mk1 card with fingerprint b8688df1 at m/48h/1h/0h/2h (set 0x13a79) is of another wallet, at the same path";
    let shared = "If both wallets have that key, make an mk1 card of it for this md1 card too (mk encode --from-md1).";
    planned(
        &lines,
        6,
        &[&format!(
            "{fact}, so the wallet cannot be restored from these plates alone; {other}. {WHOLE} {shared}"
        )],
    );
    refused(
        &[
            "sysw",
            "pack",
            "--no-now",
            "--out",
            "/dev/null",
            "--expect",
            "descriptor,cosigner",
        ],
        &lines,
        &format!(
            "the md1 cards and the mk1 cards do not restore a wallet together: {fact}; {other}"
        ),
        &format!("{ADD} {shared}"),
    );
    // The two ways to share a key between wallets.
    for name in [
        "other-wallet-key-made-for-both",
        "shared-key-fingerprint-named",
    ] {
        let got = me(&["bundle"], &incomplete(name));
        assert_eq!(got.code, Some(0), "{name}: {}", got.stderr);
        assert!(
            got.stderr.starts_with("me: backup needs "),
            "{name}: {}",
            got.stderr
        );
    }
}

/// No card tells the network, so the standard path is named for both.
#[test]
fn me_bundle_standard_path_left_out_names_both_networks() {
    planned(
        &incomplete("standard-path-left-out"),
        1,
        &[&format!("no mk1 card is given for key @0 (no fingerprint at m/84h/0h/0h, or m/84h/1h/0h on a test network), {ALONE} {WHOLE}")],
    );
}

/// An md1 with some of its keys: md seats no card into it.
#[test]
fn me_bundle_partly_keyed_md1_is_no_backup() {
    planned(
        &incomplete("partial-with-the-other-card"),
        5,
        &[&format!("the md1 card has some of its keys but not key @1 (fingerprint b8688df1 at m/48h/1h/0h/2h), and md puts no mk1 card into such an md1, {ALONE} {PARTIAL}")],
    );
    let got = me(&["bundle"], &incomplete("partial-foreign-card"));
    assert_eq!(got.code, Some(8), "{}", got.stderr);
}
