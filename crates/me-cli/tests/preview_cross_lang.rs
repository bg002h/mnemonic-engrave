//! Cross-language preview round-trip (spec §8/§10): the REAL `me-preview` Go
//! sidecar, built from `preview/` with the crate version baked in via
//! `-ldflags -X main.version=…`, drives `me bundle --preview <dir>`. Each PUBLIC
//! plate (md1 + the mk1 chunks) must yield a non-empty SVG containing `<svg` and
//! a `<path`; the ms1 secret plate must NEVER be rendered.
//!
//! Auto-skips cleanly when the Go toolchain is unavailable (mirrors
//! `cross_lang.rs`) so the suite stays green everywhere; runs for real wherever
//! `go` is on PATH. The hermetic fake-sidecar tests in `cli.rs` already cover
//! the version-mismatch / graceful-degrade exit codes — this test stays focused
//! on the real binary round-trip.

use assert_cmd::Command;
use std::path::{Path, PathBuf};
use std::process::Command as StdCommand;

// Phase A vectors (identical to `cli.rs`): the policy card (key @0 at
// m/48h/0h/0h/2h) of the 2-chunk mk1 set, as `me bundle` takes only cards that md
// seats. The bundle also synthesizes a trailing ms1 reminder plate, which must stay un-rendered.
const MD1_48: &str = "md1pqztvyyy4qqxppcqqwrxyqrgshanw3";
const MK1_A: &str = "mk1ppzg69pqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kpcs7kp2sgck9u5j";
const MK1_B: &str =
    "mk1ppzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07txc3pmnyyd52jd";

/// The crate version the sidecar must match (env at compile time): we bake this
/// exact string into the sidecar so `me-preview --version` == `me`'s version,
/// satisfying the lockstep check `me` performs before rendering.
const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `true` iff the Go toolchain is callable.
fn go_available() -> bool {
    StdCommand::new("go").arg("version").output().is_ok()
}

/// `true` iff `ME_REQUIRE_GO=1` — CI sets this so a missing Go toolchain is a
/// HARD FAILURE (the real-sidecar round-trip must not silently no-op, F3) rather
/// than a skip. Locally-unset behavior is unchanged (skip note + pass).
fn go_required() -> bool {
    std::env::var("ME_REQUIRE_GO")
        .map(|v| v == "1")
        .unwrap_or(false)
}

/// A unique scratch directory under the system temp dir.
fn unique_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "me-preview-xlang-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The sidecar binary's platform file name.
fn sidecar_name() -> &'static str {
    if cfg!(windows) {
        "me-preview.exe"
    } else {
        "me-preview"
    }
}

/// Build the REAL sidecar from `preview/` into `dir`, with the crate version
/// baked in via `-ldflags`. Returns the directory holding the binary (so the
/// caller can put it on `me`'s discovery path).
fn build_real_sidecar(dir: &Path) {
    let preview_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../preview");
    let out = dir.join(sidecar_name());
    let status = StdCommand::new("go")
        .args(["build", "-ldflags"])
        .arg(format!("-X main.version={CRATE_VERSION}"))
        .arg("-o")
        .arg(&out)
        .arg(".")
        .current_dir(preview_dir)
        .status()
        .expect("spawn `go build` for me-preview");
    assert!(status.success(), "go build me-preview failed");
    assert!(
        out.is_file(),
        "me-preview not produced at {}",
        out.display()
    );
}

#[test]
fn real_sidecar_renders_public_plates_only() {
    if !go_available() {
        assert!(
            !go_required(),
            "ME_REQUIRE_GO=1 but `go` is not on PATH: the me-preview cross-language \
             round-trip cannot run (install Go + init the seedhammer submodule, or unset \
             ME_REQUIRE_GO)"
        );
        eprintln!("skipping cross-language preview round-trip: `go` is not on PATH");
        return;
    }

    let bindir = unique_dir("bin");
    build_real_sidecar(&bindir);
    let outdir = unique_dir("out");

    // Discovery is co-located-only + the explicit `ME_PREVIEW_BIN` opt-in (F11).
    // The `me` test binary lives in target/debug (no co-located sidecar there), so
    // point `ME_PREVIEW_BIN` at the real sidecar we just built into `bindir`.
    let assert = Command::cargo_bin("me")
        .unwrap()
        .env("ME_PREVIEW_BIN", bindir.join(sidecar_name()))
        .arg("bundle")
        .arg("--preview")
        .arg(&outdir)
        .write_stdin(format!("{MD1_48}\n{MK1_A}\n{MK1_B}\n"))
        .assert()
        .success();

    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let v: serde_json::Value = serde_json::from_str(&stdout).expect("valid manifest JSON");

    // 4 plates: md1, mk1-chunk, mk1-chunk, ms1. The 3 public ones get a populated
    // `preview` path; the ms1 secret plate must NOT.
    let plates = v["plates"].as_array().expect("plates array");
    assert_eq!(plates.len(), 4, "md1 + 2 mk1 chunks + ms1 reminder");

    let mut public_svgs = 0usize;
    for p in plates {
        if p["kind"] == "ms1" {
            assert!(
                p.get("preview").is_none(),
                "ms1 secret must never be rendered: {p}"
            );
            continue;
        }
        let prev = p["preview"]
            .as_str()
            .unwrap_or_else(|| panic!("public plate missing preview: {p}"));
        assert!(prev.ends_with(".svg"), "expected an .svg path: {prev}");

        let body = std::fs::read_to_string(prev).expect("preview file readable");
        assert!(!body.is_empty(), "preview SVG must be non-empty: {prev}");
        assert!(body.contains("<svg"), "missing <svg in {prev}");
        assert!(body.contains("<path"), "missing <path in {prev}");
        public_svgs += 1;
    }
    assert_eq!(public_svgs, 3, "one populated preview per public plate");

    // On disk: exactly 3 SVGs in the output dir, none for ms1.
    let svgs_on_disk = std::fs::read_dir(&outdir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "svg").unwrap_or(false))
        .count();
    assert_eq!(
        svgs_on_disk, 3,
        "one SVG file per public plate, none for ms1"
    );

    std::fs::remove_dir_all(&bindir).ok();
    std::fs::remove_dir_all(&outdir).ok();
}

/// The version rule, through `me bundle --preview` and the real sidecar: a
/// new-format md1 and mk1 are drawn; a card of another version is refused by
/// `me` (`me-preview` checks nothing) and no drawing is written.
#[test]
fn versioning_me_bundle_preview() {
    const VECTORS: &str = include_str!("../../../testdata/version-rule.tsv");
    // The strings and the codec sentence of one vector row.
    let row = |id: &str| -> (Vec<&str>, &str) {
        let line = VECTORS
            .lines()
            .find(|l| l.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("no vector row {id}"));
        let f: Vec<&str> = line.split('\t').collect();
        (f[3].split(',').collect(), f.get(4).copied().unwrap_or(""))
    };
    if !go_available() {
        assert!(!go_required(), "ME_REQUIRE_GO=1 but `go` is not on PATH");
        eprintln!("skipping the preview version row: `go` is not on PATH");
        return;
    }

    let bindir = unique_dir("bin");
    build_real_sidecar(&bindir);
    let md = vec![MD1_48];
    // The key card of this wallet: the vector file's `mk1-ok-set` names another.
    let mk = vec![MK1_A, MK1_B];
    // `me bundle --preview` over `cards`: (exit, stdout, stderr, SVGs written).
    let bundle = |cards: &[&[&str]]| -> (i32, String, String, usize) {
        let outdir = unique_dir("out");
        let out = Command::cargo_bin("me")
            .unwrap()
            .env("ME_PREVIEW_BIN", bindir.join(sidecar_name()))
            .arg("bundle")
            .arg("--preview")
            .arg(&outdir)
            .write_stdin(cards.concat().join("\n") + "\n")
            .output()
            .unwrap();
        let svgs = std::fs::read_dir(&outdir)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().extension() == Some("svg".as_ref()))
            .count();
        std::fs::remove_dir_all(&outdir).ok();
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
            svgs,
        )
    };

    let (code, _, err, svgs) = bundle(&[&md, &mk]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(svgs, md.len() + mk.len(), "one drawing per string: {err}");

    for (id, cards) in [
        ("md1-version-2-single", [None, Some(&mk)]),
        ("mk1-version-0-set", [Some(&md), None]),
    ] {
        let (strings, sentence) = row(id);
        let [md_side, mk_side] = cards;
        let (code, out, err, svgs) =
            bundle(&[md_side.unwrap_or(&strings), mk_side.unwrap_or(&strings)]);
        assert_eq!(svgs, 0, "{id}: a drawing was written");
        assert!(out.is_empty(), "{id}: {out}");
        assert_eq!(err, format!("me: {sentence}\n"), "{id}");
        assert_eq!(code, 2, "{id}: {err}");
    }

    std::fs::remove_dir_all(&bindir).ok();
}
