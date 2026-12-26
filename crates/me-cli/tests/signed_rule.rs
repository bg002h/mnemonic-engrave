//! What `me` says of a transaction whose inputs are not all fully signed, or do not
//! say how many signatures they need, in every verb that calls one signed.

/// The hex of a shared row with an input of this kind and form, and that input's
/// number. Every other input is signed.
fn with_input(kind: &str, form: &str) -> (String, usize) {
    let doc: serde_json::Value =
        serde_json::from_str(include_str!("vectors/signed_shared_v1.json")).unwrap();
    let rows = doc["vectors"].as_array().unwrap();
    let found = rows.iter().find_map(|v| {
        let inputs = v["inputs"].as_array().unwrap();
        let n = inputs
            .iter()
            .position(|i| i["kind"] == kind && i["form"] == form)?;
        let others = inputs.iter().enumerate().filter(|(i, _)| *i != n);
        others
            .map(|(_, i)| i)
            .all(|i| i["says"] == "signed" && i["core"] == true)
            .then(|| (v["hex"].as_str().unwrap().to_string(), n))
    });
    found.unwrap_or_else(|| panic!("no row {kind} {form}"))
}

struct Said {
    code: Option<i32>,
    err: String,
    show: String,
}

/// The hex of a row of the scripts that ask for signatures in other ways, by the kind
/// and the form of its one input.
fn by_script(kind: &str, form: &str) -> String {
    let doc: serde_json::Value =
        serde_json::from_str(include_str!("vectors/signed_by_script_v1.json")).unwrap();
    let rows = doc["vectors"].as_array().unwrap();
    let found = rows.iter().find(|v| {
        let inputs = v["inputs"].as_array().unwrap();
        inputs.len() == 1 && inputs[0]["kind"] == kind && inputs[0]["form"] == form
    });
    let row = found.unwrap_or_else(|| panic!("no row {kind} {form}"));
    row["hex"].as_str().unwrap().to_string()
}

/// `me sysw pack` on these records, and `me sysw show` of what it wrote.
fn pack(records: &[String], args: &[&str]) -> Said {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("p.bin");
    let me = || assert_cmd::Command::cargo_bin("me").unwrap();
    let out = me()
        .args(["sysw", "pack", "--no-passphrase", "--out"])
        .arg(&bin)
        .args(args)
        .write_stdin(records.join("\n") + "\n")
        .output()
        .unwrap();
    let show = if bin.exists() {
        let o = me().args(["sysw", "show"]).arg(&bin).output().unwrap();
        String::from_utf8(o.stdout).unwrap()
    } else {
        String::new()
    };
    let flat = |s: String| s.split_whitespace().collect::<Vec<_>>().join(" ");
    Said {
        code: out.status.code(),
        err: flat(String::from_utf8(out.stderr).unwrap()),
        show: flat(show),
    }
}

/// The transaction as a `tx:` record, and as an mt1 set.
fn both(hex: &str) -> [Vec<String>; 2] {
    let raw: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let txid = mnemonic_engrave::sysw::tx::parse(&raw)
        .unwrap()
        .txid_display;
    [
        vec![format!("tx:{hex}")],
        mt_codec::pipeline::encode(&raw, &txid).unwrap(),
    ]
}

#[test]
fn a_bare_multisig_that_may_be_half_signed_gets_one_warning() {
    for form in ["part_unpadded", "complete"] {
        let (hex, n) = with_input("bare_multisig", form);
        let cannot_see = format!("`me` cannot see how many signatures input {n} needs");
        for records in both(&hex) {
            let said = pack(&records, &["--expect", "transaction"]);
            assert_eq!(said.code, Some(0), "{form}: {}", said.err);
            for text in [&said.err, &said.show] {
                assert_eq!(text.matches(&cannot_see).count(), 1, "{form}: {text}");
                assert!(text.contains("run `mt inspect` on"), "{text}");
            }
        }
    }
}

#[test]
fn a_finished_input_gets_no_warning() {
    for (kind, form) in [
        ("p2sh_multisig", "complete"),
        ("p2wsh_multisig", "complete"),
        ("p2pkh", "complete"),
        ("p2wpkh", "complete"),
        ("taproot_key_all", "signature_begins_04"),
    ] {
        for records in both(&with_input(kind, form).0) {
            let said = pack(&records, &[]);
            assert_eq!(said.code, Some(0), "{kind}: {}", said.err);
            for text in [&said.err, &said.show] {
                assert!(!text.contains("cannot see"), "{kind}: {text}");
                assert!(!text.contains("not fully signed"), "{kind}: {text}");
            }
        }
    }
}

#[test]
fn an_input_that_shows_a_missing_signature_is_not_called_signed() {
    for (kind, form) in [
        ("bare_multisig", "part_padded"),
        ("p2sh_multisig", "slots_full"),
        ("p2wsh_multisig", "part_slots"),
        ("p2wpkh", "empty_signature"),
        ("p2pkh", "empty_signature"),
        ("p2pkh_uncompressed", "empty_signature"),
        ("p2sh_p2wpkh", "empty_signature"),
        // The script alone, as Bitcoin Core writes it.
        ("p2wsh_older", "all_keys_sequence_not_set"),
        ("p2sh_p2wsh_multi_older", "some_keys"),
        ("p2sh_pkh", "no_key"),
        // Finished without a signature: anyone can take that coin.
        ("p2wsh_timelock", "no_signature_needed"),
    ] {
        let (hex, n) = with_input(kind, form);
        let [tx, strings] = both(&hex);
        let said = pack(&tx, &[]);
        assert_eq!(said.code, Some(8), "{kind} {form}: {}", said.err);
        let named = format!("input {n} is not fully signed");
        assert!(said.err.contains(&named), "{}", said.err);

        // The override and the mt1 strings are packed, and say what they are.
        let said = pack(&tx, &["--allow-unsigned-inputs"]);
        assert_eq!(said.code, Some(0), "{kind} {form}: {}", said.err);
        assert!(said.show.contains("UNSIGNED input(s)"), "{}", said.show);
        let said = pack(&strings, &[]);
        assert_eq!(said.code, Some(0), "{kind} {form}: {}", said.err);
        assert!(said.err.contains("did NOT confirm"), "{}", said.err);
        assert!(said.show.contains("unconfirmed"), "{}", said.show);
        let said = pack(&strings, &["--expect", "transaction"]);
        assert_eq!(said.code, Some(1), "{kind} {form}: {}", said.err);
    }
}

/// One signature missing where the script asks for them with `thresh`, `multi_a` or two
/// multisigs.
#[test]
fn a_half_signed_input_of_any_script_is_refused() {
    for (kind, form) in [
        ("p2sh_p2wsh_thresh_3of4", "empty_one"),
        ("p2sh_p2wsh_thresh_older", "drop_one"),
        ("p2sh_p2wsh_and_two_multi", "empty_one"),
        ("taproot_multi_a", "partial"),
        ("taproot_multi_a_older", "drop_one"),
        ("taproot_thresh", "empty_one"),
    ] {
        let tx = &both(&by_script(kind, form))[0];
        let said = pack(tx, &[]);
        assert_eq!(said.code, Some(8), "{kind} {form}: {}", said.err);
        assert!(
            said.err.contains("input 0 is not fully signed"),
            "{}",
            said.err
        );
        assert!(said.show.is_empty(), "{}", said.show);
    }
}

/// `show` calls no transaction signed whose input could not be checked, and does not
/// call it unsigned.
#[test]
fn an_input_that_cannot_be_checked_is_called_not_checked() {
    let (hex, n) = with_input("bare_multisig", "part_unpadded");
    let said = pack(&both(&hex)[0], &[]);
    assert_eq!(said.code, Some(0), "{}", said.err);
    let want = format!(
        "raw transaction, NOT CHECKED whether it is fully signed: input {n} does not say how many signatures it needs — txid "
    );
    assert!(said.show.contains(&want), "{}", said.show);
    for wrong in ["raw signed transaction", "UNSIGNED"] {
        assert!(!said.show.contains(wrong), "{}", said.show);
    }
}
