//! Key cards (`mk1`) whose origin path is in the short form: `me bundle` reads them
//! and says of them what it says of the same keys on cards with the path written out.
//!
//! The two sets are the same three keys at `m/48'/1'/1'/2'`, from published test
//! phrases, untied, test network only.

use assert_cmd::Command;
use serde_json::Value;

/// `wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))`, without keys.
const TEMPLATE: &str = "md1pqjtvyw89gqpsgwzyxp0npeutks2flvddx8ts6yd7y2utglw7gysu56";
/// The three cards with the path written out, two strings each.
const LONG: [&str; 6] = [
    "mk1ppdjdtpqp3eutks2lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj783sulajaa2ngku9phu",
    "mk1ppdjdtpplv2mawvw6k5mqf63snkswzczkujtcjmpq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstnkex4m4qvw2jcmcfsyjz53c",
    "mk1pps8qupqpslkxknrlcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndct8k5htx8wkjxjqx",
    "mk1pps8quppyynt2zqysycapldvty0evfczw523ax7uqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnmcrswyeqq86zgm0acjyz540",
    "mk1pp02edpqpjux3r03lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69qv65z52a6h2sp8cp",
    "mk1pp02edpp0padrh3c25kq6lqd5sa7skcrl6r980rsqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4h4vkl2yluuakq4lkajz5y7",
];
/// The three cards with the path in the short form.
const SHORT: [&str; 6] = [
    "mk1ppf0gjpqp3eutks2x5qsgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj78337c4h6uca4dfkqn4rp8dqu9s9deyh39kzd300utqrhpt28qp",
    "mk1ppf0gjppq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstn5h5f9syxenl94d5a9t36",
    "mk1ppz6uhpqpslkxknrx5qsgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndcgfxk5yqfqf36r76ckgljcnsyag4r6dac2un8052e2hpnnas",
    "mk1ppz6uhppqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnm3dwtjq5f9v93g49xky7z",
    "mk1ppdp0kpqpjux3r03x5qsgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69q7r6680rs4fvp47qmfpmapds8l5x2w78q8u5h9e43d8u8mn5",
    "mk1ppdp0kppqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4kshmq45mdzcsysapmp3q",
];

struct Run {
    code: Option<i32>,
    manifest: Value,
    stderr: String,
}

/// `me bundle` on the policy card and `keys`.
fn bundle(keys: &[&str]) -> Run {
    let o = Command::cargo_bin("me")
        .unwrap()
        .arg("bundle")
        .write_stdin(format!("{TEMPLATE}\n{}\n", keys.join("\n")))
        .output()
        .unwrap();
    Run {
        code: o.status.code(),
        manifest: serde_json::from_slice(&o.stdout).unwrap_or(Value::Null),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

/// The manifest without the strings and set ids of the key cards, and those apart.
fn without_key_card_text(mut manifest: Value) -> (Value, Vec<String>, Vec<String>) {
    let (mut strings, mut ids) = (Vec::new(), Vec::new());
    for set in manifest["sets"].as_array_mut().unwrap() {
        if set["kind"] == "mk1" {
            let id = set.as_object_mut().unwrap().remove("chunk_set_id").unwrap();
            ids.push(id.as_str().unwrap().to_string());
        }
    }
    for plate in manifest["plates"].as_array_mut().unwrap() {
        if plate["kind"] == "mk1-chunk" {
            let plate = plate.as_object_mut().unwrap();
            let s = plate.remove("string").unwrap();
            strings.push(s.as_str().unwrap().to_string());
            plate.remove("chunk_set_id").unwrap();
        }
    }
    (manifest, strings, ids)
}

#[test]
fn me_bundle_short() {
    let long = bundle(&LONG);
    assert_eq!(long.code, Some(0), "{}", long.stderr);
    let short = bundle(&SHORT);
    assert_eq!(short.code, Some(0), "{}", short.stderr);
    assert_eq!(short.stderr, long.stderr);

    let (long, long_strings, long_ids) = without_key_card_text(long.manifest);
    let (short, short_strings, short_ids) = without_key_card_text(short.manifest);
    assert_eq!(short, long);
    assert_eq!(long_strings, LONG);
    assert_eq!(short_strings, SHORT);
    // The set id is a hash of the card's content, so each form has its own.
    assert_eq!((long_ids.len(), short_ids.len()), (3, 3));
    assert!(short_ids.iter().all(|id| !long_ids.contains(id)));
}
