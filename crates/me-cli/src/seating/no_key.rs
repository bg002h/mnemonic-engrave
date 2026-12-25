//! md's warning for a card that can be spent without a key: what opens that path. md
//! mints such a policy with `--experimental` only, and the card does not say so.

use md_codec::Descriptor;
use miniscript::policy::{semantic::Policy, Liftable};
use miniscript::{DescriptorPublicKey, Threshold};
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
        Policy::Older(o) => match o.to_consensus_u32() {
            n if n & (1 << 22) == 0 => {
                format!(" older({n}) is {n} blocks after each coin confirms.")
            }
            n => format!(
                " older({n}) is {} seconds after each coin confirms.",
                (n & 0xffff) * 512
            ),
        },
        _ => String::new(),
    }
}

/// The warning for a wallet with all its keys, where a path needs none.
pub fn warning(wallet: &Descriptor) -> Option<String> {
    let network = bitcoin::Network::Bitcoin;
    let descriptor =
        md_codec::to_miniscript::to_miniscript_descriptor_multipath_with_network(wallet, network);
    let policy = descriptor.ok()?.lift().ok()?;
    let open = without(&policy, false).normalized();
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
    if !without(&policy, true).normalized().is_unsatisfiable() {
        text.push_str(LOCK);
    }
    if parts.iter().any(|p| is_hash(p)) {
        text.push_str(HASH);
    }
    text.extend(parts.into_iter().map(about_lock));
    text.push_str(TAIL);
    Some(text)
}
