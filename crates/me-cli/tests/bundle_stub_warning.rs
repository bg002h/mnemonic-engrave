//! md warns about a key card whose stub matches neither the policy nor the
//! composed wallet. `me bundle` and `me sysw pack --expect` name the same cards,
//! each once, and keep their verdict. `vectors/bundle_stub_warning.json` holds
//! what md 0.27.0 says of each set; `scripts/bundle-stub-warning-table.py` makes
//! it. Published test words only.

use assert_cmd::Command;

const WORDS: &str = "'s stub matches neither this policy's shape id nor the composed wallet \
                     id — minted under different origin metadata (legitimate), or a different \
                     wallet; verify address 0 before trusting.";

fn me(args: &[&str], lines: &[String]) -> (Option<i32>, String) {
    let o = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(format!("{}\n", lines.join("\n")))
        .output()
        .unwrap();
    (o.status.code(), String::from_utf8(o.stderr).unwrap())
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    let all = v.as_array().unwrap().iter();
    all.map(|s| s.as_str().unwrap().to_string()).collect()
}

/// Each row: its name, its cards, and the lines that must be on stderr.
fn rows() -> Vec<(String, Vec<String>, Vec<String>)> {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/bundle_stub_warning.json")).unwrap();
    assert_eq!(v["md"], "md 0.27.0");
    let rows: Vec<_> = v["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let warns: Vec<String> = strings(&r["md_warns"])
                .iter()
                .map(|set| format!("me: warning: card {set}{WORDS}"))
                .collect();
            (
                r["name"].as_str().unwrap().to_string(),
                [strings(&r["md1"]), strings(&r["mk1"])].concat(),
                warns,
            )
        })
        .collect();
    assert!(rows.len() >= 40 && rows.iter().filter(|r| !r.2.is_empty()).count() >= 20);
    rows
}

fn warned(stderr: &str) -> Vec<String> {
    let mine = stderr
        .lines()
        .filter(|l| l.contains("stub matches neither"));
    mine.map(str::to_string).collect()
}

fn check(args: &[&str], verdict: impl Fn(&str) -> bool) {
    let mut wrong = Vec::new();
    for (name, lines, want) in rows() {
        let (code, stderr) = me(args, &lines);
        if code != Some(0) || !verdict(&stderr) || warned(&stderr) != want {
            wrong.push(format!(
                "{name}: exit {code:?}, want {want:#?}, got {stderr}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn me_bundle_warns_where_md_warns_on_a_stub() {
    check(&["bundle"], |e| e.contains("me: backup needs "));
}

#[test]
fn me_sysw_pack_expect_warns_where_md_warns_on_a_stub() {
    let pack = ["sysw", "pack", "--no-now", "--out", "/dev/null"];
    let claim = ["--expect", "descriptor,cosigner"];
    check(&[&pack[..], &claim[..]].concat(), |_| true);
    // Without the claim no wallet is judged, and nothing is said.
    for (name, lines, _) in rows() {
        let (code, stderr) = me(&pack, &lines);
        assert_eq!(code, Some(0), "{name}: {stderr}");
        assert!(warned(&stderr).is_empty(), "{name}: {stderr}");
    }
}

/// A run that stops prints no such line: md prints none where it refuses.
#[test]
fn me_bundle_no_stub_warning_for_a_set_that_is_no_backup() {
    let (_, lines, _) = rows()
        .into_iter()
        .find(|r| r.0 == "mainnet-sortedmulti-all-made-up")
        .unwrap();
    // One key card short: the md1 and two cards of two strings each.
    let short = &lines[..lines.len() - 2];
    let (code, stderr) = me(&["bundle"], short);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stderr.contains("cannot be restored"), "{stderr}");
    assert!(warned(&stderr).is_empty(), "{stderr}");
}
