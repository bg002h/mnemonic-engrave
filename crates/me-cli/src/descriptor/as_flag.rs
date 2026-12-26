//! **§5.1 — `--as` is required, and the invocation it appears in is
//! SINGLE-DOCUMENT.**
//!
//! `--in`'s shipped contract is newline-separated records, which can never
//! carry a multi-line BlueWallet file or pretty-printed JSON. So `--as` changes
//! the input contract of the invocation it appears in: exactly one descriptor,
//! read WHOLE.
//!
//! The order every `--as` invocation follows is §5.4's, and it is the order the
//! operator reads:
//!
//! 1. the host-side parse — nothing ships bytes the host has not understood;
//! 2. §5.4's identification block, in its tier;
//! 3. §5.3(b)'s label warning, where it applies;
//! 4. the FOLLOWER — a §4.7 admission refusal, a §5.3 refusal, or the pack.
//!
//! **The admission refusal PRECEDES the pack, in every build.** A wallet no
//! path admits has a PERMANENT status and possibly a funds-urgent one:
//! `sortedmulti(0,…)` must hear "treat those funds as at risk now", and
//! conjunct 1's `multi` refusal is never dressed as a wait. §5.1's window
//! refusal, which used to be the fourth follower, retired with S2 — no build
//! state refuses `--as descriptor` any more.

use super::admit::{self, Path};
use super::cascade;
use super::gate;
use super::identify::{self, Form};
use super::md1;
use super::refusal::{self, Refusal, Row};

/// What the invocation does after the block has printed.
pub enum Decision {
    /// The records to pack, one string each. `--as md1` yields the md1 text
    /// cards (`Class::MdMk`); `--as descriptor` yields exactly one canonical
    /// descriptor string (`Class::Descriptor`, §5.2).
    Pack(Vec<String>),
    /// One or more §6 rows, each classed by `Row::class` (8 or 2; several are OR-ed). More than one is §6's
    /// both-rows-fire case: a descriptor mixing an (a)-shaped and an
    /// (a″)-shaped key matches both §5.3 rows, both are true, and both name the
    /// same remedy.
    Refused(Vec<Refusal>),
}

/// Everything one `--as` invocation prints and decides.
pub struct Run {
    /// stderr lines, in order, before the decision is acted on. The caller
    /// prefixes each with `me: `.
    pub notes: Vec<String>,
    pub decision: Decision,
    /// The keys whose written origin's coin type disagrees with their version,
    /// for a run that packs. The caller refuses or accepts them.
    pub coin_type: Vec<crate::coin_type::Finding>,
}

/// §5.1's single-document contract, as a usage check over the invocation shape.
///
/// This is the `--as`-PRESENT half of §5.1 that P1 could not implement, having
/// no flag to hang it on.
pub fn single_document_error(argv_records: usize, has_in: bool) -> Option<&'static str> {
    if argv_records > 1 || (argv_records >= 1 && has_in) {
        return Some("--as packs exactly one descriptor per invocation.");
    }
    None
}

/// Run one `--as` invocation over the whole document.
pub fn run(form: Form, document: &str) -> Run {
    let doc = cascade::normalise(document);
    let d = match cascade::cascade(&doc) {
        Ok(d) => d,
        // The cascade failed. `--as` declared the input single-document, so
        // §5.1's shape gate has nothing left to decide and §6's five-step cause
        // selection reports over the whole input directly.
        Err(errs) => {
            return Run {
                notes: Vec::new(),
                decision: Decision::Refused(vec![gate::select_cause(&doc, &errs)]),
                coin_type: Vec::new(),
            }
        }
    };

    let mut notes = vec![identify::block(&d, Some(form))];
    let decision = match form {
        Form::Md1 => md1_follower(&d),
        Form::Descriptor => descriptor_follower(&d),
    };

    // §5.3(b)'s label warning follows the block — and fires EXACTLY on the
    // paths that pack (controller ruling, IMPL-S1S3-adversarial-review M3).
    //
    // Its own text is a statement about what was just packed: *"is not carried
    // by any record format and will not appear on the device. Nothing else is
    // lost."* On a refusal nothing was carried anywhere, so the sentence
    // describes an event that did not happen — and "nothing else is lost" is
    // actively wrong next to a refusal, where the whole wallet was lost. The
    // implementation previously printed it on the `--as descriptor` window
    // refusal too, and never on the `--as`-omitted choice block: three paths,
    // three different answers. One rule now: it follows a PACK.
    if matches!(decision, Decision::Pack(_)) {
        // md1 states each key's path: name every one the input did not give.
        // The descriptor record carries no origin for such a key.
        if form == Form::Md1 {
            notes.extend(
                d.keys
                    .iter()
                    .enumerate()
                    .filter_map(|(i, k)| refusal::filled_path_warning(i, k, d.promoted)),
            );
        }
        let dropped: Vec<String> = match form {
            Form::Md1 => Vec::new(),
            Form::Descriptor => (d.keys.iter().enumerate())
                .filter_map(|(i, k)| refusal::dropped_origin_warning(i, k))
                .collect(),
        };
        let one_chain = refusal::one_chain_warning(&d);
        let path_dropped = !dropped.is_empty() || one_chain.is_some();
        notes.extend(dropped);
        notes.extend(one_chain);
        notes.extend(refusal::added_path_note(&d, form));
        if let (Form::Descriptor, Decision::Pack(records)) = (form, &decision) {
            let test = md1::network(&d) != bitcoin::Network::Bitcoin;
            let md1_carries = || matches!(md1_follower(&d), Decision::Pack(_));
            notes.extend(
                records
                    .iter()
                    .filter_map(|r| refusal::plate_size_warning(r.len(), test, md1_carries())),
            );
        }
        if let Some(label) = d.title.as_deref().filter(|l| !l.is_empty()) {
            notes.push(identify::label_warning(label, path_dropped));
        }
    }
    let coin_type = match decision {
        Decision::Pack(_) => crate::coin_type::of_descriptor(&d),
        Decision::Refused(_) => Vec::new(),
    };
    Run {
        notes,
        decision,
        coin_type,
    }
}

fn md1_follower(d: &cascade::Parsed) -> Decision {
    if let Err(r) = admit::admit(d, Path::Md1) {
        return Decision::Refused(vec![r]);
    }
    let rs = admit::md1_refusals(
        d,
        &gate::remedy_fixed_index(d),
        &gate::remedy_no_wildcard(d),
    );
    if !rs.is_empty() {
        return Decision::Refused(rs);
    }
    match md1::build(d).and_then(|b| md1::strings(&b)) {
        Ok(s) => Decision::Pack(s),
        // Unreachable from an admitted, representable descriptor: every conjunct
        // the codec enforces has already run host-side, conjunct 8 included.
        // Reported as the closed-set row rather than panicking, because a panic
        // on an operator path is never the right answer to a surprise.
        Err(e) => Decision::Refused(vec![Refusal::new(Row::UseSiteOutOfSet, {
            let m = e.to_string();
            let dot = if m.ends_with('.') { "" } else { "." };
            format!("this wallet could not be encoded as md1 text cards: {m}{dot}")
        })]),
    }
}

fn descriptor_follower(d: &cascade::Parsed) -> Decision {
    // §4.7 FIRST, in every build — conjunct 1's `multi` refusal included, which
    // is PERMANENT and must never be dressed as a wait.
    if let Err(r) = admit::admit(d, Path::Descriptor) {
        return Decision::Refused(vec![r]);
    }
    // §5.2's record, and it is ONE record: the CANONICAL re-encode of the parse
    // — the same string §5.4's identification block printed two lines above, so
    // what the operator read is what gets packed. `sysw::classify` places it as
    // `Class::Descriptor` by the same predicate `admit` just applied.
    Decision::Pack(vec![d.encode()])
}
