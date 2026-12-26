//! What `me` says where a person could be misled: a payload that is too long, a
//! record given twice, a set with a string too few or too many, a manifest in a
//! file others can read, a preview that stops midway, and the sentences around
//! them. Test data: this crate's published fixtures.

use assert_cmd::Command;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// A policy card of one string.
const MD1_ONE: &str = "md1pqqgqpssfl2l33x0yhyr7";
/// A policy card of three strings.
const MD1_SET: [&str; 3] = [
    "md1pjjgmssq98fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyknln3e23wlfj8",
    "md1pjjgmss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy8xc4yjngt7zap",
    "md1pjjgmss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqtwlxzhpsjag84",
];
const MK1: [&str; 2] = [
    "mk1pptmympqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3knadnkezxfd4yeqw",
    "mk1pptmymppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07ta736lheuk5380",
];
const TEXT: &str = "text:48656c6c6f2c20576f726c6421";
const SEED12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PACK: [&str; 6] = [
    "sysw",
    "pack",
    "--no-passphrase",
    "--no-now",
    "--out",
    "p.bin",
];

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run(cmd: &mut Command, stdin: &str) -> Run {
    let o = cmd.write_stdin(stdin).output().unwrap();
    Run {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn me(dir: &Path, args: &[&str], stdin: &str) -> Run {
    run(
        Command::cargo_bin("me")
            .unwrap()
            .current_dir(dir)
            .args(args),
        stdin,
    )
}

/// One record over the limit cannot be split; several can.
#[test]
fn a_payload_that_is_too_long_says_what_can_be_done() {
    let d = tempfile::tempdir().unwrap();
    let text = |n: usize| format!("text:{}", "41".repeat(n));
    let r = me(d.path(), &PACK, &format!("{TEXT}\n{}", text(16_400)));
    assert_eq!(r.code, 2, "{}", r.stderr);
    let want =
        "me: record 1 (records count from 0) is 32805 bytes long, and a section of a payload \
                holds at most 32734. One record cannot be split, so it does not fit.\n";
    assert!(r.stderr.contains(want), "{}", r.stderr);
    assert!(!r.stderr.contains("Split"), "{}", r.stderr);
    // The control: the longest record that fits.
    let r = me(d.path(), &PACK, &text(16_364));
    assert_eq!(r.code, 0, "{}", r.stderr);

    let two = format!("{0}\n{0}B", text(9_000)).replace('B', "42");
    let r = me(d.path(), &PACK, &two);
    assert_eq!(r.code, 2, "{}", r.stderr);
    let want =
        "me: these records are too long for one payload: a section caps at 32734 bytes. Split \
                them across two payloads, with all strings of a card in the same one.\n";
    assert!(r.stderr.contains(want), "{}", r.stderr);
}

/// A record given twice is packed, and said.
#[test]
fn pack_says_that_a_record_is_given_twice() {
    let d = tempfile::tempdir().unwrap();
    let twice = |r: &Run| r.stderr.matches("the same as").count();
    let r = me(d.path(), &PACK, &format!("{TEXT}\n{MD1_ONE}\n{TEXT}"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want =
        "me: note — record 2 is the same as record 0 (records count from 0), so the payload \
                holds it twice. If you did not mean that, leave one of them out.\n";
    assert!(r.stderr.contains(want), "{}", r.stderr);
    let set = MD1_SET.join("\n");
    let r = me(d.path(), &PACK, &format!("{set}\n{set}"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want = "me: note — records 3, 4 and 5 are the same as records 0, 1 and 2 (records count from \
                0), so the payload holds them twice. If you did not mean that, leave one of them out.\n";
    assert!(r.stderr.contains(want), "{}", r.stderr);
    // A secret is named by its place only.
    let r = me(d.path(), &PACK, &format!("{SEED12}\n{SEED12}"));
    assert_eq!(twice(&r), 1, "{}", r.stderr);
    assert!(!r.stderr.contains("abandon"), "{}", r.stderr);
    // The controls.
    let r = me(d.path(), &PACK, &set);
    assert_eq!(twice(&r), 0, "{}", r.stderr);
}

/// `me bundle`: which string is missing, a card given twice, and the line of a
/// string that is no good.
#[test]
fn bundle_says_what_is_wrong_with_a_set() {
    let d = tempfile::tempdir().unwrap();
    let both = |a: &[&str]| a.join("\n");
    for (input, want) in [
        (
            both(&[MK1[0], MD1_ONE]),
            "chunked-header malformed: received 1 chunks, header declares total_chunks = 2; string \
             2 of 2 is missing\n",
        ),
        (
            both(&MD1_SET[1..]),
            "chunk set incomplete: got 2 chunks, expected 3; string 1 of 3 is missing\n",
        ),
        (
            both(&MD1_SET[2..]),
            "chunk set incomplete: got 1 chunks, expected 3; strings 1 and 2 of 3 are missing\n",
        ),
        (
            both(&[&MD1_SET[..], &MD1_SET[..]].concat()),
            "me: the strings of card 0x29237 were given more than once; give each once\n",
        ),
        (
            format!("{}\n\nmk1qqqqqqqqqqqqqqqqqqqqq\n", both(&MK1)),
            "me: line 4: invalid input string: ",
        ),
        (
            format!("{}\nhello\n", both(&MK1)),
            "me: line 3: cannot classify input: ",
        ),
    ] {
        let r = me(d.path(), &["bundle"], &input);
        assert_eq!(r.code, 2, "{}", r.stderr);
        assert!(r.stderr.contains(want), "{want}\n{}", r.stderr);
        assert_eq!(r.stdout, "");
    }
    // A card of one string given twice is one card, and its plate is counted twice.
    let r = me(d.path(), &["bundle"], &both(&[MD1_ONE, "", "", MD1_ONE]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let want =
        "me: note — the md1 card on line 4 is the same as the one on line 1, so its plate is \
                counted twice. If you did not mean that, give it once.\n";
    assert!(r.stderr.contains(want), "{}", r.stderr);
    // A string that is wrong is not a missing one, and "give each once" is not
    // said where that would not make the card whole.
    let r = me(d.path(), &["bundle"], &both(&[MK1[0], MK1[0]]));
    assert!(
        r.stderr.contains("string 2 of 2 is missing"),
        "{}",
        r.stderr
    );
    assert!(!r.stderr.contains("give each once"), "{}", r.stderr);
}

/// The manifest names the wallet's keys; a file that others can read is said.
#[test]
fn bundle_warns_when_the_manifest_goes_to_a_file_others_can_read() {
    let d = tempfile::tempdir().unwrap();
    let bundle = |mode: u32| -> String {
        let path = d.path().join(format!("m{mode:o}.json"));
        let f = std::fs::File::create(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        let mut c = std::process::Command::new(assert_cmd::cargo::cargo_bin("me"))
            .arg("bundle")
            .stdin(std::process::Stdio::piped())
            .stdout(f)
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        c.stdin
            .take()
            .unwrap()
            .write_all(MK1.join("\n").as_bytes())
            .unwrap();
        let o = c.wait_with_output().unwrap();
        assert_eq!(o.status.code(), Some(0));
        assert!(std::fs::read_to_string(&path).unwrap().contains(MK1[0]));
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    let want = "me: WARNING — others on this computer can read the file the manifest went to (mode 0644). \
                It names the wallet's public keys: whoever has them sees its addresses and balance, and \
                cannot spend. `chmod 600` on that file closes it; `me bundle --manifest <file>` writes a \
                file that only you can read.\n";
    let e = bundle(0o644);
    assert!(e.contains(want), "{e}");
    let e = bundle(0o600);
    assert!(!e.contains("others on this computer"), "{e}");
}

/// A preview that stops midway takes away what it drew, so the same command
/// works when the cause is gone.
#[test]
fn a_preview_that_fails_midway_leaves_the_folder_clean() {
    let d = tempfile::tempdir().unwrap();
    let stub = d.path().join("me-preview");
    // Draws until the file `stop` exists: then the second plate fails, half drawn.
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo 'me-preview {}'; exit 0; }}\n\
             out=\nwhile [ $# -gt 0 ]; do case \"$1\" in --out|-o|-out) out=$2;; esac; shift; done\n\
             cat > /dev/null\n[ -n \"$out\" ] || exit 9\necho '<svg/>' > \"$out\"\n\
             case \"$out\" in *plate-2*) [ -e stop ] && exit 1;; esac\nexit 0\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir(d.path().join("plates")).unwrap();
    std::fs::write(d.path().join("plates/notes.txt"), "mine").unwrap();
    std::fs::write(d.path().join("stop"), "").unwrap();
    let go = || {
        run(
            Command::cargo_bin("me")
                .unwrap()
                .current_dir(d.path())
                .env("ME_PREVIEW_BIN", &stub)
                .args(["bundle", "--preview", "plates"]),
            &MK1.join("\n"),
        )
    };
    let names = || {
        let mut v: Vec<String> = std::fs::read_dir(d.path().join("plates"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    };
    let r = go();
    assert_eq!(r.code, 32, "{}", r.stderr);
    assert_eq!(names(), ["notes.txt"], "{}", r.stderr);
    let want = "me: the plates drawn before it were taken away again, so the folder is as it was\n";
    assert!(r.stderr.ends_with(want), "{}", r.stderr);
    std::fs::remove_file(d.path().join("stop")).unwrap();
    let r = go();
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(names(), ["notes.txt", "plate-1.svg", "plate-2.svg"]);
}

/// Sentences that named what does not exist, or said what is not so.
#[test]
fn the_sentences_say_what_is_so() {
    let d = tempfile::tempdir().unwrap();
    // `me sysw pack` has no helpers: the recipe stands by itself.
    let r = me(d.path(), &PACK, "key:00");
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("Build the record yourself: a key record is `key:` + the hex of"),
        "{}",
        r.stderr
    );
    assert!(!r.stderr.contains("helpers"), "{}", r.stderr);

    // A seed on the command line of `seal` is refused, and the help says so.
    let help = me(d.path(), &["seal", "--help"], "").stdout;
    assert!(!help.contains("is warned about"), "{help}");
    assert!(
        help.contains("a seed passed here is refused unless"),
        "{help}"
    );

    // A plain text payload is not called BEARER.
    let path = d.path().join("open.bin");
    let f = std::fs::File::create(&path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let o = std::process::Command::new(assert_cmd::cargo::cargo_bin("me"))
        .args(["sysw", "pack", "--no-passphrase", TEXT])
        .stdin(std::process::Stdio::null())
        .stdout(f)
        .output()
        .unwrap();
    let e = String::from_utf8_lossy(&o.stderr).into_owned();
    assert_eq!(o.status.code(), Some(8), "{e}");
    assert!(
        e.contains("its permissions grant read to group or others"),
        "{e}"
    );
    assert!(!e.contains("this payload is BEARER"), "{e}");
    assert!(
        e.contains("A payload can hold a seed, or a transaction"),
        "{e}"
    );

    // The md command of the digest-looking phrase has the flags md has.
    let phrase: String = "sha256,"
        .bytes()
        .chain("ab".repeat(32).bytes())
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut args = PACK.to_vec();
    args.push("--pack-preimage");
    let r = me(d.path(), &args, &format!("phrase:{phrase}"));
    assert_ne!(r.code, 0);
    assert!(
        r.stderr
            .contains("md compose --wrapper <wrapper> --spend-path '<k>of<n>,<kind>=<digest>'\n"),
        "{}",
        r.stderr
    );
}

/// A testnet key with its origin lacks the script around it, not the origin; the
/// descriptor in the sentence packs as printed.
#[test]
fn a_testnet_key_with_an_origin_is_told_that_the_script_is_missing() {
    const KEY: &str = "[73c5da0a/84'/1'/0']tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &PACK, KEY);
    assert_eq!(r.code, 2, "{}", r.stderr);
    let descriptor = format!("wpkh({KEY}/<0;1>/*)");
    let want = format!(
        "me: this is a testnet key without a script around it, and a testnet key does not say which \
         script its wallet uses. Supply the descriptor that your wallet software shows. For a wallet \
         of this one key whose addresses begin with tb1q it is `{descriptor}`; another script is \
         another wallet.\n"
    );
    assert!(r.stderr.contains(&want), "{}", r.stderr);
    let mut args = PACK.to_vec();
    args.extend(["--as", "descriptor"]);
    let r = me(d.path(), &args, &descriptor);
    assert_eq!(r.code, 0, "{}", r.stderr);
    // BIP-84's test vectors have this account; its first testnet address is the
    // one every wallet shows for `abandon ... about`.
    assert!(
        r.stderr
            .contains("address 0: tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl"),
        "{}",
        r.stderr
    );
}

/// `--passphrase-ask` without a terminal says so, and not what the system calls it.
#[test]
fn passphrase_ask_without_a_terminal_says_so() {
    let d = tempfile::tempdir().unwrap();
    // `setsid` takes the controlling terminal away.
    let mut c = Command::new("setsid");
    c.arg("-w")
        .arg(assert_cmd::cargo::cargo_bin("me"))
        .args(["sysw", "pack", "--passphrase-ask", "--out", "p.bin"])
        .current_dir(d.path());
    let r = run(&mut c, SEED12);
    assert_eq!(r.code, 32, "{}", r.stderr);
    assert!(
        r.stderr.ends_with(
            "me: --passphrase-ask reads the passphrase at a terminal, and there is none here. Run \
             the command in a terminal, or leave the flag out and `me` makes a passphrase.\n"
        ),
        "{}",
        r.stderr
    );
    assert!(!d.path().join("p.bin").exists());
}

/// A payload with no public record has no digest to print again.
#[test]
fn a_payload_without_a_digest_is_not_told_to_print_it_again() {
    let d = tempfile::tempdir().unwrap();
    let r = me(
        d.path(),
        &["sysw", "pack", "--no-now", "--out", "p.bin"],
        SEED12,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains("digest:   none"), "{}", r.stderr);
    assert!(!r.stderr.contains("re-print it"), "{}", r.stderr);
    assert!(
        r.stderr
            .contains("          what it says of itself: me sysw show p.bin\n"),
        "{}",
        r.stderr
    );
}

/// `seal` names the encrypted section by its name: a record in it can be public.
#[test]
fn seal_names_the_encrypted_section() {
    let d = tempfile::tempdir().unwrap();
    let r = me(d.path(), &["seal", "--out", "x.uf2"], "md1zzzz");
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("me: record 0 (records count from 0) in the encrypted section: "),
        "{}",
        r.stderr
    );
}
