//! **Per-key receive-address derivation, for §5.4's `address 0:` and
//! `address 1:` lines.**
//!
//! [`super::md1::derivation_twin`] derives through `md_codec`, which takes ONE
//! `(chain, index)` pair for the whole descriptor. That is exact for every
//! wallet whose keys want the same receive index — which is every wallet the
//! vector corpus carries — and it is the path the adversarial review measured
//! clean against the device over 71 inputs × 3 flag states.
//!
//! It cannot express a wallet whose keys want DIFFERENT indices, because md1's
//! use-site path always ends in exactly one wildcard level and that level takes
//! the single global index. `wsh(sortedmulti(2, K1/<2;3>, K2/<0;1>/*))` wants
//! `K1/2` and `K2/0/0`: no `(chain, index)` produces both. The twin returned
//! `None` there and the block printed a sentence claiming the address did not
//! exist — it does, and the device derives it
//! (`bc1qv70wqy0t9vp4ftlku3yz845x53yqkgm5xlus47m3zq8xzzy503hscqluvy`,
//! IMPL-S1S3-adversarial-review I1, reconfirmed here through the fork's own
//! `address.Receive`).
//!
//! This module derives **each key at its own receive path**, which is what the
//! device does and what removes the limitation rather than describing it.
//!
//! | use-site | this key's receive-address-0 path |
//! | --- | --- |
//! | absent | `/0/0` — §5.3(a′)'s materialised `<0;1>/*`, receive, index 0 |
//! | `/*` | `/0` |
//! | `/i/*` | `/i/0` |
//! | `<i;i+1>` | `/i` |
//! | `<i;i+1>/*` | `/i/0` |
//!
//! Address 1 puts 1 in the place of the wildcard's 0. A key with no wildcard
//! stays where it is, so a wallet in which no key has one has one address.
//!
//! # Why a second derivation is safe here
//!
//! Two implementations of one answer is the F-212 divergence class this cycle
//! exists to guard against, so this one is **held to the first**:
//! `the_two_derivations_agree_wherever_both_can_derive` runs both over every
//! vector row and every constructed mixture and requires equality. `md_codec`
//! stays the authority for what is PACKED — nothing here ever reaches a card.

use bitcoin::bip32::{ChainCode, ChildNumber, Fingerprint, Xpub};
use bitcoin::opcodes::all::OP_CHECKMULTISIG;
use bitcoin::script::Builder;
use bitcoin::secp256k1::{PublicKey, Secp256k1};
use bitcoin::{Address, NetworkKind, ScriptBuf};
use md_codec::same_key::{KeyAtSteps, Step};

use super::cascade::{Derivation, Key, Multi, Parsed, Script};

/// The derivation `derive` applies to a key that carries none of its own:
/// BIP-388's `<0;1>/*`. Stated ONCE, so that everything asking "is this the
/// same key" applies the same default.
const DEFAULT_CHILDREN: [Derivation; 2] = [
    Derivation::Range { start: 0, end: 1 },
    Derivation::Wildcard { hardened: false },
];

/// The path below this key as every address is derived from it: its own, or
/// the default.
pub(crate) fn effective_children(k: &Key) -> &[Derivation] {
    if k.children.is_empty() {
        &DEFAULT_CHILDREN
    } else {
        &k.children
    }
}

/// A key at the steps its addresses use, for the one rule on two keys that meet.
fn at_steps(k: &Key) -> KeyAtSteps {
    let steps = effective_children(k);
    let chain = |change: bool| {
        let step = |d: &Derivation| match *d {
            Derivation::Child { index, hardened } => Step::Child {
                number: index,
                hardened,
            },
            Derivation::Range { start, end } => Step::Child {
                number: if change { end } else { start },
                hardened: false,
            },
            Derivation::Wildcard { hardened } => Step::Wildcard { hardened },
        };
        steps.iter().map(step).collect()
    };
    let ranged = |d: &Derivation| matches!(d, Derivation::Range { .. });
    let chains = if steps.iter().any(ranged) {
        vec![chain(false), chain(true)]
    } else {
        vec![chain(false)]
    };
    let mut payload = [0; 65];
    payload[..32].copy_from_slice(&k.chain_code);
    payload[32..].copy_from_slice(&k.key_data);
    KeyAtSteps::new(payload, chains)
}

/// Whether two key expressions put the SAME public key at one address index of one
/// chain: `md_codec::same_key`, the rule of the md1 cards and of the device.
///
/// THE QUESTION CONJUNCT 8(b) ASKS, answered here rather than in `admit`, because a
/// key without steps stands for the default of this module (F-530 review C-2).
/// EITHER CHAIN counts: change addresses hold funds too.
pub(crate) fn derives_same_key(a: &Key, b: &Key) -> bool {
    at_steps(a).same_key_as(&at_steps(b))
}

/// One key's path to ITS receive address 0, or `None` for a use-site outside
/// §4.7 conjunct 7's closed set (unreachable after admission).
///
/// `pub(crate)` so that conjunct 8(b) compares use sites by their MEANING
/// rather than by the spelling of `children`. That check read
/// `a.children == b.children`, and an absent path is the device's `<0;1>/*` --
/// stated four lines below, in this function, in the same crate -- so
/// `wsh(sortedmulti(2,A,A/<0;1>/*,B))` was admitted as two distinct keys while
/// deriving one key twice. Sharing THIS function rather than restating the
/// normalisation is the point: a second copy is what drifted (F-530 review C-2).
pub(crate) fn receive_path(k: &Key) -> Option<Vec<u32>> {
    use Derivation::*;
    let plain = Wildcard { hardened: false };
    Some(match k.children.as_slice() {
        // §5.3(a′): an absent path IS the device's `<0;1>/*`, made explicit.
        [] => vec![0, 0],
        [w] if *w == plain => vec![0],
        [Range { start, .. }, w] if *w == plain => vec![*start, 0],
        [Child {
            index,
            hardened: false,
        }, w]
            if *w == plain =>
        {
            vec![*index, 0]
        }
        // A multipath group with NO trailing wildcard is ONE address per chain,
        // so receive address 0 is the receive alternative itself.
        [Range { start, .. }] => vec![*start],
        _ => return None,
    })
}

/// Whether the key's use-site ends in a wildcard, so that it has a next index.
fn has_wildcard(k: &Key) -> bool {
    matches!(
        effective_children(k).last(),
        Some(Derivation::Wildcard { .. })
    )
}

/// The receive addresses that prove `d`: 0 and 1, or 0 alone for a wallet with
/// no wildcard, which has only one. `None` when any of them cannot be derived:
/// a wallet with two is never shown with one.
pub(crate) fn proof_addresses(d: &Parsed) -> Option<Vec<String>> {
    (0..proof_count(d)).map(|i| address(d, i)).collect()
}

/// How many addresses [`proof_addresses`] gives.
pub(crate) fn proof_count(d: &Parsed) -> u32 {
    if d.keys.iter().any(has_wildcard) {
        2
    } else {
        1
    }
}

/// Receive address 0 for `d`: [`address`] at index 0.
pub fn address_0(d: &Parsed) -> Option<String> {
    address(d, 0)
}

/// Receive address `index` for `d`, derived key by key. `None` when the
/// descriptor carries a use-site conjunct 7 refuses, or a key that will not
/// derive.
pub fn address(d: &Parsed, index: u32) -> Option<String> {
    let secp = Secp256k1::verification_only();
    let net = match d.keys.first()?.network {
        super::cascade::Network::Testnet => NetworkKind::Test,
        super::cascade::Network::Mainnet => NetworkKind::Main,
    };

    let mut pubkeys: Vec<PublicKey> = Vec::with_capacity(d.keys.len());
    for k in &d.keys {
        let mut path = receive_path(k)?;
        if has_wildcard(k) {
            *path.last_mut()? = index;
        }
        let path: Vec<ChildNumber> = path
            .into_iter()
            // Hardened public derivation is impossible (BIP-32) and conjunct 7
            // refuses it upstream; `Normal` is the only shape that reaches here.
            .map(|i| ChildNumber::Normal { index: i })
            .collect();
        let xpub = Xpub {
            network: net,
            // The four metadata fields take no part in CKDpub — only the chain
            // code and the public key do — so they carry placeholders rather
            // than a rebuilt depth that would imply a claim.
            depth: 0,
            parent_fingerprint: Fingerprint::default(),
            child_number: ChildNumber::Normal { index: 0 },
            public_key: PublicKey::from_slice(&k.key_data).ok()?,
            chain_code: ChainCode::from(k.chain_code),
        };
        pubkeys.push(xpub.derive_pub(&secp, &path).ok()?.public_key);
    }

    let hrp = match net {
        NetworkKind::Main => bitcoin::Network::Bitcoin,
        NetworkKind::Test => bitcoin::Network::Testnet,
    };
    let addr = match (d.script, d.multi) {
        (Script::P2PKH, None) => Address::p2pkh(bitcoin::PublicKey::new(pubkeys[0]), net),
        (Script::P2WPKH, None) => Address::p2wpkh(&bitcoin::CompressedPublicKey(pubkeys[0]), hrp),
        (Script::P2SH_P2WPKH, None) => {
            Address::p2shwpkh(&bitcoin::CompressedPublicKey(pubkeys[0]), net)
        }
        (Script::P2TR, None) => {
            let (xonly, _) = pubkeys[0].x_only_public_key();
            Address::p2tr(&secp, xonly, None, hrp)
        }
        (Script::P2WSH, Some(m)) => Address::p2wsh(&multisig(d, &pubkeys, m)?, hrp),
        (Script::P2SH_P2WSH, Some(m)) => {
            Address::p2sh(&multisig(d, &pubkeys, m)?.to_p2wsh(), net).ok()?
        }
        (Script::P2SH, Some(m)) => Address::p2sh(&multisig(d, &pubkeys, m)?, net).ok()?,
        // Every remaining pair is refused by conjunct 1 before this runs.
        _ => return None,
    };
    Some(addr.to_string())
}

/// The bare multisig redeemScript: `OP_k <pk>… OP_n OP_CHECKMULTISIG`.
///
/// **`sortedmulti` sorts the DERIVED keys**, lexicographically over their
/// 33-byte compressed serialisations, at the use site — BIP-67's rule, and the
/// reason `multi` and `sortedmulti` are not synonyms. `multi` keeps the
/// operator's order.
fn multisig(d: &Parsed, pubkeys: &[PublicKey], m: Multi) -> Option<ScriptBuf> {
    let mut ser: Vec<[u8; 33]> = pubkeys.iter().map(|p| p.serialize()).collect();
    if m == Multi::Sorted {
        ser.sort_unstable();
    }
    let k = i64::from(u32::try_from(d.threshold).ok()?);
    let mut b = Builder::new().push_int(k);
    for p in &ser {
        b = b.push_slice(p);
    }
    Some(
        b.push_int(ser.len() as i64)
            .push_opcode(OP_CHECKMULTISIG)
            .into_script(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 160 random descriptors that Bitcoin Core judged, the file of the device's
    /// own test (seedhammer `gui/testdata/same_key_core.tsv`). SAME_KEY_CORE names
    /// another file of rows.
    #[test]
    fn the_rule_and_bitcoin_core_agree_on_every_descriptor() {
        let own = include_str!("../../tests/vectors/same_key_core.tsv").to_string();
        let other = std::env::var_os("SAME_KEY_CORE");
        let rows = other.as_ref().map(|p| std::fs::read_to_string(p).unwrap());
        let rows = rows.unwrap_or(own);
        let mut seen = [0, 0];
        for row in rows.lines().filter(|r| r.starts_with("descriptor\t")) {
            let fields: Vec<&str> = row.split('\t').collect();
            let text = format!("wsh(sortedmulti(2,{}))", fields[3..].join(","));
            let d = super::super::cascade::cascade(&text).expect(row);
            assert_eq!(d.keys.len(), fields.len() - 3, "{row}");
            let pair = (0..d.keys.len())
                .flat_map(|a| (a + 1..d.keys.len()).map(move |b| (a, b)))
                .find(|(a, b)| derives_same_key(&d.keys[*a], &d.keys[*b]))
                .map_or("-".to_string(), |(a, b)| format!("{a},{b}"));
            assert_eq!(pair, fields[1], "{row}");
            seen[usize::from(pair != "-")] += 1;
        }
        println!("without and with a pair: {seen:?}");
        assert!(other.is_some() || seen == [62, 98]);
    }
}
