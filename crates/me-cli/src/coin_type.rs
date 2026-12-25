//! SPEC_network_rule_rest_v0_1 §1 to §3: the coin type of a written origin
//! path (0h or 1h) against the version of the key beside it.
//!
//! A mismatch is SOFT: `me sysw pack` and `me bundle` refuse it unless the
//! operator gives `--accept-coin-type-mismatch`, and then say so for each key.
//! This module finds the mismatches and words them; it changes no byte.

use crate::descriptor::cascade::{self, Network, HARDENED};
use crate::manifest::{Manifest, PlateKind};
use crate::sysw::composer_records::{self, ComposerRecord};

/// The flag that accepts a mismatch.
pub const FLAG: &str = "--accept-coin-type-mismatch";

/// The first steps whose second step is a coin type (SPEC §1).
const PURPOSES: [u32; 8] = [44, 48, 49, 84, 86, 87, 352, 270028];

/// `Some(true)` for a test-network path (coin type 1h), `Some(false)` for a
/// mainnet one (0h), `None` for a path with no coin type.
pub(crate) fn coin_type_is_test(path: &[u32]) -> Option<bool> {
    let [purpose, coin, ..] = path else {
        return None;
    };
    if !PURPOSES.iter().any(|p| *purpose == p | HARDENED) {
        return None;
    }
    match *coin {
        c if c == HARDENED => Some(false),
        c if c == HARDENED | 1 => Some(true),
        _ => None,
    }
}

/// Where a mismatch stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Source {
    /// A descriptor key.
    Key(&'static str),
    /// A `key:` record.
    Record,
    /// The own path of an mk1 card record of `me sysw pack`.
    Card,
    /// An mk1 card's own path in `me bundle`, where both cards are made again.
    BundleCard,
    /// The same, where an [`Source::Md1Slot`] finding names this card's
    /// fingerprint: that line carries the remedy.
    ConflictingBundleCard,
    /// An md1 slot against the mk1 cards of its fingerprint, none of which has
    /// the slot's path (SPEC Amendment 1, A1).
    Md1Slot {
        /// The path of the first such card.
        card_path: Vec<u32>,
    },
}

/// One key whose path's coin type disagrees with its version. The key is of
/// the class the path is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    who: String,
    path: Vec<u32>,
    path_test: bool,
    /// The key's fingerprint, where it is known.
    fingerprint: Option<String>,
    source: Source,
}

/// Zero is how a key with no fingerprint is written.
fn known(fingerprint: String) -> Option<String> {
    (fingerprint != "00000000").then_some(fingerprint)
}

impl Finding {
    fn check(
        who: String,
        path: &[u32],
        key_test: bool,
        fingerprint: Option<String>,
        source: Source,
    ) -> Option<Self> {
        let path_test = coin_type_is_test(path)?;
        (path_test != key_test).then(|| Finding {
            who,
            path: path.to_vec(),
            path_test,
            fingerprint: fingerprint.and_then(known),
            source,
        })
    }

    fn path(&self) -> String {
        written(&self.path)
    }

    /// The fingerprint after `the mk1 card`; nothing where it is not known.
    fn spaced_fingerprint(&self) -> String {
        self.fingerprint
            .as_ref()
            .map_or_else(String::new, |fp| format!(" {fp}"))
    }

    /// The refusal, without the tool's prefix (S-KEY, and A1's for two paths).
    pub fn refusal(&self) -> String {
        let path = self.path();
        let (path_class, c) = class(self.path_test);
        let (key_class, c2) = class(!self.path_test);
        let pfx = match &self.source {
            Source::Key(spelling) => *spelling,
            _ if self.path_test => "xpub",
            _ => "tpub",
        };
        let net = net(!self.path_test);
        let who = &self.who;
        match &self.source {
            Source::ConflictingBundleCard => format!(
                "network mismatch (coin type): {who}'s path {path} is a {path_class} path (coin type {c}h), but {who} is a {key_class} key ({pfx}). Nothing was written. The md1 card has another path for this key: the line for it below says what to do."
            ),
            Source::Md1Slot { card_path } => format!(
                "network mismatch (coin type): the md1 card's path {path} for {who} is a \
                 {path_class} path (coin type {c}h), but the mk1 card{fp} for it is a {key_class} \
                 key ({pfx}) at {}. Nothing was written. The two cards name different paths, so \
                 they do not restore a wallet together. Check the key and path in the wallet software or, for a new wallet, on the signer. If the md1 card is wrong, make it again, and then every mk1 card for the new md1. If the mk1 card is wrong, make it again with that key and path. {FLAG} writes the output all the same, but the cards still do not restore a wallet together.",
                written(card_path),
                fp = self.spaced_fingerprint(),
            ),
            // S-KEY (SPEC Amendment 3, C1; Amendment 5, D2; Amendment 6, E4).
            source => {
                let key = match &self.fingerprint {
                    Some(fp) => format!("the key with fingerprint {fp}"),
                    None => "this key".to_string(),
                };
                let (again, same_path, new_path) = match source {
                    Source::Card => (
                        "make the mk1 card again with the key and the path it shows",
                        ", and make the mk1 card again from that key",
                        "make the mk1 card again from that key, with that path",
                    ),
                    Source::BundleCard => (
                        "make the cards again with the key and the path it shows: the md1 if it has the wrong path too, and then every mk1 card for the new md1; else only this mk1 card",
                        ", and make the mk1 card again from that key",
                        "make the md1 with that path and all its mk1 cards for that md1",
                    ),
                    Source::Record => (
                        "use the key and the path it shows: for a mainnet wallet, rerun with them, without the flag; for a test wallet, make md1 and mk1 cards with them, as said below",
                        ", and rerun with that key",
                        "rerun with that key and that path",
                    ),
                    _ => (
                        "rerun with the key and the path it shows, without the flag",
                        ", and rerun with that key",
                        "rerun with that key and that path",
                    ),
                };
                let path_net = self::net(self.path_test);
                let pfx2 = if self.path_test { "a tpub" } else { "an xpub" };
                // The composer that reads `key:` records makes mainnet wallets
                // only (E4).
                let test_wallet = if *source == Source::Record && self.path_test {
                    format!(
                        "do not pack a key: record: the SeedHammer's composer makes mainnet \
                         wallets only. Make the wallet's md1 and mk1 cards on the computer with md \
                         encode and mk encode, with the key exported at {path} with its signer set \
                         to a test network (a tpub), and pack those cards"
                    )
                } else {
                    format!(
                        "export the key again at {path} with its signer set to {path_net} \
                         ({pfx2}){same_path}"
                    )
                };
                format!(
                    "network mismatch (coin type): {who}'s path {path} is a {path_class} path \
                     (coin type {c}h), but {who} is a {key_class} key ({pfx}). Nothing was \
                     written. If this wallet already exists, first look up the path of {key} in \
                     the wallet's own software. If it shows another path, {again}. If it shows \
                     {path} and the wallet is on {net}, change neither key nor path (another path \
                     is another wallet): add {FLAG}; the output is then for {net} and this warning \
                     is printed every time. If the wallet, old or new, is for {path_net}, \
                     {test_wallet}. For a new wallet on {net}, export the key again from its signer at the \
                     {key_class} path (coin type {c2}h), and {new_path}."
                )
            }
        }
    }

    /// The warning for a mismatch the operator accepted (S-OK).
    pub fn accepted(&self) -> String {
        if let Source::Md1Slot { card_path } = &self.source {
            return format!(
                "warning: network mismatch (coin type) accepted with {FLAG}: the md1 card's path \
                 {} for {} is a {} path, but the mk1 card{} is at {}. These two cards name different paths and do not restore a wallet together: check both before you engrave them.",
                self.path(),
                self.who,
                class(self.path_test).0,
                self.spaced_fingerprint(),
                written(card_path),
            );
        }
        let only = if self.path_test {
            "mainnet"
        } else {
            "test-network"
        };
        format!(
            "warning: network mismatch (coin type) accepted with {FLAG}: {}'s path {} is a {} \
             path; the output is for {}. A signer or recovery tool that looks only at {only} \
             paths will not find coins sent here.",
            self.who,
            self.path(),
            class(self.path_test).0,
            net(!self.path_test),
        )
    }
}

fn written(path: &[u32]) -> String {
    format!("m{}", cascade::path_encode(path))
}

fn class(test: bool) -> (&'static str, u8) {
    if test {
        ("test-network", 1)
    } else {
        ("mainnet", 0)
    }
}

fn net(test: bool) -> &'static str {
    if test {
        "a test network"
    } else {
        "mainnet"
    }
}

/// A descriptor's keys with a written origin, in slot order.
pub fn of_descriptor(d: &cascade::Parsed) -> Vec<Finding> {
    d.keys
        .iter()
        .enumerate()
        .filter(|(_, k)| k.origin_explicit)
        .filter_map(|(i, k)| {
            Finding::check(
                format!("key @{i}"),
                &k.origin,
                k.network == Network::Testnet,
                Some(format!("{:08x}", k.fingerprint)),
                Source::Key(k.version.spelling()),
            )
        })
        .collect()
}

/// An mk1 card's fingerprint, path and whether its key is a test key.
struct Card {
    fingerprint: Option<String>,
    path: Vec<u32>,
    key_test: bool,
}

impl Card {
    /// `None` for strings that are not one whole card: nothing is known of it.
    fn read(strings: &[&str]) -> Option<Self> {
        let card = mk_codec::decode(strings).ok()?;
        Some(Card {
            fingerprint: card.origin_fingerprint.map(|f| f.to_string()),
            path: card
                .origin_path
                .into_iter()
                .map(|c| u32::from(*c))
                .collect(),
            key_test: card.xpub.network != bitcoin::NetworkKind::Main,
        })
    }

    /// How a message names the card.
    fn name(&self) -> String {
        match self.fingerprint.clone().and_then(known) {
            Some(fp) => format!("the mk1 card {fp}"),
            None => "the mk1 card".to_string(),
        }
    }

    fn own_path(&self, source: Source) -> Option<Finding> {
        Finding::check(
            self.name(),
            &self.path,
            self.key_test,
            self.fingerprint.clone(),
            source,
        )
    }
}

/// The `key:` records and mk1 cards of a payload, in record order. Records are
/// not compared with each other.
pub fn of_records(records: &[String]) -> Vec<Finding> {
    let mut found: Vec<(usize, Finding)> = Vec::new();
    for (i, r) in records.iter().enumerate() {
        if let Some(Ok(ComposerRecord::Key(k))) = composer_records::parse(r) {
            let path: Vec<u32> = k.origin.into_iter().map(|c| u32::from(*c)).collect();
            let key_test = k.xpub.network != bitcoin::NetworkKind::Main;
            let who = format!("record {i}");
            let fp = Some(k.fingerprint.to_string());
            found.extend(Finding::check(who, &path, key_test, fp, Source::Record).map(|f| (i, f)));
        }
    }
    let groups = crate::sysw::record::mdmk_cards(records);
    let has_md1 = groups.iter().any(|g| g.hrp != 'k');
    for group in groups {
        if group.hrp != 'k' {
            continue;
        }
        let strings: Vec<&str> = group
            .members
            .iter()
            .map(|&(i, _)| records[i].as_str())
            .collect();
        if let Some(f) = Card::read(&strings).and_then(|c| {
            c.own_path(if has_md1 {
                Source::BundleCard
            } else {
                Source::Card
            })
        }) {
            found.push((group.members[0].0, f));
        }
    }
    found.sort_by_key(|(i, _)| *i);
    found.into_iter().map(|(_, f)| f).collect()
}

/// The strings of each card of a bundle, in the manifest's order.
fn card_strings(manifest: &Manifest) -> Vec<(PlateKind, Option<&str>, Vec<&str>)> {
    let mut groups: Vec<(PlateKind, Option<&str>, Vec<&str>)> = Vec::new();
    for p in &manifest.plates {
        let Some(s) = p.string.as_deref() else {
            continue;
        };
        let id = p.chunk_set_id.as_deref();
        match groups.last_mut() {
            Some((kind, last, strings)) if *kind == p.kind && id.is_some() && *last == id => {
                strings.push(s);
            }
            _ => groups.push((p.kind, id, vec![s])),
        }
    }
    groups
}

fn mk1_cards(groups: &[(PlateKind, Option<&str>, Vec<&str>)]) -> Vec<Card> {
    groups
        .iter()
        .filter(|(kind, ..)| *kind == PlateKind::Mk1Chunk)
        .filter_map(|(_, _, strings)| Card::read(strings))
        .collect()
}

/// The HARD refusal of a bundle, without the tool's prefix: mk1 cards of both
/// networks are not one wallet. No flag lifts it.
pub fn both_networks(manifest: &Manifest) -> Option<String> {
    let cards = mk1_cards(&card_strings(manifest));
    let main = cards.iter().find(|c| !c.key_test)?;
    let test = cards.iter().find(|c| c.key_test)?;
    Some(format!(
        "network mismatch: {} is a mainnet key (xpub), but {} is a test-network key (tpub), \
         and the keys of one wallet are all for one network. Nothing was written. If these \
         are cards of two wallets, change no card: run me bundle once for each wallet. If they \
         are of one wallet, export the key of the wrong one again at the same path with its \
         signer set to the wallet's network, make that mk1 card again, then rerun.",
        format_args!("{} at {}", main.name(), written(&main.path)),
        format_args!("{} at {}", test.name(), written(&test.path))
    ))
}

/// A bundle: each mk1 card's own path, then each md1 slot whose path no mk1
/// card of its fingerprint has (where one has it, that card's line says it). `manifest` is `run_bundle`'s, so every card in it
/// has already been read.
pub fn of_manifest(manifest: &Manifest) -> Result<Vec<Finding>, md_codec::Error> {
    let groups = card_strings(manifest);
    let cards = mk1_cards(&groups);
    let has_md1 = groups.iter().any(|(kind, _, _)| *kind == PlateKind::Md1);
    let mut found: Vec<Finding> = cards
        .iter()
        .filter_map(|c| {
            c.own_path(if has_md1 {
                Source::BundleCard
            } else {
                Source::Card
            })
        })
        .collect();

    for (kind, id, strings) in &groups {
        if *kind != PlateKind::Md1 {
            continue;
        }
        let d = match id {
            Some(_) => md_codec::chunk::reassemble(strings)?,
            None => md_codec::decode::decode_md1_string(strings[0])?,
        };
        for key in md_codec::canonicalize::expand_per_at_n(&d)? {
            let Some(fp) = key.fingerprint else {
                continue;
            };
            let fp = bitcoin::bip32::Fingerprint::from(fp).to_string();
            let path: Vec<u32> = key
                .origin_path
                .components
                .iter()
                .map(|c| c.value | if c.hardened { HARDENED } else { 0 })
                .collect();
            // The cards are all of one network (`both_networks` ran first), so
            // the first card of the fingerprint speaks for it.
            let of_fp = || {
                cards
                    .iter()
                    .filter(|c| c.fingerprint.as_deref() == Some(fp.as_str()))
            };
            if of_fp().any(|c| c.path == path) {
                continue;
            }
            let Some(card) = of_fp().next() else {
                continue;
            };
            found.extend(Finding::check(
                format!("key @{}", key.idx),
                &path,
                card.key_test,
                Some(fp.clone()),
                Source::Md1Slot {
                    card_path: card.path.clone(),
                },
            ));
        }
    }
    // Only the card that a slot's line names: another cosigner's card keeps its
    // own remedy.
    let named: Vec<Option<String>> = found
        .iter()
        .filter(|f| matches!(f.source, Source::Md1Slot { .. }))
        .map(|f| f.fingerprint.clone())
        .collect();
    for f in &mut found {
        if f.source == Source::BundleCard && named.contains(&f.fingerprint) {
            f.source = Source::ConflictingBundleCard;
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(n: u32) -> u32 {
        n | HARDENED
    }

    /// SPEC §1: which paths have a coin type.
    #[test]
    fn coin_type_of_a_path() {
        for p in [44, 48, 49, 84, 86, 87, 352, 270028] {
            assert_eq!(coin_type_is_test(&[h(p), h(0), h(0)]), Some(false), "{p}");
            assert_eq!(coin_type_is_test(&[h(p), h(1), h(0)]), Some(true), "{p}");
        }
        for none in [
            &[h(45), h(1), h(0)][..],
            &[h(84), 1, h(0)],
            &[84, h(1), h(0)],
            &[h(84), h(2), h(0)],
            &[h(84)],
            &[],
        ] {
            assert_eq!(coin_type_is_test(none), None, "{none:?}");
        }
    }
}
