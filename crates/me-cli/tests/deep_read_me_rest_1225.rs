//! Rows of the deep read of 2026-12-25, part me-rest: a wallet file whose keys
//! have their own paths, and ways out that made another wallet.

/// Published test keys, depth 4 and child 2h, so `--as md1` takes them too.
const A: &str = "xpub6E2rvigzB4BN1V7YMyLy6xPN4aJGtJ899FGsVCMCmfGWFJKGDp1u4bMiXcVLsxDsEcABDxCpLm9qj58PRYHgwQxhwP1s263XThyyjdsnQh6";
const B: &str = "xpub6DiYrfRwNnjeX4vHsWMajJVFKrbEEnu8gAW9vDuQzgTWEsEHE16sGWeXXUV1LBWQE1yCTmeprSNcqZ3W74hqVdgDbtYHUv3eM4W2TEUhpan";

/// The key with other version bytes, the same key otherwise.
fn versioned(key: &str, version: u32) -> String {
    let mut b = bitcoin::base58::decode_check(key).unwrap();
    b[..4].copy_from_slice(&version.to_be_bytes());
    bitcoin::base58::encode_check(&b)
}

fn ypub(key: &str) -> String {
    versioned(key, 0x049d_7cb2)
}

/// `me sysw pack` on this document: exit code, stderr, records.
fn run(args: &[&str], document: &str) -> (Option<i32>, String, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let (doc, bin) = (dir.path().join("in.txt"), dir.path().join("p.bin"));
    std::fs::write(&doc, document).unwrap();
    let out = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--no-passphrase"])
        .args(args)
        .arg("--in")
        .arg(&doc)
        .arg("--out")
        .arg(&bin)
        .output()
        .unwrap();
    let records = std::fs::read(&bin)
        .map(|b| {
            mnemonic_engrave::sysw::open(&b, None)
                .unwrap()
                .public
                .clone()
        })
        .unwrap_or_default();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code(), err, records)
}

fn descriptor(document: &str) -> String {
    let (code, err, records) = run(&["--as", "descriptor"], document);
    assert_eq!(code, Some(0), "{document}\n{err}");
    assert_eq!(records.len(), 1, "{err}");
    records[0].clone()
}

/// The refusal's text on one line, so a wrapped sentence can be matched.
fn refused(args: &[&str], document: &str) -> String {
    let (code, err, records) = run(args, document);
    assert_eq!(code, Some(2), "{document}\n{err}");
    assert!(records.is_empty(), "{records:?}");
    err.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// BlueWallet's own shape. `head` is what stands between `Policy:` and the keys.
fn bluewallet(head: &str, above_a: &str, above_b: &str) -> String {
    format!(
        "# BlueWallet Multisig setup file\n#\nName: vault\nPolicy: 2 of 2\n{head}\n\
         {above_a}4BBAA801: {A}\n{above_b}DC567276: {B}\n"
    )
}

const GLOBAL: &str = "Derivation: m/48'/0'/0'/2'\nFormat: P2WSH\n";
const OWN: &str = "# derivation: m/48'/0'/1'/2'\n";

// ── C-1 ─────────────────────────────────────────────────────────────────────

/// BlueWallet writes a cosigner's own path as a comment above its line.
#[test]
fn c1_a_cosigner_keeps_the_path_written_above_it() {
    let got = descriptor(&bluewallet(GLOBAL, "", OWN));
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/0h/2h]{A}")),
        "{got}"
    );
    assert!(
        got.contains(&format!("[dc567276/48h/0h/1h/2h]{B}")),
        "{got}"
    );
}

/// The comment is for the next cosigner only: BlueWallet writes none above a
/// key that is at the file's own path.
#[test]
fn c1_the_next_cosigner_goes_back_to_the_common_path() {
    let got = descriptor(&bluewallet(GLOBAL, OWN, ""));
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/1h/2h]{A}")),
        "{got}"
    );
    assert!(
        got.contains(&format!("[dc567276/48h/0h/0h/2h]{B}")),
        "{got}"
    );
}

/// Every key at its own path: BlueWallet writes no `Derivation:` line at all.
#[test]
fn c1_a_file_with_only_own_paths_needs_no_common_one() {
    let doc = bluewallet("Format: P2WSH\n", "# derivation: m/48'/0'/0'/2'\n", OWN);
    let got = descriptor(&doc);
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/0h/2h]{A}")),
        "{got}"
    );
    assert!(
        got.contains(&format!("[dc567276/48h/0h/1h/2h]{B}")),
        "{got}"
    );
}

/// The md1 form of the same file is the md1 form of the right descriptor.
#[test]
fn c1_the_md1_cards_carry_the_own_path_too() {
    let (code, err, from_file) = run(&["--as", "md1"], &bluewallet(GLOBAL, "", OWN));
    assert_eq!(code, Some(0), "{err}");
    let right = format!(
        "wsh(sortedmulti(2,[4bbaa801/48h/0h/0h/2h]{A}/<0;1>/*,[dc567276/48h/0h/1h/2h]{B}/<0;1>/*))"
    );
    let (code, err, from_descriptor) = run(&["--as", "md1"], &right);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(from_file, from_descriptor);
}

#[test]
fn c1_an_own_path_that_is_no_path_is_refused() {
    let text = refused(
        &["--as", "descriptor"],
        &bluewallet(GLOBAL, "", "# derivation: unknown\n"),
    );
    assert!(text.contains("is not a path: `unknown`"), "{text}");
}

/// An ordinary comment stays a comment.
#[test]
fn c1_other_comments_are_still_skipped() {
    let got = descriptor(&bluewallet(
        GLOBAL,
        "# derivation of this key is known\n",
        "",
    ));
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/0h/2h]{A}")),
        "{got}"
    );
}

/// Coldcard and Sparrow write a cosigner's own path as a new `Derivation:` line,
/// which holds for the cosigners below it until the next one.
#[test]
fn c1_a_new_derivation_line_is_the_path_of_the_keys_below_it() {
    let sparrow = bluewallet(
        "Format: P2WSH\n",
        "Derivation: m/48'/0'/0'/2'\n",
        "\nDerivation: m/48'/0'/1'/2'\n",
    );
    let got = descriptor(&sparrow);
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/0h/2h]{A}")),
        "{got}"
    );
    assert!(
        got.contains(&format!("[dc567276/48h/0h/1h/2h]{B}")),
        "{got}"
    );
    // The same path for both, written once: Coldcard does not repeat it.
    let once = bluewallet("Format: P2WSH\n", "Derivation: m/48'/0'/1'/2'\n", "");
    let got = descriptor(&once);
    assert_eq!(got.matches("/48h/0h/1h/2h]").count(), 2, "{got}");
}

/// Two paths and no cosigner between them: the file does not say which holds.
#[test]
fn c1_two_paths_above_one_cosigner_are_refused() {
    let line = "Derivation: m/48'/0'/1'/2'\n";
    for doc in [
        bluewallet(&format!("{line}{GLOBAL}"), "", ""),
        bluewallet(GLOBAL, "", &format!("{OWN}Derivation: m/48'/0'/3'/2'\n")),
        bluewallet(GLOBAL, "", &format!("{OWN}# derivation: m/48'/0'/3'/2'\n")),
    ] {
        let text = refused(&["--as", "descriptor"], &doc);
        assert!(
            text.contains("with no cosigner line between them"),
            "{text}"
        );
    }
}

/// Sparrow reads the comment in any case and with a space before the colon.
#[test]
fn c1_the_comment_is_read_in_every_spelling() {
    for own in [
        "#derivation: m/48'/0'/1'/2'\n",
        "# Derivation: m/48'/0'/1'/2'\n",
        "# derivation : m/48h/0h/1h/2h \n",
        "# derivation:m/48'/0'/1'/2'\r\n",
    ] {
        let got = descriptor(&bluewallet(GLOBAL, "", own));
        assert!(
            got.contains(&format!("[dc567276/48h/0h/1h/2h]{B}")),
            "{own:?}: {got}"
        );
    }
}

/// A file with a key that has no path names the way to give one, and it works.
#[test]
fn c1_the_refusal_of_a_missing_path_leads_to_the_wallet() {
    let text = refused(
        &["--as", "descriptor"],
        &bluewallet("Format: P2WSH\n", "", ""),
    );
    assert!(
        text.contains("`Derivation: <path>` above each cosigner's line"),
        "{text}"
    );
}

/// Two keys of one seed, or of masters nobody knows, have one fingerprint.
#[test]
fn c1_two_cosigners_may_have_one_fingerprint() {
    let doc = bluewallet(GLOBAL, "", OWN).replace("DC567276", "4BBAA801");
    let got = descriptor(&doc);
    assert!(
        got.contains(&format!("[4bbaa801/48h/0h/0h/2h]{A}"))
            && got.contains(&format!("[4bbaa801/48h/0h/1h/2h]{B}")),
        "{got}"
    );
    let unknown = bluewallet(GLOBAL, "", "")
        .replace("DC567276", "00000000")
        .replace("4BBAA801", "00000000");
    let got = descriptor(&unknown);
    assert!(
        got.starts_with(&format!("wsh(sortedmulti(2,{A}/<0;1>/*,{B}/<0;1>/*))")),
        "{got}"
    );
}

// ── I-1 ─────────────────────────────────────────────────────────────────────

/// A fingerprint without a path: `me` makes up neither a path nor a script.
#[test]
fn i1_no_path_is_made_up_for_a_fingerprint_alone() {
    let supplied = format!("[4bbaa801]{A}");
    let text = refused(&["--as", "descriptor"], &supplied);
    assert!(!text.contains("84h/0h/0h"), "{text}");
    assert!(!text.contains("drop the brackets"), "{text}");
    assert!(text.contains(&format!("`[4bbaa801/<path>]{A}`")), "{text}");
    // As told, with the path a wallet program shows, less its `m/`.
    let got = descriptor(&format!("[4bbaa801/49'/0'/0']{A}"));
    assert!(got.starts_with("sh(wpkh([4bbaa801/49h/0h/0h]"), "{got}");
}

// ── I-2 ─────────────────────────────────────────────────────────────────────

/// A `ypub` in a multisig: the way out is the same descriptor with that key.
#[test]
fn i2_a_ypub_in_a_multisig_is_not_answered_with_a_one_key_wallet() {
    let with = |a: &str, b: &str| {
        format!(
            "wsh(sortedmulti(2,[4bbaa801/48h/0h/0h/2h]{a}/<0;1>/*,\
             [dc567276/48h/0h/0h/2h]{b}/<0;1>/*))"
        )
    };
    let doc = with(&ypub(A), &ypub(B));
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(!text.contains("wpkh("), "{text}");
    assert!(text.contains(&format!("`{A}`")), "{text}");
    // As told: one key in its place, the rest as it is; then the other.
    let next = doc.replace(&ypub(A), A);
    let text = refused(&["--as", "descriptor"], &next);
    assert!(text.contains(&format!("`{B}`")), "{text}");
    let got = descriptor(&next.replace(&ypub(B), B));
    assert!(got.starts_with(&with(A, B)), "{got}");
}

/// The script the person wrote stays.
#[test]
fn i2_the_written_script_is_kept() {
    let doc = format!("wpkh([4bbaa801/84h/0h/0h]{}/<0;1>/*)", ypub(A));
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(!text.contains("sh(wpkh("), "{text}");
}

/// A bare key whose path names its script gets that script.
#[test]
fn i2_a_bare_multisig_cosigner_is_not_answered_with_a_one_key_wallet() {
    let doc = format!("[4bbaa801/48h/0h/0h/2h]{}", ypub(A));
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(!text.contains("wpkh("), "{text}");
    assert!(
        text.contains("wsh(sortedmulti(<k>,[4bbaa801/48h/0h/0h/2h]xpub"),
        "{text}"
    );
}

/// A setup file with a `ypub` cosigner gets the same key as `xpub`, and it packs.
#[test]
fn i2_a_ypub_cosigner_line_names_the_converted_key() {
    let head = "Derivation: m/48'/0'/0'/1'\nFormat: P2SH-P2WSH\n";
    let right = bluewallet(head, "", "");
    let doc = right.replace(A, &ypub(A));
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(text.contains("This file has a `ypub` key"), "{text}");
    assert!(text.contains(&format!("`{A}`")), "{text}");
    assert_eq!(descriptor(&doc.replace(&ypub(A), A)), descriptor(&right));
}

/// An `xprv` can spend: the refusal says that it is private and shows nothing.
#[test]
fn a_private_key_is_called_private() {
    let xprv = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";
    for doc in [
        xprv.to_string(),
        format!("wpkh([3442193e/84h/0h/0h]{xprv}/<0;1>/*)"),
        bluewallet(GLOBAL, "", "").replace(B, xprv),
    ] {
        let text = refused(&["--as", "descriptor"], &doc);
        assert!(text.contains("PRIVATE"), "{text}");
        assert!(text.contains("Export the public descriptor"), "{text}");
        assert!(
            !text.contains("rMPHi") && !text.contains("xprv9s21"),
            "{text}"
        );
    }
}

/// A file with no `Policy:` line is told that, not that it declares 0 keys.
#[test]
fn a_missing_policy_line_is_named() {
    let doc = bluewallet(GLOBAL, "", "").replace("Policy: 2 of 2\n", "");
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(text.contains("no `Policy:` header"), "{text}");
    assert!(text.contains("`Policy: <k> of 2`"), "{text}");
    assert!(!text.contains("declares 0"), "{text}");
}

// ── I-3, I-4 ────────────────────────────────────────────────────────────────

/// A Coldcard leaves `Format:` out for P2SH only; the text does not choose P2WSH.
#[test]
fn i3_a_missing_format_is_not_answered_with_one_choice() {
    let doc = bluewallet("Derivation: m/45'\n", "", "");
    let text = refused(&["--as", "descriptor"], &doc);
    assert!(!text.contains("Add `Format: P2WSH`"), "{text}");
    assert!(text.contains("three different wallets"), "{text}");
    assert!(text.contains("Coldcard"), "{text}");
}

/// `P2SH-P2WSH` is what BlueWallet and Coldcard write for wrapped segwit.
#[test]
fn i4_the_spelling_both_wallets_write_is_read() {
    let head = |f: &str| format!("Derivation: m/48'/0'/0'/1'\nFormat: {f}\n");
    let new = descriptor(&bluewallet(&head("P2SH-P2WSH"), "", ""));
    assert!(new.starts_with("sh(wsh(sortedmulti(2,"), "{new}");
    assert_eq!(new, descriptor(&bluewallet(&head("P2WSH-P2SH"), "", "")));
}

// ── I-5 ─────────────────────────────────────────────────────────────────────

/// BIP-93's first test vector holds a BIP-32 seed; an `ms1` of its bytes is
/// another wallet. A share is no seed at all.
#[test]
fn i5_a_codex32_seed_is_not_told_to_become_an_ms1() {
    for s in [
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
        "ms12fr9tqu7psyda9er50rtm77elsgulsrt60epdh7673wa4us",
    ] {
        let text = refused(&[], &format!("{s}\n"));
        assert!(!text.contains("re-encode"), "{text}");
        assert!(text.contains("ANOTHER wallet"), "{text}");
        assert!(text.contains("`ms combine --to ms1 --in FILE`"), "{text}");
        assert!(!text.contains(s), "{text}");
    }
}

// ── I-6 ─────────────────────────────────────────────────────────────────────

/// A wallet export with `/0/*` stands for receive AND change (Fully Noded's
/// export rule, BDK's `change_descriptor()`); the plate has only `/0/*`.
#[test]
fn i6_a_receive_only_descriptor_says_the_change_addresses_are_missing() {
    let one = |i: &str| format!("wpkh([4bbaa801/84h/0h/0h]{A}/{i}/*)");
    let json = format!(
        "{{\"label\":\"w\",\"blockheight\":0,\"descriptor\":\"{}\",\"change_descriptor\":\"{}\"}}",
        one("0"),
        one("1")
    );
    for doc in [json, one("0")] {
        let (code, err, records) = run(&["--as", "descriptor"], &doc);
        assert_eq!(code, Some(0), "{err}");
        assert!(records[0].starts_with(&one("0")), "{records:?}");
        assert!(!err.contains("Nothing else is lost"), "{err}");
        let err = err.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            err.contains("change addresses (`/1/*`) are NOT in it"),
            "{err}"
        );
    }
    // As told: the second plate, and the form that holds both.
    descriptor(&one("1"));
    let (_, err, _) = run(&["--as", "descriptor"], &one("<0;1>"));
    assert!(!err.contains("are NOT in it"), "{err}");
}

// ── the secret line─────────────────────────────────────────────────────────

/// BlueWallet's own vault backup holds `seed: <words> - <passphrase>`: nothing
/// of it is shown, and the text says what the line is and which file to use.
#[test]
fn a_seed_line_is_not_shown() {
    let words = "abandon abandon abandon abandon abandon abandon \
                 abandon abandon abandon abandon abandon about";
    for line in [
        format!("seed: {words} - hunter2pw"),
        format!("seed: electrumseed:{words} - hunter2pw"),
        format!("seed:{words} - hunter2pw"),
        format!("{words} - hunter2pw"),
        format!("4BBAA801: {words} - hunter2pw"),
    ] {
        let doc = format!("Name: vault\nPolicy: 1 of 1\n{GLOBAL}\n{line}\n");
        for args in [&["--as", "descriptor"][..], &["--as", "md1"], &[]] {
            let text = refused(args, &doc);
            assert!(!text.contains("ter2pw"), "{text}");
            assert!(!text.contains("abandon"), "{text}");
            if line.starts_with("seed:") {
                assert!(text.contains("holds a SEED"), "{text}");
                assert!(text.contains("Export Coordination Setup"), "{text}");
            }
        }
    }
}

// ── What a refusal shows of the file ────────────────────────────────────────

/// BIP-39's own test phrase and BIP-32's test vector 1.
const WORDS: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const XPRV: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";
/// An escape sequence, a bidi override and a backtick.
const ODD: &str = "m/\u{1b}[31m/\u{202e}x/`y";
const ODD_SHOWN: &str = "m/\\x1b[31m/\\u{202e}x/\\`y";

/// The refusal of this document, with `--as` and without; it holds no seed word,
/// no part of a private key and no raw control character.
fn refused_showing_nothing(document: &str) -> String {
    let texts = [&[][..], &["--as", "descriptor"]].map(|args| {
        let (code, err, records) = run(args, document);
        assert_eq!(code, Some(2), "{document}\n{err}");
        assert!(records.is_empty(), "{records:?}");
        for hidden in ["abandon", "xprv9", "\u{1b}", "\u{202e}"] {
            assert!(!err.contains(hidden), "{hidden:?} shown: {err:?}");
        }
        err.split_whitespace().collect::<Vec<_>>().join(" ")
    });
    texts[1].clone()
}

#[test]
fn an_origin_without_a_path_quotes_a_public_key_only() {
    let err = refused_showing_nothing(&format!("[4bbaa801]{XPRV}\n"));
    assert!(err.contains("it holds a PRIVATE extended key"), "{err}");
    let err = refused_showing_nothing(&format!("[4bbaa801]{XPRV}\n{WORDS}\n"));
    assert!(err.contains("it holds a PRIVATE extended key"), "{err}");
    // A mistyped one cannot be told from any other text.
    let err = refused_showing_nothing(&format!("[4bbaa801]{}j\n", &XPRV[..110]));
    assert!(err.contains("`[4bbaa801/<path>]<key>`"), "{err}");

    let err = refused_showing_nothing(&format!("[4bbaa801]{A}\n{WORDS}\n"));
    assert!(err.contains(&format!("`[4bbaa801/<path>]{A}`")), "{err}");
    let err = refused_showing_nothing(&format!("[{WORDS}]{A}\n"));
    assert!(
        err.contains(&format!("`[<fingerprint>/<path>]{A}`")),
        "{err}"
    );
    refused_showing_nothing(&format!("[4bbaa\u{1b}[31m]{A}\n"));
}

#[test]
fn an_unknown_key_of_a_file_is_shown_only_as_one_short_token() {
    let file = |line: &str| format!("Name: w\nPolicy: 1 of 1\nFormat: P2WSH\n{line}\n");
    let err = refused_showing_nothing(&file(&format!("{WORDS} - my: pass")));
    assert!(err.contains("cosigner line `…: …`"), "{err}");
    let err = refused_showing_nothing(&file(&format!("{XPRV}: x")));
    assert!(err.contains("cosigner line `…: …`"), "{err}");
    let err = refused_showing_nothing(&file(&format!("4bbaa80: {A}")));
    assert!(
        err.contains("cosigner line `4bbaa80: xpub6E2rvigzB4…"),
        "{err}"
    );
}

#[test]
fn a_header_value_is_shown_escaped() {
    let key = format!("4bbaa801: {A}\n");
    let path = "Derivation: m/48'/0'/0'/2'\n";
    for file in [
        format!("Name: w\nPolicy: 1 of 1\nFormat: P2WSH\n# derivation: {ODD}\n{key}"),
        format!("Name: w\nPolicy: 1 of 1\nFormat: P2WSH\nDerivation: {ODD}\n{key}"),
        format!("Name: w\nPolicy: 1 of 1\nFormat: {ODD}\n{path}{key}"),
        format!("Name: w\nPolicy: {ODD}\nFormat: P2WSH\n{path}{key}"),
        format!("Name: w\nPolicy: 1 of 2 {ODD}\nFormat: P2WSH\n{path}{key}"),
    ] {
        let err = refused_showing_nothing(&file);
        assert!(err.contains(ODD_SHOWN), "{err}");
    }
    // Words where a path belongs are no path with a slip in it.
    let err = refused_showing_nothing(&format!(
        "Name: w\nPolicy: 1 of 1\nFormat: P2WSH\n# derivation: {WORDS}\n{key}"
    ));
    assert!(err.contains("header is not a path: `…`"), "{err}");
}

#[test]
fn a_path_or_a_script_name_is_shown_only_as_one() {
    let err = refused_showing_nothing(&format!("[4bbaa801/84h/0h/0h]{A}/0/*\n{WORDS}\n"));
    assert!(
        err.contains("the use-site path is not a path: `0/*…`"),
        "{err}"
    );
    let err = refused_showing_nothing(&format!("[4bbaa801/{WORDS}]{A}\n"));
    assert!(err.contains("the origin path is not a path: `…`"), "{err}");
    refused_showing_nothing(&format!("[4bbaa801/{XPRV}]{A}\n"));
    let err = refused_showing_nothing(&format!("wsh({WORDS}({A}))\n"));
    assert!(err.contains("unknown script type: `…`"), "{err}");
    refused_showing_nothing(&format!("wsh(a\u{1b}[31m\u{202e}`({A}))\n"));
}

#[test]
fn the_label_and_the_field_names_of_a_json_export_are_shown_escaped() {
    let err =
        refused_showing_nothing("{\"label\": \"a\\u001b[31m\\u202e\", \"descriptor\": \"wsh(x\"}");
    assert!(
        err.contains("The label was \"a\\x1b[31m\\u{202e}\""),
        "{err}"
    );
    let err = refused_showing_nothing("{\"label\": \"a\", \"b\\u001b[31m\": 1}");
    assert!(err.contains("b\\x1b[31m"), "{err}");
}

// ── Two refusals of a record ────────────────────────────────────────────────

/// The native P2WPKH example of BIP-143 (published), signed.
const TX: &str = "01000000000102fff7f7881a8099afa6940d42d1e7f6362bec38171ea3edf433541db4e4ad969f00000000494830450221008b9d1dc26ba6a9cb62127b02742fa9d754cd3bebf337f7a55d114c8e5cdd30be022040529b194ba3f9281a99f2b1c0a19c0489bc22ede944ccf4ecbab4cc618ef3ed01eeffffffef51e1b804cc89d182d279655c3aa89e815b1b309fe287d9b2b55d57b90ec68a0100000000ffffffff02202cb206000000001976a9148280b37df378db99f66f85c95a783a76ac7a6d5988ac9093510d000000001976a9143bde42dbee7e4dbe6a21b2d50ce2f0167faa815988ac000247304402203609e17b84f6a7d30c80bfa610b5b4542f32a8a0d5447a12fb1366d7f01cc44a0220573a954c4518331561406f90300e8f3358f51928d43c212a8caed02de67eebee0121025476c2e83188368da1ff3e292e7acafcdb3566bb0ad253f62fc70f07aeee635711000000";

#[test]
fn a_transaction_that_is_no_small_letter_hex_gets_a_transactions_way_out() {
    for body in [TX.to_uppercase(), format!("0x{TX}")] {
        let err = refused(&[], &format!("tx:{body}\n"));
        assert!(!err.contains("your text here"), "{err}");
        assert!(err.contains("write the letters A to F small"), "{err}");
        assert!(err.contains("`mt encode --qr`"), "{err}");
        // What it says, done: small letters, and no other character.
        let done = body.to_lowercase();
        let done = done.strip_prefix("0x").unwrap_or(&done);
        let (code, err, records) = run(&[], &format!("tx:{done}\n"));
        assert_eq!(code, Some(0), "{err}");
        assert_eq!(records, [format!("tx:{TX}")]);
    }
    // Free text keeps its own recipe.
    let err = refused(&[], "text:Hello\n");
    assert!(err.contains("your text here"), "{err}");
}

#[test]
fn a_phrase_with_a_wrong_checksum_is_told_so() {
    let wrong = WORDS.replace("about", "abandon");
    let err = refused(&[], &format!("{wrong}\n"));
    assert!(err.contains("12 words of the BIP-39 English list"), "{err}");
    assert!(err.contains("checksum does not hold"), "{err}");
    assert!(!err.contains("abandon"), "{err}");
    // A word that is not in the list, and eleven words, are another case.
    for other in [
        WORDS.replace("about", "abouta"),
        WORDS.replace(" about", ""),
    ] {
        let err = refused(&[], &format!("{other}\n"));
        assert!(!err.contains("checksum"), "{err}");
        assert!(!err.contains("abandon"), "{err}");
    }
}

/// A path is for the cosigner lines below it. With no such line below it, the
/// person or the program meant the line above, and `me` had taken another path.
#[test]
fn a_path_below_the_last_cosigner_is_refused() {
    let own = "# derivation: m/48'/0'/5'/2'\n";
    let line = "Derivation: m/48'/0'/5'/2'\n";
    for below in [own, line] {
        let file = bluewallet(GLOBAL, "", "") + below;
        for form in ["descriptor", "md1"] {
            let why = refused(&["--as", form], &file);
            assert!(
                why.contains("gives a path with no cosigner line below it"),
                "{why}"
            );
        }
        // The way out as printed: each path above its cosigner line.
        descriptor(&bluewallet(GLOBAL, "", below));
    }
    // The path that the last cosigner has anyway says nothing new.
    let common = "Derivation: m/48'/0'/0'/2'\n";
    descriptor(&(bluewallet(GLOBAL, "", "") + common));
}

/// A name, a policy or a path may hold a secret by mistake: a key, or a phrase.
/// 48 characters are nearly a whole WIF.
#[test]
fn a_quoted_value_that_may_be_a_secret_is_not_shown() {
    let phrase = "legal winner thank year wave sausage worth useful legal winner thank yellow";
    let slashed = phrase.replace(' ', "/");
    let secrets = [
        phrase,
        &phrase.to_uppercase(),
        &slashed,
        "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn",
        "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ];
    let key = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
    for secret in secrets {
        let setup = |name: &str, policy: &str, path: &str, format: &str| {
            format!("Name: {name}\nPolicy: {policy}\nDerivation: {path}\nFormat: {format}\n\n4bbaa801: {key}\n")
        };
        let good = ["w", "1 of 1", "m/48'/0'/0'/2'", "P2WSH"];
        let mut documents = vec![
            format!("{{\"label\":\"{secret}\",\"descriptor\":\"x\"}}"),
            format!("{{\"label\":\"{secret}\"}}"),
            format!("{{\"{secret}\":\"w\"}}"),
            format!("{{\"label\":\"{secret}\",\"descriptor\":\"wpkh([4bbaa801/84h/0h/0h]{key}/<0;1>/*)\"}}"),
            format!("wpkh([4bbaa801/{secret}]{key})"),
            format!("wpkh([4bbaa801/84h/0h/0h]{key}/{secret})"),
        ];
        for field in 0..4 {
            let mut v = good;
            v[field] = secret;
            documents.push(setup(v[0], v[1], v[2], v[3]));
        }
        for document in &documents {
            let (_, shown, _) = run(&["--as", "descriptor"], document);
            for piece in ["winner", "WINNER", &secret[8..20]] {
                assert!(!shown.contains(piece), "{document}\n{shown}");
            }
        }
    }
    // A name of a wallet is still shown.
    let (_, shown, _) = run(
        &["--as", "descriptor"],
        &bluewallet(GLOBAL, "", "").replacen("Name: ", "Name: My House Family Vault 2025 ", 1),
    );
    assert!(shown.contains("My House Family Vault 2025"), "{shown}");
}
