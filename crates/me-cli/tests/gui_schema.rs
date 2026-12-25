//! GUI tabs spec §6 (mnemonic-gui `design/SPEC_gui_mr_mt_me_tabs.md`):
//! `me gui-schema` is a HIDDEN verb that prints one line of JSON describing the
//! clap tree: md's builder plus the toolkit v5 per-flag fields (`secret`,
//! `default_value`, `global`), `"version": 5`, empty `conditional_rules`,
//! nested verbs flattened with a hyphen (`sysw-pack`), a `CLI_ONLY_FLAGS`
//! table, a per-positional `secret`, and `stdin_secret: true` on the three
//! verbs that read a secret from stdin by default (`ndef`, `seal`, `sysw pack`).

use std::process::Command;

use serde_json::Value;

const ME: &str = env!("CARGO_BIN_EXE_me");

fn schema() -> Value {
    let o = Command::new(ME).arg("gui-schema").output().unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "one line of JSON: {text}");
    serde_json::from_str(&text).unwrap()
}

fn sub<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap_or_else(|| panic!("no subcommand {name} in {v}"))
}

fn flag<'a>(s: &'a Value, name: &str) -> Option<&'a Value> {
    s["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == name)
}

fn names(v: &Value) -> Vec<String> {
    v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn gui_schema_envelope_is_version_5_for_me() {
    let v = schema();
    assert_eq!(v["version"], 5);
    assert_eq!(v["cli"], "me");
}

#[test]
fn gui_schema_lists_every_visible_verb_and_not_itself() {
    let v = schema();
    let mut got = names(&v);
    got.sort();
    assert_eq!(
        got,
        [
            "bundle",
            "hash",
            "ndef",
            "seal",
            "sysw-pack",
            "sysw-show",
            "sysw-wipe"
        ]
    );
    assert!(!got
        .iter()
        .any(|n| n == "gui-schema" || n == "help" || n == "sysw"));
}

/// Every verb the root `--help` lists (the visible ones) appears in the schema,
/// nested verbs under their hyphenated names; `gui-schema` is in neither.
#[test]
fn gui_schema_covers_exactly_the_verbs_help_lists() {
    let help = String::from_utf8(Command::new(ME).arg("--help").output().unwrap().stdout).unwrap();
    let mut listed: Vec<String> = Vec::new();
    let mut in_cmds = false;
    for line in help.lines() {
        if line.starts_with("Commands:") {
            in_cmds = true;
            continue;
        }
        if in_cmds && !line.starts_with(' ') {
            break;
        }
        if in_cmds {
            if let Some(w) = line.split_whitespace().next() {
                if line.starts_with("  ") && !line.starts_with("   ") {
                    listed.push(w.to_string());
                }
            }
        }
    }
    assert!(!listed.iter().any(|w| w == "gui-schema"), "{help}");
    let schema_names = names(&schema());
    for w in &listed {
        if w == "help" {
            continue;
        }
        if w == "sysw" {
            assert!(schema_names.iter().any(|n| n.starts_with("sysw-")), "{w}");
        } else {
            assert!(
                schema_names.contains(w),
                "{w} missing from {schema_names:?}"
            );
        }
    }
}

#[test]
fn gui_schema_is_hidden_from_help() {
    let help = String::from_utf8(Command::new(ME).arg("--help").output().unwrap().stdout).unwrap();
    assert!(!help.contains("gui-schema"), "{help}");
}

#[test]
fn gui_schema_conditional_rules_are_empty() {
    let v = schema();
    for s in v["subcommands"].as_array().unwrap() {
        let r = &s["conditional_rules"];
        assert!(
            r.is_null() || r.as_array().is_some_and(Vec::is_empty),
            "{s}"
        );
    }
}

#[test]
fn gui_schema_stdin_secret_is_on_ndef_seal_and_sysw_pack_only() {
    let v = schema();
    for s in v["subcommands"].as_array().unwrap() {
        let name = s["name"].as_str().unwrap();
        let want = matches!(name, "ndef" | "seal" | "sysw-pack");
        assert_eq!(s["stdin_secret"] == true, want, "{name}");
        if !want {
            assert!(
                s.get("stdin_secret").is_none(),
                "{name}: omitted when false"
            );
        }
    }
}

#[test]
fn gui_schema_marks_the_secret_positionals() {
    let v = schema();
    for (verb, pos) in [("seal", "payload"), ("sysw-pack", "records")] {
        let p = sub(&v, verb)["positionals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == pos)
            .unwrap_or_else(|| panic!("{verb} has no positional {pos}"))
            .clone();
        assert_eq!(p["secret"], true, "{verb} {pos}");
        assert_eq!(p["repeating"], true, "{verb} {pos}");
        assert_eq!(p["required"], false, "{verb} {pos}");
    }
    // The public positionals carry no `secret`.
    for s in v["subcommands"].as_array().unwrap() {
        let name = s["name"].as_str().unwrap();
        for p in s["positionals"].as_array().unwrap() {
            let want = matches!(
                (name, p["name"].as_str().unwrap()),
                ("seal", "payload") | ("sysw-pack", "records")
            );
            assert_eq!(p["secret"] == true, want, "{name} {p}");
        }
    }
}

/// No flag in `me` carries a secret VALUE: seeds travel on stdin, `--in` or an
/// argv positional, never in a value flag. Pinned as a table so adding one is a
/// deliberate edit, and a heuristic keeps a future secret-looking value flag
/// from being forgotten.
#[test]
fn gui_schema_no_flag_is_secret_and_secret_looking_value_flags_are_marked() {
    let v = schema();
    for s in v["subcommands"].as_array().unwrap() {
        for f in s["flags"].as_array().unwrap() {
            let fname = f["name"].as_str().unwrap();
            let marked = f["secret"] == true;
            let looks = [
                "seed", "secret", "pass", "phrase", "mnemonic", "key", "preimage",
            ]
            .iter()
            .any(|w| fname.contains(w));
            let value_flag = f["kind"] != "boolean" && f["kind"] != "number";
            if looks && value_flag {
                assert!(
                    marked,
                    "{} {fname} looks secret but is not marked",
                    s["name"]
                );
            }
            assert!(
                !marked,
                "{} {fname} is marked secret; update this pin",
                s["name"]
            );
        }
    }
}

#[test]
fn gui_schema_omits_the_cli_only_passphrase_ask() {
    let v = schema();
    let pack = sub(&v, "sysw-pack");
    assert!(flag(pack, "--passphrase-ask").is_none(), "{pack}");
    assert!(flag(pack, "--passphrase-words").is_some());
    assert!(flag(pack, "--no-passphrase").is_some());
}

#[test]
fn gui_schema_flags_carry_kind_default_and_required() {
    let v = schema();
    let seal = sub(&v, "seal");
    let it = flag(seal, "--iterations").unwrap();
    assert_eq!(it["kind"], "number");
    assert_eq!(it["default_value"], 300_000);
    assert_eq!(
        flag(sub(&v, "sysw-pack"), "--iterations").unwrap()["default_value"],
        100_000
    );
    let fill = flag(sub(&v, "sysw-wipe"), "--fill").unwrap();
    assert_eq!(fill["kind"], "dropdown");
    assert_eq!(
        fill["choices"],
        serde_json::json!(["random", "zeros", "ones"])
    );
    assert_eq!(fill["default_value"], "random");
    let out = flag(sub(&v, "ndef"), "--out").unwrap();
    assert_eq!(out["kind"], "path");
    assert_eq!(flag(sub(&v, "ndef"), "--hex").unwrap()["kind"], "boolean");
    assert!(flag(sub(&v, "ndef"), "--hex")
        .unwrap()
        .get("default_value")
        .is_none());
    assert_eq!(
        flag(sub(&v, "bundle"), "--preview").unwrap()["kind"],
        "path"
    );
    // No global flag exists in `me`, so none is marked.
    for s in v["subcommands"].as_array().unwrap() {
        for f in s["flags"].as_array().unwrap() {
            assert!(f.get("global").is_none(), "{} {f}", s["name"]);
        }
    }
}

#[test]
fn gui_schema_hides_no_help_or_version_flag() {
    let v = schema();
    for s in v["subcommands"].as_array().unwrap() {
        for f in s["flags"].as_array().unwrap() {
            let n = f["name"].as_str().unwrap();
            assert!(n != "--help" && n != "--version", "{} {n}", s["name"]);
        }
    }
}

#[test]
fn gui_schema_ndef_flags_equal_the_converter_flags() {
    let v = schema();
    let mut got: Vec<&str> = sub(&v, "ndef")["flags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    got.sort_unstable();
    assert_eq!(
        got,
        [
            "--allow-world-readable",
            "--base64",
            "--echo",
            "--hex",
            "--in",
            "--out",
            "--stdout"
        ]
    );
}

#[test]
fn gui_schema_is_deterministic() {
    assert_eq!(schema(), schema());
}
