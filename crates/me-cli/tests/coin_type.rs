//! SPEC_network_rule_rest_v0_1 §3.3: the coin type of a written origin path
//! (0h or 1h) against the version of the key beside it. A mismatch is refused
//! (exit 8, nothing written) unless `--accept-coin-type-mismatch` is given.
//! Test names carry the spec's §5 row ids. Published test words only.

use assert_cmd::Command;
use std::path::PathBuf;

const FLAG: &str = "--accept-coin-type-mismatch";

const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const TPUB: &str = "tpubD6NzVbkrYhZ4XgiXtGrdW5XDAPFCL9h7we1vwNCpn8tGbBcgfVYjXyhWo4E1xkh56hjod1RhGjxbaTLV3X4FyWuejifB9jusQ46QzG87VKp";

/// The key inside `KEY_X_C1`: mainnet, derived at m/48'/1'/0'/2'.
const XPUB_48_1: &str = "xpub6EuX7TBEwhFgifQY24vFeMRqeWHGyGCupztDxk7G2ECAqGQ22Fik8E811p8GrM2LfajQzLidXy4qECxhdcxChkjiKhnq2fiVMVjdfSoZQwg";

/// An mk1 card: a mainnet key (xpub) at m/84'/1'/0', fingerprint 73c5da0a.
const MK_X_C1: &str = "mk1qphcqmpqqsqsqqqqqpeutks2zvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qq24s8h4fk2lq2y6
mk1qphcqmpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwlqrw3uq6pjkkt34stcn
";

/// `key:` record: a mainnet key at m/48'/1'/0'/2'.
const KEY_X_C1: &str = "key:5b37336335646130612f3438272f31272f30272f32275d787075623645755837544245776846676966515932347646654d52716557484779474375707a7444786b374732454341714751323246696b3845383131703847724d324c66616a517a4c6964587934714543786864637843686b6a694b686e71326669564d566a6466536f5a517767";

/// A signet card set: its mk1 card (tpub at coin type 1h) and its md1.
const MK_SIG: &str = "mk1qpg397pqqsq5gjlze9eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms6mzamgctgratycf
mk1qpg397pp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3l6fyxg6m66tmvhzh70a
";
const MD_SIG: &str = "md1plq5msqqypfds3cf2qqvzrss59uyw0za5zkux3r03qd8vyv3ad3v8c0
";
/// Two cosigners: an xpub card at 0h, a tpub card at 1h, and their md1.
const CARDS_BOTH: &str = "md1pg2tvyyy5jmprsj5qqcy8ppgtcgu79mg9dcdzxlzegd9sc28aes9w
mk1qpsk2epqqsq6458qupeutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5zskfqvk9fjw0vwu
mk1qpsk2epp806lhaeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9xzetxzkvt380mmq78x34
mk1qpp28xpqqsq6458quzux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezxja6q4uhwydymhw
mk1qpp28xppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6s9gueqw74vflw02a7486
";
/// The same wallet on mainnet: its mk1 card (xpub at 0h) and its md1.
const MK_MAIN: &str = "mk1qprsqhpqqsq3cqtsleeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qp3yxg3dpe854wq4
mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh
";
const MD_MAIN: &str = "md1pua7ssqqypfdsssj5qqcy8ppgtcgu79mg9dcdzxlzqpk47lvacm2yu7
";

/// A template-only `wpkh` md1 at m/84'/1'/0', fingerprint 73c5da0a.
const MD_84_1: &str = "md1pqpm6j8pqqxqqks883w6pg08d298mmf2xqg
";
/// An xpub card for it at m/84'/1'/0'.
const MK_X_84_1: &str = "mk1qp0jqjpqqsq52a6af4eutks2zvzg3vs7pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms8phz7ncempupv6p
mk1qp0jqjpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk37gztfku5vg08q8nand9
";
/// An xpub card of the same seed at m/84'/0'/0'.
const MK_X_84_0: &str = "mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu
mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5
";
/// An xpub card at m/84'/1'/0' with no fingerprint.
const MK_NOFP: &str = "mk1qphwulpqqqqsqqqqqqfsfz9jrc80fvd08jxzqdlwfstzrksdxjxm2ytrwzdxytgd9qudmekcgxw9ra3sr33q8wywp7lr7umdzmgthy6hl0gu
mk1qphwulppv33n0mvnhsxq7wuy8l8h6fvfuhkgs365ueqzqfagjz6thw0m7qemxher6h6cvwh
";

fn wpkh(origin: &str, key: &str) -> String {
    format!("wpkh({origin}{key}/0/*)\n")
}

/// What one run left: exit code, stderr, stdout, and the output file.
struct Run {
    code: Option<i32>,
    stderr: String,
    stdout: String,
    out: Option<Vec<u8>>,
}

fn run(input: &str, args: &[&str], out_flag: &str) -> Run {
    let dir = tempfile::tempdir().expect("tempdir");
    let src: PathBuf = dir.path().join("in.txt");
    let out: PathBuf = dir.path().join("out.bin");
    std::fs::write(&src, input).expect("write input");
    let o = Command::cargo_bin("me")
        .expect("me")
        .args(args)
        .arg("--in")
        .arg(&src)
        .arg(out_flag)
        .arg(&out)
        .output()
        .expect("run me");
    Run {
        code: o.status.code(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        out: std::fs::read(&out).ok(),
    }
}

fn pack(input: &str, extra: &[&str]) -> Run {
    let mut args = vec!["sysw", "pack", "--no-passphrase", "--no-now"];
    args.extend_from_slice(extra);
    run(input, &args, "--out")
}

fn bundle(input: &str, extra: &[&str]) -> Run {
    let mut args = vec!["bundle"];
    args.extend_from_slice(extra);
    run(input, &args, "--manifest")
}

/// Where a key of an S-KEY line comes from (SPEC Amendment 3, C1, and
/// Amendment 5, D2, and Amendment 6, E4).
#[derive(Clone, Copy)]
enum From {
    /// A descriptor key.
    Typed,
    /// A `key:` record.
    Record,
    /// The mk1 card of a `me sysw pack` record.
    Card,
    /// An mk1 card in `me bundle`: both cards are made again.
    BundleCard,
}

/// S-KEY, with `me`'s prefix: SPEC §2 as amended by Amendment 3 (C1).
/// `fp` is the key's fingerprint, where it is known.
fn s_key(who: &str, path: &str, path_test: bool, fp: Option<&str>, from: From) -> String {
    let (path_class, c) = class(path_test);
    let (key_class, c2) = class(!path_test);
    let pfx = if path_test { "xpub" } else { "tpub" };
    let pfx2 = if path_test { "a tpub" } else { "an xpub" };
    let (net, path_net) = (net(!path_test), net(path_test));
    let key = match fp {
        Some(fp) => format!("the key with fingerprint {fp}"),
        None => "this key".to_string(),
    };
    let (again, same, new) = match from {
        From::Typed | From::Record => (
            "rerun with the key and the path it shows, without the flag",
            ", and rerun with that key",
            "rerun with that key and that path",
        ),
        From::Card => (
            "make the mk1 card again with the key and the path it shows",
            ", and make the mk1 card again from that key",
            "make the mk1 card again from that key, with that path",
        ),
        From::BundleCard => (
            "make the cards again with the key and the path it shows: the md1 if it has the wrong path too, and then every mk1 card for the new md1; else only this mk1 card",
            ", and make the mk1 card again from that key",
            "make the md1 with that path and all its mk1 cards for that md1",
        ),
    };
    let again = if matches!(from, From::Record) {
        "use the key and the path it shows: for a mainnet wallet, rerun with them, without the flag; for a test wallet, make md1 and mk1 cards with them, as said below"
    } else {
        again
    };
    let test_wallet = if matches!(from, From::Record) && path_test {
        format!(
            "do not pack a key: record: the SeedHammer's composer makes mainnet wallets only. Make \
             the wallet's md1 and mk1 cards on the computer with md encode and mk encode, with the \
             key exported at {path} with its signer set to a test network (a tpub), and pack those \
             cards"
        )
    } else {
        format!("export the key again at {path} with its signer set to {path_net} ({pfx2}){same}")
    };
    format!(
        "me: network mismatch (coin type): {who}'s path {path} is a {path_class} path (coin type {c}h), \
         but {who} is a {key_class} key ({pfx}). Nothing was written. If this wallet already exists, \
         first look up the path of {key} in the wallet's own software. If it shows another path, \
         {again}. If it shows {path} and the wallet is on {net}, change neither key nor path (another \
         path is another wallet): add {FLAG}; the output is then for {net} and this warning is \
         printed every time. If the wallet, old or new, is for {path_net}, {test_wallet}. For a new \
         wallet on {net}, export \
         the key again from its signer at the {key_class} path (coin type {c2}h), and {new}.\n"
    )
}

/// SPEC Amendment 1, A1: no mk1 card of the fingerprint has the slot's path.
fn s_bundle_two_paths(path: &str, path_test: bool, card_path: &str) -> String {
    let (path_class, c) = class(path_test);
    let (key_class, _) = class(!path_test);
    let pfx = if path_test { "xpub" } else { "tpub" };
    format!(
        "me: network mismatch (coin type): the md1 card's path {path} for key @0 is a {path_class} \
         path (coin type {c}h), but the mk1 card 73c5da0a for it is a {key_class} key ({pfx}) at \
         {card_path}. Nothing was written. The two cards name different paths, so they do not \
         restore a wallet together. Check the key and path in the wallet software or, for a new wallet, on the signer. If the md1 card is wrong, make it again, and then every mk1 card for the new md1. If the mk1 card is wrong, make it again with that key and path. {FLAG} writes the output all the same, but the cards still do not restore a wallet together.\n"
    )
}

/// SPEC Amendment 1, A1, with the flag.
fn s_ok_two_paths(path: &str, path_test: bool, card_path: &str) -> String {
    format!(
        "warning: network mismatch (coin type) accepted with {FLAG}: the md1 card's path {path} \
         for key @0 is a {} path, but the mk1 card 73c5da0a is at {card_path}. These two cards name different paths and do not restore a wallet together: check both before you engrave them.\n",
        class(path_test).0
    )
}

/// S-OK, as SPEC §2 writes it. The key is of the other class than the path.
fn s_ok(who: &str, path: &str, path_test: bool) -> String {
    let only = if path_test { "mainnet" } else { "test-network" };
    format!(
        "warning: network mismatch (coin type) accepted with {FLAG}: {who}'s path {path} is a {} \
         path; the output is for {}. A signer or recovery tool that looks only at {only} paths \
         will not find coins sent here.\n",
        class(path_test).0,
        net(!path_test)
    )
}

fn class(test: bool) -> (&'static str, u8) {
    if test {
        ("test-network", 1)
    } else {
        ("mainnet", 0)
    }
}

fn net(test: bool) -> &'static str {
    if test {
        "a test network"
    } else {
        "mainnet"
    }
}

fn mismatch_lines(stderr: &str) -> usize {
    stderr
        .lines()
        .filter(|l| l.contains("network mismatch (coin type)"))
        .count()
}

/// Refused: exit 8, nothing written, and `line` once on stderr.
fn assert_refused(r: &Run, line: &str) {
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    assert!(r.out.is_none(), "a file was written");
    assert!(r.stdout.is_empty(), "stdout: {}", r.stdout);
    assert_line(r, line);
}

/// `line` is one whole line of stderr, once.
fn assert_line(r: &Run, line: &str) {
    let want = line.trim_end_matches('\n');
    let n = r.stderr.lines().filter(|l| *l == want).count();
    assert_eq!(n, 1, "want:\n{line}got:\n{}", r.stderr);
}

/// Accepted with the flag: exit 0, a file, and the S-OK line.
fn assert_accepted(r: &Run, line: &str) {
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(r.out.is_some(), "no file");
    assert_line(r, line);
}

fn assert_silent(r: &Run) {
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(r.out.is_some(), "no file");
    assert_eq!(mismatch_lines(&r.stderr), 0, "{}", r.stderr);
}

#[test]
fn r6_1_descriptor_tpub_at_coin_type_0() {
    let d = wpkh("[00000000/84h/0h/0h]", TPUB);
    let r = pack(&d, &["--as", "descriptor"]);
    assert_refused(
        &r,
        &s_key("key @0", "m/84h/0h/0h", false, None, From::Typed),
    );
    // The reading of the descriptor comes first, as today.
    let at = |s: &str| r.stderr.find(s).unwrap_or_else(|| panic!("{}", r.stderr));
    assert!(at("address 0: tb1") < at("network mismatch"));
    let ok = pack(&d, &["--as", "descriptor", FLAG]);
    assert_accepted(&ok, &s_ok("key @0", "m/84h/0h/0h", false));
}

/// The same check on the md1 form. md1 needs a key whose depth and child
/// number agree with its origin: the depth-4 key of `KEY_X_C1`.
#[test]
fn r6_1_md1_form() {
    let d = format!("wsh(sortedmulti(1,[73c5da0a/48h/1h/0h/2h]{XPUB_48_1}/<0;1>/*))\n");
    let r = pack(&d, &["--as", "md1"]);
    assert_refused(
        &r,
        &s_key(
            "key @0",
            "m/48h/1h/0h/2h",
            true,
            Some("73c5da0a"),
            From::Typed,
        ),
    );
    let ok = pack(&d, &["--as", "md1", FLAG]);
    assert_accepted(&ok, &s_ok("key @0", "m/48h/1h/0h/2h", true));
}

#[test]
fn r6_2_descriptor_xpub_at_coin_type_1() {
    let d = wpkh("[00000000/84h/1h/0h]", XPUB);
    let r = pack(&d, &["--as", "descriptor"]);
    assert_refused(&r, &s_key("key @0", "m/84h/1h/0h", true, None, From::Typed));
    let ok = pack(&d, &["--as", "descriptor", FLAG]);
    assert_accepted(&ok, &s_ok("key @0", "m/84h/1h/0h", true));
}

#[test]
fn r6_4_bundle_signet_md1_mainnet_mk1() {
    let set = format!("{MK_MAIN}{MD_SIG}");
    let r = bundle(&set, &[]);
    let (slot, card) = ("m/48h/1h/0h/2h", "m/84h/0h/0h");
    assert_refused(&r, &s_bundle_two_paths(slot, true, card));
    assert_eq!(mismatch_lines(&r.stderr), 1, "{}", r.stderr);
    assert!(
        !r.stderr.contains("backup needs"),
        "a checklist: {}",
        r.stderr
    );
    let ok = bundle(&set, &[FLAG]);
    assert_accepted(&ok, &s_ok_two_paths(slot, true, card));
    assert!(ok.stderr.contains("backup needs"), "{}", ok.stderr);
}

#[test]
fn r6_5_bundle_mainnet_md1_signet_mk1() {
    let set = format!("{MK_SIG}{MD_MAIN}");
    let r = bundle(&set, &[]);
    let (slot, card) = ("m/48h/0h/0h/2h", "m/84h/1h/0h");
    assert_refused(&r, &s_bundle_two_paths(slot, false, card));
    assert_accepted(&bundle(&set, &[FLAG]), &s_ok_two_paths(slot, false, card));
}

/// Where a card of the fingerprint has the slot's path, the card's S-KEY is the
/// only line (Amendment 5, D1), also when another card of that fingerprint,
/// read first, has another path.
#[test]
fn bundle_slot_path_of_a_card_gives_s_key_alone() {
    let card = s_key(
        "the mk1 card 73c5da0a",
        "m/84h/1h/0h",
        true,
        Some("73c5da0a"),
        From::BundleCard,
    );
    for set in [
        format!("{MD_84_1}{MK_X_84_1}"),
        format!("{MD_84_1}{MK_X_84_0}{MK_X_84_1}"),
    ] {
        let r = bundle(&set, &[]);
        assert_refused(&r, &card);
        assert_eq!(mismatch_lines(&r.stderr), 1, "{}", r.stderr);
        let ok = bundle(&set, &[FLAG]);
        assert_accepted(&ok, &s_ok("the mk1 card 73c5da0a", "m/84h/1h/0h", true));
        assert_eq!(mismatch_lines(&ok.stderr), 1, "{}", ok.stderr);
    }
}

#[test]
fn r6_6_bundle_matching_cards_control() {
    assert_silent(&bundle(&format!("{MK_SIG}{MD_SIG}"), &[]));
    assert_silent(&bundle(&format!("{MK_MAIN}{MD_MAIN}"), &[]));
}

/// mk1 cards of both networks in one bundle: refused, and no flag lifts it
/// (review finding I-7). The first set is the review's `cards.both`: every card
/// agrees with its own path and its own md1 slot.
#[test]
fn r6_11_bundle_cards_of_both_networks() {
    let line = |main: &str, test: &str| {
        format!(
            "me: network mismatch: the mk1 card {main} is a mainnet key (xpub), but the mk1 card \
             {test} is a test-network key (tpub), and the keys of one wallet are all for one \
             network. Nothing was written. If these are cards of two wallets, change no card: run me \
             bundle once for each wallet. If they are of one wallet, export the key of the wrong one \
             again at the same path with its signer set to the wallet's network, make that mk1 card \
             again, then rerun.\n"
        )
    };
    let two = line("73c5da0a at m/48h/0h/0h/2h", "b8688df1 at m/48h/1h/0h/2h");
    for extra in [&[][..], &[FLAG][..]] {
        let r = bundle(CARDS_BOTH, extra);
        assert_refused(&r, &two);
        assert!(!r.stderr.contains("backup needs"), "{}", r.stderr);
    }
    // One seed with a card of each network is the same refusal.
    let one = line("73c5da0a at m/84h/0h/0h", "73c5da0a at m/84h/1h/0h");
    assert_refused(&bundle(&format!("{MK_MAIN}{MK_SIG}{MD_SIG}"), &[]), &one);
    // Hard before soft: a card with a coin-type mismatch adds no soft line.
    let r = bundle(&format!("{MK_SIG}{MK_X_C1}"), &[]);
    assert_refused(
        &r,
        &line("73c5da0a at m/84h/1h/0h", "73c5da0a at m/84h/1h/0h"),
    );
    assert_eq!(mismatch_lines(&r.stderr), 0, "{}", r.stderr);
    // Two wallets, one of each network: refused together, each passes alone.
    let (main, sig) = (format!("{MD_MAIN}{MK_MAIN}"), format!("{MD_SIG}{MK_SIG}"));
    assert_refused(&bundle(&format!("{main}{sig}"), &[]), &one);
    assert_silent(&bundle(&main, &[]));
    assert_silent(&bundle(&sig, &[]));
}

/// Cards whose fingerprint is `00000000`: an xpub at m/84'/1'/0' and one at
/// m/84'/0'/0', and a template-only `wpkh` md1 at m/84'/1'/0'.
const MK_Z_84_1: &str = "mk1qp0a8apqqsq52a6af5qqqqqqzvzg3vs7pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsept0q8epxx5z799
mk1qp0a8app3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3l5l4m2dwe4d3eug4yu2
";
const MK_Z_84_0: &str = "mk1qpcd2kpqqsq52a6af5qqqqqqqvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qcllpwwtrychxaxx
mk1qpcd2kpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6n0p42mc58wmhwj7hunnl2
";
const MD_Z_84_1: &str = "md1pqpm6j8pqqxqqksqqqqqqqkjc6v2ny2mg28
";

/// A card with no fingerprint, or with `00000000` (Amendment 7, G3), is named
/// `the mk1 card`.
#[test]
fn card_without_a_fingerprint_is_named_the_mk1_card() {
    let r = bundle(MK_NOFP, &[]);
    assert_refused(
        &r,
        &s_key("the mk1 card", "m/84h/1h/0h", true, None, From::Card),
    );
    let r = bundle(&format!("{MK_NOFP}{MK_SIG}"), &[]);
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    assert_line(
        &r,
        "me: network mismatch: the mk1 card at m/84h/1h/0h is a mainnet key (xpub), but the mk1 card 73c5da0a at m/84h/1h/0h is \
         a test-network key (tpub), and the keys of one wallet are all for one network. Nothing \
         was written. If these are cards of two wallets, change no card: run me bundle once for \
         each wallet. If they are of one wallet, export the key of the wrong one again at the same \
         path with its signer set to the wallet's network, make that mk1 card again, then rerun.\n",
    );

    // `00000000`: the card's own line, in a bundle and in a payload.
    let line = |from| s_key("the mk1 card", "m/84h/1h/0h", true, None, from);
    let ok_line = s_ok("the mk1 card", "m/84h/1h/0h", true);
    assert_refused(&bundle(MK_Z_84_1, &[]), &line(From::Card));
    let accepted = bundle(MK_Z_84_1, &[FLAG]);
    assert_accepted(&accepted, &ok_line);
    assert!(!accepted.stderr.contains("[00000000/"));
    assert!(accepted.stderr.contains("no fingerprint"));
    assert_refused(&pack(MK_Z_84_1, &[]), &line(From::Card));
    assert_accepted(&pack(MK_Z_84_1, &[FLAG]), &ok_line);
    // Both networks.
    let r = bundle(&format!("{MK_Z_84_0}{MK_SIG}"), &[]);
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    assert_line(
        &r,
        "me: network mismatch: the mk1 card at m/84h/0h/0h is a mainnet key (xpub), but the mk1 card 73c5da0a at m/84h/1h/0h is \
         a test-network key (tpub), and the keys of one wallet are all for one network. Nothing \
         was written. If these are cards of two wallets, change no card: run me bundle once for \
         each wallet. If they are of one wallet, export the key of the wrong one again at the same \
         path with its signer set to the wallet's network, make that mk1 card again, then rerun.\n",
    );
    // The md1 slot's path against the card's (A1).
    let set = format!("{MD_Z_84_1}{MK_Z_84_0}");
    let (slot, card) = ("m/84h/1h/0h", "m/84h/0h/0h");
    let no_fp = |line: String| line.replace("the mk1 card 73c5da0a", "the mk1 card");
    assert_refused(
        &bundle(&set, &[]),
        &no_fp(s_bundle_two_paths(slot, true, card)),
    );
    assert_accepted(
        &bundle(&set, &[FLAG]),
        &no_fp(s_ok_two_paths(slot, true, card)),
    );
}

/// A refused bundle renders no plate preview.
#[cfg(unix)]
#[test]
fn refused_bundle_preview_writes_no_plates() {
    use std::os::unix::fs::PermissionsExt;
    let tools = tempfile::tempdir().expect("tempdir");
    let log = tools.path().join("log");
    let stub = tools.path().join("me-preview");
    let script = format!(
        "#!/bin/sh\necho \"$1\" >> '{}'\n\
         if [ \"$1\" = \"--version\" ]; then echo 'me-preview {}'; exit 0; fi\n\
         while [ $# -gt 0 ]; do if [ \"$1\" = \"--out\" ]; then o=\"$2\"; fi; shift; done\n\
         cat > /dev/null; printf '<svg/>' > \"$o\"\n",
        log.display(),
        env!("CARGO_PKG_VERSION"),
    );
    std::fs::write(&stub, script).expect("write stub");
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let run = |input: &str, extra: &[&str]| {
        let plates = tempfile::tempdir().expect("tempdir");
        let o = Command::cargo_bin("me")
            .expect("me")
            .env("ME_PREVIEW_BIN", &stub)
            .args(["bundle", "--preview"])
            .arg(plates.path())
            .args(extra)
            .write_stdin(input.to_string())
            .output()
            .expect("run me");
        let count = std::fs::read_dir(plates.path()).expect("read").count();
        (o.status.code(), count)
    };
    // The coin-type refusal, then the both-networks one.
    assert_eq!(run(MK_X_C1, &[]), (Some(8), 0));
    assert_eq!(run(CARDS_BOTH, &[]), (Some(8), 0));
    assert_eq!(run(CARDS_BOTH, &[FLAG]), (Some(8), 0));
    assert!(!log.exists(), "the sidecar was run");
    // Control: with the flag the same card is rendered.
    let (code, plates) = run(MK_X_C1, &[FLAG]);
    assert_eq!(code, Some(0));
    assert!(plates > 0, "no plate: the refusals above prove nothing");
}

#[test]
fn r6_7_no_written_origin_control() {
    let d = wpkh("", TPUB);
    assert_silent(&pack(&d, &["--as", "descriptor"]));
}

#[test]
fn bundle_checks_each_mk1_cards_own_path() {
    let r = bundle(MK_X_C1, &[]);
    assert_refused(
        &r,
        &s_key(
            "the mk1 card 73c5da0a",
            "m/84h/1h/0h",
            true,
            Some("73c5da0a"),
            From::Card,
        ),
    );
    let ok = bundle(MK_X_C1, &[FLAG]);
    assert_accepted(&ok, &s_ok("the mk1 card 73c5da0a", "m/84h/1h/0h", true));
}

#[test]
fn r6_9_key_record() {
    let input = format!("{KEY_X_C1}\n");
    let r = pack(&input, &[]);
    assert_refused(
        &r,
        &s_key(
            "record 0",
            "m/48h/1h/0h/2h",
            true,
            Some("73c5da0a"),
            From::Record,
        ),
    );
    let ok = pack(&input, &[FLAG]);
    assert_accepted(&ok, &s_ok("record 0", "m/48h/1h/0h/2h", true));
}

#[test]
fn r6_10_mk1_record() {
    let r = pack(MK_X_C1, &[]);
    assert_refused(
        &r,
        &s_key(
            "the mk1 card 73c5da0a",
            "m/84h/1h/0h",
            true,
            Some("73c5da0a"),
            From::Card,
        ),
    );
    assert_eq!(
        mismatch_lines(&r.stderr),
        1,
        "one line per card: {}",
        r.stderr
    );
    let ok = pack(MK_X_C1, &[FLAG]);
    assert_accepted(&ok, &s_ok("the mk1 card 73c5da0a", "m/84h/1h/0h", true));
}

/// One line per mismatched key, in record order, and no passphrase is made or
/// shown for a payload that is not written.
#[test]
fn one_line_per_record_before_the_passphrase() {
    let input = format!("{MK_X_C1}{KEY_X_C1}\n");
    let r = run(&input, &["sysw", "pack"], "--out");
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    assert!(r.out.is_none());
    assert_eq!(mismatch_lines(&r.stderr), 2, "{}", r.stderr);
    let at = |s: &str| r.stderr.find(s).unwrap_or_else(|| panic!("{}", r.stderr));
    assert!(at("the mk1 card 73c5da0a's") < at("record 2's"));
    assert!(!r.stderr.contains("passphrase"), "{}", r.stderr);
}

/// The flag changes no byte where nothing mismatches, and prints nothing.
#[test]
fn flag_with_nothing_to_accept() {
    let d = wpkh("[00000000/84h/0h/0h]", XPUB);
    let plain = pack(&d, &["--as", "descriptor"]);
    let flagged = pack(&d, &["--as", "descriptor", FLAG]);
    assert_silent(&flagged);
    assert_eq!(plain.out, flagged.out);
    assert_eq!(plain.stderr.lines().count(), flagged.stderr.lines().count());
}

/// A path with no coin type (45h) is not checked.
#[test]
fn no_coin_type_control() {
    let d = wpkh("[00000000/45h/1h/0h]", XPUB);
    assert_silent(&pack(&d, &["--as", "descriptor"]));
}

#[test]
fn help_names_the_flag_and_the_refusal() {
    for args in [&["sysw", "pack", "--help"][..], &["bundle", "--help"][..]] {
        let o = Command::cargo_bin("me")
            .unwrap()
            .args(args)
            .env("COLUMNS", "10000")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            text.contains(
                "Go on when an origin path's coin type (0h or 1h) disagrees with its key or the \
                 network; the output is for the run's network, every path is kept as written, and \
                 a warning is printed each time"
            ),
            "{text}"
        );
        assert!(text.contains("a network mismatch,"), "{text}");
    }
}

#[test]
fn pack_of_md1_and_mk1_mentions_all_affected_cards() {
    let r = pack(&format!("{MD_84_1}{MK_X_84_1}"), &[]);
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    let both =
        "make the cards again with the key and the path it shows: the md1 if it has the wrong path too, and then every mk1 card for the new md1; else only this mk1 card";
    assert!(r.stderr.contains(both), "{}", r.stderr);
}

#[test]
fn differing_slot_paths_do_not_recommend_the_override_as_a_fix() {
    let r = bundle(&format!("{MK_X_84_1}{MD_SIG}"), &[]);
    assert_eq!(r.code, Some(8));
    assert!(!r.stderr.contains("change neither"), "{}", r.stderr);
    assert!(
        r.stderr.contains("still do not restore a wallet together"),
        "{}",
        r.stderr
    );
}

/// Slot @0's card has another path than its slot; slot @1's card agrees with its
/// slot and keeps its own remedy.
#[test]
fn a_conflict_in_one_slot_leaves_the_other_cosigners_line_alone() {
    let cards = "md1pq2tvywz2sqrqsuy9p0prnchdq4hp5gmug688td5aruz0sr
mk1qpw334pqqsq6458qupeutks2q5zg3vs7htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v5nxkpttpy90q746
mk1qpw334pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f6xxh6w8s4u52mf8ry0a
mk1qp453wpqqsq6458quzux3r03z5zg3vs7htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4vmhg02x27ljguzmt
mk1qp453wpp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr42kj9cyvr8vsdxgdhrlts\n";
    let r = bundle(cards, &[]);
    let other = s_key(
        "the mk1 card b8688df1",
        "m/48h/1h/0h/2h",
        true,
        Some("b8688df1"),
        From::BundleCard,
    );
    let slot = s_bundle_two_paths("m/48h/1h/0h/2h", true, "m/48h/0h/0h/2h");
    assert_eq!(r.code, Some(8), "{}", r.stderr);
    assert_eq!(r.stderr, format!("{other}{slot}"));
}

#[test]
fn descriptor_mismatch_names_supplied_zpub() {
    let d = wpkh("[00000000/84h/1h/0h]", "zpub6qpFgGWoG7bKmDDMvmwHBvg6inZAb2KF2Vg8h4fKJ2ickSZ71PsMmRg1FyRWAS6PqPCSzd5CB6PHixx64k6q5svZNZd9bEoCWJuMSkSRzJx");
    let r = pack(&d, &["--as", "descriptor"]);
    let expected = s_key("key @0", "m/84h/1h/0h", true, None, From::Typed);
    assert_refused(&r, &expected.replace("(xpub)", "(zpub)"));
}
