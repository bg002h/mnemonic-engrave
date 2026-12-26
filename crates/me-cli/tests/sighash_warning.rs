//! A signature with a sighash other than ALL leaves a part of the payment open. `me`
//! says which input it is on and what others can change, and packs the transaction.
//! Taproot's default is ALL.

/// An input: its scriptSig, and its witness items, in hex.
type Input = (String, Vec<String>);

/// A transaction with these inputs and two outputs, in hex.
fn transaction(inputs: &[Input]) -> String {
    let sized = |hex: &str| match hex.len() / 2 {
        n @ ..=252 => format!("{n:02x}{hex}"),
        n => format!("fd{:02x}{:02x}{hex}", n % 256, n / 256),
    };
    let segwit = inputs.iter().any(|(_, w)| !w.is_empty());
    let mut tx = String::from(if segwit { "020000000001" } else { "02000000" });
    tx += &format!("{:02x}", inputs.len());
    for (script_sig, _) in inputs {
        tx += &format!("{}00000000{}fdffffff", "11".repeat(32), sized(script_sig));
    }
    tx += "02";
    for _ in 0..2 {
        tx += &format!("e803000000000000160014{}", "22".repeat(20));
    }
    for (_, witness) in inputs.iter().filter(|_| segwit) {
        tx += &format!("{:02x}", witness.len());
        tx.extend(witness.iter().map(|item| sized(item)));
    }
    tx + "00000000"
}

/// 71 bytes: a DER signature and its hash type.
fn der(hash_type: u8) -> String {
    let (r, s) = ("11".repeat(32), "22".repeat(32));
    format!("30440220{r}0220{s}{hash_type:02x}")
}

/// A taproot signature with a hash type, or without one.
fn schnorr(hash_type: Option<u8>) -> String {
    let end = hash_type.map(|t| format!("{t:02x}")).unwrap_or_default();
    "07".repeat(64) + &end
}

fn key() -> String {
    "02".repeat(33)
}

fn pushed(items: &[String]) -> String {
    let push = |i: &String| format!("{:02x}{i}", i.len() / 2);
    items.iter().map(push).collect()
}

/// `me sysw pack` on the transaction as a `tx:` record or as mt1 strings: what it
/// said, and what `me sysw show` says of the payload.
fn texts(inputs: &[Input], as_mt1: bool, args: &[&str]) -> [String; 2] {
    let hex = transaction(inputs);
    let raw: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let records = if as_mt1 {
        let txid = mnemonic_engrave::sysw::tx::parse(&raw)
            .unwrap()
            .txid_display;
        mt_codec::pipeline::encode(&raw, &txid).unwrap().join("\n")
    } else {
        format!("tx:{hex}")
    };
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("p.bin");
    let me = || assert_cmd::Command::cargo_bin("me").unwrap();
    let pack = me()
        .args(["sysw", "pack", "--no-passphrase", "--out"])
        .arg(&bin)
        .args(args)
        .write_stdin(records + "\n")
        .output()
        .unwrap();
    let said = String::from_utf8(pack.stderr).unwrap();
    assert_eq!(pack.status.code(), Some(0), "{said}");
    let show = me().args(["sysw", "show"]).arg(&bin).output().unwrap();
    assert_eq!(show.status.code(), Some(0));
    [said, String::from_utf8(show.stdout).unwrap()]
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
}

const NOT_ALL: &str = "not with SIGHASH_ALL";

/// The names of BIP-143's and BIP-341's hash types, and what each one leaves open.
const TYPES: [(u8, &str, &str); 5] = [
    (
        0x02,
        "SIGHASH_NONE",
        "can change where the money goes, unless another signature in the transaction fixes the outputs",
    ),
    (
        0x03,
        "SIGHASH_SINGLE",
        "can change or add other outputs, unless another signature in the transaction fixes them",
    ),
    (
        0x81,
        "SIGHASH_ALL|ANYONECANPAY",
        "can add or change other inputs, unless another signature in the transaction fixes them",
    ),
    (
        0x82,
        "SIGHASH_NONE|ANYONECANPAY",
        "can take the coin of that input and send it to themselves, unless another signature on the same input",
    ),
    (
        0x83,
        "SIGHASH_SINGLE|ANYONECANPAY",
        "can use the coin of that input in another transaction, unless another signature on the same input",
    ),
];

#[test]
fn a_sighash_other_than_all_is_named_with_its_input() {
    let good: Input = (String::new(), vec![der(1), key()]);
    let multisig = format!("52{0}{0}52ae", pushed(&[key()]));
    for (t, name, open) in TYPES {
        let (sig, wide) = (der(t), schnorr(Some(t)));
        let control = format!("c1{}", "11".repeat(32));
        let leaf = format!("20{}ac", "33".repeat(32));
        let nested = format!("160014{}", "33".repeat(20));
        let kinds: [Input; 9] = [
            (String::new(), vec![sig.clone(), key()]),
            (nested, vec![sig.clone(), key()]),
            (pushed(&[sig.clone(), key()]), vec![]),
            (pushed(std::slice::from_ref(&sig)), vec![]),
            (format!("00{}", pushed(&[der(1), sig.clone()])), vec![]),
            (
                String::new(),
                vec![String::new(), der(1), sig.clone(), multisig.clone()],
            ),
            (String::new(), vec![wide.clone()]),
            (String::new(), vec![wide.clone(), "50aa".into()]),
            (String::new(), vec![wide.clone(), leaf, control]),
        ];
        for (n, bad) in kinds.into_iter().enumerate() {
            let inputs = [good.clone(), bad, good.clone()];
            for as_mt1 in [false, true] {
                for text in texts(&inputs, as_mt1, &["--expect", "transaction"]) {
                    let line = format!("input 1 is signed with {name}, {NOT_ALL}");
                    assert_eq!(text.matches(&line).count(), 1, "{n}: {text}");
                    assert_eq!(text.matches(NOT_ALL).count(), 1, "{n}: {text}");
                    assert!(text.contains(open), "{n}: {text}");
                }
            }
        }
    }
}

/// One line for each hash type, with every input that has it.
#[test]
fn inputs_with_one_sighash_share_a_line() {
    let one = |t| (String::new(), vec![der(t), key()]);
    for text in texts(&[one(2), one(1), one(2), one(0x83), one(4)], false, &[]) {
        assert_eq!(text.matches(NOT_ALL).count(), 3, "{text}");
        assert!(
            text.contains("inputs 0 and 2 are signed with SIGHASH_NONE,"),
            "{text}"
        );
        assert!(
            text.contains("input 3 is signed with SIGHASH_SINGLE|ANYONECANPAY,"),
            "{text}"
        );
        // Bitcoin Core's IsDefinedHashtypeSignature.
        assert!(
            text.contains("input 4 is signed with the undefined hash type 0x04,"),
            "{text}"
        );
        assert!(text.contains("no node will pass it on"), "{text}");
    }
}

/// An input that is not fully signed says both.
#[test]
fn an_unsigned_input_beside_it_hides_nothing() {
    let open = (String::new(), vec![der(2), key()]);
    let inputs = [open, (String::new(), vec![])];
    for text in texts(&inputs, false, &["--allow-unsigned-inputs"]) {
        assert!(
            text.contains("input 0 is signed with SIGHASH_NONE,"),
            "{text}"
        );
        let said = text.replace(" of this transaction", "");
        assert!(said.contains("input 1 is not fully signed"), "{text}");
    }
}

/// ALL, taproot's default, and items that are no signature.
#[test]
fn the_usual_signatures_get_no_warning() {
    let control = format!("c0{}", "11".repeat(32));
    // 32 bytes that begin like a DER signature: a preimage.
    let preimage = format!("301d{}", "44".repeat(30));
    let script = format!("21{}ad820120887551", key());
    // 65 bytes that end like a taproot signature with SIGHASH_NONE: a leaf script.
    let leaf = format!("20{}ad{}0102", "33".repeat(32), "61".repeat(29));
    let inputs: [Input; 6] = [
        (String::new(), vec![der(1), key()]),
        (pushed(&[der(1), key()]), vec![]),
        (String::new(), vec![schnorr(None)]),
        (String::new(), vec![schnorr(Some(1))]),
        (String::new(), vec![preimage, der(1), script]),
        (String::new(), vec![schnorr(None), leaf, control]),
    ];
    for as_mt1 in [false, true] {
        for text in texts(&inputs, as_mt1, &["--expect", "transaction"]) {
            assert!(!text.contains("SIGHASH"), "{text}");
        }
    }
}
