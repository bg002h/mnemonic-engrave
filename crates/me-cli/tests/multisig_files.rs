//! 500 random multisig wallets, each written as the setup file of BlueWallet,
//! Coldcard or Sparrow by a generator that knows the wallet
//! (`scripts/gen-multisig-files.py`, fixed seed; Bitcoin Core made the
//! addresses). Each is packed, read back and compared with the wallet. Where `me`
//! refuses the file first, the printed way out is followed as it stands.

use mnemonic_engrave::descriptor::as_flag::{run, Decision};
use mnemonic_engrave::descriptor::Form;
use mnemonic_engrave::sysw;

/// The canonical descriptor of the row's wallet, without its checksum.
fn right(row: &serde_json::Value) -> String {
    let mut args = row["k"].to_string();
    for key in row["keys"].as_array().unwrap() {
        let part = |i: usize| key[i].as_str().unwrap();
        // An unknown master has no origin to write.
        let origin = match part(0) {
            "00000000" => String::new(),
            fp => format!("[{fp}{}]", part(1).strip_prefix('m').unwrap()),
        };
        args.push_str(&format!(",{origin}{}/<0;1>/*", part(2)));
    }
    match row["script"].as_str().unwrap() {
        "P2WSH" => format!("wsh(sortedmulti({args}))"),
        "P2SH-P2WSH" => format!("sh(wsh(sortedmulti({args})))"),
        "P2SH" => format!("sh(sortedmulti({args}))"),
        other => panic!("{other}"),
    }
}

/// The file after what the refusal says is done, and which refusal it was.
fn as_told(file: &str, refusal: &str) -> (String, &'static str) {
    let flat = refusal.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((_, rest)) = flat.split_once("The same key as `xpub` is `") {
        let converted = rest.split('`').next().unwrap();
        let start = file.find(": ypub").expect("a ypub cosigner") + 2;
        let old = file[start..].lines().next().unwrap();
        return (file.replacen(old, converted, 1), "ypub");
    }
    assert!(flat.contains("has no `Format:` header"), "{flat}");
    assert!(
        flat.contains("A Coldcard leaves the line out only for `P2SH`"),
        "{flat}"
    );
    (
        file.replacen("Policy:", "Format: P2SH\nPolicy:", 1),
        "format",
    )
}

/// What `me` packs from the file, read back from the payload, with the notes it
/// prints and the refusals it gave on the way.
fn packed(row: &serde_json::Value, form: Form) -> (Vec<String>, String, Vec<&'static str>) {
    let mut file = row["file"].as_str().unwrap().to_string();
    let mut told = vec![];
    loop {
        let done = run(form, &file);
        match done.decision {
            Decision::Pack(records) => {
                let blob = sysw::pack_with(records, None, 100_000, Default::default()).unwrap();
                let back = sysw::open(&blob, None).unwrap().public.clone();
                return (back, done.notes.join("\n"), told);
            }
            Decision::Refused(why) => {
                assert!(told.len() < 20, "{}: {}", row["name"], why[0]);
                let (next, which) = as_told(&file, &why[0].to_string());
                file = next;
                if !told.contains(&which) {
                    told.push(which);
                }
            }
        }
    }
}

#[test]
fn every_setup_file_is_packed_as_its_own_wallet() {
    let doc: serde_json::Value =
        serde_json::from_str(include_str!("vectors/multisig_files_v1.json")).unwrap();
    let rows = doc["wallets"].as_array().unwrap();
    assert_eq!(rows.len(), 500);
    let mut wrong = vec![];
    let mut refused_first = 0;
    for row in rows {
        let want = right(row);
        let (records, notes, told) = packed(row, Form::Descriptor);
        let got: Vec<&str> = records
            .iter()
            .map(|r| r.rsplit_once('#').unwrap().0)
            .collect();
        let shown = |i: usize| {
            let line = format!("address {i}: {}", row["addresses"][i].as_str().unwrap());
            notes.lines().any(|l| l.trim() == line)
        };
        // The cards are those of the same wallet given as a descriptor. A key with
        // no known master has no path there, so such a row has no second form.
        let same_cards = want.matches('[').count() < row["keys"].as_array().unwrap().len()
            || match run(Form::Md1, &want).decision {
                Decision::Pack(cards) => packed(row, Form::Md1).0 == cards,
                Decision::Refused(why) => panic!("{}: {}", row["name"], why[0]),
            };
        let mut expected: Vec<&str> = row["told"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.as_str().unwrap())
            .collect();
        // Coldcard's own file without a `Format:` line is read as P2SH where every key
        // is at BIP 45's path.
        let keys = row["keys"].as_array().unwrap().iter();
        if keys
            .clone()
            .all(|k| k[1].as_str().unwrap().starts_with("m/45h"))
        {
            expected.retain(|told| *told != "format");
        }
        expected.sort_unstable();
        let mut told = told;
        told.sort_unstable();
        refused_first += usize::from(!told.is_empty());
        if got != [want.as_str()] || !shown(0) || !shown(1) || !same_cards || told != expected {
            wrong.push(format!("{}: {got:?}, {told:?}", row["name"]));
        }
    }
    assert!(wrong.is_empty(), "{} rows: {wrong:#?}", wrong.len());
    assert_eq!(refused_first, 48);
}
