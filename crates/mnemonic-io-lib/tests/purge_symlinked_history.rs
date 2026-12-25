//! The history file is a symbolic link (a dotfiles folder): the printed recipes must clean the REAL
//! file. `sed -i` replaces a link by a new file, and zsh's `fc -W` may too, so the real file kept
//! the entry while `$HISTFILE` looked clean. Each recipe is run as printed in a real interactive
//! shell on a pty, with a scratch `HOME`, and both names are read after the shell has exited.
#![cfg(unix)]

use mnemonic_io_lib::remedy;
use std::path::Path;
use std::process::Command;

/// Planted, and searched for. It never leaves a temporary folder.
const SECRET: &str = "ms1SECRETSECRETPLANTED";
/// Not a real program, as in `fish_history_purge.rs`.
const COMMAND: &str = "example-cli pack";
const OLD: &str = "echo old-neighbour";

const ZSH: &str = "HISTFILE=$ZDOTDIR/histfile\nHISTSIZE=1000\nSAVEHIST=1000\n";
const ZSH_SHARE: &str =
    "HISTFILE=$ZDOTDIR/histfile\nHISTSIZE=1000\nSAVEHIST=1000\nsetopt SHARE_HISTORY\n";
const BASH: &str = "";
const BASH_APPEND: &str = "shopt -s histappend\nPROMPT_COMMAND='history -a'\n";

fn recipe(shell: &str) -> String {
    remedy::history_purge_recipes(COMMAND)
        .into_iter()
        .find(|(s, _)| *s == shell)
        .unwrap()
        .1
}

/// (`$HISTFILE` read through its name, the real file) after the shell has exited.
fn session(shell: &str, rc: &str, relative: bool, recipe: &str) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hist = d.join("histfile");
    let real = d.join("dots").join("real");
    std::fs::create_dir(d.join("dots")).unwrap();
    std::fs::write(&real, format!("{OLD}\n")).unwrap();
    let target = if relative {
        Path::new("dots/real").to_path_buf()
    } else {
        real.clone()
    };
    std::os::unix::fs::symlink(target, &hist).unwrap();
    std::fs::write(d.join(".zshrc"), rc).unwrap();
    std::fs::write(d.join("bashrc"), rc).unwrap();
    let input = d.join("in");
    std::fs::write(&input, format!("{COMMAND} {SECRET}\n{recipe}\nexit\n")).unwrap();
    let line = match shell {
        "zsh" => format!("/usr/bin/zsh -i -s < '{}'", input.display()),
        _ => format!(
            "/usr/bin/bash --noprofile --rcfile '{}' --noediting -i < '{}'",
            d.join("bashrc").display(),
            input.display()
        ),
    };
    Command::new("script")
        .args(["-qec", &line, "/dev/null"])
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
    (
        std::fs::read_to_string(&hist).unwrap(),
        std::fs::read_to_string(&real).unwrap(),
    )
}

fn purges(shell: &str, rc: &str) {
    for relative in [false, true] {
        let what = format!("{shell}, relative link: {relative}, settings: {rc:?}");
        let (shown, _) = session(shell, rc, relative, "true");
        // bash's own save of a relative link needs the link's folder as the current one.
        if !(shell == "bash" && rc.is_empty() && relative) {
            assert!(shown.contains(SECRET), "control, {what}");
        }
        let (shown, real) = session(shell, rc, relative, &recipe(shell));
        assert!(!shown.contains(SECRET), "$HISTFILE, {what}");
        assert!(!real.contains(SECRET), "the real file, {what}");
        assert!(real.contains(OLD), "an old line was lost, {what}");
    }
}

#[test]
fn zsh_default() {
    purges("zsh", ZSH);
}

#[test]
fn zsh_share_history() {
    purges("zsh", ZSH_SHARE);
}

#[test]
fn bash_default() {
    purges("bash", BASH);
}

#[test]
fn bash_append_after_every_command() {
    purges("bash", BASH_APPEND);
}
