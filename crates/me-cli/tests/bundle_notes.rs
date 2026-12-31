//! What md prints about the cards of a set, `me bundle` and `me sysw pack
//! --expect descriptor,cosigner` print too: the same notes and warnings, each
//! once. `vectors/bundle_notes.json` holds md 0.28.0's lines for chosen sets
//! (`scripts/bundle-notes-table.py`), `vectors/bundle_random.json` its lines and
//! verdicts for random ones (`scripts/bundle-random-compare.py`). Published test
//! words only.

use assert_cmd::Command;

const PACK: [&str; 5] = ["sysw", "pack", "--no-now", "--out", "/dev/null"];
const EXPECT: [&str; 7] = [
    "sysw",
    "pack",
    "--no-now",
    "--out",
    "/dev/null",
    "--expect",
    "descriptor,cosigner",
];

fn me(args: &[&str], lines: &[String]) -> (Option<i32>, String) {
    let o = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(format!("{}\n", lines.join("\n")))
        .output()
        .unwrap();
    (o.status.code(), String::from_utf8(o.stderr).unwrap())
}

struct Row {
    name: String,
    lines: Vec<String>,
    has_mk1: bool,
    /// `backup`, `incomplete`, `refused` or `several`.
    verdict: String,
    /// The lines that must be on stderr, without `me: `.
    says: Vec<String>,
}

fn rows(json: &str) -> Vec<Row> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(v["md"], "md 0.28.0");
    let strings = |v: &serde_json::Value| -> Vec<String> {
        let all = v.as_array().unwrap().iter();
        all.map(|s| s.as_str().unwrap().to_string()).collect()
    };
    let all = v["rows"].as_array().unwrap().iter();
    all.map(|r| Row {
        name: r["name"].as_str().unwrap().to_string(),
        lines: [strings(&r["md1"]), strings(&r["mk1"])].concat(),
        has_mk1: !strings(&r["mk1"]).is_empty(),
        verdict: r["verdict"].as_str().unwrap_or("backup").to_string(),
        says: strings(&r["md_says"]),
    })
    .collect()
}

fn chosen() -> Vec<Row> {
    let rows = rows(include_str!("vectors/bundle_notes.json"));
    assert!(rows.len() >= 75, "{}", rows.len());
    rows
}

fn random() -> Vec<Row> {
    let rows = rows(include_str!("vectors/bundle_random.json"));
    for (verdict, least) in [
        ("backup", 90),
        ("incomplete", 30),
        ("refused", 65),
        ("several", 15),
    ] {
        let n = rows.iter().filter(|r| r.verdict == verdict).count();
        assert!(n >= least, "{verdict}: {n}");
    }
    rows
}

const STAMP: &str = "warning: this key card's stamped chunk-set id ";

/// The notes and warnings of `me` as md writes them: md names a card without `0x`.
fn said(stderr: &str) -> Vec<String> {
    let lines = stderr.lines().filter_map(|l| l.strip_prefix("me: "));
    lines
        .filter(|l| l.starts_with("note: ") || l.starts_with("warning: "))
        .map(|l| l.replace(" 0x", " "))
        .collect()
}

/// The same with the chunk-set-id warnings first, by their text: `me` prints those for
/// every run, as they come and without `me: `. md prints them for a backup only.
fn said_of_a_backup(stderr: &str) -> Vec<String> {
    let stamps = stderr.lines().filter(|l| l.starts_with(STAMP));
    let mut out: Vec<String> = stamps.map(str::to_string).collect();
    out.sort();
    out.extend(said(stderr));
    out
}

fn verdict(code: Option<i32>, stderr: &str) -> &'static str {
    let has = |text: &str| stderr.contains(text);
    match code {
        Some(0) if has("me: backup needs ") => "backup",
        Some(0) if has("the wallet cannot be restored from these plates alone") => "incomplete",
        Some(8) if has("cards of ") && has("md1 cards, so these are") => "several",
        Some(8) if has("do not restore a wallet together") => "refused",
        _ => "?",
    }
}

fn check(rows: Vec<Row>) {
    // Sets of many keys at one path take seconds, so the rows are shared out.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let take = || rows.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let wrong: Vec<String> = std::thread::scope(|s| {
        let work = || {
            std::iter::from_fn(take)
                .flat_map(check_row)
                .collect::<Vec<_>>()
        };
        let threads: Vec<_> = (0..8).map(|_| s.spawn(work)).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What is wrong with the answers of both verbs to one row.
fn check_row(r: &Row) -> Vec<String> {
    let mut wrong = Vec::new();
    {
        let said = match r.verdict.as_str() {
            "backup" => said_of_a_backup,
            _ => said,
        };
        let (code, stderr) = me(&["bundle"], &r.lines);
        if verdict(code, &stderr) != r.verdict || said(&stderr) != r.says {
            wrong.push(format!(
                "{} bundle: exit {code:?}, want {} {:#?}, got {stderr}",
                r.name, r.verdict, r.says
            ));
        }
        if !r.has_mk1 {
            return wrong;
        }
        let (code, stderr) = me(&EXPECT, &r.lines);
        let want = if r.verdict == "backup" { 0 } else { 8 };
        if code != Some(want) || said(&stderr) != r.says {
            wrong.push(format!(
                "{} --expect: exit {code:?}, want {want} {:#?}, got {stderr}",
                r.name, r.says
            ));
        }
    }
    wrong
}

#[test]
fn me_prints_what_md_says_of_the_cards() {
    check(chosen());
}

/// Random sets: md's verdict, md's lines, and no verdict for several md1 cards.
#[test]
fn me_judges_random_sets_as_md_does() {
    check(random());
}

/// `me` names a card in its own form, `0x` and five digits.
#[test]
fn me_names_the_cards_of_a_note() {
    let rows = chosen();
    let row = rows
        .iter()
        .find(|r| r.name == "mainnet-sortedmulti-mixed-ties");
    let (_, stderr) = me(&["bundle"], &row.unwrap().lines);
    let line = |start: &str| {
        let mut all = stderr.lines().filter(|l| l.starts_with(start));
        let one = all.next().unwrap_or_else(|| panic!("{start}: {stderr}"));
        assert!(all.next().is_none(), "{start}: {stderr}");
        one.to_string()
    };
    let right = line("me: note: the keys make wallet ");
    assert!(
        right.contains(", and 1 of 3 key cards name it: 0x"),
        "{right}"
    );
    line("me: note: key card 0x");
    line("me: warning: key card 0x");
}

/// Without the claim no wallet is judged, and nothing is said.
#[test]
fn me_sysw_pack_without_the_claim_prints_no_note() {
    for r in chosen() {
        let (code, stderr) = me(&PACK, &r.lines);
        assert_eq!(code, Some(0), "{}: {stderr}", r.name);
        assert!(said(&stderr).is_empty(), "{}: {stderr}", r.name);
    }
}

/// A run without a backup prints no such line: md prints none where it refuses.
#[test]
fn me_bundle_no_note_for_a_set_that_is_no_backup() {
    let rows = chosen();
    let row = rows
        .iter()
        .find(|r| r.name == "mainnet-sortedmulti-all-tied")
        .unwrap();
    // One key card short: the md1 and two cards of two strings each.
    let (code, stderr) = me(&["bundle"], &row.lines[..row.lines.len() - 2]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stderr.contains("cannot be restored"), "{stderr}");
    assert!(said(&stderr).is_empty(), "{stderr}");
}

/// A card given twice is warned about once: here for a chunk-set id of its own.
#[test]
fn me_warns_once_of_a_card_given_twice() {
    let rows = random();
    let stamped = |r: &&Row| r.says.first().is_some_and(|l| l.starts_with(STAMP));
    let row = rows.iter().find(stamped).unwrap();
    let mut lines = row.lines.clone();
    lines.extend(row.lines.iter().filter(|l| l.starts_with("mk1")).cloned());
    for args in [&PACK[..], &EXPECT] {
        let (code, stderr) = me(args, &lines);
        assert_eq!(code, Some(0), "{stderr}");
        let want = row.says.iter().filter(|l| l.starts_with(STAMP)).count();
        assert_eq!(stderr.matches(STAMP).count(), want, "{stderr}");
    }
}

/// An md1 whose policy is not valid, or that gives no address, is no backup, whatever
/// cards stand beside it: refused in one sentence with the reason, and never a crash.
#[test]
fn me_calls_no_policy_a_backup_that_md_refuses() {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/bundle_not_valid.json")).unwrap();
    let strings = |v: &serde_json::Value| -> Vec<String> {
        let all = v.as_array().unwrap().iter();
        all.map(|s| s.as_str().unwrap().to_string()).collect()
    };
    let mut wrong = Vec::new();
    for r in v["rows"].as_array().unwrap() {
        let (md1, mk1) = (strings(&r["md1"]), strings(&r["mk1"]));
        let lines = [md1.clone(), mk1.clone()].concat();
        let why = format!(
            "this md1 card is no backup, because md restores no wallet from it: {}. ",
            r["why"].as_str().unwrap()
        );
        assert_ne!(r["md_exit"], 0, "{}", r["name"]);
        // A card that md-codec does not read at all: every verb gives the codec's reason.
        // `me sysw pack` also says that the card is no backup and to send no money, and
        // packs its strings as ones that it cannot decode.
        if let Some(reason) = r["codec"].as_str() {
            let why = format!(
                "this md1 card is no backup, because md restores no wallet from it: {reason}. "
            );
            let (code, stderr) = me(&["bundle"], &lines);
            if code != Some(2)
                || stderr.matches(&why).count() != 1
                || stderr.matches("Send no money to this wallet").count() != 1
                || stderr.contains("incomplete/inconsistent")
            {
                wrong.push(format!("{} bundle: exit {code:?} {stderr}", r["name"]));
            }
            // `--expect descriptor,cosigner` needs an mk1 card, and a keyed md1 has none.
            let with_key = [lines.clone(), strings(&v["other_mk1"])].concat();
            // A second copy of the card is the same card.
            let twice = [md1.clone(), lines.clone()].concat();
            let alone = [&PACK[..], &["--expect", "descriptor"]].concat();
            for (args, lines, want) in [
                (&PACK[..], &lines, 0),
                (&PACK[..], &twice, 0),
                (&alone[..], &lines, 1),
                (&EXPECT[..], &with_key, 1),
            ] {
                let (code, stderr) = me(args, lines);
                if code != Some(want)
                    || stderr.matches(&why).count() != 1
                    || stderr.matches("Send no money to this wallet").count() != 1
                    || stderr.contains("the set does not confirm")
                    || stderr.contains("backup needs")
                {
                    wrong.push(format!("{} {args:?}: exit {code:?} {stderr}", r["name"]));
                }
            }
            continue;
        }
        let mut runs = vec![(&["bundle"][..], &lines, 8), (&PACK[..], &lines, 0)];
        if mk1.is_empty() {
            // `--expect` needs an mk1 card, and this one is the card of no key.
            let card = strings(&v["other_mk1"]);
            let more = [md1, card].concat();
            let (code, stderr) = me(&EXPECT, &more);
            if code != Some(8) || !stderr.contains(&why) {
                wrong.push(format!("{} --expect: exit {code:?} {stderr}", r["name"]));
            }
        } else {
            runs.push((&EXPECT[..], &lines, 8));
        }
        for (args, lines, want) in runs {
            let (code, stderr) = me(args, lines);
            if code != Some(want)
                || stderr.matches(&why).count() != 1
                || stderr.contains("backup needs")
            {
                wrong.push(format!("{} {args:?}: exit {code:?} {stderr}", r["name"]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Cards that md does not mint but reads: `me` names each way to spend without a key
/// that it finds, says when it cannot check one, and gives the wait that the chain
/// enforces. md says the same, under its own name.
#[test]
fn me_warns_of_a_keyless_path_in_its_own_words() {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/bundle_own_words.json")).unwrap();
    let mut wrong = Vec::new();
    for r in v["rows"].as_array().unwrap() {
        let strings = |v: &serde_json::Value| -> Vec<String> {
            let all = v.as_array().unwrap().iter();
            all.map(|s| s.as_str().unwrap().to_string()).collect()
        };
        let lines = [strings(&r["md1"]), strings(&r["mk1"])].concat();
        let (code, stderr) = me(&["bundle"], &lines);
        let same: Vec<String> = strings(&r["md_warns"])
            .iter()
            .map(|l| l.replace("warning: md ", "warning: me "))
            .collect();
        assert_eq!(same, strings(&r["me_warns"]), "{}", r["name"]);
        let got = said(&stderr);
        let warned: Vec<_> = got.iter().filter(|l| l.starts_with("warning: ")).collect();
        let ok = code == Some(0)
            && warned == strings(&r["me_warns"]).iter().collect::<Vec<_>>()
            && stderr.contains("me: backup needs ");
        if !ok {
            wrong.push(format!("{}: exit {code:?} {stderr}", r["name"]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
