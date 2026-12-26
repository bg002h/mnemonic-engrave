//! Setup files as Coldcard, BlueWallet, Sparrow and Nunchuk write them, right and
//! spoiled, with a path for each key and with several keys of one person.
//!
//! `vectors/wallet_files_core.tsv` is the SeedHammer fork's file
//! (`sysw/testdata/`, made by its `scripts/gen-wallet-files.py`); Bitcoin Core 31.1
//! gave the addresses. A row: kind, what a reader must do, the file, the origin of
//! each key, and the addresses receive 0 and 1, change 0 and 1. WALLET_FILES names
//! another file of rows.
//!
//! `me` gives the device's answer on every row but six: a BlueWallet file that writes
//! a path above some keys and none above others. The device refuses it, because
//! BlueWallet reads such a file in another way than it writes it. `me` gives each key
//! the path that BlueWallet's own writer means, which is the right one on all six, and
//! shows the paths.

use mnemonic_engrave::descriptor::cascade::{
    cascade, normalise, path_encode, path_string, Derivation, Parsed,
};
use mnemonic_engrave::descriptor::{admit, derive, identify};
use std::collections::BTreeMap;

fn read(file: &str) -> Option<Parsed> {
    let d = cascade(&normalise(file)).ok()?;
    admit::admit(&d, admit::Path::Descriptor).ok()?;
    Some(d)
}

fn addresses(d: &Parsed) -> Vec<String> {
    let mut change = d.clone();
    for k in &mut change.keys {
        assert!(k.children.is_empty(), "a setup file has no steps");
        k.children = vec![
            Derivation::Child {
                index: 1,
                hardened: false,
            },
            Derivation::Wildcard { hardened: false },
        ];
    }
    let at = |d: &Parsed, i| derive::address(d, i).unwrap();
    vec![at(d, 0), at(d, 1), at(&change, 0), at(&change, 1)]
}

fn origins(d: &Parsed) -> String {
    let one = |k: &mnemonic_engrave::descriptor::cascade::Key| {
        format!("{:08x}:{}", k.fingerprint, path_string(&k.origin))
    };
    d.keys.iter().map(one).collect::<Vec<_>>().join(",")
}

#[test]
fn every_wallet_file_gets_the_answer_of_the_device() {
    let mut seen = BTreeMap::<String, usize>::new();
    let own = include_str!("vectors/wallet_files_core.tsv").to_string();
    let other = std::env::var_os("WALLET_FILES");
    let rows = other.as_ref().map(|p| std::fs::read_to_string(p).unwrap());
    for row in rows.unwrap_or(own).lines() {
        if row.starts_with('#') {
            continue;
        }
        let col: Vec<&str> = row.split('\t').collect();
        let shown = "paths: compare these paths with your wallet before you engrave.";
        let answer = match read(&col[2].replace("\\n", "\n")) {
            None => "refused".to_string(),
            Some(d) => {
                let same = addresses(&d) == col[4].split(' ').collect::<Vec<_>>();
                let paths = origins(&d) == col[3];
                assert!(same, "{row}");
                let block = identify::block(&d, None);
                let differ = d.keys.iter().any(|k| k.origin != d.keys[0].origin);
                assert!(block.contains(shown) || !differ, "{row}");
                for (i, k) in d.keys.iter().enumerate().filter(|_| block.contains(shown)) {
                    let path = path_encode(&k.origin);
                    let line = format!("key {i}: [{:08x}{path}]", k.fingerprint);
                    assert!(block.lines().any(|l| l.trim() == line), "{line}: {block}");
                }
                match (paths, block.contains(shown)) {
                    (true, false) => "read",
                    (true, true) => "read, paths listed",
                    (false, true) => "read, other paths, listed",
                    (false, false) => "read, other paths, not listed",
                }
                .to_string()
            }
        };
        *seen.entry(format!("{}: {answer}", col[0])).or_default() += 1;
    }
    if other.is_some() {
        println!("{seen:#?}");
        return;
    }
    let seen: Vec<(&str, usize)> = seen.iter().map(|(k, n)| (&k[..], *n)).collect();
    assert_eq!(
        seen,
        [
            ("bluewallet-comment-in-doubt: read, paths listed", 6),
            ("bluewallet: read", 31),
            ("bluewallet: read, paths listed", 29),
            ("coldcard-p2sh-not-bip45: refused", 4),
            ("coldcard: read", 30),
            ("coldcard: read, paths listed", 30),
            ("cut-line: read", 7),
            ("cut-line: read, other paths, listed", 1),
            ("cut-line: read, paths listed", 4),
            ("cut-line: refused", 24),
            ("nunchuk: read", 25),
            ("nunchuk: read, paths listed", 35),
            ("same-key: refused", 19),
            ("sparrow: read", 31),
            ("sparrow: read, paths listed", 29),
            ("swapped-paths: read, other paths, listed", 4),
            ("swapped-paths: refused", 3),
            ("wrong-fingerprint: read, other paths, listed", 8),
            // One path for all keys, and nothing in the file shows the fault.
            ("wrong-fingerprint: read, other paths, not listed", 6),
            ("wrong-fingerprint: refused", 4),
        ]
    );
}

/// All keys at one path, and that path ends in another step than the keys do: nothing
/// else in the file shows that the line was changed.
#[test]
fn one_path_that_ends_in_another_step_than_its_keys_is_listed() {
    let shown = "paths: compare these paths with your wallet before you engrave.";
    let mut changed = 0;
    for row in include_str!("vectors/wallet_files_core.tsv").lines() {
        let col: Vec<&str> = row.split('\t').collect();
        if !["bluewallet", "coldcard", "sparrow", "nunchuk"].contains(&col[0]) {
            continue;
        }
        let file = col[2].replace("\\n", "\n");
        let d = read(&file).unwrap();
        let one = d.keys.iter().all(|k| k.origin == d.keys[0].origin);
        if !one || d.keys[0].origin.len() < 2 || identify::block(&d, None).contains(shown) {
            continue;
        }
        let line = file.lines().find(|l| l.starts_with("Derivation: "));
        let line = line.unwrap();
        let (above, _) = line.rsplit_once('/').unwrap();
        let other = read(&file.replace(line, &format!("{above}/9'"))).unwrap();
        assert!(identify::block(&other, None).contains(shown), "{row}");
        changed += 1;
    }
    assert!(changed > 50, "{changed}");
}
