//! Two keys of a wallet that give one public key at one address. `md-codec` holds
//! the rule (`md_codec::same_key`); here is every road of `me` for a descriptor and
//! for an md1 card. Published test words only.

use bitcoin::bip32::{ChildNumber, DerivationPath, Fingerprint, Xpub};
use bitcoin::secp256k1::Secp256k1;
use md_codec::encode::Descriptor;
use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::tag::Tag;
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, Node};
use md_codec::use_site_path::{Alternative, UseSitePath};
use std::process::Output;
use std::str::FromStr;

/// `m/48'/1'/0'` and `m/48'/1'/1'` of the words "abandon ... about".
const X: &str = "tpubDCAEGbq3DZjU3xe5kuwhddqa4jQDUMw1bnWEL6RqH2LJVREpCZE9BZNHvzcoBEAKqApr85YWPSuvq9NCrCaTtr7rNWRzmJ2ri4CTqWnTH8Z";
const Y: &str = "tpubDCAEGbq3DZjU6kNtAZKFyA6JMSfdtntZisoY8Mjyv6aqtD8oHYRaezThEz8eSFTMn2RUFT8moAsAj41rt97Hoch3We5DjDqAnEcDz6qKXkm";
const FP: [u8; 4] = [0x73, 0xc5, 0xda, 0x0a];

const NO_BACKUP: &str = "this md1 card is no backup, because md restores no wallet from it: @0 and @1 give the same key at the same address: this policy names 2 cosigners but one of them holds two of the seats. Send no money to this wallet; if it holds some, keep this card and every seed. For a wallet that can be restored, write the policy without this fault, and make a new md1 card and then every mk1 card for it.";

fn me(args: &[&str], input: &str) -> Output {
    assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .write_stdin(input)
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

fn key(text: &str) -> Xpub {
    Xpub::from_str(text).unwrap()
}

fn below(key: &Xpub, number: u32) -> Xpub {
    let number = ChildNumber::from_normal_idx(number).unwrap();
    key.ckd_pub(&Secp256k1::verification_only(), number)
        .unwrap()
}

/// `sysw pack --no-passphrase` with these flags into a new file: the run, and
/// whether there is a file.
fn pack(more: &[&str], input: &str) -> (Output, bool) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("p.bin");
    let mut args = vec!["sysw", "pack", "--no-passphrase", "--out"];
    args.push(bin.to_str().unwrap());
    args.extend(more);
    let out = me(&args, input);
    (out, bin.exists())
}

/// A wallet of two key expressions: `X5` stands for the key of `X/5`.
fn wallet(function: &str, first: (&str, &str), second: (&str, &str)) -> String {
    let one = |(which, steps): (&str, &str)| {
        let (path, k) = match which.strip_prefix("X") {
            Some("") => ("48h/1h/0h".to_string(), key(X)),
            Some(n) => (format!("48h/1h/0h/{n}"), below(&key(X), n.parse().unwrap())),
            None => ("48h/1h/1h".to_string(), key(Y)),
        };
        format!("[73c5da0a/{path}]{k}{steps}")
    };
    format!("wsh({function}(2,{},{}))", one(first), one(second))
}

#[test]
fn a_descriptor_with_one_key_twice_is_refused_in_both_forms() {
    for (first, second) in [
        // Across depths, on the receive or the change chain.
        (("X", "/<0;1>/*"), ("X0", "/*")),
        (("X1", "/*"), ("X", "/<0;1>/*")),
        (("X", "/5/*"), ("X5", "/*")),
        // A key without a wildcard is one child of the key that has one.
        (("X", "/<0;1>"), ("X", "/*")),
        (("X", "/<4;5>"), ("X", "/*")),
        // As before.
        (("X", "/<0;1>/*"), ("X", "/<0;1>/*")),
        (("X", "/3/*"), ("X", "/<2;3>/*")),
    ] {
        let input = wallet("sortedmulti", first, second);
        for form in ["descriptor", "md1"] {
            let (out, file) = pack(&["--as", form], &input);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{form} {input}: {said}");
            assert!(!file, "{form} {input}");
            assert!(
                said.contains("me: keys 0 and 1 are the same key at the same derivation"),
                "{form} {input}: {said}"
            );
        }
    }
}

/// One person may hold several keys of a wallet.
#[test]
fn one_person_with_several_keys_is_packed_without_a_word() {
    for (first, second) in [
        (("X", "/<0;1>/*"), ("Y", "/<0;1>/*")),
        (("X", "/<0;1>/*"), ("X", "/<2;3>/*")),
        (("X", "/<0;1>/*"), ("X7", "/<0;1>/*")),
        (("X", "/<0;1>/*"), ("X7", "/*")),
        (("X", "/<0;1>/*"), ("X1", "/3/*")),
        (("X", "/0/*"), ("X", "/1/*")),
    ] {
        let input = wallet("sortedmulti", first, second);
        let (out, file) = pack(&["--as", "descriptor"], &input);
        let said = text(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{input}: {said}");
        assert!(file && !said.contains("same key"), "{input}: {said}");
    }
}

fn origin(path: &str) -> OriginPath {
    let path = DerivationPath::from_str(path).unwrap();
    let component = |n: &ChildNumber| match *n {
        ChildNumber::Hardened { index } => PathComponent {
            hardened: true,
            value: index,
        },
        ChildNumber::Normal { index } => PathComponent {
            hardened: false,
            value: index,
        },
    };
    OriginPath {
        components: path.into_iter().map(component).collect(),
    }
}

/// A card of `wsh(sortedmulti(2,@0,...))` as a hand could make it, with or without
/// its keys. Each key has its place, its path and its steps. `None` for a child
/// number that is too large for a card.
fn card_of(seats: &[(Xpub, OriginPath, UseSitePath)], keys: bool) -> Option<Vec<String>> {
    let n = seats.len() as u8;
    let mut tlv = TlvSection::new_empty();
    tlv.fingerprints = Some((0..n).map(|i| (i, FP)).collect());
    let payloads = seats
        .iter()
        .map(|(k, ..)| md_codec::AccountKey::from_xpub(k));
    tlv.pubkeys = keys.then(|| (0..n).zip(payloads).collect());
    let first = seats[0].2.clone();
    let steps = (0..n).zip(seats.iter().map(|(.., steps)| steps.clone()));
    let own: Vec<(u8, UseSitePath)> = steps.filter(|(_, steps)| *steps != first).collect();
    tlv.use_site_path_overrides = (!own.is_empty()).then_some(own);
    let paths = seats.iter().map(|(_, path, _)| path.clone()).collect();
    let d = Descriptor {
        n,
        path_decl: PathDecl {
            n,
            paths: PathDeclPaths::Divergent(paths),
        },
        use_site_path: first,
        tree: Node {
            tag: Tag::Wsh,
            body: Body::Children(vec![Node {
                tag: Tag::SortedMulti,
                body: Body::MultiKeys {
                    k: 2,
                    indices: (0..n).collect(),
                },
            }]),
        },
        tlv,
    };
    md_codec::split_unadmitted(&d).ok()
}

/// [`card_of`] two keys, with their alternatives.
fn card(seats: [(&Xpub, &str, &[u32]); 2], keys: bool) -> Vec<String> {
    let steps = |alternatives: &[u32]| {
        let text: Vec<String> = alternatives.iter().map(u32::to_string).collect();
        use_site(&match text.is_empty() {
            true => "*".to_string(),
            false => format!("<{}>/*", text.join(";")),
        })
    };
    let seats = seats.map(|(k, path, alternatives)| (*k, origin(path), steps(alternatives)));
    card_of(&seats, keys).unwrap()
}

/// The steps `<a;b;...>/*` or `/*` as a card holds them.
fn use_site(steps: &str) -> UseSitePath {
    let multipath = steps.strip_prefix('<').map(|rest| {
        let alternatives = rest.split('>').next().unwrap().split(';');
        let one = |text: &str| {
            let plain = text.trim_end_matches('h');
            Alternative {
                hardened: plain != text,
                value: plain.parse().unwrap(),
            }
        };
        alternatives.map(one).collect()
    });
    UseSitePath {
        multipath,
        wildcard_hardened: steps.ends_with("*h"),
    }
}

const GOOD: &str = "The wallet itself is good.";

/// 240 random cards that Bitcoin Core judged: `me` names this fault on those, and only
/// on those, whose keys share a public key. SAME_KEY_CORE names another file of rows
/// (scripts/gen-same-key.py of descriptor-mnemonic makes it).
#[test]
fn the_card_fault_and_bitcoin_core_agree_on_every_card() {
    let own = include_str!("vectors/same_key_core.tsv").to_string();
    let other = std::env::var_os("SAME_KEY_CORE");
    let rows = other.as_ref().map(|p| std::fs::read_to_string(p).unwrap());
    let rows = rows.unwrap_or(own);
    let rows = rows.lines();
    let (mut seen, mut too_large) = ([0, 0], 0);
    for row in rows.filter(|r| r.starts_with("card\t")) {
        let fields: Vec<&str> = row.split('\t').collect();
        let seats: Vec<(Xpub, OriginPath, UseSitePath)> = fields[3..]
            .iter()
            .enumerate()
            .map(|(i, seat)| {
                let (k, steps) = seat.split_once('/').unwrap();
                (key(k), origin(&format!("48'/1'/{i}'")), use_site(steps))
            })
            .collect();
        let Some(strings) = card_of(&seats, true) else {
            too_large += 1;
            continue;
        };
        let faults = mnemonic_engrave::card_fault::faults(&strings, true);
        let pair = fields[1].split_once(',');
        // Core says nothing of what a card can hold: one extended key at branches that
        // do not meet is a good wallet, and no wallet of an md1 card.
        let payloads: Vec<_> = seats
            .iter()
            .map(|(k, ..)| (k.chain_code, k.public_key))
            .collect();
        let once: std::collections::BTreeSet<_> = payloads.iter().collect();
        let branches = pair.is_none() && once.len() < payloads.len();
        let faulty = pair.is_some() || branches;
        assert_eq!(
            faults.len(),
            if faulty { strings.len() } else { 0 },
            "{row}"
        );
        if branches {
            let said = |f: &mnemonic_engrave::card_fault::Fault| f.sentence.contains(GOOD);
            assert!(faults.iter().all(said), "{row}");
        }
        if let Some((a, b)) = pair {
            let want = format!(": @{a} and @{b} give the same key at the same address: ");
            assert!(faults.iter().all(|f| f.sentence.contains(&want)), "{row}");
        }
        seen[usize::from(pair.is_some())] += 1;
    }
    println!("without and with a pair: {seen:?}, not for a card: {too_large}");
    assert!(other.is_some() || (seen, too_large) == ([47, 50], 143));
}

/// Cards whose two keys meet: across depths, and one key at steps that share an
/// alternative.
fn cards_that_meet() -> [Vec<String>; 4] {
    let (x, x5) = (key(X), below(&key(X), 5));
    let account = "48'/1'/0'";
    [
        card([(&x, account, &[0, 5]), (&x5, "48'/1'/0'/5", &[])], true),
        card([(&x, account, &[0, 1]), (&x, account, &[0, 2])], true),
        card([(&x, account, &[0, 1]), (&x, account, &[2, 1])], true),
        card([(&x, account, &[0, 1]), (&x, account, &[0, 1])], true),
    ]
}

#[test]
fn a_card_with_one_key_twice_is_refused_on_every_road() {
    for strings in cards_that_meet() {
        let input = strings.join("\n") + "\n";
        for more in [&[][..], &["--expect", "descriptor"]] {
            let (out, file) = pack(more, &input);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{said}");
            assert!(!file);
            let want = format!("me: record 0, as given (records count from 0): {NO_BACKUP}");
            assert!(said.lines().any(|l| l == want), "{said}");
        }
        let dir = tempfile::tempdir().unwrap();
        let sealed = dir.path().join("s.uf2");
        let mut args = vec!["seal", "--out", sealed.to_str().unwrap()];
        for s in &strings {
            args.extend(["--plaintext", s]);
        }
        let mut hash = vec!["hash", "--unsealed"];
        hash.extend(strings.iter().map(String::as_str));
        for (args, input) in [
            (&["bundle"][..], &input[..]),
            (&args[..], ""),
            (&hash[..], ""),
        ] {
            let out = me(args, input);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{args:?}: {said}");
            assert!(out.stdout.is_empty() && !sealed.exists());
            assert!(said.contains(NO_BACKUP), "{args:?}: {said}");
        }
    }
}

/// A payload that another program made is still shown, and the fault is named.
#[test]
fn show_names_the_fault_and_still_shows_the_payload() {
    let strings = cards_that_meet()[0].clone();
    let blob = mnemonic_engrave::sysw::pack(strings.clone(), None, 0).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("p.bin");
    std::fs::write(&bin, blob).unwrap();
    let out = me(&["sysw", "show", bin.to_str().unwrap()], "");
    let shown = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{shown}");
    for i in 0..strings.len() {
        let want = format!("public record {i}: md1/mk1 — unconfirmed; {NO_BACKUP}");
        assert!(shown.lines().any(|l| l == want), "{shown}");
    }
}

/// An md1 card without keys and two key cards that give one key.
#[test]
fn key_cards_that_give_one_key_are_no_backup() {
    let (x, x5) = (key(X), below(&key(X), 5));
    let policy = |second: &'static str, steps: &'static [u32]| {
        card([(&x, "48'/1'/0'", &[0, 1]), (&x5, second, steps)], false)
    };
    let mk1 = |k: &Xpub, path: &str| {
        let path = DerivationPath::from_str(path).unwrap();
        let card = mk_codec::KeyCard::new(vec![], Some(Fingerprint::from(FP)), path, *k);
        mk_codec::encode(&card).unwrap()
    };
    let cards = |policy: Vec<String>, second: Vec<String>| {
        [policy, mk1(&x, "48'/1'/0'"), second].concat().join("\n") + "\n"
    };
    let x1 = below(&x, 1);
    let meet = cards(policy("48'/1'/0'/1", &[]), mk1(&x1, "48'/1'/0'/1"));
    let fact = "give the same key at the same address. Nothing was written. Every key of a wallet is a different one.";
    let out = me(&["bundle"], &meet);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(8), "{said}");
    assert!(out.stdout.is_empty() && said.contains(fact), "{said}");
    let (out, file) = pack(&["--expect", "descriptor,cosigner"], &meet);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(8), "{said}");
    assert!(!file && said.contains(fact), "{said}");
    // A payload that claims no wallet is packed, with the warning that any set of
    // cards gets which restores none.
    let (out, file) = pack(&[], &meet);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(
        file && said
            .contains("warning: the md1 card and the mk1 cards do not restore a wallet together: "),
        "{said}"
    );
    // THE CONTROL: the key of X/5, which no address of X at <0;1> uses.
    let part = cards(policy("48'/1'/0'/5", &[]), mk1(&x5, "48'/1'/0'/5"));
    let out = me(&["bundle"], &part);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(!said.contains("same key"), "{said}");
}

/// Accounts of one seed, and a key beside one made from it that no address of the
/// first uses: every road takes the card, and nothing is said of its keys.
#[test]
fn a_card_of_one_person_with_several_keys_is_taken_without_a_word() {
    let (x, y) = (key(X), key(Y));
    for strings in [
        card(
            [(&x, "48'/1'/0'", &[0, 1]), (&y, "48'/1'/1'", &[0, 1])],
            true,
        ),
        card(
            [
                (&x, "48'/1'/0'", &[0, 1]),
                (&below(&x, 5), "48'/1'/0'/5", &[2, 3]),
            ],
            true,
        ),
    ] {
        let input = strings.join("\n") + "\n";
        for (out, what) in [
            (me(&["bundle"], &input), "bundle"),
            (pack(&[], &input).0, "pack"),
        ] {
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{what}: {said}");
            assert!(
                !said.contains("same key") && !said.contains("no backup"),
                "{what}: {said}"
            );
        }
    }
}

/// 60 ordinary wallets as Bitcoin Core, Sparrow, Specter and Coldcard write them, many
/// with several keys of one person: each is packed, with Bitcoin Core's first two
/// addresses, and nothing is said of its keys.
#[test]
fn ordinary_wallets_are_packed_with_bitcoin_cores_addresses() {
    let rows: Vec<&str> = include_str!("vectors/ordinary_wallets.tsv")
        .lines()
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 60);
    for row in rows {
        let col: Vec<&str> = row.split('\t').collect();
        let (out, file) = pack(&["--as", "descriptor"], &col[2].replace("\\n", "\n"));
        let said = text(&out.stderr);
        assert!(out.status.code() == Some(0) && file, "{row}: {said}");
        assert!(!said.contains("same key"), "{row}: {said}");
        for (i, address) in col[4].split(' ').take(2).enumerate() {
            let line = format!("address {i}: {address}");
            assert!(said.lines().any(|l| l.trim() == line), "{line}: {said}");
        }
    }
}

/// No word of one key in two seats, and none of danger, stands in a text about a good
/// wallet that md1 cannot hold.
fn says_that_the_wallet_is_good(said: &str) {
    assert!(said.contains("wallet itself is good"), "{said}");
    assert!(said.contains("no md1 card can hold"), "{said}");
    let lower = said.to_lowercase();
    for word in [
        "same key",
        "duplicate",
        "send no money",
        "danger",
        "invalid",
    ] {
        assert!(!lower.contains(word), "{word}: {said}");
    }
}

/// One extended key at two branches is a good wallet that md1 cannot hold: md
/// restores none from such a card. `--as md1` says so and names the way that takes it,
/// and that way does.
#[test]
fn one_key_at_two_branches_is_packed_as_a_descriptor_and_not_as_md1() {
    for (first, second) in [
        (("X", "/<0;1>/*"), ("X", "/<2;3>/*")),
        (("X", ""), ("X", "/<2;3>/*")),
        (("X", "/<4;5>/*"), ("X", "/*")),
    ] {
        let input = wallet("sortedmulti", first, second);
        let (out, file) = pack(&["--as", "md1"], &input);
        let said = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{input}: {said}");
        assert!(!file && out.stdout.is_empty(), "{input}");
        says_that_the_wallet_is_good(&said);
        assert!(said.contains("me sysw pack --as descriptor"), "{said}");
        assert!(!said.contains("template:"), "{said}");
        let (out, file) = pack(&["--as", "descriptor"], &input);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        assert!(file);
    }
    // THE CONTROL: two keys at two branches.
    let two = wallet("sortedmulti", ("X", "/<0;1>/*"), ("Y", "/<2;3>/*"));
    let (out, file) = pack(&["--as", "md1"], &two);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(file);
}

/// `multi` is packed by `--as md1` alone, so for it no way of `me` is named, with or
/// without `--as`.
#[test]
fn one_key_at_two_branches_of_a_multi_names_no_way_that_refuses() {
    let input = wallet("multi", ("X", "/<0;1>/*"), ("X", "/<2;3>/*"));
    for more in [&["--as", "md1"][..], &[]] {
        let (out, file) = pack(more, &input);
        let said = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{more:?}: {said}");
        assert!(!file);
        says_that_the_wallet_is_good(&said);
        assert!(!said.contains("--as descriptor"), "{said}");
        assert!(said.contains("Keep the descriptor text itself"), "{said}");
    }
}

const TWO_BRANCHES: &str = "this md1 card is no backup, because md restores no wallet from it: its keys @0 and @1 are one extended public key at two branches, <0;1>/* and <2;3>/*, and no md1 card can hold such a wallet. The wallet itself is good. Keep its descriptor text, as the wallet software exports it, whole and with its `#` checksum; and keep this card until you have that text.";
const PACK_IT: &str = " `me sysw pack --as descriptor` makes a payload from that text.";

fn every_road_refuses(strings: &[String], want: &str) {
    let input = strings.join("\n") + "\n";
    let dir = tempfile::tempdir().unwrap();
    let sealed = dir.path().join("s.uf2");
    let mut seal = vec!["seal", "--out", sealed.to_str().unwrap()];
    for s in strings {
        seal.extend(["--plaintext", s]);
    }
    let mut hash = vec!["hash", "--unsealed"];
    hash.extend(strings.iter().map(String::as_str));
    let mut runs = vec![pack(&[], &input), pack(&["--expect", "descriptor"], &input)];
    for (args, input) in [(&["bundle"][..], &input[..]), (&seal, ""), (&hash, "")] {
        runs.push((me(args, input), sealed.exists()));
    }
    for (out, file) in runs {
        let said = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{said}");
        assert!(!file && out.stdout.is_empty(), "{said}");
        assert!(said.contains(want), "{said}");
    }
    let blob = mnemonic_engrave::sysw::pack(strings.to_vec(), None, 0).unwrap();
    let bin = dir.path().join("p.bin");
    std::fs::write(&bin, blob).unwrap();
    let out = me(&["sysw", "show", bin.to_str().unwrap()], "");
    let shown = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{shown}");
    assert!(shown.contains(want), "{shown}");
}

#[test]
fn a_card_of_one_key_at_two_branches_is_no_backup_and_its_wallet_is_good() {
    let x = key(X);
    let account = "48'/1'/0'";
    let strings = card([(&x, account, &[0, 1]), (&x, account, &[2, 3])], true);
    let want = format!("{TWO_BRANCHES}{PACK_IT}");
    every_road_refuses(&strings, &want);
    let out = me(&["bundle"], &(strings.join("\n") + "\n"));
    says_that_the_wallet_is_good(&text(&out.stderr));
    // One key in two spellings, with and without its parent, is one key.
    let mut other = x;
    other.parent_fingerprint = Fingerprint::default();
    assert_ne!(other, x);
    let strings = card([(&x, account, &[0, 1]), (&other, account, &[2, 3])], true);
    every_road_refuses(&strings, &want);
    // Steps that `--as descriptor` does not take: that way is not named.
    let strings = card([(&x, account, &[0, 1]), (&x, account, &[1, 0])], true);
    let out = me(&["bundle"], &(strings.join("\n") + "\n"));
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}");
    says_that_the_wallet_is_good(&said);
    assert!(!said.contains("--as descriptor"), "{said}");
}

/// The same without keys on the md1 card: one origin at two branches. No mk1 card can
/// fill both places.
#[test]
fn a_card_without_keys_that_puts_one_origin_at_two_branches_is_no_backup() {
    let x = key(X);
    let account = "48'/1'/0'";
    let strings = card([(&x, account, &[0, 1]), (&x, account, &[2, 3])], false);
    let out = me(&["bundle"], &(strings.join("\n") + "\n"));
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(8), "{said}");
    says_that_the_wallet_is_good(&said);
    assert!(
        said.contains("@0 and @1") && !said.contains("only one key there"),
        "{said}"
    );
    // THE CONTROL: one origin at one branch is one key in two seats, as before.
    let strings = card([(&x, account, &[0, 1]), (&x, account, &[0, 1])], false);
    let said = text(&me(&["bundle"], &(strings.join("\n") + "\n")).stderr);
    assert!(said.contains("only one key there"), "{said}");
}

/// Three places of one origin: the two that meet are named wherever they stand, and
/// the wallet is called good only when no two of the three meet.
#[test]
fn of_three_places_of_one_origin_the_two_that_meet_are_named() {
    let x = key(X);
    let three = |steps: [&str; 3], keys: bool| {
        let seats = steps.map(|s| (x, origin("48'/1'/0'"), use_site(s)));
        card_of(&seats, keys).unwrap()
    };
    let bundle = |strings: &[String], code: i32| {
        let out = me(&["bundle"], &(strings.join("\n") + "\n"));
        let said = text(&out.stderr);
        assert_eq!(out.status.code(), Some(code), "{said}");
        said
    };
    let (a, b, c) = ("<0;1>/*", "<2;3>/*", "<4;5>/*");
    for (steps, pair) in [([a, b, a], "@0 and @2"), ([b, a, a], "@1 and @2")] {
        let said = bundle(&three(steps, false), 8);
        let want = format!("the policy gives the keys {pair} the same origin, ");
        assert!(said.contains(&want), "{said}");
        assert!(said.contains("only one key there"), "{said}");
        assert!(!said.contains("is good"), "{said}");
    }
    // THE CONTROL: no two of the three meet.
    let said = bundle(&three([a, b, c], false), 8);
    says_that_the_wallet_is_good(&said);
    assert!(said.contains("@0 and @1"), "{said}");
    assert!(!said.contains("only one key there"), "{said}");
    // With the keys on the md1 card.
    let strings = three([a, b, a], true);
    every_road_refuses(
        &strings,
        "@0 and @2 give the same key at the same address: ",
    );
    let said = bundle(&strings, 2);
    assert!(!said.contains("is good"), "{said}");
}

/// Cards that md minted before it had its rule (`tests/fixtures/n1` of
/// descriptor-mnemonic): one placeholder in two places, in a sortedmulti and in a
/// taproot wallet with a leaf. md restores no wallet from them.
#[test]
fn a_card_with_one_placeholder_in_two_places_is_no_backup() {
    for strings in [
        [
            "md1p39ynssqyqfdsssj5qqcy8ppx4zsqqqqqqthgx8egtq4pcwl6u5pgav8y9wdhu37wc",
            "md1p39ynss9wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4l0mn0s9rrxe27fkx2a0",
            "md1p39ynss2reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yqldkj7tvqmtk70",
        ],
        [
            "md1p53hmssqyqfdsssj5qqczj34g5qqqqqqza6p372zc9gwrh7h9q2eke3z77gt4k6a",
            "md1p53hmss9wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4l0mj64nr0ngq2hltr",
            "md1p53hmss2lg0x6vnl4rdcjgnpya7k5edv487ph7e30f8tpwunu5s6h86mzy34eje0",
        ],
    ] {
        every_road_refuses(
            &strings.map(String::from),
            "this md1 card is no backup, because md restores no wallet from it: the policy uses key @0 in more than one place.",
        );
    }
}
