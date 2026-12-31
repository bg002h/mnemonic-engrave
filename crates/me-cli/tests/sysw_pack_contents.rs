//! `me sysw pack` lists what it packed; `me sysw show` counts and names what a
//! container holds (design/FIX_me_pack_contents.md; ruling Brian 2026-12-08).
//!
//! Test data: BIP-39 public vectors (Trezor `vectors.json`), the constellation `ms1` `argv_secret_guard.rs` uses,
//! and fixtures already used by this crate's other tests.

use assert_cmd::Command;
use std::path::{Path, PathBuf};

const SEED12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const SEED12_B: &str =
    "legal winner thank year wave sausage worth useful legal winner thank yellow";
const SEED24: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";
/// The constellation `ms1` `argv_secret_guard.rs` uses (all-zero 16-byte entropy, 50 characters).
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
/// `text:` of "Hello, World!" (13 bytes).
const TEXT: &str = "text:48656c6c6f2c20576f726c6421";
const MD1: &str = "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk";
const MK1_A: &str = "mk1pptmympqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3knadnkezxfd4yeqw";
const MK1_B: &str =
    "mk1pptmymppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07ta736lheuk5380";
/// The BIP-39 vector `abandon … about`'s account xpub, as `sysw_composer_cli.rs` uses it.
const KEY0_TEXT: &str = "[73c5da0a/48'/0'/0'/2']xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const MT_EVEN: [&str; 6] = [
    "mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax",
    "mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp",
    "mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5",
    "mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz",
    "mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve",
    "mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf",
];
/// The raw transaction `MT_EVEN` carries (222 bytes, every input signed).
const MT_EVEN_RAW_HEX: &str = "020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000";
/// `sysw_pack_preimage.rs`'s kind-0x03 plate.
const PLATE: &str = "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";
const ANCHOR: &str = "correct horse battery staple";
const MR_VECTORS: &str = "../../design/vectors/sysw_mr_v1_vectors.json";
const DESCRIPTOR_VECTORS: &str = "testdata/descriptor_seam_vectors.json";

const SEALED_NOTE: &str = "records:  1 in the clear; the sealed section's records cannot be counted or named without the passphrase\n";

fn me() -> Command {
    Command::cargo_bin("me").unwrap()
}

fn hex(s: &str) -> String {
    use std::fmt::Write as _;
    s.bytes().fold(String::new(), |mut o, b| {
        let _ = write!(o, "{b:02x}");
        o
    })
}

fn mr1_single_card() -> String {
    let raw = std::fs::read(MR_VECTORS).unwrap();
    let d: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    d["string_vectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "single-card")
        .unwrap()["record"]
        .as_str()
        .unwrap()
        .to_string()
}

fn descriptor_input(name: &str) -> String {
    let raw = std::fs::read(DESCRIPTOR_VECTORS).unwrap();
    let d: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    d["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == name)
        .unwrap()["input"]
        .as_str()
        .unwrap()
        .to_string()
}

struct Run {
    code: i32,
    stdout: Vec<u8>,
    stderr: String,
}

/// `me sysw pack <args> --in <file of lines> [--out <dir>/p.bin]`.
fn pack(dir: &Path, args: &[&str], lines: &[&str], out: bool) -> (Run, PathBuf) {
    let inp = dir.join("records.txt");
    std::fs::write(&inp, lines.join("\n") + "\n").unwrap();
    let bin = dir.join("p.bin");
    let mut c = me();
    c.args(["sysw", "pack"]).args(args).arg("--in").arg(&inp);
    if out {
        c.arg("--out").arg(&bin);
    }
    let o = c.output().unwrap();
    (
        Run {
            code: o.status.code().unwrap_or(-1),
            stdout: o.stdout,
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        },
        bin,
    )
}

fn show(bin: &Path) -> Run {
    let o = me().args(["sysw", "show"]).arg(bin).output().unwrap();
    Run {
        code: o.status.code().unwrap_or(-1),
        stdout: o.stdout,
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

#[test]
fn pack_lists_one_24_word_phrase_as_one_record() {
    let dir = tempfile::tempdir().unwrap();
    let (r, _) = pack(dir.path(), &[], &[SEED24], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want =
        "packed:   1 record\n          record 0: BIP-39 seed phrase, 24 words — sealed\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    assert!(!r.stderr.contains(SEED24), "{}", r.stderr);
}

#[test]
fn pack_lists_two_12_word_phrases_as_two_records() {
    let dir = tempfile::tempdir().unwrap();
    let (r, _) = pack(dir.path(), &[], &[SEED12, SEED12_B], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   2 records\n          record 0: BIP-39 seed phrase, 12 words — sealed\n          record 1: BIP-39 seed phrase, 12 words — sealed\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    assert!(!r.stderr.contains(SEED12), "{}", r.stderr);
    assert!(!r.stderr.contains(SEED12_B), "{}", r.stderr);
}

#[test]
fn pack_lists_every_record_kind_without_its_secret() {
    let dir = tempfile::tempdir().unwrap();
    let pass = format!("pass:{}", hex("signet test passphrase"));
    let key = format!("key:{}", hex(KEY0_TEXT));
    let sha = format!("hash:{}", "a8".repeat(32));
    let h160 = format!("hash:hash160:{}", "b9".repeat(20));
    let tx = format!("tx:{MT_EVEN_RAW_HEX}");
    let mr1 = mr1_single_card();
    let mut lines: Vec<&str> = vec![
        SEED12, MS1, &pass, TEXT, MD1, MK1_A, MK1_B, &key, &sha, &h160, &tx, &mr1,
    ];
    lines.extend(MT_EVEN);
    let (r, bin) = pack(dir.path(), &[], &lines, true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   19 records\n\
\x20         record 0: BIP-39 seed phrase, 12 words — sealed\n\
\x20         record 1: codex32 secret (ms1), 50 characters — sealed\n\
\x20         record 2: passphrase (pass:) — sealed\n\
\x20         record 3: free text (text:), 13 bytes — in the clear\n\
\x20         record 4: md1 string — in the clear\n\
\x20         record 5: mk1 string — in the clear\n\
\x20         record 6: mk1 string — in the clear\n\
\x20         record 7: cosigner key (key:) — in the clear\n\
\x20         record 8: sha256 hashlock (hash:) — in the clear\n\
\x20         record 9: hash160 hashlock (hash:) — in the clear\n\
\x20         record 10: raw transaction (tx:), 222 bytes — in the clear\n\
\x20         record 11: mr1 string — in the clear\n\
\x20         record 12: mt1 chunk — in the clear\n\
\x20         record 13: mt1 chunk — in the clear\n\
\x20         record 14: mt1 chunk — in the clear\n\
\x20         record 15: mt1 chunk — in the clear\n\
\x20         record 16: mt1 chunk — in the clear\n\
\x20         record 17: mt1 chunk — in the clear\n\
\x20         record 18: pack time (now:) — in the clear\n\
digest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    for secret in [SEED12, MS1, pass.as_str(), "7369676e6574"] {
        assert!(!r.stderr.contains(secret), "{secret} leaked:\n{}", r.stderr);
    }
    let s = show(&bin);
    assert_eq!(s.code, 0, "{}", s.stderr);
    let out = String::from_utf8_lossy(&s.stdout);
    let want_show = "records:  16 in the clear; the sealed section's records cannot be counted or named without the passphrase\n";
    assert!(out.contains(want_show), "want {want_show:?} in:\n{out}");
}

#[test]
fn pack_lists_preimage_records_without_their_secret() {
    let dir = tempfile::tempdir().unwrap();
    let phrase = format!("phrase:{}", hex(&format!("hardened,{ANCHOR}")));
    let (r, _) = pack(dir.path(), &["--pack-preimage"], &[PLATE, &phrase], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   2 records\n          record 0: hashlock preimage plate (ms1) — sealed\n          record 1: hashlock phrase (phrase:) — sealed\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    for secret in [PLATE, phrase.as_str(), ANCHOR] {
        assert!(!r.stderr.contains(secret), "{secret} leaked:\n{}", r.stderr);
    }
}

#[test]
fn pack_lists_a_descriptor_record_and_the_md1_strings_it_became() {
    let dir = tempfile::tempdir().unwrap();
    let doc = descriptor_input("promotion/01-bare-xpub");
    let (r, _) = pack(
        dir.path(),
        &["--as", "descriptor", "--no-passphrase"],
        &[&doc],
        true,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   1 record\n          record 0: descriptor — in the clear\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);

    let dir = tempfile::tempdir().unwrap();
    let (r, _) = pack(
        dir.path(),
        &["--as", "md1", "--no-passphrase"],
        &[&doc],
        true,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let n = r.stderr.matches(": md1 string — in the clear\n").count();
    assert!(n >= 1, "no md1 line in:\n{}", r.stderr);
    let head = if n == 1 {
        "packed:   1 record\n".to_string()
    } else {
        format!("packed:   {n} records\n")
    };
    assert!(r.stderr.contains(&head), "want {head:?} in:\n{}", r.stderr);
}

#[test]
fn pack_contents_go_to_stderr_and_stdout_stays_the_blob() {
    let dir = tempfile::tempdir().unwrap();
    let (r, _) = pack(dir.path(), &["--no-passphrase"], &[TEXT], false);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   1 record\n          record 0: free text (text:), 13 bytes — in the clear\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    let blob = dir.path().join("stdout.bin");
    std::fs::write(&blob, &r.stdout).unwrap();
    let s = show(&blob);
    assert_eq!(s.code, 0, "stdout is not a container: {}", s.stderr);
    assert!(
        !String::from_utf8_lossy(&r.stdout).contains("packed:"),
        "the list reached stdout"
    );
}

#[test]
fn show_counts_and_names_records_without_the_secret() {
    let dir = tempfile::tempdir().unwrap();
    let (r, bin) = pack(dir.path(), &["--no-passphrase"], &[SEED24, SEED12], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "packed:   2 records\n          record 0: BIP-39 seed phrase, 24 words — in the clear\n          record 1: BIP-39 seed phrase, 12 words — in the clear\ndigest:   ";
    assert!(r.stderr.contains(want), "want {want:?} in:\n{}", r.stderr);
    assert!(!r.stderr.contains("abandon"), "{}", r.stderr);
    let s = show(&bin);
    assert_eq!(s.code, 0, "{}", s.stderr);
    let out = String::from_utf8_lossy(&s.stdout);
    let want = "records:  2\nsecret record 0: BIP-39 seed phrase, 24 words — not shown\nsecret record 1: BIP-39 seed phrase, 12 words — not shown\n";
    assert!(out.ends_with(want), "want {want:?} at the end of:\n{out}");
    assert!(!out.contains("abandon") && !s.stderr.contains("abandon"));
}

#[test]
fn show_on_a_sealed_container_says_what_it_cannot_list() {
    let dir = tempfile::tempdir().unwrap();
    let (r, bin) = pack(dir.path(), &[], &[SEED24, TEXT], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let s = show(&bin);
    assert_eq!(s.code, 0, "{}", s.stderr);
    let out = String::from_utf8_lossy(&s.stdout);
    let want = format!("{SEALED_NOTE}public record 0: free text\n");
    assert!(out.ends_with(&want), "want {want:?} at the end of:\n{out}");
}

#[test]
fn the_contents_list_prints_only_after_a_successful_write() {
    let dir = tempfile::tempdir().unwrap();
    let inp = dir.path().join("records.txt");
    std::fs::write(&inp, format!("{TEXT}\n")).unwrap();
    let o = me()
        .args(["sysw", "pack", "--no-passphrase", "--in"])
        .arg(&inp)
        .arg("--out")
        .arg(dir.path().join("no-such-dir").join("p.bin"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_ne!(o.status.code(), Some(0), "{err}");
    assert!(!err.contains("packed:"), "{err}");
}

#[test]
fn pack_lists_public_hash_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let hash256 = format!("hash:hash256:{}", "12".repeat(32));
    let ripemd = format!("hash:ripemd160:{}", "34".repeat(20));
    let (r, _) = pack(
        dir.path(),
        &["--no-now"],
        &[&hash256, &ripemd, MK1_A, MK1_B, MD1],
        true,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    for (i, label) in [
        "hash256 hashlock (hash:)",
        "ripemd160 hashlock (hash:)",
        "mk1 string",
        "mk1 string",
        "md1 string",
    ]
    .iter()
    .enumerate()
    {
        assert!(
            r.stderr
                .contains(&format!("record {i}: {label} — in the clear")),
            "{}",
            r.stderr
        );
    }
}

/// Rows of the transactions that the device's test reads too.
fn shared_rows(from: &str) -> Vec<serde_json::Value> {
    let raw = std::fs::read("tests/vectors/signed_shared_v1.json").unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    let rows = doc["vectors"].as_array().unwrap().iter();
    rows.filter(|v| v["from"] == from).cloned().collect()
}

/// Real transactions of every input kind, from a regtest node. `pack` takes each signed one and `show` calls it signed, but
/// for a bare multisig, which does not say what it needs; it refuses each one the node refused and writes nothing.
#[test]
fn pack_takes_every_signed_input_kind_and_refuses_an_unsigned_one() {
    let rows = shared_rows("kinds");
    assert_eq!(rows.len(), 15);
    for v in rows {
        let name = v["name"].as_str().unwrap();
        let signed = v["valid"].as_bool().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let tx = format!("tx:{}", v["hex"].as_str().unwrap());
        let (r, bin) = pack(dir.path(), &["--no-now", "--no-passphrase"], &[&tx], true);
        if signed {
            assert_eq!(r.code, 0, "{name}: {}", r.stderr);
            let out = String::from_utf8(show(&bin).stdout).unwrap();
            let said = match name {
                "bare_multisig" => "raw transaction, NOT CHECKED whether it is fully signed",
                _ => "raw signed transaction",
            };
            assert!(out.contains(said), "{name}: {out}");
        } else {
            assert_eq!(r.code, 8, "{name}: {}", r.stderr);
            assert!(!bin.exists(), "{name}: a payload was written");
        }
    }
}

/// The one phrase the host says for an input with no signature, or with fewer
/// than its script asks for.
const NOT_FULLY_SIGNED: &str = "not fully signed (no signature, or fewer than its script asks for)";

/// The text on one line, so a wrapped sentence can be looked for.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The refusal, the warning under the override and `show` say the same of a
/// half-signed input, and of two inputs with nothing at all.
#[test]
fn a_half_signed_input_is_not_fully_signed_in_every_host_text() {
    let rows = shared_rows("multisig");
    let row = |name: &str| -> String {
        let v = rows.iter().find(|v| v["name"] == name).expect(name);
        v["hex"].as_str().unwrap().to_string()
    };
    // Two inputs, both with an empty scriptSig and no witness.
    let input = |n: &str| format!("{}{n}00fdffffff", "11".repeat(32));
    let two = format!(
        "0200000002{}{}01e803000000000000160014{}00000000",
        input("00000000"),
        input("01000000"),
        "22".repeat(20),
    );
    for (hex, names) in [
        (row("p2wsh_2of3_sigs1"), "input 0 is"),
        (row("mixed_p2wsh"), "input 1 is"),
        (two, "inputs 0 and 1 are"),
    ] {
        let said = format!("{names} {NOT_FULLY_SIGNED}");
        let dir = tempfile::tempdir().unwrap();
        let tx = format!("tx:{hex}");
        let (r, bin) = pack(dir.path(), &["--no-now", "--no-passphrase"], &[&tx], true);
        assert_eq!(r.code, 8, "{names}: {}", r.stderr);
        assert!(!bin.exists(), "{names}: a payload was written");
        let refused = one_line(&r.stderr);
        assert!(refused.contains(&format!("but whose {said}")), "{refused}");

        let flags = ["--no-now", "--no-passphrase", "--allow-unsigned-inputs"];
        let (r, bin) = pack(dir.path(), &flags, &[&tx], true);
        assert_eq!(r.code, 0, "{names}: {}", r.stderr);
        let warned = one_line(&r.stderr);
        let (subject, verb) = names.rsplit_once(' ').unwrap();
        let want = format!(
            "{subject} of this transaction {verb} {NOT_FULLY_SIGNED}. ADMITTED because you \
             passed --allow-unsigned-inputs."
        );
        assert!(warned.contains(&want), "{warned}");

        let shown = one_line(&String::from_utf8(show(&bin).stdout).unwrap());
        let want = format!("{said}, so a plate cut from this can never be broadcast.");
        assert!(shown.contains(&want), "{shown}");
    }
}

/// The help of the override says what it admits.
#[test]
fn pack_help_says_what_not_fully_signed_is() {
    let o = me().args(["sysw", "pack", "--help"]).output().unwrap();
    let help = String::from_utf8(o.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        help.contains(&format!(
            "Admit a `tx:` record with an input that is {NOT_FULLY_SIGNED}"
        )),
        "{help}"
    );
}

#[test]
fn pack_lists_explicitly_allowed_unsigned_transaction() {
    // Same public fixture as sysw_cli::an_unsigned_tx_record_gets_exactly_one_line.
    const TX_STRIPPED: &str = "02000000017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e60000000";
    let dir = tempfile::tempdir().unwrap();
    let tx = format!("tx:{TX_STRIPPED}");
    let (r, _) = pack(
        dir.path(),
        &["--no-now", "--allow-unsigned-inputs"],
        &[&tx],
        true,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr.contains(&format!(
            "record 0: raw transaction (tx:), {} bytes",
            TX_STRIPPED.len() / 2
        )),
        "{}",
        r.stderr
    );
}
