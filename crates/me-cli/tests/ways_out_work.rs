//! A way out that `me` prints, or an example in the README, is followed here as
//! it stands. Checking that the words are there does not show that they work.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

// One md1 card and its mk1 card, as in `preview_version_probe.rs`.
const CARDS: &str = "md1pqztvyyy4qqxppcqqwrxyqrgshanw3\n\
    mk1ppzg69pqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kpcs7kp2sgck9u5j\n\
    mk1ppzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07txc3pmnyyd52jd\n";

fn me() -> std::path::PathBuf {
    assert_cmd::cargo::cargo_bin("me")
}

/// `script` in `sh`, in `dir`, with `me` as a command; the exit code and stderr.
fn sh(dir: &Path, script: &str, stdin: &str) -> (i32, String) {
    use std::io::Write as _;
    let mut path = std::ffi::OsString::from(me().parent().unwrap());
    path.push(":/usr/bin:/bin");
    let mut c = Command::new("sh")
        .args(["-ec", script])
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env_remove("HISTFILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that stops before it reads leaves a closed pipe: no error here.
    let _ = c.stdin.take().unwrap().write_all(stdin.as_bytes());
    let o = c.wait_with_output().unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Under `umask 022`, `me ... > c.bin` is refused and leaves an empty `c.bin`
/// of mode 0644. `>` keeps the mode of a file that exists, so the same command
/// under `umask 077` is refused again: the way out must name another file.
#[test]
fn the_umask_way_out_of_the_readable_file_refusal_works() {
    let dir = tempfile::tempdir().unwrap();
    let pack = "me sysw pack --no-passphrase text:6869";
    let (rc, err) = sh(dir.path(), &format!("umask 022; {pack} > c.bin"), "");
    assert_eq!(rc, 8, "{err}");
    let way: String = err
        .lines()
        .skip_while(|l| !l.trim_start().starts_with("umask 077"))
        .take_while(|l| !l.trim_start().starts_with("--allow"))
        .collect();
    assert!(!way.is_empty(), "{err}");
    // As printed: with a new file where the text asks for one, else once more.
    let file = if way.contains("NEW file") {
        "d.bin"
    } else {
        "c.bin"
    };
    let (rc, err) = sh(dir.path(), &format!("umask 077; {pack} > {file}"), "");
    assert_eq!(rc, 0, "the printed way {way:?} is refused again: {err}");
    let m = std::fs::metadata(dir.path().join(file)).unwrap();
    assert_eq!(m.permissions().mode() & 0o777, 0o600);
    assert!(m.len() > 0);
}

/// The README's preview example, run in an empty folder. Only the stand-in path
/// of the sidecar is replaced.
#[test]
fn the_readme_preview_example_runs_in_an_empty_folder() {
    let readme = concat!(env!("CARGO_MANIFEST_DIR"), "/../../README.md");
    let readme = std::fs::read_to_string(readme).unwrap();
    let example = readme
        .split("```sh\n")
        .skip(1)
        .map(|b| b.split("\n```").next().unwrap())
        .find(|b| b.contains("--preview ./plates"))
        .expect("the README shows --preview");
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("me-preview");
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'me-preview {}'; exit 0; fi\n\
             while [ $# -gt 0 ]; do if [ \"$1\" = --out ]; then o=\"$2\"; fi; shift; done\n\
             cat > /dev/null; printf '<svg/>' > \"$o\"\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let script = example.replace("/path/to/me-preview", stub.to_str().unwrap());
    let (rc, err) = sh(dir.path(), &script, CARDS);
    assert_eq!(rc, 0, "{script}\n{err}");
    let plates = std::fs::read_dir(dir.path().join("plates"))
        .unwrap()
        .count();
    assert_eq!(plates, 3, "{err}");
}

/// An old sidecar in a folder with a space, named by a relative path: the `cp`
/// line, run in a checkout elsewhere as the text says, replaces that sidecar.
#[test]
fn the_cp_line_for_an_old_sidecar_replaces_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("side car");
    let release = dir.path().join("checkout/target/release");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&release).unwrap();
    std::fs::create_dir(dir.path().join("plates")).unwrap();
    let old = old.join("me-preview");
    std::fs::write(&old, "#!/bin/sh\necho 'me-preview 0.1.0'\n").unwrap();
    std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(release.join("me-preview"), "new").unwrap();
    let run = "ME_PREVIEW_BIN='side car/me-preview' me bundle --preview plates";
    let (rc, err) = sh(dir.path(), run, CARDS);
    assert_eq!(rc, 32, "{err}");
    let cp = err
        .lines()
        .find(|l| l.trim_start().starts_with("cp "))
        .expect("a cp line");
    let (rc, out) = sh(&dir.path().join("checkout"), cp, "");
    assert_eq!(rc, 0, "{cp}\n{out}");
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "new", "{cp}");
}

/// The missing folder is named as missing, with what to do.
#[test]
fn a_missing_preview_folder_says_to_make_it() {
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("me-preview");
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\necho 'me-preview {}'\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = "ME_PREVIEW_BIN=./me-preview me bundle --preview plates";
    let (rc, err) = sh(dir.path(), run, CARDS);
    assert_eq!(rc, 32, "{err}");
    assert!(
        err.contains("does not exist") && err.contains("Make it first"),
        "{err}"
    );
}
