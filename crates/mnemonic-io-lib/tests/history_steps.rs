//! The steps of `remedy::history_purge_block` for taking a typed secret out of the shell history.
//! No step rewrites a history: a person takes the line out in an editor. So the tests hold the
//! text, and run the lines that are printed in real shells, with a stand-in named `nano` in place
//! of the person. Each session has an empty HOME and history file of its own. Published test words
//! only.

use mnemonic_io_lib::remedy;

/// The block for `words`, as it is printed: the lines after the first carry six spaces.
fn printed(words: &str) -> String {
    [
        "YOUR SHELL MAY KEEP THIS COMMAND, WITH THE SECRET, IN ITS HISTORY. To take it out:".to_string(),
        "  1. Close every open terminal. A shell can write its history when it closes.".to_string(),
        "  2. Open one new terminal and type the line for your shell:".to_string(),
        "       bash or zsh:  f=$HISTFILE; unset HISTFILE; nano \"$f\"".to_string(),
        format!("       fish:         history delete --contains \"{words}\""),
        "     If fish answers with an error, you have an alias or function called `history`: type `env XDG_CONFIG_HOME=/dev/null fish` first.".to_string(),
        "     In Terminal on macOS each window has a history file of its own, and copies stay behind. There, type this line in place of the one above, and do step 3 in each file (Ctrl+X goes on to the next one):".to_string(),
        "       zsh:   unset HISTFILE; nano ~/.zsh_history ~/.zsh_sessions/*.history".to_string(),
        "       bash:  unset HISTFILE; nano ~/.bash_history ~/.bash_sessions/*.history".to_string(),
        "     If zsh says `no matches found`, leave out the second name.".to_string(),
        format!("  3. bash or zsh: find each line with `{words}` (Ctrl+W), delete it whole (Ctrl+K), save (Ctrl+O, Enter) and leave (Ctrl+X). A command typed on several lines: delete all of them."),
        "     fish: type the number of each command that holds the secret, then Enter.".to_string(),
        "     If nothing is found (two blanks, an alias or a line break can hide the command), search for a shorter part of it, or in nano read the newest lines, at the end of the file (Alt+/).".to_string(),
        "     zsh can put a plain file in the place of a history file that is a link, and the file that the link led to keeps the command: edit that file too.".to_string(),
        "  4. Close that terminal, open a new one, and look in the history again.".to_string(),
        "Search for the command, never for the secret: typing the secret would put it there again. Any other editor will do. If the editor shows an empty file, your shell keeps no history file (on macOS, see step 2).".to_string(),
        "and `shred -u` any file you pasted it from.".to_string(),
    ]
    .join("\n      ")
}

#[test]
fn the_block_is_the_printed_text() {
    assert_eq!(
        remedy::history_purge_block("me sysw pack"),
        printed("me sysw pack")
    );
    assert_eq!(remedy::history_purge_block("me"), printed("me"));
}

/// mnemonic-toolkit hands over a pattern for a tool and verb. The text names the words.
#[test]
fn a_caller_that_hands_over_a_pattern_is_named_by_its_words() {
    let pattern = "mnemonic[^[:alnum:]_./-][^[:alnum:]_./-]*inspect";
    assert_eq!(
        remedy::history_purge_block(pattern),
        printed("mnemonic inspect")
    );
}

#[cfg(unix)]
mod shells {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::Duration;

    use mnemonic_io_lib::remedy;

    const WORDS: &str = "me sysw pack";
    const SECRET: &str = "abandon abandon about";
    const OTHERS: [&str; 3] = ["echo keep-one", "make keep-two", "echo keep-three-é"];

    /// The editor in place of the person: it deletes the lines with the command and writes the
    /// file in place, as nano does. With no file name it has nothing to edit.
    const NANO: &str = "#!/bin/sh\n[ -f \"$1\" ] || exit 0\nsed '/me sysw pack/d' \"$1\" > \"$HOME/edit\" && cat \"$HOME/edit\" > \"$1\" && rm \"$HOME/edit\"\n";

    fn find(places: [&str; 2]) -> Option<String> {
        places
            .into_iter()
            .find(|p| Path::new(p).exists())
            .map(str::to_string)
    }

    fn shell(name: &str) -> Option<String> {
        let found = find([&format!("/bin/{name}"), &format!("/usr/bin/{name}")]);
        if found.is_none() {
            assert!(
                name == "zsh" && !cfg!(target_os = "macos"),
                "no {name} here"
            );
            eprintln!("NOT RUN: no zsh here");
        }
        found
    }

    struct Home {
        dir: tempfile::TempDir,
        history: PathBuf,
    }

    impl Home {
        fn new(linked: bool) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let history = dir.path().join("history");
            if linked {
                std::fs::write(dir.path().join("real"), "").unwrap();
                std::os::unix::fs::symlink("real", &history).unwrap();
            }
            let bin = dir.path().join("bin");
            std::fs::create_dir(&bin).unwrap();
            std::fs::write(bin.join("nano"), NANO).unwrap();
            std::fs::set_permissions(bin.join("nano"), std::fs::Permissions::from_mode(0o700))
                .unwrap();
            Home { dir, history }
        }

        /// One terminal: type `lines` into an interactive shell and let it exit. Returns the
        /// history file.
        fn terminal(&self, name: &str, program: &str, opts: &str, lines: &[&str]) -> String {
            let home = self.dir.path();
            let mut command = Command::new(program);
            command
                .env_clear()
                .env("HOME", home)
                .env("ZDOTDIR", home)
                .env(
                    "PATH",
                    format!("{}:/usr/bin:/bin", home.join("bin").display()),
                )
                .env("TERM", "dumb")
                .env(
                    "LANG",
                    if cfg!(target_os = "macos") {
                        "en_US.UTF-8"
                    } else {
                        "C.UTF-8"
                    },
                )
                .current_dir(home)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            if name == "bash" {
                command
                    .args(["--norc", "--noprofile", "-i"])
                    .env("HISTFILE", &self.history);
            } else {
                // As a startup file does it: every new terminal has the settings.
                std::fs::write(
                    home.join(".zshrc"),
                    format!(
                        "HISTFILE='{}'\nHISTSIZE=1000\nSAVEHIST=1000\n{opts}\n",
                        self.history.display()
                    ),
                )
                .unwrap();
                command.args(["-d", "-i"]);
            }
            let mut input = String::new();
            if name == "bash" && !opts.is_empty() {
                input = format!("{opts}\n");
            }
            for line in lines {
                input.push_str(line);
                input.push('\n');
            }
            input.push_str("exit\n");
            let mut child = command.spawn().unwrap();
            let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
            child.wait_with_output().unwrap();
            String::from_utf8_lossy(&std::fs::read(&self.history).unwrap_or_default()).into_owned()
        }
    }

    /// The line for bash and zsh, taken from the printed text.
    fn printed_line() -> String {
        remedy::history_purge_block(WORDS)
            .lines()
            .find_map(|l| l.trim_start().strip_prefix("bash or zsh:  "))
            .expect("a line for bash and zsh")
            .to_string()
    }

    #[test]
    fn the_printed_bash_and_zsh_line_opens_the_history_for_the_editor() {
        let secret = format!("{WORDS} '{SECRET}'");
        let line = printed_line();
        for (name, opts) in [
            ("bash", ""),
            ("bash", "shopt -s histappend; PROMPT_COMMAND='history -a'"),
            ("bash", "HISTTIMEFORMAT='%F '"),
            ("zsh", ""),
            ("zsh", "setopt share_history"),
            ("zsh", "setopt ksh_arrays"),
        ] {
            let Some(program) = shell(name) else { continue };
            // zsh puts a plain file in the place of a link, which the text says.
            for linked in [false, true] {
                if linked && name == "zsh" {
                    continue;
                }
                let at = format!("{name} {opts} linked={linked}");
                let home = Home::new(linked);
                let mut first: Vec<&str> = OTHERS.to_vec();
                first.push(&secret);
                let control = home.terminal(name, &program, opts, &first);
                assert!(control.contains(SECRET), "{at}: CONTROL\n{control}");
                home.terminal(name, &program, opts, &[&line]);
                let after = home.terminal(name, &program, opts, &["true"]);
                assert!(!after.contains("abandon"), "{at}\n{after}");
                for other in ["keep-one", "keep-two", "keep-three"] {
                    assert!(after.contains(other), "{at}\n{after}");
                }
                assert_eq!(
                    std::fs::symlink_metadata(&home.history)
                        .unwrap()
                        .is_symlink(),
                    linked,
                    "{at}"
                );
            }
        }
    }

    /// The fish on PATH. Without one the test says `NOT RUN` and passes, except on Linux, where CI
    /// installs fish and its absence is a failure.
    fn fish() -> Option<String> {
        let found = std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join("fish"))
                .find(|p| p.is_file())
        });
        if found.is_none() {
            assert!(!cfg!(target_os = "linux"), "fish is required on PATH");
            eprintln!("NOT RUN: no fish here");
        }
        found.map(|p| p.display().to_string())
    }

    /// One fish terminal on a pty (`script`): the lines, then `exit`. With `pick`, it does what the
    /// printed text tells a person to do: it waits for fish's list and question, types the number
    /// that stands before the line holding `pick`, and waits for fish to say that it deletes.
    /// Returns `fish_history` and the screen, without the terminal's escape sequences.
    // Every path that returns calls `wait`; after a panic, `timeout` ends the process.
    #[allow(clippy::zombie_processes)]
    fn fish_terminal(
        fish: &str,
        home: &Path,
        lines: &[&str],
        pick: Option<&str>,
    ) -> (String, String) {
        let screen = home.join("screen");
        let seen = || {
            let raw =
                String::from_utf8_lossy(&std::fs::read(&screen).unwrap_or_default()).into_owned();
            let mut text = String::new();
            let mut chars = raw.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\x1b' => match chars.next() {
                        // CSI: up to its final byte. OSC and DCS: up to BEL or ESC \.
                        Some('[') => {
                            while chars.next().is_some_and(|c| !('@'..='~').contains(&c)) {}
                        }
                        Some(']' | 'P') => {
                            while let Some(c) = chars.next() {
                                if c == '\x07' || (c == '\x1b' && chars.next().is_some()) {
                                    break;
                                }
                            }
                        }
                        Some('(') => drop(chars.next()),
                        _ => {}
                    },
                    '\r' => {}
                    c => text.push(c),
                }
            }
            text
        };
        let wait_for = |what: &str| {
            for _ in 0..600 {
                if seen().contains(what) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            panic!("fish did not print {what:?}:\n{}", seen());
        };
        // fish does not show a new terminal what was saved in the second in which it started.
        if pick.is_some() {
            std::thread::sleep(Duration::from_secs(2));
        }
        let mut child = Command::new("/usr/bin/timeout")
            .args(["90", "/usr/bin/script", "-qfc"])
            .arg(format!("{fish} -i"))
            .arg(&screen)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            // fish asks for answers that a `dumb` terminal is not asked for.
            .env("TERM", "xterm")
            .current_dir(home)
            .spawn()
            .expect("`script` and `timeout` give fish a pty");
        let mut stdin = child.stdin.take().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
        if let Some(pick) = pick {
            // The question comes after the list, so the list is whole once it shows.
            wait_for("Delete which entries?");
            let list = seen();
            let number = list
                .lines()
                .filter_map(|l| l.trim().strip_prefix('[')?.split_once("] "))
                .find(|(_, command)| command.contains(pick))
                .map(|(number, _)| number.to_string())
                .unwrap_or_else(|| panic!("no numbered line holds {pick:?}:\n{list}"));
            writeln!(stdin, "{number}").unwrap();
            wait_for("Deleting history entry");
        }
        // What is typed while fish still deletes can be lost, so `exit` is typed again when fish is
        // still there much later. Not often: fish 4 does not start while input keeps coming.
        let mut ticks = 0_u32;
        while child.try_wait().unwrap().is_none() {
            if ticks % 200 == 0 {
                let _ = writeln!(stdin, "exit");
            }
            ticks += 1;
            std::thread::sleep(Duration::from_millis(100));
        }
        let status = child.wait().unwrap();
        assert_ne!(status.code(), Some(124), "fish did not end:\n{}", seen());
        let history =
            std::fs::read_to_string(home.join("data/fish/fish_history")).unwrap_or_default();
        (history, seen())
    }

    /// Linux only: the pty harness is util-linux's.
    #[test]
    #[cfg(target_os = "linux")]
    fn the_printed_fish_line_deletes_the_command_whose_number_is_typed() {
        let Some(fish) = fish() else { return };
        let line = remedy::history_purge_block(WORDS)
            .lines()
            .find_map(|l| l.trim_start().strip_prefix("fish:         "))
            .expect("a line for fish")
            .to_string();
        let dir = tempfile::tempdir().unwrap();
        let secret = format!("{WORDS} '{SECRET}'");
        let (control, screen) = fish_terminal(&fish, dir.path(), &["echo keep-one", &secret], None);
        assert!(control.contains(SECRET), "CONTROL\n{control}\n{screen}");
        let (after, screen) = fish_terminal(&fish, dir.path(), &[&line], Some(SECRET));
        assert!(!after.contains("abandon"), "{after}\n{screen}");
        assert!(after.contains("keep-one"), "{after}\n{screen}");
    }
}
