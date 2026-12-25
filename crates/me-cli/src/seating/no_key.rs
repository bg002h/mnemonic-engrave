//! md's warning for a card that can be spent without a key: what opens that path. md
//! mints such a policy with `--experimental` only, and the card does not say so.
//!
//! Two things are not md's: `me` says when it could not check a path, and it gives the
//! wait that the chain enforces for an `older()` number.

use md_codec::Descriptor;
use miniscript::descriptor::ShInner;
use miniscript::miniscript::decode::Terminal;
use miniscript::policy::{semantic::Policy, Liftable};
use miniscript::{DescriptorPublicKey, Miniscript, ScriptContext, Threshold};
use std::sync::Arc;

type Pol = Policy<DescriptorPublicKey>;

const LOCK: &str =
    " A path there needs no secret at all: once its timelock condition is met, anyone \
    who has this policy and its public keys can spend it.";
const HASH: &str = " Whoever learns a preimage named there can spend that path without a key once \
    any timelock beside it is met. If such a preimage is engraved, THE PLATE IS BEARER ACCESS.";
const TAIL: &str =
    " It was minted with --experimental; the card carries no record of that, so this \
    is derived from the policy itself.";
const UNCHECKED: &str =
    "warning: me could not check whether every way to spend needs a signature. \
    Check each spend path before you fund this wallet.";

fn is_hash(p: &Pol) -> bool {
    use Policy::{Hash160, Hash256, Ripemd160, Sha256};
    matches!(p, Sha256(_) | Hash256(_) | Ripemd160(_) | Hash160(_))
}

/// `p` with each key, and with `hashes` each hash, as something nobody has.
fn without(p: &Pol, hashes: bool) -> Pol {
    match p {
        Policy::Key(_) => Policy::Unsatisfiable,
        hash if hashes && is_hash(hash) => Policy::Unsatisfiable,
        Policy::Thresh(t) => {
            let parts = t.iter().map(|c| Arc::new(without(c, hashes))).collect();
            Policy::Thresh(Threshold::new(t.k(), parts).expect("same k, same n"))
        }
        other => other.clone(),
    }
}

/// The leaves of `p` in the order they are written, each once.
fn leaves<'a>(p: &'a Pol, out: &mut Vec<&'a Pol>) {
    match p {
        Policy::Thresh(t) => t.iter().for_each(|c| leaves(c, out)),
        leaf if !out.contains(&leaf) => out.push(leaf),
        _ => {}
    }
}

fn about_lock(p: &Pol) -> String {
    match p {
        Policy::After(a) => match a.to_consensus_u32() {
            n if n < 500_000_000 => format!(
                " after({n}) is block height {n}, not {n} blocks from now; md cannot see the \
                 chain, so if the chain is already past height {n}, that path is open today."
            ),
            n => format!(
                " after({n}) is Unix time {n}; once the chain's median time passes it, that path \
                 is open."
            ),
        },
        // BIP 68: the low 16 bits are the wait, bit 22 its unit; no other bit counts.
        Policy::Older(o) => {
            let n = o.to_consensus_u32();
            let wait = match (n & 0xffff, n & (1 << 22) != 0) {
                (0, _) => "no wait: this lock is open now.".to_string(),
                (w, false) => format!("{w} blocks after each coin confirms."),
                (w, true) => format!("{} seconds after each coin confirms.", w * 512),
            };
            let more = if n & !(0xffff | (1 << 22)) != 0 {
                format!(" The chain reads only part of that number (BIP 68): {n} is not the wait.")
            } else {
                String::new()
            };
            format!(" older({n}) is {wait}{more}")
        }
        _ => String::new(),
    }
}

/// The ways to spend `ms` without a key go to `open`. False: one cannot be checked.
/// miniscript gives no policy for a script with height and time locks in one path, so
/// then each branch is looked at alone.
fn check<C: ScriptContext>(ms: &Miniscript<DescriptorPublicKey, C>, open: &mut Vec<Pol>) -> bool {
    if ms.requires_sig() {
        return true;
    }
    if let Ok(policy) = ms.lift() {
        open.push(policy);
        return true;
    }
    match &ms.node {
        Terminal::Alt(x)
        | Terminal::Swap(x)
        | Terminal::Check(x)
        | Terminal::DupIf(x)
        | Terminal::Verify(x)
        | Terminal::NonZero(x)
        | Terminal::ZeroNotEqual(x) => check(x, open),
        // Both are looked at, also after one that cannot be checked.
        Terminal::OrB(a, b) | Terminal::OrC(a, b) | Terminal::OrD(a, b) | Terminal::OrI(a, b) => {
            check(a, open) & check(b, open)
        }
        Terminal::AndOr(a, b, c) => check(c, open) & (a.requires_sig() || b.requires_sig()),
        _ => false,
    }
}

/// The warnings for a wallet with all its keys, where a path needs none or cannot be
/// checked.
pub fn warnings(wallet: &Descriptor) -> Vec<String> {
    use miniscript::Descriptor::{Bare, Sh, Tr, Wsh};
    let network = bitcoin::Network::Bitcoin;
    let Ok(descriptor) =
        md_codec::to_miniscript::to_miniscript_descriptor_multipath_with_network(wallet, network)
    else {
        return vec![UNCHECKED.to_string()];
    };
    let mut open = Vec::new();
    let checked = match (descriptor.lift(), &descriptor) {
        (Ok(policy), _) => {
            open.push(policy);
            true
        }
        (_, Wsh(wsh)) => check(wsh.as_inner(), &mut open),
        (_, Tr(tr)) => {
            let leaves = tr.leaves();
            leaves.fold(true, |ok, leaf| check(leaf.miniscript(), &mut open) & ok)
        }
        (_, Sh(sh)) => match sh.as_inner() {
            ShInner::Wsh(wsh) => check(wsh.as_inner(), &mut open),
            ShInner::Ms(ms) => check(ms, &mut open),
            ShInner::Wpkh(_) => true,
        },
        (_, Bare(bare)) => check(bare.as_inner(), &mut open),
        _ => false,
    };
    let policy = match open.len() {
        1 => open.remove(0),
        0 => Policy::Unsatisfiable,
        _ => {
            let ways = open.into_iter().map(Arc::new).collect();
            Policy::Thresh(Threshold::new(1, ways).expect("one of some"))
        }
    };
    let mut out: Vec<String> = named(&policy).into_iter().collect();
    if !checked {
        out.push(UNCHECKED.to_string());
    }
    out
}

/// What opens `policy` without a key, in a warning; none where every way needs one.
fn named(policy: &Pol) -> Option<String> {
    let open = without(policy, false).normalized();
    if open.is_unsatisfiable() {
        return None;
    }
    if open.is_trivial() {
        return Some(format!(
            "warning: this card can be spent with NO key, NO secret and NO timelock: anyone who \
             has this policy and its public keys can spend it now.{TAIL}"
        ));
    }
    let mut parts = Vec::new();
    leaves(&open, &mut parts);
    let mut text = format!("warning: this card can be spent with NO key when: {open}.");
    if !without(policy, true).normalized().is_unsatisfiable() {
        text.push_str(LOCK);
    }
    if parts.iter().any(|p| is_hash(p)) {
        text.push_str(HASH);
    }
    text.extend(parts.into_iter().map(about_lock));
    text.push_str(TAIL);
    Some(text)
}
