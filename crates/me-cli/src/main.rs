//! `me` — convert a single md1/mk1/mt1 string to an NDEF payload (refuses ms1).

use mnemonic_engrave::seating::{Judged, Verdict};
use std::fmt::Write as _;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use clap::{CommandFactory, Parser, Subcommand};
use mnemonic_engrave::{convert, ConvertError};
use zeroize::Zeroizing;

// Diagnostics are best effort. A reader closing stderr must not change the
// command's status. Keep stdout on its separate, checked output path.
// One exception: a passphrase `me` made is no diagnostic (`show_passphrase`).
// If it cannot be written, `me sysw pack` and `me seal` exit 32 and write no
// payload.
macro_rules! eprint {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = write!(std::io::stderr().lock(), $($arg)*);
    }};
}

macro_rules! eprintln {
    () => { eprint!("\n") };
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr().lock(), $($arg)*);
    }};
}

mod gui_schema;
mod process_hardening;
mod stdout_out;
mod zero_free;

/// Diagnostic only on public-input surfaces. Do not reproduce a rejected
/// line or retain a lowercase copy of a possible seed.
fn possible_secret(line: &str) -> bool {
    let line = line.trim();
    let head = line.split_ascii_whitespace().next().unwrap_or_default();
    (head.len() >= 45
        && head.as_bytes()[..2].eq_ignore_ascii_case(b"ms")
        && head.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'?'))
        || argv_word_window(line)
}

fn warn_possible_secret() {
    eprintln!("me: possible SECRET seed or share. Only public card strings belong here. Keep this input private.");
}

/// An `ms1` keeps its own refusal; the card faults are not asked about it.
fn is_ms(s: &str) -> bool {
    use mnemonic_engrave::classify::{classify, Format};
    matches!(classify(s), Ok(Format::Ms))
}

/// `println!` for stdout, through the one checked writer (FIX_me_output_integrity
/// S1): a failed write never panics and never reads as success.
macro_rules! outln {
    () => {
        $crate::stdout_out::write(b"\n")
    };
    ($($arg:tt)*) => {
        $crate::stdout_out::write(format!("{}\n", format_args!($($arg)*)).as_bytes())
    };
}

/// Prepare wallet backups and signed transactions for a SeedHammer II.
///
/// `me sysw pack` builds the payload the machine engraves — from `mt1`
/// strings or a `tx:` transaction record. With no subcommand, `me` is the
/// NFC converter: it turns one public constellation string (`md1`, `mk1` or
/// `mt1`) into an NDEF payload, reading it from stdin or `--in`. Refuses
/// secret `ms1`.
#[derive(Parser)]
#[command(name = "me", version, about, after_help = mnemonic_engrave::io::exit::HELP_LEGEND)]
struct Cli {
    /// Read the input string from this file instead of stdin. `-` reads stdin; a file named `-` is `./-`.
    #[arg(long, value_name = "FILE")]
    r#in: Option<PathBuf>,
    /// Write the NDEF bytes to this file (default: --stdout off => requires --out or an encoding flag). `-` is no file, as if --out were not given. A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Write raw NDEF bytes to stdout.
    #[arg(long, conflicts_with_all = ["hex", "base64"])]
    stdout: bool,
    /// Print the NDEF bytes as hex on stdout.
    #[arg(long, conflicts_with_all = ["base64"])]
    hex: bool,
    /// Print the NDEF bytes as base64 on stdout.
    #[arg(long, conflicts_with_all = ["hex"])]
    base64: bool,
    /// On success, echo the validated md1/mk1/mt1 string to stderr (for pasting
    /// into a phone NFC-writer app). Off by default.
    #[arg(long)]
    echo: bool,
    /// Proceed even though stdout is a world-readable file (F-244).
    ///
    /// NDEF bytes embed md1/mk1 material, so on a multi-user host their at-rest
    /// copies must not be world- or group-readable -- the same rule `--out`
    /// already enforces by creating at 0600. Prefer `--out`.
    #[arg(long)]
    allow_world_readable: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

/// R11's per-verb line: each verb's help states only the bits that verb can
/// set. 64 (usage) and 101 (internal) can end any verb, and the full legend is
/// at the end of `me --help`.
const HELP_ACCEPT_COIN_TYPE: &str = "Go on when an origin path's coin type (0h or 1h) disagrees \
with its key or the network; the output is for the run's network, every path is kept as written, \
and a warning is printed each time";
const HELP_ACCEPT_COIN_TYPE_BUNDLE: &str = "Go on when the coin type (0h or 1h) of an mk1 card's \
path disagrees with its key; every path is kept as written, and a warning is printed each time. It \
does not lift the refusal of cards that do not restore a wallet together, such as an md1 card and \
an mk1 card with different coin types";
const EXIT_BUNDLE: &str = "Exit status: 0 = done. 64 = bad command line. 101 = internal error. \
Otherwise the sum of: 2 an input is invalid; 8 refused (a network mismatch, md1 and \
mk1 cards that conflict, more than one md1 card, an md1 card that md restores no wallet from, unsafe output, manifest over a plate preview, a preview directory already holding plates); 32 a file, stdout or \
the preview sidecar failed. Full legend: me --help.";
const EXIT_SEAL: &str = "Exit status: 0 = done. 64 = bad command line. 101 = internal error. \
Otherwise the sum of: 2 an input is invalid; 8 refused (a secret on the command line, seed \
material without --seal-secret, an --out that is the --in file); 32 a file failed. Full legend: me --help.";
const EXIT_HASH: &str = "Exit status: 0 = done. 64 = bad command line. Otherwise the sum of: 2 an \
input is invalid; 32 stdout failed. Full legend: me --help.";
const EXIT_PACK: &str = "Exit status: 0 = done. 64 = bad command line. 101 = internal error. \
Otherwise the sum of: 1 --expect said no; 2 an input is invalid, or an mt1 set or a transaction \
is not whole or not fully signed; 8 refused (a secret or bearer \
record on the command line, unsafe output, --as not given, a network mismatch, \
--expect descriptor,cosigner with cards that do not restore a wallet together or with more than \
one md1 card or with one that md restores no wallet from, \
a preimage, a digest-shaped phrase, a pass: record with a space at an end or outside \
1 to 100 printable ASCII characters); 32 a file, stdout or the prompt failed. Full \
legend: me --help.";
const EXIT_WIPE: &str = "Exit status: 0 = done. 64 = bad command line. Otherwise the sum of: 8 \
refused (unsafe output); 32 a file or stdout failed. Full legend: me --help.";
const EXIT_NDEF: &str = "Exit status: 0 = done. 64 = bad command line. 101 = internal error. Otherwise the sum of: 2 an input is invalid or is ms1; 8 refused (unsafe output); 32 a file or stdout failed. Full legend: me --help.";
const EXIT_SHOW: &str =
    "Exit status: 0 = done. 64 = bad command line. Otherwise the sum of: 2 the \
container is invalid; 32 the file or stdout failed. Full legend: me --help.";

#[derive(Subcommand)]
enum Command {
    /// Convert one public md1/mk1/mt1 string to an NFC NDEF payload (what bare `me` does).
    ///
    /// `me ndef` and bare `me` are the same verb: every converter option means
    /// the same after either spelling. Reads the string from stdin or `--in`;
    /// refuses secret `ms1`. Exactly one output mode is required.
    #[command(after_help = EXIT_NDEF)]
    Ndef {
        /// Read the input string from this file instead of stdin. `-` reads stdin; a file named `-` is `./-`.
        #[arg(long, value_name = "FILE")]
        r#in: Option<PathBuf>,
        /// Write the NDEF bytes to this file (default: --stdout off => requires --out or an encoding flag). `-` is no file, as if --out were not given. A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// Write raw NDEF bytes to stdout.
        #[arg(long, conflicts_with_all = ["hex", "base64", "out"])]
        stdout: bool,
        /// Print the NDEF bytes as hex on stdout.
        #[arg(long, conflicts_with_all = ["base64", "out"])]
        hex: bool,
        /// Print the NDEF bytes as base64 on stdout.
        #[arg(long, conflicts_with_all = ["hex", "out"])]
        base64: bool,
        /// On success, echo the validated md1/mk1/mt1 string to stderr (for pasting
        /// into a phone NFC-writer app). Off by default.
        #[arg(long)]
        echo: bool,
        /// Proceed even though stdout is a world-readable file (F-244).
        ///
        /// NDEF bytes embed md1/mk1 material, so on a multi-user host their at-rest
        /// copies must not be world- or group-readable -- the same rule `--out`
        /// already enforces by creating at 0600. Prefer `--out`.
        #[arg(long)]
        allow_world_readable: bool,
    },

    /// Print this CLI's flag surface as one line of JSON, for mnemonic-gui.
    #[command(name = "gui-schema", hide = true)]
    GuiSchema,

    /// Validate a wallet backup's public strings and emit a plate manifest + checklist.
    ///
    /// One wallet at a time: two or more different md1 cards are refused (exit 8), because the
    /// cards cannot show which key card is of which wallet. Run it once for each md1 card.
    #[command(after_help = EXIT_BUNDLE)]
    Bundle {
        /// Read newline-separated public strings from this file instead of stdin. `-` reads stdin; a file named `-` is `./-`.
        #[arg(long, value_name = "FILE")]
        r#in: Option<PathBuf>,
        /// Write the manifest JSON to FILE. Use - for stdout (the default) or ./- for a file named -. A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.
        #[arg(long, value_name = "FILE")]
        manifest: Option<PathBuf>,
        /// Render each public plate to an image in this directory via the
        /// `me-preview` sidecar. The sidecar is discovered only alongside the `me`
        /// executable (release archives ship them together) — `$PATH` is not
        /// searched. For a non-standard install, point at it explicitly with
        /// `ME_PREVIEW_BIN=/path/to/me-preview`. If no sidecar is found, previews
        /// are skipped (a note is printed) and the manifest is still emitted.
        #[arg(long, value_name = "DIR")]
        preview: Option<PathBuf>,
        /// With --preview, render PNG instead of SVG.
        #[arg(long, requires = "preview")]
        png: bool,
        #[arg(long, help = HELP_ACCEPT_COIN_TYPE_BUNDLE)]
        accept_coin_type_mismatch: bool,
    },

    /// Build, inspect or overwrite a SYSTEMWIDE payload — the flash image a
    /// SeedHammer II engraves a transaction or a wallet backup from.
    ///
    /// A different container from `seal`, in a different flash region, read by
    /// a different set of programs — see design/SPEC_systemwide_payloads.md.
    /// The two surfaces are kept apart on purpose: no invocation should be able
    /// to produce a systemwide container while the operator believes they are
    /// producing a Sealed Payload one.
    Sysw {
        #[command(subcommand)]
        cmd: SyswCmd,
    },

    /// Encrypt a payload for delivery to SeedHammer II flash.
    ///
    /// The passphrase is GENERATED and printed to STDERR — write it down and
    /// store it apart from the machine. There is deliberately no way to supply
    /// your own: total strength is the passphrase plus about 20 bits from the
    /// KDF, and a memorable passphrase does not survive an offline attack on a
    /// stolen machine.
    #[command(after_help = EXIT_SEAL)]
    Seal {
        /// Records to ENCRYPT, on argv. Kept for FIXTURES AND TESTS only.
        ///
        /// argv is a public channel: /proc/<pid>/cmdline is world-readable
        /// without hidepid, `ps` shows it, and a shell records it in history
        /// that outlives the machine. Prefer --in or stdin for anything real;
        /// a seed passed here is refused unless --allow-argv-secret is given,
        /// and it cannot be un-leaked (F-102).
        payload: Vec<String>,

        /// Read newline-separated records to ENCRYPT from this file, or from
        /// stdin when neither this nor argv records are given. `-` reads stdin; a file named `-` is `./-`.
        ///
        /// This is the private channel the other subcommands already use, and
        /// the one to use for real seed material. Read into a Zeroizing buffer.
        #[arg(long = "in")]
        in_path: Option<PathBuf>,

        /// Records to carry in the CLEAR. Authenticated via the AAD when
        /// something is also encrypted; unauthenticated otherwise. Never an
        /// ms1 or a BIP-39 mnemonic.
        #[arg(long = "plaintext")]
        plaintext: Vec<String>,

        /// Write the UF2 to a file (required, created with mode 0600).
        /// Give --out FILE before or after seal. The UF2 never goes to stdout,
        /// so --out - is refused (exit 64).
        /// A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.
        #[arg(long)]
        out: Option<PathBuf>,

        /// Required to encrypt seed material — an ms1 record or a BIP-39
        /// mnemonic. A best-effort guard so it never happens by accident, not a
        /// security boundary (§9, §12 item 6).
        #[arg(long)]
        seal_secret: bool,

        /// Proceed even though a secret or bearer record was passed on argv, if it
        /// is written exactly as `sysw pack` takes it and given on its own, not as an
        /// option's value.
        ///
        /// **Declared here because the pre-parser argv guard covers `seal`
        /// too**, and the `payload` positional above is a DELIBERATELY retained
        /// channel — "Kept for FIXTURES AND TESTS only" — with a follow-up
        /// number already attached to it (F-102). Guarding the surface without
        /// offering the override would delete a documented path rather than
        /// gate it; this is the same explicit opt-in `sysw pack` uses, applied
        /// to the sibling surface with the same shape.
        ///
        /// **It is NOT `--seal-secret`, and the two do not substitute.**
        /// `--seal-secret` says *encrypting seed material is what I meant*;
        /// this one says *argv is safe where I am*. A fixture run on an
        /// air-gapped box needs both, and each still refuses on its own.
        ///
        /// Consumed by the guard, which reads raw argv before `Cli::parse()` —
        /// so clap's only job here is to ACCEPT the flag rather than reject it
        /// as unexpected and echo the record it precedes.
        #[arg(long)]
        allow_argv_secret: bool,

        /// PBKDF2 iterations. 300,000 = 30.9 s on device, from the measured
        /// 9,715 iters/sec (§7.1, measured 2026-08-07 on real RP2350).
        #[arg(long, default_value_t = 300_000)]
        iterations: u32,
    },

    /// Re-derive the §6.6 public-data hash from your own cards.
    ///
    /// No passphrase, no seal operation, no original file — so the expected
    /// value can be regenerated months later and compared against what the
    /// device displays.
    ///
    /// It is for a `me seal` payload. For a `me sysw pack` payload the device
    /// shows another number, the digest `me sysw show <FILE>` prints.
    #[command(after_help = EXIT_HASH)]
    Hash {
        /// The public records, in order.
        records: Vec<String>,
        /// The payload was sealed (carries an encrypted section).
        #[arg(long, conflicts_with = "unsealed")]
        sealed: bool,
        /// The payload carries no encrypted section.
        #[arg(long)]
        unsealed: bool,
    },
}

#[derive(Subcommand)]
enum SyswCmd {
    /// Build the systemwide container: a `tx:` record (from `mt encode --qr`) becomes QR plates, `mt1` strings (from `mt encode`) become transaction TEXT plates.
    ///
    /// **That first line carries the route on purpose (F-251).** Clap renders
    /// the first LINE for `-h` and the whole comment for `--help`. The routing
    /// sentence used to sit four paragraphs down, so an operator holding a
    /// `tx:` record and typing `-h` — which is what they type — never saw the
    /// one line that told them where they were. Being first is the fix; the
    /// short/long split itself is a sound convention and was not the defect.
    ///
    /// A record is a BIP-39 mnemonic, an md1/mk1/mr1/ms1/mt1 string, or one of the
    /// prefixed forms — which carry their bodies as LOWERCASE HEX.
    ///
    /// `text:<hex of the UTF-8 bytes>` is free text.
    ///
    /// `pass:<hex of the UTF-8 bytes>` is a BIP-39 passphrase.
    ///
    /// `tx:<hex of the raw signed transaction>` feeds the device's QR
    /// engraving path — produce it with `mt encode --qr`, which
    /// checks the bytes parse AND that every input carries a signature. `me`
    /// consumes constellation strings; it manufactures none of them.
    ///
    /// `parent:<hex of a transaction without its witnesses>` is no plate. It proves to
    /// the device that an empty input spends a pay-to-anchor output of that transaction
    /// and needs no signature. `--parent` makes it from a file.
    ///
    /// `key:<hex of "[fingerprint/path]xpub">`,
    /// `hash:[<kind>:]<lowercase hex>` and
    /// `now:<hex of "<seconds>[,<height>]">` feed the SeedHammer II's Wallet
    /// Policy composer: a cosigner key for seating, a hashlock digest, and the
    /// pack time (a lower bound the device echoes beside a time lock;
    /// appended for you when a `key:`/`hash:` record is present — see
    /// `--now`/`--no-now`).
    ///
    /// A `hash:` record's KIND is which hash the SCRIPT commits to: omit it for
    /// `sha256` (64 hex, the form every shipped device reads), or write
    /// `hash:hash256:` (64 hex), `hash:ripemd160:` or `hash:hash160:` (40 hex).
    /// An explicit `hash:sha256:` is accepted and normalised to the bare form.
    ///
    /// **Never strip a kind tag to make a record parse.** An untagged record is
    /// read as `sha256`, and a `hash256` digest is also 64 hex, so stripping
    /// that one succeeds SILENTLY and commits the payload to a different digest
    /// than the wallet. A device whose firmware has no hashlock-kind support
    /// counts a tagged record as "not understood" and builds no hashlock path
    /// from it — that is the fail-closed behaviour, not a reason to reshape it.
    ///
    /// **That is a different axis from a `phrase:` record's METHOD**, which is
    /// how a preimage was derived from a phrase. They share the token `sha256`
    /// and mean different things, so name both or neither.
    ///
    /// `phrase:<hex of "<method>,<phrase>">` is a hashlock PHRASE and the method
    /// that derives its preimage — `hardened` or `sha256` — cut on the FIRST
    /// comma, so a space after the comma is part of the phrase and derives a
    /// different preimage. It is SECRET and BEARER: it is admitted only with
    /// `--pack-preimage`. Use `--in` or stdin. The argv guard refuses this
    /// record on the command line unless you pass `--allow-argv-secret`. No verb emits one, so this help is
    /// the producer.
    ///
    /// mt1 strings (from `mt encode`) feed its transaction TEXT plates; pack
    /// the COMPLETE set of FULL strings — never `--elide-prefix` output, whose
    /// shortened lines are not self-verifying and are refused here — or
    /// nothing is written (exit 2).
    ///
    /// To encode one: `printf '%s' 'correct horse battery staple' | xxd -p | tr -d '\n'`
    ///
    /// The prefixes are RESERVED (spec §5.3.1): a body that is not valid
    /// lowercase hex is refused rather than quietly engraved as free text.
    /// Records are engraved verbatim and the record separator is LF, so a body
    /// carrying spaces or newlines would turn a scratch on the operator's only
    /// copy into silently-absorbed damage.
    #[command(after_help = EXIT_PACK)]
    Pack {
        /// Records, on argv. As with `seal`, argv is a PUBLIC channel — prefer
        /// --in or stdin for anything real. A `tx:` record here is REFUSED
        /// outright: a raw transaction is a BEARER instrument.
        ///
        /// `text:`/`pass:` bodies are lowercase hex — see the command help.
        records: Vec<String>,
        /// Read newline-separated records from this file instead of argv. `-` reads stdin; a file named `-` is `./-`.
        ///
        /// Blank lines are skipped, so a record's index is its position among
        /// the NON-blank lines, not its line number.
        ///
        /// With neither this nor argv records, the same newline-separated form
        /// is read from STDIN — so `mt encode … | me sysw pack …` works.
        #[arg(long, value_name = "FILE")]
        r#in: Option<std::path::PathBuf>,
        /// The transaction that made a pay-to-anchor output which a payment here spends:
        /// a file with its raw hex, signed or not. Repeatable.
        ///
        /// Such an input is empty and needs no signature, which looks like an input
        /// that nobody signed. `me` compares the id of this transaction with the one
        /// that the input names, and adds it to the payload as a `parent:` record
        /// without its witnesses. The device compares them again. Nothing is cut from it.
        #[arg(long, value_name = "FILE")]
        parent: Vec<std::path::PathBuf>,
        /// Write the blob here instead of stdout. `-` is stdout, as if --out were not given. A file that is the --in file or a --parent file is refused (exit 8); replacing a file prints `me: replaced FILE`.
        #[arg(long, value_name = "FILE")]
        out: Option<std::path::PathBuf>,
        /// Generate a passphrase of N words (2..=24).
        #[arg(long, value_name = "N", conflicts_with_all = ["passphrase_ask", "no_passphrase"])]
        passphrase_words: Option<usize>,
        /// Prompt for a passphrase on the terminal, twice: at most 24 BIP-39 words.
        ///
        /// Never argv and never an environment variable: argv is world-readable
        /// via /proc and lands in shell history that outlives the machine.
        #[arg(long, conflicts_with = "no_passphrase")]
        passphrase_ask: bool,
        /// No passphrase — the plaintext variant.
        #[arg(long)]
        no_passphrase: bool,
        /// Accepted and ignored. `me` warns rather than refusing (spec §13 D3);
        /// kept so existing invocations keep working.
        #[arg(long)]
        allow_weak: bool,
        /// Admit a hashlock PREIMAGE into this payload: an ms1 kind-0x03 plate
        /// string, or a `phrase:` record carrying a hashlock phrase and its
        /// method.
        ///
        /// Both are BEARER material -- whoever holds the preimage can spend any
        /// key-less hashlock path it unlocks -- so admission is explicit,
        /// exactly as `--seal-secret` makes encrypting seed material explicit.
        /// It is NOT `--seal-secret` and the two do not substitute.
        ///
        /// It gates ADMISSION, never CLASSIFICATION: `me` calls a preimage a
        /// preimage either way, which is why the payload still SEALS by default
        /// and why the device's vendored class corpus carries one answer per
        /// row.
        #[arg(long)]
        pack_preimage: bool,
        /// Confirm a `phrase:` record whose phrase LOOKS LIKE a digest in hex
        /// (F-677, the same flag as `ms hashlock`'s F-539).
        ///
        /// A phrase of exactly 40 or 64 hex characters is very likely a digest
        /// someone means to commit to, not a phrase they mean to hash -- and
        /// hashing it commits the wallet to the ASCII of the digest instead, a
        /// preimage they do not hold. Without this flag that case WARNS AND
        /// STOPS; with it, it proceeds.
        ///
        /// It is not a refusal: an operator who really chose an all-hex phrase
        /// can still use it (operator ruling 2026-09-16). What they cannot do is
        /// walk into it silently.
        #[arg(long)]
        phrase_looks_like_digest_ok: bool,
        /// Take the passphrase of a `pass:` record exactly as given, also when
        /// it begins or ends with a space.
        ///
        /// Without it such a record is refused (exit 8): nobody can see that
        /// space on paper or on a screen, and the passphrase without it opens
        /// another wallet. A passphrase outside 1 to 100 printable ASCII
        /// characters is refused with or without this flag. It says nothing about
        /// the passphrase that seals this payload.
        #[arg(long)]
        passphrase_exact: bool,
        /// Append the pack time as a trailing `now:` record to THIS payload even
        /// though it holds no `key:`/`hash:` record. By default `pack` appends
        /// `now:<hex of unix seconds>` as the LAST record only when the records
        /// include a composer-only record (`key:` or `hash:`) and no `now:` of
        /// their own, so a Wallet Policy build gets a lower bound on the present
        /// beside a time lock (SPEC_wallet_policy_composer.md §6a) while every
        /// other program's payload packs exactly as before.
        #[arg(long, conflicts_with = "no_now")]
        now: bool,
        /// Never append the pack time, even when a `key:`/`hash:` record is
        /// present. A fixture whose output must be a pure function of its inputs
        /// passes this.
        #[arg(long)]
        no_now: bool,
        /// Refuse unless the container holds every kind listed here —
        /// comma-separated: descriptor, cosigner, transaction, mnemonic,
        /// secret.
        ///
        /// **§6g.** A backup can be silently incomplete: `mk encode` refuses,
        /// the pipeline carries on, and `me sysw pack` builds a container from
        /// the `md1` records alone at exit 0. A plate is then cut from a wallet
        /// nobody can restore. `--expect descriptor,cosigner` turns that into a
        /// failed check (exit 1, "a check said no"), and nothing is written.
        ///
        /// It checks COMPLETENESS as well as presence: a half-transmitted
        /// `md1` or `mt1` set is present and still cannot be restored from.
        /// With both descriptor and cosigner, md1 and mk1 cards that do not
        /// restore a wallet together are refused too (exit 8), and so are two or
        /// more different md1 cards: `me` compares the cards of one wallet only.
        ///
        /// `address` and `passphrase` are deliberately not in the vocabulary —
        /// neither can ever be satisfied here, and a kind that cannot be
        /// satisfied turns a gate into a permanent refusal.
        #[arg(long, value_name = "KINDS")]
        expect: Option<String>,
        /// Proceed even though stdout is a world-readable file (F-244).
        ///
        /// `me` refuses by default: a container is BEARER, and `>` creates a
        /// file at 0644 under the usual umask. Prefer `--out`, which `me`
        /// creates owner-only.
        #[arg(long)]
        allow_world_readable: bool,
        /// Proceed even though a secret or bearer record was passed on argv, if it
        /// is written exactly as `sysw pack` takes it and given on its own, not as an
        /// option's value (ruling 2026-08-26).
        ///
        /// argv is public — `/proc`, `ps`, and a shell history file that
        /// outlives the machine — so secret and bearer records are refused
        /// there by default. **This exists because that threat model does not
        /// bite everywhere**: a single-user air-gapped box, or an amnesic Tails
        /// session, has no other observer and no persistence. The refusal is a
        /// speed bump, not a wall.
        ///
        /// Greppable in a script on purpose, so a reviewer can find it.
        #[arg(long)]
        allow_argv_secret: bool,
        /// PBKDF2 rounds.
        #[arg(long, default_value_t = 100_000)]
        iterations: u32,
        /// Pad the container out to a full `REGION_LEN` image, ready to write at
        /// `0x10D00000`.
        ///
        /// The tail is `0xFF` — the ERASED state of NOR flash — so the result is
        /// byte-for-byte what the sector looks like with only the container
        /// written. Zero-padding would be a WRITE of 65 KiB for nothing.
        #[arg(long)]
        region: bool,
        /// How a wallet DESCRIPTOR is packed. Required whenever the input is a
        /// descriptor; there is no default and no fallback.
        ///
        /// `descriptor` is the SCANNABLE plate -- a QR of the canonical
        /// descriptor that any phone or wallet app can read. `md1` is the
        /// HAND-COPYABLE plate -- error-corrected text cards, restored by
        /// transcription. They are not interchangeable, and a path that cannot
        /// work fails NAMING the other one rather than switching to it.
        ///
        /// A key that names no path gets `/<0;1>/*` (receive and change), and
        /// a line on stderr names it. A descriptor over 653 characters fits no
        /// QR plate: `me` warns, and the device may refuse it as too large.
        ///
        /// Its presence makes the invocation SINGLE-DOCUMENT: exactly one
        /// descriptor, read whole. A multi-line BlueWallet file or a
        /// pretty-printed JSON export is one descriptor and stops being one the
        /// moment it is split into newline-separated records.
        #[arg(long = "as", value_name = "descriptor|md1")]
        r#as: Option<AsForm>,
        #[arg(long, help = HELP_ACCEPT_COIN_TYPE)]
        accept_coin_type_mismatch: bool,
    },
    /// Emit a full-region overwrite image (spec §5.5).
    #[command(after_help = EXIT_WIPE)]
    Wipe {
        /// Write the image here (0600) instead of stdout. `-` is stdout, as if --out were not given; replacing a file prints `me: replaced FILE`.
        #[arg(long, value_name = "FILE")]
        out: Option<std::path::PathBuf>,
        /// random (default), zeros, or ones. NOTE: ones is the ERASED state of
        /// NOR flash, so that region is indistinguishable from one never written.
        #[arg(long, default_value = "random")]
        fill: String,
    },
    /// Print what a container holds, and its digest.
    #[command(after_help = EXIT_SHOW)]
    Show {
        /// The container file. `-` reads stdin; a file named `-` is `./-`.
        #[arg(required_unless_present = "path_stdin")]
        file: Option<std::path::PathBuf>,
        /// Read the container's file name from stdin instead: one line, taken byte for byte (a name `-` is the file named `-`).
        #[arg(long, conflicts_with = "file")]
        path_stdin: bool,
    },
}

/// `--as`'s two values (`SPEC_descriptor_input.md` §5.1). There is no third and
/// no default: the two accept sets genuinely differ, in both directions, so an
/// automatic fallback would silently change which of two different artefacts
/// the operator engraves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AsForm {
    /// The canonical re-encoded descriptor, as one `Descriptor` record.
    Descriptor,
    /// The BIP-388 decomposition, as md1 text cards (`MdMk` records).
    Md1,
}

/// `ValueEnum` by hand, so the possible-value help can be BUILD-MARKED the same
/// way §5.1's choice block marks it.
///
/// The derive cannot: its help text comes from the doc comments above, which are
/// fixed at compile time in the wrong way — they cannot read
/// `DESCRIPTOR_PATH_SHIPPED`. The choice block's last line sends the operator to
/// `me sysw pack --help` for the comparison, so an unmarked value there loses
/// them the one fact the block was careful to give (IMPL-S1S3-adversarial-review
/// M1). Both markings are gated on the same two constants, so they cannot drift.
impl clap::ValueEnum for AsForm {
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Descriptor, Self::Md1]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        use mnemonic_engrave::descriptor::{DESCRIPTOR_PATH_SHIPPED, MD1_PATH_SHIPPED};
        const UNAVAILABLE: &str = " (not available in this build)";
        Some(match self {
            Self::Descriptor => clap::builder::PossibleValue::new("descriptor").help(format!(
                "The canonical re-encoded descriptor, as one `Descriptor` record{}",
                if DESCRIPTOR_PATH_SHIPPED {
                    ""
                } else {
                    UNAVAILABLE
                }
            )),
            Self::Md1 => clap::builder::PossibleValue::new("md1").help(format!(
                "The BIP-388 decomposition, as md1 text cards (`MdMk` records){}",
                if MD1_PATH_SHIPPED { "" } else { UNAVAILABLE }
            )),
        })
    }
}

impl From<AsForm> for mnemonic_engrave::descriptor::Form {
    fn from(f: AsForm) -> Self {
        match f {
            AsForm::Descriptor => Self::Descriptor,
            AsForm::Md1 => Self::Md1,
        }
    }
}

/// THE EXIT-CODE VOCABULARY: the constellation's
/// (`SPEC_constellation_exit_codes.md` §3), from `mnemonic-io-lib`'s `exit`
/// module, so `me` and its siblings cannot drift apart on a number.
///
/// | code | meaning | the operator's next move |
/// | --- | --- | --- |
/// | 1 | **no** -- a well-formed input did not meet a stated claim (`--expect`) | read the verdict |
/// | 2 | **invalid** -- the INPUT is wrong for this verb whatever the flags (including empty input) | fix the input |
/// | 8 | **refused** -- understood, and declined under a rule a flag, channel or destination waives (secret or bearer on argv, an unsafe destination, `--as` not given) | change how it is run |
/// | 32 | **io** -- a file, stdout, the preview sidecar or the passphrase prompt failed | fix the environment |
/// | 64 | **usage** -- the command line alone is wrong; nothing was read | fix the command line |
/// | 101 | **internal** -- a bug | report it |
///
/// Every site returns one of these BY NAME. Bare integers are what let
/// `me seal --iterations 5` and `me sysw pack --iterations 5` exit with two
/// different codes for the same typo on the same flag
/// (`tests/cli.rs::the_exit_code_vocabulary_is_one_vocabulary`). Which class a
/// failure is, is decided by the spec's ordered tests; the library errors carry
/// their own exhaustive `exit_code()` / `class()` so no variant goes
/// unclassified (R13).
const EXIT_OK: i32 = exit::OK as i32;
const EXIT_INVALID: i32 = exit::INVALID as i32;
const EXIT_REFUSED: i32 = exit::REFUSED as i32;
const EXIT_IO: i32 = exit::IO as i32;
const EXIT_USAGE: i32 = exit::USAGE as i32;
const EXIT_INTERNAL: i32 = exit::INTERNAL as i32;
/// A write the destination refused: IO (R8).
const EXIT_WRITE: i32 = stdout_out::EXIT_WRITE;
use mnemonic_engrave::io::exit;

/// `--in -` and `sysw show -`: a lone `-` is stdin (§6j J1); a file named `-`
/// is `./-`.
fn is_stdin_dash(p: &std::path::Path) -> bool {
    p.as_os_str() == "-"
}

/// `--path-stdin` (FIX_in_dash_stdin D5-D7): split at LF, remove a CR before
/// the LF, drop empty lines; exactly one line must remain and is the name,
/// byte for byte. `Err` is the message without `me: `.
fn path_stdin_name_from_bytes(bytes: &[u8]) -> Result<PathBuf, String> {
    let lines: Vec<&[u8]> = bytes
        .split(|b| *b == b'\n')
        .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
        .filter(|l| !l.is_empty())
        .collect();
    match lines.as_slice() {
        [] => Err("--path-stdin read an empty file name.".to_string()),
        [one] => path_from_name_bytes(one),
        many => Err(format!(
            "--path-stdin reads one file name; stdin held {} lines. Run one per name, for example: while IFS= read -r f; do printf '%s\\n' \"$f\" | me sysw show --path-stdin; done",
            many.len()
        )),
    }
}

#[cfg(unix)]
fn path_from_name_bytes(b: &[u8]) -> Result<PathBuf, String> {
    use std::os::unix::ffi::OsStrExt;
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(b)))
}

#[cfg(not(unix))]
fn path_from_name_bytes(b: &[u8]) -> Result<PathBuf, String> {
    std::str::from_utf8(b)
        .map(PathBuf::from)
        .map_err(|_| "--path-stdin read a file name that is not UTF-8.".to_string())
}

/// The container bytes `me sysw show` reads: FILE, `-` (stdin), or the file
/// whose name is on stdin. `Err` is (message without `me: `, exit code).
fn read_show_container(file: Option<&PathBuf>, path_stdin: bool) -> Result<Vec<u8>, (String, i32)> {
    // Raw bytes, as `std::fs::read` reads FILE: a sealed container's
    // ciphertext is not UTF-8, so not `read_to_zeroizing` / `read_stdin_raw`.
    let stdin_bytes = |what: &str| -> Result<Vec<u8>, (String, i32)> {
        stdin_hint(what, false);
        let mut v = Vec::new();
        std::io::stdin()
            .lock()
            .read_to_end(&mut v)
            .map_err(|e| (format!("cannot read stdin: {e}"), read_err_code(&e)))?;
        Ok(v)
    };
    if path_stdin {
        let name = path_stdin_name_from_bytes(&stdin_bytes("the container file name")?)
            .map_err(|m| (m, EXIT_INVALID))?;
        return std::fs::read(name).map_err(|e| {
            (
                format!("cannot read the file named on stdin: {e}"),
                read_err_code(&e),
            )
        });
    }
    match file {
        Some(f) if is_stdin_dash(f) => stdin_bytes("the container"),
        Some(f) => std::fs::read(f).map_err(|e| {
            (
                format!("cannot read the FILE argument: {e}"),
                read_err_code(&e),
            )
        }),
        // clap requires FILE unless `--path-stdin`; unreachable.
        None => Err(("no container given".to_string(), EXIT_USAGE)),
    }
}

/// A read that failed. Bytes that are not text are an INVALID input (a binary
/// file piped in by mistake); anything else is the system's, IO.
fn read_err_code(e: &std::io::Error) -> i32 {
    if e.kind() == std::io::ErrorKind::InvalidData {
        EXIT_INVALID
    } else {
        EXIT_IO
    }
}

/// The process code of a REFUSAL's set of bits. Every caller is a refusal
/// path, so an empty set (a producer that refused with no row or no unmet
/// expectation) fails closed as INTERNAL rather than exiting 0 (review N4).
fn bits_code(b: exit::Bits) -> i32 {
    if b.is_ok() {
        return EXIT_INTERNAL;
    }
    i32::from(exit::add(exit::OK, b))
}

/// me-argv-guard-misses-bip93-v1 (architect-secret-rest-1208 Q6, r1-1208 Q2):
/// an ms1 card by SHAPE, on a candidate [`argv_candidates`] has already
/// normalised: `ms1`, then only ASCII letters, digits and `?`, 45 or more in
/// all. Letters and digits rather than the bech32 set, and `?`, because BIP-93
/// repairs `b`/`i`/`o` misreads and `?` erasures (:157-159); 45 is three under
/// the shortest valid length, 48 (:179), half the six-character gap its
/// insert/deletion workflow relies on (:421), so a copy short by up to three
/// characters still has 48 as its only target. It covers what `classify` leaves out: BIP-93 secrets and
/// shares outside the ms1 profile, shares of a split, and damaged copies.
fn argv_ms1_shaped(cand: &str) -> bool {
    cand.len() >= 45
        && cand.starts_with("ms1")
        && cand[3..]
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'?')
}

/// An ms1 string inside a candidate that [`argv_ms1_shaped`] misses, found by
/// its BIP-93 checksum (architect-me-argv-residue-1208 Q2): the candidate with
/// every character other than an ASCII letter or digit dropped (`.`, `_`, `/`
/// or `*` between its groups), or the candidate from an `ms1` that only ASCII
/// letters and digits precede (`x<ms1>`, `seed<ms1>`). The checksum, not the
/// shape, because a shape read past a glued prefix refuses public xpubs (r1 Q2)
/// and one read across marks refuses `<ms1>.txt` and `<ms1>/notes`, which stay
/// readable (F-267). A `/` or `.` between a prefix and the card keeps a path
/// such as `/x/<ms1>` out of reach, as before.
fn argv_ms1_inside(cand: &str) -> bool {
    let verifies = |s: &str| ms_codec::codex32::Codex32String::from_string(s.to_string()).is_ok();
    let kept: String = cand.chars().filter(char::is_ascii_alphanumeric).collect();
    if kept.starts_with("ms1") && verifies(&kept) {
        return true;
    }
    cand.match_indices("ms1").any(|(j, _)| {
        j > 0 && cand[..j].bytes().all(|b| b.is_ascii_alphanumeric()) && verifies(&cand[j..])
    })
}

/// What [`argv_phrase_cover`] reads a text as.
enum ArgvPhrases {
    /// No phrase `sysw pack` places holds the text's list words.
    None,
    /// One phrase holds every list word of the text; the class `classify`
    /// gives it (MBG-W3).
    One(mnemonic_engrave::sysw::record::Class),
    /// No one phrase does, but two or more side by side do (MBG-W10):
    /// separate phrases, or one longer phrase with a word wrong whose parts
    /// verify.
    Several,
    /// One 24-word phrase holds every list word, and its halves are two
    /// 12-word phrases `classify` places too (MBG-W11): the words read both
    /// ways, and only the holder's backup tells which they are.
    OneOrTwo,
}

/// The BIP-39 phrases a text holds with marks around or between its words
/// (architect-me-argv-residue-1208 Q1, me-residue-w3w4-1208 Q1,
/// me-residue-indel-1208 Q1). Its runs of ASCII letters, lowercased, are read,
/// and every 12, 15, 18, 21 or 24 consecutive runs that are each a word of the
/// English list, joined by one space, go to `classify`. So `"<phrase>"`,
/// `(<phrase>).`, a comma list, a numbered list and a label off the list all
/// reach it; [`argv_card_form`] cannot carry a phrase, because it drops the
/// spaces. A window that verifies counts only when it, or windows side by
/// side, hold every run of the text that is a list word. A run off the list
/// is in no BIP-39 phrase, so it is a label MBG-W3 tells the holder to leave
/// out; a list word outside the windows may be a word of the phrase (one left
/// out, one added, a label such as `seed`), and the file MBG-W3 asks for could
/// not hold the phrase. A phrase with a word left out, added, or swapped for a
/// word off the list keeps 1 or 2 list words more or fewer than its length,
/// and lengths are 3 apart, so no window or windows side by side hold them all.
fn argv_phrase_cover(text: &str) -> ArgvPhrases {
    let (runs, listed) = argv_letter_runs(text);
    let words = listed.iter().filter(|b| **b).count();
    // Each distinct window is classified once (me-argv-candidates-cubic).
    let mut seen = std::collections::HashMap::new();
    // (start, length, class) of every window `classify` places.
    let mut placed = Vec::new();
    for n in [12usize, 15, 18, 21, 24] {
        for i in 0..(runs.len() + 1).saturating_sub(n) {
            if listed[i..i + n].iter().all(|b| *b) {
                let class = *seen
                    .entry(runs[i..i + n].join(" "))
                    .or_insert_with_key(|w| mnemonic_engrave::sysw::classify(w));
                if class.is_argv_forbidden() {
                    placed.push((i, n, class));
                }
            }
        }
    }
    // A window's runs are all list words, so it holds them all when its
    // length is their count.
    if let Some(&(i, _, class)) = placed.iter().find(|(_, n, _)| *n == words) {
        // Windows side by side holding the same words would be two or more,
        // so 24 or more words, and a window is at most 24: the only text read
        // both ways is 24 words whose halves are placed 12-word phrases
        // (architect-me-residue-24word-1208 Q1). A 12-word window at i + 12
        // lies inside this one, every list word being in it, so it is 24 long.
        let half = |at: usize| placed.iter().any(|&(j, m, _)| j == at && m == 12);
        if half(i) && half(i + 12) {
            return ArgvPhrases::OneOrTwo;
        }
        return ArgvPhrases::One(class);
    }
    // tiled[j]: windows side by side hold every list word of the first j runs.
    // One window holding them all was read above, so a tiling here has two
    // or more.
    let mut tiled = vec![false; runs.len() + 1];
    tiled[0] = true;
    for j in 1..=runs.len() {
        tiled[j] = (tiled[j - 1] && !listed[j - 1])
            || placed.iter().any(|&(i, n, _)| i + n == j && tiled[i]);
    }
    if !placed.is_empty() && tiled[runs.len()] {
        return ArgvPhrases::Several;
    }
    ArgvPhrases::None
}

/// A text's runs of ASCII letters, lowercased, and whether each is a word of
/// the English list.
fn argv_letter_runs(text: &str) -> (Vec<String>, Vec<bool>) {
    let runs: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let listed = runs
        .iter()
        .map(|w| bip39::Language::English.find_word(w).is_some())
        .collect();
    (runs, listed)
}

/// Does a token hold [`ARGV_PHRASE_RUN`] or more consecutive runs of ASCII
/// letters that are each a word of the English list, whatever their checksum
/// (architect-me-phrase-checksum-1208 Q1)? The runs are
/// [`argv_phrase_cover`]'s, so every form it reads is read here too. A
/// mistyped or damaged phrase (twelve `abandon`, one word swapped) is placed by
/// no `classify` candidate, and clap or a reader would echo it whole.
fn argv_word_window(token: &str) -> bool {
    let mut run = 0usize;
    for w in token
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
    {
        if w.len() <= 8
            && bip39::Language::English
                .find_word(&Zeroizing::new(w.to_ascii_lowercase()))
                .is_some()
        {
            run += 1;
            if run >= ARGV_PHRASE_RUN {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

/// Does a run of lowercase ASCII letters name a word of the English list: the
/// word itself, or four or more of its first letters, as a metal backup keeps
/// it (BIP-39: "it's enough to type the first four letters to unambiguously
/// identify the word")? Architect-me-phrase-residue-1208 Q1.
fn argv_names_word(run: &str) -> bool {
    let list = bip39::Language::English.word_list();
    if list.binary_search(&run).is_ok() {
        return true;
    }
    // The list is sorted, so the first word not below `run` is the only one
    // that can start with it.
    run.len() >= 4
        && list
            .get(list.partition_point(|w| *w < run))
            .is_some_and(|w| w.starts_with(run))
}

/// A phrase spread over several tokens, cut to its words' first letters, or
/// with one word off the list (architect-me-phrase-residue-1208 Q1): the
/// stretches of argv's letter runs in which every
/// [`ARGV_PHRASE_RUN`] consecutive runs hold at most one that
/// [`argv_names_word`] does not name, in argv order. Returns, for each, the
/// first and last argv positions and its runs, lowercased, one space apart.
///
/// The runs are [`argv_segments`]'s: a stretch lies inside one segment.
fn argv_near_phrases(
    argv: &[String],
    lifted: impl Fn(usize) -> bool,
) -> Vec<(usize, usize, String)> {
    let n = ARGV_PHRASE_RUN;
    let mut found = Vec::new();
    for s in &argv_segments(argv, lifted) {
        // off[k] = runs before k that name no word.
        let mut off = vec![0usize];
        for (_, w) in s {
            off.push(off[off.len() - 1] + usize::from(!argv_names_word(w)));
        }
        let near: Vec<usize> = (0..(s.len() + 1).saturating_sub(n))
            .filter(|&k| off[k + n] - off[k] <= 1)
            .collect();
        let mut rest = &near[..];
        while let Some(&a) = rest.first() {
            // Extend over every window that follows on without a gap.
            let mut b = a;
            let mut used = 1;
            for &k in &rest[1..] {
                if k != b + 1 {
                    break;
                }
                b = k;
                used += 1;
            }
            rest = &rest[used..];
            let joined = s[a..b + n]
                .iter()
                .map(|(_, w)| w.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            // A run that names no word at either end is no word of the
            // phrase (`--out p.bin`'s `bin`): the positions named start and
            // end at a run that names one.
            let named: Vec<usize> = s[a..b + n]
                .iter()
                .filter(|(_, w)| argv_names_word(w))
                .map(|(i, _)| *i)
                .collect();
            found.push((named[0], named[named.len() - 1], joined));
        }
    }
    found
}

/// argv's runs of ASCII letters, as [`argv_phrase_cover`] reads them,
/// lowercased, each with its argv position, in segments; the runs continue from
/// one token to the next. A segment ends at `me`'s leading subcommand words
/// (`bundle` and `help` are list words), at a flag (only the value after a
/// flag's first `=` is read, as for `--in=<v>`) and at a token `lifted` says
/// the override lets through as written: a phrase `sysw pack` places, beside
/// another, is two records and no segment.
fn argv_segments(argv: &[String], lifted: impl Fn(usize) -> bool) -> Vec<Vec<(usize, String)>> {
    let lead = argv_surface(argv).split(' ').count();
    let mut segments: Vec<Vec<(usize, String)>> = vec![Vec::new()];
    for (i, t) in argv.iter().enumerate().skip(lead) {
        let text = match (t.starts_with('-'), t.split_once('=')) {
            (true, Some((_, value))) => value,
            (true, None) => {
                segments.push(Vec::new());
                continue;
            }
            (false, _) if lifted(i) => {
                segments.push(Vec::new());
                continue;
            }
            (false, _) => t.as_str(),
        };
        let runs = text
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .map(|w| (i, w.to_ascii_lowercase()));
        segments.last_mut().expect("never empty").extend(runs);
    }
    segments
}

/// Which arguments are rows of one text (architect-me90-i1-1208 Q1): a phrase
/// typed as quoted rows is judged as the holder typed it, whole. In each
/// [`argv_segments`] segment the candidates are the arguments holding a list
/// word that are neither a record `classify` places as another class than a
/// BIP-39 phrase (an md1 card, a `text:` note) nor a declared option's value
/// ([`argv_option_slot`]) nor a flag token (`--name=value`). When there are two or more and they are not all
/// phrases `sysw pack` takes as written, each is a row: its words are judged
/// with its segment's (`argv_judged`, by the cross-token arm), never alone, and
/// it is no record (no `argv_refusal`, and the override does not lift it).
/// Phrases as written side by side stay records. A segment here ends, too,
/// where the override lifts a record of another class.
fn argv_rows(argv: &[String], overridden: bool) -> Vec<bool> {
    use mnemonic_engrave::sysw::{record::Class, spelling_fault};
    let class: Vec<Class> = argv
        .iter()
        .map(|t| mnemonic_engrave::sysw::classify(t))
        .collect();
    let written = |i: usize| spelling_fault(&argv[i], class[i]).is_none();
    let apart = |i: usize| {
        overridden && class[i].is_argv_forbidden() && class[i] != Class::Mnemonic && written(i)
    };
    let mut rows = vec![false; argv.len()];
    for s in argv_segments(argv, apart) {
        let mut cands: Vec<usize> = s
            .iter()
            .filter(|(_, w)| bip39::Language::English.find_word(w).is_some())
            .map(|(i, _)| *i)
            .collect();
        cands.dedup();
        cands.retain(|&i| {
            matches!(class[i], Class::Unknown | Class::Mnemonic)
                && !argv[i].starts_with('-')
                && argv_option_slot(argv, i).is_none()
        });
        let records = cands
            .iter()
            .all(|&i| class[i] == Class::Mnemonic && written(i));
        if cands.len() >= 2 && !records {
            for i in cands {
                rows[i] = true;
            }
        }
    }
    rows
}

/// The text the word-run and cross-token arms judge for argv positions
/// `first..=last` (architect-me-residue-indel-1208 Q1): every run of the
/// [`argv_segments`] segment that holds `last`, one space apart, so a word of
/// the phrase the holder typed beside the positions counts, as it does inside
/// one token. A flag's value written as the next token (`--out
/// /home/me/p.bin`) is left out for a single output filename preceding the rows or when one of its runs is off the list: it is a
/// path or a name, not words of the phrase. With the text, the first and last
/// positions to name: `first..=last` widened to every argument of the text
/// holding a list word (Q2).
fn argv_judged(
    argv: &[String],
    lifted: impl Fn(usize) -> bool,
    first: usize,
    last: usize,
) -> (usize, usize, String) {
    let value = |i: usize| {
        i > 0
            && argv[i - 1].starts_with('-')
            && !argv[i - 1].contains('=')
            && (argv_letter_runs(&argv[i]).1.contains(&false)
                || (i < last
                    && argv_option_slot(argv, i).as_deref() == Some("--out")
                    && !argv[i].contains(char::is_whitespace)))
    };
    let mut segment = argv_segments(argv, lifted)
        .into_iter()
        .find(|s| s.iter().any(|(i, _)| *i == last))
        .unwrap_or_default();
    segment.retain(|(i, _)| !value(*i));
    let listed = |w: &str| bip39::Language::English.find_word(w).is_some();
    let named = segment.iter().filter(|(_, w)| listed(w)).map(|(i, _)| *i);
    // Do not widen the reported span back over a path excluded above.
    let first = if value(first) {
        segment.first().map_or(first, |(i, _)| *i)
    } else {
        first
    };
    let lo = named.clone().min().map_or(first, |i| i.min(first));
    let hi = named.max().map_or(last, |i| i.max(last));
    let text = if segment.is_empty() {
        argv[first..=last]
            .iter()
            .map(|t| t.trim().to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        segment
            .iter()
            .map(|(_, w)| w.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    (lo, hi, text)
}

/// A candidate as a card reader would see it: whitespace, `-`, `,` and every
/// non-ASCII character (a zero-width space, NBSP) dropped, as the toolkit's
/// intake strips its group separators, then ASCII punctuation other than `?`
/// trimmed from both ends (`<card>.`, `"<card>"`).
fn argv_card_form(cand: &str) -> String {
    let kept: String = cand
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_whitespace() && *c != '-' && *c != ',')
        .collect();
    kept.trim_matches(|c: char| c.is_ascii_punctuation() && c != '?')
        .to_string()
}

/// Every string a token could plausibly BE, normalised for classification.
///
/// **`classify` neither trims nor case-folds**, so ` TX:<hex>`, `TX:<hex>` and
/// an uppercase `MS1…` all come back `Unknown` and leak — measured on 4 and 2
/// surfaces respectively. Normalising here is what makes the pre-parser guard
/// deliberately STRONGER than the donor's shipped post-parse gate, which
/// normalises for its `tx:` PREFIX arm only (F-270, fixed in the same commit).
///
/// `=`- and `:`-joined tokens are split, because `--in=<ms1>` is one argv token
/// and the secret is the right-hand half of it (`label:<ms1>` likewise).
/// Splitting on every `=` and `:` rather than the first costs nothing and
/// cannot miss a shape. Each piece also gets its [`argv_card_form`], and so
/// does its tail from each later word on, so a grouped, punctuated or labelled
/// card reaches `classify` and [`argv_ms1_shaped`] whole.
fn argv_candidates<T>(token: &str, mut check: impl FnMut(&str) -> Option<T>) -> Option<T> {
    let norm = |s: &str| s.trim().to_ascii_lowercase();
    let mut pieces = vec![token];
    if token.contains('=') {
        pieces.extend(token.split('='));
    }
    // `:` inside each piece, after `=`, so `pass:<hex>` stays whole too.
    for i in 0..pieces.len() {
        if pieces[i].contains(':') {
            let more: Vec<&str> = pieces[i].split(':').collect();
            pieces.extend(more);
        }
    }
    // Only the first match matters. Visit one form at a time: retaining all
    // word tails takes quadratic space and comparing each to every previous
    // tail can take cubic time. Repeated forms have the same answer.
    for c in pieces.iter().map(|p| norm(p)) {
        if let Some(found) = check(&c) {
            return Some(found);
        }
        let card = argv_card_form(&c);
        if card != c {
            if let Some(found) = check(&card) {
                return Some(found);
            }
        }
        for (i, ch) in c.char_indices() {
            if !ch.is_whitespace() && c[..i].ends_with(char::is_whitespace) {
                if let Some(found) = check(&argv_card_form(&c[i..])) {
                    return Some(found);
                }
            }
        }
    }
    None
}

/// Is this argv asking for `--allow-argv-secret`, **on a surface that declares
/// it**?
///
/// **The override's own parse has to run here too** (round-9 I-3): otherwise it
/// cannot be honoured without parsing the very argv the guard exists to protect.
///
/// **And it binds only where the flag is DECLARED** (round-11 M-2). `me`
/// declares `allow_argv_secret` on `sysw pack` and `seal` — so on `me`, `bundle`, `sysw show`, `sysw wipe` and the helps
/// the guard refuses even when argv carries the flag. Today those surfaces make
/// clap reject it as an unexpected argument at exit 64 (usage); the guard reaching its
/// answer first is the point of §6d's ordering.
fn argv_override_applies(argv: &[String]) -> bool {
    if !argv.iter().any(|t| t == "--allow-argv-secret") {
        return false;
    }
    // The surface is the LITERAL leading tokens at argv[1..]. It is NOT "the
    // leading run of non-flag tokens" -- that reading let a FLAG VALUE spoof the
    // surface, because filtering out `-`-prefixed tokens keeps the value that
    // follows one: `me --out seal <ms1> --allow-argv-secret` presented `seal` as
    // the surface and granted the override on bare `me`, which does not declare
    // the flag, after which clap echoed the whole secret (pre-publish review,
    // Minor 1).
    //
    // Reading argv[1..] literally is also the smaller parse, and it is the one
    // that matches how clap resolves a subcommand: the words come first.
    let words: Vec<&str> = argv.iter().skip(1).map(String::as_str).collect();
    // The two surfaces that DECLARE the flag. `sysw pack` and `seal` are the
    // only ones whose positionals are records the operator may legitimately
    // intend to be secret; everywhere else an argv-forbidden token is an
    // accident, and there is nothing to opt into.
    matches!(words.first().copied(), Some("seal"))
        || (words.len() >= 2 && words[0] == "sysw" && words[1] == "pack")
}

/// The option whose value argument `i` is, on the two surfaces that declare
/// `--allow-argv-secret` (the literal leading words, as in
/// [`argv_override_applies`]): the token before it is, exactly, a long option of
/// that subcommand which takes a value, and no `--` came first. Read from the
/// declared command, so an option added later is covered. Its declared name.
fn argv_option_slot(argv: &[String], i: usize) -> Option<String> {
    let cmd = Cli::command();
    let (leaf, start) = match argv.get(1..).unwrap_or_default() {
        [s, ..] if s == "seal" => (cmd.find_subcommand("seal")?, 2),
        [s, p, ..] if s == "sysw" && p == "pack" => {
            (cmd.find_subcommand("sysw")?.find_subcommand("pack")?, 3)
        }
        _ => return None,
    };
    if i <= start || argv[start..i].iter().any(|t| t == "--") {
        return None;
    }
    let name = argv[i - 1].strip_prefix("--")?;
    let declared = leaf
        .get_arguments()
        .find(|a| a.get_long() == Some(name) && a.get_action().takes_values())?
        .get_long()?;
    Some(format!("--{declared}"))
}

/// The command that takes a record of `class` from a file. `me seal` places
/// only an ms1 seed and a BIP-39 phrase; every other class goes into a `me sysw
/// pack` payload, whichever verb was typed, and a hashlock preimage only with
/// its flag. So the printed command runs as printed.
fn private_record_command(
    argv: &[String],
    class: mnemonic_engrave::sysw::record::Class,
) -> &'static str {
    use mnemonic_engrave::sysw::record::Class as C;
    match class {
        C::Preimage | C::Phrase => "me sysw pack --pack-preimage --in records.txt --out p.bin",
        C::Mnemonic | C::Codex32Secret if argv.get(1).is_some_and(|v| v == "seal") => {
            "me seal --seal-secret --in records.txt --out sealed.uf2"
        }
        _ => "me sysw pack --in records.txt --out p.bin",
    }
}

/// The refusal for a record `classify` places as written, given as an option's
/// value on a surface that declares `--allow-argv-secret` (MBG-W5,
/// architect-me-flag-slot-1208 Q1), with or without the override. The override
/// lifts only a record given on its own: lifted, the value reached a reader or
/// clap, which echoed it, or named a file after it; and `argv_refusal`'s
/// "proceeds" would not hold for it. `flag` is the declared name, never argv.
fn argv_refusal_option_value(
    argv: &[String],
    subject: &str,
    class: mnemonic_engrave::sysw::record::Class,
    flag: &str,
) -> String {
    let what = argv_forbidden_what(class);
    let command = private_record_command(argv, class);
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} {what}.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         It was given as the value of `{flag}`, and `--allow-argv-secret` lifts \
         only a record given on its own, never an option's value, so it does not \
         lift this refusal. Write the record alone on a line of a file and pass \
         the file:\n      \
         \x20   {command}\n\n      \
         {purge}"
    )
}

/// The words of the invocation: `me`, plus the subcommand words that led it.
///
/// **The history steps search for the COMMAND, never for the secret** — typing
/// the secret is how an operator puts it into history a second time — so this has
/// to name the invocation without reproducing any of it.
///
/// **The words come from an ALLOWLIST, and that is the whole safety argument.**
/// Deriving them instead — "leading tokens that classify as `Unknown`" — would
/// admit a TRUNCATED or otherwise unparseable secret into the pattern, since
/// `Unknown` is exactly what a near-miss returns. An allowlist of `me`'s own
/// nine subcommand words cannot carry material at all.
///
/// The bare `me` surface yields `"me"` alone, and the person searches for that.
fn argv_surface(argv: &[String]) -> String {
    const SUBCOMMANDS: [&str; 9] = [
        "bundle", "sysw", "seal", "hash", "help", "pack", "wipe", "show", "ndef",
    ];

    let mut s = String::from("me");
    for t in argv.iter().skip(1).take(2) {
        if !SUBCOMMANDS.contains(&t.as_str()) {
            break;
        }
        s.push(' ');
        s.push_str(t);
    }
    s
}

/// The refusal text, shared by the single-token and the unquoted-run shapes.
/// `subject` names the position(s) and ends in the verb; `what` names the material.
fn argv_refusal(
    argv: &[String],
    subject: &str,
    class: mnemonic_engrave::sysw::record::Class,
) -> String {
    use mnemonic_engrave::sysw::record::Class as C;
    let what = argv_forbidden_what(class);
    let command = private_record_command(argv, class);
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    let seal = argv.get(1).is_some_and(|v| v == "seal");
    let pack = argv.get(1).is_some_and(|v| v == "sysw") && argv.get(2).is_some_and(|v| v == "pack");
    let override_note = match class {
        _ if !seal && !pack => "No `--allow-argv-secret` override is available here. That flag is declared on `sysw pack` and `seal` alone.",
        C::Preimage | C::Phrase => "Only on a private test system, `me sysw pack --pack-preimage --allow-argv-secret` proceeds.",
        C::Mnemonic | C::Codex32Secret if seal => "Only on a private test system, `me seal --seal-secret --allow-argv-secret` proceeds.",
        _ => "Only on a private test system, `me sysw pack --allow-argv-secret` proceeds.",
    };
    format!(
        "{subject} {what}.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         Use a private channel instead:\n      \
         \x20   {command}\n\n      \
         {purge}\n      \
         {override_note}"
    )
}

/// The refusal for an ms1 token only [`argv_ms1_shaped`] catches (MBG-W2,
/// architect-me-bip93-r1-1208 Q1). `argv_refusal`'s remedies cannot be
/// printed for it: `classify` does not place it, so `sysw pack` and `seal`
/// refuse it from a file too, and `--allow-argv-secret` does not lift it.
///
/// A file name can have the shape too (Q1 of review H68). Its path is not
/// refused when a folder stands before it, so the refusal says so, but only
/// where it helps: not for a string whose checksum verifies, and not for a name
/// its folder does not lift (`my ms1…`, read again from each word on).
fn argv_refusal_ms1_shaped(argv: &[String], i: usize) -> String {
    let token = argv[i].as_str();
    let value = match token.split_once('=') {
        Some((flag, v)) if flag.starts_with("--") => v,
        _ => token,
    };
    let caught = |c: &str| (argv_ms1_shaped(c) || argv_ms1_inside(c)).then_some(());
    let is_card = argv_candidates(token, |c| argv_ms1_inside(c).then_some(())).is_some();
    let hint = if is_card || argv_candidates(&format!("/f/{value}"), caught).is_some() {
        ""
    } else {
        "If it is the name of a file, give the file's full path, with its folder in \
         front: /home/me/cards/NAME.\n\n      "
    };
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "argument {i} on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET \
         key material -- an ms1 string (a codex32 secret or share, or a damaged copy of \
         one). A secret, or enough of its shares, can spend everything derived from it, \
         forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         No `me` command takes this string, by any channel: `me sysw pack` and \
         `me seal` place only constellation `ms1` records, and `me`, `me ndef` \
         and `me bundle` refuse every `ms1`. `--allow-argv-secret` does not lift \
         this refusal. Keep it off argv.\n\n      \
         {hint}{purge}"
    )
}

/// The refusal for a token whose material `classify` places only after
/// [`argv_candidates`] normalised it (MBG-W3, architect-me-bip93-r2-1208 Q1):
/// grouped, labelled, quoted, punctuated, padded, mis-spaced or uppercase;
/// and for an unquoted run of phrase words (architect-me-argv-residue-1208 Q3).
/// `sysw pack` stores a record exactly as given and reads `--in` lines the same way, so
/// `argv_refusal`'s remedies fail as printed for it, and `--allow-argv-secret`
/// does not lift it. `subject` names the position(s) and ends in the verb.
fn argv_refusal_unplaced(
    argv: &[String],
    subject: &str,
    class: mnemonic_engrave::sysw::record::Class,
) -> String {
    let what = argv_forbidden_what(class);
    let command = private_record_command(argv, class);
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    let scope = if argv.get(1).is_some_and(|v| v == "seal")
        || (argv.get(1).is_some_and(|v| v == "sysw") && argv.get(2).is_some_and(|v| v == "pack"))
    {
        ""
    } else {
        "This command has no override. The following advice applies to sysw pack only. "
    };
    format!(
        "{subject} {what}.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         {scope}As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` \
         does not lift this refusal. Write the record alone on a line of a \
         file, in lowercase, with nothing added around it (keep a record prefix such as `tx:` or `phrase:`, but add no label, quotes \
         or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase \
         is its words alone, one space apart), and pass the file:\n      \
         \x20   {command}\n\n      \
         {purge}"
    )
}

/// The refusal for BIP-39 words that no candidate places as a phrase: a token
/// [`argv_word_window`] holds, or an unquoted run [`argv_phrase_cover`] reads
/// as no phrase (MBG-W4, architect-me-phrase-checksum-1208 Q1). No `me` channel
/// takes it, so MBG-W3's file remedy would fail as printed (rc 2), and
/// `--allow-argv-secret` does not lift it. `subject` names the position(s)
/// and ends in the verb.
fn argv_refusal_not_a_phrase(argv: &[String], subject: &str) -> String {
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} SECRET key material -- twelve or more BIP-39 words that are not a \
         phrase whose checksum verifies (a copy of one that is damaged or mistyped, or \
         has an extra word beside it). A phrase with a word wrong is easy to repair, \
         and then it can spend everything derived from it, forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         No `me` command takes these words, by any channel: `me sysw pack` and \
         `me seal` place only a BIP-39 phrase whose checksum verifies, and `me`, \
         `me ndef` and `me bundle` take no phrase. Check the words against your \
         backup. `--allow-argv-secret` does not lift this refusal. Keep them off \
         argv.\n\n      \
         {purge}"
    )
}

/// The refusal for BIP-39 words that [`argv_phrase_cover`] reads as phrases
/// side by side and as no one phrase (MBG-W10, architect-me-residue-w3w4-1208
/// Q1): separate phrases typed together, or one longer phrase with a word
/// wrong whose parts verify by chance. The words cannot tell the two apart,
/// so the refusal gives the remedy for each. `--allow-argv-secret` does not
/// lift it. `subject` names the position(s) and ends in the verb.
fn argv_refusal_phrases(argv: &[String], subject: &str) -> String {
    let command = private_record_command(argv, mnemonic_engrave::sysw::record::Class::Mnemonic);
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} SECRET key material -- BIP-39 words that hold two or more \
         phrases whose checksums verify, one after another, and no one phrase \
         across them all. Each can spend everything derived from it, forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         If they are separate phrases, write each alone on its own line of a \
         file, in lowercase, with nothing added around it (a BIP-39 phrase is \
         its words alone, one space apart), and pass the file:\n      \
         \x20   {command}\n      \
         If they are one longer phrase, a word is wrong: check the words against \
         your backup. `--allow-argv-secret` does not lift this refusal.\n\n      \
         {purge}"
    )
}

/// The refusal for 24 BIP-39 words that [`argv_phrase_cover`] reads both as
/// one phrase and as two 12-word phrases (MBG-W11,
/// architect-me-residue-24word-1208 Q1). Both checksums verify, so the words
/// cannot tell a 24-word phrase from two 12-word phrases typed together, and
/// the file written the wrong way packs a different seed: the refusal gives
/// the file for each reading and sends the holder to the backup. One command
/// runs for both. `--allow-argv-secret` does not lift it. `subject` names the
/// position(s) and ends in the verb.
fn argv_refusal_one_or_two(argv: &[String], subject: &str) -> String {
    let command = private_record_command(argv, mnemonic_engrave::sysw::record::Class::Mnemonic);
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} SECRET key material -- 24 BIP-39 words that read two ways, and \
         both verify: as one 24-word phrase, and as two 12-word phrases, one after \
         the other. Each can spend everything derived from it, forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         Check your backup: the words cannot tell which you hold, and written \
         the other way they pack a different seed. If it is one 24-word phrase, \
         write the 24 words alone on one line of a file; if it is two 12-word \
         phrases, write the first 12 alone on one line and the last 12 alone on \
         the next. Write them in lowercase, with nothing added around them (no \
         label, quotes or punctuation; a BIP-39 phrase is its words alone, one \
         space apart), and pass the file:\n      \
         \x20   {command}\n      \
         `--allow-argv-secret` does not lift this refusal.\n\n      \
         {purge}"
    )
}

/// The refusal for a stretch [`argv_near_phrases`] finds that holds no twelve
/// whole list words: words cut to their first letters, or one off the list
/// (MBG-W6, architect-me-phrase-residue-1208 Q1). No `me` channel takes it,
/// so it prints no command, and `--allow-argv-secret` does not lift it.
fn argv_refusal_near_phrase(argv: &[String], subject: &str) -> String {
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} SECRET key material -- twelve or more words, each a BIP-39 word \
         or its first four or more letters, but for at most one (a shortened or \
         mistyped copy of a phrase). Words cut short are easy to complete and one \
         wrong word is easy to repair, and then it can spend everything derived \
         from it, forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         No `me` command takes these words, by any channel: `me sysw pack` and \
         `me seal` place only a BIP-39 phrase whose words are written in full and \
         whose checksum verifies, and `me`, `me ndef` and `me bundle` take no \
         phrase. Check the words against your backup. `--allow-argv-secret` does \
         not lift this refusal. Keep them off argv.\n\n      \
         {purge}"
    )
}

/// What a refusal names a forbidden class as. NAME THE CLASS, NEVER THE BODY.
fn argv_forbidden_what(class: mnemonic_engrave::sysw::record::Class) -> &'static str {
    // H6: the two hashlock carriers are BOTH secret AND bearer, so they
    // reach this guard and the transaction wording would be FALSE for
    // them -- a refusal that names the wrong material is a defect in
    // what the tool claims to have found, not a nicety.
    use mnemonic_engrave::sysw::record::Class as GC;
    match class {
        GC::Preimage | GC::Phrase => {
            "a HASHLOCK PREIMAGE -- the plate string, or the phrase a `phrase:` \
             record carries. For a key-less hashlock path it alone spends the coins"
        }
        _ if class.is_bearer() => {
            "BEARER material -- a signed transaction, or the mt1 set carrying one. \
             Anyone who can read it can broadcast it"
        }
        _ => "SECRET key material. It can spend everything derived from it, forever",
    }
}

/// The shortest run of consecutive argv tokens taken as an unquoted phrase.
const ARGV_PHRASE_RUN: usize = 12;

/// The first run of at least [`ARGV_PHRASE_RUN`] consecutive tokens that are each
/// a word of the English BIP-39 list (the one list `sysw pack` places), after
/// the guard's trim and lowercase. Returns the first and last argv positions.
fn argv_word_run(argv: &[String]) -> Option<(usize, usize)> {
    let mut start = 0usize;
    let mut len = 0usize;
    for (i, t) in argv.iter().enumerate() {
        let is_word = bip39::Language::English
            .find_word(&t.trim().to_ascii_lowercase())
            .is_some();
        if is_word {
            if len == 0 {
                start = i;
            }
            len += 1;
            if len >= ARGV_PHRASE_RUN {
                // Extend to the end of the run.
                let mut end = i;
                while let Some(n) = argv.get(end + 1) {
                    if bip39::Language::English
                        .find_word(&n.trim().to_ascii_lowercase())
                        .is_some()
                    {
                        end += 1;
                    } else {
                        break;
                    }
                }
                return Some((start, end));
            }
        } else {
            len = 0;
        }
    }
    None
}

#[test]
fn argv_word_run_trims_folds_and_extends() {
    let mut words = vec!["me".to_owned()];
    words.extend(vec!["  AbAnDoN ".to_owned(); ARGV_PHRASE_RUN + 2]);
    words.push("--out".to_owned());
    assert_eq!(argv_word_run(&words), Some((1, ARGV_PHRASE_RUN + 2)));
    assert_eq!(argv_word_run(&words[..ARGV_PHRASE_RUN]), None);
}

/// Twelve or more consecutive words of one BIP-39 list other than English
/// (architect-me90-i1-1208 Q2, MBG-W12), as the toolkit's and `ms`'s guards
/// read them: each argument after `me`'s leading subcommand words, lowercased
/// and NFKD-normalised (the lists' own form), split at every character no
/// list's words use, so the runs continue from one argument to the next. A
/// flag is read like any argument, the value after its `=` too; its name
/// joins a stretch only as a word of that list (`phrase` is French), and the
/// stretch still needs twelve. Returns the first and last argv positions of
/// the first such stretch. A token `lifted` says the override lets through
/// is not read.
fn argv_foreign_run(argv: &[String], lifted: impl Fn(usize) -> bool) -> Option<(usize, usize)> {
    use bip39::Language;
    let langs: Vec<Language> = Language::ALL
        .iter()
        .copied()
        .filter(|l| *l != Language::English)
        .collect();
    let chars: std::collections::HashSet<char> = langs
        .iter()
        .flat_map(|l| l.word_list().iter())
        .flat_map(|w| w.chars())
        .collect();
    let lead = argv_surface(argv).split(' ').count();
    // (argv position, run)
    let mut runs: Vec<(usize, String)> = Vec::new();
    for (i, t) in argv.iter().enumerate().skip(lead) {
        // A record the override lets through is an English phrase as written,
        // and `abandon` is French too: it is no run and ends a stretch.
        if lifted(i) {
            runs.push((i, String::new()));
            continue;
        }
        let mut text = std::borrow::Cow::Owned(t.to_lowercase());
        bip39::Mnemonic::normalize_utf8_cow(&mut text);
        runs.extend(
            text.split(|c: char| !chars.contains(&c))
                .filter(|w| !w.is_empty())
                .map(|w| (i, w.to_owned())),
        );
    }
    for lang in langs {
        let mut start = None;
        for k in 0..=runs.len() {
            if runs
                .get(k)
                .is_some_and(|(_, w)| lang.find_word(w).is_some())
            {
                start.get_or_insert(k);
            } else if let Some(s) = start.take() {
                if k - s >= ARGV_PHRASE_RUN {
                    return Some((runs[s].0, runs[k - 1].0));
                }
            }
        }
    }
    None
}

/// The refusal for [`argv_foreign_run`]'s words (MBG-W12, architect-me90-i1-1208
/// Q2). `classify` places an English phrase alone, so no `me` channel takes
/// them, it prints no command, and `--allow-argv-secret` does not lift it.
/// `subject` names the position(s) and ends in the verb.
fn argv_refusal_foreign_phrase(argv: &[String], subject: &str) -> String {
    let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
    format!(
        "{subject} SECRET key material -- twelve or more words of a BIP-39 word list \
         other than English (a phrase in another language, or a copy of one). Such a \
         phrase can spend everything derived from it, forever.\n      \
         Refused BEFORE the command line was parsed; nothing was read and \
         nothing was written.\n      \
         argv is public: /proc, `ps` and your shell history all keep a \
         copy, so the argument parser must not be allowed to echo it \
         back in an error message.\n      \
         No `me` command takes these words, by any channel: `me sysw pack` and \
         `me seal` place only an English BIP-39 phrase, and `me`, `me ndef` and \
         `me bundle` take no phrase. `--allow-argv-secret` does not lift this \
         refusal. Keep them off argv.\n\n      \
         {purge}"
    )
}

/// **THE PRE-PARSER argv GUARD (§6d, F-266).** Returns the refusal, or `None`.
///
/// **It runs before `Cli::parse()`, and that ordering is NORMATIVE.** A guard
/// downstream of the parser has already lost: `mt`'s source records the same
/// lesson from the other side — when its check lived inside the `encode`
/// subcommand, clap rejected the unexpected positional first, **and clap's
/// error echoed the entire bearer transaction to stderr.** `me` leaks exactly
/// this way today, on 15 of 24 measured surface×shape combinations, including
/// `--in <ms1>` and `--in=<ms1>` and the subcommand shapes.
///
/// **It asks `me`'s own classifier first** — `classify(token)`, then
/// [`Class::is_argv_forbidden`], the union of `is_secret()` and `is_bearer()`,
/// **five** classes with `pass:` among them. Two earlier drafts of this work
/// enumerated first surfaces and then shapes, and both lists came up short; the
/// classifier defines the set. It sees the token as written and every
/// [`argv_candidates`] form, so a grouped or labelled constellation card is
/// still placed; one placed only that way gets its own remedy (MBG-W3). **One
/// shape is added on top** (architect Q6 and r1 Q2,
/// me-argv-guard-misses-bip93-v1): the classifier decodes only the `ms1`
/// profile, so a BIP-93 secret or share outside it, or a damaged copy, would
/// reach clap; [`argv_ms1_shaped`] refuses those by shape and
/// [`argv_ms1_inside`] a card glued to a word or split by marks by its
/// checksum (MBG-W2). A phrase with marks around or between its words reaches
/// `classify` through [`argv_phrase_cover`] (MBG-W3, MBG-W10 for phrases
/// side by side, or MBG-W11 for 24 words that read both ways); twelve or more wordlist words it does not read as phrases,
/// whatever their checksum, are refused by [`argv_word_window`] (MBG-W4).
/// Last, [`argv_near_phrases`] reads the letter runs across tokens, a word's
/// first four letters as the word, and one run off the list in every twelve
/// (MBG-W3, -W10, -W4 or -W6).
/// Every arm so far reads the English list alone; [`argv_foreign_run`] reads
/// the other BIP-39 lists (MBG-W12).
/// `--allow-argv-secret` lifts only a record `sysw pack` admits as written.
///
/// **Granularity is the classifier's, and one direction is traded away
/// knowingly.** A classifier DECODES rather than prefix-matches, so
/// `mt1-2026-08-23-transfer.txt` is a filename and is not refused, and a single
/// word is not a mnemonic — which is what keeps `bundle` and `help`, both BIP-39
/// words, from being refused as subcommands. An UNQUOTED twelve-word
/// mnemonic is twelve tokens, each `Unknown`, so the classifier does not reach
/// it; `argv_word_run` does (a window of twelve or more consecutive BIP-39
/// words, never a single word). A secret embedded in a
/// PATH is out of reach for the same reason and is filed as **F-267**, not
/// papered over: `--in /tmp/<ms1>.txt` classifies as `Unknown` because it IS a
/// filename, and refusing it would refuse every legitimate path.
///
/// **Why it lives in `me` and not in the shared crate** (round-10 C-1): it asks
/// `me`'s own `classify()`, and `me` depends on the crate — so siting it there
/// is a reproduced `error: cyclic package dependency`, and it would break the
/// crate's rule that nothing in it ever names a `Class` variant.
fn argv_secret_guard(argv: &[String]) -> Option<String> {
    // The override lifts a token placed AS WRITTEN (the exact argv bytes,
    // which `sysw pack` and `seal` receive), and nothing else: no `me` channel
    // takes a token placed only after normalising (MBG-W3), caught only by the
    // ms1 shape or checksum (MBG-W2), or a phrase typed as separate words
    // (each would be its own record), and with the guard lifted, clap or a
    // reader echoes it from a flag's slot (architect-me-bip93-r1-1208 Q1,
    // r2-1208 Q1, me-argv-residue-1208 Q3).
    let overridden = argv_override_applies(argv);
    // A card grouped in fives can span several shell arguments. Check only
    // a bounded prefix and never include the card in the diagnostic.
    for (offset, group) in argv.get(1..).unwrap_or_default().windows(9).enumerate() {
        if group[0]
            .get(..3)
            .is_some_and(|p| p.eq_ignore_ascii_case("ms1"))
            && group
                .iter()
                .all(|g| g.len() == 5 && g.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'?'))
        {
            let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
            return Some(format!("argument {} on ARGV starts a possible grouped ms1 SECRET. Refused BEFORE the command line was parsed; nothing was read and nothing was written. Keep it off argv.\n{purge}",offset+1));
        }
    }
    if overridden {
        for (i, pair) in argv.windows(2).enumerate().skip(1) {
            if pair.iter().all(|t| {
                t.split_ascii_whitespace().count() == 12
                    && mnemonic_engrave::sysw::classify(t).is_argv_forbidden()
            }) && matches!(
                argv_phrase_cover(&Zeroizing::new(pair.join(" "))),
                ArgvPhrases::OneOrTwo
            ) {
                return Some(argv_refusal_one_or_two(argv,&format!("arguments {i} through {} on ARGV (arguments count from 0, and 0 is `me` itself) are",i+1)));
            }
        }
    }
    // A row of a phrase typed as quoted rows is judged with its segment, never
    // alone, and is no record (`argv_rows`, architect-me90-i1-1208 Q1).
    let rows = argv_rows(argv, overridden);
    // A token the override lets through as written ends a cross-token stretch:
    // two phrases written as records side by side are two records.
    let lifted = |i: usize| {
        overridden && !rows[i] && {
            let t = &argv[i];
            let c = mnemonic_engrave::sysw::classify(t);
            c.is_argv_forbidden() && mnemonic_engrave::sysw::spelling_fault(t, c).is_none()
        }
    };
    // E6: twelve or more consecutive tokens that are each a word of the English
    // BIP-39 list (the same trim + lowercase as `argv_candidates`) are an
    // unquoted phrase. A window, never a single word, so `bundle` and `help`
    // are untouched. Positions are named; no word ever is. Separate words are
    // no record, so the override does not lift it: MBG-W3 when it is one
    // phrase whose checksum verifies (written on one line, it packs), MBG-W10
    // for phrases side by side, MBG-W11 for 24 words that are one phrase and
    // two, MBG-W4 otherwise (no channel takes it; architect-me-phrase-checksum-1208
    // Q1, me-residue-w3w4-1208 Q1, me-residue-24word-1208 Q1). The run
    // is read with every letter run of its segment (`argv_judged`,
    // me-residue-indel-1208 Q1), so a word of the phrase beside it counts.
    if let Some((first, last)) = argv_word_run(argv) {
        let (first, last, text) = argv_judged(argv, lifted, first, last);
        let subject = format!(
            "arguments {first} through {last} on ARGV (arguments count from 0, and 0 is \
             `me` itself) are"
        );
        return Some(match argv_phrase_cover(&text) {
            ArgvPhrases::One(class) => argv_refusal_unplaced(argv, &subject, class),
            ArgvPhrases::Several => argv_refusal_phrases(argv, &subject),
            ArgvPhrases::OneOrTwo => argv_refusal_one_or_two(argv, &subject),
            ArgvPhrases::None => argv_refusal_not_a_phrase(argv, &subject),
        });
    }
    for (i, token) in argv.iter().enumerate() {
        // NAME THE CLASS, NEVER THE BODY. Printing it back would put the
        // material in a SECOND public place -- the defect this refusal
        // exists to name. The POSITION is named instead: it is derived
        // from the argv we were handed and tells the operator which
        // argument to stop passing.
        // As written: the exact argv bytes, classified and spelled as `sysw
        // pack` admits a record (SPEC §5.3.3: no padding, no line break, a
        // phrase's words one space apart), so the remedies `argv_refusal`
        // prints work for it. A row (`argv_rows`) is no record: its words are
        // judged with its segment's, after this loop.
        let as_written = mnemonic_engrave::sysw::classify(token);
        if !rows[i]
            && as_written.is_argv_forbidden()
            && mnemonic_engrave::sysw::spelling_fault(token, as_written).is_none()
        {
            // A record as an option's value: MBG-W5, override or not.
            if let Some(flag) = argv_option_slot(argv, i) {
                return Some(argv_refusal_option_value(
                    argv,
                    &format!(
                        "argument {i} on ARGV (arguments count from 0, and 0 is `me` itself) is"
                    ),
                    as_written,
                    &flag,
                ));
            }
            if overridden {
                continue;
            }
            // `argv_refusal` says the override proceeds; say it only when it
            // does. Otherwise give the refusal the override would reach
            // (architect-me-residue-w3w4-1208 Q2). One level at most: `with`
            // is overridden, so the inner call never reaches this branch, and
            // the flag goes last, so every position named is unchanged.
            let mut with: Vec<String> = argv.to_vec();
            with.push("--allow-argv-secret".to_string());
            if argv_override_applies(&with) {
                if let Some(next) = argv_secret_guard(&with) {
                    return Some(next);
                }
            }
            return Some(argv_refusal(
                argv,
                &format!("argument {i} on ARGV (arguments count from 0, and 0 is `me` itself) is"),
                as_written,
            ));
        }
        let subject =
            format!("argument {i} on ARGV (arguments count from 0, and 0 is `me` itself) is");
        // A BIP-39 phrase is left to `argv_phrase_cover`, which reads every
        // letter run of the token: a phrase after a `:` or `=` may be one half
        // of a longer phrase with a word wrong elsewhere.
        if let Some(class) = argv_candidates(token, |c| {
            let class = mnemonic_engrave::sysw::classify(c);
            (class.is_argv_forbidden() && class != mnemonic_engrave::sysw::record::Class::Mnemonic)
                .then_some(class)
        }) {
            return Some(argv_refusal_unplaced(argv, &subject, class));
        }
        // A phrase in the token, read on all its letter runs; a row's are read
        // with its segment's, after this loop.
        match if rows[i] {
            ArgvPhrases::None
        } else {
            argv_phrase_cover(token)
        } {
            ArgvPhrases::One(class) => return Some(argv_refusal_unplaced(argv, &subject, class)),
            ArgvPhrases::Several => return Some(argv_refusal_phrases(argv, &subject)),
            ArgvPhrases::OneOrTwo => return Some(argv_refusal_one_or_two(argv, &subject)),
            ArgvPhrases::None => {}
        }
        // Only for a token no candidate of which `classify` forbids, so every
        // ms-codec card the candidates carry keeps its class wording
        // (`argv_refusal` or MBG-W3). A card glued to a word or split by marks
        // is found only by its checksum and gets MBG-W2, whose claim holds for
        // it as written (architect-me-argv-residue-1208 Q2).
        if argv_candidates(token, |c| {
            (argv_ms1_shaped(c) || argv_ms1_inside(c)).then_some(())
        })
        .is_some()
        {
            return Some(argv_refusal_ms1_shaped(argv, i));
        }
        // Last: BIP-39 words no candidate places, whatever their checksum
        // (MBG-W4, architect-me-phrase-checksum-1208 Q1). After the as-written
        // arm, so a `phrase:` record the override lifts is never reached here.
        if !rows[i] && argv_word_window(token) {
            return Some(argv_refusal_not_a_phrase(argv, &subject));
        }
    }
    // Last: a phrase spread over several tokens with marks, cut to its words'
    // first letters, or with one word off the list (architect-me-phrase-residue-1208
    // Q1). After every per-token arm, so each token keeps its own wording, and
    // a token the override lifts ends a stretch: two phrases written as records
    // side by side are two records. Its segment is judged (`argv_judged`):
    // MBG-W3 when one phrase of whole words that verifies holds its list words
    // (written on one line, it packs), MBG-W10 for phrases side by side,
    // MBG-W11 for 24 words that are one phrase and two, MBG-W4 for twelve whole words that are neither, MBG-W6 otherwise; the
    // override lifts none of them.
    if let Some((first, last, _)) = argv_near_phrases(argv, lifted).into_iter().next() {
        let (first, last, text) = argv_judged(argv, lifted, first, last);
        let subject = if first == last {
            format!("argument {first} on ARGV (arguments count from 0, and 0 is `me` itself) is")
        } else {
            format!(
                "arguments {first} through {last} on ARGV (arguments count from 0, and 0 \
                 is `me` itself) are"
            )
        };
        match argv_phrase_cover(&text) {
            ArgvPhrases::One(class) => return Some(argv_refusal_unplaced(argv, &subject, class)),
            ArgvPhrases::Several => return Some(argv_refusal_phrases(argv, &subject)),
            ArgvPhrases::OneOrTwo => return Some(argv_refusal_one_or_two(argv, &subject)),
            ArgvPhrases::None => {}
        }
        if argv_word_window(&text) {
            return Some(argv_refusal_not_a_phrase(argv, &subject));
        }
        // A complete foreign word can contain a four-letter English
        // fragment. Prefer the exact list match over a guess about typos.
        if argv_foreign_run(argv, lifted) == Some((first, last)) {
            return Some(argv_refusal_foreign_phrase(argv, &subject));
        }
        return Some(argv_refusal_near_phrase(argv, &subject));
    }
    // Last: a phrase in another BIP-39 list (MBG-W12, architect-me90-i1-1208
    // Q2). Every arm above reads English words alone; the override lifts none.
    if let Some((first, last)) = argv_foreign_run(argv, lifted) {
        let subject = if first == last {
            format!("argument {first} on ARGV (arguments count from 0, and 0 is `me` itself) is")
        } else {
            format!(
                "arguments {first} through {last} on ARGV (arguments count from 0, and 0 \
                 is `me` itself) are"
            )
        };
        return Some(argv_refusal_foreign_phrase(argv, &subject));
    }
    None
}

/// Architect T2 for me (architect-secmn-stops-me-gui-1206): every block the
/// process frees is zeroed first, so freed copies of secrets (plain `String`s,
/// a codex32 error's moved string, clap's `OsString`s) do not stay in freed memory.
#[global_allocator]
static ALLOC: zero_free::ZeroFree<std::alloc::System> = zero_free::ZeroFree(std::alloc::System);

fn main() {
    process_hardening::set_non_dumpable();
    std::process::exit(run());
}

/// The converter's options that are declared on the root parser.
const ROOT_OPTIONS: [&str; 7] = [
    "in",
    "out",
    "stdout",
    "hex",
    "base64",
    "echo",
    "allow-world-readable",
];

/// Which converter options were typed before the subcommand, in command-line
/// order. Reads raw argv because clap does not keep the order. An option that
/// takes a value (`--in`, `--out`) has its next token skipped, so a value that
/// happens to spell a subcommand is not mistaken for it. The first token that
/// is not an option is the subcommand and ends the scan.
fn root_options_before_subcommand(argv: &[String]) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    let mut it = argv.iter().skip(1);
    while let Some(a) = it.next() {
        let Some(long) = a.strip_prefix("--") else {
            break;
        };
        let (name, has_value) = match long.split_once('=') {
            Some((n, _)) => (n, true),
            None => (long, false),
        };
        if let Some(known) = ROOT_OPTIONS.iter().find(|k| **k == name) {
            if !found.contains(known) {
                found.push(known);
            }
            if !has_value && (*known == "in" || *known == "out") {
                it.next();
            }
        }
    }
    found
}

/// Where the `ndef` verb word sits in `argv`, when `me ndef ...` is a plain
/// spelling of bare `me ...` and can be parsed as such (GUI tabs spec §3.2).
///
/// The verb is the first token that is not a `--option` (the scan
/// `root_options_before_subcommand` makes), and it must be `ndef`. Every token
/// after it must be a `--long` option, the end-of-options `--`, or the value of `--in`/`--out`, so
/// `me ndef bundle` is never read as `me bundle`. A `-h`/`--help` after it
/// returns `None`, so `me ndef --help` prints the verb's own page; so does
/// anything else that is not a converter option, and clap then judges it under
/// the verb.
fn ndef_alias_argv(argv: &[String]) -> Option<usize> {
    let mut it = argv.iter().enumerate().skip(1);
    let mut verb = None;
    while let Some((i, a)) = it.next() {
        let Some(long) = a.strip_prefix("--") else {
            if a == "ndef" {
                verb = Some(i);
            }
            break;
        };
        let (name, has_value) = match long.split_once('=') {
            Some((n, _)) => (n, true),
            None => (long, false),
        };
        if !has_value && (name == "in" || name == "out") {
            it.next();
        }
    }
    let verb = verb?;
    let mut rest = argv.iter().skip(verb + 1);
    while let Some(a) = rest.next() {
        let long = a.strip_prefix("--")?;
        if long.is_empty() {
            continue;
        }
        let (name, has_value) = match long.split_once('=') {
            Some((n, _)) => (n, true),
            None => (long, false),
        };
        if name.is_empty() || name == "help" {
            return None;
        }
        if !has_value && (name == "in" || name == "out") {
            rest.next();
        }
    }
    Some(verb)
}

/// bh-me-I3 (ruling T32): the converter's options typed before a subcommand are
/// honoured as if given after it when the leaf declares an option of the same
/// long name, refused when the leaf was given a different value, and refused
/// when the leaf has no such option. Runs after `Cli::parse()` and before any
/// dispatch, so a refusal reads and writes nothing.
fn apply_root_options(cli: &mut Cli, argv: &[String]) -> Result<(), i32> {
    struct Leaf<'a> {
        name: &'static str,
        r#in: Option<&'a mut Option<PathBuf>>,
        out: Option<&'a mut Option<PathBuf>>,
        allow_world_readable: Option<&'a mut bool>,
    }
    fn conflict(opt: &str, leaf: &str) -> i32 {
        eprintln!(
            "me: --{opt} was given before '{leaf}' and again after it, with a different value; give it once, after '{leaf}'"
        );
        EXIT_USAGE
    }
    fn merge(
        root: &Option<PathBuf>,
        slot: Option<&mut Option<PathBuf>>,
        opt: &str,
        leaf: &str,
    ) -> Result<(), i32> {
        let Some(slot) = slot else {
            return Err(notake(opt, leaf));
        };
        match (slot.as_ref(), root) {
            (_, None) => Ok(()),
            (None, Some(_)) => {
                *slot = root.clone();
                Ok(())
            }
            (Some(v), Some(r)) if v.as_os_str() == r.as_os_str() => Ok(()),
            (Some(_), Some(_)) => Err(conflict(opt, leaf)),
        }
    }
    fn notake(opt: &str, leaf: &str) -> i32 {
        eprintln!(
            "me: --{opt} is a converter option (me ndef, or bare me); '{leaf}' does not take it"
        );
        EXIT_USAGE
    }

    let mut leaf = match &mut cli.command {
        None => {
            // FIX_stdio_contract D1/D2: for the bare converter `--out -` is no
            // `--out`, and an `--out FILE` beside an encoding flag is the clap
            // conflict, judged here now that `-` has been taken out of it.
            out_dash_to_none(&mut cli.out);
            if cli.out.is_some() && (cli.stdout || cli.hex || cli.base64) {
                let mut cmd = Cli::command()
                    .mut_arg("stdout", |a| a.conflicts_with_all(["hex", "base64", "out"]))
                    .mut_arg("hex", |a| a.conflicts_with_all(["base64", "out"]))
                    .mut_arg("base64", |a| a.conflicts_with_all(["hex", "out"]));
                if let Err(e) = cmd.try_get_matches_from_mut(argv) {
                    return Err(clap_exit(&e, argv, None));
                }
                return Err(EXIT_USAGE);
            }
            return Ok(());
        }
        Some(Command::Bundle { r#in, .. }) => Leaf {
            name: "bundle",
            r#in: Some(r#in),
            out: None,
            allow_world_readable: None,
        },
        Some(Command::Seal { in_path, out, .. }) => Leaf {
            name: "seal",
            r#in: Some(in_path),
            out: Some(out),
            allow_world_readable: None,
        },
        // `ndef` is rewritten to bare `me` before parsing (`ndef_alias_argv`), so
        // only a help request reaches here, and clap has already exited for it.
        Some(Command::Ndef { .. }) => return Ok(()),
        Some(Command::GuiSchema) => Leaf {
            name: "gui-schema",
            r#in: None,
            out: None,
            allow_world_readable: None,
        },
        Some(Command::Hash { .. }) => Leaf {
            name: "hash",
            r#in: None,
            out: None,
            allow_world_readable: None,
        },
        Some(Command::Sysw { cmd }) => match cmd {
            SyswCmd::Pack {
                r#in,
                out,
                allow_world_readable,
                ..
            } => Leaf {
                name: "sysw pack",
                r#in: Some(r#in),
                out: Some(out),
                allow_world_readable: Some(allow_world_readable),
            },
            SyswCmd::Wipe { out, .. } => Leaf {
                name: "sysw wipe",
                r#in: None,
                out: Some(out),
                allow_world_readable: None,
            },
            SyswCmd::Show { .. } => Leaf {
                name: "sysw show",
                r#in: None,
                out: None,
                allow_world_readable: None,
            },
        },
    };

    for opt in root_options_before_subcommand(argv) {
        match opt {
            "in" => merge(&cli.r#in, leaf.r#in.take(), opt, leaf.name)?,
            // A root dash contributes no filename. Preserve the specific
            // seal diagnostic when neither position provides a real output.
            "out"
                if cli.out.as_deref().is_some_and(is_out_dash)
                    && (leaf.name != "seal"
                        || leaf.out.as_deref().is_some_and(Option::is_some)) => {}
            "out" => merge(&cli.out, leaf.out.take(), opt, leaf.name)?,
            "allow-world-readable" => match leaf.allow_world_readable.take() {
                // A flag given in both places is honoured once.
                Some(flag) => *flag = *flag || cli.allow_world_readable,
                None => return Err(notake(opt, leaf.name)),
            },
            _ => return Err(notake(opt, leaf.name)),
        }
    }

    // FIX_stdio_contract D1/D3: after the merges, `--out -` is no `--out`
    // (`sysw pack`, `sysw wipe`); `seal` never writes to stdout, so it is
    // refused here, from argv alone, before anything is read.
    match &mut cli.command {
        Some(Command::Sysw {
            cmd: SyswCmd::Pack { out, .. } | SyswCmd::Wipe { out, .. },
        }) => out_dash_to_none(out),
        Some(Command::Seal { out, .. }) if out.as_deref().is_some_and(is_out_dash) => {
            eprintln!(
                "me: seal needs --out FILE: the UF2 is never written to stdout \
                 (--out - is stdout and does not count)"
            );
            return Err(EXIT_USAGE);
        }
        _ => {}
    }

    // `seal` needs `--out` from one place or the other. With neither, say so in
    // clap's own words: re-parse argv with the requirement restored.
    if let Some(Command::Seal { out: None, .. }) = &cli.command {
        let mut cmd =
            Cli::command().mut_subcommand("seal", |s| s.mut_arg("out", |a| a.required(true)));
        if let Err(e) = cmd.try_get_matches_from_mut(argv) {
            return Err(clap_exit(&e, argv, None));
        }
        eprintln!("me: seal needs --out FILE");
        return Err(EXIT_USAGE);
    }
    Ok(())
}

/// FIX_stdio_contract D1: an `--out` whose value is exactly the one byte `-`.
fn is_out_dash(p: &std::path::Path) -> bool {
    p.as_os_str() == "-"
}

/// FIX_stdio_contract D1: `--out -` is no `--out` (§6j J6).
fn out_dash_to_none(out: &mut Option<PathBuf>) {
    if out.as_deref().is_some_and(is_out_dash) {
        *out = None;
    }
}

/// FIX_stdio_contract D7: the replace line. The path is one shell word as
/// `re-print it with:` prints it; where that word would be the placeholder, the
/// file is named by its flag.
fn replaced_line(path: &std::path::Path, flag: &str) -> String {
    let word = shell_word(path);
    if word == SHELL_WORD_PLACEHOLDER {
        format!("me: replaced the {flag} file")
    } else {
        format!("me: replaced {word}")
    }
}

/// What `shell_word` prints for a path it will not render.
const SHELL_WORD_PLACEHOLDER: &str = "<the file you just wrote>";

/// FIX_stdio_contract D6 (§6j J8): an output file that is the `--in` file (the
/// same path, a symlink or a hard link) is refused with exit 8 before the input
/// is read. `--in -` is stdin and never compared. `flag` is `--out` or
/// `--manifest`. Returns the exit code to stop with, or `None` to go on.
fn refuse_out_is_in(
    out: Option<&std::path::Path>,
    in_path: Option<&PathBuf>,
    flag: &str,
) -> Option<i32> {
    let (out, inp) = (out?, in_path.filter(|p| !is_stdin_dash(p))?);
    same_file(Endpoint::Path(out), &[Endpoint::Path(inp.as_path())])?;
    eprintln!(
        "me: the {flag} file and the --in file are the same file (the same path, a symlink or a hard link), and me does not write into a file it reads its input from. Write to a new name."
    );
    Some(EXIT_REFUSED)
}

/// One shell word for a path printed inside a command (bh-me-I11, FIX D6).
/// A path that is not UTF-8, or holds a control character or a backslash, is
/// not rendered at all: the placeholder never names a different file. A leading
/// `-` gets `./`. A path made only of `A-Z a-z 0-9 _ . / , : @ + -` prints as
/// is; anything else is single-quoted with each `'` written as `'\''`. An
/// empty path is quoted too, so it stays one word.
fn shell_word(path: &std::path::Path) -> String {
    let Some(s) = path.to_str() else {
        return SHELL_WORD_PLACEHOLDER.to_string();
    };
    if s.chars().any(|c| c.is_ascii_control() || c == '\\') {
        return SHELL_WORD_PLACEHOLDER.to_string();
    }
    let s = if s.starts_with('-') {
        format!("./{s}")
    } else {
        s.to_string()
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || "_./,:@+-".contains(c);
    if !s.is_empty() && s.chars().all(plain) {
        s
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// The output named in a printed follow-up command (`re-print it with:`,
/// `load:`), asked after the write: [`shell_word`], or the placeholder for a
/// stream (`/dev/null`, a FIFO, a terminal, `/dev/stdout`), which leaves no file
/// to read back (FIX_io_lib_0_1_6 §2.9).
fn out_word(path: &std::path::Path) -> String {
    use mnemonic_engrave::io::write::{existing, Existing};
    if matches!(existing(path), Ok(Existing::Stream)) {
        SHELL_WORD_PLACEHOLDER.to_string()
    } else {
        shell_word(path)
    }
}

/// What `Cli::parse()` did on a parse error, with the stdout case (`--help`,
/// `<verb> --help`, `help <verb>`, `--version`) written through the checked
/// writer (S1, S1f): usage errors exit 64 (every `me` argument clap judges is
/// a setting, a path or a record list, so none of its errors is an input
/// value's -- exit-code spec decision 2) with [`clap_error_text`], which never
/// prints an argument's text (MBG-W7); help and version text is
/// byte-identical when the write succeeds, at 0. `argv` is the argv clap
/// parsed and `removed` the index of the `ndef` verb word taken out of it
/// before parsing, so a position is counted on the command line as typed.
fn clap_exit(e: &clap::Error, argv: &[String], removed: Option<usize>) -> i32 {
    use std::io::IsTerminal;
    if e.use_stderr() {
        eprint!("{}", clap_error_text(e, argv, removed));
    } else if std::io::stdout().is_terminal() {
        let _ = e.print();
    } else {
        // Colour exactly when clap's own `print()` would colour a pipe:
        // CLICOLOR_FORCE set (and not 0) and NO_COLOR unset.
        let force = std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| !v.is_empty())
            && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
        let text = if force {
            e.render().ansi().to_string()
        } else {
            e.render().to_string()
        };
        stdout_out::write(text.as_bytes());
    }
    if e.exit_code() == 0 {
        EXIT_OK
    } else {
        EXIT_USAGE
    }
}

/// Every name `me`'s grammar declares: each command's name, each argument as
/// clap renders it in an error (`--iterations <ITERATIONS>`, `[RECORDS]...`),
/// its `--long` and `-s` spellings, and each possible value. None of it can
/// carry material, so [`clap_error_text`] may print it.
fn me_grammar() -> std::collections::BTreeSet<String> {
    fn walk(c: &clap::Command, names: &mut std::collections::BTreeSet<String>) {
        names.insert(c.get_name().to_string());
        for a in c.get_arguments() {
            names.insert(a.to_string());
            if a.is_positional() {
                for v in a.get_value_names().unwrap_or_default() {
                    names.insert(format!("<{v}>"));
                }
            }
            if let Some(l) = a.get_long() {
                names.insert(format!("--{l}"));
            }
            if let Some(s) = a.get_short() {
                names.insert(format!("-{s}"));
            }
            for v in a.get_possible_values() {
                names.insert(v.get_name().to_string());
            }
        }
        for s in c.get_subcommands() {
            walk(s, names);
        }
    }
    let mut cmd = Cli::command();
    cmd.build();
    let mut names = std::collections::BTreeSet::new();
    walk(&cmd, &mut names);
    names
}

/// The position on the command line as typed (`me` is 0) of the token clap
/// quoted: `text` as typed, the value after `flag` or after its `=`, a
/// `--name=value` token whose name is `text`, or the short-option cluster
/// holding the `-x` clap names. `removed` is the `ndef` word taken out of
/// `argv` before parsing ([`clap_exit`]).
fn argv_position(
    argv: &[String],
    removed: Option<usize>,
    text: &str,
    flag: Option<&str>,
    kind: clap::error::ErrorKind,
) -> Option<usize> {
    // The same text can stand earlier on the line as an accepted argument
    // (`me sysw show c.bin c.bin`): of the matching tokens, name the first
    // one at which the command line, cut just after it, fails with this kind.
    let pick = |c: Vec<usize>| -> Option<usize> {
        c.iter().copied().find(|&i| {
            Cli::command()
                .try_get_matches_from(&argv[..=i])
                .err()
                .is_some_and(|e| e.kind() == kind)
        })
    };
    let long = flag.and_then(|f| f.split_whitespace().next());
    let after_flag = long.and_then(|f| {
        pick(
            (1..argv.len())
                .filter(|&i| {
                    (argv[i - 1] == f && argv[i] == text)
                        || argv[i]
                            .split_once('=')
                            .is_some_and(|(n, v)| n == f && v == text)
                })
                .collect(),
        )
    });
    let short = text
        .strip_prefix('-')
        .filter(|s| s.chars().count() == 1 && !s.starts_with('-'));
    let i = after_flag.or_else(|| {
        pick(
            (1..argv.len())
                .filter(|&i| {
                    let a = argv[i].as_str();
                    a == text
                        || a.split_once('=').is_some_and(|(n, v)| {
                            (n.starts_with('-') && v == text)
                                || (n == text && text.starts_with("--"))
                        })
                        || short.is_some_and(|c| {
                            a.starts_with('-') && !a.starts_with("--") && a[1..].contains(c)
                        })
                })
                .collect(),
        )
    })?;
    Some(i + usize::from(removed.is_some_and(|r| i >= r)))
}

/// clap's usage error as `me` prints it (MBG-W7, architect-me-clap-echo-1208
/// Q1; the wording is `mr`'s, errata E47): built from the error's kind, the
/// names `me`'s grammar declares ([`me_grammar`]), numbers, and clap's usage
/// line, which clap builds from the grammar too. **An argument's text is never
/// printed**: a value, an unknown argument or an unknown subcommand is named
/// by its position on the command line, with "(not echoed)". This closes the
/// class the pre-parser guard closes shape by shape: whatever the guard does
/// not classify, clap rejects without printing it back.
///
/// A kind whose every context is grammar keeps clap's own text byte for byte;
/// any other context (a typed value, a custom `tip:` that quotes one) sends the
/// error down the built path, so a kind clap adds later fails closed.
fn clap_error_text(e: &clap::Error, argv: &[String], removed: Option<usize>) -> String {
    use clap::error::{ContextKind as K, ContextValue as V, ErrorKind};
    let grammar = me_grammar();
    let declared = |s: &str| grammar.contains(s);
    let user_text = matches!(
        e.kind(),
        ErrorKind::InvalidValue
            | ErrorKind::ValueValidation
            | ErrorKind::UnknownArgument
            | ErrorKind::InvalidSubcommand
            | ErrorKind::TooManyValues
    );
    let clap_safe = !user_text
        && e.context().all(|(k, v)| match v {
            V::String(s) => declared(s),
            V::Strings(v) => v.iter().all(|s| declared(s)),
            V::Number(_) | V::Bool(_) | V::None => true,
            V::StyledStr(_) => k == K::Usage,
            V::StyledStrs(_) => false,
            _ => false,
        });
    if clap_safe {
        return e.render().to_string();
    }
    let s = |k: K| match e.get(k) {
        Some(V::String(s)) => Some(s.as_str()),
        _ => None,
    };
    let list = |k: K| match e.get(k) {
        Some(V::Strings(v)) => v.iter().filter(|s| declared(s)).cloned().collect(),
        Some(V::String(s)) if declared(s) => vec![s.clone()],
        _ => Vec::new(),
    };
    let arg = s(K::InvalidArg).filter(|a| declared(a));
    let at = |text: Option<&str>, flag: Option<&str>| -> String {
        match text.and_then(|t| argv_position(argv, removed, t, flag, e.kind())) {
            Some(n) => format!(" at position {n} (not echoed)"),
            None => " (not echoed)".to_owned(),
        }
    };
    let for_arg = arg.map(|a| format!(" for '{a}'")).unwrap_or_default();
    // A passphrase typed after a flag that does not exist. The tip clap has for it
    // is `--no-passphrase`, which would write the payload in clear.
    let typed = match e.kind() {
        // `--passphrase-wrds` is a flag of `me`, mistyped: the tip names it.
        ErrorKind::UnknownArgument => s(K::InvalidArg).filter(|a| {
            let name = a.split('=').next().unwrap_or(a).to_ascii_lowercase();
            let word = name.trim_start_matches('-');
            name.starts_with("--")
                && !name.starts_with("--passphrase-")
                && (word.starts_with("pas") || ["pw", "pwd"].contains(&word))
        }),
        // `--passphrase-ask=...`: these flags take no value.
        ErrorKind::TooManyValues if arg.is_some_and(|a| a.contains("passphrase")) => {
            s(K::InvalidValue)
        }
        _ => None,
    };
    if typed.is_some() {
        let asks = if argv_surface(argv) == "me sysw pack" {
            " --passphrase-ask asks for your own at a prompt."
        } else {
            ""
        };
        let purge = mnemonic_engrave::io::remedy::history_purge_block(&argv_surface(argv));
        return format!(
            "error: unexpected argument{}\n\n      No flag takes a passphrase, and nothing was read or \
             written. If you typed one on this command line, it is in your shell's history now: do \
             not use it.\n      Leave the flag out: `me sysw pack` and `me seal` make a passphrase \
             and show it.{asks}\n\n      {purge}\n",
            at(typed, arg)
        );
    }
    let mut m = match e.kind() {
        ErrorKind::InvalidValue if s(K::InvalidValue) == Some("") => match arg {
            Some(a) => format!("a value is required for '{a}' but none was supplied"),
            None => "a value is required but none was supplied".to_owned(),
        },
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            let mut m = format!("invalid value{for_arg}{}", at(s(K::InvalidValue), arg));
            // A number parser's reason is one of std's fixed sentences, or
            // clap's "<value> is not in <a>..=<b>", said here without the
            // value; any other reason may quote it, so it is not shown.
            if let Some(src) = std::error::Error::source(e) {
                if let Some(r) = src.downcast_ref::<std::num::ParseIntError>() {
                    let _ = write!(m, ": {r}");
                } else if let Some((head, range)) = src.to_string().split_once(" is not in ") {
                    let number = |s: &str| {
                        !s.is_empty() && s.chars().all(|c| matches!(c, '-' | '+' | '0'..='9'))
                    };
                    let bounds =
                        |s: &str| s.chars().all(|c| matches!(c, '-' | '.' | '=' | '0'..='9'));
                    if number(head) && bounds(range) {
                        let _ = write!(m, ": not in {range}");
                    }
                }
            }
            m
        }
        ErrorKind::UnknownArgument => match s(K::InvalidArg) {
            Some(a) if a.starts_with("--") && declared(a) => {
                format!("unexpected argument '{a}' found")
            }
            t => format!("unexpected argument{}", at(t, None)),
        },
        ErrorKind::InvalidSubcommand => {
            format!(
                "unrecognized subcommand{}",
                at(s(K::InvalidSubcommand), None)
            )
        }
        ErrorKind::TooManyValues => format!(
            "unexpected value{for_arg}{}; no more were expected",
            at(s(K::InvalidValue), arg)
        ),
        k => format!(
            "{} (not echoed)",
            k.as_str().unwrap_or("the command line is not valid")
        ),
    };
    let pv = list(K::ValidValue);
    if !pv.is_empty() {
        let _ = write!(m, "\n  [possible values: {}]", pv.join(", "));
    }
    for (k, what) in [
        (K::SuggestedSubcommand, "subcommand"),
        (K::SuggestedArg, "argument"),
        (K::SuggestedValue, "value"),
    ] {
        let mut v = list(k);
        // Never the way to a payload in clear, for a flag that was mistyped.
        v.retain(|x| x != "--no-passphrase");
        if !v.is_empty() {
            let q: Vec<String> = v.iter().map(|x| format!("'{x}'")).collect();
            let (a, b, n) = if v.len() == 1 {
                ("a similar", "exists", "")
            } else {
                ("some similar", "exist", "s")
            };
            let _ = write!(m, "\n\n  tip: {a} {what}{n} {b}: {}", q.join(", "));
        }
    }
    let mut out = format!("error: {m}\n");
    if let Some(V::StyledStr(u)) = e.get(K::Usage) {
        // clap writes the flag it guessed into the usage line too.
        let mut u = u.to_string();
        if !argv.iter().any(|t| t == "--no-passphrase") {
            u = u.replace(" --no-passphrase", " [OPTIONS]");
        }
        let _ = write!(out, "\n{u}\n");
    }
    out.push_str("\nFor more information, try '--help'.\n");
    out
}

fn run() -> i32 {
    // §6d, and the ORDERING IS THE FIX. This must decide before
    // `Cli::parse()`: clap names the offending VALUE in its error for every
    // shape that has no declared flag to blame, so a guard placed one line
    // lower has already lost. `me --nosuchflag <ms1>` is the test that tells
    // the two apart -- via the guard it is exit 8 (REFUSED) with this wording,
    // via clap it is exit 64 naming the flag.
    //
    // argv is read as OsString (`env::args()` panics on a non-UTF-8 token).
    // The guard sees a lossy copy, so it still runs first (exit-code spec §3
    // test 1's exception); only then is a non-UTF-8 token refused, at USAGE
    // (64), without echoing it (it may be secret).
    let argv_os: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let argv: Vec<String> = argv_os
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if let Some(msg) = argv_secret_guard(&argv) {
        eprintln!("me: {msg}");
        return EXIT_REFUSED;
    }
    if argv_os.iter().any(|a| a.to_str().is_none()) {
        eprintln!("me: an argument is not valid UTF-8 (not shown: it may be secret)");
        return EXIT_USAGE;
    }
    // `me ndef ...` is bare `me ...`: drop the verb word before parsing, so the
    // two spellings cannot disagree on any converter flag.
    let removed = ndef_alias_argv(&argv);
    let (argv_os, argv) = match removed {
        Some(skip) => {
            let mut o = argv_os;
            o.remove(skip);
            let mut a = argv;
            a.remove(skip);
            (o, a)
        }
        None => (argv_os, argv),
    };
    let mut cli = match Cli::try_parse_from(&argv_os) {
        Ok(c) => c,
        Err(e) => return clap_exit(&e, &argv, removed),
    };
    if let Err(code) = apply_root_options(&mut cli, &argv) {
        return code;
    }

    if matches!(cli.command, Some(Command::GuiSchema)) {
        outln!(
            "{}",
            serde_json::to_string(&gui_schema::build_schema(&Cli::command())).unwrap_or_default()
        );
        return EXIT_OK;
    }
    if matches!(cli.command, Some(Command::Ndef { .. })) {
        // Unreachable by construction: `ndef_alias_argv` removed the verb word
        // from every invocation that parses, and a help request exits in clap.
        eprintln!("me: internal error: ndef was parsed as a verb");
        return EXIT_INTERNAL;
    }

    if let Some(Command::Bundle {
        r#in,
        manifest,
        preview,
        png,
        accept_coin_type_mismatch,
    }) = &cli.command
    {
        return run_bundle_cli(
            r#in.as_ref(),
            manifest.as_ref().filter(|p| !is_out_dash(p)),
            preview.as_ref(),
            *png,
            *accept_coin_type_mismatch,
        );
    }

    if let Some(Command::Sysw { cmd }) = &cli.command {
        return run_sysw(cmd);
    }
    if let Some(Command::Seal {
        payload,
        plaintext,
        out,
        seal_secret,
        // Read by `argv_secret_guard` off raw argv before `Cli::parse()` ever
        // ran, so there is nothing left to consult here. Destructured by name
        // rather than swallowed by `..` so that a reader of this match sees
        // the flag exists and finds the comment above.
        allow_argv_secret: _,
        in_path,
        iterations,
    }) = &cli.command
    {
        // `apply_root_options` has already refused a missing `--out`.
        let Some(out) = out else {
            eprintln!("me: seal needs --out FILE");
            return EXIT_USAGE;
        };
        return run_seal_cli(
            payload,
            in_path.as_ref(),
            plaintext,
            out,
            *seal_secret,
            *iterations,
        );
    }
    if let Some(Command::Hash {
        records,
        sealed,
        unsealed,
    }) = &cli.command
    {
        if *sealed == *unsealed {
            eprintln!("me: pass exactly one of --sealed or --unsealed");
            return EXIT_USAGE;
        }
        return run_hash_cli(records, *sealed);
    }

    // The output mode is judged from the command line alone, so it is decided
    // BEFORE any input is read (exit-code spec R2: usage first).
    if cli.out.is_none() && !(cli.hex || cli.base64 || cli.stdout) {
        eprintln!("me: choose an output mode: --out <file>, --stdout, --hex, or --base64");
        // Review N1: a fixed line, reading nothing. Since R2 decides the mode
        // before the input is read, F-421's referral can no longer come first,
        // so the pointer for a wallet export is given here instead.
        eprintln!(
            "      (a wallet export or descriptor is packed with \
             `me sysw pack --as <descriptor|md1>`, not converted here)"
        );
        return EXIT_USAGE;
    }

    // Read into a Zeroizing buffer so the input (incl. read_to_string's
    // allocation, which a secret could reach via --in) is scrubbed on drop —
    // defense-in-depth on top of the ms1 refusal.
    // FIX_stdio_contract D6: an `--out` that is the `--in` file is refused
    // before the input is read.
    if let Some(code) = refuse_out_is_in(cli.out.as_deref(), cli.r#in.as_ref(), "--out") {
        return code;
    }
    let mut input = Zeroizing::new(String::new());
    if let Some(path) = cli.r#in.as_ref().filter(|p| !is_stdin_dash(p)) {
        match std::fs::read_to_string(path) {
            Ok(s) => *input = s, // moves the buffer into the Zeroizing wrapper
            Err(e) => {
                eprintln!("me: cannot read the --in file: {e}");
                return read_err_code(&e);
            }
        }
    } else {
        stdin_hint("the md1, mk1 or mt1 string", true);
        if let Err(e) = read_to_zeroizing(&mut std::io::stdin().lock()).map(|s| input = s) {
            eprintln!("me: cannot read stdin: {e}");
            return read_err_code(&e);
        }
    }
    // FIX_stdio_contract D8 (§6j J4): one leading U+FEFF is not part of the text.
    input = strip_leading_bom(input);

    // NOTHING PIPED IN gets its own sentence, not a decode failure's. Before
    // this, empty input reached `convert` and came back
    // "not a bech32 string (no '1' separator / empty HRP)" -- describing input
    // the operator never gave as malformed, and disagreeing with
    // `me sysw pack`, which has always said "no ... given (pipe it in, or
    // --in FILE)" for the same situation. Its CODE is INVALID (2): in a
    // pipeline an empty stdin nearly always means the step before failed
    // (exit-code spec decision 3). A new user's first action
    // is exactly this one. (The verb it used to agree with was `me tx`, which
    // has since moved to `mt encode --qr`; the agreement is with the
    // remaining verbs, and it still has to hold.)
    if input.trim().is_empty() {
        eprintln!("me: no input given (pipe an md1/mk1/mt1 string in, or --in FILE)");
        return EXIT_INVALID;
    }

    // Capture the plate-budget flag before the input is dropped.
    let too_long = mnemonic_engrave::exceeds_plate_budget(&input);

    // F-421 — captured HERE, before the Zeroizing scrub, because the referral
    // below needs the VERDICT and must never keep a copy of the bytes. It is a
    // bool: nothing about the input escapes this line.
    let descriptor_shaped = mnemonic_engrave::descriptor::gate_opens(
        &mnemonic_engrave::descriptor::cascade::normalise(&input),
    );

    // Ruled 12-22: a card with a version, field, type or reserved bit that is
    // not read is refused by its sentence.
    if !is_ms(&input) {
        let card = [input.as_str()];
        if let Some(f) = mnemonic_engrave::card_fault::faults(&card, true).first() {
            eprintln!("me: {}", f.sentence);
            return EXIT_INVALID;
        }
    }

    let result = convert(&input);

    // Build the --echo line ONLY on the success path, where the input is a
    // verified PUBLIC md1/mk1/mt1 string. Building it before convert() (or on the
    // refusal path) would copy an ms1 secret into a heap String that escapes
    // the Zeroizing scrub of `input` — so the allocation must be unreachable
    // for ms1. We still wrap it in Zeroizing as belt-and-suspenders against any
    // future reordering of the refusal guard.
    let echo_line: Option<Zeroizing<String>> = if cli.echo && result.is_ok() {
        let s = input.trim();
        // Label from the classified format (convert() succeeded, so this is
        // md, mk or mt; ms was refused above).
        let label = match mnemonic_engrave::classify::classify(s) {
            Ok(mnemonic_engrave::classify::Format::Mk) => "mk1",
            Ok(mnemonic_engrave::classify::Format::Mt) => "mt1",
            _ => "md1",
        };
        Some(Zeroizing::new(format!("me: validated {label}: {s}")))
    } else {
        None
    };

    let suspect = result.is_err() && input.lines().any(possible_secret);
    drop(input); // Zeroizing scrubs the input buffer here

    let bytes = match result {
        Ok(b) => b,
        Err(ConvertError::RefusedSecret) => {
            eprintln!("me: {}", ConvertError::RefusedSecret);
            return i32::from(ConvertError::RefusedSecret.exit_code());
        }
        Err(e) => {
            if suspect {
                warn_possible_secret();
            }
            eprintln!("me: {e}");
            // F-421 — THE CONVERTER'S REFERRAL. `me` owns a top-level
            // `--in FILE` (this, the NDEF converter), so the operator's natural
            // `me --in wallet.txt --as descriptor` half-parses here and clap
            // tips `--base64` — a flag from the OTHER program — while nothing
            // names `sysw pack`. Filed from the 2026-08-28 journey walk (W3);
            // the in-tool twin of F-420.
            //
            // The predicate is §5.1's OWN shape gate, not a second one: a
            // concrete key expression, BlueWallet `Key: value` lines, or a JSON
            // wrapper. Sharing it is what stops the two surfaces disagreeing
            // about what "looks like a descriptor" means.
            if descriptor_shaped {
                eprintln!(
                    "me: that looks like a wallet DESCRIPTOR, and this command converts one \
                     md1/mk1/mt1 string to NFC bytes.\n      \
                     A descriptor is packed by a different verb, which asks how you want it \
                     on the plate:\n      \
                     \x20   me sysw pack --as <descriptor|md1> --in <your export file>"
                );
            }
            return i32::from(e.exit_code());
        }
    };

    if too_long {
        eprintln!("me: warning: input is long; it may exceed one plate (the device will reject with ErrTooLarge if so)");
    }
    if let Some(line) = &echo_line {
        eprintln!("{}", line.as_str());
    }

    // Emit per the selected output mode (one was chosen: checked above, before
    // the input was read). Human guidance -> stderr only.
    if let Some(path) = &cli.out {
        if let Err(code) = write_out(path, "--out", &bytes) {
            return code;
        }
        use mnemonic_engrave::io::write::{existing, Existing};
        if !matches!(existing(path), Ok(Existing::Stream)) {
            eprintln!("me: wrote {} NDEF bytes to {}", bytes.len(), path.display());
        }
    } else {
        // F-244: all three stdout modes carry the SAME bytes; gating raw and not
        // hex would teach the operator to reach for hex. `--out` was already
        // owner-only via write_private -- these were the paths that were not.
        if let (false, Some(mode)) = (cli.allow_world_readable, stdout_world_readable_mode()) {
            refuse_world_readable_stdout(mode);
            return EXIT_REFUSED;
        }
        if cli.hex {
            let s: String = bytes.iter().fold(String::new(), |mut acc, b| {
                let _ = write!(acc, "{b:02x}");
                acc
            });
            outln!("{s}");
        } else if cli.base64 {
            outln!("{}", base64_encode(&bytes));
        } else {
            stdout_out::write(&bytes);
        }
    }
    EXIT_OK
}

fn run_bundle_cli(
    in_path: Option<&PathBuf>,
    manifest_path: Option<&PathBuf>,
    preview_dir: Option<&PathBuf>,
    png: bool,
    accept_coin_type_mismatch: bool,
) -> i32 {
    // FIX_stdio_contract D6: a `--manifest` that is the `--in` file is refused
    // before the input is read.
    if let Some(code) = refuse_out_is_in(manifest_path.map(PathBuf::as_path), in_path, "--manifest")
    {
        return code;
    }
    let mut input = Zeroizing::new(String::new());
    if let Some(path) = in_path.filter(|p| !is_stdin_dash(p)) {
        match std::fs::read_to_string(path) {
            Ok(s) => *input = s,
            Err(e) => {
                eprintln!("me: cannot read the --in file: {e}");
                return read_err_code(&e);
            }
        }
    } else {
        stdin_hint("the public strings, one per line,", true);
        if let Err(e) = read_to_zeroizing(&mut std::io::stdin().lock()).map(|s| input = s) {
            eprintln!("me: cannot read stdin: {e}");
            return read_err_code(&e);
        }
    }
    // FIX_stdio_contract D8 (§6j J4): one leading U+FEFF is not part of the text.
    input = strip_leading_bom(input);

    // Ruled 12-22. An `ms1` anywhere keeps `run_bundle`'s refusal, which reads
    // no line first.
    let lines: Vec<&str> = input.lines().map(str::trim).collect();
    if !lines.iter().any(|l| is_ms(l)) {
        if let Some(f) = mnemonic_engrave::card_fault::faults(&lines, true).first() {
            if f.record.is_none() {
                eprintln!("{}", card_refusal(f, 0));
            } else {
                eprintln!("me: {}", f.sentence);
            }
            return EXIT_INVALID;
        }
    }

    let mut manifest = match mnemonic_engrave::bundle::run_bundle(&input) {
        Ok(m) => m,
        Err(e) => {
            if input.lines().any(possible_secret) {
                warn_possible_secret();
            }
            // A string that is no good by itself is named by its line. An ms1
            // is refused whatever else is there.
            match mnemonic_engrave::bundle::bad_line(&input) {
                Some(n) if !lines.iter().any(|l| is_ms(l)) => eprintln!("me: line {n}: {e}"),
                _ => eprintln!("me: {e}"),
            }
            return i32::from(e.exit_code());
        }
    };

    // SPEC_network_rule_rest §3.3: before anything is rendered or written.
    // The hard rule comes first, and the flag does not lift it.
    if let Some(refusal) = mnemonic_engrave::coin_type::both_networks(&manifest) {
        eprintln!("me: {refusal}");
        return EXIT_REFUSED;
    }
    // A set that md does not seat is no backup. No flag lifts this either.
    // One that only lacks key cards goes on; `Manifest::checklist` says so.
    // Nor is there a verdict on several md1 cards.
    let judged = match manifest.judged.take() {
        Some(judged) => Ok(judged),
        None => mnemonic_engrave::coin_type::seating(&manifest),
    };
    let notes = match judged {
        Ok(Judged {
            verdict: Verdict::Conflict(why) | Verdict::Several(why),
            ..
        }) => {
            eprintln!("me: {}", why.refusal);
            return EXIT_REFUSED;
        }
        Ok(judged) => judged.notes,
        Err(e) => {
            eprintln!("me: {e}");
            return EXIT_INVALID;
        }
    };
    let found = mnemonic_engrave::coin_type::of_manifest(&manifest);
    if let Some(code) = judge_coin_types(&found, accept_coin_type_mismatch) {
        return code;
    }
    print_notes(&notes);
    if let Some((line, first)) = mnemonic_engrave::bundle::repeated_card(&input) {
        eprintln!(
            "me: note — the md1 card on line {line} is the same as the one on line {first}, so its \
             plate is counted twice. If you did not mean that, give it once."
        );
    }

    // Phase B: optional plate previews via the `me-preview` sidecar. Without
    // --preview this block is skipped entirely → byte-for-byte Phase A output.
    if let Some(dir) = preview_dir {
        // P1b (bh-me-I10): the manifest is never a plate preview. Decided from the
        // flags, before the sidecar is located, the directory is checked or
        // anything is rendered or written.
        if let Some(m) = manifest_path {
            let planned = planned_plate_paths(&manifest, dir, png);
            let eps: Vec<Endpoint<'_>> = planned
                .iter()
                .map(|(_, p)| Endpoint::Path(p.as_path()))
                .collect();
            if let Some(i) = same_file(Endpoint::Path(m), &eps) {
                refuse_manifest_is_plate(&planned[i].1);
                return EXIT_REFUSED;
            }
        }
        if let Some(code) = wire_previews(&mut manifest, dir, png) {
            return code; // a non-zero outcome (version mismatch / render fail).
        }
        // P1f: the plates now exist, so identity is by file; this also catches an
        // alias that appeared during rendering. No manifest is written.
        if let Some(m) = manifest_path {
            let rendered: Vec<std::path::PathBuf> = manifest
                .plates
                .iter()
                .filter_map(|pl| pl.preview.as_ref().map(std::path::PathBuf::from))
                .collect();
            let eps: Vec<Endpoint<'_>> = rendered
                .iter()
                .map(|p| Endpoint::Path(p.as_path()))
                .collect();
            if let Some(i) = same_file(Endpoint::Path(m), &eps) {
                refuse_manifest_is_plate(&rendered[i]);
                return EXIT_REFUSED;
            }
        }
    }

    let json = match serde_json::to_string_pretty(&manifest) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("me: cannot serialize manifest: {e}");
            return EXIT_INTERNAL;
        }
    };
    if let Some(path) = manifest_path {
        if let Err(code) = write_out(path, "--manifest", json.as_bytes()) {
            return code;
        }
        use mnemonic_engrave::io::write::{existing, Existing};
        if !matches!(existing(path), Ok(Existing::Stream)) {
            eprintln!("me: wrote manifest to {}", path.display());
        }
    } else {
        outln!("{json}");
        if let Some(mode) = stdout_world_readable_mode() {
            eprintln!(
                "me: WARNING — others on this computer can read the file the manifest went to \
                 (mode {mode:04o}). It names the wallet's public keys: whoever has them sees its \
                 addresses and balance, and cannot spend. `chmod 600` on that file closes it; \
                 `me bundle --manifest <file>` writes a file that only you can read."
            );
        }
    }
    eprint!("{}", manifest.checklist());
    EXIT_OK
}

/// One line per coin-type mismatch. Without the flag they are refusals and
/// the run ends (8); with it they are warnings.
fn judge_coin_types(found: &[mnemonic_engrave::coin_type::Finding], accept: bool) -> Option<i32> {
    for f in found {
        if accept {
            eprintln!("{}", f.accepted());
        } else {
            eprintln!("me: {}", f.refusal());
        }
    }
    (!accept && !found.is_empty()).then_some(EXIT_REFUSED)
}

// `out: &Path`, not `&PathBuf` — clippy::ptr_arg is warn-by-default and the
// plan's own `-D warnings` gate would reject it. Call sites deref-coerce.
fn run_seal_cli(
    payload: &[String],
    in_path: Option<&PathBuf>,
    plaintext: &[String],
    out: &std::path::Path,
    seal_secret: bool,
    iterations: u32,
) -> i32 {
    use mnemonic_engrave::classify::{classify, Format};
    use mnemonic_engrave::seal::{self, pubhash, Payload};

    // WHERE THE RECORDS COME FROM, and why the zeroizing changed with it
    // (F-102). This used to read "these records are NOT zeroized ... §9 puts
    // them on argv, so /proc/$PID/cmdline already exposes them — the heap copy
    // is not the binding exposure". That reasoning was sound and is now
    // obsolete: with --in and stdin, a record can arrive over a PRIVATE
    // channel, and then the heap copy IS the binding exposure. So the private
    // path reads into a Zeroizing buffer, exactly as `convert` and `bundle` do.
    //
    // argv survives for fixtures and tests, and warns when it carries a seed.
    // `--iterations` is a setting, judged from the command line alone, so it
    // is refused before any input is read (exit-code spec R2). Same words as
    // `seal::seal`'s own range check, which stays as the library's backstop.
    if !(seal::wire::MIN_ITERATIONS..=seal::wire::MAX_ITERATIONS).contains(&iterations) {
        let e = seal::SealError::Iterations(iterations);
        eprintln!("me: {e}");
        return i32::from(e.exit_code());
    }

    let mut input = Zeroizing::new(String::new());
    let from_argv = !payload.is_empty();
    let mut secret: Vec<String> = if from_argv {
        if in_path.is_some() {
            eprintln!("me: pass records on argv OR via --in, not both");
            return EXIT_USAGE;
        }
        payload.to_vec()
    } else {
        // FIX_stdio_contract D6: an `--out` that is the `--in` file is refused
        // before the input is read.
        if let Some(code) = refuse_out_is_in(Some(out), in_path, "--out") {
            return code;
        }
        if let Some(path) = in_path.filter(|p| !is_stdin_dash(p)) {
            match std::fs::read_to_string(path) {
                Ok(s) => *input = s,
                Err(e) => {
                    eprintln!("me: cannot read the --in file: {e}");
                    return read_err_code(&e);
                }
            }
        } else {
            stdin_hint("the records to seal, one per line,", true);
            if let Err(e) = read_to_zeroizing(&mut std::io::stdin().lock()).map(|s| input = s) {
                eprintln!("me: cannot read stdin: {e}");
                return read_err_code(&e);
            }
        }
        // FIX_stdio_contract D8 (§6j J4): one leading U+FEFF is not part of the text.
        input = strip_leading_bom(input);
        // Split on '\n' ONLY, and do not trim. A CRLF line ending is read as an
        // LF (§6j J4, ruled 2026-12-09 over §6.4/§9): one `\r` immediately
        // before each `\n` is removed, every piece but the last (the one after
        // the final `\n`). `encode_section` still scans the record for `\r`, so
        // a CR anywhere else in a record, or on a last line with no LF, is
        // refused. Dropping empty lines is not normalisation; a `\r\n` blank
        // line becomes an empty piece and is dropped with them.
        let mut pieces: Vec<&str> = input.split('\n').collect();
        let last = pieces.len() - 1;
        for piece in &mut pieces[..last] {
            *piece = piece.strip_suffix('\r').unwrap_or(piece);
        }
        pieces
            .into_iter()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    };
    // Do NOT trim here. `encode_section` scans the record for `\r` (a CR
    // anywhere in a record is refused, §6.4), and trimming first would strip a
    // leading/trailing CR before that check ever sees it.
    // `encode_section` trims internally, once, after the CR scan.
    let mut public: Vec<String> = plaintext.to_vec(); // &[String] -> Vec<String>
    mnemonic_engrave::card_fault::lowercase_cards(&mut secret);
    mnemonic_engrave::card_fault::lowercase_cards(&mut public);
    if secret.is_empty() && public.is_empty() {
        // Nothing on argv, so `--in` or stdin was read and was empty: an
        // empty input, INVALID (exit-code spec decision 3).
        eprintln!("me: nothing to seal");
        return EXIT_INVALID;
    }

    // §9: seed material needs the explicit opt-in. Best-effort anti-footgun, not
    // a security boundary — it exists so nobody seals a seed by ACCIDENT, not to
    // stop anyone who means to. Covers ms1 and a bare BIP-39 mnemonic, which are
    // the same secret; `classify` wants a bech32 `1`, so it misses the mnemonic.
    let is_seed =
        |r: &String| matches!(classify(r), Ok(Format::Ms)) || seal::passphrase::is_valid(r);

    // F-102: argv is a public channel. If a seed came in that way, say so --
    // once, loudly, and without refusing, because fixtures legitimately use it
    // and a hard failure would only teach people to quote their way around it.
    // The leak has already happened by the time this prints; the warning exists
    // so the operator knows to treat that seed as compromised rather than
    // discovering it later.
    if from_argv && secret.iter().any(is_seed) {
        eprintln!(
            "me: WARNING -- seed material was passed on the COMMAND LINE.\n    \
             /proc/<pid>/cmdline is world-readable without hidepid, `ps` shows it, and your\n    \
             shell has already written it to history. Treat this seed as EXPOSED.\n    \
             For real seed material use --in <file> or stdin instead."
        );
    }
    if !seal_secret && secret.iter().any(is_seed) {
        eprintln!(
            "me: refusing to seal seed material (ms1 or a BIP-39 mnemonic) without \
             --seal-secret.\n    \
             Re-run with --seal-secret if that is what you intend."
        );
        return EXIT_REFUSED;
    }

    // Ruled 12-22: a record is counted in its own list, as `seal` counts. The
    // two lists are read together: a set may have strings in both.
    let all: Vec<&str> = public
        .iter()
        .chain(secret.iter())
        .map(|r| r.as_str())
        .collect();
    if let Some(f) = mnemonic_engrave::card_fault::faults(&all, true).first() {
        eprintln!("{}", card_refusal(f, public.len()));
        return EXIT_INVALID;
    }

    let sealed = match seal::seal(
        Payload {
            public: public.clone(),
            secret,
        },
        iterations,
    ) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("me: {e}");
            return i32::from(e.exit_code());
        }
    };

    let uf2 = seal::uf2::to_uf2(&sealed.blob);
    // Before the write: with no passphrase shown there is no payload.
    if let Some(p) = &sealed.passphrase {
        if let Err(code) = show_passphrase(p) {
            return code;
        }
        eprintln!();
    }
    if let Err(code) = write_out(out, "--out", &uf2) {
        return code;
    }

    // STDERR, always (§2.3).
    eprintln!("me: wrote {} bytes to {}", uf2.len(), out.display());
    if !public.is_empty() {
        // TRIM here. `public` now holds raw argv (the CR fix removed the CLI
        // trim), but the blob's public section is what `encode_section` emits —
        // trimmed. Hashing the untrimmed form prints a value the device can
        // never display: measured, one leading space gives a BYTE-IDENTICAL
        // blob and a different hash, on the only integrity control an unsealed
        // payload has. `check_public` and `run_hash_cli` already trim.
        let refs: Vec<&str> = public.iter().map(|s| s.trim()).collect();
        let h = pubhash::public_data_hash(&refs, sealed.passphrase.is_some());
        eprintln!();
        eprintln!(
            "public data hash ({} records, {}):",
            public.len(),
            if sealed.passphrase.is_some() {
                "SEALED"
            } else {
                "UNSEALED"
            }
        );
        eprintln!("    {}", pubhash::format_hash(&h));
        eprintln!("RECORD THIS WHOLE LINE. The device shows the same value; if it");
        eprintln!("differs, the payload has been altered or its encryption removed.");
    }
    eprintln!();
    // picotool goes by the name's ending: it would write a `.bin` as it stands to
    // 0x10000000, over the firmware.
    let named = out
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("uf2"));
    eprintln!(
        "load:  picotool load --verify {}{}   (machine in BOOTSEL)",
        out_word(out),
        if named { "" } else { " -t uf2" }
    );
    eprintln!("wipe:  picotool erase -r 0x10E00000 0x10E10000");
    eprintln!(
        "Wipe before you load: a load writes only this payload's own bytes, so the end of an"
    );
    eprintln!("older, longer payload stays in flash.");
    EXIT_OK
}

fn run_hash_cli(records: &[String], sealed: bool) -> i32 {
    use mnemonic_engrave::seal::{pubhash, record};
    if records.is_empty() {
        // `hash` reads its records from argv only, so none is a missing
        // argument: USAGE (exit-code spec decision 3 keeps that at 64).
        eprintln!("me: no records given");
        return EXIT_USAGE;
    }
    let mut trimmed: Vec<String> = records.iter().map(|s| s.trim().to_string()).collect();
    mnemonic_engrave::card_fault::lowercase_cards(&mut trimmed);
    // Ruled 12-22.
    if let Some(f) = mnemonic_engrave::card_fault::faults(&trimmed, true).first() {
        eprintln!("{}", card_refusal(f, 0));
        return EXIT_INVALID;
    }
    for (i, r) in trimmed.iter().enumerate() {
        match record::validate_record(r) {
            Err(e) => {
                eprintln!("me: record {i}: {e}");
                return EXIT_INVALID;
            }
            // §6.3 forbids a secret in the public section, so hashing one would
            // print a confident value for a payload no device could ever hold.
            Ok(k) if k.is_secret() => {
                eprintln!(
                    "me: record {i} is secret material; the public-data hash \
                           covers public records only"
                );
                return EXIT_INVALID;
            }
            Ok(_) => {}
        }
    }
    let refs: Vec<&str> = trimmed.iter().map(|s| s.as_str()).collect();
    // Same card-set decode `me seal --plaintext` applies, so `me hash` cannot
    // bless a record list that `me seal` would refuse.
    if let Err(e) = record::decode_public_set(&refs) {
        eprintln!("me: {e}");
        return EXIT_INVALID;
    }
    outln!(
        "{}",
        pubhash::format_hash(&pubhash::public_data_hash(&refs, sealed))
    );
    eprintln!(
        "me: this is the number the device shows for a `me seal` payload; for a `me sysw pack` \
         payload it shows another number, which `me sysw show <FILE>` prints."
    );
    EXIT_OK
}

/// P1a: the paths the render loop would write, one `(plate number, path)` per
/// plate it renders (not `ms1`, and carrying a string), built by the same
/// helper `preview::render_plate` uses.
fn planned_plate_paths(
    manifest: &mnemonic_engrave::manifest::Manifest,
    dir: &std::path::Path,
    png: bool,
) -> Vec<(usize, std::path::PathBuf)> {
    use mnemonic_engrave::manifest::PlateKind;
    manifest
        .plates
        .iter()
        .filter(|pl| pl.kind != PlateKind::Ms1 && pl.string.is_some())
        .map(|pl| {
            (
                pl.plate,
                mnemonic_engrave::preview::plate_path(dir, pl.plate, png),
            )
        })
        .collect()
}

/// P1c: the refusal. The plate is named by the file name `me` gave it; the
/// two paths typed are not printed (MBG-W8, architect-me-clap-echo-1208 Q1).
/// Exit code 8 (REFUSED: a different destination waives it) is the caller's.
fn refuse_manifest_is_plate(plate: &std::path::Path) {
    let name = plate
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    eprintln!(
        "me: --manifest names the same file as the plate preview {name} in the --preview \
         directory; write the manifest to a new name"
    );
}

/// Wire `--preview` into the manifest, rendering each public plate via the
/// `me-preview` sidecar.
///
/// Returns:
///   - `None` to continue (the common case): either previews were rendered, or
///     the sidecar is absent and we degrade gracefully (note on stderr, exit 0).
///   - `Some(code)` to stop now: a named sidecar that is missing, a version
///     mismatch or unreadable version, a target that is not a writable
///     directory, a sidecar that fails to spawn or render → `EXIT_IO` (32: a
///     helper the user asked for failed, exit-code spec R9 and §7e); a
///     directory already holding plate artifacts → `EXIT_REFUSED` (8: a clean
///     destination waives it).
fn wire_previews(
    manifest: &mut mnemonic_engrave::manifest::Manifest,
    dir: &std::path::Path,
    png: bool,
) -> Option<i32> {
    use mnemonic_engrave::manifest::PlateKind;
    use mnemonic_engrave::preview;

    // Explicit opt-in: `ME_PREVIEW_BIN` names a specific sidecar binary and takes
    // precedence over co-located discovery. Read it here in the wrapper (before the
    // version gate) so `locate_in` stays pure. A set-but-missing path is a FAIL-LOUD
    // helper failure (EXIT_IO, R9): the user vouched for a specific binary that isn't
    // there, so silently degrading — or falling back to exe-adjacent — would be
    // surprising. (An empty value is treated as unset.)
    let explicit_env = std::env::var_os("ME_PREVIEW_BIN")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from);
    if let Some(p) = &explicit_env {
        if !p.is_file() {
            eprintln!(
                "me: ME_PREVIEW_BIN={} does not point to an existing file \
                 (set it to the me-preview binary, or unset it for co-located discovery)",
                p.display()
            );
            return Some(EXIT_IO);
        }
    }

    // Discover the sidecar. `explicit_env`, if set, is now known to exist and takes
    // precedence; otherwise co-located-only. Absent → graceful degrade (note, exit 0).
    let sidecar = match preview::locate_sidecar(explicit_env.as_deref()) {
        Some(p) => p,
        None => {
            eprintln!("me: preview skipped (install me-preview)");
            return None;
        }
    };

    // Version-gate: the sidecar must match this crate's version exactly.
    let expected = env!("CARGO_PKG_VERSION");
    match preview::sidecar_version(&sidecar) {
        Ok(found) if found == expected => {}
        Ok(found) => {
            // F-588: the refusal was accurate and loud, and the RECOVERY was
            // undiscoverable from it -- `scripts/build-preview.sh` writes to
            // `target/release/`, while discovery is "alongside the `me`
            // executable" ($PATH is deliberately not searched), so the copy
            // step is the part nobody guesses.
            //
            // Both lines below were RUN before being printed here: the script
            // rebuilt 0.7.0 -> 0.10.0, the copy put it beside `me`, and the
            // command that had just been refused rendered plate-1.png.
            eprintln!(
                "me: me-preview version mismatch: sidecar is {found:?}, expected {expected:?}; \
                 refusing to render.\n      \
                 The sidecar is found ALONGSIDE the `me` executable, not on $PATH, so it does \
                 not follow a `cargo install` of `me`. From the mnemonic-engrave checkout:\n      \
                 \x20   ./scripts/build-preview.sh\n      \
                 \x20   cp target/release/me-preview {}",
                // The command is run in the checkout, not here.
                shell_word(&std::path::absolute(&sidecar).unwrap_or(sidecar))
            );
            return Some(EXIT_IO);
        }
        Err(e) => {
            eprintln!("me: cannot determine me-preview version: {e}");
            return Some(EXIT_IO);
        }
    }

    // The output directory must exist and be writable.
    if !dir.is_dir() {
        eprintln!(
            "me: the --preview directory does not exist or is not a directory. Make it first \
             (`mkdir`), then run the command again"
        );
        return Some(EXIT_IO);
    }

    // Fail-closed (F8): refuse a dir that already holds foreign `plate-*` artifacts
    // (e.g. higher-index plates from a prior run) so they can't mix into this
    // manifest. We refuse rather than delete — never clobber a user file that
    // happens to match. Scanned once, here, before any render; the loop's own
    // writes below are not re-scanned.
    match std::fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if is_plate_artifact(name) {
                        eprintln!(
                            "me: the --preview directory already contains plate artifacts \
                             (e.g. {name}); use an empty/clean directory"
                        );
                        return Some(EXIT_REFUSED);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("me: cannot scan the --preview directory: {e}");
            return Some(EXIT_IO);
        }
    }

    // Render each PUBLIC plate; ms1 is never rendered (no secret leaves `me`).
    let planned = planned_plate_paths(manifest, dir, png);
    for plate in manifest.plates.iter_mut() {
        if plate.kind == PlateKind::Ms1 {
            continue;
        }
        let Some(string) = plate.string.as_deref() else {
            continue;
        };
        match preview::render_plate(&sidecar, string, dir, plate.plate, png) {
            Ok(path) => {
                eprintln!("me: rendered plate {} → {path}", plate.plate);
                plate.preview = Some(path);
            }
            Err(e) => {
                eprintln!("me: {e}");
                // The folder held no plate file before (checked above), so these
                // are this run's own, and the next run is not refused for them.
                let ours = planned.iter().filter(|(n, _)| *n <= plate.plate);
                let gone = ours.filter(|(_, p)| std::fs::remove_file(p).is_ok());
                if gone.filter(|(n, _)| *n < plate.plate).count() > 0 {
                    eprintln!(
                        "me: the plates drawn before it were taken away again, so the folder is \
                         as it was"
                    );
                }
                // A sidecar that was found and failed -- to spawn, to render,
                // or to produce a usable file -- is IO (32): exit-code spec §7e.
                return Some(i32::from(e.exit_code()));
            }
        }
    }
    None
}

/// True if `name` is a preview plate artifact this tool writes: a `plate-` prefix
/// AND a `.svg`/`.png` extension. Used by the F8 dirty-dir scan. Fail-closed: it
/// must not over-match unrelated files (`notes.txt`, `plate.txt`, `plateau.svg`).
fn is_plate_artifact(name: &str) -> bool {
    name.starts_with("plate-") && (name.ends_with(".svg") || name.ends_with(".png"))
}

// The P0 moving set now lives in the LIBRARY half (`src/io.rs`). The binary
// keeps `read_records`, `emit` and every `refuse_*` -- the acts and the
// announcements -- and consumes the decisions from here.
//
// `write_private` joined them in P1 row 6. It was 21 lines of pure mechanism
// with no `Class`, no `EXIT_*` and no policy in it, and the second consumer
// needs the same F-244 fix rather than its own copy of it -- a fix duplicated
// across two repositories is one that gets applied in one of them.
//
// WHAT STAYS HERE IS THE REASON, because the reason is `me`'s: F10 (D5-2) --
// NDEF and manifest artifacts embed or depict md1/mk1 material, so on a
// multi-user host their at-rest copies must not be world- or group-readable.
// The crate is told to create a file owner-only; it is not told what is in it.
use mnemonic_engrave::io::observation::PayloadKind;
use mnemonic_engrave::io::write::{same_file, write_private, Endpoint};

/// What `--out` named, seen before and after a failed write (W2).
#[derive(PartialEq)]
enum OutState {
    /// A regular file: (dev, ino, len, mtime seconds, mtime nanoseconds).
    Regular(u64, u64, u64, i64, i64),
    /// `NotFound`, including a dangling symlink.
    Absent,
    /// Anything else, and every path that names a standard stream.
    Other,
}

/// True if `p` as typed, or its canonical parent joined with its name, starts
/// with `/dev/` or `/proc/`.
fn names_device_dir(p: &std::path::Path) -> bool {
    let starts = |q: &std::path::Path| {
        let t = q.to_string_lossy();
        t.starts_with("/dev/") || t.starts_with("/proc/")
    };
    if starts(p) {
        return true;
    }
    let parent = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => std::path::Path::new("."),
    };
    match (std::fs::canonicalize(parent), p.file_name()) {
        (Ok(c), Some(name)) => starts(&c.join(name)),
        _ => false,
    }
}

/// W2: a path that names a standard stream: the path, or a hop of its symlink
/// chain (`read_link`, repeated), starts with `/dev/` or `/proc/`.
fn names_standard_stream(path: &std::path::Path) -> bool {
    let mut cur = path.to_path_buf();
    for _ in 0..40 {
        if names_device_dir(&cur) {
            return true;
        }
        let Ok(target) = std::fs::read_link(&cur) else {
            return false;
        };
        cur = if target.is_absolute() {
            target
        } else {
            match cur.parent() {
                Some(d) => d.join(target),
                None => target,
            }
        };
    }
    false
}

fn out_state(path: &std::path::Path) -> OutState {
    if names_standard_stream(path) {
        return OutState::Other;
    }
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                OutState::Regular(m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec())
            }
            #[cfg(not(unix))]
            {
                let t = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or((0, 0), |d| {
                        (d.as_secs() as i64, i64::from(d.subsec_nanos()))
                    });
                OutState::Regular(0, 0, m.len(), t.0, t.1)
            }
        }
        Ok(_) => OutState::Other,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => OutState::Absent,
        Err(_) => OutState::Other,
    }
}

#[cfg(all(unix, test))]
std::thread_local! {
    static MODE_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// `write_private` asks for 0600, and a file system without modes (FAT, exFAT: a
/// USB stick) drops it and reports success. So the mode is read back after the
/// write: one line when others can reach the file, in the toolkit's words. The file
/// is named by its flag, as in [`write_out`].
#[cfg(unix)]
fn open_mode_line(path: &std::path::Path, flag: &str) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    if !matches!(out_state(path), OutState::Regular(..)) {
        return None;
    }
    let mode = std::fs::metadata(path).ok()?.permissions().mode();
    #[cfg(test)]
    MODE_CHECKS.with(|n| n.set(n.get() + 1));
    (mode & 0o077 != 0).then(|| {
        format!(
            "me: warning: file permissions not restricted on this filesystem; protect the \
             {flag} file"
        )
    })
}

#[cfg(not(unix))]
fn open_mode_line(_path: &std::path::Path, _flag: &str) -> Option<String> {
    None
}

/// `--out`, `--manifest`, `seal --out`: `write_private`, and on failure the W2
/// line (ruling T6 with R5 as amended): one last stderr line, exit 32 (IO). The state
/// sentence is said only when a second look confirms it. The file is named by
/// `flag`, never by the path typed (MBG-W8, architect-me-clap-echo-1208 Q1).
fn write_out(path: &std::path::Path, flag: &str, bytes: &[u8]) -> Result<(), i32> {
    write_out_checked(path, flag, bytes, None)
}

fn write_out_checked(
    path: &std::path::Path,
    flag: &str,
    bytes: &[u8],
    payload: Option<PayloadKind>,
) -> Result<(), i32> {
    use mnemonic_engrave::io::write::{write_private_nonterminal, TerminalOutput};
    let before = out_state(path);
    let result = if payload.is_some() {
        write_private_nonterminal(path, bytes)
    } else {
        write_private(path, bytes)
    };
    let Err(e) = result else {
        // FIX_stdio_contract D7 (§6j J8): replacing an existing regular file is
        // said, right after the write and before any line printed after it.
        if matches!(before, OutState::Regular(..)) {
            eprintln!("{}", replaced_line(path, flag));
        }
        // A wipe image holds nothing to protect.
        if payload != Some(PayloadKind::CarriesNoSecret) {
            if let Some(line) = open_mode_line(path, flag) {
                eprintln!("{line}");
            }
        }
        return Ok(());
    };
    if let Some(kind) = payload {
        if e.get_ref()
            .is_some_and(|cause| cause.is::<TerminalOutput>())
        {
            refuse_terminal_destination(bytes.len(), kind);
            if !passphrase_void().is_empty() {
                eprintln!("\nme:{}", passphrase_void());
            }
            return Err(EXIT_REFUSED);
        }
    }
    let after = out_state(path);
    let tail = match (&before, &after) {
        (OutState::Regular(..), OutState::Regular(..)) if before == after => {
            ". It is unchanged.".to_string()
        }
        (OutState::Absent, OutState::Absent) => ". Nothing was written.".to_string(),
        _ if path.is_dir() => ". Nothing was written.".to_string(),
        _ => String::new(),
    };
    // The passphrase is shown before the write, so it is on the screen with no
    // payload it belongs to, perhaps beside an older file with its own.
    let void = if tail.is_empty() {
        ""
    } else {
        passphrase_void()
    };
    eprintln!("me: cannot write the output: the {flag} file: {e}{tail}{void}");
    Err(EXIT_WRITE)
}
use mnemonic_engrave::io::{no_records_guard, split_record_stream, write_block, WriteBlock};

/// **`me`'s POLICY, over `io::fd`'s MECHANISM — and the mask is the whole of
/// the split.**
///
/// `io::fd::stdout_mode` hands back the raw `mode & 0o777` of a regular-file
/// stdout, or `None` for a character device or a failed `fstat`. Deciding that
/// `0o044` — read for group or other — is what disqualifies a destination is
/// **`me`'s ruling and nobody else's**: `mt` rules `0o077`, refusing a
/// group-WRITABLE destination too, because someone who can write the file can
/// alter the strings before they are cut into metal.
///
/// That disagreement is deliberate and P0 does not settle it. Keeping the mask
/// **here** is what stops it being settled by accident: a `0o044` published as
/// shared *mechanism* would let a later phase delete `mt`'s stricter refusal
/// while citing a real uniformity ruling — silent reconciliation in favour of
/// the weaker rule, on the path where the artifact is cut into metal.
fn stdout_world_readable_mode() -> Option<u32> {
    mnemonic_engrave::io::fd::stdout_mode().filter(|mode| mode & 0o044 != 0)
}

/// Report a [`WriteBlock`] and yield the exit code, or `None` to proceed.
fn refuse_write_block(b: WriteBlock, len: usize) -> Option<i32> {
    match b {
        WriteBlock::None => None,
        // F-259: the KIND is forwarded, not discarded. Matching this as
        // `Terminal(_)` and hard-coding the wording is the exact edit that
        // re-created the defect under a clean build, clean clippy and a green
        // suite -- so `tests/terminal_destination.rs` asserts the emitted
        // WORDS, which is the only thing that noticed.
        // Both are REFUSED (8): a destination refusal that `--out` (or, for
        // the mode gate, `--allow-world-readable`) waives -- exit-code spec §3.
        WriteBlock::Terminal(kind) => {
            refuse_terminal_destination(len, kind);
            Some(EXIT_REFUSED)
        }
        WriteBlock::WorldReadable(mode) => {
            refuse_world_readable_stdout(mode);
            Some(EXIT_REFUSED)
        }
    }
}

/// F-253 — refuse to paint a bearer container across the operator's terminal,
/// and say what to run instead.
///
/// **The char-device exemption in `stdout_world_readable_mode` cannot catch
/// this, and its stated reason is false.** That comment justifies exempting
/// character devices with *"a terminal and `/dev/null` persist nothing, so
/// neither can leak"*. The `/dev/null` half is right and load-bearing —
/// `/dev/null` is mode 0666, so a mode-only test would refuse
/// `me … > /dev/null`. The terminal half is not: a terminal persists in
/// scrollback, and sessions are routinely logged. This finding was itself
/// captured through `script`.
///
/// **The shape is the operator's proposal, and `me seal` set the precedent** —
/// it already prints `load:`/`wipe:` lines for its own region. `pack` printed
/// none. So this is the sibling verb's behaviour, with `sysw`'s address.
///
/// **Piping into `picotool` is deliberately NOT offered.** Settled on hardware
/// 2026-08-25: picotool sizes its input with `fstat`, a pipe reports `st_size`
/// 0, and `picotool load /dev/stdin` therefore exits **0 having written
/// nothing** — a silent no-op on a flashing operation. The file is the route.
fn refuse_terminal_destination(len: usize, kind: PayloadKind) {
    use mnemonic_engrave::sysw::wire::{REGION_ADDR, REGION_LEN};
    // 0 means "not built, and never will be" -- the early gate refuses before
    // the container exists. Naming a size there would be inventing one.
    let size = if len == 0 {
        String::new()
    } else {
        format!("{len} bytes of ")
    };
    // F-259. The refusal is the same and so is its code; only the CLAIM about
    // the operator's data is derived rather than asserted. A fill image is
    // still refused -- 64 KB of binary in a scrollback is worth refusing
    // whatever the secrecy -- but it is not bearer, and saying so taught
    // operators that the label means nothing.
    if kind == PayloadKind::CarriesNoSecret {
        refuse_terminal_fill_image(len);
        return;
    }
    eprintln!(
        "me: stdout is a TERMINAL, and this payload is BEARER.\n\
         \n\
         Writing it here would paint {size}raw binary across your \
         scrollback — and terminal sessions are often logged. Nothing was \
         written.\n\
         \n\
         Give it a file, then flash that file:\n\
         \n\
           me sysw pack --region --out payload.bin  ...\n\
           picotool load --verify payload.bin -t bin -o 0x{REGION_ADDR:08X}\n\
         \n\
         with the machine in BOOTSEL. To clear the region instead:\n\
         \n\
           picotool erase -r 0x{REGION_ADDR:08X} 0x{:08X}\n\
         \n\
         Do NOT pipe into picotool: it sizes its input with fstat, a pipe \
         reports 0 bytes, and the load exits 0 having written nothing.",
        REGION_ADDR as usize + REGION_LEN
    );
}

/// F-259's half of the terminal refusal: a fill image is refused for what it
/// WOULD DO to the scrollback, and **nothing is claimed about what it holds.**
///
/// **Wording and exit digit are an architect consult's, folded verbatim** —
/// `design/agent-reports/CONSULT-P0-row4-f259-refusal.md`. Its three
/// load-bearing facts were machine-checked before folding: `--fill` really does
/// default to `random` (`default_value = "random"`), `REGION_ADDR` is
/// `0x10D0_0000` and `REGION_LEN` is `65_536`.
///
/// **The digit stays 2.** `me`'s vocabulary discriminates by the operator's
/// next move, and 2 means *fix the command line* — which is exactly this
/// remedy, one flag away. 3 would promise *this tool will never do that*, and
/// that is false: `--out` is the sanctioned path to the same bytes. Forking the
/// digit by payload kind would also assign the LESS sensitive payload the MORE
/// severe code while the bearer arm stays at 2 for the identical condition.
///
/// **Every sentence is derived from something observed:**
/// - *"a WIPE image, not a secret"* affirms the true classification instead of
///   asserting the false one, which is the whole of F-259's ruling.
/// - The byte count and the destination are both measured.
/// - **`--fill ...` names no value**, because the fill defaults to `random` and
///   this function is downstream of the single write decision, so it does not
///   know which was asked for. Hard-coding `--fill zeros` would state a false
///   command for two of the three invocations — F-260's exact shape, one line
///   over. `wipe.bin` rather than `payload.bin` keeps a fill image from ever
///   shadowing a real payload file.
/// - **"terminal sessions are often logged" is DROPPED, not rephrased.**
///   Logging is a secrecy rationale; keeping it for a no-secret image would be
///   the same rule-name vestige F-259 exists to remove.
/// - The erase route earns its place: 0xFF is the erased state of NOR flash, so
///   `picotool erase` genuinely accomplishes the wipe with no image at all. The
///   pipe warning stays because its false-success shape is WORST on a
///   destruction op — a load that exits 0 having written nothing leaves the
///   operator believing a payload destroyed that is still in flash.
fn refuse_terminal_fill_image(len: usize) {
    use mnemonic_engrave::sysw::wire::{REGION_ADDR, REGION_LEN};
    eprintln!(
        "me: stdout is a TERMINAL, and this payload is a WIPE image, not a \
         secret.\n\
         \n\
         Writing it here would paint {len} bytes of raw binary across your \
         scrollback. Nothing was written.\n\
         \n\
         Give it a file, then flash that file:\n\
         \n\
           me sysw wipe --fill ... --out wipe.bin\n\
           picotool load --verify wipe.bin -t bin -o 0x{REGION_ADDR:08X}\n\
         \n\
         with the machine in BOOTSEL. Or wipe with no image at all:\n\
         \n\
           picotool erase -r 0x{REGION_ADDR:08X} 0x{:08X}\n\
         \n\
         Do NOT pipe into picotool: it sizes its input with fstat, a pipe \
         reports 0 bytes, and the load exits 0 having written nothing -- a \
         wipe that wiped nothing.",
        REGION_ADDR as usize + REGION_LEN
    );
}

fn refuse_world_readable_stdout(mode: u32) {
    eprintln!(
        "me: stdout is a file of mode {mode:04o} — its permissions grant read to \
         group or others. A payload can hold a seed, or a transaction that whoever \
         has it can send.\n\
         \n\
         Only the file's OWN mode was checked (F-252). If a directory above it \
         denies search to others — a 0700 home directory does — nobody else can \
         open it today; the mode still becomes dangerous the moment the file is \
         moved, copied, or its parent relaxed.\n\
         \n\
         Anyone who can read that file can use what is in it. Three ways on:\n\
         \n\
           --out <FILE>              me creates it owner-only (0600)\n\
           umask 077                 then re-run with `>` to a NEW file name: a file\n\
                                     that is already there keeps its permissions\n\
           --allow-world-readable    proceed anyway"
    );
}

/// Minimal standard base64 (no padding-free shortcuts); avoids a dep for one use.
fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            T[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// One answer typed at the terminal, not shown; or the exit code.
fn ask_passphrase(prompt: &str) -> Result<Zeroizing<String>, i32> {
    rpassword::prompt_password(prompt)
        .map(Zeroizing::new)
        .map_err(|e| {
            if std::fs::File::open("/dev/tty").is_err() && cfg!(unix) {
                eprintln!(
                    "me: --passphrase-ask reads the passphrase at a terminal, and there is none \
                     here. Run the command in a terminal, or leave the flag out and `me` makes a \
                     passphrase."
                );
            } else {
                eprintln!("me: reading the passphrase: {e}");
            }
            // End of input at a prompt is empty input (2, exit-code spec
            // decision 9); anything else is the terminal failing (32).
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                EXIT_INVALID
            } else {
                EXIT_IO
            }
        })
}

/// `me sysw` — see design/SPEC_systemwide_payloads.md §5.6.
fn run_sysw(cmd: &SyswCmd) -> i32 {
    use mnemonic_engrave::sysw;
    match cmd {
        SyswCmd::Pack {
            records,
            r#in,
            parent,
            out,
            passphrase_words,
            passphrase_ask,
            no_passphrase,
            allow_weak,
            now,
            no_now,
            expect,
            allow_world_readable,
            allow_argv_secret,
            iterations,
            region,
            r#as,
            pack_preimage,
            phrase_looks_like_digest_ok,
            passphrase_exact,
            accept_coin_type_mismatch,
        } => {
            if *allow_weak {
                eprintln!(
                    "me: --allow-weak is accepted and ignored; a weak passphrase now warns \
                     rather than refusing (spec §13 D3)"
                );
            }

            // EXIT-CODE SPEC R2: the usage checks come before any input is
            // read -- after the argv bearer/secret gate, the one check that
            // precedes them (a flag-shape usage error must not pre-empt a
            // refusal about material already in the shell's history).
            if let Err((msg, code)) = argv_records_guard(records, *allow_argv_secret) {
                eprintln!("me: {msg}");
                return code;
            }
            // §5.1's single-document contract: argv and `--in` alone decide it.
            if r#as.is_some() {
                if let Some(msg) = mnemonic_engrave::descriptor::as_flag::single_document_error(
                    records.len(),
                    r#in.is_some(),
                ) {
                    eprintln!("me: {msg}");
                    return EXIT_USAGE;
                }
            }
            // `--expect`'s value: a setting. Parsed here, used after admission.
            let expect_kinds = match expect.as_deref().map(sysw::expect::parse_kinds) {
                None => None,
                Some(Ok(k)) => Some(k),
                Some(Err(e)) => {
                    eprintln!("me: {e}");
                    return EXIT_USAGE;
                }
            };
            // P5 N-1 -- `--iterations` outside the range. It used to sit just
            // before `decide_sealing`, which PRINTS (F-246: no line describing
            // a container may print until every gate that can abort the write
            // has run); it now sits before the input is even read, which keeps
            // that rule and adds R2's. MIN_ITERATIONS is the clap default
            // (100_000), so a value outside the range is ALWAYS one the
            // operator typed, on the sealed and unsealed paths alike. USAGE,
            // as `me seal` says for the same flag.
            if !(sysw::wire::MIN_ITERATIONS..=sysw::wire::MAX_ITERATIONS).contains(iterations) {
                eprintln!(
                    "me: --iterations {iterations} is outside {}..={} — a container built with \
                     it is one no conforming reader will open",
                    sysw::wire::MIN_ITERATIONS,
                    sysw::wire::MAX_ITERATIONS
                );
                return EXIT_USAGE;
            }

            // Review I1 -- `--passphrase-words` outside its range is a setting,
            // judged here with `--iterations`: before the input is read and
            // before `decide_sealing` prints (R2, F-246). It used to fail inside
            // `generate`, after the `sealing:` paragraph, at 64 for a secret
            // payload and 0 (flag ignored) for a public one.
            if let Some(n) = passphrase_words {
                if !(sysw::wire::WORDS_MIN..=sysw::wire::WORDS_MAX).contains(n) {
                    eprintln!(
                        "me: --passphrase-words {n} is outside {}..={}",
                        sysw::wire::WORDS_MIN,
                        sysw::wire::WORDS_MAX
                    );
                    return EXIT_USAGE;
                }
            }

            if parent.iter().any(|p| is_stdin_dash(p)) {
                eprintln!(
                    "me: --parent takes a file, not standard input. Save the raw hex of that \
                     transaction to a file and name it."
                );
                return EXIT_USAGE;
            }

            // As D6 below: `--out` would replace the parent, signatures and all.
            if let Some(out) = out {
                let given: Vec<Endpoint> = parent.iter().map(|p| Endpoint::Path(p)).collect();
                if same_file(Endpoint::Path(out), &given).is_some() {
                    eprintln!(
                        "me: the --out file and a --parent file are the same file (the same path, \
                         a symlink or a hard link), and me does not write into a file it reads \
                         its input from. Write to a new name."
                    );
                    return EXIT_REFUSED;
                }
            }

            // FIX_stdio_contract D6: an `--out` that is the `--in` file is
            // refused before the records are read. Argv records have no file.
            if records.is_empty() {
                if let Some(code) = refuse_out_is_in(out.as_deref(), r#in.as_ref(), "--out") {
                    return code;
                }
            }

            let (recs, document) =
                match read_records(records, r#in.as_ref(), *allow_argv_secret, r#as.is_some()) {
                    Ok(r) => (r.records, r.document),
                    Err((msg, code)) => {
                        eprintln!("me: {msg}");
                        return code;
                    }
                };

            // SPEC_descriptor_input.md §5.1/§5.3/§5.4 — THE `--as` PATH.
            //
            // It sits after `read_records` on purpose: the argv bearer/secret
            // guard runs in there, and a flag-shape usage error must not
            // pre-empt a refusal about material that is already in the shell's
            // history. Everything below this point sees md1 RECORDS, so the
            // passphrase ceremony, `--expect`, `--out` and the write gate are
            // the shipped ones rather than a second implementation.
            let mut recs = recs;
            let mut coin_types = Vec::new();
            mnemonic_engrave::card_fault::lowercase_cards(&mut recs);
            if let Some(form) = r#as {
                let run = mnemonic_engrave::descriptor::as_flag::run((*form).into(), &document);
                coin_types = run.coin_type;
                for n in &run.notes {
                    eprintln!("me: {n}");
                }
                match run.decision {
                    mnemonic_engrave::descriptor::as_flag::Decision::Refused(rs) => {
                        // Each §6 row carries its class; more than one row
                        // (§6's both-rows-fire case) reports the sum (R1).
                        let mut bits = exit::Bits::OK;
                        for r in &rs {
                            eprintln!("me: {r}");
                            bits |= r.row.class();
                        }
                        return bits_code(bits);
                    }
                    mnemonic_engrave::descriptor::as_flag::Decision::Pack(strings) => {
                        recs = Zeroizing::new(strings);
                    }
                }
            }
            let mut said = Vec::new();
            for path in parent {
                match parent_record(path) {
                    Ok((record, warning)) => {
                        if let Some(w) = warning.filter(|w| !said.contains(w)) {
                            eprintln!("me: warning: {w}");
                            said.push(w);
                        }
                        if !recs.contains(&record) {
                            recs.push(record);
                        }
                    }
                    Err((msg, code)) => {
                        eprintln!("me: {msg}");
                        return code;
                    }
                }
            }
            let recs = recs;

            // G-P3.3. Stated BEFORE the passphrase ceremony for the same
            // reason the ceremony itself is ordered that way: a warning the
            // operator reads after writing a passphrase down is a warning
            // about work already done.
            let admission = mnemonic_engrave::sysw::Admission {
                pack_preimage: *pack_preimage,
                phrase_looks_like_digest_ok: *phrase_looks_like_digest_ok,
            };
            report_transaction_warnings(&recs);
            // H6 §3.3 warnings 1-3, HERE and not in `admit_check`: all three are
            // payload-wide, so none belongs in a per-record admission rule, and
            // all three print BEFORE the passphrase ceremony for F-246's reason
            // -- "a warning the operator reads after writing a passphrase down
            // is a warning about work already done". Warning 4 is inside
            // `decide_sealing`'s caller, AFTER the sealing line, because its own
            // wording refers to it.
            // EVERY pack, not just --pack-preimage: a payload may carry a
            // tagged `hash:` record and no preimage carrier at all.
            report_hash_kind_inertness(&recs);
            report_phrase_record_kind_disagreement(&recs);
            if *pack_preimage {
                report_preimage_admission(&recs);
            }

            // Ruled 12-22: a card with a fault is refused before anything else
            // is said about it. Capitals keep `admit_check`'s refusal.
            if let Some(f) = mnemonic_engrave::card_fault::faults(&recs, false).first() {
                eprintln!("{}", card_refusal(f, 0));
                return EXIT_INVALID;
            }

            // §6g — `--expect`, and it runs HERE for F-246's reason: before the
            // passphrase ceremony, so an operator is never told to write down
            // twelve words that protect an artifact this refusal then declines
            // to build.
            //
            // The value was parsed, as a setting, before the input was read.
            if let Some(kinds) = &expect_kinds {
                let unmet = sysw::expect::check(&recs, kinds);
                if !unmet.is_empty() {
                    // NO (1): the stream was compared against the operator's
                    // stated claim and came out no -- or INVALID (2) for a
                    // card this build cannot read (`Unmet::class`).
                    let mut bits = exit::Bits::OK;
                    for u in &unmet {
                        eprintln!("me: {}", sysw::expect::describe(u));
                        bits |= u.class();
                    }
                    return bits_code(bits);
                }
                // A wallet with its key cards was claimed, so the cards must be
                // one: the rule and the exit code of `me bundle`.
                if sysw::expect::wants_wallet(kinds) {
                    match sysw::expect::seating(&recs) {
                        Ok(Judged {
                            verdict: Verdict::Whole,
                            ..
                        }) => {}
                        Ok(Judged {
                            verdict: Verdict::Incomplete(why) | Verdict::Conflict(why),
                            notes,
                        }) => {
                            print_notes(&notes);
                            eprintln!("me: {}", why.refusal);
                            return EXIT_REFUSED;
                        }
                        Ok(Judged {
                            verdict: Verdict::Several(why),
                            ..
                        }) => {
                            eprintln!(
                                "me: {} To pack them in one payload, leave out --expect \
                                 descriptor,cosigner.",
                                why.refusal
                            );
                            return EXIT_REFUSED;
                        }
                        Err(e) => {
                            eprintln!("me: {e}");
                            return EXIT_INVALID;
                        }
                    }
                }
            }

            // Ruled 2026-12-27: what is engraved is valid but for a time lock, so a
            // set that is not one signed transaction is not packed.
            let bits = refuse_unconfirmed_sets(&recs);
            if bits != exit::Bits::OK {
                say_which_parent_is_wanted(&recs);
                return bits_code(bits);
            }

            // SPEC_descriptor_input.md §5.1 — THE DISCRIMINATOR, keyed on
            // IDENTIFICATION rather than on record classification failing.
            //
            // It used to sit inside the `admit_check` error branch below, which
            // made it invisible to any input a classifier arm can place: once
            // `classify` knows a descriptor, an admitted single-line descriptor
            // classifies, that branch is never entered, and §5.4's
            // identification block, §5.1's choice block and every
            // omitted-`--as` §6 refusal die silently with the input packed raw
            // at exit 0.
            //
            // Two positions are load-bearing. It runs only when `--as` is
            // ABSENT: with the flag present `recs` are already the flag's
            // output while `document` is still the descriptor, so consulting
            // here would answer "`--as` decides" to an operator who has just
            // decided. And it runs AFTER `--expect`: ahead of it, `--in
            // <descriptor> --expect mnemonic` would exit 8 about a choice
            // instead of 1 about the expectation that was actually stated.
            //
            // The gate's first invariant is that a record-shaped input never
            // hears descriptor vocabulary or a changed exit code, and
            // `Outcome::RecordRefusal` is that invariant: it falls straight
            // through to the shipped admission below, unchanged.
            if r#as.is_none() {
                let outcome = mnemonic_engrave::descriptor::consult(&document, &recs);
                // §5.4, NORMATIVE: the identification block prints on EVERY
                // successful whole-input parse, BEFORE whatever follows -- and
                // §5.1's choice block is one of the followers it enumerates,
                // not an exception to it. `RecordRefusal` is the one outcome
                // that never parsed a descriptor, and it is also the outcome
                // invariant 1 forbids from hearing descriptor vocabulary.
                if !matches!(
                    outcome,
                    mnemonic_engrave::descriptor::Outcome::RecordRefusal
                ) {
                    if let Some(b) =
                        mnemonic_engrave::descriptor::identification_block(&document, None)
                    {
                        eprintln!("me: {b}");
                    }
                }
                match outcome {
                    mnemonic_engrave::descriptor::Outcome::RecordRefusal => {}
                    mnemonic_engrave::descriptor::Outcome::AsDecides => {
                        eprintln!("me: {}", mnemonic_engrave::descriptor::choice_block());
                        // The tool declines to choose a packing for the
                        // operator, and `--as` waives it: REFUSED (8), the
                        // class of §6's as-omitted row.
                        return bits_code(mnemonic_engrave::descriptor::Row::AsOmitted.class());
                    }
                    mnemonic_engrave::descriptor::Outcome::DescriptorRefusal(r) => {
                        eprintln!("me: {r}");
                        return bits_code(r.row.class());
                    }
                    mnemonic_engrave::descriptor::Outcome::MultiRecord(r) => {
                        eprintln!("me: {r}");
                        return bits_code(r.row.class());
                    }
                }
            }

            // F-246 — ADMISSION BEFORE THE CEREMONY.
            //
            // `pack_with` rejects an unplaceable record, but it runs AFTER the
            // passphrase has been generated, printed, and captioned "write this
            // down and store it APART from the machine". The operator who obeys
            // that instruction is left holding twelve words that protect no
            // artifact, immediately above an error saying the run failed.
            //
            // `admit_check` is the same rule `split` applies -- it was lifted
            // out of it, and `split` now calls it first -- so this is an
            // ordering change, not a second implementation of admission.
            if let Err(e) = sysw::admit_check(&recs, admission) {
                eprintln!("me: {}", sysw_error(&e));
                let unsigned =
                    |r: &sysw::UnknownReason| matches!(r, sysw::UnknownReason::UnsignedInputs(_));
                if matches!(&e, sysw::SyswError::Unclassifiable(_, r) if unsigned(r)) {
                    say_which_parent_is_wanted(&recs);
                }
                return i32::from(e.exit_code());
            }
            report_repeated(&recs);

            // Uniformity spec §6j J4: a `pass:` record is a passphrase being
            // made, so it is judged here, before the passphrase ceremony. No
            // flag lifts the limit; one with a space nobody can see at an end
            // needs `--passphrase-exact`. Admission has already read the body as
            // hex and as UTF-8.
            for r in recs
                .iter()
                .filter(|r| r.starts_with(sysw::record::PASS_PREFIX))
            {
                let Ok(pass) = sysw::record::decode_text(r) else {
                    continue;
                };
                if let Some(fault) = sysw::record::pass_over_limit(&pass) {
                    eprintln!(
                        "me: the passphrase from the pass: record {fault}, so it was not used. A \
                         pass: record takes a passphrase of 1 to {} printable ASCII characters: \
                         letters, digits, punctuation and spaces. If this is a mistake, make the \
                         record again. If an existing wallet has this passphrase, do not change \
                         it, because another passphrase opens another wallet: keep it another way.",
                        sysw::record::PASS_MOST
                    );
                    return EXIT_REFUSED;
                }
                if !*passphrase_exact {
                    match sysw::record::pass_edge(&pass) {
                        None => continue,
                        Some(sysw::record::PassEdge::Spaces) => eprintln!(
                            "me: the passphrase from the pass: record begins or ends with \
                             spaces, tabs or a byte-order mark, so it was not used. Remove \
                             them; or, if they are part of the passphrase, give \
                             --passphrase-exact, here and every time this passphrase is read."
                        ),
                        Some(sysw::record::PassEdge::OnlySpaces) => eprintln!(
                            "me: the passphrase from the pass: record held only spaces, tabs or \
                             a byte-order mark. To use them as the passphrase, give \
                             --passphrase-exact; for no passphrase, remove the pass: line from \
                             the record."
                        ),
                    }
                    return EXIT_REFUSED;
                }
            }

            // §6a's payload-wide single-`now:` rule, checked HERE as well as in
            // `pack_with`: F-246 hoisted admission ahead of the passphrase ceremony
            // so an operator is never told to write down twelve words that protect
            // no artifact; a second `now:` is an admission failure and takes the
            // same ordering. `split` keeps the library backstop. (A first draft put
            // this beside the auto-append below, AFTER the ceremony; the plan's own
            // test caught it: the passphrase printed before the refusal.)
            {
                let nows = mnemonic_engrave::sysw::composer_records::now_indices(&recs);
                if nows.len() > 1 {
                    let e = mnemonic_engrave::sysw::SyswError::SecondNow(nows[1]);
                    eprintln!("me: {}", sysw_error(&e));
                    return i32::from(e.exit_code());
                }
            }

            // F-246 — THE WRITE GATE RUNS BEFORE ANYTHING DESCRIBES A CONTAINER,
            // AND AFTER EVERY REFUSAL ABOUT THE INPUT ITSELF.
            //
            // `emit` checks this too, and that is where it used to be checked
            // ONLY. By then `sealing:`, `strength:`, `digest:` and "re-print it
            // with: me sysw show <the file you just wrote>" had all been
            // printed -- for a run that then exited 2 leaving a 0-byte file.
            // The digest is the value the operator verifies the PLATE against
            // on the device, so recording it means carrying a checksum for a
            // payload that does not exist, beneath a line that is false as it
            // prints.
            //
            // This is the rule the passphrase ceremony already follows a few
            // lines below -- "generating a passphrase, telling the operator to
            // write it down, and THEN refusing the container teaches them that
            // the note they just made is worthless". It simply had not been
            // applied to the gate that aborts the WRITE.
            //
            // The decision is `write_block`, shared with `emit`, so the two
            // cannot disagree about when a write is refused. `emit` keeps its
            // call: it is reached by `wipe` and by the region path too, and a
            // guard that exists only at one call site is one refactor from
            // being bypassed.
            //
            // POSITION IS LOAD-BEARING, and the first attempt got it wrong.
            // Placed above `read_records`, it PRE-EMPTED R2 -- the refusal for
            // a `tx:` record passed on ARGV, which is bearer material already
            // in the shell's history and in `ps`. That refusal is both more
            // urgent and more specific; both now exit 8, so only the wording
            // tells them apart. The
            // regenerated journey caught the swap; no test did.
            {
                use std::io::IsTerminal;
                // The length is not known yet -- the container has not been
                // built -- and it does not need to be: this refusal is about
                // WHERE, and the byte count only sharpens a message the
                // operator sees when they retry. `emit` reports the real
                // length; here 0 stands for "not built, and never will be".
                if let Some(code) = refuse_write_block(
                    write_block(
                        out.is_some(),
                        PayloadKind::Bearer,
                        *allow_world_readable,
                        std::io::stdout().is_terminal(),
                        stdout_world_readable_mode(),
                    ),
                    0,
                ) {
                    return code;
                }
            }
            // SPEC_network_rule_rest §1: the soft check runs after today's
            // checks and before anything describes a container.
            coin_types.extend(mnemonic_engrave::coin_type::of_records(&recs));
            if let Some(code) = judge_coin_types(&coin_types, *accept_coin_type_mismatch) {
                return code;
            }
            // Without `--expect` a payload claims no wallet, so cards that conflict
            // are only named, and of several md1 cards only that nothing was
            // compared. Cards that are missing are no news here.
            // With the claim, what md says of the cards is said too.
            match sysw::expect::seating(&recs) {
                Ok(Judged {
                    verdict: Verdict::Conflict(why) | Verdict::Several(why),
                    ..
                }) => eprintln!("warning: {}", why.warning),
                Ok(judged)
                    if expect_kinds
                        .as_deref()
                        .is_some_and(sysw::expect::wants_wallet) =>
                {
                    print_notes(&judged.notes)
                }
                _ => {}
            }
            // G-P3.6 / SPEC §2.4 — SEALING IS DECIDED BY CONTENT.
            //
            // This used to be `let sealing = !*no_passphrase;`: seal unless
            // told otherwise. Right for a mnemonic and wrong for a
            // transaction, whose whole purpose is to become a steel plate
            // anyone can read -- and sealing one costs the operator a 12-word
            // passphrase to store, those 12 words typed on the device's
            // on-screen keyboard, ~31 s of on-device KDF, and a new way to
            // lose the backup, to protect nothing.
            //
            // The flags still WIN when given: they are the operator saying
            // what they want, and the content default only decides when
            // nobody has. What §2.4 forbids is deciding SILENTLY.
            let sealing = decide_sealing(&recs, *no_passphrase, *passphrase_ask, *passphrase_words);
            report_text_that_reads_as_secret(&recs);
            // H6 §8.2.4 — AFTER the sealing line, because its own wording refers
            // to it. The sealing decision is unchanged: classification
            // is unconditional, so the strict classifier it calls already sees
            // both new classes, `is_secret()` is true for each, and the payload
            // seals by default with no second call site to keep in step.
            if sealing {
                report_sealed_preimage(&recs);
            }

            // Exactly one passphrase mode. clap enforces mutual exclusion; this
            // is the "none given" case, and the DEFAULT is to generate rather
            // than to leave a payload unprotected by omission.
            let generated;
            let passphrase: Option<Zeroizing<String>> = if !sealing {
                None
            } else if *passphrase_ask {
                let first = match ask_passphrase("passphrase: ") {
                    Ok(p) => p,
                    Err(code) => return code,
                };
                if let Err(e) = sysw::check_passphrase(&first) {
                    eprintln!("me: {}", sysw_error(&e));
                    return i32::from(e.exit_code());
                }
                // Asked twice: the input is not shown, and no `me` verb can try
                // a passphrase on a finished payload.
                let again = match ask_passphrase("passphrase again: ") {
                    Ok(p) => p,
                    Err(code) => return code,
                };
                let normalise = mnemonic_engrave::seal::passphrase::normalise;
                if *normalise(&first) != *normalise(&again) {
                    eprintln!(
                        "me: the two passphrases are not the same. Nothing was written. Run \
                         the command again."
                    );
                    return EXIT_INVALID;
                }
                Some(first)
            } else {
                let n = passphrase_words.unwrap_or(sysw::wire::WORDS_DEFAULT);
                match sysw::passphrase::generate(n) {
                    Ok(p) => {
                        generated = p;
                        // Before the write: with no passphrase shown there is
                        // no payload.
                        if let Err(code) = show_passphrase(&generated) {
                            return code;
                        }
                        eprintln!();
                        Some(container_passphrase(&generated))
                    }
                    Err(e) => {
                        // Unreachable: the range is checked before the input
                        // is read (review I1), so a failure here is a bug.
                        eprintln!("me: internal error: {e:?}");
                        return EXIT_INTERNAL;
                    }
                }
            };

            // §6a / §10 item 2 as RULED (composer-S1-decision-now-default): append
            // the pack time ONLY when the operator gave no `now:` AND the payload
            // holds a composer-only record (`key:`/`hash:`) or `--now` says so. An
            // operator-supplied `now:` wins silently; two are refused by pack_with.
            // (`recs` was rebound immutably by the `--as` handling above.)
            let mut recs = recs;
            let composer_record_present = recs.iter().any(|r| {
                matches!(
                    mnemonic_engrave::sysw::classify(r),
                    mnemonic_engrave::sysw::record::Class::Key
                        | mnemonic_engrave::sysw::record::Class::Hash
                )
            });
            if !*no_now
                && (*now || composer_record_present)
                && mnemonic_engrave::sysw::composer_records::now_indices(&recs).is_empty()
            {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                match mnemonic_engrave::sysw::composer_records::pack_time(secs) {
                    Some(s) => {
                        recs.push(mnemonic_engrave::sysw::composer_records::now_record(
                            s, None,
                        ));
                        eprintln!(
                            "me: appended now:{s} as the last record (the pack time, a lower bound the \
                             device echoes next to a time lock; it is never a locktime). Pass --no-now \
                             to omit it, or supply your own now: record to pin a different bound. \
                             Payloads without a key:/hash: record get none unless --now is passed."
                        );
                    }
                    None => eprintln!(
                        "me: the system clock is outside the now: band; no now: record appended"
                    ),
                }
            }

            // The strength line is printed whatever the choice: the operator is
            // told, never blocked (spec decision 8).
            report_strength(passphrase.as_ref().map(|p| p.as_str()), &recs);
            // `[mdmk-decode]` (§12.6). Indices are the OPERATOR'S — argv order,
            // or the order of `--in`'s lines — because that is the list they can
            // act on. Nothing here refuses: §13 D6 demoted the refusal, and a
            // single card of a chunked set is exactly what `me bundle`
            // legitimately produces.
            let unconfirmed = report_unconfirmed(&recs);
            // S1 §14h: a payload holding an mr1 record is checked against the
            // kit rule (checks 2, 4 and 5; 1 and 3 were refused above), and a
            // failure is one warning line. The pack goes on: the device
            // engraves such a payload through its other doors.
            report_kit(&recs, &unconfirmed);

            let contents = pack_contents(&recs, passphrase.is_some());
            let long = too_long(&recs);
            let blob = match sysw::pack_with(
                take(recs),
                passphrase.as_ref().map(|p| p.as_str()),
                *iterations,
                admission,
            ) {
                Ok(b) => b,
                Err(e) => {
                    // On the WRITE path "malformed container" is the wrong
                    // sentence — nothing is malformed, the operator simply gave
                    // more than a section can hold. Saying it the reader's way
                    // sends them looking for a corrupt file they do not have.
                    if e == sysw::SyswError::Wire(sysw::wire::WireError::SectionTooLong) {
                        eprintln!("me: {long}{}", passphrase_void());
                    } else {
                        eprintln!("me: {}{}", sysw_error(&e), passphrase_void());
                    }
                    // `SyswError::exit_code` gives the library's own
                    // out-of-range iteration check the same code as the flag
                    // guard above (USAGE), and the rest their classes.
                    return i32::from(e.exit_code());
                }
            };
            // F-605: THE CARD IS PRINTED AFTER THE WRITE, NOT BEFORE.
            //
            // It used to print here, and a failing write then left the operator
            // holding a digest and the sentence "re-print it with: me sysw show
            // <path>" for a file that does not exist. Measured:
            // `--out /dev/null` printed the full card and then
            // "Operation not permitted", exit 2.
            //
            // The digest itself is still computed on the CONTAINER before any
            // padding -- `identity` bounds itself by the header's declared
            // total, so a padded region yields the same number and the operator
            // sees the same value whichever form they wrote. Only the PRINTING
            // moved.
            if *region {
                let n = sysw::wire::REGION_LEN;
                let img = match sysw::region_image(&blob) {
                    Ok(img) => img,
                    Err(sysw::SyswError::TooLarge(_)) => {
                        eprintln!(
                            "me: container is {} bytes, larger than the {n}-byte region — \
                             it cannot be written to 0x{:08X}",
                            blob.len(),
                            sysw::wire::REGION_ADDR
                        );
                        return EXIT_INVALID;
                    }
                    Err(e) => {
                        eprintln!("me: {}", sysw_error(&e));
                        return i32::from(e.exit_code());
                    }
                };
                eprintln!(
                    "me: region image — {} bytes of container, padded with 0xFF to {n}; \
                     write it at 0x{:08X}",
                    blob.len(),
                    sysw::wire::REGION_ADDR
                );
                let code = emit(
                    &img,
                    out.as_ref(),
                    PayloadKind::Bearer,
                    *allow_world_readable,
                );
                if code == EXIT_OK {
                    print_pack_card(&blob, out.as_ref(), &contents, true);
                }
                return code;
            }
            let code = emit(
                &blob,
                out.as_ref(),
                PayloadKind::Bearer,
                *allow_world_readable,
            );
            if code == EXIT_OK {
                let filled = blob.len() == sysw::wire::REGION_LEN;
                print_pack_card(&blob, out.as_ref(), &contents, filled);
            }
            code
        }

        SyswCmd::Wipe { out, fill } => {
            let f = match fill.as_str() {
                "random" => sysw::overwrite::Fill::Random,
                "zeros" => sysw::overwrite::Fill::Zeros,
                "ones" => sysw::overwrite::Fill::Ones,
                _ => {
                    eprintln!("me: unknown --fill value (not echoed); want random, zeros or ones");
                    return EXIT_USAGE;
                }
            };
            if f == sysw::overwrite::Fill::Ones {
                eprintln!(
                    "me: note — 0xFF is the ERASED state of NOR flash, so this region will be \
                     indistinguishable from one that was never written"
                );
            }
            // A wipe image is 65,536 bytes of random/zeros/ones with NOTHING
            // in it. Its purpose is to DESTROY a payload, so it is the opposite
            // of bearer, and the world-readable gate must not fire on it:
            // refusing it buys no safety and costs the operator a working
            // command. (Caught by asking what else F-244's new guard would
            // catch; there is a test.)
            //
            // **F-259: that fact now travels as a KIND, not as `true` in the
            // `allow_world_readable` seat.** Passing it there bought the right
            // answer from the one gate that reads that parameter and a FALSE
            // MESSAGE from the one that does not -- the terminal arm, which
            // called a zeros image BEARER. The flag's own value is `false`
            // here because `sysw wipe` declares no such flag; nothing about
            // this payload is the operator's permission problem.
            let code = emit(
                &sysw::overwrite::region_image(f),
                out.as_ref(),
                PayloadKind::CarriesNoSecret,
                false,
            );
            if code == EXIT_OK {
                let file = out
                    .as_ref()
                    .map_or_else(|| SHELL_WORD_PLACEHOLDER.to_string(), |p| out_word(p));
                eprintln!("me: to wipe the region with it, with the machine in BOOTSEL:");
                eprintln!("          {}", load_line(&file));
            }
            code
        }

        SyswCmd::Show { file, path_stdin } => {
            let blob = match read_show_container(file.as_ref(), *path_stdin) {
                Ok(b) => b,
                Err((msg, code)) => {
                    eprintln!("me: {msg}");
                    return code;
                }
            };
            let h = match sysw::wire::Header::parse(&blob) {
                Ok(h) => h,
                Err(e) => {
                    // NEVER the words "payload unreadable" — spec §5.2: that
                    // phrase teaches the operator to read a wrong file as
                    // tampering.
                    match e.holder_text() {
                        Some(text) => eprintln!("me: {text}"),
                        None => eprintln!("me: not a systemwide container: {e:?}"),
                    }
                    return EXIT_INVALID;
                }
            };
            outln!("sealed:   {}", h.sealed());
            outln!("pub_len:  {}", h.pub_len);
            outln!("ct_len:   {}", h.ct_len);

            // Truncation is decided BEFORE anything derived from the header is
            // printed. `identity` clamps to what is present, so on a short file
            // it yields a real-looking 32 bytes for a payload that does not
            // exist — and the operator would compare it against the machine.
            if blob.len() < h.total_len() {
                eprintln!(
                    "me: this file is {} bytes but its header declares {}; it is truncated. \
                     No identity or digest is shown, because either would be a number for a \
                     payload that is not all here.",
                    blob.len(),
                    h.total_len()
                );
                return EXIT_INVALID;
            }
            // The public section is read without a passphrase, so a sealed
            // container is checked the same way (FIX_me_inspection_fail_open).
            let section =
                &blob[sysw::wire::HEADER_LEN..sysw::wire::HEADER_LEN + h.pub_len as usize];
            let public = match std::str::from_utf8(section) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!(
                        "me: this file's public section is not UTF-8 text (where UTF-8 decoding \
                         first fails, at file offset {}); it is damaged, or it was not written \
                         by `me sysw pack`. No identity or digest is shown, because either would \
                         be a number for records that cannot be read.",
                        sysw::wire::HEADER_LEN + e.valid_up_to()
                    );
                    return EXIT_INVALID;
                }
            };
            outln!(
                "identity: {}",
                hex(&sysw::identity::identity(&blob[..h.total_len()]))
            );
            let n = if public.is_empty() {
                0
            } else {
                public.split('\n').count()
            };
            if h.sealed() {
                outln!(
                    "records:  {n} in the clear; the sealed section's records cannot be counted \
                     or named without the passphrase"
                );
            } else {
                outln!("records:  {n}");
            }
            print_digest(&blob);
            print_records(public);
            // In flash a reader ignores what follows the container (SPEC §5); in a
            // file it is worth a word, as it can be the rest of an older payload.
            let rest = &blob[h.total_len()..];
            let foreign = rest.iter().rposition(|&b| b != 0xFF).map_or(0, |i| i + 1);
            if foreign > 0 {
                eprintln!(
                    "me: {foreign} bytes follow the container in this file (0xFF padding at the end \
                     not counted). They are no part of the payload, and the device does not read \
                     them. In an image read back from the machine they are the rest of an older, \
                     longer payload, and can hold a seed in clear: erase the region before you \
                     load a new one."
                );
            }
            EXIT_OK
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut acc, x| {
        let _ = write!(acc, "{x:02x}");
        acc
    })
}

/// FIX_me_pack_contents: what one record is, for a holder, never its secret.
fn record_summary(r: &str, class: mnemonic_engrave::sysw::record::Class) -> String {
    use mnemonic_engrave::sysw::composer_records::{parse, ComposerRecord};
    use mnemonic_engrave::sysw::record::{decode_body, Class as C};
    let body_len = || decode_body(r).map(|b| b.len()).unwrap_or(0);
    match class {
        C::Mnemonic => format!("BIP-39 seed phrase, {} words", r.split_whitespace().count()),
        C::Codex32Secret => format!("codex32 secret (ms1), {} characters", r.chars().count()),
        C::Passphrase => "passphrase (pass:)".into(),
        C::FreeText => format!("free text (text:), {} bytes", body_len()),
        C::Descriptor => "descriptor".into(),
        C::MdMk => {
            if r.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("mk1")) {
                "mk1 string".into()
            } else {
                "md1 string".into()
            }
        }
        C::Mt => "mt1 chunk".into(),
        C::Mr => "mr1 string".into(),
        C::Tx => format!("raw transaction (tx:), {} bytes", body_len()),
        C::Parent => format!(
            "parent transaction (parent:), {} bytes, not cut",
            body_len()
        ),
        C::Key => "cosigner key (key:)".into(),
        C::Hash => match parse(r) {
            Some(Ok(ComposerRecord::Hash(h))) => format!("{} hashlock (hash:)", h.kind().token()),
            _ => class_name(class).into(),
        },
        C::Now => "pack time (now:)".into(),
        C::Preimage => "hashlock preimage plate (ms1)".into(),
        C::Phrase => "hashlock phrase (phrase:)".into(),
        C::Address | C::Unknown => class_name(class).into(),
    }
}

/// FIX_me_pack_contents: `packed:` and one line per record, in the order given.
fn pack_contents(records: &[String], sealed: bool) -> Vec<String> {
    let n = records.len();
    let mut v = vec![format!(
        "packed:   {n} {}",
        if n == 1 { "record" } else { "records" }
    )];
    let parents = mnemonic_engrave::sysw::tx::Parents::of(records);
    for (i, r) in records.iter().enumerate() {
        let class = mnemonic_engrave::sysw::classify_beside(r, &parents);
        let place = if sealed && class.is_secret() {
            "sealed"
        } else {
            "in the clear"
        };
        v.push(format!(
            "          record {i}: {} — {place}",
            record_summary(r, class)
        ));
    }
    v
}

/// `pack`'s success card: the container digest and how to re-print it (F-605).
///
/// CALLED ONLY AFTER A SUCCESSFUL WRITE. It used to print before `emit`, so a
/// failing write left the operator holding a digest and a `me sysw show <path>`
/// instruction for a file that does not exist -- a claim about an artifact that
/// was never created. Measured on `--out /dev/null`: the full card, then
/// "Operation not permitted", exit 2.
///
/// G-P3.16 / SPEC §3.2: the DEVICE tells the operator to compare this number
/// against `me sysw show <file>`, so `pack` names the same command rather than
/// leaving them to find it. Pointing back at `pack` would be pointing at the
/// WRITE path -- re-running it needs every record again and, on the sealed
/// path, mints a fresh passphrase. The operator standing at the machine has the
/// file.
///
/// Then the load line. `picotool load` erases and writes only the sectors of the
/// new payload, so a shorter one leaves the end of an older one standing: the
/// erase goes first, unless the image fills the region (`filled`).
fn print_pack_card(
    blob: &[u8],
    out: Option<&std::path::PathBuf>,
    contents: &[String],
    filled: bool,
) {
    for l in contents {
        eprintln!("{l}");
    }
    let file = out.map_or_else(|| SHELL_WORD_PLACEHOLDER.to_string(), |p| out_word(p));
    print_digest(blob);
    // Without a public section there is no digest to print again.
    let has_digest =
        mnemonic_engrave::sysw::wire::Header::parse(blob).map_or(true, |h| h.pub_len > 0);
    if has_digest {
        eprintln!("          re-print it with: me sysw show {file}");
    } else {
        eprintln!("          what it says of itself: me sysw show {file}");
    }
    eprintln!("me: to load it, with the machine in BOOTSEL:");
    if filled {
        eprintln!("          {}", load_line(&file));
        eprintln!("    It fills the whole region, so nothing of an older payload stays.");
    } else {
        eprintln!("          {}", erase_line());
        eprintln!("          {}", load_line(&file));
        eprintln!(
            "    Erase first: a load writes only this payload's own bytes, so the end of an older,\n    \
             longer payload stays in flash. If the older one was packed with --no-passphrase, that\n    \
             end can hold a seed in clear."
        );
    }
}

/// Records that no payload holds: one that is too long by itself cannot be split,
/// several can.
fn too_long(records: &[String]) -> String {
    use mnemonic_engrave::sysw::wire::MAX_SECTION_LEN as MAX;
    match records.iter().position(|r| r.len() > MAX) {
        Some(i) => format!(
            "record {i} (records count from 0) is {} bytes long, and a section of a payload holds \
             at most {MAX}. One record cannot be split, so it does not fit.",
            records[i].len()
        ),
        None => format!(
            "these records are too long for one payload: a section caps at {MAX} bytes. Split \
             them across two payloads, with all strings of a card in the same one."
        ),
    }
}

/// The end of a refusal that comes after a passphrase was shown and before any
/// payload was written.
fn passphrase_void() -> &'static str {
    if PASSPHRASE_SHOWN.load(Ordering::Relaxed) {
        " The passphrase above opens nothing: cross it out."
    } else {
        ""
    }
}

/// Says which records are the same as an earlier one, by place only. The strings
/// of a kit are left out: a kit may hold a card twice.
fn report_repeated(records: &[String]) {
    let mut first = std::collections::HashMap::new();
    let (mut again, mut before) = (Vec::new(), Vec::new());
    for (i, r) in records.iter().enumerate() {
        if mnemonic_engrave::sysw::mr::is_candidate(r) {
            continue;
        }
        match first.entry(r.as_str()) {
            std::collections::hash_map::Entry::Occupied(e) => {
                again.push(i);
                before.push(*e.get());
            }
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(i);
            }
        }
    }
    if again.is_empty() {
        return;
    }
    let s = if again.len() == 1 { "" } else { "s" };
    let is = if again.len() == 1 { "is" } else { "are" };
    let it = if again.len() == 1 { "it" } else { "them" };
    eprintln!(
        "me: note — record{s} {} {is} the same as record{s} {} (records count from 0), so the \
         payload holds {it} twice. If you did not mean that, leave one of them out.",
        index_list(&again),
        index_list(&before)
    );
}

/// The command that writes `file` to the systemwide region.
fn load_line(file: &str) -> String {
    use mnemonic_engrave::sysw::wire::REGION_ADDR;
    format!("picotool load --verify {file} -t bin -o 0x{REGION_ADDR:08X}")
}

/// The command that erases the systemwide region.
fn erase_line() -> String {
    use mnemonic_engrave::sysw::wire::{REGION_ADDR, REGION_LEN};
    format!(
        "picotool erase -r 0x{REGION_ADDR:08X} 0x{:08X}",
        REGION_ADDR as usize + REGION_LEN
    )
}

/// The digest goes to STDERR, so `me sysw pack > f.bin` still shows the operator
/// the number they must compare on the machine.
fn print_digest(blob: &[u8]) {
    use mnemonic_engrave::sysw;
    let Ok(h) = sysw::wire::Header::parse(blob) else {
        return;
    };
    if h.pub_len == 0 {
        // EPD §6.6: with no public section the digest is a constant every such
        // payload shares, so there is nothing to compare and none is shown.
        eprintln!("digest:   none — this payload has no public section");
        return;
    }
    // `pub_len` is the FILE's claim about itself, so a truncated container
    // declares more than it holds and this slice panicked (pre-flash review I2,
    // exit 101) — after `show` had already printed a plausible-looking identity.
    // A number the operator has read and cannot use is worse than no number.
    let end = sysw::wire::HEADER_LEN + h.pub_len as usize;
    let Some(section) = blob.get(sysw::wire::HEADER_LEN..end) else {
        eprintln!(
            "digest:   none — this file is {} bytes but its header declares {end}; it is \
             truncated, not tampered with",
            blob.len()
        );
        return;
    };
    let Ok(s) = std::str::from_utf8(section) else {
        // Unreachable from `show`, which refuses a non-UTF-8 public section
        // first (FIX_me_inspection_fail_open); `pack` builds the section from
        // `String`s.
        return;
    };
    let refs: Vec<&str> = s.split('\n').collect();
    let d = sysw::pubhash::public_data_hash(&refs, h.sealed());
    eprintln!("digest:   {}", sysw::pubhash::format_hash(&d));
}

/// `[mdmk-decode]` (§12.6) at pack time: one line per unconfirmed record, then
/// the container is built anyway.
///
/// STDERR, like every other advisory line here, so `me sysw pack > f.bin` still
/// shows the operator what they are about to flash.
///
/// The index is into the records AS GIVEN, and it says so — because `me sysw
/// show` numbers the PUBLIC SECTION instead, and on a sealed payload the two
/// diverge: secrets move out of the public section, so argv record 3 can be
/// public record 1. Renumbering either would be worse than naming both.
fn report_unconfirmed(records: &[String]) -> Vec<usize> {
    let walk = mnemonic_engrave::sysw::record::mdmk_unconfirmed_why(records);
    // An unread version never reaches here: `pack` refused it (ruled 12-22).
    for &(i, _) in &walk {
        eprintln!(
            "me: record {i}, as given (records count from 0): an md1/mk1 this tool \
             could not decode; the device will treat it as a SECRET"
        );
    }
    walk.into_iter().map(|(i, _)| i).collect()
}

/// S1 §14h: the kit warning. One line on stderr, once, when the payload holds
/// an mr1 record and the kit rule's checks 2, 4 or 5 fail. `unconfirmed` is the
/// as-given indices `report_unconfirmed` already walked, so the `[mdmk-decode]`
/// walk (and its chunk-set-id side effect) runs once.
fn report_kit(records: &[String], unconfirmed: &[usize]) {
    use mnemonic_engrave::sysw::mr;
    if let mr::Kit::Refused(r) = mr::kit(records, unconfirmed) {
        eprintln!(
            "me: this payload is not a kit the device will engrave: {}",
            mr_sentence(r.reason, &r.detail, records)
        );
    }
}

/// Every mt1 set that is not one signed transaction, on stderr; OK when there is none.
fn refuse_unconfirmed_sets(records: &[String]) -> exit::Bits {
    let mut bits = exit::Bits::OK;
    for (csid, idxs, problem) in mnemonic_engrave::sysw::mt::set_problems(records) {
        let Some(p) = problem else { continue };
        let named: Vec<String> = idxs.iter().map(usize::to_string).collect();
        eprintln!(
            "me: mt1 set {csid:05x} (records {}, as given; records count from 0) did NOT \n      \
             confirm as one signed transaction, so nothing was written. A plate is \n      \
             cut only from one whole, signed transaction. {}",
            named.join(", "),
            describe_set_problem(&p)
        );
        bits |= exit::Bits::INVALID;
    }
    bits
}

/// A payment was refused though there is a `parent:` record: say what each empty input
/// spends, so that the person can find the right file.
fn say_which_parent_is_wanted(records: &[String]) {
    for (input, txid, vout, again) in mnemonic_engrave::sysw::inputs_without_a_parent(records) {
        if again {
            eprintln!(
                "me: input {input} spends an output that an input before it spends too, which no \
                 node takes."
            );
            continue;
        }
        eprintln!(
            "me: input {input} spends output {vout} of the transaction {txid}, and no `parent:` \
             record here shows that output to be a pay-to-anchor one."
        );
    }
}

/// The word for a set that is no good: only one with a string too few is INCOMPLETE.
fn set_state(p: &mnemonic_engrave::sysw::mt::SetProblem) -> &'static str {
    use mnemonic_engrave::sysw::mt::SetProblem as P;
    match p {
        P::Missing { .. } => "INCOMPLETE",
        P::UnsignedInputs { .. } => "NOT FULLY SIGNED",
        P::DoesNotReassemble | P::NotATransaction | P::WtxidDoesNotBind { .. } => "FAULTY",
    }
}

/// One sentence per [`SetProblem`], naming the remedy — which is the whole
/// point of distinguishing them.
///
/// **Chunk numbers are 1-BASED here and everywhere an operator reads them**,
/// which is `mt`'s own convention (SPEC_mt §1.1: the wire index is 0-based and
/// appears in no message). Printing the wire index would send someone counting
/// the strings on their desk and finding the wrong one.
fn describe_set_problem(p: &mnemonic_engrave::sysw::mt::SetProblem) -> String {
    use mnemonic_engrave::sysw::mt::SetProblem as P;
    match p {
        P::Missing { count, missing } => {
            let names: Vec<String> = missing.iter().map(|i| (i + 1).to_string()).collect();
            format!(
                "MISSING string{} {} of {count}. Pack every string of the set -- \n      \
                 `mt encode` emits them all, and `--elide-prefix` output is refused here.",
                if names.len() == 1 { "" } else { "s" },
                match names.len() {
                    1 => names[0].clone(),
                    _ => format!(
                        "{} and {}",
                        names[..names.len() - 1].join(", "),
                        names[names.len() - 1]
                    ),
                }
            )
        }
        P::DoesNotReassemble => "Every string of the set is here and they still do not \n      \
             reassemble -- duplicates that disagree, or a chunk the codec reads as \n      \
             ambiguous. Run `mt verify` on them: it names a string that is here in two \n      \
             copies. Leave out the wrong copy, or make the strings again with \n      \
             `mt encode`."
            .into(),
        P::NotATransaction => "The set is COMPLETE and reassembles, and the bytes are NOT \n      \
             one serialized Bitcoin transaction. Whatever produced these strings did not \n      \
             encode a transaction; re-encode from the signed transaction itself."
            .into(),
        P::WtxidDoesNotBind { wtxid, csid } => format!(
            "The set is complete and parses, and the transaction's wtxid is {wtxid}, whose \n      \
             top 20 bits are {:05x} -- not the {csid:05x} every string declares. A string \n      \
             is wrong, or these strings are of different signings, or an old `mt` made \n      \
             them. Run `mt verify` on them.",
            u32::from_str_radix(&wtxid[..5], 16).unwrap_or(0)
        ),
        P::UnsignedInputs { txid, inputs } => format!(
            "The set is complete, reassembles, parses and binds to its set id -- and {} \n      \
             {} {NOT_FULLY_SIGNED}. \n      \
             Nothing else here can see that: \n      \
             the strings were made from the bytes without these signatures, so their \n      \
             number fits. The txid ({txid}) is \n      \
             the same with and without the witnesses. Re-export the FINALIZED \n      \
             transaction from your signer.\n      \
             {ANCHOR_WAY} {NEEDS_NONE}",
            name_inputs(inputs),
            is_or_are(inputs)
        ),
    }
}

/// What every host text says of an input with no signature, or with fewer than
/// its script asks for.
const NOT_FULLY_SIGNED: &str = "not fully signed (no signature, or fewer than its script asks for)";

/// The one kind of empty input that is finished, and how `me` is shown it.
const ANCHOR_WAY: &str = "An input that spends a pay-to-anchor output needs no signature: \
     give the \n      transaction that made that output with --parent.";
const NEEDS_NONE: &str = "An input that a timelock or \n      a preimage alone unlocks is \
     refused too: me cannot tell it from an unsigned one.";

/// The verb after [`name_inputs`].
fn is_or_are(idx: &[usize]) -> &'static str {
    if idx.len() == 1 {
        "is"
    } else {
        "are"
    }
}

/// "input 1" / "inputs 1 and 3" / "inputs 0, 2 and 5" — the operator reads
/// this, so it is prose rather than a Debug-formatted Vec.
fn name_inputs(idx: &[usize]) -> String {
    let n: Vec<String> = idx.iter().map(usize::to_string).collect();
    match n.len() {
        0 => "no input".into(),
        1 => format!("input {}", n[0]),
        _ => format!(
            "inputs {} and {}",
            n[..n.len() - 1].join(", "),
            n[n.len() - 1]
        ),
    }
}

/// One warning for each hash type other than SIGHASH_ALL on a signature. What others
/// can change is BIP-143's and BIP-341's; another signature may fix that part, and
/// `me` verifies none.
fn sighash_warnings(t: &mnemonic_engrave::sysw::tx::TxSummary) -> Vec<String> {
    t.sighash_not_all
        .iter()
        .map(|(hash_type, inputs)| {
            let (name, open) = match hash_type {
                0x02 => (
                    "SIGHASH_NONE",
                    "Others can change where the money goes, unless another signature in the \
                     transaction fixes the outputs.",
                ),
                0x03 => (
                    "SIGHASH_SINGLE",
                    "That fixes only the output with the same number as the input. Others can \
                     change or add other outputs, unless another signature in the transaction \
                     fixes them.",
                ),
                0x81 => (
                    "SIGHASH_ALL|ANYONECANPAY",
                    "Others can add or change other inputs, unless another signature in the \
                     transaction fixes them.",
                ),
                0x82 => (
                    "SIGHASH_NONE|ANYONECANPAY",
                    "Others can take the coin of that input and send it to themselves, unless \
                     another signature on the same input fixes the outputs.",
                ),
                0x83 => (
                    "SIGHASH_SINGLE|ANYONECANPAY",
                    "That fixes only the output with the same number as the input. Others can \
                     use the coin of that input in another transaction, unless another signature \
                     on the same input fixes all outputs.",
                ),
                _ => (
                    "",
                    "That is no hash type of Bitcoin: no node will pass it on, and `me` cannot \
                     say what others can change.",
                ),
            };
            let name = if name.is_empty() {
                format!("the undefined hash type 0x{hash_type:02x}")
            } else {
                name.to_string()
            };
            format!(
                "warning: {} {} signed with {name}, not with SIGHASH_ALL. {open} If you did \
                 not choose that, sign the transaction again in your wallet with SIGHASH_ALL.",
                name_inputs(inputs),
                is_or_are(inputs),
            )
        })
        .collect()
}

/// What `me` says beside a transaction it takes: [`signature_count_warnings`],
/// [`sighash_warnings`], and that a spend of an anchor is worth nothing alone.
fn transaction_warnings(t: &mnemonic_engrave::sysw::tx::TxSummary) -> Vec<String> {
    let mut all = signature_count_warnings(t);
    all.extend(sighash_warnings(t));
    if !t.anchor_inputs.is_empty() {
        all.push(format!(
            "warning: {} {} a pay-to-anchor output, so this transaction can only be sent after \
             the parent that made it, or together with it. The `parent:` record is not cut and \
             may lack the signatures: keep the parent too, signed, until it is in a block.",
            name_inputs(&t.anchor_inputs),
            if t.anchor_inputs.len() == 1 {
                "spends"
            } else {
                "spend"
            },
        ));
    }
    all
}

/// One warning for each input that is not checked: its signatures can be counted, and
/// its script is in the coin, which `me` never has.
fn signature_count_warnings(t: &mnemonic_engrave::sysw::tx::TxSummary) -> Vec<String> {
    t.signature_count_unknown
        .iter()
        .map(|(input, held)| {
            format!(
                "warning: `me` cannot see how many signatures input {input} needs. It holds \
                 {held} signature{}, and the script that says how many are needed is in the \
                 coin it spends. If that script needs more, the input is half-signed and no \
                 node will accept this transaction. To find out, run `mt inspect` on the \
                 transaction with a node that has the coin, or on its finalized PSBT: it warns \
                 if the input is half-signed.",
                if *held == 1 { "" } else { "s" }
            )
        })
        .collect()
}

/// [`transaction_warnings`] at pack time, for `tx:` records and for the mt1
/// sets that confirm.
fn report_transaction_warnings(records: &[String]) {
    use mnemonic_engrave::sysw;
    let parents = sysw::tx::Parents::of(records);
    for (i, r) in records.iter().enumerate() {
        if !r.starts_with(sysw::record::TX_PREFIX) {
            continue;
        }
        let Ok(body) = sysw::record::decode_body(r) else {
            continue;
        };
        let Ok(mut t) = sysw::tx::parse(&body) else {
            continue;
        };
        parents.settle(&mut t);
        for w in transaction_warnings(&t) {
            eprintln!("me: record {i}, as given (records count from 0): {w}");
        }
    }
    for (csid, idxs, problem) in sysw::mt::set_problems(records) {
        if problem.is_some() {
            continue;
        }
        let set: Vec<String> = idxs.iter().map(|&i| records[i].clone()).collect();
        let Some((_, t)) = sysw::mt::decode_confirmed(&set, &parents) else {
            continue;
        };
        for w in transaction_warnings(&t) {
            eprintln!("me: mt1 set {csid:05x}: {w}");
        }
    }
}

/// Every record the container holds, IN RECORD ORDER, one line each.
///
/// F-609: this was FIVE passes -- MdMk, Mt, Descriptor, the composer's
/// key:/hash:/now:/phrase:, and F-598's unclaimed sweep -- each iterating every
/// record. Output was therefore ordered by PRINTER, so a container whose
/// classes interleave printed `record 0, record 2, record 1`, and a reader
/// comparing the list against a payload had to sort it themselves.
///
/// Merging them fixed two more defects that the five-pass shape had hidden:
///
/// * A `tx:` record with UNSIGNED inputs printed TWICE. `classify` is strict, so
///   such a record reads back `Class::Unknown`; the mt
///   pass keyed on the PREFIX and described it in full, and the unclaimed pass
///   then called the same record "unrecognised". Measured: two lines for record 0, the second
///   contradicting the first. One record now yields one line by construction.
/// * `print_unclaimed_records` had been inserted between
///   `print_descriptor_confirmation`'s doc comment and its `fn`, so the
///   descriptor printer silently lost its documentation to the newcomer. No
///   lint fires on that: there was no blank line for "empty line after doc
///   comment" to catch.
///
/// THE `tx:` PREFIX IS CHECKED BEFORE `classify`, deliberately, and that order
/// is what keeps an unsigned transaction of an older `me` from falling to the
/// unclaimed arm. A reader may disagree with the writer; it may not go quiet.
///
/// Set-level lines come after the per-record loop, because an mt SET is not a
/// record and has no index to sort by.
///
/// Sealed payloads' secret records stay unread: `show` has no passphrase, and
/// nothing here reaches the ciphertext.
fn print_records(s: &str) {
    use mnemonic_engrave::sysw;
    if s.is_empty() {
        return;
    }
    let records: Vec<String> = s.split('\n').map(str::to_owned).collect();
    // Both computed ONCE for the whole loop; each was recomputed per pass
    // before.
    let mdmk_unconfirmed = sysw::record::mdmk_unconfirmed_why(&records);
    let mt_unconfirmed = sysw::mt::mt_unconfirmed(&records);
    let parents = sysw::tx::Parents::of(&records);
    let faults = mnemonic_engrave::card_fault::faults(&records, true);

    for (i, r) in records.iter().enumerate() {
        // Ruled 12-22: the sentence ends the record's line.
        let fault = faults
            .iter()
            .find(|f| f.record == Some(i))
            .map(|f| format!("; {}", f.sentence))
            .unwrap_or_default();
        if r.starts_with(sysw::record::TX_PREFIX) {
            print_tx_line(i, r, &parents);
            continue;
        }
        match sysw::classify(r) {
            sysw::record::Class::MdMk => {
                let why = mdmk_unconfirmed
                    .iter()
                    .find(|(j, _)| *j == i)
                    .map(|&(_, w)| w);
                let state = if why.is_some() || !fault.is_empty() {
                    "unconfirmed"
                } else {
                    "confirmed"
                };
                match why.and_then(|w| w.version_note()) {
                    // F-449 stage 4a (SPEC §6a): the same state, with the reason.
                    Some(note) => outln!("public record {i}: md1/mk1 — {state}; {note}"),
                    None => outln!("public record {i}: md1/mk1 — {state}{fault}"),
                }
            }
            sysw::record::Class::Mt => {
                let state = mt_confirmation_state(mt_unconfirmed.contains(&i));
                outln!("public record {i}: mt1 chunk — {state}{fault}");
            }
            sysw::record::Class::Descriptor => print_descriptor_line(i, r),
            other => print_classified_line(i, r, other, &fault),
        }
    }
    print_mt_sets(&records, &parents);
    // A fault with no record to name has no line above. `show` reads a finished
    // payload, so the advice of `card_refusal` has nobody to follow it.
    for f in faults.iter().filter(|f| f.record.is_none()) {
        eprintln!("me: {}", f.sentence);
    }
}

fn mt_confirmation_state(unconfirmed: bool) -> &'static str {
    if unconfirmed {
        "unconfirmed — do not cut it"
    } else {
        "confirmed"
    }
}

/// A `tx:` record, keyed on the PREFIX rather than on `classify`.
///
/// `classify` is strict, so an unsigned transaction that an older `me` packed
/// reads back as `Class::Unknown` -- and `show` listing nothing at all for a
/// record the container demonstrably holds is worse than either verdict.
fn print_tx_line(i: usize, r: &str, parents: &mnemonic_engrave::sysw::tx::Parents) {
    use mnemonic_engrave::sysw;
    let Ok(b) = sysw::record::decode_body(r) else {
        outln!("public record {i}: `tx:` record whose body is not lowercase hex");
        return;
    };
    let Ok(mut t) = sysw::tx::parse(&b) else {
        outln!("public record {i}: `tx:` record whose body is not a transaction");
        return;
    };
    parents.settle(&mut t);
    let not_checked: Vec<usize> = t.signature_count_unknown.iter().map(|(n, _)| *n).collect();
    if t.every_input_signed && not_checked.is_empty() {
        outln!(
            "public record {i}: raw signed transaction — txid {}, {} bytes",
            t.txid_display,
            t.size
        );
    } else if t.every_input_signed {
        let (does, needs) = match not_checked[..] {
            [_] => ("does", "it needs"),
            _ => ("do", "they need"),
        };
        outln!(
            "public record {i}: raw transaction, NOT CHECKED whether it is fully signed: {} \
             {does} not say how many signatures {needs} — txid {}, {} bytes",
            name_inputs(&not_checked),
            t.txid_display,
            t.size
        );
    } else {
        outln!(
            "public record {i}: raw transaction with UNSIGNED input(s) — txid {}, {} \
             bytes; {} {} {NOT_FULLY_SIGNED}, so a plate cut from \
             this can never be broadcast. An older me packed it.",
            t.txid_display,
            t.size,
            name_inputs(&t.unsigned_inputs),
            is_or_are(&t.unsigned_inputs),
        );
    }
    print_anchor_inputs(&t);
    for w in transaction_warnings(&t) {
        outln!("      {w}");
    }
}

/// The inputs that hold no signature and need none.
fn print_anchor_inputs(t: &mnemonic_engrave::sysw::tx::TxSummary) {
    let (spend, need) = match t.anchor_inputs.len() {
        0 => return,
        1 => ("spends", "needs"),
        _ => ("spend", "need"),
    };
    outln!(
        "      {} {spend} a pay-to-anchor output and {need} no signature: a `parent:` record \
         here proves it",
        name_inputs(&t.anchor_inputs)
    );
}

/// §5.2's record in `show` for a `Descriptor`.
///
/// Before S2 a `Descriptor` record printed NOTHING here: `show` listed
/// `Class::MdMk` and `Class::Mt` and went silent on the one record `--as
/// descriptor` packs, so a container holding a wallet policy and a container
/// holding nothing looked the same. A reader may disagree with the writer; it
/// may not go quiet.
///
/// The vocabulary is §5.4's, reused rather than restated: the same
/// identification block `pack` printed to stderr, which is what makes `show`
/// re-runnable a week later when that stderr is gone. There is no
/// confirmed/unconfirmed state to report — a descriptor is not chunked, so
/// presence IS completeness for it.
fn print_descriptor_line(i: usize, r: &str) {
    // Classification proved the cascade parses it, so the block is always
    // `Some` here; the `else` is a total function rather than an `unwrap`
    // on an operator path.
    let Some(block) = mnemonic_engrave::descriptor::identification_block(r, None) else {
        outln!("public record {i}: descriptor — this build could not re-read it");
        return;
    };
    outln!("public record {i}: descriptor — complete in one record\n      {block}");
    if let Some(note) = mnemonic_engrave::descriptor::bare_record_note(r) {
        outln!("      {note}");
    }
}

/// Every remaining class: the composer's `key:`/`hash:`/`now:`/`phrase:`, and
/// F-598's sweep over the classes no printer used to claim.
///
/// THE MATCH IS EXHAUSTIVE ON PURPOSE -- NEVER ADD A WILDCARD ARM. It is the
/// single place that decides whether a class is SEEN, so adding a `Class`
/// variant must fail to compile until someone says which it is. A wildcard
/// would restore exactly the silence F-598 ended: eight classes invisible, no
/// record line, no count, no "N withheld", exit 0 -- measured on a container
/// holding a cleartext BIP-39 mnemonic and a passphrase.
///
/// Lines name the CLASS and never the material: the defect was that records
/// were invisible, not that contents were withheld, so closing it must not open
/// a disclosure surface.
fn print_classified_line(
    i: usize,
    r: &str,
    class: mnemonic_engrave::sysw::record::Class,
    fault: &str,
) {
    use mnemonic_engrave::sysw::composer_records::{parse, ComposerRecord};
    use mnemonic_engrave::sysw::record::Class as C;
    match class {
        // Claimed by a printer above; unreachable here, and named rather than
        // wildcarded so the exhaustiveness stays real.
        C::MdMk | C::Mt | C::Descriptor => {}
        C::Parent => {
            let read = mnemonic_engrave::sysw::record::decode_body(r).ok();
            let txid = read.and_then(|b| mnemonic_engrave::sysw::tx::parent(&b).ok());
            outln!(
                "public record {i}: parent transaction (parent:) — txid {}; it is proof for \
                 another record, and no plate is cut from it",
                txid.map(|t| t.txid_display).unwrap_or_default()
            );
        }
        C::Key | C::Hash | C::Now | C::Phrase => {
            let Some(Ok(rec)) = parse(r) else {
                // Classified as a composer record but unparseable: say so
                // rather than printing nothing.
                outln!("public record {i}: {}", class_name(class));
                return;
            };
            match rec {
                ComposerRecord::Key(k) => {
                    outln!("public record {i}: cosigner key (key:) — {}", k.text)
                }
                ComposerRecord::Hash(h) => {
                    // NAME THE KIND. This said "sha256 hashlock" under every
                    // kind, which is what let a tag-stripped hash256 record read
                    // as confirmation that stripping it was right.
                    //
                    // And slice from the END, not from 56: that literal is one
                    // of spec §10's six 64-hex assumptions, and a 40-hex
                    // ripemd160 digest through it PANICS.
                    //
                    // THE FULL DIGEST, on its own line (F-552): the elided form
                    // matches what the device draws, which is what makes a
                    // side-by-side comparison possible -- but `show` was the
                    // ONLY payload reader and the full value appeared nowhere.
                    // A `hash:` record is PUBLIC; the secret is the preimage.
                    let hx = hex(h.digest());
                    outln!(
                        "public record {i}: {} hashlock (hash:) — {}..{}",
                        h.kind().token(),
                        &hx[..8],
                        &hx[hx.len() - 8..]
                    );
                    outln!("    {}:{}", h.kind().token(), hx);
                }
                ComposerRecord::Phrase(_) => {
                    // SECRET and BEARER. `show` names the class and the method
                    // and NEVER the phrase, the derived preimage or its digest:
                    // a confirmation line goes to a terminal whose scrollback
                    // outlives the run.
                    outln!("secret record {i}: hashlock phrase (phrase:) — not shown");
                }
                ComposerRecord::Now { seconds, height } => {
                    // `show` cannot tell an auto-appended pack time from an
                    // operator-supplied bound, so it names neither provenance.
                    let when = match height {
                        Some(h) => format!("{seconds} (seconds), height {h}"),
                        None => format!("{seconds} (seconds)"),
                    };
                    outln!(
                        "public record {i}: pack time (now:) — {when}: a lower bound on the \
                         present the device echoes beside a time lock; never a locktime"
                    );
                }
            }
        }
        C::Mnemonic | C::Codex32Secret | C::Passphrase | C::Preimage => {
            outln!(
                "secret record {i}: {} — not shown",
                record_summary(r, class)
            );
        }
        C::FreeText | C::Mr | C::Tx | C::Address | C::Unknown => {
            if class == C::Unknown {
                if let Some(reason) = mnemonic_engrave::seal::record::ms1_unread(r) {
                    outln!("public record {i}: ms1 — {reason}");
                    return;
                }
            }
            outln!("public record {i}: {}{fault}", class_name(class));
        }
    }
}

/// The mt SET lines, after every per-record line. A set is not a record and has
/// no index to sort by.
///
/// PER SET, and the unconfirmed ones say WHY. `pack` refuses such a set; an older
/// `me` packed it.
fn print_mt_sets(records: &[String], parents: &mnemonic_engrave::sysw::tx::Parents) {
    use mnemonic_engrave::sysw;
    for (csid, idxs, problem) in sysw::mt::set_problems(records) {
        let set: Vec<String> = idxs.iter().map(|&i| records[i].clone()).collect();
        match problem {
            None => {
                let Some((_, t)) = sysw::mt::decode_confirmed(&set, parents) else {
                    continue;
                };
                outln!(
                    "  mt set {csid:05x}: txid {} — {} bytes, {} input(s), {} output(s), \
                     {} string(s)",
                    t.txid_display,
                    t.size,
                    t.inputs,
                    t.outputs,
                    set.len()
                );
                print_anchor_inputs(&t);
                for w in transaction_warnings(&t) {
                    outln!("      {w}");
                }
            }
            Some(p) => outln!(
                "  mt set {csid:05x}: {} — {} string(s) present. {}",
                set_state(&p),
                set.len(),
                describe_set_problem(&p)
            ),
        }
    }
}

/// SPEC §2.4: **seal iff the payload holds a `Class::is_secret()` record.**
///
/// Content decides, and the flags choose only HOW — `--passphrase-ask` to
/// supply one, `--passphrase-words N` for the generated length,
/// `--no-passphrase` to keep secret material in the clear (§13 D6 permits it;
/// F1 flags it at load).
///
/// **`--passphrase-ask`/`--passphrase-words` CANNOT seal a payload with
/// nothing secret in it, and this function refuses to pretend otherwise.**
/// Measured before this gate, and the defect predates it: `me sysw pack
/// --passphrase-words 4 <md1>` generated a passphrase, told the operator to
/// write it down and store it apart from the machine — and emitted
/// `sealed: false, ct_len: 0`. `pack` moves only SECRET records into the
/// ciphertext, so with none there the plaintext is empty, `sealed()` is
/// `ct_len > 0`, and the container is cleartext with a 16-byte AEAD tag
/// stranded past `total_len()`. The passphrase protected nothing and opened
/// nothing. So the flag is reported IGNORED, loudly, and no passphrase is
/// minted for an operator to keep forever.
///
/// **It says which way it went and why, on stderr, every time.** A
/// content-dependent default that is silent is worse than the default it
/// replaces: the operator cannot tell a deliberately-cleartext container from
/// a flag they forgot to pass.
///
/// The class names are the CLASSES, never the records: naming a `pass:`
/// record's body here would put a passphrase on stderr.
fn decide_sealing(
    records: &[String],
    no_passphrase: bool,
    passphrase_ask: bool,
    passphrase_words: Option<usize>,
) -> bool {
    use mnemonic_engrave::sysw;
    let secret: Vec<String> = records
        .iter()
        .enumerate()
        .filter(|(_, r)| sysw::classify(r).is_secret())
        .map(|(i, r)| format!("record {i} ({})", class_name(sysw::classify(r))))
        .collect();
    let asked = if passphrase_ask {
        Some("--passphrase-ask")
    } else if passphrase_words.is_some() {
        Some("--passphrase-words")
    } else {
        None
    };
    // Bug hunt E4 (2026-11-25): an md1/mk1 this tool cannot confirm is not
    // secret-class here, so `pack` never encrypts it, yet the device treats it
    // as SECRET (§5.3.2, ruling D6). The sealing line names such records and
    // says they stay unencrypted, so it agrees with `report_unconfirmed`'s
    // lines. Wording only: the sealing decision and the container are unchanged.
    // Quiet: `report_unconfirmed` walks again after this line and prints the
    // chunk-set-id warning there, once.
    let unconfirmed: Vec<usize> = sysw::record::mdmk_unconfirmed_quiet(records);
    let unconfirmed_note = (!unconfirmed.is_empty()).then(|| {
        let (noun, kind, pron) = match unconfirmed.len() {
            1 => ("record", "is an md1/mk1 record", "It is"),
            _ => ("records", "are md1/mk1 records", "They are"),
        };
        format!(
            "{noun} {} {kind} this tool cannot confirm.\n      \
             The device may classify this data as SECRET. {pron} not encrypted",
            index_list(&unconfirmed)
        )
    });
    let free_text = records
        .iter()
        .any(|r| sysw::classify(r) == sysw::record::Class::FreeText);
    if secret.is_empty() {
        // THE CASE §2.4 EXISTS FOR, and the only honest verdict: there is
        // nothing this container would encrypt.
        match &unconfirmed_note {
            // Free text is no secret kind, but `me` does not know what it says.
            None if free_text => eprint!(
                "sealing:  NOT SEALED — no record in this payload is of a secret kind, so there \n      \
                 is nothing to encrypt. Free text is never encrypted, whatever it says. The \n      \
                 container is cleartext: anyone holding the file can read it."
            ),
            None => eprint!(
                "sealing:  NOT SEALED — no record in this payload is secret material, so there \n      \
                 is nothing to encrypt. The container is cleartext: anyone holding the file \n      \
                 can read it."
            ),
            Some(note) => eprint!(
                "sealing:  NOT SEALED — no record in this payload is known secret material, \n      \
                 but {note}. \n      \
                 The container is cleartext: anyone holding the file can read it."
            ),
        }
        match asked {
            Some(flag) => eprintln!(
                "\n      \
                 {flag} is IGNORED here, deliberately. `pack` encrypts only secret-class \n      \
                 records, so a passphrase would have opened nothing and protected nothing \n      \
                 — and you would have had to keep it forever."
            ),
            None => eprintln!(),
        }
        return false;
    }
    if no_passphrase {
        eprintln!(
            "sealing:  NOT SEALED — you passed --no-passphrase, and this payload HOLDS \n      \
             SECRET MATERIAL ({}). It will sit in flash in cleartext.{}",
            secret.join(", "),
            match &unconfirmed_note {
                Some(note) => format!("\n      Also, {note}."),
                None => String::new(),
            }
        );
        return false;
    }
    eprintln!(
        "sealing:  SEALED — this payload holds secret material ({}), so it is encrypted \n      \
         and opens only with the passphrase{}. Pass --no-passphrase to write it in \n      \
         cleartext instead.{}{}",
        secret.join(", "),
        match asked {
            Some(flag) => format!(" you chose with {flag}"),
            None => " below".into(),
        },
        match &unconfirmed_note {
            Some(note) => format!("\n      Not sealed: {note}."),
            None => String::new(),
        },
        if free_text {
            "\n      Not sealed: the free text (text:), which is never encrypted."
        } else {
            ""
        }
    );
    true
}

/// Free text is never encrypted (SPEC_systemwide_payloads §3.3.1), so a seed
/// that somebody keeps as text stays readable. Say so; pack as before. Names
/// the kind and the record, never the text.
fn report_text_that_reads_as_secret(records: &[String]) {
    use mnemonic_engrave::sysw::{classify, record, text_secret};
    for (i, r) in records.iter().enumerate() {
        if classify(r) != record::Class::FreeText {
            continue;
        }
        let Some(reads) = record::decode_text(r)
            .ok()
            .and_then(|t| text_secret::reads_as_secret(&t))
        else {
            continue;
        };
        let advice = match reads {
            text_secret::Reads::SeedPhrase => {
                "Do not keep this payload. Give the words by themselves as a record, in small \
                 letters with one space between them, without text:, and me encrypts them, \
                 unless you pass --no-passphrase"
            }
            text_secret::Reads::Ms1 => {
                "Do not keep this payload. Give the ms1 string by itself as a record, without \
                 text:: me encrypts a seed card, unless you pass --no-passphrase, and says so if \
                 it cannot take the string"
            }
            text_secret::Reads::PrivateKey => {
                "Do not keep this payload. me has no record that encrypts a private key"
            }
        };
        eprintln!(
            "warning: record {i} (records count from 0) is free text, and it holds what reads as \
             {}. Free text is NOT encrypted: anyone who holds the file or the machine can read \
             it. {advice}.",
            reads.name()
        );
    }
}

/// `0`, `0 and 1`, `0, 1 and 2`: record indices for a sentence.
fn index_list(idx: &[usize]) -> String {
    match idx {
        [] => String::new(),
        [one] => one.to_string(),
        [init @ .., last] => format!(
            "{} and {last}",
            init.iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Is this record SHAPED like a hashlock carrier, whether or not it classifies
/// as one (H6 §4.3)?
///
/// It answers the question §8.2.2 needs and `classify` cannot: `classify` is the
/// ADMISSION-relevant answer, and every shape §4.3 narrows out is `Unknown` to
/// it. This is the diagnostic side -- `seal::record::preimage_plate` is
/// deliberately kept WIDE for exactly this purpose (a mistagged plate is still
/// NAMED a preimage plate when it is refused), plus the `phrase:` prefix, plus
/// the id/kind mismatch that ruling L24 diagnoses as neither and whose own
/// refusal still names the record.
fn hashlock_carrier_shaped(record: &str) -> bool {
    let t = record.trim();
    if t.starts_with(mnemonic_engrave::sysw::composer_records::PHRASE_PREFIX) {
        return true;
    }
    if mnemonic_engrave::seal::record::preimage_plate(t) {
        return true;
    }
    matches!(
        ms_codec::decode(t),
        Err(ms_codec::Error::TagKindMismatch { .. })
    )
}

/// H6 §3.3 / §8.2 — the payload-wide warnings `--pack-preimage` prints, on
/// stderr, BEFORE the passphrase ceremony (warnings 1-3).
///
/// Warning 4, the sealed-transit note, is printed by [`report_sealed_preimage`]
/// AFTER the sealing line, because "SEALED and holds a hashlock preimage" is a
/// follow-on from the sealing determination rather than a non-sequitur. It names
/// no direction: it used to say "the passphrase above" and the passphrase is
/// printed BELOW it, with `--passphrase-ask` not even prompted for yet (R0 round
/// 0, fidelity I-6 = journey M-1).
///
/// Host lines are stderr, carry no panel budget, and are exempt from the
/// device's ASCII rule; the shipped refusals already carry em dashes.
/// SPEC_hashlock_kinds §6 — say that a kind-tagged `hash:` record is INERT on
/// firmware without hashlock-kind support.
///
/// **The last moment the host can say it.** The record reaches the wire tagged,
/// the device's `ParseHashRecord` demands a 64-character body, so it classifies
/// as `ClassUnknown` and surfaces only in the door's generic "not understood"
/// count — no screen, no hashlock path. Silence at pack reads as assent, and
/// the operator's next act is to carry the payload to a machine where plates get
/// planned and steel gets cut (P3 journey walk, J-1).
///
/// **Phrased about the FIRMWARE, never about a phase or a version.** Phase 4
/// makes upgraded firmware read the tag; every device not yet flashed stays
/// inert forever, so a note that says "not yet" would expire into a lie while
/// the condition it describes is still true.
///
/// Runs on EVERY pack, not only under `--pack-preimage`: a payload may carry a
/// tagged `hash:` record and no carrier at all.
fn report_hash_kind_inertness(records: &[String]) {
    use mnemonic_engrave::sysw::composer_records::{parse, ComposerRecord, RecordHashKind};
    let mut kinds: Vec<RecordHashKind> = records
        .iter()
        .filter_map(|r| match parse(r) {
            Some(Ok(ComposerRecord::Hash(h))) if h.kind() != RecordHashKind::Sha256 => {
                Some(h.kind())
            }
            _ => None,
        })
        .collect();
    if kinds.is_empty() {
        return;
    }
    kinds.sort_unstable();
    kinds.dedup();
    let list: Vec<&str> = kinds.iter().map(|k| k.token()).collect();
    // THE "STRIPPING SUCCEEDS SILENTLY" CLAUSE IS hash256's ALONE (F-549).
    //
    // It used to be stated of every tagged record, and it is false for the
    // 20-byte kinds: stripping `ripemd160:` leaves 40 hex, which this very tool
    // REFUSES ("hash: sha256 needs exactly 64 lowercase hex characters", exit
    // 4). Only hash256 shares sha256's width and so strips to a legal record
    // committing the payload to a different digest.
    //
    // Over-warning is not harmless here: it teaches a false rule about the
    // 40-hex kinds and undermines a correct refusal the operator will meet if
    // they try it. `ms hashlock` already scopes its equivalent paragraph to
    // hash256 only; this brings the two into agreement.
    let silent_strip = kinds.contains(&RecordHashKind::Hash256);
    eprintln!(
        "me: note — this payload carries a kind-tagged hash record ({}). A device whose \
         firmware has no hashlock-kind support does not understand that tag: it counts the \
         record in the door's \"not understood\" total and builds NO hashlock path from it. \
         Do not strip the tag to make it parse.{}",
        list.join(", "),
        if silent_strip {
            " A hash256 digest is also 64 hex, so stripping THAT tag succeeds \
             silently and commits the payload to a different digest than the \
             wallet. Stripping a ripemd160 or hash160 tag leaves 40 hex, which \
             this tool refuses."
        } else {
            " An untagged record is read as sha256; stripping a ripemd160 or \
             hash160 tag leaves 40 hex, which this tool refuses rather than \
             misreads."
        }
    );
}

/// F-556: a payload whose `hash:` kind contradicts what its `phrase:` record
/// will derive on the device.
///
/// A `phrase:` record carries the derivation METHOD and no hash kind
/// (SPEC_hashlock_kinds §7.1 route 4), so the device always derives a **sha256**
/// lock from one. A payload holding a `ripemd160:` hash record AND a phrase
/// record therefore asserts two different kinds, and `me` is the tool holding
/// both: `ms` warns at emission, and nothing warned here.
///
/// **It asks rather than asserts.** The two records may legitimately belong to
/// different paths — a ripemd160 lock on path 1 and a phrase-derived sha256
/// lock on path 2 is a valid wallet. What the operator needs is to be told the
/// two cannot be the same path, not to be told they made a mistake.
///
/// BOUNDED, and that is why it is a warning and not a refusal: the device
/// catches a genuine mismatch at its reconciliation screen, so the cost is a
/// wasted compose cycle rather than funds. Bounded is not free.
///
/// It does NOT derive. Doing so would mean running the hardened KDF at pack
/// time to compare four digests, and the structural fact — a phrase record
/// means sha256 — is enough to say the sentence honestly.
fn report_phrase_record_kind_disagreement(records: &[String]) {
    use mnemonic_engrave::sysw::composer_records::{parse, ComposerRecord, RecordHashKind};
    let mut non_sha256: Vec<&'static str> = Vec::new();
    let mut has_phrase = false;
    for r in records {
        match parse(r) {
            Some(Ok(ComposerRecord::Hash(h))) if h.kind() != RecordHashKind::Sha256 => {
                non_sha256.push(h.kind().token());
            }
            Some(Ok(ComposerRecord::Phrase(_))) => has_phrase = true,
            _ => {}
        }
    }
    if non_sha256.is_empty() || !has_phrase {
        return;
    }
    non_sha256.sort_unstable();
    non_sha256.dedup();
    eprintln!(
        "me: note — this payload carries a {} hash record AND a phrase: record. A phrase \
         record has no kind field, so the device derives a SHA256 lock from it. If both are \
         meant for the SAME path, one of them is wrong and the device will say so at its \
         reconciliation screen — after you have composed. If they are different paths, this \
         is fine.",
        non_sha256.join(" and ")
    );
}

fn report_preimage_admission(records: &[String]) {
    use mnemonic_engrave::sysw::classify;
    use mnemonic_engrave::sysw::composer_records::{
        parse, ComposerRecord, HashLock, RecordHashKind,
    };
    use mnemonic_engrave::sysw::record::Class as C;

    let carriers: Vec<(usize, C)> = records
        .iter()
        .enumerate()
        .filter_map(|(i, r)| match classify(r) {
            c @ (C::Preimage | C::Phrase) => Some((i, c)),
            _ => None,
        })
        .collect();

    // §8.2.2 — the flag with nothing to admit. A WARNING, never a refusal: the
    // flag loosens admission, and loosening it over nothing costs nothing.
    //
    // AND IT IS SILENT WHEN A CARRIER-SHAPED RECORD IS PRESENT (R0 round 0,
    // journey I-3 = fidelity M-4). Every shape §4.3 narrows OUT -- the wrong-id
    // plate, the malformed X, the UPPERCASE spelling, the id/kind mismatch, and
    // every malformed `phrase:` record -- classifies `Unknown`, so `carriers`
    // is empty and this line fired directly above a refusal naming the same
    // record. MEASURED: *"holds no preimage plate and no `phrase:` record"*
    // immediately above *"record 0 … is a kind-0x03 preimage payload whose
    // 4-character id is not `hash`"*. This line is printed FIRST, so it is what
    // the operator reads first, and its plain meaning -- drop the flag, it did
    // nothing -- is the wrong next move. The refusal that follows says
    // everything they need; §12 item 5's own standard is "one refusal and not
    // three".
    if carriers.is_empty() {
        if !records.iter().any(|r| hashlock_carrier_shaped(r)) {
            eprintln!(
                "me: --pack-preimage was passed and this payload holds no preimage plate and no \
                 `phrase:` record. Nothing was admitted that would otherwise have been refused."
            );
        }
        return;
    }

    // §8.2.1 — transit, always, when a preimage or `phrase:` record is admitted.
    eprintln!(
        "me: WARNING — this payload carries a hashlock PREIMAGE. Anyone who holds the tag \
         can read it, and for a key-less hashlock path the preimage alone spends the coins. \
         Treat this payload as bearer material until it is on the machine and erased."
    );

    // §8.2.3 — the orphan check, over BOTH carriers.
    //
    // The `phrase:` half is the one that matters: a preimage record is produced
    // by `ms hashlock --out` and is correct by construction, while a `phrase:`
    // record has no CLI producer at all, so the operator hand-builds it as hex.
    // Two hand-build errors pass every rule the parser applies and are caught by
    // nothing else -- a SPACE AFTER THE COMMA (printable ASCII, so
    // `hardened, my phrase` is admitted and derives a different preimage from
    // `my phrase`), and the WRONG METHOD SELECTOR. Both are one PBKDF2 run away
    // here -- milliseconds on the host against ~10 s on the device, after a
    // pick, at a screen with no copy for a digest that matches nothing.
    let hashes: Vec<HashLock> = records
        .iter()
        .filter_map(|r| match parse(r) {
            Some(Ok(ComposerRecord::Hash(h))) => Some(h),
            _ => None,
        })
        .collect();
    // INCOMPLETE versus CONTRADICTORY, and only the second is a WARNING.
    // `ms hashlock --out X.txt` writes only the ms1 string and prints `hash:` to
    // stdout, so the minimal correct journey packs a payload with no `hash:`
    // record at all -- and a WARNING on every single run is how a warning stops
    // being read.
    //
    // ONCE PER PAYLOAD, ABOVE THE LOOP (R0 round 0, fidelity M-2). §3.3 makes
    // all four warnings payload-wide and this sentence's own subject is "this
    // payload"; inside the loop it printed once per carrier -- MEASURED, two
    // byte-identical copies for a payload holding a plate and a `phrase:`
    // record -- which works against the very reason it is a note and not a
    // warning. With no `hash:` record there is also nothing for a carrier to be
    // orphaned FROM, so the per-carrier check has nothing left to say.
    if hashes.is_empty() {
        eprintln!(
            "me: note — this payload holds no `hash:` record, so nothing here says which \
             policy the preimage unlocks. The Hashlock plates flow will print the digest \
             alone."
        );
        return;
    }
    for (i, class) in carriers {
        let Some(x) = preimage_of(&records[i], class) else {
            continue;
        };
        // COMPARE UNDER EACH RECORD'S OWN KIND. A sha256-only derivation
        // checked against a `hash:hash256:` record never matches, so the
        // operator would get a WARNING saying their phrase matches nothing --
        // when it matches perfectly, under the kind the record names. A warning
        // that fires on a correct payload is how a warning stops being read.
        if hashes
            .iter()
            .any(|hl| hl.kind().digest_of(&x) == hl.digest())
        {
            continue;
        }
        // Report the digest under each DISTINCT kind the payload actually
        // carries -- those are the values the operator would be comparing
        // against. Naming one bare digest would re-create the two-axis
        // collision §6 forbids.
        let mut kinds: Vec<RecordHashKind> = hashes.iter().map(|h| h.kind()).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let checked: Vec<String> = kinds
            .iter()
            .map(|k| {
                let hx = hex(&k.digest_of(&x));
                format!("{} {}..{}", k.token(), &hx[..8], &hx[hx.len() - 8..])
            })
            .collect();
        let checked = checked.join(", ");
        match class {
            C::Phrase => eprintln!(
                "me: WARNING — record {i}, as given (records count from 0) is a hashlock phrase whose \
                 digest matches no `hash:` record in this payload (checked: {checked}). Check \
                 the method selector and the text after the first comma — a space after the \
                 comma is part of the phrase and derives a different preimage."
            ),
            _ => eprintln!(
                "me: WARNING — record {i}, as given (records count from 0) is a preimage whose digest \
                 matches no `hash:` record in this payload (checked: {checked}). Nothing here \
                 tells the device which policy it unlocks, and the Hashlock plates flow will \
                 print the digest alone."
            ),
        }
    }
}

/// The 32-byte PREIMAGE X for an admitted carrier: decoded for a plate,
/// DERIVED for a `phrase:` record.
///
/// **Returns the preimage, not a digest** (SPEC_hashlock_kinds §3 F1: the
/// preimage is 32 bytes for every kind; only the digest width moves). It
/// returned `sha256(X)` before this cycle, which made the caller's comparison
/// blind to the other three kinds.
///
/// Deriving is what makes §8.2.3's phrase half possible at all, and it is the
/// reason the check lives on the host: PBKDF2 at 100,000 iterations is
/// milliseconds here and about ten seconds on the SH2.
///
/// `Zeroizing`: X is bearer material, and a plain `[u8; 32]` return copied it
/// out of `HashlockMethod::preimage`'s wiped buffer into one nothing wiped.
fn preimage_of(
    record: &str,
    class: mnemonic_engrave::sysw::record::Class,
) -> Option<Zeroizing<[u8; 32]>> {
    use mnemonic_engrave::sysw::composer_records::{parse, ComposerRecord};
    use mnemonic_engrave::sysw::record::Class as C;
    match class {
        C::Phrase => match parse(record) {
            Some(Ok(ComposerRecord::Phrase(p))) => Some(p.method.preimage(p.phrase.as_bytes())),
            _ => None,
        },
        C::Preimage => match &ms_codec::decode(record.trim()) {
            Ok((_, ms_codec::Payload::Preimage(x))) => Some(x.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// H6 §8.2.4 — the sealed-transit note, printed AFTER the sealing line.
///
/// Each clause is true of the container it names. `me seal` — the frozen Sealed
/// Payload container — refuses a preimage plate outright, at pack time on the
/// host and in `AdmitSection` on the device. THIS container does not: `sysw.Open`
/// runs no admission and the session appends both sections, so a sealed `sysw`
/// payload's preimage IS reachable after unlocking.
fn report_sealed_preimage(records: &[String]) {
    use mnemonic_engrave::sysw::classify;
    use mnemonic_engrave::sysw::record::Class as C;
    if !records
        .iter()
        .any(|r| matches!(classify(r), C::Preimage | C::Phrase))
    {
        return;
    }
    eprintln!(
        "me: this payload is SEALED and holds a hashlock preimage, so the device needs this \
         payload's passphrase before it can reach it. `me seal` — the Sealed Payload \
         container — refuses a preimage plate outright; this one does not."
    );
}

/// A record CLASS, for an operator. Names the class, never the record.
fn class_name(c: mnemonic_engrave::sysw::record::Class) -> &'static str {
    c.name()
}

/// Set by [`show_passphrase`], read by [`write_out_checked`].
static PASSPHRASE_SHOWN: AtomicBool = AtomicBool::new(false);

/// Show a passphrase `me` made. It is no diagnostic: this is its only copy, so a
/// failed write is the command's failure and not best effort.
fn show_passphrase(p: &str) -> Result<(), i32> {
    use std::io::Write as _;
    if stdout_out::stderr_cannot_show() {
        return Err(EXIT_IO);
    }
    let text = Zeroizing::new(format!(
        "passphrase — write this down and store it APART from the machine:\n\n    {p}\n"
    ));
    std::io::stderr()
        .lock()
        .write_all(text.as_bytes())
        .map_err(|_| EXIT_IO)?;
    PASSPHRASE_SHOWN.store(true, Ordering::Relaxed);
    Ok(())
}

fn report_strength(passphrase: Option<&str>, records: &[String]) {
    use mnemonic_engrave::sysw;
    let secret = records.iter().any(|r| sysw::classify(r).is_secret());
    let (desc, above) = match passphrase {
        None => ("no passphrase".to_string(), false),
        Some(p) => {
            let n = mnemonic_engrave::seal::passphrase::normalise(p);
            let above = sysw::cliff_above(&n);
            let words = n.split_whitespace().count();
            (format!("{words} words"), above)
        }
    };
    eprintln!(
        "strength: {desc} — {}",
        if above {
            "at or above the threshold"
        } else {
            "BELOW the threshold"
        }
    );
    if secret && !above {
        eprintln!(
            "me: WARNING — this payload carries secret material with weak or no passphrase \
             protection. Proceeding (spec §13 D3)."
        );
    }
}

/// What an invocation read, in BOTH shapes it is needed in.
///
/// `records` is the shipped newline-separated record stream. `document` is the
/// same input read WHOLE, which is what `SPEC_descriptor_input.md` §4.6 means by
/// "the whole input" and what §5.1's discriminator re-reads through the cascade:
/// a multi-line BlueWallet file and a pretty-printed JSON export are ONE
/// descriptor and stop being one the moment they are split into records.
///
/// For `--in` and stdin the document is the channel's own bytes. On argv it is
/// the operands joined with newlines — §5.1 makes a single argv operand the
/// document, and the join is the only reading of several that keeps a record's
/// index meaning what it means everywhere else.
///
/// Both fields are `Zeroizing`: a `phrase:` or `ms1` record is secret
/// material, and the records and the joined document are its copies. Its
/// `Debug` prints counts only.
struct Records {
    records: Zeroizing<Vec<String>>,
    document: Zeroizing<String>,
}

impl std::fmt::Debug for Records {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Records")
            .field("records", &self.records.len())
            .field("document", &"<redacted>")
            .finish()
    }
}

/// The post-parse argv gate of `sysw pack` (R2 / G-P3.5, P5 I-1, F-270).
///
/// Split out of [`read_records`] so `pack` can run it FIRST, ahead of its
/// usage checks (exit-code spec R2: the argv guard is the one check that
/// precedes usage), and still before any input is read. `read_records` calls it
/// too, so the gate holds for every caller of the reader.
fn argv_records_guard(argv: &[String], allow_argv_secret: bool) -> Result<(), (String, i32)> {
    // R2 / G-P3.5. THIS RUNS BEFORE ANYTHING ELSE `pack` DOES, and that is
    // the whole gate: a guard placed downstream of the work it exists to
    // prevent has already lost. Before it, `me sysw pack tx:<hex>` wrote
    // the container to stdout at exit 0 -- and on the DEFAULT path it also
    // generated a passphrase and told the operator to write it down first.
    //
    // argv is a PUBLIC channel: /proc/<pid>/cmdline is world-readable
    // without hidepid, `ps` shows it to every user on the box, and the
    // shell records it in a history file that outlives the machine. A raw
    // signed transaction is a BEARER instrument -- whoever reads it can
    // broadcast it -- so "prefer --in" is not enough. `mt` already refuses
    // a transaction as an argument for exactly this reason.
    //
    // Matched on the TRIMMED, case-folded prefix rather than through
    // `classify`, deliberately: a near-miss like ` TX:<hex>` is then
    // refused here for the BEARER reason rather than three screens later
    // for a formatting one. Neither message may name the body.
    let mut open = false;
    for (i, r) in argv.iter().enumerate() {
        use mnemonic_engrave::sysw::record::Class;
        // F-270: TRIM AND CASE-FOLD, and feed the result to BOTH arms.
        // This used to be `trim_start` only, and only the `tx:` prefix arm
        // consumed it -- `classify` received the RAW token -- so the
        // near-miss protection this gate's own comment describes existed
        // for one class of five. Measured: an uppercase `MS1…` was refused
        // as "not a form this container can place" at rc 4 rather than as
        // SECRET key material at rc 3, pointing the operator at
        // `sysw::classify` instead of at purging their history.
        let trimmed = r.trim().to_ascii_lowercase();

        // The `tx:` PREFIX check stays, and stays FIRST, for the reason
        // above: a near-miss like ` TX:<hex>` is refused here for the
        // BEARER reason rather than three screens later for a formatting
        // one. `classify` would call that shape `Unknown`.
        let by_parent = trimmed.starts_with(mnemonic_engrave::sysw::record::PARENT_PREFIX);
        let by_prefix = by_parent || trimmed.starts_with(mnemonic_engrave::sysw::record::TX_PREFIX);
        if allow_argv_secret {
            let class = mnemonic_engrave::sysw::classify(&trimmed);
            open = open || by_prefix || class.is_argv_forbidden();
            // The operator has said where they are. A single-user
            // air-gapped box or an amnesic Tails session has no other
            // observer and no persistence, and refusing there is friction
            // that teaches people to alias the flag on permanently -- the
            // failure mode that retired R3.
            continue;
        }

        // P5 I-1 — AND THE CLASS CHECK, because the prefix covered ONE of
        // five. Measured 2026-08-26: this gate refused a `tx:` record and
        // accepted, at exit 0 in silence, an `ms1` string (seed entropy), a
        // raw BIP-39 mnemonic, a `pass:` record, and the same transaction
        // carried as `mt1` strings. It refused a TRANSACTION while accepting
        // a SEED PHRASE.
        //
        // Keyed on the CLASS, not on a list of prefixes, so a class added
        // later is covered by `is_argv_forbidden` rather than by whoever
        // remembers to extend a match arm here.
        let class = mnemonic_engrave::sysw::classify(&trimmed);
        if by_prefix || class.is_argv_forbidden() {
            // NAME THE CLASS, NEVER THE BODY. Printing it back would put the
            // material in a SECOND public place -- the defect this refusal
            // exists to name.
            // The private-channel EXAMPLE must match the class. Showing
            // `mt encode --qr | me sysw pack` to someone who pasted a seed
            // phrase is advice for a different artifact entirely.
            let example = if by_parent {
                "    me sysw pack --in payment.txt --parent parent.hex --out p.bin"
            } else if by_prefix || class.is_bearer() {
                mnemonic_engrave::sysw::advice::BEARER_PRIVATE_CHANNEL_EXAMPLE
            } else {
                mnemonic_engrave::sysw::advice::SECRET_PRIVATE_CHANNEL_EXAMPLE
            };
            // The history steps are BUILT by `io::remedy`, so a test can run
            // the emitted line rather than a copy of it.
            let purge = mnemonic_engrave::io::remedy::history_purge_block("me sysw pack");
            let (what, why) = if by_parent {
                ("a `parent:` record", "It can hold the signatures of a transaction -- anyone who can read it could broadcast that")
            } else if by_prefix || class == Class::Tx {
                ("a `tx:` record", "A raw signed transaction is a BEARER instrument -- anyone who can read it can broadcast it")
            } else if class == Class::Mt {
                ("an `mt1` string", "An mt1 set carries a signed transaction -- anyone who can read the set can broadcast it")
            } else {
                (
                    "SECRET key material",
                    "It can spend everything derived from it, forever",
                )
            };
            return Err((
                format!(
                    "record {i}, as given (records count from 0), is {what} on \
                     ARGV. Refused; nothing was read and nothing was written.\n      \
                     {why} -- and argv is public: /proc, `ps` and \
                     your shell history all keep a copy.\n      \
                     Use a private channel instead:\n      \
                     {example}\n      \
                     \x20   me sysw pack --in records.txt --out p.bin\n\n      \
                     {purge}\n      \
                     If argv is safe where you are -- a single-user \
                     air-gapped box, an amnesic Tails session -- \
                     --allow-argv-secret proceeds."
                ),
                // REFUSED (8), not usage: the record is understood and
                // well-formed, and a private channel or
                // `--allow-argv-secret` waives the refusal.
                EXIT_REFUSED,
            ));
        }
    }
    // The guard runs again on the records alone; once is enough.
    static SAID: AtomicBool = AtomicBool::new(false);
    if open && !SAID.swap(true, Ordering::Relaxed) {
        eprintln!(
            "me: WARNING -- a secret or a signed transaction was passed on the COMMAND LINE.\n    \
             /proc/<pid>/cmdline is world-readable without hidepid, `ps` shows it, and your\n    \
             shell has already written it to history. Treat it as EXPOSED.\n    \
             For real material use --in <file> or stdin instead."
        );
    }
    Ok(())
}

/// `mt encode … | me sysw pack …` — a join an early draft claimed already
/// worked and which measurably did not.
fn read_records(
    argv: &[String],
    in_path: Option<&std::path::PathBuf>,
    allow_argv_secret: bool,
    as_present: bool,
) -> Result<Records, (String, i32)> {
    if let Some(p) = in_path.filter(|p| argv.is_empty() && !is_stdin_dash(p)) {
        let raw =
            strip_leading_bom(Zeroizing::new(std::fs::read_to_string(p).map_err(|e| {
                (format!("cannot read the --in file: {e}"), read_err_code(&e))
            })?));
        // R7, and it applies to THIS channel too -- see `no_records`.
        let records = Zeroizing::new(split_record_stream(&raw));
        let records = Zeroizing::new(
            // Named by its flag, never by the path typed (MBG-W8).
            no_records_guard(take(records), Some(std::path::Path::new("the --in file")))
                .map_err(|e| (e, EXIT_INVALID))?,
        );
        return Ok(Records {
            records,
            document: raw,
        });
    }
    if !argv.is_empty() {
        argv_records_guard(argv, allow_argv_secret)?;
        // R1 (bug hunt #4): argv AND --in. Checked AFTER the guard above, for
        // the pack arm's rule: a flag-shape usage error must not pre-empt a
        // refusal about material already in the shell's history.
        if in_path.is_some() {
            if !as_present {
                return Err((
                    "pass records on argv OR via --in, not both".to_string(),
                    EXIT_USAGE,
                ));
            }
            // With `--as`, the caller's §5.1 shape check refuses this
            // invocation in its own words. Read neither --in nor stdin.
            return Ok(Records {
                records: Zeroizing::new(argv.to_vec()),
                document: Zeroizing::new(argv.join("\n")),
            });
        }
        // §6b — `-` MEANS STDIN, AND IT IS IMPLEMENTED RATHER THAN MERELY
        // ACCEPTED. §6b's wording is permissive enough that an implementation
        // could take the flag and do nothing with it, and the compliant
        // implementation is then SILENTLY LOSSY: `… | me sysw pack --out b.bin
        // - text:6869` packed ONE record instead of two, at exit 0, on the
        // artifact that gets cut into metal. (Measured before this: exit 4,
        // nothing written -- `-` was read as a record and refused as
        // unclassifiable.)
        //
        // `sysw pack` is the ONLY surface that gains anything, because it is
        // the only one with a positional RECORD list. `me` and `bundle`
        // already default to stdin with no positional at all, and `sysw wipe`
        // has no positional -- so `-` stays a clap error on all three, and
        // that is asserted rather than assumed. (`sysw show -` reads the
        // container from stdin, §6j J1: its positional is a FILE, not a
        // record.)
        let dashes = argv.iter().filter(|r| r.as_str() == "-").count();
        if dashes > 1 {
            return Err((
                format!(
                    "`-` appears {dashes} times, and stdin can only be read once.\n      \
                     Pass it once, or put the records in a file and use --in."
                ),
                EXIT_USAGE,
            ));
        }
        if dashes == 1 {
            let from_stdin = read_stdin_records()?;
            // R7 again, and for the same reason: the operator ASKED for stdin,
            // so nothing arriving there is the failed-upstream signal, not an
            // instruction to pack the rest. Splicing zero records at exit 0
            // would build a container missing exactly what the pipeline was
            // supposed to supply.
            if from_stdin.is_empty() {
                return Err((
                    no_records_guard(Vec::new(), None).unwrap_err(),
                    EXIT_INVALID,
                ));
            }
            // Spliced IN PLACE. A record's position is the operator's, and
            // appending stdin at the end would silently reorder the container
            // relative to the command they typed.
            let mut out = Zeroizing::new(Vec::with_capacity(argv.len() + from_stdin.len() - 1));
            for r in argv {
                if r == "-" {
                    out.extend(from_stdin.iter().cloned());
                } else {
                    out.push(r.clone());
                }
            }
            let document = Zeroizing::new(out.join("\n"));
            return Ok(Records {
                records: out,
                document,
            });
        }
        return Ok(Records {
            records: Zeroizing::new(argv.to_vec()),
            document: Zeroizing::new(argv.join("\n")),
        });
    }
    // R7 for the stdin channel, through the same guard `--in` uses.
    let what = if as_present {
        "the wallet descriptor"
    } else {
        "the records, one per line,"
    };
    let raw = read_stdin_raw(what)?;
    let records = Zeroizing::new(split_record_stream(&raw));
    let records =
        Zeroizing::new(no_records_guard(take(records), None).map_err(|e| (e, EXIT_INVALID))?);
    Ok(Records {
        records,
        document: raw,
    })
}

/// Read the record stream from stdin, unguarded.
///
/// Extracted so the `-` splice and the no-argv default read stdin THE SAME WAY
/// — same tty note, same error, same splitting. Two readers of one channel is
/// how `--in` and stdin came to disagree about an empty input in the first
/// place.
fn read_stdin_records() -> Result<Zeroizing<Vec<String>>, (String, i32)> {
    Ok(Zeroizing::new(split_record_stream(&read_stdin_raw(
        "the records, one per line,",
    )?)))
}

/// `--parent`: the record that a file's transaction becomes, and a warning when an input
/// of it is empty.
fn parent_record(path: &std::path::Path) -> Result<(String, Option<String>), (String, i32)> {
    use mnemonic_engrave::sysw;
    let raw = std::fs::read_to_string(path).map_err(|e| {
        let msg = format!("cannot read the --parent file: {e}");
        (msg, read_err_code(&e))
    })?;
    let hex_text: String = raw
        .trim_start_matches('\u{feff}')
        .split_whitespace()
        .collect();
    let hex_text = hex_text.to_ascii_lowercase();
    let read = sysw::record::decode_body(&format!("{}{hex_text}", sysw::record::TX_PREFIX)).ok();
    let read = read.and_then(|b| {
        let t = sysw::tx::parse(&b).ok()?;
        Some((sysw::tx::without_witnesses(&b).ok()?, t))
    });
    let Some((bare, t)) = read else {
        let msg = "the --parent file is not one raw transaction in hex, signed or not. With \
                   Bitcoin Core: `bitcoin-cli getrawtransaction <txid>` for one that is \
                   sent, or the `hex` field of the answer that signed it.";
        return Err((msg.to_string(), EXIT_INVALID));
    };
    let empty: Vec<usize> = t.empty_inputs.iter().map(|(n, _, _)| *n).collect();
    let warning = (!empty.is_empty()).then(|| {
        format!(
            "the --parent transaction {} is perhaps not signed: its {} {} empty. Where such an input \
             spends a pay-to-anchor output, nothing is missing. Where it spends a legacy or a \
             nested segwit coin, signing it gives the transaction another id, and the payment \
             that spends it can then never be sent: sign the parent first, build and sign the \
             payment on the signed one, and give the signed file. Where it spends a native segwit \
             or taproot coin, the id stays as it is.",
            t.txid_display,
            name_inputs(&empty),
            is_or_are(&empty),
        )
    });
    let record = format!("{}{}", sysw::record::PARENT_PREFIX, hex(&bare));
    Ok((record, warning))
}

/// Move a vector out of its `Zeroizing` wrapper without copying its strings,
/// for a callee that takes `Vec<String>` by value and hands it back (the
/// caller rewraps the result). The wrapper is left holding an empty vector.
fn take(mut v: Zeroizing<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *v)
}

/// The container passphrase made from the generated one: a `Zeroizing` clone,
/// never a bare `String` (s3-gen-clone).
fn container_passphrase(generated: &Zeroizing<String>) -> Zeroizing<String> {
    generated.clone()
}

/// Remove exactly one U+FEFF at the very start of a stream's raw text
/// (FIX_me_admission_canonical §2 item 3). Nothing else is removed: a second
/// one, or one later, stays and is refused by the existing `Unrecognised` text.
///
/// The BOM is drained in place, so the text is not copied into a second
/// allocation that nothing would wipe.
fn strip_leading_bom(mut raw: Zeroizing<String>) -> Zeroizing<String> {
    if raw.starts_with('\u{feff}') {
        raw.drain(..'\u{feff}'.len_utf8());
    }
    raw
}

/// The stdin channel's bytes, before any splitting. Split out so the record
/// stream and the whole-input document are the SAME read — stdin can only be
/// read once, and two readers of one channel is how `--in` and stdin came to
/// disagree about an empty input in the first place.
fn read_stdin_raw(what: &str) -> Result<Zeroizing<String>, (String, i32)> {
    stdin_hint(what, true);
    let raw = read_to_zeroizing(&mut std::io::stdin().lock())
        .map_err(|e| (format!("stdin: {e}"), read_err_code(&e)))?;
    Ok(strip_leading_bom(raw))
}

/// FIX_stdio_contract D10/D11 (§6j J3): at a terminal, before a stdin read
/// blocks, one stderr line says what it waits for and how to end it, so the
/// wait does not read as a hang. `file_flag` adds ` (Or give it with --in
/// FILE.)` where `--in` reads the same input. No read turns echo off: what is
/// typed is shown (owner ruling of 2026-12-09), and the line never says typing
/// is hidden. Off a terminal it prints nothing.
fn stdin_hint(what: &str, file_flag: bool) {
    use std::io::IsTerminal;
    if std::io::stdin().is_terminal() {
        eprintln!(
            "me: reading {what} from stdin \u{2014} end with Ctrl-D.{}",
            if file_flag {
                " (Or give it with --in FILE.)"
            } else {
                ""
            }
        );
    }
}

/// `read_to_string` into a buffer that is wiped as it grows. `read_to_string`
/// itself regrows its `String` by reallocating, and each regrowth frees the old
/// allocation without wiping it, leaving a partial copy of a secret record
/// behind. Here every buffer that is outgrown is a `Zeroizing` that is dropped
/// wiped once its bytes have been copied into the larger one.
fn read_to_zeroizing(r: &mut impl Read) -> std::io::Result<Zeroizing<String>> {
    let mut buf: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::with_capacity(8192));
    let mut chunk = Zeroizing::new([0u8; 4096]);
    loop {
        let n = match r.read(&mut chunk[..]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buf.len() + n > buf.capacity() {
            let mut grown = Zeroizing::new(Vec::with_capacity((buf.len() + n) * 2));
            grown.extend_from_slice(&buf);
            buf = grown; // the outgrown buffer drops here, wiped
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    match std::str::from_utf8(&buf) {
        // Moved, not copied: the String takes the Vec's allocation.
        Ok(_) => Ok(Zeroizing::new(
            String::from_utf8(std::mem::take(&mut *buf)).expect("checked above"),
        )),
        Err(_) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )),
    }
}

/// **`kind` is its own parameter, and F-259 is why.** It used to travel in the
/// `allow_world_readable` seat: `wipe` passed `WIPE_IMAGE_CARRIES_NO_SECRET:
/// bool = true` there, meaning "this holds nothing", while the flag means "this
/// file's permissions are my problem". The mode gate consulted it and behaved;
/// the terminal gate never looks at that parameter, so it refused a zeros image
/// as BEARER. **One `bool` that two callers read differently.**
fn emit(
    bytes: &[u8],
    out: Option<&std::path::PathBuf>,
    kind: PayloadKind,
    allow_world_readable: bool,
) -> i32 {
    use std::io::IsTerminal;
    // F-244: this used to be `std::fs::write`, which creates at 0o666 & ~umask
    // -- so an UNSEALED container holding a BIP-39 mnemonic landed at 0644 while
    // `write_private` sat one screen away, documented for exactly this threat,
    // and used only for NDEF/manifest/uf2. The container was less protected than
    // the artifact that merely depicts key material. (`write_private` is in
    // `mnemonic-io-lib`'s `write` module since P1 row 6; it is imported above.)
    // F-253 — a TERMINAL is not a destination for a bearer container. This runs
    // BEFORE the mode check because the mode check cannot reach it: a TTY is a
    // character device, and character devices are exempt there (that exemption
    // is load-bearing for `/dev/null`, which is mode 0666).
    //
    // `--allow-world-readable` does NOT override this. It is the operator saying
    // "this file's permissions are my problem"; it is not a request to paint the
    // container across their scrollback, and there is a file-shaped route two
    // lines away in the message.
    if let Some(code) = refuse_write_block(
        write_block(
            out.is_some(),
            kind,
            allow_world_readable,
            std::io::stdout().is_terminal(),
            stdout_world_readable_mode(),
        ),
        bytes.len(),
    ) {
        return code;
    }
    match out {
        Some(p) => match write_out_checked(p, "--out", bytes, Some(kind)) {
            Ok(()) => EXIT_OK,
            // A write that failed is the environment, not the artifact: a
            // read-only directory or a full disk. IO, exit 32 (R8).
            Err(code) => code,
        },
        // A failed stdout write ends the verb inside the writer (S1a-S1d).
        None => {
            // As for a file: the passphrase is on the screen before the write.
            let void = if PASSPHRASE_SHOWN.load(Ordering::Relaxed) {
                ". The passphrase above opens nothing: cross it out."
            } else {
                ""
            };
            stdout_out::write_payload(bytes, void);
            EXIT_OK
        }
    }
}

/// `{R}`, `{r}` of S1 §14g on the `me` surface: the record by its position in
/// the list as given.
fn mr_record(i: usize) -> String {
    format!("record {i}, as given (records count from 0)")
}

/// What md says about the cards of a set that it seats.
fn print_notes(notes: &[String]) {
    for note in notes {
        eprintln!("me: {note}");
    }
}

/// The line of a card refusal. `first` is where the second list starts, for a
/// command that counts its two lists apart. A fault with no record to name is
/// its sentence and what to do.
fn card_refusal(f: &mnemonic_engrave::card_fault::Fault, first: usize) -> String {
    match f.record {
        Some(r) => format!(
            "me: {}: {}",
            mr_record(r.checked_sub(first).unwrap_or(r)),
            f.sentence
        ),
        None => format!("me: {} Give the strings of one card at a time.", f.sentence),
    }
}

/// S1 §14g's sentences for the §14b reasons, `me` form. `len` is `{n}` and
/// `prefix` is `{p}`.
fn mr_string_sentence(
    reason: mnemonic_engrave::sysw::mr::MrReason,
    i: usize,
    len: usize,
    prefix: &str,
) -> String {
    use mnemonic_engrave::sysw::mr::MrReason as M;
    let r = mr_record(i);
    match reason {
        M::Case => format!(
            "{r} is an mr1 string with capital letters; the mr1 strings of a kit are all \
             lowercase, as mr prints them."
        ),
        M::Character => format!("{r} begins mr1 but holds a character no mr1 string uses."),
        M::Length => format!(
            "{r} begins mr1 but is {len} characters long; an mr1 string is 17 to 96 characters \
             long."
        ),
        M::Checksum => format!(
            "{r} is an mr1 string whose checksum does not match: at least one character is \
             wrong."
        ),
        M::Version => {
            // The version is the first data symbol, the fourth character.
            let n = prefix
                .chars()
                .nth(3)
                .and_then(|c| "qpzry9x8gf2tvdw0s3jn54khce6mua7l".find(c))
                .unwrap_or_default();
            format!("{r}: mr1 version {n} is not one this release reads (it reads 1)")
        }
        M::ChunkShort => format!("{r} is an mr1 chunk too short to hold its chunk header."),
        M::ChunkPadding => format!(
            "{r} is an mr1 chunk that does not end the way mr ends a chunk (0 to 4 zero bits \
             after its last byte)."
        ),
    }
}

/// S1 §14g's sentence for one reason, `me` form. `records` is the list as
/// given, read only for the §14b reasons' `{n}` and `{p}` inside a kit.
fn mr_sentence(
    reason: mnemonic_engrave::sysw::mr::Reason,
    detail: &mnemonic_engrave::sysw::mr::Detail,
    records: &[String],
) -> String {
    use mnemonic_engrave::sysw::mr::{Detail as D, Reason as R};
    match (reason, detail) {
        (R::Mr(m), D::Record(i)) => {
            let t = records.get(*i).map(|r| r.trim()).unwrap_or("");
            mr_string_sentence(
                m,
                *i,
                t.chars().count(),
                &t.chars().take(4).collect::<String>(),
            )
        }
        (
            R::SetCount,
            D::Count {
                begins,
                record,
                count,
                first_count,
            },
        ) => format!(
            "The mr1 card that begins {begins} disagrees with itself: {} says the card has \
             {count} chunks, but its first chunk says {first_count}.",
            mr_record(*record)
        ),
        (
            R::SetIndex,
            D::Index {
                begins,
                record,
                index,
                count,
            },
        ) => format!(
            "The mr1 card that begins {begins} has {count} chunks, numbered 0 to {}, but {} is \
             numbered {index}.",
            count - 1,
            mr_record(*record)
        ),
        (
            R::SetDuplicate,
            D::Duplicate {
                begins,
                index,
                records: [a, b],
            },
        ) => format!(
            "The mr1 card that begins {begins} holds chunk {index} twice: records {a} and {b}, \
             as given (records count from 0). Each copy of a card holds each chunk once, and a \
             copy must be complete before the next copy starts."
        ),
        (
            R::SetMissing,
            D::Missing {
                begins,
                index,
                count,
            },
        ) => format!(
            "The mr1 card that begins {begins} is incomplete: chunk {index} of its {count} \
             chunks is missing (chunks are numbered from 0), or a chunk repeated after a \
             complete copy began a second, incomplete copy."
        ),
        (R::SetSlices, D::Begins(begins)) => format!(
            "The mr1 card that begins {begins} is not divided into chunks the way mr divides a \
             card, so mr did not write it."
        ),
        (R::SetId, D::Begins(begins)) => format!(
            "The mr1 card that begins {begins} does not match its own chunk-set id: its chunks \
             come from different cards, or one was altered."
        ),
        (
            R::CardSplit,
            D::Split {
                kind,
                begins,
                record,
            },
        ) => format!(
            "The {} card that begins {begins} is split: {} sits between its strings but is not \
             part of it. Keep each card's strings together.",
            kind.name(),
            mr_record(*record)
        ),
        (R::KitOtherRecord, D::Other { record, class }) => format!(
            "{} is not an md1, mk1 or mr1 string (it is: {}), so this payload is not a kit.",
            mr_record(*record),
            class_name(*class)
        ),
        (R::Mr(_), D::ContentVersion { record, got }) => format!(
            "{}: {}",
            mr_record(*record),
            mnemonic_engrave::card_fault::mr_content_version_sentence(*got)
        ),
        // R49: a card that is not read says why; only a broken one is
        // "incomplete or damaged".
        (R::KitUnconfirmedMdmk, D::Record(i)) => {
            match mnemonic_engrave::sysw::record::unread_sentence(records, *i) {
                Some(why) => format!("{}: {why}", mr_record(*i)),
                None => format!(
                    "{} is an md1 or mk1 string whose card does not decode: it is incomplete or \
                     damaged.",
                    mr_record(*i)
                ),
            }
        }
        // The reason and its detail come from one `Refusal`, so a mismatch is a
        // skew between two modules, not an input: say so rather than panic.
        (r, _) => format!(
            "an mr1 refusal ({}) with a detail that does not fit it",
            r.name()
        ),
    }
}

/// SPEC §5.3.3's refusal sentences (FIX_me_admission_canonical §4). None names
/// any part of the record. The `pass:` sentence carries NO remedy line: that
/// line would invite typing the passphrase into a shell command.
fn canonical_sentence(i: usize, why: mnemonic_engrave::sysw::Spelling) -> String {
    use mnemonic_engrave::sysw::Spelling as S;
    match why {
        S::LineBreak => format!(
            "record {i}, as given (records count from 0) contains a line break (LF or CR). A record is one \
             line, and records are stored separated by LF, so this one would be read back as several records. Put the \
             record on one line and delete any stray CR (it does not show on screen; \"$(cat file)\" of a CRLF file keeps \
             one), one record per line (--in or stdin) or per argument, and re-run; to pack a whole descriptor document, \
             pass it with --as."
        ),
        S::Padding => format!(
            "record {i}, as given (records count from 0) begins or ends with whitespace. Records are stored \
             exactly as given, so the whitespace would be engraved as part of this one. Remove it and re-run."
        ),
        S::MnemonicSeparator => format!(
            "record {i}, as given (records count from 0) is a BIP-39 mnemonic whose words are not separated \
             by single spaces (a doubled space, a tab or another space character). The device reads a seed only in that \
             spelling and would not recognise this record as one. Separate the words with one ordinary space each and re-run."
        ),
        S::NoPlateGlyph(at) => format!(
            "record {i}, as given (records count from 0) is a text: record whose character {at} (characters count \
             from 1) is not one the SeedHammer II plate font can engrave. Use only printable ASCII (space to ~) and \
             line breaks, then re-run."
        ),
        S::BlankText => format!(
            "record {i}, as given (records count from 0) is a text: record with nothing to engrave: its text is empty, \
             or only spaces and line breaks. Leave the record out or give it a text, then re-run."
        ),
        S::NotUtf8Body(prefix) => {
            let head = format!(
                "record {i}, as given (records count from 0) begins `{prefix}` and its body is lowercase hex, \
                 but the bytes it decodes to are not UTF-8 text (§5.3.1)."
            );
            if prefix == "text:" {
                format!(
                    "{head} Encode the text's own UTF-8 bytes:\n      printf '%s' 'your text here' | xxd -p | tr -d '\\n'"
                )
            } else {
                head
            }
        }
    }
}

fn sysw_error(e: &mnemonic_engrave::sysw::SyswError) -> String {
    use mnemonic_engrave::sysw::SyswError as E;
    match e {
        // Two situations, two remedies, and they are not close: one is "hex
        // your body", the other is "this tool cannot place that at all". The
        // first version of this said only the second, so the operator whose
        // `pass:` body was plain text was told about descriptors and addresses.
        // H6 §8.1.1. A well-formed preimage plate (id `hash`) or a `phrase:`
        // record in a payload that did not ask for one.
        //
        // THE FINAL SENTENCE IS EMITTED ONLY FOR THE PLATE-SHAPED CARRIERS THIS
        // FLAG ACTUALLY ADMITS. For any other id the advice would be
        // affirmatively false -- `--pack-preimage` refuses a wrong-id record on
        // the next run (§4.3), and the operator is then sent to `ms hashlock`,
        // which refuses it a third time in a message written for a different
        // audience. Three refusals, none of them saying the one thing that is
        // true and actionable; a wrong-id record gets §8.1.2 straight away,
        // from the no-flag path too, and sees ONE refusal.
        E::PreimageNotAdmitted(i, class) => {
            use mnemonic_engrave::sysw::record::Class as C;
            let what = match class {
                C::Phrase => "a hashlock PHRASE record (phrase:)",
                _ => "a hashlock PREIMAGE plate (kind 0x03)",
            };
            format!(
                "record {i}, as given (records count from 0) is {what}, not a seed record; this \
                 payload did not ask for one. A preimage backs a hashlock spend path, not \
                 a wallet — keep it with the policy it unlocks, and do not re-encode it as \
                 entropy. Re-run with --pack-preimage if that is what you intend."
            )
        }
        // F-677: `ms hashlock`'s F-539 stop, in `ms hashlock`'s own sentences
        // (ms-cli src/cmd/hashlock.rs) -- one vocabulary across both tools, so
        // an operator who has read one has read the other. Only the `--hex`
        // parenthetical is dropped: `me` has no `--hex`. The width is printed,
        // the phrase never is.
        E::PhraseLooksLikeDigest(i, chars) => format!(
            "record {i}, as given (records count from 0) is a hashlock PHRASE record (phrase:), \
             and that phrase is {chars} hex characters, the width of a digest. \
             Hashing it commits the wallet to the ASCII of those characters, \
             NOT to the digest they spell.\n\
             \n\
             If you already hold a DIGEST, it is finished -- do not pack it as a \
             phrase. Use it directly:\n\
             \x20 md compose --wrapper <wrapper> --spend-path '<k>of<n>,<kind>=<digest>'\n\
             \x20 me sysw pack 'hash:[<kind>:]<digest>'\n\
             \n\
             If you really meant this as a phrase, re-run with \
             --phrase-looks-like-digest-ok."
        ),
        // Neither branch prints the record — a `pass:` body is a passphrase.
        E::Unclassifiable(i, why) => {
            use mnemonic_engrave::sysw::UnknownReason as U;
            match why {
                U::NonHexBody(prefix) => {
                    let head = format!(
                        "record {i}, as given (records count from 0) begins `{prefix}`, but its body is \
                         not lowercase hex. That prefix is RESERVED, so a body it cannot \
                         decode is refused rather than quietly engraved as free text \
                         (§5.3.1)."
                    );
                    // A `pass:` body is a passphrase: no remedy line, because the
                    // one-liner would invite typing it into a shell command, into
                    // the shell's history (fixdoc28-n1, s3-remedy-argv).
                    if *prefix == "pass:" {
                        head
                    } else if *prefix == "parent:" {
                        format!(
                            "{head} Leave the record out and give the file of that transaction \
                             with --parent: me makes the record."
                        )
                    } else if *prefix == "tx:" {
                        format!(
                            "{head} Give the transaction's own hex and nothing else after \
                             `tx:`: write the letters A to F small, and take out any other \
                             character. Or make the record with `mt encode --qr`."
                        )
                    } else {
                        format!(
                            "{head} Encode the body first:\n      \
                             printf '%s' 'your text here' | xxd -p | tr -d '\\n'"
                        )
                    }
                }
                U::NotATransaction(e) => format!(
                    "record {i}, as given (records count from 0) begins `tx:` and its body is hex, \
                     but the bytes are not one serialized Bitcoin transaction ({e}). The \
                     prefix is RESERVED for a raw signed transaction — produce the record \
                     with `mt encode --qr` rather than by hand"
                ),
                U::NotAParent(e) => {
                    use mnemonic_engrave::sysw::tx::ParentError as Q;
                    let why = match e {
                        Q::NotATransaction(e) => {
                            format!("the bytes are not one serialized Bitcoin transaction ({e})")
                        }
                        Q::HoldsWitnesses => "the transaction holds witnesses, which such a \
                             record leaves out"
                            .to_string(),
                    };
                    format!(
                        "record {i}, as given (records count from 0) begins `parent:` and its \
                         body is hex, but {why}. Leave the record out and give the file of \
                         that transaction with --parent: me makes the record."
                    )
                }
                U::UnsignedInputs(idx) => format!(
                    "record {i}, as given (records count from 0) is a `tx:` record whose transaction \
                     parses but whose {} {} {NOT_FULLY_SIGNED} — it is \
                     unsigned, its signatures were stripped in transit, or its signer \
                     could not sign that input and wrote the script alone.\n      \
                     This is refused because the txid does NOT change when signatures are \
                     removed: the record would show the txid you expect, and the plate cut \
                     from it could never be broadcast.\n      \
                     Re-export the FINALIZED transaction from your signer. An input that \
                     waits for a timelock must have its sequence number set before it is \
                     signed.\n      \
                     {ANCHOR_WAY} {NEEDS_NONE}",
                    name_inputs(idx),
                    is_or_are(idx)
                ),
                // Named separately from Unrecognised because Unrecognised's
                // text is FALSE here: it says "not an md1/mk1/ms1/mt1 string",
                // and this string IS an ms1 string. The cause is the PROFILE,
                // not the classifier, and the message says so. The length and
                // the two length sets are shape, never content — the record
                // itself is a seed and is never echoed.
                U::Ms1Unread(text) => {
                    format!("record {i}, as given (records count from 0): {text}")
                }
                U::TagKindMismatch => format!(
                    "record {i}, as given (records count from 0) is an ms1 string whose 4-character \
                     id and kind byte disagree; it is refused rather than read by either \
                     field (SPEC_ms_hashlock §1 rule 2). A damaged or forged plate — \
                     re-encode it from the source rather than editing the string."
                ),
                // H6 §8.1.2, F-503 and F-504. This arm covers a FAMILY, not a
                // shape: a kind-0x03 record that `--pack-preimage` would not
                // admit, for any combination of two independent faults — the
                // id (not `hash`, or `hash` in another case) and the payload
                // width (an X that is not 32 bytes). A well-formed plate under
                // the canonical id is admissible and reaches
                // PreimageNotAdmitted instead, so at least one fault always
                // holds here.
                //
                // THE BODY IS COMPOSED FROM THE FAULTS ACTUALLY FOUND rather
                // than chosen from fixed combinations, because both earlier
                // spellings told operators something false: F-503, a record
                // whose id WAS `hash` was told its id was not; F-504, the
                // UPPERCASE spelling was told the same and then handed the
                // 1-in-256 collision sentence, which is true only of a 33-byte
                // payload under a FOREIGN id — the one case where a plate and a
                // BIP-93 seed backup are genuinely indistinguishable.
                U::PreimagePlate { id, x_len } => {
                    use mnemonic_engrave::sysw::PreimageId as P;
                    // The id clause is a MODIFIER when the id is right and a
                    // FAULT otherwise, which is why the two are not joined with
                    // a bare "and": "under the id `hash` and whose X is …" is
                    // not English, and the sentence an operator reads has to be.
                    let id_clause = match id {
                        P::Hash => "under the id `hash`",
                        P::HashOtherCase => {
                            "whose id is `hash` written in another case — the uppercase, \
                             QR-alphanumeric spelling"
                        }
                        P::Other => "whose 4-character id is not `hash`",
                    };
                    let x_clause = match (id, x_len) {
                        (_, None) => String::new(),
                        (P::Hash, Some(n)) => format!(" whose X is {n} bytes, not 32"),
                        (_, Some(n)) => format!(" and whose X is {n} bytes, not 32"),
                    };
                    // The lowercase remedy only when case is the ONLY fault:
                    // lowercasing a record whose X is the wrong width fixes
                    // nothing, and offering it would send the operator around a
                    // loop.
                    let remedy = match (id, x_len) {
                        // Case is the ONLY fault: lowercasing fixes it, and
                        // lowercasing a record whose X is the wrong width fixes
                        // nothing, so the hint is offered here and nowhere else.
                        (P::HashOtherCase, None) => {
                            "A record is hashed in its canonical lowercase form (§5.3), so \
                             lowercase the string rather than editing it — or re-encode it \
                             with `ms hashlock`."
                        }
                        // The id is right and the width is not: the string is a
                        // damaged or hand-built plate, and the source it should
                        // come from is named.
                        (P::Hash, Some(_)) => {
                            "This string is a damaged or hand-built plate: re-encode it with \
                             `ms hashlock` from the phrase or the 32-byte preimage rather than \
                             editing the string."
                        }
                        _ => "Re-encode it with `ms hashlock` rather than editing the string.",
                    };
                    // Only a well-formed 33-byte payload under a foreign id can
                    // actually be a seed backup; anything else cannot be, and
                    // the sentence would be noise pointing at a wrong cause.
                    let collision = if *id == P::Other && x_len.is_none() {
                        " If this string is a 33-byte seed backup that happens to begin 0x03, \
                         it is not a preimage: roughly 1 in 256 of them look like this."
                    } else {
                        ""
                    };
                    format!(
                        "record {i}, as given (records count from 0) is a kind-0x03 preimage payload \
                         {id_clause}{x_clause}. A preimage plate is kind 0x03 under the id \
                         `hash` followed by exactly 32 bytes (SPEC_ms_hashlock §1 rule 2), and \
                         --pack-preimage admits only that. {remedy}{collision}"
                    )
                }
                U::Bip93OutsideTheProfile(len) => format!(
                    "record {i}, as given (records count from 0) is a VALID BIP-93 codex32 string — the \
                     checksum is good — but not a constellation `ms1` record, so this \
                     container cannot place it.\n      \
                     `ms1` is a two-gate PROFILE over BIP-93: the whole string must be \
                     {:?} characters (entropy) or {:?} (mnemonic), and the 4-character id must \
                     be `entr` (a seed) or `hash` (a hashlock preimage plate, which is refused \
                     for its kind). This one is {len} characters.\n      \
                     A plain codex32 secret holds a BIP-32 master seed, which is not the BIP-39 \
                     entropy an `ms1` holds: an `ms1` made from its bytes is ANOTHER wallet. Keep \
                     that card; `me` cannot pack it.\n      \
                     A share made by `ms split` is no secret by itself: put the shares, one per \
                     line, in a file, run `ms combine --to ms1 --in FILE`, and pack the `ms1` that \
                     it prints.",
                    ms_codec::consts::VALID_STR_LENGTHS,
                    ms_codec::consts::VALID_MNEM_STR_LENGTHS,
                ),
                U::Mr(f) => mr_string_sentence(f.reason, *i, f.len, &f.prefix),
                U::OtherLanguage(language) => format!(
                    "record {i}, as given (records count from 0) is {}",
                    mnemonic_engrave::seal::passphrase::other_language_sentence(language)
                ),
                U::WrongChecksum(words) => format!(
                    "record {i}, as given (records count from 0) is {words} words of the BIP-39 \
                     English list, but their checksum does not hold: a word is wrong, or words \
                     have changed places. Compare each word and its place with your backup. Do \
                     not try words until one fits: another phrase whose checksum holds is \
                     another wallet."
                ),
                U::Unrecognised => format!(
                    "record {i}, as given (records count from 0) is not a form this container can \
                     place: not a BIP-39 mnemonic, not an md1/mk1/mr1/ms1/mt1 string, and not \
                     a `text:`/`pass:`/`tx:`/`parent:`/`key:`/`hash:`/`now:`/`phrase:` record. Addresses are not \
                     classifiable here, \
                     and neither is a wallet descriptor `me` refuses — see sysw::classify"
                ),
                // H6 adds a FIFTH reserved prefix, and this arm is where a
                // `phrase:` record's own failure lands (R0 round 0, journey
                // I-1): it called one "a `key:`/`hash:`/`now:` record" and then
                // offered build recipes for those three and not for the one the
                // operator is holding. With no verb emitting a `phrase:` record
                // (§13), this text and `pack`'s help ARE the producer.
                U::Composer(e) => format!(
                    "record {i}, as given (records count from 0) is a `key:`/`hash:`/`now:`/`phrase:` \
                     record whose body fails its rule ({}).\n      {}\n      Build the record \
                     yourself: a key record is `key:` + the hex of \
                     `[fingerprint/path]xpub` exactly as `md decompose` prints it; a hash record \
                     is `hash:` + a sha256 digest as 64 lowercase hex, or `hash:<kind>:` + that \
                     kind's digest for hash256, ripemd160 or hash160 — IF A RECORD ALREADY \
                     CARRIES A KIND TAG, DO NOT DELETE IT TO SATISFY THIS RULE: an untagged \
                     record is read as sha256, and a hash256 digest is also 64 hex, so \
                     stripping the tag is accepted and commits the payload to a different \
                     digest than the wallet; a now record is `now:` \
                     + the hex of `<seconds>[,<height>]`; a phrase record is `phrase:` + the hex \
                     of `<method>,<phrase>` with method `hardened` or `sha256`, cut on the FIRST \
                     comma — so a space after it is part of the phrase.",
                    e.detail(),
                    e.line(*i)
                ),
            }
        }
        E::TooLarge(n) => format!("{n} bytes exceeds the flash region"),
        E::SecondNow(i) => format!(
            "record {i}, as given (records count from 0) is a second now: record.\n      record {i}: a second \
             now: record; only one is allowed. Remove one."
        ),
        E::ParentNotNeeded(i) => format!(
            "record {i} (records count from 0; those of --parent stand last) is a parent \
             transaction, and no empty input of a payment here spends a pay-to-anchor output \
             of it. Give the transaction whose id that input names, or leave --parent out."
        ),
        E::PassphraseMismatch => "a sealed payload needs a passphrase, and none was given".into(),
        E::NotEnterableOnDevice(n) => format!(
            "the passphrase's word {n} (words count from 1) is not a BIP-39 word. The \
             device offers only a word keyboard, so a payload sealed with this could \
             never be opened on it. Use BIP-39 words (2 or more), or --no-passphrase."
        ),
        E::PassphraseTooLong(n) => format!(
            "the normalised passphrase is {n} bytes; the limit is {} (§12.5)",
            mnemonic_engrave::sysw::wire::PASSPHRASE_MAX
        ),
        E::PassphraseTooManyWords(n) => format!(
            "the passphrase has {n} words, and the device takes at most {}, so a payload \
             sealed with it could never be opened on it. Use {} words or fewer.",
            mnemonic_engrave::sysw::wire::WORDS_MAX,
            mnemonic_engrave::sysw::wire::WORDS_MAX
        ),
        E::EmptyPassphrase => "an empty passphrase would seal a payload the DEVICE can never \
                               open: it reads an empty passphrase as none supplied, and there \
                               is no keystroke for it. Use --no-passphrase for a plaintext \
                               payload, or supply a real one."
            .into(),
        E::Crypto => "internal error: sealing failed".into(),
        E::OpenFailed => "wrong passphrase, or this payload has been altered (the \
                          authentication tag cannot tell which)"
            .into(),
        E::NotUtf8 => "the records are not valid UTF-8".into(),
        E::NotCanonical(i, why) => canonical_sentence(*i, *why),
        E::MrSet(r) => mr_sentence(r.reason, &r.detail, &[]),
        E::Wire(w) => w
            .holder_text()
            .unwrap_or_else(|| format!("malformed container: {w:?}")),
        E::Iterations(n) => format!(
            "--iterations {n} is outside {}..={}",
            mnemonic_engrave::sysw::wire::MIN_ITERATIONS,
            mnemonic_engrave::sysw::wire::MAX_ITERATIONS
        ),
    }
}

#[cfg(test)]
mod tests {
    /// Exercise the caller on ordinary Unix files, where there is no
    /// warning to capture. Count successful metadata reads on this thread.
    #[cfg(unix)]
    #[test]
    fn write_out_checked_reads_back_private_modes_but_skips_wipe() {
        use super::{write_out_checked, PayloadKind, MODE_CHECKS};
        let dir = tempfile::tempdir().unwrap();
        for (name, kind, checks) in [
            ("regular", None, 1),
            ("payload", Some(PayloadKind::Bearer), 1),
            ("wipe", Some(PayloadKind::CarriesNoSecret), 0),
        ] {
            MODE_CHECKS.with(|n| n.set(0));
            let path = dir.path().join(name);
            write_out_checked(&path, "--out", b"test", kind).unwrap();
            assert_eq!(std::fs::read(path).unwrap(), b"test");
            assert_eq!(MODE_CHECKS.with(|n| n.get()), checks, "{name}");
        }
    }

    /// `write_private` asks for 0600. A FAT stick drops the mode and reports
    /// success, so the mode is read back; here a file with an open mode stands for
    /// one on such a stick.
    #[cfg(unix)]
    #[test]
    fn a_written_file_that_others_can_read_gets_one_line() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("p.bin");
        std::fs::write(&file, b"x").unwrap();
        let line = |mode: u32| {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
            super::open_mode_line(&file, "--out")
        };
        let said = "me: warning: file permissions not restricted on this filesystem; \
                    protect the --out file";
        for open in [0o755, 0o644, 0o640, 0o601, 0o620] {
            assert_eq!(line(open).as_deref(), Some(said), "{open:o}");
        }
        for private in [0o600, 0o700, 0o400] {
            assert_eq!(line(private), None, "{private:o}");
        }
        for other in ["/dev/null", "/dev/stdout", "/no/such/file"] {
            let path = std::path::Path::new(other);
            assert_eq!(super::open_mode_line(path, "--out"), None, "{other}");
        }
    }

    #[test]
    fn only_a_set_that_lacks_a_string_is_called_incomplete() {
        use mnemonic_engrave::sysw::mt::SetProblem as P;
        let txid = String::from("00");
        for (p, want) in [
            (
                P::Missing {
                    count: 2,
                    missing: vec![1],
                },
                "INCOMPLETE",
            ),
            (P::DoesNotReassemble, "FAULTY"),
            (P::NotATransaction, "FAULTY"),
            (
                P::WtxidDoesNotBind {
                    wtxid: txid.clone(),
                    csid: 1,
                },
                "FAULTY",
            ),
            (
                P::UnsignedInputs {
                    txid,
                    inputs: vec![0],
                },
                "NOT FULLY SIGNED",
            ),
        ] {
            assert_eq!(super::set_state(&p), want, "{p:?}");
        }
    }

    #[test]
    fn record_summary_recognises_uppercase_card_prefixes() {
        use mnemonic_engrave::sysw::record::Class;
        // Exercise display independently of the packer's spelling rules.
        for (prefix, label) in [("MK1", "mk1 string"), ("MD1", "md1 string")] {
            assert_eq!(super::record_summary(prefix, Class::MdMk), label);
        }
    }

    #[test]
    fn wire_holder_text_reaches_sysw_error() {
        use mnemonic_engrave::sysw::{wire::WireError, SyswError};
        for w in [WireError::UnknownVersion(99), WireError::ReservedBits] {
            let text = w.holder_text().unwrap();
            assert_eq!(super::sysw_error(&SyswError::Wire(w)), text);
        }
    }

    /// FIX_stdio_contract D7: the replace line names the path as one shell word, and
    /// names the flag where the word would be the placeholder.
    #[test]
    fn replaced_line_uses_shell_word() {
        use std::path::Path;
        let l = |p: &str| super::replaced_line(Path::new(p), "--out");
        assert_eq!(l("r.bin"), "me: replaced r.bin");
        assert_eq!(l("-r.bin"), "me: replaced ./-r.bin");
        assert_eq!(l("a b.bin"), "me: replaced 'a b.bin'");
        assert_eq!(l("r\tx.bin"), "me: replaced the --out file");
        assert_eq!(
            super::replaced_line(Path::new("r\tx.json"), "--manifest"),
            "me: replaced the --manifest file"
        );
    }

    /// FIX_stdio_contract D1, D2, D3: `--out -` is no `--out`, mapped in
    /// `apply_root_options` before `seal`'s requirement is judged.
    #[test]
    fn out_dash_maps_to_none_before_seal_check() {
        use super::{apply_root_options, Cli, EXIT_USAGE};
        use clap::Parser;
        let parse = |a: &[&str]| -> (Cli, Vec<String>) {
            let argv: Vec<String> = a.iter().map(|s| s.to_string()).collect();
            (Cli::try_parse_from(&argv).expect("parses"), argv)
        };
        // The bare converter: `--out -` becomes no `--out`.
        let (mut cli, argv) = parse(&["me", "--out", "-"]);
        assert_eq!(apply_root_options(&mut cli, &argv), Ok(()));
        assert!(cli.out.is_none());
        // With an encoding flag it is that encoding (no conflict).
        let (mut cli, argv) = parse(&["me", "--out", "-", "--hex"]);
        assert_eq!(apply_root_options(&mut cli, &argv), Ok(()));
        assert!(cli.out.is_none() && cli.hex);
        // `./-` is a path.
        let (mut cli, argv) = parse(&["me", "--out", "./-"]);
        assert_eq!(apply_root_options(&mut cli, &argv), Ok(()));
        assert!(cli.out.is_some());
        // `seal` refuses it with usage, in either position.
        let (mut cli, argv) = parse(&["me", "seal", "--out", "-"]);
        assert_eq!(apply_root_options(&mut cli, &argv), Err(EXIT_USAGE));
        let (mut cli, argv) = parse(&["me", "--out", "-", "seal"]);
        assert_eq!(apply_root_options(&mut cli, &argv), Err(EXIT_USAGE));
    }

    /// Review N4: a refusal path never exits 0, even if its producer hands
    /// over no class at all.
    #[test]
    fn an_empty_refusal_fails_closed() {
        use super::{bits_code, exit::Bits};
        assert_eq!(bits_code(Bits::OK), 101);
        assert_eq!(bits_code(Bits::NO | Bits::INVALID), 3);
        assert_eq!(bits_code(Bits::REFUSED), 8);
    }

    /// FIX_me_admission_canonical §2 item 3: exactly one leading U+FEFF goes.
    #[test]
    fn strip_leading_bom_removes_exactly_one() {
        let strip =
            |t: &str| -> String { strip_leading_bom(Zeroizing::new(t.to_string())).to_string() };
        assert_eq!(strip("abc"), "abc");
        assert_eq!(strip("\u{feff}abc"), "abc");
        assert_eq!(strip("\u{feff}\u{feff}abc"), "\u{feff}abc");
        assert_eq!(strip("a\u{feff}bc"), "a\u{feff}bc");
        assert_eq!(strip(" \u{feff}abc"), " \u{feff}abc");
        assert_eq!(strip(""), "");
    }

    /// `--path-stdin` (FIX_in_dash_stdin D5-D7): split at LF, drop a CR before
    /// the LF, drop empty lines, exactly one line must remain, byte for byte.
    #[test]
    fn path_stdin_name_from_bytes() {
        use std::path::PathBuf;
        let f = super::path_stdin_name_from_bytes;
        assert_eq!(f(b"a.bin\n").unwrap(), PathBuf::from("a.bin"));
        assert_eq!(f(b"./a.bin\n\n").unwrap(), PathBuf::from("./a.bin"));
        assert_eq!(f(b"a b.bin\r\n").unwrap(), PathBuf::from("a b.bin"));
        assert_eq!(f(b"a.bin").unwrap(), PathBuf::from("a.bin"));
        assert_eq!(f(b"\n\nx\n\n").unwrap(), PathBuf::from("x"));
        assert_eq!(
            f(b" lead and trail \n").unwrap(),
            PathBuf::from(" lead and trail ")
        );
        assert_eq!(f(b"-\n").unwrap(), PathBuf::from("-"));
        assert_eq!(
            f(b"\n\r\n").unwrap_err(),
            "--path-stdin read an empty file name."
        );
        assert_eq!(f(b"").unwrap_err(), "--path-stdin read an empty file name.");
        assert_eq!(
            f(b"a\nb\n").unwrap_err(),
            "--path-stdin reads one file name; stdin held 2 lines. Run one per name, for example: while IFS= read -r f; do printf '%s\\n' \"$f\" | me sysw show --path-stdin; done"
        );
        assert!(f(b"a\n\nb\nc\n")
            .unwrap_err()
            .contains("stdin held 3 lines"));
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let got = f(b"\xff\xfe.bin\n").unwrap();
            assert_eq!(got.as_os_str().as_bytes(), b"\xff\xfe.bin");
        }
        #[cfg(windows)]
        assert_eq!(
            f(b"\xff.bin\n").unwrap_err(),
            "--path-stdin read a file name that is not UTF-8."
        );
    }

    /// The wiping reader returns exactly what `read_to_string` would, across
    /// chunk and growth boundaries, and refuses non-UTF-8 the same way.
    #[test]
    fn read_to_zeroizing_matches_read_to_string() {
        for len in [0usize, 1, 4095, 4096, 4097, 8192, 8193, 70_000] {
            let text: String = (0..len).map(|i| (b'a' + (i % 26) as u8) as char).collect();
            let got = super::read_to_zeroizing(&mut text.as_bytes()).unwrap();
            assert_eq!(got.as_str(), text, "len {len}");
        }
        let multibyte = "é".repeat(5000);
        assert_eq!(
            super::read_to_zeroizing(&mut multibyte.as_bytes())
                .unwrap()
                .as_str(),
            multibyte
        );
        let bad: &[u8] = &[b'a', 0xff, b'b'];
        let e = super::read_to_zeroizing(&mut { bad }).unwrap_err();
        let mut s = String::new();
        let std_e = std::io::Read::read_to_string(&mut { bad }, &mut s).unwrap_err();
        assert_eq!(e.kind(), std_e.kind());
        assert_eq!(e.to_string(), std_e.to_string());
    }

    /// The BOM is drained in place: the returned text is the SAME allocation
    /// the read produced, so nothing is left behind in a buffer no wrapper
    /// owns.
    #[test]
    fn strip_leading_bom_keeps_the_allocation() {
        let raw = Zeroizing::new("\u{feff}phrase:abc".to_string());
        let before = raw.as_ptr();
        let out = strip_leading_bom(raw);
        assert_eq!(out.as_ptr(), before);
        assert_eq!(out.as_str(), "phrase:abc");
    }

    use super::strip_leading_bom;

    /// me53-bom-copy: the BOM is removed IN PLACE. A copy (`to_string`) leaves
    /// the original allocation behind, dropped unzeroized; the same allocation
    /// coming back proves nothing was copied.
    #[test]
    fn me53_bom_copy_strips_in_place_without_reallocating() {
        let raw = Zeroizing::new(String::from("\u{feff}secret words"));
        let before = raw.as_ptr();
        let out = strip_leading_bom(raw);
        assert_eq!(out.as_str(), "secret words");
        assert_eq!(out.as_ptr(), before, "the BOM strip copied the text");
    }

    /// sweep-engrave-preimage-copies-unzeroized: `preimage_of` hands back the
    /// preimage still inside its `Zeroizing` wrapper, never a bare array.
    #[test]
    fn preimage_copies_unzeroized_preimage_of_returns_zeroizing() {
        use mnemonic_engrave::sysw::record::Class;
        let got: Option<zeroize::Zeroizing<[u8; 32]>> = super::preimage_of(
            "phrase:7368613235362c636f727265637420686f727365206261747465727920737461706c65",
            Class::Phrase,
        );
        assert!(got.is_some());
    }

    /// s3-gen-clone: the container passphrase made from the generated one is
    /// itself `Zeroizing`.
    #[test]
    fn s3_gen_clone_container_passphrase_stays_zeroizing() {
        let generated = zeroize::Zeroizing::new(String::from("one two three"));
        let got: zeroize::Zeroizing<String> = super::container_passphrase(&generated);
        assert_eq!(&*got, "one two three");
    }
    use super::{is_plate_artifact, shell_word, write_block, PayloadKind, WriteBlock};
    use zeroize::Zeroizing;
    // `destination` and `Destination` are the library half's now, and only
    // this test module consults them directly.
    use mnemonic_engrave::io::{destination, Destination};

    // A1/F8: is_plate_artifact must match the tool's own plate names and the
    // `plate-.svg` edge (a plate-artifact form), but never over-match near-misses.
    #[test]
    fn is_plate_artifact_classifies_near_miss_set() {
        // Matches (a plate artifact this tool writes, or the accepted edge form).
        assert!(is_plate_artifact("plate-2.svg"));
        assert!(is_plate_artifact("plate-1.png"));
        assert!(is_plate_artifact("plate-.svg")); // edge: accept — it IS the form.
                                                  // Near-misses that must NOT match.
        assert!(!is_plate_artifact("notes.txt")); // no prefix, no ext.
        assert!(!is_plate_artifact("plate.txt")); // no `plate-`, wrong ext.
        assert!(!is_plate_artifact("plateau.svg")); // no `-` after `plate`.
    }

    // ── F-253: a bearer container must not be dumped at a terminal ───────────

    #[test]
    fn a_terminal_is_never_a_destination_for_the_container() {
        // --out wins over everything: `me` creates the file 0600 itself.
        assert_eq!(destination(true, true), Destination::File);
        assert_eq!(destination(true, false), Destination::File);
        // No --out, and stdout is a TTY: REFUSE. The bytes would land in
        // scrollback and in any logged session -- this finding was captured
        // through `script`, which is exactly such a session.
        assert_eq!(destination(false, true), Destination::Terminal);
        // No --out, stdout redirected or piped: write. This is the ruled
        // pipeline (`mt encode --qr | me sysw pack`) and must not regress.
        assert_eq!(destination(false, false), Destination::Stream);
    }

    /// **F-270 — the post-parse argv gate normalises for EVERY class, not just
    /// for its `tx:` prefix arm.**
    ///
    /// It built a normalised copy of each record and fed it ONLY to the prefix
    /// check; `classify` received the RAW token, and `classify` itself neither
    /// trims nor case-folds. So the near-miss protection the gate's own comment
    /// describes — refuse *"for the BEARER reason rather than three screens
    /// later for a formatting one"* — existed for one class of five. Measured
    /// before the fix: an uppercase `MS1…` was refused as *not a form this
    /// container can place* at **rc 4**, pointing the operator at
    /// `sysw::classify` rather than at purging their history.
    ///
    /// **Asserted HERE, as a unit test, and that is deliberate.** P0's
    /// pre-parser guard now refuses these shapes before `Cli::parse()`, so no
    /// end-to-end invocation can reach this arm with a near-miss any more — an
    /// integration test would be measuring the guard and calling it this. The
    /// gate is defence in depth; it has to be tested where it is. Verified by
    /// mutation: putting the RAW token back into `classify` turns this RED.
    #[test]
    fn the_post_parse_argv_gate_normalises_for_every_class() {
        const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

        for (what, rec) in [
            ("canonical", MS1.to_string()),
            ("UPPERCASE", MS1.to_uppercase()),
            ("leading space", format!("  {MS1}")),
            ("trailing space", format!("{MS1}  ")),
        ] {
            let (msg, code) = super::read_records(std::slice::from_ref(&rec), None, false, false)
                .expect_err(&format!("{what} must be refused"));
            assert_eq!(
                code,
                super::EXIT_REFUSED,
                "{what}: a POLICY refusal (3), not an invalid-input one (4) --                  the record is understood and this tool will never take it here"
            );
            assert!(
                msg.contains("SECRET key material"),
                "{what}: refused for the right reason, not a formatting one: {msg}"
            );
            assert!(
                !msg.contains(&rec.trim()[..24]),
                "{what}: the body must never be echoed back: {msg}"
            );
        }

        // The control: a record that is genuinely nothing is NOT refused here.
        // Without it, `Err` for every input would satisfy the loop above.
        assert!(
            super::read_records(&["text:6869".to_string()], None, false, false).is_ok(),
            "a legitimate text: record must pass this gate"
        );
    }

    /// The COMBINED decision, exhaustively — both gates live here so the early
    /// F-246 check and `emit`'s cannot drift apart, and drift is exactly what
    /// this table pins.
    #[test]
    fn write_block_decides_both_gates_once() {
        use PayloadKind::{Bearer, CarriesNoSecret};
        use WriteBlock as W;

        // --out: me creates the file 0600, so NEITHER gate applies -- not even
        // with a world-readable stdout behind it, which is the whole point of
        // recommending --out as the remedy.
        assert_eq!(write_block(true, Bearer, false, true, Some(0o644)), W::None);
        assert_eq!(
            write_block(true, Bearer, false, false, Some(0o644)),
            W::None
        );

        // A terminal is refused, and --allow-world-readable does NOT buy past
        // it: that flag is about a FILE's permissions.
        assert_eq!(
            write_block(false, Bearer, false, true, None),
            W::Terminal(Bearer)
        );
        assert_eq!(
            write_block(false, Bearer, true, true, None),
            W::Terminal(Bearer)
        );

        // ── F-259 — THE ROW THIS TEST USED TO BE MISSING ────────────────────
        //
        // The old version of this test asserted only the two rows above and
        // argued, correctly, that the FLAG must not buy past a terminal. It
        // never contemplated the second fact riding that same bool, so it read
        // as deliberate while locking the defect in: `wipe` passed
        // `WIPE_IMAGE_CARRIES_NO_SECRET: bool = true` in the flag's seat, this
        // arm discarded it, and a 65,536-byte zeros image was refused as
        // BEARER.
        //
        // A fill image is STILL refused at a terminal -- the refusal is about
        // the scrollback, not about exposure -- but the decision now carries
        // WHICH payload it refused, so the message can be derived from it.
        assert_eq!(
            write_block(false, CarriesNoSecret, false, true, None),
            W::Terminal(CarriesNoSecret),
            "the refusal stays; what changes is that the kind survives it"
        );

        // A stream with a group/other-readable mode is refused, and the mode is
        // carried so the message can quote what it measured.
        assert_eq!(
            write_block(false, Bearer, false, false, Some(0o644)),
            W::WorldReadable(0o644)
        );
        // ...unless the operator overrode it. Here the flag DOES apply.
        assert_eq!(
            write_block(false, Bearer, true, false, Some(0o644)),
            W::None
        );
        // ...or unless there is nothing to expose. This is the outcome `wipe`
        // used to buy by passing `true` in the flag's seat -- same answer, now
        // reached through the fact that actually justifies it, and reached
        // WITHOUT claiming the operator waived anything.
        assert_eq!(
            write_block(false, CarriesNoSecret, false, false, Some(0o644)),
            W::None
        );

        // The ruled pipeline: a pipe, no mode concern. Must never be blocked.
        assert_eq!(write_block(false, Bearer, false, false, None), W::None);
    }

    /// FIX_me_cli_arg_contract §7 STOP-2 (bh-me-I11): a path that cannot be
    /// printed as one shell word prints the placeholder, never a wrong command.
    #[test]
    fn shell_word_placeholder_for_unprintable_paths() {
        use std::path::Path;
        const PH: &str = "<the file you just wrote>";
        assert_eq!(shell_word(Path::new("a\nb.bin")), PH);
        assert_eq!(shell_word(Path::new("a\\\\b.bin")), PH);
        assert_eq!(shell_word(Path::new("a\x1b[0m.bin")), PH);
        assert_eq!(shell_word(Path::new("a\x7f.bin")), PH);
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let p = Path::new(std::ffi::OsStr::from_bytes(b"a\xff.bin"));
            assert_eq!(shell_word(p), PH);
        }
    }

    #[test]
    fn shell_word_quotes_and_prefixes() {
        use std::path::Path;
        assert_eq!(shell_word(Path::new("plain.bin")), "plain.bin");
        assert_eq!(
            shell_word(Path::new("/tmp/x,y:z@w+v-u_t.bin")),
            "/tmp/x,y:z@w+v-u_t.bin"
        );
        assert_eq!(shell_word(Path::new("my copy.bin")), "'my copy.bin'");
        assert_eq!(shell_word(Path::new("it's.bin")), "'it'\\''s.bin'");
        assert_eq!(shell_word(Path::new("-dash.bin")), "./-dash.bin");
        assert_eq!(shell_word(Path::new("-my copy")), "'./-my copy'");
        assert_eq!(shell_word(Path::new("a=b")), "'a=b'");
        assert_eq!(shell_word(Path::new("~x")), "'~x'");
        assert_eq!(shell_word(Path::new("")), "''");
    }
}

#[cfg(test)]
mod zero_free_declared_tests {
    #[test]
    fn zf_main_declares_the_global_allocator() {
        let _: &super::zero_free::ZeroFree<std::alloc::System> = &super::ALLOC;
        let attr = concat!(
            "#[global_",
            "allocator]\nstatic ALLOC: zero_free::ZeroFree<std::alloc::System>"
        );
        assert!(include_str!("main.rs").contains(attr));
    }
}

/// The binary's allocator row (architect T2 for me, architect-secmn-stops-me-gui-1206):
/// this test binary is built from this file, so a plain `Vec` goes through the
/// installed global allocator. The freed block is read back through
/// `/proc/self/mem` (a file read, not a Rust read of freed memory), with a live
/// guard block after it so it stays a heap chunk; bytes `[32, N)` are checked,
/// clear of glibc's free-list words. Linux glibc only, as in ms-cli.
#[cfg(all(test, target_os = "linux", target_env = "gnu"))]
mod zero_free_main_tests {
    use std::fs::File;
    use std::hint::black_box;
    use std::os::unix::fs::FileExt;

    const N: usize = 4096;
    const MARK: u8 = 0xA5;

    /// A block the binary frees holds none of its bytes past glibc's words.
    #[test]
    fn zf_main_installs_zero_free() {
        let mem = File::open("/proc/self/mem").unwrap();
        let block = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = block.as_ptr() as usize;
        drop(block);
        let mut buf = [0u8; N];
        mem.read_exact_at(&mut buf, addr as u64).unwrap();
        drop(guard);
        let left = buf[32..].iter().filter(|&&b| b == MARK).count();
        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
    }
}

#[test]
fn argv_position_does_not_blame_an_accepted_token() {
    let argv = ["me", "sysw", "show", "c.bin"].map(String::from);
    let kind = clap::error::ErrorKind::UnknownArgument;
    assert_eq!(argv_position(&argv, None, "c.bin", None, kind), None);
    let mut repeated = argv.to_vec();
    repeated.push("c.bin".into());
    assert_eq!(argv_position(&repeated, None, "c.bin", None, kind), Some(4));
}

#[test]
fn phrase_subject_excludes_omitted_output_path() {
    let argv = [
        "me",
        "sysw",
        "pack",
        "--out",
        "/scratch/wallet/x.bin",
        "abandon,",
        "ability,",
    ]
    .map(String::from);
    let (lo, hi, _) = argv_judged(&argv, |_| false, 4, 6);
    assert_eq!((lo, hi), (5, 6));
}

#[test]
fn phrase_subject_excludes_word_filename() {
    for name in ["bundle.bin", "abandon"] {
        let argv = ["me", "sysw", "pack", "--out", name, "abandon,", "ability,"].map(String::from);
        let (lo, hi, _) = argv_judged(&argv, |_| false, 4, 6);
        assert_eq!((lo, hi), (5, 6));
    }
}
