//! `me gui-schema` — one line of JSON describing this CLI's flag surface, for
//! the mnemonic-gui `me` tab (GUI tabs spec §6, `design/DESIGN_me_gui_schema_ndef.md`).
//!
//! The shape is md's builder plus the toolkit's v5 per-flag fields:
//!
//! ```json
//! {
//!   "version": 5,
//!   "cli": "me",
//!   "subcommands": [
//!     { "name": "sysw-pack",
//!       "flags": [ { "name", "required", "kind", "choices": [..] | null,
//!                    "default_value"?, "global"?: true, "secret"?: true } ],
//!       "positionals": [ { "name", "required", "repeating", "secret"?: true } ],
//!       "conditional_rules": [],
//!       "stdin_secret"?: true }
//!   ]
//! }
//! ```
//!
//! * A nested verb is flattened with a hyphen (`sysw pack` is `sysw-pack`),
//!   as the toolkit's builder does; the parent (`sysw`) has no entry.
//! * `conditional_rules` is always the empty array: `me` states no
//!   per-frame visibility rule, and the GUI parses the field.
//! * `stdin_secret: true` marks a verb that reads a secret from stdin by
//!   default with no `-` positional in clap (`ndef`, `seal`, `sysw pack`).
//! * `gui-schema` is hidden (`#[command(hide = true)]`) and never lists itself.
//! * A flag that needs a terminal is in [`CLI_ONLY_FLAGS`] and is not emitted.
//!
//! What is secret is decided by three tables below, not guessed from names,
//! and `tests/gui_schema.rs` pins each of them.

use clap::{Arg, ArgAction, Command};
use serde_json::{json, Map, Value};

/// The envelope version. 5 is the toolkit's current emission (per-flag
/// `default_value`, `global` and `secret`).
const SCHEMA_VERSION: u64 = 5;

/// `Cli::command().get_name()` is `me`; the schema names the program itself.
const CLI_NAME: &str = "me";

/// Subcommands that never appear in the schema.
const HIDDEN_VERBS: &[&str] = &["gui-schema", "help"];

/// Flags a GUI cannot drive: `(flattened verb, clap arg id)`. `--passphrase-ask`
/// reads the terminal (`rpassword`); a GUI has none, and from a
/// terminal-launched GUI it would block on that terminal. The GUI's
/// `--passphrase-words N` (the default) and `--no-passphrase` stay.
pub(crate) const CLI_ONLY_FLAGS: &[(&str, &str)] = &[("sysw-pack", "passphrase_ask")];

/// Value flags that carry a secret: `(flattened verb, clap arg id)`. Empty on
/// purpose: `me` takes seeds, passphrases and bearer records only on stdin,
/// `--in FILE`, or as the positionals in [`SECRET_POSITIONALS`]. `--in` is a
/// path, never a secret (the GUI never reads the file).
pub(crate) const SECRET_FLAGS: &[(&str, &str)] = &[];

/// Positionals that may carry a secret or bearer record on argv:
/// `(flattened verb, clap arg id)`. `seal`'s `payload` and `sysw pack`'s
/// `records`; `hash`'s `records` is public only, and `sysw show`'s `file` is a
/// path.
pub(crate) const SECRET_POSITIONALS: &[(&str, &str)] =
    &[("seal", "payload"), ("sysw-pack", "records")];

/// Verbs that read a secret from stdin by default.
pub(crate) const STDIN_SECRET_VERBS: &[&str] = &["ndef", "seal", "sysw-pack"];

/// The schema for `root` (the whole `me` command tree).
pub(crate) fn build_schema(root: &Command) -> Value {
    let globals: Vec<&Arg> = root
        .get_arguments()
        .filter(|a| a.is_global_set() && a.get_id().as_str() != "help")
        .collect();
    let mut subs: Vec<Value> = Vec::new();
    collect(root, "", &globals, &mut subs);
    subs.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or_default()
            .cmp(b["name"].as_str().unwrap_or_default())
    });
    json!({
        "version": SCHEMA_VERSION,
        "cli": CLI_NAME,
        "subcommands": subs,
    })
}

/// Walk `parent`'s visible subcommands, flattening a nested verb to
/// `<parent>-<child>`; a parent that has visible children has no entry itself.
fn collect(parent: &Command, prefix: &str, globals: &[&Arg], out: &mut Vec<Value>) {
    for sub in parent.get_subcommands() {
        let name = sub.get_name();
        if HIDDEN_VERBS.contains(&name) || sub.is_hide_set() {
            continue;
        }
        let flat = format!("{prefix}{name}");
        let has_children = sub
            .get_subcommands()
            .any(|c| !HIDDEN_VERBS.contains(&c.get_name()) && !c.is_hide_set());
        if has_children {
            collect(sub, &format!("{flat}-"), globals, out);
        } else {
            out.push(subcommand_to_json(&flat, sub, globals));
        }
    }
}

fn subcommand_to_json(flat: &str, sub: &Command, globals: &[&Arg]) -> Value {
    let global_ids: Vec<&str> = globals.iter().map(|a| a.get_id().as_str()).collect();
    let mut flags: Vec<(String, Value)> = Vec::new();
    let mut positionals: Vec<Value> = Vec::new();
    let mut emit_flag = |arg: &Arg, is_global: bool| {
        if CLI_ONLY_FLAGS.contains(&(flat, arg.get_id().as_str())) {
            return;
        }
        let f = flag_to_json(flat, arg, is_global);
        flags.push((f["name"].as_str().unwrap_or_default().to_owned(), f));
    };
    for arg in sub.get_arguments() {
        if arg.is_hide_set() {
            continue;
        }
        if matches!(
            arg.get_action(),
            ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version
        ) {
            continue;
        }
        if arg.is_positional() {
            positionals.push(positional_to_json(flat, arg));
        } else if global_ids.contains(&arg.get_id().as_str()) {
            // A global clap copied into this verb: emitted once, below.
        } else {
            emit_flag(arg, false);
        }
    }
    for ga in globals {
        if !ga.is_hide_set() {
            emit_flag(ga, true);
        }
    }
    flags.sort_by(|a, b| a.0.cmp(&b.0));
    let mut obj = Map::new();
    obj.insert("name".into(), Value::String(flat.to_owned()));
    obj.insert(
        "flags".into(),
        Value::Array(flags.into_iter().map(|(_, v)| v).collect()),
    );
    obj.insert("positionals".into(), Value::Array(positionals));
    obj.insert("conditional_rules".into(), Value::Array(Vec::new()));
    if STDIN_SECRET_VERBS.contains(&flat) {
        obj.insert("stdin_secret".into(), Value::Bool(true));
    }
    Value::Object(obj)
}

fn flag_to_json(flat: &str, arg: &Arg, is_global: bool) -> Value {
    let name = match (arg.get_long(), arg.get_short()) {
        (Some(long), _) => format!("--{long}"),
        (None, Some(short)) => format!("-{short}"),
        (None, None) => arg.get_id().as_str().to_owned(),
    };
    // Preserve the CLI refusal path for invalid fills instead of having clap echo input.
    let (kind, choices) = if flat == "sysw-wipe" && arg.get_id() == "fill" {
        ("dropdown", serde_json::json!(["random", "zeros", "ones"]))
    } else {
        classify_kind(arg)
    };
    let mut obj = Map::new();
    obj.insert("name".into(), Value::String(name));
    obj.insert("required".into(), Value::Bool(arg.is_required_set()));
    obj.insert("kind".into(), Value::String(kind.into()));
    obj.insert("choices".into(), choices);
    if let Some(d) = default_value(arg, kind) {
        obj.insert("default_value".into(), d);
    }
    if is_global {
        obj.insert("global".into(), Value::Bool(true));
    }
    if SECRET_FLAGS.contains(&(flat, arg.get_id().as_str())) {
        obj.insert("secret".into(), Value::Bool(true));
    }
    Value::Object(obj)
}

fn positional_to_json(flat: &str, arg: &Arg) -> Value {
    let repeating = matches!(arg.get_action(), ArgAction::Append | ArgAction::Count)
        || arg.get_num_args().is_some_and(|n| n.max_values() > 1);
    let mut obj = Map::new();
    obj.insert(
        "name".into(),
        Value::String(arg.get_id().as_str().to_owned()),
    );
    obj.insert("required".into(), Value::Bool(arg.is_required_set()));
    obj.insert("repeating".into(), Value::Bool(repeating));
    if SECRET_POSITIONALS.contains(&(flat, arg.get_id().as_str())) {
        obj.insert("secret".into(), Value::Bool(true));
    }
    Value::Object(obj)
}

/// A flag's clap default as JSON in the shape of its `kind`: a number for
/// `number`, a string for the rest, nothing for a boolean or an absent default.
fn default_value(arg: &Arg, kind: &str) -> Option<Value> {
    if kind == "boolean" {
        return None;
    }
    let first = arg.get_default_values().first()?.to_str()?;
    if kind == "number" {
        if let Ok(n) = first.parse::<i64>() {
            return Some(Value::Number(n.into()));
        }
    }
    Some(Value::String(first.to_owned()))
}

/// The SPEC §7 `kind` and its `choices` (an array for a dropdown, null else).
fn classify_kind(arg: &Arg) -> (&'static str, Value) {
    use std::any::TypeId;
    if matches!(
        arg.get_action(),
        ArgAction::SetTrue | ArgAction::SetFalse | ArgAction::Count
    ) {
        return ("boolean", Value::Null);
    }
    let parser = arg.get_value_parser();
    if let Some(pvs) = parser.possible_values() {
        let choices: Vec<Value> = pvs
            .map(|v| Value::String(v.get_name().to_owned()))
            .collect();
        if !choices.is_empty() {
            return ("dropdown", Value::Array(choices));
        }
    }
    let tid = parser.type_id();
    let numeric = [
        TypeId::of::<u8>(),
        TypeId::of::<u16>(),
        TypeId::of::<u32>(),
        TypeId::of::<u64>(),
        TypeId::of::<u128>(),
        TypeId::of::<usize>(),
        TypeId::of::<i8>(),
        TypeId::of::<i16>(),
        TypeId::of::<i32>(),
        TypeId::of::<i64>(),
        TypeId::of::<i128>(),
        TypeId::of::<isize>(),
    ]
    .iter()
    .any(|t| tid == *t);
    if numeric {
        return ("number", Value::Null);
    }
    if tid == TypeId::of::<std::path::PathBuf>() {
        return ("path", Value::Null);
    }
    ("text", Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags_of<'a>(v: &'a Value, verb: &str) -> Vec<&'a str> {
        v["subcommands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == verb)
            .unwrap_or_else(|| panic!("no {verb} in {v}"))["flags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn hidden_args_and_verbs_are_skipped() {
        let root = Command::new("me")
            .subcommand(
                Command::new("shown")
                    .arg(Arg::new("vis").long("vis"))
                    .arg(Arg::new("gone").long("gone").hide(true))
                    .arg(Arg::new("hidden-pos").hide(true)),
            )
            .subcommand(Command::new("gone").hide(true))
            .subcommand(Command::new("gui-schema"));
        let v = build_schema(&root);
        assert_eq!(v["subcommands"].as_array().unwrap().len(), 1, "{v}");
        assert_eq!(flags_of(&v, "shown"), ["--vis"]);
        assert!(v["subcommands"][0]["positionals"]
            .as_array()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_nested_verb_is_flattened_with_a_hyphen_at_any_depth() {
        let root = Command::new("me").subcommand(
            Command::new("a").subcommand(
                Command::new("b")
                    .subcommand(Command::new("c").arg(Arg::new("x").long("x")))
                    .subcommand(Command::new("d")),
            ),
        );
        let v = build_schema(&root);
        let names: Vec<&str> = v["subcommands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["a-b-c", "a-b-d"]);
        assert_eq!(flags_of(&v, "a-b-c"), ["--x"]);
    }

    #[test]
    fn a_global_flag_is_emitted_once_per_verb_with_global_true() {
        let root = Command::new("me")
            .arg(
                Arg::new("net")
                    .long("net")
                    .global(true)
                    .default_value("signet"),
            )
            .subcommand(Command::new("one").arg(Arg::new("x").long("x")))
            .subcommand(Command::new("two"));
        let mut root = root;
        root.build();
        let v = build_schema(&root);
        for verb in ["one", "two"] {
            let n = flags_of(&v, verb).iter().filter(|f| **f == "--net").count();
            assert_eq!(n, 1, "{verb}: {v}");
        }
        let one = &v["subcommands"][0]["flags"];
        let net = one
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["name"] == "--net")
            .unwrap();
        assert_eq!(net["global"], true);
        assert_eq!(net["default_value"], "signet");
        let x = one
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["name"] == "--x")
            .unwrap();
        assert!(x.get("global").is_none());
    }

    #[test]
    fn a_cli_only_flag_is_not_emitted_and_a_secret_table_entry_is_marked() {
        let root = Command::new("me").subcommand(
            Command::new("sysw").subcommand(
                Command::new("pack")
                    .arg(
                        Arg::new("passphrase_ask")
                            .long("passphrase-ask")
                            .action(ArgAction::SetTrue),
                    )
                    .arg(Arg::new("records").num_args(0..).action(ArgAction::Append)),
            ),
        );
        let v = build_schema(&root);
        assert!(flags_of(&v, "sysw-pack").is_empty(), "{v}");
        assert_eq!(v["subcommands"][0]["positionals"][0]["secret"], true);
        assert_eq!(v["subcommands"][0]["stdin_secret"], true);
    }

    fn only(root: &Command) -> Value {
        build_schema(root)["subcommands"][0].clone()
    }

    #[test]
    fn a_possible_values_flag_is_a_dropdown_with_its_choices() {
        use clap::builder::PossibleValuesParser;
        let root = Command::new("me").subcommand(
            Command::new("v").arg(
                Arg::new("m")
                    .long("m")
                    .value_parser(PossibleValuesParser::new(["a", "b"])),
            ),
        );
        let f = &only(&root)["flags"][0];
        assert_eq!(f["kind"], "dropdown");
        assert_eq!(f["choices"], json!(["a", "b"]));
    }

    #[test]
    fn every_value_type_maps_to_its_kind() {
        let root = Command::new("me").subcommand(
            Command::new("v")
                .arg(Arg::new("b").long("b").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("n8")
                        .long("n8")
                        .value_parser(clap::value_parser!(u8)),
                )
                .arg(
                    Arg::new("n16")
                        .long("n16")
                        .value_parser(clap::value_parser!(u16)),
                )
                .arg(
                    Arg::new("n32")
                        .long("n32")
                        .value_parser(clap::value_parser!(u32)),
                )
                .arg(
                    Arg::new("n64")
                        .long("n64")
                        .value_parser(clap::value_parser!(u64)),
                )
                .arg(
                    Arg::new("nsz")
                        .long("nsz")
                        .value_parser(clap::value_parser!(usize)),
                )
                .arg(
                    Arg::new("i8")
                        .long("i8")
                        .value_parser(clap::value_parser!(i8)),
                )
                .arg(
                    Arg::new("i16")
                        .long("i16")
                        .value_parser(clap::value_parser!(i16)),
                )
                .arg(
                    Arg::new("i32")
                        .long("i32")
                        .value_parser(clap::value_parser!(i32)),
                )
                .arg(
                    Arg::new("i64")
                        .long("i64")
                        .value_parser(clap::value_parser!(i64)),
                )
                .arg(
                    Arg::new("isz")
                        .long("isz")
                        .value_parser(clap::value_parser!(isize)),
                )
                .arg(
                    Arg::new("p")
                        .long("p")
                        .value_parser(clap::value_parser!(std::path::PathBuf)),
                )
                .arg(Arg::new("t").long("t")),
        );
        for f in only(&root)["flags"].as_array().unwrap() {
            let want = match f["name"].as_str().unwrap() {
                "--b" => "boolean",
                "--p" => "path",
                "--t" => "text",
                _ => "number",
            };
            assert_eq!(f["kind"], want, "{f}");
        }
    }

    #[test]
    fn a_positional_is_repeating_when_it_takes_more_than_one_value() {
        let root = Command::new("me").subcommand(
            Command::new("v")
                .arg(Arg::new("one").num_args(1))
                .arg(Arg::new("two").num_args(2))
                .arg(Arg::new("many").num_args(1..).action(ArgAction::Set)),
        );
        let pos = &only(&root)["positionals"];
        assert_eq!(pos[0]["repeating"], false, "{pos}");
        assert_eq!(pos[1]["repeating"], true, "{pos}");
        assert_eq!(pos[2]["repeating"], true, "{pos}");
    }

    #[test]
    fn a_verb_whose_only_children_are_hidden_is_itself_a_leaf() {
        let root = Command::new("me").subcommand(
            Command::new("p")
                .subcommand(Command::new("secret").hide(true))
                .subcommand(Command::new("help")),
        );
        let v = build_schema(&root);
        assert_eq!(v["subcommands"].as_array().unwrap().len(), 1, "{v}");
        assert_eq!(v["subcommands"][0]["name"], "p");
    }
}

#[test]
fn schema_policy_names_resolve_in_clap() {
    use clap::CommandFactory;
    let root = crate::Cli::command();
    let resolve = |flat: &str| {
        flat.split('-').fold(&root, |cmd, part| {
            cmd.find_subcommand(part)
                .unwrap_or_else(|| panic!("missing verb {flat}"))
        })
    };
    for &verb in STDIN_SECRET_VERBS {
        resolve(verb);
    }
    for (pairs, positional) in [
        (SECRET_POSITIONALS, true),
        (CLI_ONLY_FLAGS, false),
        (SECRET_FLAGS, false),
    ] {
        for &(verb, id) in pairs {
            assert!(
                resolve(verb)
                    .get_arguments()
                    .any(|arg| arg.get_id() == id && arg.is_positional() == positional),
                "{verb} {id}"
            );
        }
    }
}
