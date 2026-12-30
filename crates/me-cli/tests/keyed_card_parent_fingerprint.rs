//! `me` and md1 cards with keys that hold the parent fingerprint of each key
//! (md1 field 0x06, which takes the place of field 0x02).
//!
//! The md1 cards are `md encode`'s, the key cards `mk encode`'s: one 2-of-3
//! `wsh(sortedmulti)` at `m/48'/1'/0'/2'`, keys of published test words, test
//! network only.

use assert_cmd::Command;
use serde_json::Value;

/// A 2-of-3 with its keys, as `md encode` makes it.
const CARD: [&str; 6] = [
    "md1pukqd3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrxhn796c9yrj820h67ajelp5avc57670n4ugw",
    "md1pukqd3g9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5s064dwvzv0r3p",
    "md1pukqd3gfrnsvqajsz7npnjl9q0jjx992d365k0kzhdknu9qjj4flxl5puadal5n2whp75s5vh6u6jpu5cdppt",
    "md1pukqd3gdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yyz6enhrrk7wqn",
    "md1pukqd3gsruvktrj0d6je28wt2qf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyusnzy6cztvz43cv",
    "md1pukqd3g55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqq6j0xxsn7fm58m",
];

/// The same wallet's card without keys.
const KEYLESS: [&str; 1] = ["md1p7cjdqqqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrq2m0rjkeltgfnm"];

/// `CARD` with one bit of `@0`'s parent fingerprint changed.
const CHANGED: [&str; 6] = [
    "md1p3n09pgqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrxhn79mc9yrj820h67ajelp5cv9x9ujg5tlt2",
    "md1p3n09pg9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5ufzcfdnrl5nlp",
    "md1p3n09pgfrnsvqajsz7npnjl9q0jjx992d365k0kzhdknu9qjj4flxl5puadal5n2whp75s5vmuyhkzr4tk30t",
    "md1p3n09pgdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2ygyz5h5uz997wn",
    "md1p3n09pgsruvktrj0d6je28wt2qf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyuslyuhup5d3wpkv",
    "md1p3n09pg55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqqfft89n2s7xxcl",
];

/// `CARD`'s wallet in the form with field 0x02, which held no parent fingerprint.
const OLD: [&str; 6] = [
    "md1pehqupgqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrzhs7qaf7ltmkt8uxhhzsmqmjh8fm3a9v4",
    "md1pehqupg9sye05u0eanskh8f6vquq3qthnpmdgswkaepcq6k36slxcz3j9hdrd5scw0p9gvfcexjmuc7kq5",
    "md1pehqupgfrnsvqajsz7npnjl9q0jjx992d36560s5z2248um7s8n4hh7jdf6u86jz35nag747t05eg523nc",
    "md1pehqupgvftm44a84khu7xnjjsj5pezm879rj88n344aftlmumu660qstyg3lc4kdrws5g4aqzk9cnah5cn",
    "md1pehqupgsruvktrj0d6jpx5ksd70grcpc5h3skws227dm9rcjtj4kxm2efdf9duynjzjgs6xts9xxtunh6x",
    "md1pehqupg52szwhmk07je9dvh335hz08qutp28p2qae8ehwr9h2lx632znl032fsqqk24gknhf6mrs3",
];

/// The key cards of the wallet, tied to it.
const MK1: [[&str; 2]; 3] = [
    [
        "mk1ppzxllpqpcq5hva2h4eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4vkvha0efkjveglzw",
        "mk1ppzxllpp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4ggmlad8j92tyf7qtvftp",
    ],
    [
        "mk1ppajeepqpcq5hva2hkux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pez30rzgc2mmh59kja",
        "mk1ppajeeppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6nkt896g8t2v0gxy9p66q",
    ],
    [
        "mk1pprsh5pqpcq5hva2h5lkxknrz5zrtp70e28wt2qf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyus5jy9gp8267ta4a9jsjwv8kz",
        "mk1pprsh5pp7anl5kftt9uvd9cnec8zc23c2s8wf7dmsed6hek52s5lmu2jvqwz7jm7f7eufvnjfxshs",
    ],
];

/// A key card of another wallet, at the same path.
const OTHER: [&str; 2] = [
    "mk1pp5n8kpqpcqsxgtyuu5xg5qxz5zrtp7034c0j37ew36cgra3ahjmh5y92aa4x58vtlw20u02juallz9xkqh8nghmlqpcy68g9cjp4stp4e2a",
    "mk1pp5n8kpp25rjwulmdh6quacvup8hs6dwyz797z40msdd6hhywn3h830zh7jv76xnwf97sxhg56gca",
];

/// `CARD` as `md descriptor` prints it.
const DESCRIPTOR: &str = "wsh(sortedmulti(2,[73c5da0a/48'/1'/0'/2']tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ/<0;1>/*,[b8688df1/48'/1'/0'/2']tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ/<0;1>/*,[3f635a63/48'/1'/0'/2']tpubDFPtPArj4GzBEFHohegg1Xatrc1Fi9oSox5LzuSRX91miwQxuUrEpBxpvDRsmZYJKYFhgdK3UStsjC8JKXfUbMinjFqiEM4uNwzVaCaHpys/<0;1>/*))#4gtkjytp";

struct Run {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
}

fn me(args: &[&str], lines: &[&str]) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(format!("{}\n", lines.join("\n")))
        .output()
        .unwrap();
    Run {
        code: o.status.code(),
        stdout: o.stdout,
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

/// The key cards of `@0`, `@1` and `@2`.
fn key_cards() -> Vec<&'static str> {
    MK1.concat()
}

fn with<'a>(md1: &[&'a str], mk1: &[&'a str]) -> Vec<&'a str> {
    [md1, mk1].concat()
}

/// Which key card of which slot each mk1 plate of `me bundle` is, in the plates'
/// order.
fn seats(run: &Run) -> Vec<String> {
    let manifest: Value = serde_json::from_slice(&run.stdout).expect("a manifest");
    manifest["plates"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["kind"] == "mk1-chunk")
        .map(|p| format!("{} {}", p["label"], p["string"]))
        .collect()
}

#[test]
fn keyed_card_is_read_and_its_key_cards_sit_as_on_the_keyless_twin() {
    let keyed = me(&["bundle"], &with(&CARD, &key_cards()));
    let keyless = me(&["bundle"], &with(&KEYLESS, &key_cards()));
    assert_eq!(keyed.code, Some(0), "{}", keyed.stderr);
    assert_eq!(keyless.code, Some(0), "{}", keyless.stderr);
    assert_eq!(seats(&keyed).len(), 6);
    assert_eq!(seats(&keyed), seats(&keyless));

    let pack = ["sysw", "pack", "--no-now", "--out", "/dev/null"];
    let expect = [&pack[..], &["--expect", "descriptor,cosigner"]].concat();
    let packed = me(&expect, &with(&CARD, &key_cards()));
    assert_eq!(packed.code, Some(0), "{}", packed.stderr);
}

#[test]
fn keyed_card_with_a_changed_parent_fingerprint_is_read_the_same() {
    let as_made = me(&["bundle"], &with(&CARD, &key_cards()));
    let changed = me(&["bundle"], &with(&CHANGED, &key_cards()));
    assert_eq!(changed.code, Some(0), "{}", changed.stderr);
    assert_eq!(changed.stderr, as_made.stderr);
    assert_eq!(seats(&changed), seats(&as_made));
}

#[test]
fn keyed_card_refuses_the_key_card_of_another_wallet() {
    // `@0`'s card is taken out and another wallet's card is given.
    let cards = [&MK1[1][..], &MK1[2], &OTHER].concat();
    let keyed = me(&["bundle"], &with(&CARD, &cards));
    let keyless = me(&["bundle"], &with(&KEYLESS, &cards));
    assert_eq!(keyed.code, Some(8), "{}", keyed.stderr);
    assert!(keyed.stdout.is_empty());
    assert_eq!(keyed.stderr, keyless.stderr);
}

#[test]
fn keyed_card_with_field_02_is_refused() {
    let pack: &[&str] = &["sysw", "pack", "--no-now", "--out", "/dev/null"];
    for args in [&["bundle"], pack] {
        for lines in [OLD.to_vec(), with(&OLD, &key_cards())] {
            let run = me(args, &lines);
            assert_eq!(run.code, Some(2), "{args:?}: {}", run.stderr);
            assert!(run.stdout.is_empty());
            assert!(
                run.stderr
                    .contains("md1 field 0x02 is not one this release reads"),
                "{args:?}: {}",
                run.stderr
            );
        }
    }
}

#[test]
fn keyed_card_that_me_makes_from_a_descriptor_is_the_card_md_makes() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("payload.bin");
    let out = out.to_str().unwrap();
    let pack = [
        "sysw",
        "pack",
        "--as",
        "md1",
        "--no-passphrase",
        "--no-now",
        "--out",
        out,
    ];
    let run = me(&pack, &[DESCRIPTOR]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let payload = String::from_utf8_lossy(&std::fs::read(out).unwrap()).into_owned();
    for string in CARD {
        assert!(payload.contains(string), "{string} is not in the payload");
    }
}
