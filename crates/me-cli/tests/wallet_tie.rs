//! What the key cards say of the wallet that their keys make
//! (SPEC_mk1_optional_wallet_tie v0.4, 5.1 to 5.4): `me bundle` and `me sysw pack
//! --expect descriptor,cosigner` say what md says, and a set that md refuses is no backup.
//! Without the claim `me` packs, shows and converts tied and untied cards alike.
//!
//! The key cards are descriptor-mnemonic's fixture, which a second program made:
//! keys A, B and C are wallet one (7cb27ebf), A, B and D wallet two (4bb3aabd). A 0 after
//! the letter is the untied card. `scripts/wallet-tie-cards.py` writes the file.

use assert_cmd::Command;

const CARDS: &str = include_str!("vectors/wallet_tie_cards.txt");
const VERSIONS: &str = include_str!("../../../testdata/version-rule.tsv");

const FIRST_ONE: &str = "tb1qr3az57pxl8z7q6d9q7v0fmeaphuwe3z0ghvkjr457ch4vqwmtkasmn0gme";
const FIRST_TWO: &str = "tb1qmv9kucx4tjtyfwddc3698p2flxqvts89n8kllr0hvdv7qs4z476s70nuf5";
const FIRST_MIX: &str = "tb1q40az9rmmjkv5hx08f7eup75ujt5tumjqyx8u6f33nszv4ka5j3asqkez95";
const SECOND_MIX: &str = "tb1q6g86mt2c4zm4ufph3jpy4vgwzjzht8h0u0sqaa8yr66nu8xuc3rqnz04fd";
const SECOND_TWO: &str = "tb1q80kfzwjz9cu95wgvpd9qr8pmkasr8en00ldsy4f9fqryhug4swns0eek2a";
const SECOND_ACB: &str = "tb1qhleqfp0a4yspzedy69avpe5cfwdgjv33h64qw69940pjzuqvswcsfdz9qc";

const TOGETHER: &str = "the md1 card and the mk1 cards do not restore a wallet together: ";
const NOT_THIS: &str =
    "A card of another wallet may be among them: give only this wallet's mk1 cards.";
const FLAG_END: &str = "--accept-coin-type-mismatch does not lift this.";
const X1_END: &str = "Give the cards of one wallet. A wallet made after its cards were cut can need cards from another group: if a group has fewer than 3 cards, try it with cards of the others.";
const V3: &str = "warning: no key card names its wallet, so nothing shows that these keys belong together. Compare the first two addresses with ones you know before you trust it.";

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

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

/// Key A on a card without a fingerprint that names no wallet.
const A0_NAMELESS: [&str; 2] = [
    "mk1ppy5c6pqpq2sgdv8e7avzjper48ma0wevls67u2vpxta8r70vu94e6wnq8qygzaucwm2yr4hwgwqx45w58ekq5v3dmgmvskhs4uezf0dn3cu",
    "mk1ppy5c6ppjrpeuy4guurq8v5qh5cvuhegru533f2nvw4z2vd9scgkc6tqnw27gk2",
];

fn me(args: &[&str], lines: &[&str]) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(format!("{}\n", lines.join("\n")))
        .output()
        .unwrap();
    Run {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

/// The strings of the cards `names` of the fixture, one after the other.
fn cards(names: &[&str]) -> Vec<&'static str> {
    let of = |name: &&str| {
        let mut rows = CARDS.lines().map(|l| l.split('\t').collect::<Vec<_>>());
        let row = rows.find(|f| f[0] == *name);
        let row = row.unwrap_or_else(|| panic!("no card {name}"));
        row[row.len() - 1].split(' ')
    };
    names.iter().flat_map(of).collect()
}

/// md's lines as `me` prints them: a card is named with `0x`.
fn said(stderr: &str) -> Vec<String> {
    let lines = stderr.lines().filter_map(|l| l.strip_prefix("me: "));
    lines
        .filter(|l| l.starts_with("note: ") || l.starts_with("warning: "))
        .map(str::to_string)
        .collect()
}

fn address(index: u32, address: &str) -> String {
    format!(
        "note: address {index} (chain 0, index {index}) is {address} — compare against your wallet software before trusting."
    )
}

/// A backup, for both verbs, with exactly these lines.
fn backup(names: &[&str], lines: &[String]) {
    let input = cards(names);
    let got = me(&["bundle"], &input);
    assert_eq!(got.code, 0, "{names:?}: {}", got.stderr);
    assert_eq!(said(&got.stderr), lines, "{names:?}");
    assert!(got.stderr.contains("me: backup needs "), "{}", got.stderr);
    let got = me(&EXPECT, &input);
    assert_eq!(
        (got.code, said(&got.stderr)),
        (0, lines.to_vec()),
        "{names:?}"
    );
}

/// No backup, for both verbs: exit 8, one line, nothing on stdout. Plain `me sysw pack`
/// says it once and packs.
fn refused(names: &[&str], fact: &str, todo: &str) {
    let input = cards(names);
    let want = format!("me: {TOGETHER}{fact}. Nothing was written. {todo} {FLAG_END}\n");
    for args in [&["bundle"][..], &EXPECT] {
        let got = me(args, &input);
        assert_eq!(got.stderr, want, "{names:?} {args:?}");
        assert_eq!(
            (got.code, got.stdout.as_str()),
            (8, ""),
            "{names:?} {args:?}"
        );
    }
    let got = me(&PACK, &input);
    let warning = format!("warning: {TOGETHER}{fact}. {todo}");
    assert_eq!(
        got.stderr.lines().filter(|l| l.contains(&warning)).count(),
        1,
        "{names:?}: {}",
        got.stderr
    );
    assert_eq!(got.code, 0, "{names:?}");
}

#[test]
fn me_seat_right() {
    backup(
        &["one", "A", "B", "C"],
        &[
            "note: the keys make wallet 7cb27ebf, and 3 of 3 key cards name it: 0x75d4f, 0x8a9e0, 0xbddd0".into(),
            address(0, FIRST_ONE),
        ],
    );
}

#[test]
fn me_seat_foreign_tied_card_is_refused() {
    let todo = format!("{NOT_THIS} If you know that these keys belong together, give the cards to md address with --accept-tie-mismatch, and compare the first two addresses before you trust it.");
    refused(
        &["one", "A", "C", "D"],
        "the keys make wallet 4ecb83de, and no key card names it: 0x1c2f4 names 4bb3aabd; 0x75d4f names 7cb27ebf; 0xbddd0 names 7cb27ebf",
        &todo,
    );
    // One tied card that names another wallet is enough, also beside untied ones.
    refused(
        &["one", "A0", "C", "D0"],
        "the keys make wallet 4ecb83de, and no key card names it: 0xbac70 names no wallet; 0xbddd0 names 7cb27ebf; 0xe336c names no wallet",
        &todo,
    );
    refused(
        &["single", "A"],
        "the keys make wallet d0a4532c, and no key card names it: 0x75d4f names 7cb27ebf",
        &todo,
    );
}

/// `multi` of A, C, B and `sortedmulti` of A, B, C share their first address: a policy
/// card of the wrong kind passes a look at one address. So two are asked for, and where
/// `me` shows addresses it shows both.
#[test]
fn me_seat_one_address_is_not_enough_after_a_mismatch() {
    refused(
        &["multi_acb", "A", "B", "C"],
        "the keys make wallet c1571a22, and no key card names it: 0x75d4f names 7cb27ebf; 0x8a9e0 names 7cb27ebf; 0xbddd0 names 7cb27ebf",
        &format!("{NOT_THIS} If you know that these keys belong together, give the cards to md address with --accept-tie-mismatch, and compare the first two addresses before you trust it."),
    );
    // Untied cards: nothing refuses the wrong policy card, and only address 1 shows it.
    backup(
        &["multi_acb", "A0", "B0", "C0"],
        &[V3.into(), address(0, FIRST_ONE), address(1, SECOND_ACB)],
    );
}

#[test]
fn me_seat_foreign_untied_card_warns() {
    backup(
        &["one", "A0", "C0", "D0"],
        &[V3.into(), address(0, FIRST_MIX), address(1, SECOND_MIX)],
    );
}

#[test]
fn me_seat_one_tied_card_vouches() {
    let untied =
        |id: &str| format!("note: key card {id} names no wallet; its key is one of this wallet's");
    backup(
        &["one", "A", "B0", "C0"],
        &[
            "note: the keys make wallet 7cb27ebf, and 1 of 3 key cards name it: 0x75d4f".into(),
            untied("0x3538b"),
            untied("0xaf232"),
            address(0, FIRST_ONE),
        ],
    );
}

#[test]
fn me_seat_key_of_two_wallets() {
    let other = |id: &str| {
        format!("warning: key card {id} names another wallet (7cb27ebf), not the one that these keys make. That is right only if its key is also used in wallet 4bb3aabd. Compare the first two addresses with ones you know before you trust it.")
    };
    backup(
        &["one", "A", "B", "D"],
        &[
            "note: the keys make wallet 4bb3aabd, and 1 of 3 key cards name it: 0x1c2f4".into(),
            other("0x75d4f"),
            other("0x8a9e0"),
            address(0, FIRST_TWO),
            address(1, SECOND_TWO),
        ],
    );
    // One card that names both.
    backup(
        &["one", "A_both", "B0", "D0"],
        &[
            "note: the keys make wallet 4bb3aabd, and 1 of 3 key cards name it: 0x54738".into(),
            "note: key card 0x3538b names no wallet; its key is one of this wallet's".into(),
            "note: key card 0xbac70 names no wallet; its key is one of this wallet's".into(),
            address(0, FIRST_TWO),
        ],
    );
}

#[test]
fn me_seat_one_card_one_place() {
    let got = me(&["bundle"], &cards(&["single", "A_wpkh"]));
    let lines = said(&got.stderr);
    assert_eq!(
        lines[0],
        "note: the key makes wallet d0a4532c, and the key card names it: 0xc92d4"
    );
    assert_eq!((got.code, lines.len()), (0, 2), "{lines:?}");
    let got = me(&["bundle"], &cards(&["single", "A0"]));
    let lines = said(&got.stderr);
    assert_eq!(
        lines[0],
        "warning: the key card names no wallet, so nothing shows that it belongs to this policy. Compare the first two addresses with ones you know before you trust it."
    );
    assert_eq!((got.code, lines.len()), (0, 3), "{lines:?}");
}

/// V5: a `multi` without fingerprints, where every order fits and is another wallet.
#[test]
fn me_seat_order_found_by_tie() {
    let got = me(&["bundle"], &cards(&["multi", "C_acb", "A_acb", "B_acb"]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert_eq!(
        said(&got.stderr),
        [
            "note: the keys make wallet c1571a22, and 3 of 3 key cards name it: 0x135e1, 0x8e52b, 0x8fcef".to_string(),
            // Wallet one's first address: `multi` in the order that `sortedmulti` has there.
            address(0, FIRST_ONE),
        ]
    );
    // The cards name the wallets of two orders, or none is tied: as before.
    let fact = "the md1 card names no fingerprint for the keys @0, @1, @2, so an mk1 card fits more than one of them, and another order of the keys can be another wallet";
    let todo = "Make the md1 card again with the fingerprint of every key (md encode --fingerprint), and then every mk1 card for the new md1, each with its fingerprint.";
    refused(&["multi", "A_two_orders", "B0", "C0"], fact, todo);
    refused(&["multi", "A0", "B0", "C0"], fact, todo);
}

#[test]
fn me_seat_several_orders_and_none_is_named() {
    refused(
        &["multi", "A", "B", "C0"],
        "in none of the 6 orders in which they fit do the keys make a wallet that a key card names: 0x75d4f names 7cb27ebf; 0x8a9e0 names 7cb27ebf; 0xaf232 names no wallet",
        &format!("{NOT_THIS} If you know which place each card has, say it to md address with --seat; if the wallet they then make is still named by no card, --accept-tie-mismatch goes with it. Compare the first two addresses before you trust it."),
    );
}

/// X1 to X3: no card is picked where chance would pick it.
#[test]
fn me_seat_four_cards_sorted() {
    refused(
        &["one", "A", "B", "C", "D"],
        "4 key cards for 3 places. By the wallet they name: 4bb3aabd: 0x1c2f4; 7cb27ebf: 0x75d4f, 0x8a9e0, 0xbddd0",
        X1_END,
    );
    // Under each of its ties, in the order given, `none` last. D stands on two cards.
    refused(
        &["one", "C", "A_both", "D0", "D", "B"],
        "5 key cards for 3 places. By the wallet they name: 4bb3aabd: 0x54738, 0x1c2f4; 7cb27ebf: 0xbddd0, 0x54738, 0x8a9e0; none: 0xbac70",
        X1_END,
    );
    refused(
        &["one", "A0", "B0", "C0", "D0"],
        "4 key cards for 3 places. By the wallet they name: none: 0xe336c, 0x3538b, 0xaf232, 0xbac70",
        "None names its wallet, so me cannot tell which belong together. If you know an address of the wallet and have one of its seeds, let mnemonic restore search: give it the seed with --from, each other key card once with --cosigner, and --search-cosigner-subset and --search-address. Without a seed, try 3 cards at a time and compare the first two addresses with ones you know.",
    );
    refused(
        &["single", "A", "B0"],
        "2 key cards for 1 place. By the wallet they name: 7cb27ebf: 0x75d4f; none: 0x3538b",
        "Give the cards of one wallet. A wallet made after its cards were cut can need cards from another group: if a group has fewer than 1 card, try it with cards of the others.",
    );
    // Two cards with one key that name a wallet in common are a fault of their own.
    let got = me(&["bundle"], &cards(&["one", "A", "A_both", "B", "C"]));
    assert_eq!(got.code, 8);
    assert!(
        got.stderr
            .contains(" hold the same key. Nothing was written."),
        "{}",
        got.stderr
    );
    // So are two that both name none, here one card made twice: with a fingerprint and,
    // by `mk encode --privacy-preserving --untied`, without.
    let mut input = cards(&["one", "A0", "B0", "C0"]);
    input.extend(A0_NAMELESS);
    let got = me(&["bundle"], &input);
    assert_eq!(got.code, 8);
    assert!(
        got.stderr
            .contains(" hold the same key. Nothing was written."),
        "{}",
        got.stderr
    );
    // The md1's fingerprints show whose card is too many: it is named.
    let got = me(&["bundle"], &cards(&["one_named", "A", "B", "C", "D"]));
    assert_eq!(got.code, 8);
    assert!(
        got.stderr
            .contains("the md1 card has no free key for the mk1 card with ")
            && got.stderr.contains("(set 0x1c2f4). Nothing"),
        "{}",
        got.stderr
    );
}

/// N1: a key is missing, and the cards at hand name different wallets.
#[test]
fn me_seat_missing_card_two_wallets() {
    let line = "me: note: key cards 0x1c2f4 and 0xbddd0 name different wallets\n";
    let got = me(&["bundle"], &cards(&["one", "C", "D"]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stderr.starts_with(line), "{}", got.stderr);
    assert!(got
        .stderr
        .contains("the wallet cannot be restored from these plates alone"));
    // An md1 with some of its keys.
    let got = me(&["bundle"], &cards(&["one_partly", "A_acb", "C"]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(
        got.stderr.starts_with(
            "me: note: key cards 0x8fcef and 0xbddd0 name different wallets\nme: WARNING — the md1 card has some of its keys but not key @2 "
        ),
        "{}",
        got.stderr
    );
    let got = me(&EXPECT, &cards(&["one", "C", "D"]));
    assert_eq!(got.code, 8);
    assert!(
        got.stderr
            .starts_with(&format!("{line}me: {TOGETHER}no mk1 card is given for ")),
        "{}",
        got.stderr
    );
    // A wallet in common, or a card that names none: no such line.
    for names in [["one", "A_both", "D"], ["one", "C", "D0"]] {
        let got = me(&["bundle"], &cards(&names));
        assert_eq!((got.code, said(&got.stderr)), (0, vec![]), "{names:?}");
    }
}

/// A card that is still to come can name the wallet of one order, if the others are tied.
/// Where none is, the set is refused as before.
#[test]
fn me_missing_card_of_a_multi_without_fingerprints() {
    let got = me(&["bundle"], &cards(&["multi", "A_acb", "B_acb"]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(
        got.stderr
            .contains("no mk1 card is given for 1 of the keys @0 "),
        "{}",
        got.stderr
    );
    let got = me(&["bundle"], &cards(&["multi", "A0", "B0"]));
    assert_eq!(got.code, 8, "{}", got.stderr);
}

/// V7: the md1 holds every key, so its keys decide, and only the cards that do not name
/// the wallet get a line.
#[test]
fn me_keyed_policy_untied_card() {
    backup(&["one_keyed", "A", "B", "C"], &[]);
    backup(
        &["one_keyed", "A", "B", "C0"],
        &["note: key card 0xaf232 names no wallet; its key is one of this wallet's".into()],
    );
    let got = me(&["bundle"], &cards(&["one_keyed", "A_acb", "B0"]));
    assert_eq!(
        said(&got.stderr),
        [
            "note: key card 0x3538b names no wallet; its key is one of this wallet's",
            "warning: key card 0x8fcef names another wallet (c1571a22), not the one that these keys make. That is right only if its key is also used in wallet 7cb27ebf. Compare the first two addresses with ones you know before you trust it."
        ]
    );
    assert_eq!(got.code, 0);
    // Another key is refused, tied or not.
    for foreign in ["D", "D0"] {
        let got = me(&["bundle"], &cards(&["one_keyed", "A", "B", foreign]));
        assert_eq!(got.code, 8, "{foreign}: {}", got.stderr);
    }
}

/// `me` packs, shows and converts both forms, and gives no verdict on one card.
#[test]
fn me_packs_and_shows_both_forms() {
    let dir = tempfile::tempdir().unwrap();
    for names in [["A"], ["A0"], ["A_both"]] {
        let input = cards(&names);
        let out = dir.path().join(names[0]);
        let out = out.to_str().unwrap();
        let got = me(&["sysw", "pack", "--no-now", "--out", out], &input);
        assert_eq!(got.code, 0, "{}", got.stderr);
        assert!(said(&got.stderr).is_empty(), "{}", got.stderr);
        let got = me(&["sysw", "show", out], &[]);
        assert_eq!(got.code, 0, "{}", got.stderr);
        let engraves = |l: &&str| l.starts_with("public record ") && l.contains("md1/mk1 — ");
        assert_eq!(
            got.stdout.lines().filter(engraves).count(),
            input.len(),
            "{}",
            got.stdout
        );
        assert!(!got.stdout.contains("unconfirmed"), "{}", got.stdout);
        let got = me(&["bundle"], &input);
        assert_eq!(got.code, 0, "{}", got.stderr);
        assert!(said(&got.stderr).is_empty(), "{}", got.stderr);
        for one in &input {
            let o = Command::cargo_bin("me")
                .unwrap()
                .args(["ndef", "--out", "/dev/null"])
                .write_stdin(format!("{one}\n"))
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        }
    }
}

/// A row of the shared vector file: the strings and the codec's sentence.
fn vector(id: &str) -> (Vec<&'static str>, &'static str) {
    let line = VERSIONS.lines().find(|l| l.split('\t').next() == Some(id));
    let f: Vec<&str> = line.expect(id).split('\t').collect();
    (f[3].split(',').collect(), f[4])
}

/// F5 and the card of before: refused by name, exit 2, nothing written.
#[test]
fn me_refuses_ties_that_no_card_can_have() {
    for (id, sentence) in [
        (
            "mk1-tie-count-0-tied",
            "mk1: the card says that it names a wallet, and names none",
        ),
        (
            "mk1-ties-descending",
            "mk1: the wallets on the card are not in order",
        ),
        (
            "mk1-ties-twice",
            "mk1: the wallets on the card are not in order",
        ),
        (
            "mk1-version-0-set",
            "mk1 version 0 is not one this release reads (it reads 1)",
        ),
    ] {
        let (strings, text) = vector(id);
        assert_eq!(text, sentence, "{id}");
        for args in [&["bundle"][..], &PACK] {
            let got = me(args, &strings);
            assert_eq!(got.code, 2, "{id} {args:?}: {}", got.stderr);
            assert!(
                got.stderr.contains(sentence),
                "{id} {args:?}: {}",
                got.stderr
            );
            assert_eq!(got.stdout, "", "{id} {args:?}");
        }
    }
}

/// The payload vectors that other programs copy hold true ties: every key card names
/// the wallet that md works out from the set's keys, and no verb warns or refuses.
#[test]
fn me_vectors_hold_true_ties() {
    let json = |text: &str| -> serde_json::Value { serde_json::from_str(text).unwrap() };
    let seal = json(include_str!("../testdata/seal_vectors.json"));
    let mr = json(include_str!(
        "../../../design/vectors/sysw_mr_v1_vectors.json"
    ));
    let named = |all: &serde_json::Value, name: &str| -> serde_json::Value {
        let mut rows = all.as_array().unwrap().iter();
        rows.find(|v| v["name"] == name).unwrap().clone()
    };
    let mut wrong = Vec::new();
    let mut check = |name: &str, records: Vec<&serde_json::Value>, tie: &str, cards: usize| {
        let strings: Vec<&str> = records
            .iter()
            .flat_map(|list| list.as_array().unwrap())
            .map(|s| s.as_str().unwrap())
            .filter(|s| s.starts_with("md1") || s.starts_with("mk1"))
            .collect();
        let mut mk1: Vec<&str> = strings
            .iter()
            .copied()
            .filter(|s| s.starts_with("mk1"))
            .collect();
        mk1.dedup();
        let tie_bytes: Vec<u8> = (0..4)
            .map(|i| u8::from_str_radix(&tie[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        // Each card of these sets has two strings, side by side.
        assert_eq!(mk1.len() / 2, cards, "{name}");
        for card in mk1.chunks(2) {
            let ties = mk_codec::decode(card).unwrap().wallet_ties;
            if ties.len() != 1 || ties[0][..] != tie_bytes[..] {
                wrong.push(format!("{name}: a card names {ties:02x?}, not {tie}"));
            }
        }
        let got = me(&["bundle"], &strings);
        let other = got.stderr.contains("another wallet") || got.stderr.contains("do not restore");
        if got.code != 0 || other {
            wrong.push(format!("{name}: exit {} {}", got.code, got.stderr));
        }
    };
    for (name, tie, cards) in [
        ("C", "260e16cb", 1),
        ("D", "260e16cb", 1),
        ("E", "260e16cb", 1),
        ("F", "e707204c", 3),
        ("G", "e707204c", 3),
    ] {
        let v = named(&seal["vectors"], name);
        check(name, vec![&v["public"], &v["secret"]], tie, cards);
    }
    let kit = named(&mr["kit_vectors"], "kit-2of3");
    check("kit-2of3", vec![&kit["records"]], "d19e5867", 4);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Where no card names the wallet, no line says that anything was compared.
#[test]
fn me_no_checked_word_for_untied() {
    for names in [
        &["one", "A0", "B0", "C0"][..],
        &["one", "A0", "C0", "D0"],
        &["one_named", "A0", "B0", "C0"],
    ] {
        let got = me(&["bundle"], &cards(names));
        assert_eq!(got.code, 0, "{}", got.stderr);
        let lines = said(&got.stderr);
        assert_eq!(lines[0], V3);
        for word in [
            "checked",
            "confirmed",
            "CONFIRMED",
            "matches",
            "verified",
            "belongs to this",
            "✓",
        ] {
            assert!(!lines.join("\n").contains(word), "{word}: {lines:?}");
        }
    }
}

/// N1 without a policy card: two tied cards with no wallet in common are named before the
/// line that the md1 is missing. An untied card and a card of both wallets are no such pair.
#[test]
fn me_key_cards_alone_of_two_wallets() {
    const MISSING: &str = "me: WARNING — the policy card (md1) is missing.";
    for (names, note) in [
        (&["A", "D"][..], Some("0x1c2f4 and 0x75d4f")),
        (&["C", "A_acb"], Some("0x8fcef and 0xbddd0")),
        (&["A0", "B", "D"], Some("0x1c2f4 and 0x8a9e0")),
        (&["A", "B", "C"], None),
        (&["A0", "D"], None),
        (&["A0", "D0"], None),
        (&["A_both", "D"], None),
        (&["A_both", "C"], None),
    ] {
        let got = me(&["bundle"], &cards(names));
        assert_eq!(got.code, 0, "{}", got.stderr);
        let note = note.map(|ids| format!("me: note: key cards {ids} name different wallets\n"));
        let want = format!("{}{MISSING}", note.unwrap_or_default());
        assert!(got.stderr.starts_with(&want), "{names:?}: {}", got.stderr);
    }
}
