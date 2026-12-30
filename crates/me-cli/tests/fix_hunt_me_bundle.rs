//! Rows for find F3 of the promise hunt: `me bundle` with key cards and no
//! policy card.

const MD1: [&str; 3] = [
    "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
    "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax",
    "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd",
];
const MK1: [&str; 2] = [
    "mk1pptmympqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3knadnkezxfd4yeqw",
    "mk1pptmymppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07ta736lheuk5380",
];
/// The policy card of MK1.
const MD1_OF_MK1: &str = "md1pqztvyyy4qqxppcqqwrxyqrgshanw3";
const MISSING: &str = "the policy card (md1) is missing";

/// `me bundle`'s stderr; the run must succeed.
fn bundle(lines: &[&str]) -> String {
    let out = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .arg("bundle")
        .write_stdin(lines.join("\n") + "\n")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "{err}");
    err
}

/// The warning stands above the count, and the count does not call itself what
/// the backup needs.
#[test]
fn hunt_f3_key_cards_alone_name_the_missing_policy_card() {
    let err = bundle(&MK1);
    let warning = err.find(MISSING).unwrap_or_else(|| panic!("{err}"));
    let count = err
        .find("me: 2 public plates for these key cards (the missing md1 is not counted)")
        .unwrap_or_else(|| panic!("{err}"));
    assert!(warning < count, "{err}");
    assert!(!err.contains("backup needs"), "{err}");
}

/// With an md1, with its key card or alone, the checklist is as it was.
#[test]
fn hunt_f3_with_a_policy_card_nothing_is_added() {
    let mut lines = vec![MD1_OF_MK1];
    lines.extend(MK1);
    for lines in [lines, MD1.to_vec()] {
        let err = bundle(&lines);
        assert!(!err.contains(MISSING), "{err}");
        let want = format!("me: backup needs {} public plates, plus", lines.len());
        assert!(err.contains(&want), "{err}");
    }
}
