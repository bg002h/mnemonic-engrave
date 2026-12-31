//! What `me` seats and shows of the md1 card with keys, against what `md` says
//! of it, over the random wallets of `vectors/keyed_random.json`.
//!
//! The table and the rules below are those of `scripts/keyed-card-table.py`,
//! which also runs them over as many random wallets as asked (`--check N`).
//! Published test words, testnet keys.

use assert_cmd::cargo::cargo_bin;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

/// The no-key warning ends in other words in md 0.29 than in `me`, which has
/// md 0.28.0's. Only the ending: the rest of the warning is compared.
const ENDINGS: [&str; 2] = [
    " It was minted with --experimental; the card carries no record of that, so this is derived from the policy itself.",
    " The card carries no record of how it was made; this is read from the policy itself.",
];

fn me(dir: &Path, args: &[&str]) -> Output {
    Command::new(cargo_bin("me"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("me runs")
}

fn strings(v: &Value) -> Vec<String> {
    let list = v.as_array().expect("an array");
    list.iter()
        .map(|s| s.as_str().expect("a string").to_string())
        .collect()
}

fn feed(dir: &Path, name: &'static str, records: &[String]) -> &'static str {
    std::fs::write(dir.join(name), records.join("\n") + "\n").expect("write");
    name
}

/// The stderr lines of `me` that start with `me: ` and one of `starts`,
/// without the `me: `.
fn said(out: &Output, starts: &[&str]) -> Vec<String> {
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter_map(|l| l.strip_prefix("me: "))
        .filter(|l| starts.iter().any(|s| l.starts_with(s)))
        .map(str::to_string)
        .collect()
}

fn without_endings(warnings: &[String]) -> Vec<String> {
    let cut = |w: &String| ENDINGS.iter().fold(w.clone(), |w, e| w.replace(e, ""));
    warnings.iter().map(cut).collect()
}

/// The md1 strings that a container file holds, in order.
fn md1_in(raw: &[u8]) -> Vec<String> {
    const CHARSET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    raw.windows(3)
        .enumerate()
        .filter(|(_, w)| *w == b"md1")
        .map(|(at, _)| {
            let data = raw[at + 3..].iter().take_while(|b| CHARSET.contains(b));
            format!("md1{}", data.map(|&b| char::from(b)).collect::<String>())
        })
        .collect()
}

/// `me` writes a key card's set id as `0x12345`, `md` as `12345`.
fn without_0x(line: &str) -> String {
    line.replace(" 0x", " ")
}

#[test]
fn keyed_wallets_sit_and_show_as_md_says() {
    let table: Value =
        serde_json::from_str(include_str!("vectors/keyed_random.json")).expect("the table");
    let wallets = table["wallets"].as_array().expect("wallets");
    assert_eq!(wallets.len(), 14);
    for w in wallets {
        let name = w["name"].as_str().expect("name");
        let dir = tempfile::tempdir().expect("tempdir");
        let dir = dir.path();
        let card = strings(&w["card"]);
        let cards: Vec<Vec<String>> = w["mk"]
            .as_array()
            .expect("mk")
            .iter()
            .map(strings)
            .collect();
        let mk = cards.concat();

        // The card with keys and its key cards.
        let set = feed(dir, "set.txt", &[card.clone(), mk.clone()].concat());
        let out = me(dir, &["bundle", "--in", set]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{name}: {stderr}");
        let manifest: Value = serde_json::from_slice(&out.stdout).expect("manifest");
        let plates = manifest["plates"].as_array().expect("plates");
        let of = |kind: &str| -> Vec<&Value> {
            let kinds = plates.iter();
            kinds
                .filter(|p| p["kind"].as_str().is_some_and(|k| k.starts_with(kind)))
                .collect()
        };
        let text = |p: &&Value| p["string"].as_str().expect("string").to_string();
        assert_eq!(
            of("md1").iter().map(text).collect::<Vec<_>>(),
            card,
            "{name}"
        );
        for plate in of("md1") {
            assert_eq!(plate["chunk_set_id"], w["chunk_set_id"], "{name}");
        }
        let mut shown: Vec<String> = of("mk1").iter().map(text).collect();
        let mut given = mk.clone();
        shown.sort();
        given.sort();
        assert_eq!(shown, given, "{name}: key card plates");
        assert_eq!(manifest["keyless_template"], Value::Bool(false), "{name}");
        assert!(manifest.get("missing_keys").is_none(), "{name}");
        assert_eq!(
            without_endings(&said(&out, &["warning:"])),
            without_endings(&strings(&w["warnings"])),
            "{name}: warnings"
        );

        // The key card of another wallet in the place of the first one.
        let others = [strings(&w["foreign"]), cards[1..].concat()].concat();
        let set = feed(dir, "swapped.txt", &[card.clone(), others].concat());
        let out = me(dir, &["bundle", "--in", set]);
        assert_eq!(out.status.code(), Some(8), "{name}: another wallet's card");

        // The keyless twin with the key cards: `me` seats them as md does and
        // gives the address md gives for the card with keys.
        let set = feed(dir, "twin.txt", &[strings(&w["keyless"]), mk].concat());
        let expect = ["--expect", "descriptor,cosigner", "--no-now"];
        let args = [
            &["sysw", "pack"][..],
            &expect,
            &["--in", set, "--out", "t.bin"],
        ];
        let out = me(dir, &args.concat());
        let md_refused = w["keyless_exit"] != 0;
        assert_eq!(!out.status.success(), md_refused, "{name}: keyless twin");
        if !md_refused {
            let notes = said(&out, &["note: the key", "note: address 0"]);
            let notes: Vec<String> = notes.iter().map(|l| without_0x(l)).collect();
            let want = strings(&w["keyless_says"]);
            let want: Vec<String> = want.iter().map(|l| without_0x(l)).collect();
            assert_eq!(notes, want, "{name}");
            let address = w["address"].as_str().expect("address");
            let line = format!("note: address 0 (chain 0, index 0) is {address} ");
            assert!(notes.iter().any(|l| l.starts_with(&line)), "{name}: {line}");
        }

        // The card `me` makes from md's descriptor is md's card.
        if w["me_reads_descriptor"] == true {
            let descriptor = w["descriptor"].as_str().expect("descriptor").to_string();
            let file = feed(dir, "descriptor.txt", &[descriptor]);
            let args = ["sysw", "pack", "--as", "md1", "--no-now", "--in", file];
            let out = me(dir, &[&args[..], &["--out", "own.bin"]].concat());
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{name}: {stderr}");
            let raw = std::fs::read(dir.join("own.bin")).expect("the container");
            assert_eq!(md1_in(&raw), card, "{name}: the card me makes");
        }
    }
}
