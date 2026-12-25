//! `iolib-purge-double-space`, `iolib-purge-linebreak`: the printed recipes remove the WHOLE
//! history entry, and where one cannot reach a later line of it, the block says so. Each recipe is
//! run as printed in a real interactive shell on a pty, with a scratch `HOME`, XDG folders and
//! history file, and the history file is read after the shell has exited.
#![cfg(unix)]

use mnemonic_io_lib::remedy;
use std::process::{Command, Stdio};

/// Planted, and searched for. It never leaves a temporary folder.
const SECRET: &str = "ms1SECRETSECRETPLANTED";
/// Not a real program, as in `fish_history_purge.rs`.
const COMMAND: &str = "example-cli pack";

/// History lines that must survive: a plain one, and one typed on two lines.
const NEIGHBOURS: &str = "echo plain-neighbour\necho 'broken-neighbour\nsecond-half'\n";
const NEIGHBOUR_PIECES: [&str; 3] = ["plain-neighbour", "broken-neighbour", "second-half"];

/// The ways an entry can hold the planted secret, as typed.
fn typed() -> [(&'static str, String); 5] {
    [
        ("one space", format!("{COMMAND} {SECRET}")),
        ("two spaces", format!("example-cli  pack {SECRET}")),
        (
            "a tab inside quotes",
            format!("echo 'example-cli\tpack {SECRET}'"),
        ),
        (
            "a line break inside quotes",
            format!("{COMMAND} 'FIRSTLINE\n{SECRET}\nLASTLINE'"),
        ),
        (
            "a continued line",
            format!("example-cli \\\npack \\\n{SECRET}"),
        ),
    ]
}

fn recipe(shell: &str) -> String {
    remedy::history_purge_recipes(COMMAND)
        .into_iter()
        .find(|(s, _)| *s == shell)
        .unwrap()
        .1
}

fn zsh_history_after(line: &str, recipe: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hist = d.join("histfile");
    std::fs::write(&hist, "").unwrap();
    std::fs::write(
        d.join(".zshrc"),
        "HISTFILE=$ZDOTDIR/histfile\nHISTSIZE=1000\nSAVEHIST=1000\n",
    )
    .unwrap();
    let input = d.join("in.zsh");
    std::fs::write(&input, format!("{NEIGHBOURS}{line}\n{recipe}\n")).unwrap();
    Command::new("script")
        .arg("-qec")
        .arg(format!("/usr/bin/zsh -i -s < '{}'", input.display()))
        .arg("/dev/null")
        .env_remove("HISTFILE")
        .env_remove("ZDOTDIR")
        .env_remove("BASH_ENV")
        .env("ZDOTDIR", d)
        .env("HOME", d)
        .env("XDG_CONFIG_HOME", d)
        .env("XDG_DATA_HOME", d)
        .env("HISTFILE", &hist)
        .output()
        .expect("`script` (util-linux) is required");
    std::fs::read_to_string(&hist).unwrap()
}

fn bash_history_after(line: &str, recipe: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hist = d.join("histfile");
    std::fs::write(&hist, "").unwrap();
    let input = d.join("in.bash");
    std::fs::write(&input, format!("{NEIGHBOURS}{line}\n{recipe}\nexit\n")).unwrap();
    Command::new("script")
        .arg("-qec")
        .arg(format!(
            "/usr/bin/bash --noprofile --norc --noediting -i < '{}'",
            input.display()
        ))
        .arg("/dev/null")
        .env_remove("HISTFILE")
        .env_remove("ZDOTDIR")
        .env_remove("BASH_ENV")
        .env("HOME", d)
        .env("XDG_CONFIG_HOME", d)
        .env("XDG_DATA_HOME", d)
        .env("HISTFILE", &hist)
        .output()
        .expect("`script` (util-linux) is required");
    std::fs::read_to_string(&hist).unwrap()
}

fn fish_history_after(line: &str, recipe: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let data = d.join("data");
    let config = d.join("config");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&config).unwrap();
    let cmds = d.join("cmds.fish");
    std::fs::write(&cmds, format!("{line}\nhistory save\n{recipe}\nexit\n")).unwrap();
    Command::new("/usr/bin/timeout")
        .arg("60")
        .args(["script", "-qc", "/usr/bin/fish -i"])
        .arg(d.join("typescript"))
        .stdin(Stdio::from(std::fs::File::open(&cmds).unwrap()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_remove("HISTFILE")
        .env_remove("ZDOTDIR")
        .env_remove("BASH_ENV")
        .env("HOME", d)
        .env("HISTFILE", d.join("histfile"))
        .env("XDG_DATA_HOME", &data)
        .env("XDG_CONFIG_HOME", &config)
        .env("TERM", "xterm")
        .status()
        .unwrap();
    std::fs::read_to_string(data.join("fish").join("fish_history")).unwrap_or_default()
}

fn assert_gone(h: &str, what: &str) {
    for piece in [SECRET, "FIRSTLINE", "LASTLINE"] {
        assert!(!h.contains(piece), "{what}: {piece} is still there");
    }
}

fn assert_neighbours(h: &str, what: &str) {
    for piece in NEIGHBOUR_PIECES {
        assert!(h.contains(piece), "{what}: {piece} was deleted");
    }
}

/// Without a purge every planted form reaches the file, or the rows below measure nothing.
#[test]
fn the_harness_records_each_form() {
    for (what, line) in typed() {
        let zsh = zsh_history_after(&line, "true");
        let bash = bash_history_after(&line, "true");
        for h in [&zsh, &bash, &fish_history_after(&line, "true")] {
            assert!(h.contains(SECRET), "{what}");
        }
        // The blanks reach the file as typed (fish writes its own escapes).
        for h in [&zsh, &bash] {
            match what {
                "two spaces" => assert!(h.contains("cli  pack"), "{what}"),
                "a tab inside quotes" => assert!(h.contains("cli\tpack"), "{what}"),
                _ => {}
            }
        }
    }
}

fn zsh_purges(forms: std::ops::Range<usize>) {
    for (what, line) in &typed()[forms] {
        let h = zsh_history_after(line, &recipe("zsh"));
        assert_gone(&h, what);
        assert_neighbours(&h, what);
    }
}

#[test]
fn zsh_removes_an_entry_with_several_blanks() {
    zsh_purges(0..3);
}

#[test]
fn zsh_removes_every_line_of_a_broken_entry() {
    zsh_purges(3..5);
}

#[test]
fn bash_removes_an_entry_that_is_one_line() {
    for (what, line) in typed() {
        // bash joins a continued line into one; a break inside quotes stays.
        if what == "a line break inside quotes" {
            continue;
        }
        let h = bash_history_after(&line, &recipe("bash"));
        assert_gone(&h, what);
        assert_neighbours(&h, what);
    }
}

/// bash keeps no mark of where an entry ends, so the block says what the `sed` leaves.
#[test]
fn bash_cannot_reach_a_later_line_and_the_block_says_so() {
    let (what, line) = typed()[3].clone();
    let h = bash_history_after(&line, &recipe("bash"));
    assert!(h.contains(SECRET), "{what}: the sentence is stale");
    assert!(
        remedy::history_purge_block(COMMAND).contains(
            "(If a line break was typed inside an argument of that command, bash keeps the entry \
             on more than one history line and the bash `sed` removes only the line that names \
             the command: in place of that `sed`, open the file \"$HISTFILE\" in an editor, \
             delete every line of that entry, and save.)\n"
        ),
        "{}",
        remedy::history_purge_block(COMMAND)
    );
}

#[test]
fn fish_removes_the_whole_entry() {
    for (what, line) in typed() {
        let h = fish_history_after(&line, &recipe("fish"));
        assert_gone(&h, what);
    }
}

/// `iolib-bash-purge-drops-old-lines`: the recipe removes the entry and nothing else, also when the
/// file is longer than the shell's memory and when another terminal wrote to it meanwhile.
#[test]
fn bash_keeps_the_older_lines_and_another_terminals_line() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hist = d.join("histfile");
    let old = "echo old-neighbour-end\n".repeat(300);
    std::fs::write(&hist, old).unwrap();
    let rc = d.join("bashrc");
    std::fs::write(&rc, "HISTSIZE=100\nHISTFILESIZE=2000\n").unwrap();
    let input = d.join("in.bash");
    // The `''` keeps the typed line from holding the piece that is looked for.
    std::fs::write(
        &input,
        format!(
            "{COMMAND} {SECRET}\necho echo other-term''inal >> \"$HISTFILE\"\n{}\nexit\n",
            recipe("bash")
        ),
    )
    .unwrap();
    Command::new("script")
        .arg("-qec")
        .arg(format!(
            "/usr/bin/bash --noprofile --rcfile '{}' --noediting -i < '{}'",
            rc.display(),
            input.display()
        ))
        .arg("/dev/null")
        .env_remove("HISTFILE")
        .env_remove("ZDOTDIR")
        .env_remove("BASH_ENV")
        .env("HOME", d)
        .env("XDG_CONFIG_HOME", d)
        .env("XDG_DATA_HOME", d)
        .env("HISTFILE", &hist)
        .output()
        .expect("`script` (util-linux) is required");
    let h = std::fs::read_to_string(&hist).unwrap();
    assert!(!h.contains(SECRET), "the entry is still there");
    let kept = h.matches("echo old-neighbour-end\n").count();
    assert_eq!(kept, 300, "old lines lost");
    assert!(
        h.contains("echo other-terminal\n"),
        "another terminal's line is gone"
    );
}
