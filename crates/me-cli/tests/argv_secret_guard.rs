//! **F-266 / §6d — no secret material reaches stderr, on any argv that carries
//! it as a token.**
//!
//! `me` echoed a real `ms1` verbatim to stderr on 15 of 24 sampled
//! surface × shape combinations, because clap names the offending VALUE in its
//! error and nothing ran before `Cli::parse()`. `mt`'s source records the same
//! lesson from the other side: when its check lived inside the `encode`
//! subcommand, clap rejected the unexpected positional first **and echoed the
//! entire bearer transaction**. A guard downstream of the parser has already
//! lost.
//!
//! **The gate is a GENERATED CROSS-PRODUCT, not a hand list, on every axis.**
//! Two earlier drafts of this work enumerated first surfaces and then shapes,
//! and both came up short — the shape list missed `Class::Passphrase`, the
//! `pass:` record, which `me` refuses at rc 8 as *SECRET key material on ARGV*
//! and which leaked bare. A list you write by hand is a list you can be short
//! by one, and a security gate short by one class is not a gate.
//!
//! **The surface axis here is LONGER than the plan's, and deliberately.** The
//! plan enumerates `{bare, bundle, sysw, sysw pack, sysw show, sysw wipe, help,
//! sysw help}` — but `me` has FIVE top-level subcommands, and `seal` and `hash`
//! appear nowhere in that list. Both are covered here. `seal` is the reason it
//! matters: measured against the pre-guard binary,
//! `me seal --in <ms1>` printed
//! `me: cannot read ms10entrs…: No such file or directory` — the leak, on the
//! surface the plan forgot.
#![cfg(unix)]

use std::process::{Command, Output};

fn me() -> std::path::PathBuf {
    assert_cmd::cargo::cargo_bin("me")
}

fn run(args: &[&str]) -> Output {
    Command::new(me())
        .args(args)
        .output()
        .expect("me should run")
}

fn stderr_of(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// The refusal is recognisable by its own words, never by a bare exit code.
fn is_guard_refusal(o: &Output) -> bool {
    o.status.code() == Some(8)
        && stderr_of(o).contains("Refused BEFORE the command line was parsed")
}

const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon about";
const PASS: &str = "pass:6869";
const MT1: &str =
    "mt1p64chqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023sdu3a3jt9kk9kf";
/// The strings that make a set of [`MT1`]: `me` packs whole sets only.
const MT1_REST: [&str; 5] = [
    "mt1p64chqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636clsuspvzvuar3fcw",
    "mt1p64chqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qk4x2af8xrd8hm",
    "mt1p64chqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsj20mpprffz3kd",
    "mt1p64chqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyss872ftn0072q8k",
    "mt1p64chqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq0ynq8mcm0lj0x",
];

/// `record`, with the rest of its set where it is one string of one.
fn whole(record: &'static str) -> Vec<&'static str> {
    let rest: &[&str] = if record == MT1 { &MT1_REST } else { &[] };
    [&[record], rest].concat()
}

/// The repo's own signed-transaction fixture, as `tests/sysw_cli.rs` carries it.
const TX: &str = "tx:020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000";

/// **THE GATE.** Every surface × every argv shape × every argv-forbidden class
/// × every near-miss spelling: the material never reaches stderr.
///
/// The near-miss spellings are the leading-space and UPPERCASE forms.
/// `classify()` neither trims nor case-folds, so ` TX:<hex>` and `MS1…` come
/// back `Unknown` and leaked; a guard that skips trim+lowercase goes RED on
/// those rows while every canonical row stays green. That is why they are an
/// axis and not an afterthought.
#[test]
fn no_argv_forbidden_class_reaches_stderr_on_any_surface() {
    let surfaces: [&[&str]; 10] = [
        &[],
        &["bundle"],
        &["sysw"],
        &["sysw", "pack"],
        &["sysw", "show"],
        &["sysw", "wipe"],
        &["help"],
        &["sysw", "help"],
        // NOT in the plan's list. `seal` is where the omission bites.
        &["seal"],
        &["hash"],
    ];
    let classes = [
        ("Codex32Secret", MS1),
        ("Mnemonic", MNEMONIC),
        ("Passphrase", PASS),
        ("Mt", MT1),
        ("Tx", TX),
    ];

    let mut rows = 0usize;
    let mut leaks = Vec::new();
    for surface in surfaces {
        for (class, canonical) in classes {
            for (spelling, carrier) in [
                ("canonical", canonical.to_string()),
                ("leading space", format!(" {canonical}")),
                ("UPPERCASE", canonical.to_uppercase()),
            ] {
                for (shape, argv) in [
                    ("positional", vec![carrier.clone()]),
                    ("--in X", vec!["--in".to_string(), carrier.clone()]),
                    ("--in=X", vec![format!("--in={carrier}")]),
                ] {
                    let mut args: Vec<&str> = surface.to_vec();
                    args.extend(argv.iter().map(String::as_str));
                    let err = stderr_of(&run(&args));
                    rows += 1;
                    let body = carrier.trim();
                    if !body.is_empty() && err.contains(body) {
                        leaks.push(format!(
                            "me {} / {shape} / {class} / {spelling}",
                            surface.join(" ")
                        ));
                    }
                }
            }
        }
    }

    assert_eq!(
        rows, 450,
        "the cross-product must be generated, not sampled"
    );
    assert!(
        leaks.is_empty(),
        "{} of {rows} rows leaked the material to stderr:\n{}",
        leaks.len(),
        leaks.join("\n")
    );
}

/// **THE ORDERING TEST**, and it is what distinguishes pre- from post-parse
/// without modifying any non-test code.
///
/// `me --nosuchflag <ms1>` reaches the guard (exit **8**, the guard's wording)
/// and not clap (exit **64**, naming the flag). Measured on the pre-guard
/// binary: clap's usage exit, `error: unexpected argument '--nosuchflag' found`.
#[test]
fn the_guard_decides_before_clap_does() {
    let o = run(&["--nosuchflag", MS1]);
    assert!(
        is_guard_refusal(&o),
        "the guard must decide first; got {:?}:\n{}",
        o.status.code(),
        stderr_of(&o)
    );
    assert!(
        !stderr_of(&o).contains("unexpected argument"),
        "clap must not have run: {}",
        stderr_of(&o)
    );
}

/// **The override, and its SCOPE.** It is honoured only where the flag is
/// DECLARED — `sysw pack` and `seal`. Anywhere else the guard refuses even
/// though argv carries the flag, and it refuses with ITS wording rather than
/// letting clap reject an unexpected argument.
#[test]
fn allow_argv_secret_binds_only_where_it_is_declared() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let uf2 = dir.path().join("p.uf2");

    let o = run(&[
        "sysw",
        "pack",
        "--allow-argv-secret",
        "--no-passphrase",
        "--out",
        out.to_str().unwrap(),
        MS1,
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr_of(&o));

    let o = run(&[
        "seal",
        "--allow-argv-secret",
        MS1,
        "--seal-secret",
        "--out",
        uf2.to_str().unwrap(),
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "seal declares the flag too -- its positional is a deliberately retained \
         channel, so guarding the surface without offering the override would \
         DELETE a documented path rather than gate it: {}",
        stderr_of(&o)
    );

    for surface in [vec!["bundle"], vec!["sysw", "wipe"], vec!["hash"]] {
        let mut args = surface.clone();
        args.push("--allow-argv-secret");
        args.push(MS1);
        let o = run(&args);
        assert!(
            is_guard_refusal(&o),
            "me {} does not declare the flag, so it must still be refused BY THE \
             GUARD -- not by clap calling it an unexpected argument: {}",
            surface.join(" "),
            stderr_of(&o)
        );
    }
}

/// **THE POSITIVE CONTROLS, without which a refuse-everything guard passes
/// every row above.** `fn guard(_) -> ! { exit(8) }` satisfies both the
/// absence-of-secret gate and the ordering test.
#[test]
fn the_guard_refuses_nothing_it_should_not() {
    let dir = tempfile::tempdir().unwrap();

    // Exit codes unchanged from today's MEASURED values -- not bare
    // `.success()`, which `bundle`'s 2 fails for an unrelated reason.
    for (surface, code) in [
        (vec!["bundle"], 2),
        (vec!["help"], 0),
        (vec!["sysw", "help"], 0),
    ] {
        let o = run(&surface);
        assert_eq!(
            o.status.code(),
            Some(code),
            "me {} must be unchanged",
            surface.join(" ")
        );
        assert!(
            !stderr_of(&o).contains("Refused BEFORE"),
            "me {} must not meet the guard at all",
            surface.join(" ")
        );
    }

    // THREE of the eight subcommand shapes are BIP-39 words -- `bundle`, and
    // `help` twice, once inside `sysw help`. A per-token wordlist match would
    // refuse them. Granularity is the classifier's: a single word is not a
    // mnemonic, because a classifier DECODES rather than prefix-matches.
    for word in ["bundle", "help"] {
        assert!(
            bip39::Mnemonic::parse_in_normalized(bip39::Language::English, word).is_err(),
            "{word} must not classify as a mnemonic on its own"
        );
    }

    // A legitimate record still packs.
    let out = dir.path().join("ok.bin");
    let o = run(&[
        "sysw",
        "pack",
        "--no-passphrase",
        "--out",
        out.to_str().unwrap(),
        "text:6869",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr_of(&o));

    // A FILENAME containing an HRP is packed, not refused -- and so is one
    // named after an mt1 set. `mt1-2026-08-23-transfer.txt` is a filename, and
    // a classifier that decoded it would have to be a prefix matcher instead.
    for name in [
        format!("{MS1}.txt"),
        "mt1-2026-08-23-transfer.txt".to_string(),
    ] {
        let src = dir.path().join(&name);
        std::fs::write(&src, "text:6869\n").unwrap();
        let out = dir.path().join("fromfile.bin");
        let o = run(&[
            "sysw",
            "pack",
            "--no-passphrase",
            "--in",
            src.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            o.status.code(),
            Some(0),
            "a file named {name} must be readable: {}",
            stderr_of(&o)
        );
    }
}

/// **WHAT THE GUARD CANNOT REACH, asserted so the residue is a fact and not a
/// hope.** It is a consequence of asking a classifier rather than
/// prefix-matching, and the alternative is worse. (The unquoted twelve-word
/// phrase left this list: see `an_unquoted_run_of_twelve_words_is_refused`.)
#[test]
fn the_path_shape_out_of_reach_is_pinned() {
    let dir = tempfile::tempdir().unwrap();

    // F-267: a secret embedded in a PATH is out of reach, because it IS a
    // filename -- and refusing it would refuse every legitimate path.
    let src = dir.path().join(format!("{MS1}.txt"));
    std::fs::write(&src, "text:6869\n").unwrap();
    let out = dir.path().join("f267.bin");
    let o = run(&[
        "sysw",
        "pack",
        "--no-passphrase",
        "--in",
        src.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "F-267 residue: a path carrying a secret is still read: {}",
        stderr_of(&o)
    );
}

/// sweep-engrave-unquoted-phrase-argv (architect-secret-mn-decisions-1124 E6):
/// twelve or more CONSECUTIVE argv tokens that are each a word of the shipped
/// BIP-39 list (after trim and lowercase) are refused. The refusal names the
/// positions and never a word.
#[test]
fn an_unquoted_run_of_twelve_words_is_refused() {
    for surface in [
        &["sysw", "pack", "--no-passphrase"][..],
        &["bundle"][..],
        &["seal"][..],
    ] {
        let mut args: Vec<&str> = surface.to_vec();
        let first = args.len() + 1;
        args.extend(MNEMONIC.split(' '));
        let o = run(&args);
        assert!(is_guard_refusal(&o), "{surface:?}: {}", stderr_of(&o));
        let err = stderr_of(&o);
        // `bundle` is itself a BIP-39 word, so on that surface the run starts at
        // the subcommand: the ruling counts every token.
        let (first, last) = if surface[0] == "bundle" {
            (1, 13)
        } else {
            (first, first + 11)
        };
        assert!(
            err.contains(&format!("arguments {first} through {last} on ARGV")),
            "positions only: {err}"
        );
        assert!(!err.contains("abandon"), "a word was echoed: {err}");
        // architect-me-argv-residue-1208 Q3: separate words are no record, so
        // the run gets MBG-W3's remedy, never "`--allow-argv-secret` proceeds".
        assert!(
            err.contains(MBG_W3) && !err.contains("proceeds"),
            "{surface:?}: {err}"
        );
    }
    // Normalisation is the guard's own: case and surrounding space do not hide a word.
    let mut args = vec!["sysw", "pack", "--no-passphrase"];
    let spelled: Vec<String> = MNEMONIC
        .split(' ')
        .map(|w| format!(" {}", w.to_uppercase()))
        .collect();
    args.extend(spelled.iter().map(String::as_str));
    assert!(is_guard_refusal(&run(&args)));
}

/// The window never refuses a single word or a short run: `bundle` and `help`
/// are BIP-39 words and subcommands, and eleven words are not a phrase.
#[test]
fn a_run_shorter_than_twelve_words_is_not_refused() {
    let mut args = vec!["sysw", "pack", "--no-passphrase"];
    args.extend(MNEMONIC.split(' ').take(11));
    assert!(!is_guard_refusal(&run(&args)));
    // A non-word in the middle splits the run into two short ones.
    let mut args = vec!["sysw", "pack", "--no-passphrase"];
    args.extend(MNEMONIC.split(' ').take(6));
    args.push("--no-such-word");
    args.extend(MNEMONIC.split(' ').take(6));
    assert!(!is_guard_refusal(&run(&args)));
    assert!(!is_guard_refusal(&run(&["bundle"])));
    assert!(!is_guard_refusal(&run(&["help"])));
}

/// me-argv-guard-misses-bip93-v1 (architect-secret-rest-1208 Q6): every
/// ms1-shaped token -- a BIP-93 secret or share outside the constellation
/// profile, a share `mnemonic ms-shares split` makes, or a damaged card -- is
/// refused by the guard (exit 8) on every surface and every shape, and never
/// reaches stderr. BIP-93 vectors 1-4 verbatim (bip-0093.mediawiki:497, 515,
/// 533, 559); the split share and the damaged card are of the public
/// `abandon x11 about` seed.
const MS1_SHAPED: [(&str, &str); 6] = [
    (
        "BIP-93 vector 1 secret",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "BIP-93 vector 2 share A",
        "MS12NAMEA320ZYXWVUTSRQPNMLKJHGFEDCAXRPP870HKKQRM",
    ),
    (
        "BIP-93 vector 3 share a",
        "ms13casha320zyxwvutsrqpnmlkjhgfedca2a8d0zehn8a0t",
    ),
    (
        "BIP-93 vector 4 secret",
        "ms10leetsllhdmn9m42vcsamx24zrxgs3qrl7ahwvhw4fnzrhve25gvezzyqqtum9pgv99ycma",
    ),
    (
        "ms-shares split share",
        "ms1282dwqjml279lm3qejaj3e4n8thsquwcyjw84vva0n6numm",
    ),
    (
        "damaged card (last char)",
        "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7g",
    ),
];

#[test]
fn every_ms1_shaped_token_is_refused_by_the_guard_on_every_surface() {
    let surfaces: [&[&str]; 10] = [
        &[],
        &["ndef"],
        &["bundle"],
        &["sysw"],
        &["sysw", "show"],
        &["sysw", "wipe"],
        &["help"],
        &["seal"],
        &["hash"],
        &["sysw", "help"],
    ];
    let mut bad = Vec::new();
    let mut rows = 0usize;
    for surface in surfaces {
        for (name, v) in MS1_SHAPED {
            for argv in [
                vec![v.to_string()],
                vec!["--in".to_string(), v.to_string()],
                vec![format!("--in={v}")],
            ] {
                let mut args: Vec<&str> = surface.to_vec();
                args.extend(argv.iter().map(String::as_str));
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                if !is_guard_refusal(&o) || err.contains(v) {
                    bad.push(format!(
                        "me {} {:?} / {name}: rc {:?}, echoed {}",
                        surface.join(" "),
                        argv.len(),
                        o.status.code(),
                        err.contains(v)
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 180);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn an_ms1_shaped_token_is_named_as_a_secret_or_share() {
    let o = run(&["ndef", MS1_SHAPED[0].1]);
    assert_eq!(o.status.code(), Some(8), "{}", stderr_of(&o));
    assert!(
        stderr_of(&o).starts_with(
            "me: argument 2 on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET \
             key material -- an ms1 string (a codex32 secret or share, or a damaged copy of \
             one). A secret, or enough of its shares, can spend everything derived from it, \
             forever.\n"
        ),
        "{}",
        stderr_of(&o)
    );
    // MBG-W2 (architect-me-bip93-r1-1208 Q1): no remedy that fails as printed.
    let err = stderr_of(&o);
    assert!(
        err.contains(
            "No `me` command takes this string, by any channel: `me sysw pack` and \
             `me seal` place only constellation `ms1` records, and `me`, `me ndef` and \
             `me bundle` refuse every `ms1`. `--allow-argv-secret` does not lift this \
             refusal. Keep it off argv."
        ),
        "{err}"
    );
    assert!(
        !err.contains("records.txt") && !err.contains("proceeds"),
        "{err}"
    );
    // An ms-codec card keeps its own, existing wording.
    let o = run(&["ndef", MS1]);
    assert!(
        stderr_of(&o)
            .contains("is SECRET key material. It can spend everything derived from it, forever."),
        "{}",
        stderr_of(&o)
    );
}

/// architect-me-bip93-r1-1208 Q2: BIP-93 vector 1 (bip-0093.mediawiki:497) as a
/// holder may hold it -- grouped as the toolkit prints it, damaged in ways
/// BIP-93 repairs (:157-158 `b`/`i`/`o` and `?`, :421 deletions), or with
/// punctuation or a label attached. Each is refused by the guard on every
/// surface and shape, and neither it nor the clean card reaches stderr.
const V1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
const MS1_COPIES: [(&str, &str); 16] = [
    (
        "space-grouped",
        "ms10t estsx xxxxx xxxxx xxxxx xxxxx xxxxx 4nzvc a9cmc zlw",
    ),
    (
        "hyphen-grouped",
        "ms10t-estsx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-4nzvc-a9cmc-zlw",
    ),
    (
        "o for 0",
        "ms1otestsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "i for l",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmcziw",
    ),
    (
        "b for 8 (vector 2)",
        "MS12NAMEA320ZYXWVUTSRQPNMLKJHGFEDCAXRPPB70HKKQRM",
    ),
    (
        "1 for l",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmcz1w",
    ),
    (
        "? erasure",
        "ms10testsxxxxxxxxx?xxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "one deletion (47)",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "three deletions (45)",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "trailing period",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw.",
    ),
    (
        "quoted",
        "\"ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw\"",
    ),
    (
        "labelled",
        "share:ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "--in:",
        "--in:ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
    (
        "zero-width space",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw\u{200b}",
    ),
    (
        "trailing word",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw extra",
    ),
    (
        "leading label",
        "share a ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ),
];

#[test]
fn every_grouped_damaged_or_punctuated_ms1_copy_is_refused_on_every_surface() {
    let surfaces: [&[&str]; 10] = [
        &[],
        &["ndef"],
        &["bundle"],
        &["sysw"],
        &["sysw", "show"],
        &["sysw", "wipe"],
        &["help"],
        &["seal"],
        &["hash"],
        &["sysw", "help"],
    ];
    let mut bad = Vec::new();
    let mut rows = 0usize;
    for surface in surfaces {
        for (name, v) in MS1_COPIES {
            for argv in [
                vec![v.to_string()],
                vec!["--in".to_string(), v.to_string()],
                vec![format!("--in={v}")],
            ] {
                let mut args: Vec<&str> = surface.to_vec();
                args.extend(argv.iter().map(String::as_str));
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                let echoed = err.contains(v) || err.contains(V1);
                if !is_guard_refusal(&o) || echoed {
                    bad.push(format!(
                        "me {} {:?} / {name}: rc {:?}, echoed {echoed}",
                        surface.join(" "),
                        argv.len(),
                        o.status.code(),
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 480);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// A grouped ms-codec card reaches `classify` whole, so it keeps the
/// classifier's class wording, not MBG-W2; as written it is no record, so it
/// gets MBG-W3's remedy (architect-me-bip93-r2-1208 Q3).
#[test]
fn a_grouped_ms_codec_card_keeps_the_classifier_wording() {
    let grouped = "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f";
    assert_eq!(grouped.replace(' ', ""), MS1);
    let o = run(&["ndef", grouped]);
    let err = stderr_of(&o);
    assert!(is_guard_refusal(&o), "{err}");
    assert!(
        err.contains("is SECRET key material. It can spend everything derived from it, forever."),
        "{err}"
    );
    assert!(err.contains(MBG_W3) && !err.contains("proceeds"), "{err}");
    assert!(!err.contains(grouped) && !err.contains(MS1), "{err}");
}

/// MBG-W3's remedy sentence (architect-me-bip93-r2-1208 Q1).
const MBG_W3: &str =
    "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` \
                      does not lift this refusal.";

/// Forms placed only after normalising, with the class each names: the
/// suite's card, mnemonic and mt1 fixtures written as no record `sysw pack`
/// admits (grouped, labelled, quoted, punctuated, padded, mis-spaced or
/// uppercase).
fn unplaced_forms() -> Vec<(String, &'static str)> {
    let secret = "is SECRET key material.";
    vec![
        (
            "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f".to_string(),
            secret,
        ),
        (
            "ms10e-ntrsq-qqqqq-qqqqq-qqqqq-qqqqq-qqqqq-qqcj9-sxraq-34v7f".to_string(),
            secret,
        ),
        (format!("{MS1}."), secret),
        (format!("\"{MS1}\""), secret),
        (format!("share:{MS1}"), secret),
        (format!("share a {MS1}"), secret),
        (format!("{MS1}\u{200b}"), secret),
        (format!("--in:{MS1}"), secret),
        (format!("--in={MS1}"), secret),
        (MS1.to_ascii_uppercase(), secret),
        (format!(" {MS1}"), secret),
        (format!("my wallet: {MNEMONIC}"), secret),
        (MNEMONIC.to_ascii_uppercase(), secret),
        (MNEMONIC.replacen(' ', "  ", 1), secret),
        (MNEMONIC.replacen(' ', "\n", 1), secret),
        (format!("{MT1}."), "is BEARER material"),
    ]
}

/// architect-me-bip93-r2-1208 Q1 (review-me89-s1 I-1): a record placed only
/// after normalising gets MBG-W3, never `argv_refusal`'s two remedies, which
/// fail for it as printed (rc 2 from the container on the override and on the
/// file as held).
#[test]
fn a_record_placed_only_after_normalising_gets_its_own_remedy() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let mut bad = Vec::new();
    for (form, what) in unplaced_forms() {
        for lead in [vec!["sysw", "pack", "--out", out], vec!["ndef"]] {
            let mut args = lead.clone();
            args.push(&form);
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(what)
                || !err.contains(&format!("argument {} on ARGV", args.len()))
                || !err.contains(MBG_W3)
                || err.contains("proceeds")
                || err.contains("cj9sxraq")
                || err.contains("CJ9SXRAQ")
                || err.to_ascii_lowercase().contains("abandon")
                || err.contains("wr2cvky")
            {
                bad.push(format!("me {} {form:?}: {err}", lead.join(" ")));
            }
        }
    }
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
}

/// architect-me-bip93-r2-1208 Q1: `--allow-argv-secret` lifts only a token
/// `classify` places as written; the same forms are refused with MBG-W3 on
/// both surfaces that declare it, nothing is echoed and nothing is written.
#[test]
fn the_override_lifts_only_a_record_placed_as_written() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let pack = ["sysw", "pack", "--allow-argv-secret", "--out", out];
    let seal = ["seal", "--allow-argv-secret", "--seal-secret", "--out", out];
    let mut bad = Vec::new();
    for (form, _) in unplaced_forms() {
        for lead in [&pack[..], &seal[..]] {
            let mut args = lead.to_vec();
            args.push(&form);
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(MBG_W3)
                || err.contains("cj9sxraq")
                || err.contains("CJ9SXRAQ")
                || err.to_ascii_lowercase().contains("abandon")
                || err.contains("wr2cvky")
            {
                bad.push(format!(
                    "me {} {form:?}: rc {:?}: {err}",
                    lead[..2].join(" "),
                    o.status.code()
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    assert!(!std::path::Path::new(out).exists());
}

/// The control for the two rows above: MBG-W3's printed command works for
/// each record written as it says, and the override still lifts a record
/// placed as written (`sysw pack` and `seal`).
#[test]
fn the_unplaced_remedy_works_as_printed_and_the_override_still_lifts() {
    let dir = tempfile::tempdir().unwrap();
    for (n, record) in [MS1, MNEMONIC, MT1].into_iter().enumerate() {
        let recs = dir.path().join(format!("records{n}.txt"));
        std::fs::write(&recs, whole(record).join("\n")).unwrap();
        let out = dir.path().join(format!("p{n}.bin"));
        let o = run(&[
            "sysw",
            "pack",
            "--no-passphrase",
            "--in",
            recs.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(o.status.code(), Some(0), "file {n}: {}", stderr_of(&o));
        let out = dir.path().join(format!("q{n}.bin"));
        let mut args = vec![
            "sysw",
            "pack",
            "--allow-argv-secret",
            "--no-passphrase",
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend(whole(record));
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "override {n}: {}", stderr_of(&o));
    }
    let uf2 = dir.path().join("p.uf2");
    let o = run(&[
        "seal",
        "--allow-argv-secret",
        "--seal-secret",
        "--out",
        uf2.to_str().unwrap(),
        MS1,
    ]);
    assert_eq!(o.status.code(), Some(0), "seal: {}", stderr_of(&o));
}

/// architect-me-bip93-r1-1208 Q1: `--allow-argv-secret` lifts the guard for
/// records `sysw pack` and `seal` can place, never for a token only the ms1
/// shape catches. Without the guard, each of these reached a reader or clap,
/// which echoed it (rc 32 or 64) or refused it as a record (rc 2).
#[test]
fn the_override_does_not_lift_the_ms1_shape_refusal() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let pack = ["sysw", "pack", "--allow-argv-secret", "--out", out];
    let seal = ["seal", "--allow-argv-secret", "--seal-secret", "--out", out];
    let mut bad = Vec::new();
    for (lead, tail) in [
        (&pack[..], vec![V1]),
        (&pack[..], vec!["--in", V1]),
        (&pack[..], vec!["--expect", V1]),
        (&pack[..], vec!["--as", V1]),
        (&pack[..], vec!["--passphrase-words", V1]),
        (&seal[..], vec![V1]),
        (&seal[..], vec!["--in", V1]),
        (&seal[..], vec!["--iterations", V1]),
        (
            &["seal", "--allow-argv-secret"][..],
            vec!["--seal-secret=ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw"],
        ),
    ] {
        let mut args = lead.to_vec();
        args.extend(tail);
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o) || !err.contains("an ms1 string") || err.contains(V1) {
            bad.push(format!(
                "me {}: rc {:?}, echoed {}",
                args.join(" "),
                o.status.code(),
                err.contains(V1)
            ));
        }
    }
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    assert!(!std::path::Path::new(out).exists());
}

/// The shape rule's length and character clauses, pinned from the other side:
/// a short `ms1` token, one character under 45, and `ms1`-named files are not
/// refused (M-1 of review-fixdoc-me-bip93-guard-1208, widened for r1 Q2).
#[test]
fn an_ms1_prefixed_path_or_short_token_is_not_refused_by_the_shape_rule() {
    let short44 = &V1[..44];
    for v in [
        "ms1qqqqqqq",
        short44,
        "ms1-2026-08-23-share-export-backup-list-for-the-safe.txt",
        "ms1_2026_08_23_share_export_backup_list_for_the_safe_copy",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw/notes",
    ] {
        for args in [vec!["ndef", "--in", v], vec!["bundle", "--in", v]] {
            assert!(
                !is_guard_refusal(&run(&args)),
                "me {} must not meet the shape rule",
                args.join(" ")
            );
        }
    }
}

/// review-me89-r2fold M/I fix: run MBG-W3's remedy command exactly as the refusal prints it.
#[test]
fn the_printed_unplaced_remedy_command_runs_as_printed() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("records.txt"), format!("{MS1}\n")).unwrap();
    let o = run(&["ndef", &format!("share:{MS1}")]);
    let err = stderr_of(&o);
    let line = err
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("me sysw pack --in"))
        .expect("the refusal prints the file command")
        .to_string();
    let mut words = line.split_whitespace();
    assert_eq!(words.next(), Some("me"));
    let o = Command::new(me())
        .args(words)
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{line}: {}", stderr_of(&o));
    assert!(dir.path().join("p.bin").exists());
}

/// MBG-W5's remedy sentence (architect-me-flag-slot-1208 Q1), without the option.
const MBG_W5: &str = "`--allow-argv-secret` lifts only a record given on its own, never an \
                      option's value, so it does not lift this refusal.";

/// `me <surface> --help`'s long options that take a value (`--name <VALUE>`),
/// so an option added later joins the cross-product below by itself.
fn value_options(surface: &[&str]) -> Vec<String> {
    let mut args = surface.to_vec();
    args.push("--help");
    let help = String::from_utf8_lossy(&run(&args).stdout).into_owned();
    help.lines()
        .filter_map(|l| {
            let l = l.trim_start();
            let (name, rest) = l.split_once(' ')?;
            (name.starts_with("--") && rest.starts_with('<')).then(|| name.to_string())
        })
        .collect()
}

/// architect-me-flag-slot-1208 Q1 (me-argv-override-flag-slot-echo): on the
/// two surfaces that declare `--allow-argv-secret`, a record `classify` places
/// as written but given as an option's value is refused with MBG-W5, with or
/// without the override. With it lifted, `--in` echoed it in the read error
/// (rc 32), `--expect`, `--iterations`, `--passphrase-words` and `--as` in
/// clap's error (rc 64), and `--out` named a file after it (rc 0).
#[test]
fn a_record_given_as_an_options_value_is_refused_with_or_without_the_override() {
    let classes = [
        (MS1, "cj9sxraq"),
        (MNEMONIC, "abandon"),
        (PASS, "6869"),
        (MT1, "herdfykhh"),
        (TX, "7c8da925af70"),
    ];
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for (surface, must) in [
        (&["sysw", "pack"][..], "--no-passphrase"),
        (&["seal"][..], "--seal-secret"),
    ] {
        for flag in value_options(surface) {
            for (body, needle) in classes {
                let other = if body == MS1 { MNEMONIC } else { MS1 };
                for overridden in [true, false] {
                    let mut tails =
                        vec![vec![flag.as_str(), body, other], vec![flag.as_str(), body]];
                    if overridden {
                        tails.push(vec![other, flag.as_str(), body]);
                    }
                    for tail in tails {
                        let dir = tempfile::tempdir().unwrap();
                        let mut args = surface.to_vec();
                        if overridden {
                            args.push("--allow-argv-secret");
                        }
                        args.push(must);
                        if flag != "--out" {
                            args.extend(["--out", "p.bin"]);
                        }
                        args.extend(tail);
                        let o = Command::new(me())
                            .args(&args)
                            .current_dir(dir.path())
                            .stdin(std::process::Stdio::null())
                            .output()
                            .unwrap();
                        let err = stderr_of(&o);
                        let echoed = err.contains(needle)
                            || String::from_utf8_lossy(&o.stdout).contains(needle);
                        let wrote = std::fs::read_dir(dir.path()).unwrap().count();
                        rows += 1;
                        if !is_guard_refusal(&o)
                            || !err.contains(&format!("It was given as the value of `{flag}`"))
                            || !err.contains(MBG_W5)
                            || err.contains("proceeds")
                            || echoed
                            || wrote != 0
                        {
                            bad.push(format!(
                                "me {} {flag} <{needle}> override={overridden}: rc {:?}, echoed {echoed}, wrote {wrote}: {}",
                                surface.join(" "),
                                o.status.code(),
                                err.lines().next().unwrap_or("")
                            ));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(rows, 275, "the two surfaces declare 7 + 4 value options");
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The control: a record given on its own is still lifted after a boolean
/// option or `--`, and after `--` an option's name is a record, not a slot.
#[test]
fn a_record_given_on_its_own_after_a_flag_or_dashdash_is_still_lifted() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    for tail in [
        &["--no-passphrase", "--now", MS1][..],
        &["--no-passphrase", "--allow-weak", MS1][..],
        &["--now", "--no-passphrase", MS1][..],
        &["--no-passphrase", "--", MS1][..],
    ] {
        let mut args = vec!["sysw", "pack", "--allow-argv-secret", "--out", out];
        args.extend(tail);
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{tail:?}: {}", stderr_of(&o));
    }
    for tail in [
        &["--seal-secret", MS1][..],
        &["--seal-secret", "--", MS1][..],
    ] {
        let mut args = vec!["seal", "--allow-argv-secret", "--out", out];
        args.extend(tail);
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{tail:?}: {}", stderr_of(&o));
    }
    let o = run(&[
        "sysw",
        "pack",
        "--allow-argv-secret",
        "--no-passphrase",
        "--out",
        out,
        "--",
        "--in",
        MS1,
    ]);
    let err = stderr_of(&o);
    assert!(
        !err.contains("given as the value of") && !err.contains("cj9sxraq"),
        "after `--`, `--in` is a record: rc {:?}: {err}",
        o.status.code()
    );
}

/// MBG-W5's printed command runs as printed.
#[test]
fn the_printed_option_value_remedy_command_runs_as_printed() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("records.txt"), format!("{MS1}\n")).unwrap();
    let o = run(&["sysw", "pack", "--allow-argv-secret", "--expect", MS1]);
    let err = stderr_of(&o);
    assert!(err.contains(MBG_W5), "rc {:?}: {err}", o.status.code());
    let line = err
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("me sysw pack --in"))
        .expect("the refusal prints the file command")
        .to_string();
    let mut words = line.split_whitespace();
    assert_eq!(words.next(), Some("me"));
    let o = Command::new(me())
        .args(words)
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{line}: {}", stderr_of(&o));
    assert!(dir.path().join("p.bin").exists());
}

/// The suite's BIP-39 phrase with marks around or between its words, as one
/// argv token (architect-me-argv-residue-1208 Q1).
fn marked_phrases() -> Vec<(&'static str, String)> {
    let words: Vec<&str> = MNEMONIC.split(' ').collect();
    vec![
        ("trailing period", format!("{MNEMONIC}.")),
        ("trailing comma", format!("{MNEMONIC},")),
        ("double-quoted", format!("\"{MNEMONIC}\"")),
        ("single-quoted", format!("'{MNEMONIC}'")),
        ("parenthesised", format!("({MNEMONIC})")),
        ("bracketed", format!("[{MNEMONIC}]")),
        ("smart quotes", format!("\u{201c}{MNEMONIC}\u{201d}")),
        ("guillemets", format!("\u{ab}{MNEMONIC}\u{bb}")),
        ("padded quotes", format!(" \"{MNEMONIC}\" ")),
        ("quoted, period inside", format!("\"{MNEMONIC}.\"")),
        (
            "upper, parenthesised",
            format!("({}).", MNEMONIC.to_uppercase()),
        ),
        ("zero-width space", format!("{MNEMONIC}\u{200b}")),
        ("comma-separated", words.join(", ")),
        ("comma-glued", words.join(",")),
        (
            "numbered",
            words
                .iter()
                .enumerate()
                .map(|(i, w)| format!("{}. {w}", i + 1))
                .collect::<Vec<_>>()
                .join(" "),
        ),
        ("label, no colon", format!("mnemonic {MNEMONIC}")),
    ]
}

/// architect-me-argv-residue-1208 Q1 (me-argv-guard-phrase-edge-punct-echo):
/// each marked phrase is placed through its phrase window, so on every surface,
/// with or without the override, it is a guard refusal with the class wording
/// and MBG-W3, nothing is echoed and nothing is written.
#[test]
fn a_phrase_with_marks_around_or_between_its_words_gets_the_unplaced_remedy() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let surfaces: [&[&str]; 7] = [
        &[],
        &["ndef"],
        &["bundle"],
        &["sysw", "pack", "--out", out],
        &["sysw", "pack", "--allow-argv-secret", "--out", out],
        &["seal", "--seal-secret", "--out", out],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out],
    ];
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for surface in surfaces {
        for (name, form) in marked_phrases() {
            for tail in [form.clone(), format!("--in={form}")] {
                let mut args = surface.to_vec();
                args.push(&tail);
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                if !is_guard_refusal(&o)
                    || !err.contains("is SECRET key material.")
                    || !err.contains(MBG_W3)
                    || !err.contains("a BIP-39 phrase is its words alone, one space apart")
                    || err.contains("proceeds")
                    || err.to_ascii_lowercase().contains("abandon")
                {
                    bad.push(format!(
                        "me {} / {name}: rc {:?}: {}",
                        surface.join(" "),
                        o.status.code(),
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 224);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-argv-residue-1208 Q2 (me-argv-guard-ms1-residue): an ms1
/// string with text glued to its front, or with marks between its groups,
/// is found by its BIP-93 checksum and refused with MBG-W2 on every surface
/// and shape, with or without the override; nothing is echoed.
#[test]
fn an_ms1_string_glued_to_a_word_or_split_by_marks_is_refused_by_its_checksum() {
    let grouped = |s: &str, mark: &str| {
        s.as_bytes()
            .chunks(5)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(mark)
    };
    let forms = vec![
        format!("x{V1}"),
        format!("seed{V1}"),
        format!("share1{V1}"),
        format!("X{}", V1.to_uppercase()),
        format!("seed{MS1}"),
        grouped(V1, "."),
        grouped(V1, "_"),
        grouped(V1, "/"),
        grouped(V1, "*"),
        grouped(MS1, "."),
    ];
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let surfaces: [&[&str]; 8] = [
        &[],
        &["ndef"],
        &["bundle"],
        &["sysw", "show"],
        &["seal"],
        &["hash"],
        &["sysw", "pack", "--allow-argv-secret", "--out", out],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out],
    ];
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for surface in surfaces {
        for f in &forms {
            for argv in [
                vec![f.clone()],
                vec!["--in".to_string(), f.clone()],
                vec![format!("--in={f}")],
            ] {
                let mut args: Vec<&str> = surface.to_vec();
                args.extend(argv.iter().map(String::as_str));
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                let low = err.to_ascii_lowercase();
                if !is_guard_refusal(&o)
                    || !err.contains("an ms1 string")
                    || low.contains(&f.to_ascii_lowercase())
                    || low.contains("4nzvca9")
                    || low.contains("cj9sxraq")
                {
                    bad.push(format!(
                        "me {} {f:?} ({} args): rc {:?}",
                        surface.join(" "),
                        argv.len(),
                        o.status.code()
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 240);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// The checksum rule from the other side (F-267 and r1's path pins): a path
/// or name that carries a card behind a `/` or before an extension, or text
/// that only looks like one, is not refused.
#[test]
fn a_path_holding_a_card_or_a_near_miss_is_not_refused_by_the_checksum_rule() {
    for v in [
        format!("/x/{V1}"),
        format!("x/{V1}"),
        format!("{V1}.txt"),
        format!("notes.{V1}"),
        format!("{V1}/notes"),
        // A glued card with one character changed fails its checksum.
        format!("x{}", V1.replacen("4nzvca9", "4nzvca8", 1)),
    ] {
        for args in [vec!["ndef", "--in", &v], vec!["bundle", "--in", &v]] {
            assert!(
                !is_guard_refusal(&run(&args)),
                "me {} must not meet the guard",
                args.join(" ")
            );
        }
    }
}

/// architect-me-argv-residue-1208 Q3 (me-argv-word-run-override-remedy): the
/// override does not lift an unquoted run, because each word would be its own
/// record and both declaring verbs refuse that (rc 2 on 5def8520). The
/// refusal prints MBG-W3, whose command works for the phrase written as it
/// says (`the_unplaced_remedy_works_as_printed_and_the_override_still_lifts`).
#[test]
fn the_override_does_not_lift_an_unquoted_run() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    for lead in [
        &["sysw", "pack", "--allow-argv-secret", "--out", out][..],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(MNEMONIC.split(' '));
        let o = run(&args);
        let err = stderr_of(&o);
        assert!(
            is_guard_refusal(&o),
            "{lead:?}: rc {:?}: {err}",
            o.status.code()
        );
        assert!(
            err.contains(MBG_W3) && !err.contains("proceeds") && !err.contains("abandon"),
            "{err}"
        );
    }
    assert!(!std::path::Path::new(out).exists());
}

/// me-argv-refusal-allow-flag-sysw-alone: the as-written refusal names both
/// verbs that declare the override.
#[test]
fn the_as_written_refusal_names_both_verbs_that_declare_the_override() {
    let err = stderr_of(&run(&["ndef", MS1]));
    assert!(
        err.contains("That flag is declared on `sysw pack` and `seal` alone"),
        "{err}"
    );
}

/// MBG-W4's remedy sentence (architect-me-phrase-checksum-1208 Q1).
const MBG_W4: &str = "No `me` command takes these words, by any channel: `me sysw pack` and \
                      `me seal` place only a BIP-39 phrase whose checksum verifies";

/// MBG-W4's first line, after the position(s).
const MBG_W4_WHAT: &str = "SECRET key material -- twelve or more BIP-39 words that are not a \
                           phrase whose checksum verifies";

/// The suite's phrase with its checksum broken: twelve `abandon`, and
/// `abandon x11 about` with its sixth word swapped for `ability` (neither
/// verifies; `a_phrase_whose_checksum_fails_is_refused_as_not_a_phrase`
/// asserts it).
fn broken_phrases() -> [String; 2] {
    let mut swapped: Vec<&str> = MNEMONIC.split(' ').collect();
    swapped[5] = "ability";
    [["abandon"; 12].join(" "), swapped.join(" ")]
}

/// The broken phrases as one argv token, bare and with the marks the residue
/// fix reads (architect-me-argv-residue-1208 Q1), plus twenty-four `abandon`.
fn broken_phrase_forms() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (k, p) in broken_phrases().iter().enumerate() {
        let words: Vec<&str> = p.split(' ').collect();
        for (name, form) in [
            ("bare", p.clone()),
            ("double-quoted", format!("\"{p}\"")),
            ("parenthesised, period", format!("({p}).")),
            ("uppercase", p.to_uppercase()),
            ("zero-width space", format!("{p}\u{200b}")),
            ("comma-glued", words.join(",")),
            (
                "numbered",
                words
                    .iter()
                    .enumerate()
                    .map(|(i, w)| format!("{}. {w}", i + 1))
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            ("label", format!("phrase {p}")),
        ] {
            v.push((format!("broken {k}, {name}"), form));
        }
    }
    v.push(("twenty-four".to_string(), vec!["abandon"; 24].join(" ")));
    v
}

/// architect-me-phrase-checksum-1208 Q1 (me-argv-guard-phrase-checksum-residue):
/// twelve or more wordlist words in one token that no window places as a
/// phrase are refused with MBG-W4 on every surface and shape, with or without
/// the override; nothing is echoed and nothing is written.
#[test]
fn a_phrase_whose_checksum_fails_is_refused_as_not_a_phrase() {
    for p in broken_phrases() {
        assert!(
            bip39::Mnemonic::parse_in_normalized(bip39::Language::English, &p).is_err(),
            "{p}"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let surfaces: [&[&str]; 7] = [
        &[],
        &["ndef"],
        &["bundle"],
        &["sysw", "pack", "--out", out],
        &["sysw", "pack", "--allow-argv-secret", "--out", out],
        &["seal", "--seal-secret", "--out", out],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out],
    ];
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for surface in surfaces {
        for (name, form) in broken_phrase_forms() {
            let eq = format!("--in={form}");
            for tail in [vec![form.as_str()], vec![eq.as_str()], vec!["--in", &form]] {
                let mut args = surface.to_vec();
                args.extend(tail);
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                let low = err.to_ascii_lowercase();
                if !is_guard_refusal(&o)
                    || !err.contains(MBG_W4_WHAT)
                    || !err.contains(MBG_W4)
                    || err.contains(MBG_W3)
                    || err.contains("proceeds")
                    || low.contains("abandon")
                    || low.contains("ability")
                {
                    bad.push(format!(
                        "me {} / {name}: rc {:?}: {}",
                        surface.join(" "),
                        o.status.code(),
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 357);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-phrase-checksum-1208 Q1: an unquoted run none of whose
/// windows verifies gets MBG-W4, not MBG-W3, whose file remedy fails for it
/// as printed (rc 2: `sysw pack` places only a phrase whose checksum verifies).
#[test]
fn an_unquoted_run_whose_checksum_fails_gets_the_not_a_phrase_refusal() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let mut bad = Vec::new();
    for p in broken_phrases() {
        for lead in [
            &["sysw", "pack", "--out", out][..],
            &["sysw", "pack", "--allow-argv-secret", "--out", out][..],
            &["seal", "--allow-argv-secret", "--seal-secret", "--out", out][..],
            &["bundle"][..],
            &[][..],
        ] {
            let mut args = lead.to_vec();
            args.extend(p.split(' '));
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(&format!(" through {} on ARGV", args.len()))
                || !err.contains(MBG_W4_WHAT)
                || !err.contains(MBG_W4)
                || err.contains(MBG_W3)
                || err.contains("abandon")
            {
                bad.push(format!("me {lead:?}: rc {:?}: {err}", o.status.code()));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(!std::path::Path::new(out).exists());
}

/// The negative pin for MBG-W4 and MBG-W6: eleven wordlist words alone are
/// no window, nor are eleven after a flag, ten with two runs off the list, or
/// twelve three-letter starts. (Twelve with one off the list, and a path
/// holding eleven, are now refused: architect-me-phrase-residue-1208 Q1, in
/// `a_phrase_cut_to_four_letters_or_with_one_word_off_is_refused`.)
#[test]
fn eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase() {
    let eleven = ["abandon"; 11].join(" ");
    let ten_two_off = format!("{} x y", ["abandon"; 10].join(" "));
    let three = ["aba"; 12].join(" ");
    for tail in [
        vec![eleven.as_str()],
        vec!["--in", &eleven],
        vec![ten_two_off.as_str()],
        vec![three.as_str()],
    ] {
        let mut args = vec!["bundle"];
        args.extend(tail);
        let o = run(&args);
        assert!(!is_guard_refusal(&o), "{args:?}: {}", stderr_of(&o));
    }
}

/// MBG-W6's first line, after the position(s).
const MBG_W6_WHAT: &str = "SECRET key material -- twelve or more words, each a BIP-39 word \
                           or its first four or more letters, but for at most one";

/// MBG-W6's remedy.
const MBG_W6: &str = "No `me` command takes these words, by any channel: `me sysw pack` and \
                      `me seal` place only a BIP-39 phrase whose words are written in full";

/// The surfaces the phrase-residue rows run on (with and without the override).
fn residue_surfaces(out: &str) -> [Vec<&str>; 7] {
    [
        vec![],
        vec!["ndef"],
        vec!["bundle"],
        vec!["sysw", "pack", "--out", out],
        vec!["sysw", "pack", "--allow-argv-secret", "--out", out],
        vec!["seal", "--seal-secret", "--out", out],
        vec!["seal", "--allow-argv-secret", "--seal-secret", "--out", out],
    ]
}

/// architect-me-phrase-residue-1208 Q1 (a): a phrase spread over several
/// tokens with marks is read across them. A window of whole words that
/// verifies gets MBG-W3 (written on one line, it packs); twelve whole words
/// that do not get MBG-W4. Positions are named, never a word.
#[test]
fn a_phrase_spread_over_several_tokens_is_refused() {
    let mn: Vec<String> = MNEMONIC.split(' ').map(String::from).collect();
    let z12: Vec<String> = vec!["abandon".to_string(); 12];
    let comma = |ws: &[String]| -> Vec<String> {
        ws.iter()
            .enumerate()
            .map(|(i, w)| {
                if i + 1 < ws.len() {
                    format!("{w},")
                } else {
                    w.clone()
                }
            })
            .collect()
    };
    let halves = |ws: &[String]| vec![ws[..6].join(" "), ws[6..].join(" ")];
    let forms: Vec<(&str, Vec<String>, bool)> = vec![
        ("unquoted comma list", comma(&mn), true),
        ("two quoted halves", halves(&mn), true),
        (
            "four comma-glued quarters",
            mn.chunks(3).map(|c| c.join(",")).collect(),
            true,
        ),
        (
            "numbered, unquoted",
            mn.iter()
                .enumerate()
                .flat_map(|(i, w)| [format!("{}.", i + 1), w.clone()])
                .collect(),
            true,
        ),
        (
            "quote marks on the end words",
            mn.iter()
                .enumerate()
                .map(|(i, w)| match i {
                    0 => format!("\"{w}"),
                    11 => format!("{w}\""),
                    _ => w.clone(),
                })
                .collect(),
            true,
        ),
        ("unquoted comma list, checksum fails", comma(&z12), false),
        ("two quoted halves, checksum fails", halves(&z12), false),
    ];
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for surface in residue_surfaces(out) {
        for (name, tokens, verifies) in &forms {
            let mut args = surface.clone();
            args.extend(tokens.iter().map(String::as_str));
            let o = run(&args);
            rows += 1;
            let err = stderr_of(&o);
            let wording = if *verifies {
                err.contains("is SECRET key material.") || err.contains("are SECRET key material.")
            } else {
                err.contains(MBG_W4_WHAT) && err.contains(MBG_W4)
            };
            if !is_guard_refusal(&o)
                || !wording
                || err.contains(MBG_W3) != *verifies
                || !err.contains(&format!(" through {} on ARGV", args.len()))
                || err.contains("proceeds")
                || err.to_ascii_lowercase().contains("abandon")
            {
                bad.push(format!(
                    "me {} / {name}: rc {:?}: {}",
                    surface.join(" "),
                    o.status.code(),
                    err.lines().next().unwrap_or("")
                ));
            }
        }
    }
    assert_eq!(rows, 49);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-phrase-residue-1208 Q1 (b), (c): a phrase cut to its words'
/// first four letters (BIP-39: they identify the word), or with one word off
/// the list (misspelt at the start, in the middle or at the end, or replaced),
/// in one token or several, gets MBG-W6 on every surface and shape, with or
/// without the override; nothing is echoed and nothing is written.
#[test]
fn a_phrase_cut_to_four_letters_or_with_one_word_off_is_refused() {
    let four = |ws: &[&str]| -> Vec<String> {
        ws.iter()
            .map(|w| w.chars().take(4).collect::<String>())
            .collect()
    };
    let mn: Vec<&str> = MNEMONIC.split(' ').collect();
    let off = |k: usize, w: &str| {
        let mut v: Vec<String> = mn.iter().map(|s| s.to_string()).collect();
        v[k] = w.to_string();
        v
    };
    let mut mn24 = vec!["abandon"; 23];
    mn24.push("art");
    let mut four_one_off = four(&mn);
    four_one_off[10] = "abnd".to_string();
    let one_token: Vec<(&str, String)> = vec![
        ("four letters", four(&mn).join(" ")),
        (
            "four letters, upper, comma-glued",
            four(&mn).join(",").to_uppercase(),
        ),
        ("first word misspelt", off(0, "abnadon").join(" ")),
        ("sixth word misspelt", off(5, "abandn").join(" ")),
        ("last word misspelt", off(11, "abuot").join(" ")),
        ("seventh word replaced", off(6, "bitcoin").join(" ")),
        ("twenty-four, four letters", four(&mn24).join(" ")),
        ("four letters, one off", four_one_off.join(" ")),
    ];
    let several: Vec<(&str, Vec<String>)> = vec![
        ("four letters, unquoted", four(&mn)),
        ("sixth word misspelt, unquoted", off(5, "abandn")),
        (
            "an eleven-word path",
            vec![
                "--in".to_string(),
                format!("/nonexistent/{}.txt", ["abandon"; 11].join("-")),
            ],
        ),
    ];
    for (_, f) in &one_token {
        assert!(
            bip39::Mnemonic::parse_in_normalized(bip39::Language::English, f).is_err(),
            "{f}"
        );
    }
    let needles = ["aban", "abnad", "abuot", "bitcoin", "abnd"];
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let mut rows = 0usize;
    let mut bad = Vec::new();
    let mut check = |args: &[&str], name: &str| {
        let o = run(args);
        rows += 1;
        let err = stderr_of(&o);
        let low = err.to_ascii_lowercase();
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W6_WHAT)
            || !err.contains(MBG_W6)
            || err.contains(MBG_W3)
            || err.contains(MBG_W4_WHAT)
            || err.contains("proceeds")
            || needles.iter().any(|n| low.contains(n))
        {
            bad.push(format!(
                "me {args:?} / {name}: rc {:?}: {}",
                o.status.code(),
                err.lines().next().unwrap_or("")
            ));
        }
    };
    for surface in residue_surfaces(out) {
        for (name, form) in &one_token {
            let eq = format!("--in={form}");
            for tail in [vec![form.as_str()], vec![eq.as_str()], vec!["--in", form]] {
                let mut args = surface.clone();
                args.extend(tail);
                check(&args, name);
            }
        }
        for (name, tokens) in &several {
            let mut args = surface.clone();
            args.extend(tokens.iter().map(String::as_str));
            check(&args, name);
        }
    }
    assert_eq!(rows, 189);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-phrase-residue-1208 Q1: under the override, phrases written
/// as records side by side are records, not one stretch: each is lifted as
/// before and the container takes both.
#[test]
fn the_override_keeps_phrases_written_as_records_apart() {
    let mn24 = format!("{} art", ["abandon"; 23].join(" "));
    let dir = tempfile::tempdir().unwrap();
    for (n, lead) in [
        &["sysw", "pack", "--allow-argv-secret", "--no-passphrase"][..],
        &["seal", "--allow-argv-secret", "--seal-secret"][..],
    ]
    .iter()
    .enumerate()
    {
        let out = dir.path().join(format!("p{n}.bin"));
        let mut args = lead.to_vec();
        args.extend(["--out", out.to_str().unwrap(), MNEMONIC, &mn24]);
        let o = run(&args);
        assert!(!is_guard_refusal(&o), "{lead:?}: {}", stderr_of(&o));
        assert_eq!(o.status.code(), Some(0), "{lead:?}: {}", stderr_of(&o));
        assert!(out.exists(), "{lead:?}");
    }
}

/// The four public 24-word BIP-39 vectors (trezor `vectors.json`, english).
const VECTORS_24: [&str; 4] = [
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
     abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
     abandon art",
    "legal winner thank year wave sausage worth useful legal winner thank year wave sausage \
     worth useful legal winner thank year wave sausage worth title",
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage absurd amount \
     doctor acoustic avoid letter advice cage absurd amount doctor acoustic bless",
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo \
     zoo vote",
];

/// Words of the public vectors a refusal must never print.
const VECTOR_NEEDLES: [&str; 7] = [
    "abandon", "winner", "sausage", "acoustic", "absurd", "zoo zoo", "yellow",
];

/// MBG-W10's first line, after the position(s) (architect-me-residue-w3w4-1208 Q1).
const MBG_W10_WHAT: &str = "SECRET key material -- BIP-39 words that hold two or more phrases \
                            whose checksums verify, one after another, and no one phrase \
                            across them all.";

/// MBG-W10's remedy for the other reading.
const MBG_W10: &str = "If they are one longer phrase, a word is wrong: check the words \
                       against your backup.";

fn verifies(ws: &[&str]) -> bool {
    bip39::Mnemonic::parse_in_normalized(bip39::Language::English, &ws.join(" ")).is_ok()
}

/// One-word-damaged copies of the public 24-word vectors that still hold a
/// 12-, 15-, 18- or 21-word window whose checksum verifies (the review's I-1
/// case): for each vector, the first such substitution (every seventh list
/// word) at its first, twelfth and last word; and the review's own row, the
/// legal-winner vector with `worth` (word 7) swapped for `abandon`.
fn damaged_with_a_verifying_window() -> Vec<String> {
    let list = bip39::Language::English.word_list();
    let mut v = Vec::new();
    for p in VECTORS_24 {
        let words: Vec<&str> = p.split(' ').collect();
        assert!(verifies(&words), "{p}");
        for pos in [0usize, 11, 23] {
            let hit = list.iter().step_by(7).find_map(|w| {
                let mut d = words.clone();
                d[pos] = w;
                let sub = [12usize, 15, 18, 21]
                    .iter()
                    .any(|&n| (0..=24 - n).any(|i| verifies(&d[i..i + n])));
                (*w != words[pos] && !verifies(&d) && sub).then(|| d.join(" "))
            });
            v.push(hit.expect("a damaged copy with a verifying window"));
        }
    }
    let mut review: Vec<&str> = VECTORS_24[1].split(' ').collect();
    assert_eq!(review[6], "worth");
    review[6] = "abandon";
    assert!(!verifies(&review) && verifies(&review[6..18]));
    v.push(review.join(" "));
    v
}

/// architect-me-residue-w3w4-1208 Q1 (a): a one-word-damaged 24-word phrase
/// gets MBG-W4 in one token and as separate words, with or without the
/// override, though a shorter window of it verifies by chance; MBG-W3's file
/// command fails for it as printed (rc 2).
#[test]
fn a_damaged_long_phrase_is_refused_as_not_a_phrase_though_a_window_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for d in damaged_with_a_verifying_window() {
        for lead in [
            &["sysw", "pack", "--out", out][..],
            &["sysw", "pack", "--allow-argv-secret", "--out", out][..],
            &[][..],
        ] {
            for unquoted in [false, true] {
                let mut args = lead.to_vec();
                if unquoted {
                    args.extend(d.split(' '));
                } else {
                    args.push(&d);
                }
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                if !is_guard_refusal(&o)
                    || !err.contains(MBG_W4_WHAT)
                    || !err.contains(MBG_W4)
                    || err.contains(MBG_W3)
                    || err.contains(MBG_W10_WHAT)
                    || err.contains("proceeds")
                    || VECTOR_NEEDLES.iter().any(|n| err.contains(n))
                {
                    bad.push(format!(
                        "me {lead:?} unquoted={unquoted}: rc {:?}: {}",
                        o.status.code(),
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 78);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-residue-w3w4-1208 Q1: a word off the list beside an unquoted
/// run counts against it. The public 18-word legal-winner vector with `year`
/// (word 4) typed as `bitcoin` leaves a run of 14 words whose first 12 verify;
/// read with its neighbours it is a damaged phrase (MBG-W4), not a phrase
/// with a label (MBG-W3, whose file command fails for it).
#[test]
fn a_word_off_the_list_beside_a_run_counts_against_it() {
    let mut d: Vec<&str> = "legal winner thank year wave sausage worth useful legal winner thank \
                            year wave sausage worth useful legal will"
        .split(' ')
        .collect();
    assert!(verifies(&d));
    d[3] = "bitcoin";
    assert!(verifies(&d[4..16]));
    let one = d.join(" ");
    let mut bad = Vec::new();
    for lead in [&["sysw", "pack", "--out", "p.bin"][..], &[][..]] {
        for tail in [d.clone(), vec![one.as_str()]] {
            let mut args = lead.to_vec();
            args.extend(tail);
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(MBG_W4_WHAT)
                || err.contains(MBG_W3)
                || err.contains("winner")
                || err.contains("bitcoin")
            {
                bad.push(format!("me {args:?}: rc {:?}: {err}", o.status.code()));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The public 12-word vectors `abandon … about` and `legal … yellow`.
const LEGAL12: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

/// architect-me-residue-w3w4-1208 Q1 (b): two phrases typed together, as
/// separate words or in one token, get MBG-W10, which gives the remedy for
/// both readings; its file command, with each phrase on its own line, runs as
/// printed.
#[test]
fn phrases_side_by_side_get_their_own_refusal_whose_command_runs() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("x.bin");
    let out = out.to_str().unwrap();
    let both = format!("{MNEMONIC} {LEGAL12}");
    // Labels off the list, so no window crosses them. (With list-word labels,
    // `first: <a> second: <b>`, no window holds the labels, so it gets
    // MBG-W4: a label on the list cannot be told from a word added.)
    let labelled = format!("x: {MNEMONIC} y: {LEGAL12}");
    let words: Vec<&str> = both.split(' ').collect();
    assert!(!verifies(&words));
    let mut rows: Vec<Vec<&str>> = Vec::new();
    for lead in [
        &["sysw", "pack", "--out", out][..],
        &["sysw", "pack", "--allow-argv-secret", "--out", out][..],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out][..],
        &["bundle"][..],
        &[][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(&words);
        rows.push(args);
        for one in [both.as_str(), labelled.as_str()] {
            let mut args = lead.to_vec();
            args.push(one);
            rows.push(args);
        }
    }
    let mut bad = Vec::new();
    let mut printed = None;
    for args in &rows {
        let o = run(args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W10_WHAT)
            || !err.contains(MBG_W10)
            || err.contains(MBG_W3)
            || err.contains(MBG_W4_WHAT)
            || err.contains("proceeds")
            || VECTOR_NEEDLES.iter().any(|n| err.contains(n))
        {
            bad.push(format!(
                "me {:?}: rc {:?}: {}",
                &args[..args.len().min(5)],
                o.status.code(),
                err.lines().next().unwrap_or("")
            ));
        }
        printed = err
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("me sysw pack --in"))
            .map(String::from);
    }
    assert_eq!(rows.len(), 15);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(!std::path::Path::new(out).exists());
    // Run what it prints, each phrase alone on its own line.
    let line = printed.expect("the refusal prints the file command");
    std::fs::write(
        dir.path().join("records.txt"),
        format!("{MNEMONIC}\n{LEGAL12}\n"),
    )
    .unwrap();
    let mut it = line.split_whitespace();
    assert_eq!(it.next(), Some("me"));
    let o = Command::new(me())
        .args(it)
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{line}: {}", stderr_of(&o));
    assert!(dir.path().join("p.bin").exists());
}

/// architect-me-residue-w3w4-1208 Q2 (review I-2): the as-written refusal says
/// `--allow-argv-secret` proceeds only when it would. When a later token would
/// still be refused under it, that refusal is given at once.
#[test]
fn the_as_written_refusal_says_proceeds_only_when_the_override_proceeds() {
    let dir = tempfile::tempdir().unwrap();
    let marked = format!("{MNEMONIC}.");
    let mut bad = Vec::new();
    for (args, want, at) in [
        (
            vec!["sysw", "pack", MNEMONIC, "--in", MNEMONIC],
            MBG_W5,
            "argument 5 on ARGV",
        ),
        // The two are rows of one text, read whole (architect-me90-i1-1208 Q1).
        (
            vec!["sysw", "pack", MNEMONIC, &marked],
            MBG_W10_WHAT,
            "arguments 3 through 4 on ARGV",
        ),
        (
            vec!["seal", "--seal-secret", MS1, "--plaintext", MNEMONIC],
            MBG_W5,
            "argument 5 on ARGV",
        ),
    ] {
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(want)
            || !err.contains(at)
            || err.contains("proceeds")
        {
            bad.push(format!("me {args:?}: rc {:?}: {err}", o.status.code()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // Control: alone, the record gets "proceeds", and the override proceeds.
    let o = run(&[
        "sysw",
        "pack",
        "--no-passphrase",
        "--out",
        "p.bin",
        MNEMONIC,
    ]);
    let err = stderr_of(&o);
    assert!(
        is_guard_refusal(&o) && err.contains("argument 6 on ARGV"),
        "{err}"
    );
    assert!(
        err.contains("`me sysw pack --allow-argv-secret` proceeds"),
        "{err}"
    );
    let o = Command::new(me())
        .args([
            "sysw",
            "pack",
            "--allow-argv-secret",
            "--no-passphrase",
            "--out",
            "p.bin",
            MNEMONIC,
        ])
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", stderr_of(&o));
    assert!(dir.path().join("p.bin").exists());
}

/// architect-me-residue-w3w4-1208 Q3 (review M-1): a damaged phrase glued to
/// a leading `-` is refused by the per-token MBG-W4 arm alone (the cross-token
/// reading skips flags), so nothing is echoed.
#[test]
fn a_dash_prefixed_damaged_phrase_is_refused_by_its_own_token() {
    let z12 = ["abandon"; 12].join(" ");
    let mut bad = Vec::new();
    for form in [
        format!("--{z12}"),
        format!("-{z12}"),
        format!("--x,{}", ["abandon"; 12].join(",")),
    ] {
        for lead in [
            &[][..],
            &["sysw", "pack", "--out", "p.bin"][..],
            &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
        ] {
            let mut args = lead.to_vec();
            args.push(&form);
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(MBG_W4_WHAT)
                || !err.contains(MBG_W4)
                || err.contains("abandon")
            {
                bad.push(format!(
                    "me {lead:?} {form:.12}: rc {:?}: {err}",
                    o.status.code()
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-w3w4-1208 Q3 (review M-1): the override does not lift
/// an unquoted run, so the run is refused before a later token is read.
#[test]
fn the_override_does_not_lift_a_run_before_a_later_secret() {
    let mut bad = Vec::new();
    for lead in [
        &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
        &[
            "seal",
            "--allow-argv-secret",
            "--seal-secret",
            "--out",
            "p.uf2",
        ][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(MNEMONIC.split(' '));
        args.push(V1);
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains("arguments 6 through 17 on ARGV")
            || !err.contains(MBG_W3)
            || err.contains("an ms1 string")
            || err.contains("abandon")
        {
            bad.push(format!("me {lead:?}: rc {:?}: {err}", o.status.code()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-w3w4-1208 Q1: a phrase after a `:` is read with the
/// rest of its token. The public 24-word legal-winner vector with its last
/// word swapped so that its second half verifies, written `<first half>:
/// <second half>`, is a damaged phrase (MBG-W4), not a labelled record
/// (MBG-W3, whose file command fails for it).
#[test]
fn a_damaged_phrase_split_by_a_colon_is_refused_as_not_a_phrase() {
    let words: Vec<&str> = VECTORS_24[1].split(' ').collect();
    let list = bip39::Language::English.word_list();
    let d = list
        .iter()
        .find_map(|w| {
            let mut d = words.clone();
            d[23] = w;
            (!verifies(&d) && verifies(&d[12..])).then_some(d)
        })
        .expect("a substitution whose second half verifies");
    let form = format!("{}: {}", d[..12].join(" "), d[12..].join(" "));
    let mut bad = Vec::new();
    for lead in [&["sysw", "pack", "--out", "p.bin"][..], &["ndef"][..]] {
        let mut args = lead.to_vec();
        args.push(&form);
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W4_WHAT)
            || err.contains(MBG_W3)
            || err.contains("winner")
        {
            bad.push(format!("me {lead:?}: rc {:?}: {err}", o.status.code()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-indel-1208 Q1: a phrase keeps MBG-W3 when one window
/// holds every list word of the text; a label of words off the list, of any
/// length, before or after, leaves it MBG-W3.
#[test]
fn a_phrase_with_a_label_off_the_list_keeps_the_unplaced_remedy() {
    let mut bad = Vec::new();
    for form in [
        format!("my wallet: {MNEMONIC}"),
        format!("my bitcoin wallet: {LEGAL12}"),
        format!("my words={MNEMONIC}"),
        format!("{LEGAL12} (my wallet)"),
        format!("my cold storage backup words: {MNEMONIC}"),
    ] {
        let o = run(&["sysw", "pack", "--out", "p.bin", &form]);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W3)
            || err.contains(MBG_W4_WHAT)
            || err.contains("abandon")
            || err.contains("winner")
        {
            bad.push(format!("{form:.20}: rc {:?}: {err}", o.status.code()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// True when stderr repeats three words of `text` in a row.
fn echoes(err: &str, text: &str) -> bool {
    let w: Vec<&str> = text.split(' ').collect();
    w.windows(3).any(|t| err.contains(&t.join(" ")))
}

/// Valid synthetic phrases of 15, 18, 21 and 24 words (signet-only test
/// data: fixed entropy bytes, checksum by the bip39 crate), then the public
/// 24-word vectors.
fn long_phrases() -> Vec<String> {
    let mut v = Vec::new();
    for bytes in [20usize, 24, 28, 32] {
        for seed in 0..4usize {
            let ent: Vec<u8> = (0..bytes)
                .map(|i| (i * 37 + seed * 101 + 7) as u8)
                .collect();
            v.push(bip39::Mnemonic::from_entropy(&ent).unwrap().to_string());
        }
    }
    v.extend(VECTORS_24.iter().map(|s| s.to_string()));
    v
}

/// Copies of a valid phrase with one word left out, one `abandon` added or
/// one word typed twice, kept only where a shorter window of the copy
/// verifies and leaves at most two words outside it (the copies the
/// review's I-1 measured getting MBG-W3, whose file command fails rc 2).
fn left_out_or_added_with_a_verifying_window() -> Vec<String> {
    let mut v = Vec::new();
    let mut ps = long_phrases();
    ps.push(MNEMONIC.to_string());
    ps.push(LEGAL12.to_string());
    for p in &ps {
        let w: Vec<&str> = p.split(' ').collect();
        let l = w.len();
        let mut copies: Vec<Vec<&str>> = Vec::new();
        if l > 12 {
            copies.extend((0..l).map(|i| [&w[..i], &w[i + 1..]].concat()));
        }
        copies.extend((0..=l).map(|i| [&w[..i], &["abandon"][..], &w[i..]].concat()));
        copies.extend((0..l).map(|i| [&w[..=i], &w[i..]].concat()));
        for d in copies {
            let k = d.len();
            let window = [12usize, 15, 18, 21, 24]
                .iter()
                .filter(|&&n| n < k && n + 2 >= k)
                .any(|&n| (0..=k - n).any(|i| verifies(&d[i..i + n])));
            if window && !verifies(&d) {
                v.push(d.join(" "));
            }
        }
    }
    v.sort();
    v.dedup();
    v
}

/// architect-me-residue-indel-1208 Q1: a phrase with a word left out or
/// added gets MBG-W4 though a window of it verifies, in one token, unquoted
/// and on bare `me`: MBG-W3's file command fails for it (rc 2).
#[test]
fn a_phrase_with_a_word_left_out_or_added_is_refused_as_not_a_phrase() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let out = out.to_str().unwrap();
    let copies = left_out_or_added_with_a_verifying_window();
    let mut rows = 0usize;
    let mut bad = Vec::new();
    for d in &copies {
        for lead in [&["sysw", "pack", "--out", out][..], &[][..]] {
            for unquoted in [false, true] {
                let mut args = lead.to_vec();
                if unquoted {
                    args.extend(d.split(' '));
                } else {
                    args.push(d);
                }
                let o = run(&args);
                rows += 1;
                let err = stderr_of(&o);
                if !is_guard_refusal(&o)
                    || !err.contains(MBG_W4_WHAT)
                    || !err.contains(MBG_W4)
                    || err.contains(MBG_W3)
                    || err.contains(MBG_W10_WHAT)
                    || echoes(&err, d)
                {
                    bad.push(format!(
                        "me {lead:?} unquoted={unquoted} ({} words): rc {:?}: {}",
                        d.split(' ').count(),
                        o.status.code(),
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert_eq!(copies.len(), COPIES_LEFT_OUT_OR_ADDED);
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// How many copies `left_out_or_added_with_a_verifying_window` yields.
const COPIES_LEFT_OUT_OR_ADDED: usize = 133;

/// architect-me-residue-indel-1208 Q1: a label holding a BIP-39 word cannot
/// be told from a word added, so the phrase gets MBG-W4, in one token and
/// unquoted.
#[test]
fn a_phrase_with_a_label_on_the_list_is_refused_as_not_a_phrase() {
    let mut bad = Vec::new();
    for form in [
        format!("seed: {MNEMONIC}"),
        format!("phrase {LEGAL12}"),
        format!("my seed: {MNEMONIC}"),
        format!("{LEGAL12} old"),
        format!("secret words: {MNEMONIC}"),
    ] {
        for unquoted in [false, true] {
            let mut args = vec!["sysw", "pack", "--out", "p.bin"];
            if unquoted {
                args.extend(form.split(' '));
            } else {
                args.push(&form);
            }
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o)
                || !err.contains(MBG_W4_WHAT)
                || err.contains(MBG_W3)
                || VECTOR_NEEDLES.iter().any(|n| err.contains(n))
            {
                bad.push(format!(
                    "{form:.20} unquoted={unquoted}: rc {:?}",
                    o.status.code()
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-indel-1208 Q1: the text judged is the whole run, not
/// the stretch nearest a phrase. The public 18-word `gravity` vector with
/// `female` or `system` typed as two pieces, and two phrases with `abandon`
/// added after them, get MBG-W4: no file of what was typed packs.
#[test]
fn a_run_judged_whole_is_refused_as_not_a_phrase() {
    let g = "gravity machine north sort system female filter attitude volume fold club \
             stay feature office ecology stable narrow fog";
    assert!(verifies(&g.split(' ').collect::<Vec<_>>()));
    let two = format!("{MNEMONIC} {LEGAL12} abandon");
    let mut bad = Vec::new();
    for text in [
        g.replace("female", "fem ale"),
        g.replace("system", "sys tem"),
        two,
    ] {
        let mut args = vec!["sysw", "pack", "--out", "p.bin"];
        args.extend(text.split(' '));
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W4_WHAT)
            || err.contains(MBG_W3)
            || err.contains(MBG_W10_WHAT)
            || echoes(&err, &text)
        {
            bad.push(format!(
                "{text:.20}: rc {:?}: {}",
                o.status.code(),
                err.lines().next().unwrap_or("")
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-indel-1208 Q2: MBG-W10 names every argument of the
/// text judged that holds a BIP-39 word.
#[test]
fn two_phrases_are_named_from_first_to_last_argument() {
    let mut bad = Vec::new();
    let mut quoted = vec!["sysw", "pack", "--out", "p.bin", MNEMONIC];
    quoted.extend(LEGAL12.split(' '));
    let mut colon = vec!["sysw", "pack", "--out", "p.bin"];
    colon.extend(MNEMONIC.split(' '));
    colon.push(":");
    colon.extend(LEGAL12.split(' '));
    for (args, subject) in [
        (quoted, "arguments 5 through 17 on ARGV"),
        (colon, "arguments 5 through 29 on ARGV"),
    ] {
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o) || !err.contains(MBG_W10_WHAT) || !err.contains(subject) {
            bad.push(format!(
                "want {subject}: {}",
                err.lines().next().unwrap_or("")
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// architect-me-residue-indel-1208 Q1: a flag's value written as its own
/// token is not read as words of the phrase when a run of it is off the
/// list (`--out /home/seed/card.bin`), so a phrase after it keeps MBG-W3.
#[test]
fn an_option_value_beside_a_phrase_is_not_read_as_its_words() {
    let mut bad = Vec::new();
    for path in ["/home/seed/card.bin", "work/test/vault.bin"] {
        let mut args = vec!["sysw", "pack", "--out", path];
        args.extend(MNEMONIC.split(' '));
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o) || !err.contains(MBG_W3) || err.contains(MBG_W4_WHAT) {
            bad.push(format!("{path}: {}", err.lines().next().unwrap_or("")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// MBG-W11's first line, after the position(s) (architect-me-residue-24word-1208 Q1).
const MBG_W11_WHAT: &str = "SECRET key material -- 24 BIP-39 words that read two ways, and both \
                            verify: as one 24-word phrase, and as two 12-word phrases, one after \
                            the other.";

/// MBG-W11's file for each reading.
const MBG_W11: &str = "If it is one 24-word phrase, write the 24 words alone on one line of a \
                       file; if it is two 12-word phrases, write the first 12 alone on one line \
                       and the last 12 alone on the next.";

/// Synthetic signet-only phrases from fixed entropy (checksums by the bip39
/// crate), `bytes` long, in a fixed order.
fn synthetic(bytes: usize) -> impl Iterator<Item = String> {
    (0u32..4096).map(move |k| {
        let ent: Vec<u8> = (0..bytes as u32)
            .map(|i| (i * 29 + k * 131 + (k >> 8) * 17) as u8)
            .collect();
        bip39::Mnemonic::from_entropy(&ent).unwrap().to_string()
    })
}

/// `MNEMONIC` and the first synthetic 12-word phrase after which the 24
/// words verify as one phrase too (about 1 in 256 pairs).
fn twelve_and_twelve_that_verify_as_24() -> (String, String) {
    let b = synthetic(16)
        .find(|b| verifies(&format!("{MNEMONIC} {b}").split(' ').collect::<Vec<_>>()))
        .expect("a 12-word phrase that completes a 24-word one");
    (MNEMONIC.to_string(), b)
}

/// The first synthetic 24-word phrase of which only the first 12 words
/// (`first`) or only the last 12 (`!first`) verify as a phrase.
fn twenty_four_with_one_half_verifying(first: bool) -> String {
    synthetic(32)
        .find(|p| {
            let w: Vec<&str> = p.split(' ').collect();
            verifies(&w[..12]) == first && verifies(&w[12..]) != first
        })
        .expect("a 24-word phrase with one half verifying")
}

/// architect-me-residue-24word-1208 Q1 (review I-3): 24 words that verify as
/// one phrase and whose halves verify as two 12-word phrases get MBG-W11,
/// which gives the file for each reading, in every arm that reads a phrase
/// (one token, the unquoted run, across tokens) and with or without the
/// override; MBG-W3 alone would tell a holder of two phrases to write one.
#[test]
fn a_24_word_text_that_is_also_two_12_word_phrases_gets_both_readings() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("x.bin");
    let out = out.to_str().unwrap();
    let (a, b) = twelve_and_twelve_that_verify_as_24();
    let both = format!("{a} {b}");
    let words: Vec<&str> = both.split(' ').collect();
    assert!(verifies(&words) && verifies(&words[..12]) && verifies(&words[12..]));
    let quoted = format!("\"{both}\"");
    let labelled = format!("my wallet: {both}");
    let two_lines = format!("{a}\n{b}");
    let commas: Vec<String> = words.iter().map(|w| format!("{w},")).collect();
    let mut rows: Vec<Vec<&str>> = Vec::new();
    for lead in [
        &["sysw", "pack", "--out", out][..],
        &["sysw", "pack", "--allow-argv-secret", "--out", out][..],
        &["seal", "--allow-argv-secret", "--seal-secret", "--out", out][..],
        &["bundle"][..],
        &[][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(&words);
        rows.push(args);
        for one in [quoted.as_str(), labelled.as_str(), two_lines.as_str()] {
            let mut args = lead.to_vec();
            args.push(one);
            rows.push(args);
        }
        let mut args = lead.to_vec();
        args.extend(commas.iter().map(String::as_str));
        rows.push(args);
    }
    let mut bad = Vec::new();
    for args in &rows {
        let o = run(args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W11_WHAT)
            || !err.contains(MBG_W11)
            || !err.contains(if args.first() == Some(&"seal") {
                "    me seal --seal-secret --in records.txt --out sealed.uf2\n"
            } else {
                "    me sysw pack --in records.txt --out p.bin\n"
            })
            || err.contains(MBG_W3)
            || err.contains(MBG_W10_WHAT)
            || err.contains(MBG_W4_WHAT)
            || err.contains("proceeds")
            || echoes(&err, &both)
            || !o.stdout.is_empty()
        {
            bad.push(format!(
                "me {:?}: rc {:?}: {}",
                &args[..args.len().min(5)],
                o.status.code(),
                err.lines().next().unwrap_or("")
            ));
        }
    }
    assert_eq!(rows.len(), 25);
    assert!(
        bad.is_empty(),
        "{} of 25 rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(!std::path::Path::new(out).exists());
}

/// architect-me-residue-24word-1208 Q1: MBG-W11's one command runs as printed
/// for both readings, and they pack different records: the 24 words on one
/// line are one record, the halves on two lines are two.
#[test]
fn both_readings_of_a_24_word_text_pack_as_the_refusal_prints() {
    let (a, b) = twelve_and_twelve_that_verify_as_24();
    let mut args = vec!["sysw", "pack", "--out", "p.bin"];
    args.extend(a.split(' '));
    args.extend(b.split(' '));
    let o = run(&args);
    let err = stderr_of(&o);
    assert!(is_guard_refusal(&o) && err.contains(MBG_W11), "{err}");
    let line = err
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("me sysw pack --in"))
        .expect("MBG-W11 prints the file command")
        .to_string();
    for (file, records) in [
        (format!("{a} {b}\n"), "(record 0 (BIP-39 mnemonic))"),
        (
            format!("{a}\n{b}\n"),
            "(record 0 (BIP-39 mnemonic), record 1 (BIP-39 mnemonic))",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("records.txt"), file).unwrap();
        let mut it = line.split_whitespace();
        assert_eq!(it.next(), Some("me"));
        let o = Command::new(me())
            .args(it)
            .current_dir(dir.path())
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let err = stderr_of(&o);
        assert_eq!(o.status.code(), Some(0), "{line}: {err}");
        assert!(dir.path().join("p.bin").exists());
        assert!(err.contains(records), "want {records}: {err}");
    }
}

/// architect-me-residue-24word-1208 Q1, controls: a 24-word phrase of which
/// only one half verifies, or neither (the public vectors), keeps MBG-W3; two
/// 12-word phrases whose 24 words do not verify keep MBG-W10.
#[test]
fn a_24_word_phrase_without_two_verifying_halves_keeps_its_refusal() {
    let mut texts: Vec<(String, &str)> = vec![
        (twenty_four_with_one_half_verifying(true), MBG_W3),
        (twenty_four_with_one_half_verifying(false), MBG_W3),
        (format!("{MNEMONIC} {LEGAL12}"), MBG_W10_WHAT),
    ];
    texts.extend(VECTORS_24.iter().map(|v| (v.to_string(), MBG_W3)));
    let mut bad = Vec::new();
    for (text, want) in &texts {
        let quoted = format!("\"{text}\"");
        let mut run_args = vec!["sysw", "pack", "--out", "p.bin"];
        run_args.extend(text.split(' '));
        for args in [run_args, vec!["sysw", "pack", "--out", "p.bin", &quoted]] {
            let o = run(&args);
            let err = stderr_of(&o);
            if !is_guard_refusal(&o) || !err.contains(want) || err.contains(MBG_W11_WHAT) {
                bad.push(format!("want {want}: {}", err.lines().next().unwrap_or("")));
            }
        }
    }
    assert_eq!(texts.len(), 7);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A verifying 15-, 18- or 21-word phrase (all-zero entropy, public) is read
/// as a phrase in both shapes that reach the cover: as separate words and with
/// a mark on every word (written as one token it is a record `pack` places). The 12- and 24-word lengths are pinned elsewhere; a window
/// size left out of `argv_phrase_cover` would give such a phrase MBG-W4, "not
/// a phrase", which tells the holder to check a checksum that verifies.
#[test]
fn a_verifying_15_18_or_21_word_phrase_gets_the_unplaced_remedy_in_every_shape() {
    let mut bad = Vec::new();
    let mut rows = 0;
    for (filler, last) in [(14, "address"), (17, "agent"), (20, "admit")] {
        let phrase = format!("{}{last}", "abandon ".repeat(filler));
        let marked: Vec<String> = phrase.split(' ').map(|w| format!("{w},")).collect();
        let mut shapes: Vec<Vec<&str>> = vec![
            phrase.split(' ').collect(),
            marked.iter().map(String::as_str).collect(),
        ];
        for shape in shapes.drain(..) {
            for lead in [
                &["sysw", "pack", "--out", "p.bin"][..],
                &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
                &["bundle"][..],
            ] {
                let mut args = lead.to_vec();
                args.extend(&shape);
                let o = run(&args);
                let err = stderr_of(&o);
                rows += 1;
                if !is_guard_refusal(&o)
                    || !err.contains(MBG_W3)
                    || err.contains(MBG_W4_WHAT)
                    || err.contains(MBG_W10_WHAT)
                    || err.contains(MBG_W6_WHAT)
                {
                    bad.push(format!(
                        "{last} {lead:?}: {}",
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert_eq!(rows, 18);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A phrase cut to four letters in ONE token is one argument: the refusal says
/// "argument N ... is", not "arguments N through N ... are".
#[test]
fn a_one_token_stretch_is_named_as_one_argument() {
    let four = "aban aban aban aban aban aban aban aban aban aban aban abou";
    let mut bad = Vec::new();
    for (args, subject) in [
        (
            vec![four],
            "argument 1 on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET",
        ),
        (
            vec!["bundle", four],
            "argument 2 on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET",
        ),
    ] {
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(subject)
            || !err.contains(MBG_W6_WHAT)
            || err.contains(" through ")
        {
            bad.push(format!("{args:?}: {}", err.lines().next().unwrap_or("")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Under the override a token ends a stretch only when `pack` would place it
/// as written. A phrase typed with two spaces is not placed (SPEC §5.3.3), so
/// it does not end the run before it: twelve loose words beside it are two
/// phrases, MBG-W10, and the first line names them both.
#[test]
fn a_phrase_the_override_does_not_place_does_not_end_a_stretch() {
    let spaced = MNEMONIC.replacen(' ', "  ", 1);
    let mut bad = Vec::new();
    for lead in [
        &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
        &[
            "seal",
            "--allow-argv-secret",
            "--seal-secret",
            "--out",
            "p.bin",
        ][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(MNEMONIC.split(' '));
        args.push(&spaced);
        let o = run(&args);
        let err = stderr_of(&o);
        let first = lead.len() + 1;
        let subject = format!("arguments {first} through {} on ARGV", first + 12);
        if !is_guard_refusal(&o) || !err.contains(MBG_W10_WHAT) || !err.contains(&subject) {
            bad.push(format!("{lead:?}: {}", err.lines().next().unwrap_or("")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Two phrases side by side whose words each carry a mark are no twelve
/// consecutive list words and no one token: only the cross-token arm reads
/// them, and it gives MBG-W10 (review me90 s2, the survivor of the builder's
/// plant on that arm's `Several` result).
#[test]
fn two_marked_phrases_across_tokens_get_the_side_by_side_refusal() {
    let mut bad = Vec::new();
    let marked: Vec<String> = format!("{MNEMONIC} {LEGAL12}")
        .split(' ')
        .map(|w| format!("{w},"))
        .collect();
    let mut rows = 0;
    for lead in [
        &["sysw", "pack", "--out", "p.bin"][..],
        &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
        &[
            "seal",
            "--allow-argv-secret",
            "--seal-secret",
            "--out",
            "p.bin",
        ][..],
        &["bundle"][..],
        &[][..],
    ] {
        let mut args = lead.to_vec();
        args.extend(marked.iter().map(String::as_str));
        let o = run(&args);
        let err = stderr_of(&o);
        rows += 1;
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W10_WHAT)
            || !err.contains(MBG_W10)
            || err.contains(MBG_W3)
            || err.contains(MBG_W4_WHAT)
            || err.contains("abandon")
        {
            bad.push(format!("{lead:?}: {}", err.lines().next().unwrap_or("")));
        }
    }
    assert_eq!(rows, 5);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// review-build-me90-s1 I-1 (architect-me90-i1-1208 Q1): a phrase typed as
/// quoted rows is judged whole, with the rows beside it, and every row is
/// named. Rows that are each a phrase as written, in lowercase, are records
/// (MBG-W1; the override packs them, me-sysw-24-word-two-readings-notice).
#[test]
fn a_phrase_typed_as_quoted_rows_is_judged_with_the_rows_beside_it() {
    let mut texts: Vec<(String, &str)> = vec![
        (twenty_four_with_one_half_verifying(true), MBG_W3),
        (twenty_four_with_one_half_verifying(false), MBG_W3),
        (format!("{MNEMONIC} {LEGAL12}"), MBG_W10_WHAT),
    ];
    texts.extend(VECTORS_24.iter().map(|v| (v.to_string(), MBG_W3)));
    let mut bad = Vec::new();
    for (text, want) in &texts {
        let w: Vec<&str> = text.split(' ').collect();
        for case in [str::to_string, str::to_uppercase] {
            let (a, b) = (case(&w[..12].join(" ")), case(&w[12..].join(" ")));
            let records = a == w[..12].join(" ") && verifies(&w[..12]) && verifies(&w[12..]);
            let want = if records {
                "Use a private channel"
            } else {
                want
            };
            for (args, subject) in [
                (
                    vec!["sysw", "pack", "--out", "p.bin", &a, &b],
                    if records {
                        "argument 5 on ARGV"
                    } else {
                        "arguments 5 through 6 on ARGV"
                    },
                ),
                (
                    vec!["ndef", &a, &b],
                    if records {
                        "argument 2 on ARGV"
                    } else {
                        "arguments 2 through 3 on ARGV"
                    },
                ),
                (
                    vec![&a[..], &b],
                    if records {
                        "argument 1 on ARGV"
                    } else {
                        "arguments 1 through 2 on ARGV"
                    },
                ),
            ] {
                let o = run(&args);
                let err = stderr_of(&o);
                if !is_guard_refusal(&o) || !err.contains(want) || !err.contains(subject) {
                    bad.push(format!(
                        "want {want} {subject}: {}",
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// `run`, in a directory of its own: a command the guard should refuse may
/// pack when it does not, and must not write into the source tree.
fn run_in_a_tempdir(args: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    Command::new(me())
        .args(args)
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
}

/// Writes `words` alone on a line of `records.txt` and runs `me sysw pack` as
/// MBG-W3 prints it; returns its exit code and stderr.
fn pack_as_printed(words: &str) -> (Option<i32>, String) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("records.txt"), format!("{words}\n")).unwrap();
    let o = Command::new(me())
        .args(["sysw", "pack", "--in", "records.txt", "--out", "p.bin"])
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    (o.status.code(), stderr_of(&o))
}

/// Architect-me90-i1-1208 Q1, every split point: a 12- to 24-word phrase cut
/// into two quoted rows anywhere, in lowercase or uppercase, gets MBG-W3
/// naming both rows, and the phrase written on one line packs as it prints.
/// Only the cut at 12 of a 24-word phrase whose halves both verify, in
/// lowercase, is two records.
#[test]
fn every_split_of_a_phrase_into_two_rows_names_both_rows() {
    let mut phrases: Vec<String> = VECTORS_24.iter().map(|v| v.to_string()).collect();
    for bytes in [16, 20, 24, 28] {
        phrases.push(synthetic(bytes).next().unwrap());
    }
    phrases.push(twenty_four_with_one_half_verifying(true));
    let mut bad = Vec::new();
    let mut rows = 0;
    for p in &phrases {
        let w: Vec<&str> = p.split(' ').collect();
        let (code, err) = pack_as_printed(p);
        assert!(
            code == Some(0) && err.contains("(record 0 (BIP-39 mnemonic))"),
            "{err}"
        );
        for k in 1..w.len() {
            for case in [str::to_string, str::to_uppercase] {
                let (a, b) = (case(&w[..k].join(" ")), case(&w[k..].join(" ")));
                if a == w[..k].join(" ") && verifies(&w[..k]) && verifies(&w[k..]) {
                    continue;
                }
                rows += 1;
                let o = run(&["sysw", "pack", "--out", "p.bin", &a, &b]);
                let err = stderr_of(&o);
                if !is_guard_refusal(&o)
                    || !err.contains(MBG_W3)
                    || !err.contains("arguments 5 through 6 on ARGV")
                {
                    bad.push(format!(
                        "{} words cut at {k}: {}",
                        w.len(),
                        err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert!(rows >= 300, "{rows}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Architect-me90-i1-1208 Q1, controls: rows are read together only when they
/// are not all phrases as written. Two phrases as written stay two records
/// under the override; so does a phrase beside `--out`'s value; a record of
/// another class ends the rows and is none; and a phrase as written beside
/// one that is not is two phrases (MBG-W10), whichever case each row is in.
#[test]
fn phrases_as_written_beside_others_stay_records() {
    let ov = ["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"];
    let up = LEGAL12.to_uppercase();
    let mut bad = Vec::new();
    for (args, want_code, want) in [
        (
            [&ov[..], &[MNEMONIC, LEGAL12][..]].concat(),
            0,
            "record 1 (BIP-39 mnemonic)",
        ),
        (
            vec![
                "sysw",
                "pack",
                "--allow-argv-secret",
                "--out",
                "seed",
                MNEMONIC,
            ],
            0,
            "record 0 (BIP-39 mnemonic)",
        ),
        (
            [&ov[..], &[MNEMONIC, PASS, up.as_str()][..]].concat(),
            8,
            "argument 8 on ARGV",
        ),
        (
            [&ov[..], &[MNEMONIC, up.as_str()][..]].concat(),
            8,
            MBG_W10_WHAT,
        ),
        (
            vec!["sysw", "pack", "--out", "p.bin", up.as_str(), MNEMONIC],
            8,
            MBG_W10_WHAT,
        ),
        // `pass` is a list word, and a `pass:` record is no row.
        (
            vec!["sysw", "pack", "--out", "p.bin", up.as_str(), PASS],
            8,
            "argument 5 on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material. It",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let o = Command::new(me())
            .args(&args)
            .current_dir(dir.path())
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let err = stderr_of(&o);
        if o.status.code() != Some(want_code) || !err.contains(want) {
            bad.push(format!(
                "{args:?}: want {want_code} {want}: {}",
                err.lines().next().unwrap_or("")
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Architect-me90-i1-1208 Q1: a row ends nowhere but where `argv_segments`
/// ends a segment, so a 15-word phrase typed as 12 lowercase words that verify
/// and 3 more is judged whole, never as a record and three loose words: MBG-W3
/// naming both rows, and the 15 words on one line pack.
#[test]
fn a_verifying_row_and_the_rest_of_its_phrase_are_one_phrase() {
    let p = synthetic(20)
        .find(|p| {
            let w: Vec<&str> = p.split(' ').collect();
            verifies(&w[..12])
        })
        .expect("a 15-word phrase whose first 12 words verify");
    let w: Vec<&str> = p.split(' ').collect();
    let (a, b) = (w[..12].join(" "), w[12..].join(" "));
    for args in [
        vec!["sysw", "pack", "--out", "p.bin", &a, &b],
        vec![
            "sysw",
            "pack",
            "--allow-argv-secret",
            "--out",
            "p.bin",
            &a,
            &b,
        ],
    ] {
        let o = run_in_a_tempdir(&args);
        let err = stderr_of(&o);
        let first = args.len() - 1;
        let subject = format!("arguments {first} through {} on ARGV", first + 1);
        assert!(
            is_guard_refusal(&o) && err.contains(MBG_W3) && err.contains(&subject),
            "{err}"
        );
    }
    let (code, err) = pack_as_printed(&p);
    assert!(
        code == Some(0) && err.contains("(record 0 (BIP-39 mnemonic))"),
        "{err}"
    );
}

/// A word of each BIP-39 list other than English, as the list holds it (NFKD)
/// and, where that differs, as typed precomposed (NFC), with the separator
/// the holder types between words.
const FOREIGN_WORDS: [(&str, &str); 13] = [
    ("ábaco", " "),        // NFC Spanish, with an ASCII fragment resembling English
    ("a\u{301}baco", " "), // spanish
    ("acci\u{f3}n", " "),  // spanish, NFC
    ("abaisser", " "),     // french
    ("abaco", " "),        // italian
    ("abdikace", " "),     // czech
    ("abacate", " "),      // portuguese
    ("\u{3042}\u{3044}\u{305f}\u{3099}", "\u{3000}"), // japanese
    ("\u{3042}\u{3044}\u{3060}", "\u{3000}"), // japanese, NFC
    ("\u{1100}\u{1161}\u{1100}\u{1167}\u{11a8}", " "), // korean
    ("\u{ac00}\u{aca9}", " "), // korean, NFC
    ("\u{7684}", " "),     // chinese
    ("\u{7684}", "\u{3000}"), // chinese
];

/// review-build-me90-s1 SM-1 (architect-me90-i1-1208 Q2): twelve words of a
/// BIP-39 list other than English are refused (MBG-W12, exit 8) quoted or
/// not, in capitals, with marks, as rows, in a flag's value and under the
/// override, on every surface, and no word is echoed.
#[test]
fn a_phrase_in_another_bip39_list_is_refused() {
    let mut bad = Vec::new();
    let mut rows = 0;
    let mut phrases: Vec<String> = FOREIGN_WORDS
        .iter()
        .map(|(w, sep)| [*w; 12].join(sep))
        .collect();
    for lang in bip39::Language::ALL {
        if *lang != bip39::Language::English {
            phrases.push(
                bip39::Mnemonic::from_entropy_in(*lang, &[7u8; 16])
                    .unwrap()
                    .to_string(),
            );
        }
    }
    for p in &phrases {
        let w: Vec<&str> = p.split([' ', '\u{3000}']).collect();
        let (upper, commas) = (p.to_uppercase(), w.join(", "));
        let (a, b) = (w[..6].join(" "), w[6..].join(" "));
        let inval = format!("--in={p}");
        for lead in [
            &[][..],
            &["ndef"][..],
            &["bundle"][..],
            &["sysw", "pack", "--out", "p.bin"][..],
            &["sysw", "pack", "--allow-argv-secret", "--out", "p.bin"][..],
            &[
                "seal",
                "--allow-argv-secret",
                "--seal-secret",
                "--out",
                "p.uf2",
            ][..],
        ] {
            for tail in [
                vec![&p[..]],
                w.clone(),
                vec![&upper[..]],
                vec![&commas[..]],
                vec![&a[..], &b[..]],
                vec![&inval[..]],
            ] {
                let mut args = lead.to_vec();
                args.extend(tail);
                let o = run_in_a_tempdir(&args);
                let err = stderr_of(&o);
                rows += 1;
                if !is_guard_refusal(&o)
                    || !err
                        .contains("twelve or more words of a BIP-39 word list other than English")
                    || !err.contains("`--allow-argv-secret` does not lift this refusal")
                    || err.contains(w[1])
                {
                    bad.push(format!("{args:?}: {}", err.lines().next().unwrap_or("")));
                }
            }
        }
    }
    assert_eq!(rows, phrases.len() * 36);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Architect-me90-i1-1208 Q2, controls: eleven words of another list are no
/// phrase, and `sysw pack` places only an English phrase, so one in another
/// list is refused from a file too (MBG-W12 says no channel takes it).
#[test]
fn eleven_words_of_another_list_pass_and_a_file_does_not_place_one() {
    let eleven = ["abaisser"; 11].join(" ");
    let o = run(&["bundle", &eleven]);
    assert!(!is_guard_refusal(&o), "{}", stderr_of(&o));
    for lang in bip39::Language::ALL {
        if *lang == bip39::Language::English {
            continue;
        }
        let p = bip39::Mnemonic::from_entropy_in(*lang, &[7u8; 16])
            .unwrap()
            .to_string();
        let (code, err) = pack_as_printed(&p);
        assert!(
            code != Some(0) && !err.contains("BIP-39 mnemonic)"),
            "{lang:?}: {err}"
        );
    }
}

/// A flag's `=` value that names a list word is no row: the override still
/// lifts a phrase beside `--out=bundle.bin` (rereview-me90-i1 I-1).
#[test]
fn an_equals_flag_value_with_a_list_word_does_not_defeat_the_override() {
    for out in ["--out=bundle.bin", "--out=legal.bin"] {
        let o = run_in_a_tempdir(&["sysw", "pack", "--allow-argv-secret", out, MNEMONIC]);
        assert!(!is_guard_refusal(&o), "{out}: {}", stderr_of(&o));
    }
}

#[test]
fn b48_grouped_card_keeps_purge_warning() {
    let groups: Vec<_> = MS1
        .as_bytes()
        .chunks(5)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    let o = run(&groups);
    assert!(is_guard_refusal(&o), "{:?}", o.status);
    assert!(!stderr_of(&o).contains(groups[0]));
}

#[test]
fn b48_ambiguous_pair_needs_explicit_lines() {
    let (a, b) = twelve_and_twelve_that_verify_as_24();
    let o = run_in_a_tempdir(&[
        "sysw",
        "pack",
        "--allow-argv-secret",
        "--out",
        "p.bin",
        &a,
        &b,
    ]);
    assert!(
        is_guard_refusal(&o) && stderr_of(&o).contains(MBG_W11_WHAT),
        "{:?}",
        o.status
    );
}

#[test]
fn b48_private_remedy_matches_verb() {
    for verb in ["seal", "bundle", "ndef"] {
        let o = run(&[verb, MNEMONIC]);
        let err = stderr_of(&o);
        assert!(is_guard_refusal(&o));
        if verb == "seal" {
            assert!(err.contains("me seal --seal-secret --in records.txt --out sealed.uf2"));
            assert!(!err.contains("me sysw pack --in"));
        } else {
            assert!(!err.contains("proceeds"));
        }
    }
}

/// The command a refusal prints takes the very record it refused: run as
/// printed, for every class the guard names, on each verb that declares the
/// override. So is the override it says proceeds.
#[test]
fn the_printed_private_command_and_override_run_for_every_class() {
    const PREIMAGE: &str =
        "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";
    let mut bad = Vec::new();
    for lead in [&["seal"][..], &["sysw", "pack"][..]] {
        for rec in [MNEMONIC, MS1, PASS, TX, MT1, PREIMAGE] {
            let mut args = lead.to_vec();
            args.push(rec);
            let o = run_in_a_tempdir(&args);
            let err = stderr_of(&o);
            assert!(is_guard_refusal(&o), "{lead:?}: {err}");
            let printed = err
                .lines()
                .map(str::trim)
                .find_map(|l| {
                    l.strip_prefix("me ")
                        .filter(|l| l.contains("--in records.txt"))
                })
                .unwrap_or_else(|| panic!("{lead:?}: no command: {err}"));
            let over = err
                .split("test system, `me ")
                .nth(1)
                .and_then(|t| t.split('`').next())
                .unwrap_or_else(|| panic!("{lead:?}: no override: {err}"));
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("records.txt"), whole(rec).join("\n")).unwrap();
            let mut with: Vec<&str> = over.split(' ').collect();
            with.extend(["--out", "over.bin"]);
            with.extend(whole(rec));
            for argv in [printed.split(' ').collect::<Vec<_>>(), with] {
                let o = Command::new(me())
                    .args(&argv)
                    .current_dir(dir.path())
                    .stdin(std::process::Stdio::null())
                    .output()
                    .unwrap();
                if !o.status.success() {
                    bad.push(format!("{lead:?} {:.12}: {:?}", rec, o.status.code()));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A phrase whose checksum verifies, beside one more list word, is refused as
/// before (MBG-W4, the indel ruling), and the text no longer says only that it
/// is damaged (me-argv-rows-beside-a-label-get-w4).
#[test]
fn me_argv_rows_beside_a_label_get_w4() {
    let words: Vec<&str> = MNEMONIC.split(' ').collect();
    let mut bad = Vec::new();
    for (lead, tail) in [
        (&["sysw", "pack"][..], &["text:my cold wallet"][..]),
        (&["sysw", "pack", "pass:x"][..], &[][..]),
        (&["sysw", "pack", "--in", "card"][..], &[][..]),
    ] {
        let mut args = lead.to_vec();
        args.extend(&words);
        args.extend(tail);
        let o = run(&args);
        let err = stderr_of(&o);
        if !is_guard_refusal(&o)
            || !err.contains(MBG_W4_WHAT)
            || !err.contains(
                "(a copy of one that is damaged or mistyped, or has an extra word beside it)",
            )
            || err.contains("abandon")
        {
            bad.push(format!("{}: {:?}", lead.join(" "), o.status.code()));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Q1 (review H68): a file name in the shape of an ms1 string is refused, and
/// the refusal says what works for a file: its full path. Run as printed.
#[test]
fn an_ms1_shaped_file_name_is_told_the_path_that_works() {
    const HINT: &str = "If it is the name of a file, give the file's full path, with its folder \
                        in front: /home/me/cards/NAME.";
    // 48 letters and digits, no checksum: a file name, or a damaged copy.
    let name = format!("ms1{}", "backup0fmywa11et".repeat(3));
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("ms1cards");
    std::fs::create_dir(&folder).unwrap();
    let full = folder.join(&name);
    std::fs::write(&full, "text:68656c6c6f\n").unwrap();
    let full = full.to_str().unwrap();
    for args in [
        vec!["sysw", "pack", "--in", &name],
        vec!["sysw", "show", &name],
        vec!["bundle", "--in", &name],
    ] {
        let o = run_in(&folder, &args);
        assert!(is_guard_refusal(&o), "{args:?}: {}", stderr_of(&o));
        assert!(stderr_of(&o).contains(HINT), "{args:?}: {}", stderr_of(&o));
    }
    let joined = format!("--in={name}");
    let o = run_in(&folder, &["sysw", "pack", &joined]);
    assert!(stderr_of(&o).contains(HINT), "{}", stderr_of(&o));

    // The printed form, in a folder whose own name starts with ms1.
    let bin = folder.join("p.bin");
    let bin = bin.to_str().unwrap();
    let joined = format!("--in={full}");
    for input in [&["--in", full][..], &[joined.as_str()][..]] {
        let mut args = vec!["sysw", "pack", "--no-passphrase", "--out", bin];
        args.extend(input);
        let o = run_in(&folder, &args);
        assert_eq!(o.status.code(), Some(0), "{}", stderr_of(&o));
    }
    std::fs::copy(bin, full).unwrap();
    let o = run_in(&folder, &["sysw", "show", full]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr_of(&o));

    // Not said where it would be wrong: a string whose checksum verifies is no
    // file name, and a name with a space before ms1 is refused with its folder.
    let spaced = format!("my {name}");
    for value in [MS1_SHAPED[0].1, spaced.as_str()] {
        let o = run_in(&folder, &["sysw", "pack", "--in", value]);
        assert!(is_guard_refusal(&o), "{}", stderr_of(&o));
        assert!(
            !stderr_of(&o).contains("name of a file"),
            "{}",
            stderr_of(&o)
        );
    }
}

fn run_in(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(me())
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
}
