//! bh-me-C1 (FIX_me_recovery_checklist_partial_keys.md): `me bundle` names the
//! key slots a partly keyed md1 does not carry. Rows T1-T8 plus the taproot
//! shape row (review N3). Fixtures are signet, BIP-39 published test-vector
//! seeds, byte-identical to `design/evidence/fix-me-checklist-partial-keys/`
//! (gate step C checks that); the expected NOTE lines and `missing_keys` are
//! read from the same directory.

use assert_cmd::Command;

const K0: &[&str] = &["md1pqjtvywz2sqrqsuygvzlxrnchdq5ms6yd7x9pj9qpsj359csyx243n6"];
const K1: &[&str] = &[
    "md1p4muassqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxz4q5p6na7kh3f6kmt29yu28",
    "md1p4muass8wevls67u2vpxta8r70vu94e6wnq8qygzaucwm2yr4hwgwqx45w57edaqfrtlruza",
    "md1p4muassg0nvpgezmk3k6gv88sj4rnsvqajsz7npnjl9q0jjx992d365q6a64mglmnwkpj",
];
const K1ONLY: &[&str] = &[
    "md1ph6mqqsqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxz4q560s5z2gl5ryv2yugx2p",
    "md1ph6mqqsy420ehaq08t00ay6n4c04y9rf86390wkh57k6lnc6w22z2s8ytv7mp0yhmge8c5a6",
    "md1ph6mqqst3gu3euudd022l7lxlxkncyzezy079dngm59zp7xt93e8kagq4llhhlpyjuwud",
];
const K02: &[&str] = &[
    "md1p7k36scqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxzhq5qaf7ltmkt8uxhhznqfsxcmp8y05xlkrl",
    "md1p7k36scxlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4p7ds9rytw6xmfpsu7z25wwpsr5rpssx7xjpdkr7",
    "md1p7k36sc22qt6vxwtu5p72gc54fk824kt5wkzqlv0dukaapp2h0df4pmzlmjnlr65h80lc3f57gae5ft0rgv2k",
    "md1p7k36scds9eu697lcqwp92pe8w0akmaqwwuxwqnmcdxhzp0zlp2hacxkatmj8fcmnch3t78eqap83c022xs",
];
const K3: &[&str] = &[
    "md1pnmjw3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxzhs7qaf7ltmkt8uxhhzs3m3urfqrd9e3p",
    "md1pnmjw3g9sye05u0eanskh8f6vquq3qthnpmdgswkaepcq6k36slxcz3j9hdrd5scw0p9gvw3l5t9v8tg2c",
    "md1pnmjw3gfrnsvqajsz7npnjl9q0jjx992d36560s5z2248um7s8n4hh7jdf6u86jz35nag7jhdad8ctl0e5",
    "md1pnmjw3gvftm44a84khu7xnjjsj5pezm879rj88n344aftlmumu660qstyg3lc4kdrws5g46fyyuxrzz2jl",
    "md1pnmjw3gsruvktrj0d6jm968tpq0k8k7tw7ss4thk56sa30aefl3a2tnhlug56czu7dzlgchhrm0t7lhej6",
    "md1pnmjw3gh7qrsf2swfmnldklgrnhpnsy77rf4cstchc24lwp4h27u36wxu79u2lsqwxjcdd7ez2tgh",
];
const K1NOFP: &[&str] = &[
    "md1p6j0lssqyzfds3cf2qqvzrs3pstcsw0za5z52ry2qrp2s2qaf7ltmktyvlqs2kf46xc75",
    "md1p6j0lss8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4qru9cam4kkqzwp",
    "md1p6j0lssf7ds9rytw6xmfpsu7z25wwpsrk2qt6vxwtu5p72gc54fk82sqr3gl8775kefha",
];
const TR1: &[&str] = &[
    "md1pjj9aqsqypfds3cf2qqvpy4p0prnchdq4hp5gmug4gya8c2p992n7dlg3vwlqlh2tvg7r",
    "md1pjj9aqsyre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezm879rsn79wgsnzca0u4",
    "md1pjj9aqs288n344aftlmumu660qstyg3lc4kdrws5g8cevk8y7m4qqfv5yauexdq03h",
];
const MK1_SLOT1: &[&str] = &[
    "mk1qp6sprpqqsq6j95aw6ux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezm8y99wkx54fvt5p",
    "mk1qp6sprppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6n2qy056ftrgp4z9pw7aw",
];

const EV: &str = "../../design/evidence/fix-me-checklist-partial-keys";

fn expected(case: &str) -> (Vec<String>, serde_json::Value) {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(EV);
    let notes = std::fs::read_to_string(base.join(format!("{case}.notes"))).unwrap();
    let json = std::fs::read_to_string(base.join(format!("{case}.missing.json"))).unwrap();
    (
        notes.lines().map(str::to_string).collect(),
        serde_json::from_str(&json).unwrap(),
    )
}

/// Run `me bundle` on the fixtures (stdin, one string per line); assert exit 0,
/// the `me: NOTE` stderr lines equal the case's `.notes` exactly, and the
/// manifest's `missing_keys` equals the case's `.missing.json` (`null` =
/// absent). Returns stderr.
fn run_case(case: &str, inputs: &[&[&str]]) -> String {
    let stdin = inputs
        .iter()
        .flat_map(|f| f.iter())
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    let out = Command::cargo_bin("me")
        .unwrap()
        .arg("bundle")
        .write_stdin(stdin)
        .assert()
        .success();
    let o = out.get_output();
    let stderr = String::from_utf8(o.stderr.clone()).unwrap();
    let stdout = String::from_utf8(o.stdout.clone()).unwrap();
    let notes: Vec<String> = stderr
        .lines()
        .filter(|l| l.starts_with("me: NOTE"))
        .map(str::to_string)
        .collect();
    let (want_notes, want_missing) = expected(case);
    assert_eq!(notes, want_notes, "{case}: NOTE lines differ\n{stderr}");
    let m: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let got = m
        .get("missing_keys")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    assert_eq!(got, want_missing, "{case}: missing_keys differs");
    stderr
}

#[test]
fn partial_keys_one_of_three_names_two_missing_slots() {
    let stderr = run_case("k1", &[K1]);
    assert!(!stderr.contains("backup needs"), "{stderr}");
    assert_eq!(
        stderr.lines().nth(1).unwrap(),
        "me: 3 public plates for these cards (what is missing is not counted), plus one ms1 \
         plate per seed you hold:"
    );
}

#[test]
fn partial_keys_middle_slot_only_names_slots_zero_and_two() {
    run_case("k1only", &[K1ONLY]);
}

#[test]
fn partial_keys_two_of_three_names_the_one_missing_slot() {
    run_case("k02", &[K02]);
}

#[test]
fn partial_keys_missing_fingerprint_renders_bare_slot() {
    run_case("k1nofp", &[K1NOFP]);
}

#[test]
fn fully_keyed_policy_has_no_missing_keys() {
    run_case("k3", &[K3]);
}

#[test]
fn keyless_template_lists_every_slot_and_keeps_the_template_note() {
    run_case("k0", &[K0]);
}

/// Two md1 cards, whatever keys they have: no plan and no notes, one refusal.
#[test]
fn two_policies_are_refused() {
    for other in [K0, K3] {
        let out = Command::cargo_bin("me")
            .unwrap()
            .arg("bundle")
            .write_stdin([K1, other].concat().join("\n"))
            .assert()
            .code(8);
        let o = out.get_output();
        let stderr = String::from_utf8(o.stderr.clone()).unwrap();
        assert!(
            stderr.starts_with("me: there are 2 md1 cards, "),
            "{stderr}"
        );
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(o.stdout.is_empty());
    }
}

#[test]
fn partial_keys_note_fires_with_the_mk1_card_present() {
    run_case("k1mk", &[K1, MK1_SLOT1]);
}

#[test]
fn two_unchunked_templates_keep_separate_plate_numbers() {
    // Repeating a whole, unchunked template means two physical plates.
    let out = Command::cargo_bin("me")
        .unwrap()
        .arg("bundle")
        .write_stdin(format!("{}\n{}\n", K0[0], K0[0]))
        .assert()
        .success();
    let manifest: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let records = manifest["missing_keys"].as_array().unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["md1_plates"], serde_json::json!([1]));
    assert_eq!(records[1]["md1_plates"], serde_json::json!([2]));
}

/// Review N3: D2 is shape-independent. A taproot `tr(@0, pk(@1))` md1 keyed on
/// `@1` only names `@0`.
#[test]
fn partial_keys_taproot_key_on_second_slot_names_slot_zero() {
    run_case("tr1", &[TR1]);
}
