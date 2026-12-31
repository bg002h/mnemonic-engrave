//! A card typed or scanned in capitals is the same card for every verb: it is
//! read, and the payload holds it in lowercase, so the numbers stay the same.
//! Test data: this crate's published fixtures.

use assert_cmd::Command;
use std::path::Path;

const MD1: &str = "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk";
const MK1: [&str; 2] = [
    "mk1pptmympqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3knadnkezxfd4yeqw",
    "mk1pptmymppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07ta736lheuk5380",
];
/// All-zero 16-byte entropy.
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
/// `sysw_pack_preimage.rs`'s kind-0x03 plate.
const PLATE: &str = "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn me(dir: &Path, args: &[&str], stdin: &str) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .current_dir(dir)
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap();
    Run {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn pack(dir: &Path, out: &str, extra: &[&str], stdin: &str) -> Vec<u8> {
    let mut args = vec!["sysw", "pack", "--no-passphrase", "--no-now", "--out", out];
    args.extend(extra);
    let r = me(dir, &args, stdin);
    assert_eq!(r.code, 0, "{}", r.stderr);
    std::fs::read(dir.join(out)).unwrap()
}

#[test]
fn pack_stores_a_card_in_capitals_as_the_same_card() {
    let d = tempfile::tempdir().unwrap();
    let sets: [(&str, &[&str]); 4] = [
        (MD1, &[]),
        (&MK1.join("\n"), &[]),
        (MS1, &[]),
        (PLATE, &["--pack-preimage"]),
    ];
    for (cards, extra) in sets {
        let low = pack(d.path(), "low.bin", extra, cards);
        let up = pack(d.path(), "up.bin", extra, &cards.to_uppercase());
        assert_eq!(low, up, "{cards}");
        // A blank at either end keeps its own refusal.
        let r = me(
            d.path(),
            &["sysw", "pack", "--no-passphrase", "--out", "x.bin"],
            &format!(" {}", cards.to_uppercase()),
        );
        assert_eq!(r.code, 2, "{}", r.stderr);
    }
    // As arguments too.
    let up = MD1.to_uppercase();
    assert_eq!(
        pack(d.path(), "low.bin", &[], MD1),
        pack(d.path(), "arg.bin", &[&up], "")
    );
}

/// A secret in capitals is still a secret: sealed by default.
#[test]
fn pack_seals_a_secret_in_capitals() {
    let d = tempfile::tempdir().unwrap();
    let r = me(
        d.path(),
        &["sysw", "pack", "--no-now", "--out", "s.bin"],
        &MS1.to_uppercase(),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains("codex32 secret (ms1)"), "{}", r.stderr);
    assert!(r.stderr.contains("SEALED"), "{}", r.stderr);
    assert!(!r.stderr.to_lowercase().contains(MS1), "{}", r.stderr);
}

#[test]
fn hash_and_seal_take_a_card_in_capitals() {
    let d = tempfile::tempdir().unwrap();
    let up = MK1.map(str::to_uppercase);
    let low = me(d.path(), &["hash", "--unsealed", MK1[0], MK1[1]], "");
    let high = me(d.path(), &["hash", "--unsealed", &up[0], &up[1]], "");
    assert_eq!(low.code, 0, "{}", low.stderr);
    assert_eq!(
        (high.code, &high.stdout),
        (0, &low.stdout),
        "{}",
        high.stderr
    );

    // `seal`: the public section, with its digest, and the secret one.
    let r = me(
        d.path(),
        &[
            "seal",
            "--out",
            "p.uf2",
            "--plaintext",
            &up[0],
            "--plaintext",
            &up[1],
        ],
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains(low.stdout.trim()), "{}", r.stderr);
    for (args, cards) in [
        (&["seal", "--out", "s.uf2"][..], MK1.join("\n")),
        (
            &["seal", "--seal-secret", "--out", "s.uf2"],
            MS1.to_string(),
        ),
    ] {
        let r = me(d.path(), args, &cards.to_uppercase());
        assert_eq!(r.code, 0, "{}", r.stderr);
    }

    // A secret in capitals stays out of the public section, and out of `hash`.
    let ms = MS1.to_uppercase();
    let r = me(
        d.path(),
        &["seal", "--out", "x.uf2", "--plaintext", &ms],
        "",
    );
    assert_ne!(r.code, 0);
    assert!(!d.path().join("x.uf2").exists());
    assert_ne!(me(d.path(), &["hash", "--unsealed", &ms], "").code, 0);
}

/// Mixed case is damage, and is refused by every verb.
#[test]
fn a_card_in_mixed_case_stays_refused() {
    let d = tempfile::tempdir().unwrap();
    let mixed = format!("{}{}", &MD1[..20], MD1[20..].to_uppercase());
    for args in [
        &["sysw", "pack", "--no-passphrase", "--out", "x.bin"][..],
        &["seal", "--out", "x.uf2"],
        &["ndef", "--hex"],
        &["bundle"],
    ] {
        assert_eq!(me(d.path(), args, &mixed).code, 2, "{args:?}");
    }
    assert_eq!(me(d.path(), &["hash", "--unsealed", &mixed], "").code, 2);
}
