//! bh-me-C1 (FIX_me_recovery_checklist_partial_keys.md): `me bundle` names the
//! key slots a partly keyed md1 does not carry. Rows T1-T8 plus the taproot
//! shape row (review N3). Fixtures are signet, BIP-39 published test-vector
//! seeds, byte-identical to `design/evidence/fix-me-checklist-partial-keys/`
//! (gate step C checks that); the expected NOTE lines and `missing_keys` are
//! read from the same directory.

use assert_cmd::Command;

const K0: &[&str] = &["md1pqjtvywz2sqrqsuygvzlxrnchdq5ms6yd7x9pj9qpsj359csyx243n6"];
const K1: &[&str] = &[
    "md1puj2nqsqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxx4z5qqqqqqqgtzex7cgnsr46u",
    "md1puj2nqs820h67ajelp4ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdgd8smhskdvlhch",
    "md1puj2nqsf5w58ekq5v3dmgmdyxrncf23ecxqwegp0fsee0js8efrzj4xca2q6rm3afl8ktfl6",
];
const K1ONLY: &[&str] = &[
    "md1phg7sssqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxx4z5sqqqqqzs320tks5ur46p4",
    "md1phg7sss97zsff25ln06q7wk7l6f48tsl2g2xj04z27ad0fad4l835u55y4qwg4tf3pk7azrxp3",
    "md1phg7sssgtvlc5wgu7wxkh490l0n0ntfuzpv3z8lzke5d6z3qlr9jcunmw5qvat09gm3jzsjw",
];
const K02: &[&str] = &[
    "md1p5nax3qqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxxhz5qqqqqqq820mma382ygev8s",
    "md1p5nax3q97ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4ll5wsxs50tt6y",
    "md1p5nax3qg8ekq5v3dmgmdyxrncf23ecxqwegp0fsee0js8efrzj4xca2sqqqqqpud8pfek6w0rmh",
    "md1p5nax3qwew36cgra3ahjmh5y92aa4x58vtlw20u02juallz9xkqh8nghmlqpcyg9dz2dmyhzxse",
    "md1p5nax3qj4qunh87md7s88wr8qfauxnt3qh30s4t7urtw4aer5udeutc4lq03sht70lngcac",
];
const K3: &[&str] = &[
    "md1p5m4y3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxxhn7qqqqqqq820h67ajelp5sjfskzgt540kk",
    "md1p5m4y3g9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5g62syzm5ymg54",
    "md1p5m4y3gfrnsvqajsz7npnjl9q0jjx992d365sqqqqqznu9qjj4flxl5puadal5n2whp75s5vj3vq3es898ltz",
    "md1p5m4y3gdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yuh2u6m5472998",
    "md1p5m4y3gsruvktrj0d6jqqqqqqxew36cgra3ahjmh5y92aa4x58vtlw20u02juallz9xkqh8s9w8qw42wdpxwg",
    "md1p5m4y3ghghmlqpcy4g8yaelkm05pemsecz00p56ug9utu92lhq6m40wga8rw0z790cqpd25h4nvyllyf",
];
const K1NOFP: &[&str] = &[
    "md1p6zgkqsqyzfds3cf2qqvzrs3pstcsw0za5z52ry2qrr232qqqqqqq820h674xd60v9qrw2sh",
    "md1p6zgkqs9m9n7rtm3fsye05u0eanskh8f6vquq3qthnpmdgswkaepcq6k36sdmugxuxwyqtp3",
    "md1p6zgkqsf7ds9rytw6xmfpsu7z25wwpsrk2qt6vxwtu5p72gc54fk82sq7kkfzsvasw6ar",
];
const TR1: &[&str] = &[
    "md1pe7zkqsqypfds3cf2qqvpy4p0prnchdq4hp5gmuf4g5cqqqqqpf7zsff2s8778sstqa6mkv",
    "md1pe7zkqs98um7s8n4hh7jdf6u86jz35nagjhhtt60td0eud899p9grj9k0sckzx3jhhkm9yx",
    "md1pe7zkqstz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6sq8wq5rdy8d8gp7",
];
const MK1_SLOT1: &[&str] = &[
    "mk1pplavwpqpcq6j95aw6ux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezyyese3tyc6nedlg",
    "mk1pplavwppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6nl43e45hgnksw3alyer4",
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
