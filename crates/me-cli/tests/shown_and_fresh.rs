//! Promises that no other test holds. Each was broken in the code on 2026-12-25
//! and the whole suite stayed green:
//!
//! - the passphrase `me` shows is the one the payload opens with
//! - `sysw pack` draws a fresh salt and nonce
//! - its passphrase has 12 words by default, drawn from the whole list
//! - the random wipe image is random to its end
//! - the flash addresses that `me` prints are those the device reads
#![cfg(unix)]

use mnemonic_engrave::{seal, sysw};
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

/// The published BIP-39 test phrase.
const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                      abandon abandon about";

/// Runs `me <args> --in <the phrase> --out <out>` and gives back the shown
/// passphrase and the written bytes.
fn sealed(dir: &Path, args: &[&str], out: &str) -> (String, Vec<u8>) {
    let input = dir.join("in.txt");
    std::fs::write(&input, format!("{PHRASE}\n")).unwrap();
    let o = Command::new(assert_cmd::cargo::cargo_bin("me"))
        .args(args)
        .arg("--in")
        .arg(&input)
        .arg("--out")
        .arg(dir.join(out))
        .env("HOME", dir)
        .env_remove("HISTFILE")
        .output()
        .unwrap();
    let err = String::from_utf8(o.stderr).unwrap();
    assert!(o.status.success(), "{err}");
    let shown = err
        .lines()
        .skip_while(|l| !l.starts_with("passphrase — write this down"))
        .nth(2)
        .expect("the passphrase stands two lines below its heading")
        .trim()
        .to_string();
    (shown, std::fs::read(dir.join(out)).unwrap())
}

/// The bytes a UF2 file writes, block after block.
fn uf2_bytes(uf2: &[u8]) -> Vec<u8> {
    uf2.chunks(512)
        .flat_map(|b| b[32..32 + 256].to_vec())
        .collect()
}

#[test]
fn the_passphrase_sysw_pack_shows_opens_the_payload() {
    let dir = tempfile::tempdir().unwrap();
    let (shown, blob) = sealed(dir.path(), &["sysw", "pack"], "p.bin");
    let p = sysw::open(&blob, Some(&shown)).expect("the shown passphrase opens it");
    assert_eq!(p.secret.len(), 1);
    assert_eq!(shown.split(' ').count(), 12, "{shown}");
}

#[test]
fn the_passphrase_seal_shows_opens_the_payload() {
    let dir = tempfile::tempdir().unwrap();
    let (shown, uf2) = sealed(dir.path(), &["seal", "--seal-secret"], "p.uf2");
    assert_eq!(shown.split(' ').count(), 12, "{shown}");
    seal::open(&uf2_bytes(&uf2), &shown).expect("the shown passphrase opens it");
}

#[test]
fn two_packs_of_one_payload_share_no_salt_and_no_nonce() {
    let dir = tempfile::tempdir().unwrap();
    let (_, a) = sealed(dir.path(), &["sysw", "pack"], "a.bin");
    let (_, b) = sealed(dir.path(), &["sysw", "pack"], "b.bin");
    let (ha, hb) = (
        sysw::wire::Header::parse(&a).unwrap(),
        sysw::wire::Header::parse(&b).unwrap(),
    );
    assert_ne!(ha.salt, hb.salt, "the salt must be fresh");
    assert_ne!(ha.iv, hb.iv, "the nonce must be fresh");
}

#[test]
fn the_words_come_from_the_whole_list() {
    // 960 draws of 2,048 words give about 766 different ones.
    let words: Vec<String> = (0..40)
        .map(|_| sysw::passphrase::generate(24).unwrap().to_string())
        .collect();
    let different: HashSet<&str> = words.iter().flat_map(|p| p.split(' ')).collect();
    assert!(different.len() > 600, "sysw pack: {}", different.len());
    let words: Vec<String> = (0..80)
        .map(|_| seal::passphrase::generate().to_string())
        .collect();
    let different: HashSet<&str> = words.iter().flat_map(|p| p.split(' ')).collect();
    assert!(different.len() > 600, "seal: {}", different.len());
}

#[test]
fn the_random_wipe_image_is_random_to_its_end() {
    let img = sysw::overwrite::region_image(sysw::overwrite::Fill::Random);
    assert_eq!(img.len(), 65_536);
    for (i, block) in img.chunks(256).enumerate() {
        let different: HashSet<u8> = block.iter().copied().collect();
        assert!(different.len() > 100, "256 bytes at {}", i * 256);
    }
}

/// LITERALS, as the device's program has them (SPEC_systemwide_payloads.md):
/// a constant checked against itself holds for every value.
#[test]
fn the_flash_addresses_me_prints_are_those_the_device_reads() {
    assert_eq!(sysw::wire::REGION_ADDR, 0x10D0_0000);
    let me = assert_cmd::cargo::cargo_bin("me");
    for (args, file) in [
        ("sysw pack --no-passphrase text:6869", "payload.bin"),
        ("sysw wipe --fill zeros", "wipe.bin"),
    ] {
        let o = Command::new("script")
            .args(["-qec", &format!("'{}' {args}", me.display()), "/dev/null"])
            .output()
            .expect("`script` (util-linux) is needed");
        let out = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(
            out.contains(&format!(
                "picotool load --verify {file} -t bin -o 0x10D00000"
            )),
            "{out}"
        );
        assert!(
            out.contains("picotool erase -r 0x10D00000 0x10D10000"),
            "{out}"
        );
    }
    // `seal` has a region of its own.
    let dir = tempfile::tempdir().unwrap();
    let card = "md1pqztvyyy4qqxppcqqwrxyqrgshanw3\n";
    std::fs::write(dir.path().join("in.txt"), card).unwrap();
    let o = Command::new(&me)
        .args(["seal", "--in", "in.txt", "--out", "p.uf2"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let err = String::from_utf8(o.stderr).unwrap();
    assert!(
        err.contains("picotool erase -r 0x10E00000 0x10E10000"),
        "{err}"
    );
    let uf2 = std::fs::read(dir.path().join("p.uf2")).unwrap();
    assert_eq!(uf2[12..16], 0x10E0_0000u32.to_le_bytes());
}
