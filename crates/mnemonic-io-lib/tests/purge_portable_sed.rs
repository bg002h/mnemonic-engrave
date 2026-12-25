//! macOS: its `sed` (BSD) always takes a suffix for `-i`, the NEXT word when none is attached. The
//! old recipe's pattern was that suffix and the history file was the script, so `sed` failed after
//! `fc -W` had written the entry to disk. The recipes run here as printed, with a `sed` first in
//! `PATH` that reads `-i` in the BSD way.
#![cfg(unix)]

use mnemonic_io_lib::remedy;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const SECRET: &str = "ms1SECRETSECRETPLANTED";
const COMMAND: &str = "example-cli pack";
const OLD: &str = "echo old-neighbour";

const BSD_SED: &str = "#!/bin/sh
if [ \"$1\" = -i ]; then s=$2; shift 2; exec /usr/bin/sed \"-i$s\" \"$@\"; fi
exec /usr/bin/sed \"$@\"
";

fn history_after(shell: &str, recipe: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hist = d.join("histfile");
    std::fs::write(&hist, format!("{OLD}\n")).unwrap();
    std::fs::write(d.join("histfile.old"), "").unwrap();
    std::fs::write(d.join("histfile.bak"), "").unwrap();
    let bin = d.join("bin");
    std::fs::create_dir(&bin).unwrap();
    std::fs::write(bin.join("sed"), BSD_SED).unwrap();
    std::fs::set_permissions(bin.join("sed"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("PATH='{}':$PATH\n", bin.display());
    std::fs::write(
        d.join(".zshrc"),
        format!("HISTFILE=$ZDOTDIR/histfile\nHISTSIZE=1000\nSAVEHIST=1000\n{path}"),
    )
    .unwrap();
    std::fs::write(d.join("bashrc"), &path).unwrap();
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
    assert!(
        !d.join("histfile.purge").exists(),
        "{shell}: the copy that holds the entry was left behind"
    );
    for own in ["histfile.old", "histfile.bak"] {
        assert!(d.join(own).exists(), "{shell}: the holder's {own} is gone");
    }
    std::fs::read_to_string(&hist).unwrap()
}

#[test]
fn the_recipes_purge_with_a_bsd_sed() {
    for (shell, recipe) in remedy::history_purge_recipes(COMMAND) {
        if shell == "fish" {
            continue;
        }
        let h = history_after(shell, "true");
        assert!(h.contains(SECRET), "control, {shell}");
        let h = history_after(shell, &recipe);
        assert!(!h.contains(SECRET), "{shell}");
        assert!(h.contains(OLD), "{shell} lost an old line");
        // GNU-only regular expressions, which the stand-in cannot catch.
        for gnu in ["\\b", "\\+", "\\|"] {
            assert!(!recipe.contains(gnu), "{shell}: {gnu} in {recipe}");
        }
    }
}
