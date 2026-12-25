//! Do these md1 and mk1 cards restore one wallet together?
//!
//! The judge is `md descriptor MD1... --from-mk1 MK1...`: a set that md does not
//! seat is no backup. md's engine is in md-cli, a program, so its rule stands
//! here a second time, on the same md-codec functions. The table in
//! `tests/bundle_seating.rs` holds md's own verdict for each kind of set.
//!
//! The rule for a key-less md1: a card fits a slot when the paths are equal and
//! the md1 card names no fingerprint there or the card's own; every slot gets one
//! card and every card one slot; and where the cards fit in more than one way,
//! every way must be the same wallet.
//!
//! An md1 that carries keys restores without the cards, and md takes no mk1 cards
//! with it. There each card must still fit a slot of its own and, where the md1
//! has the slot's key, hold that key.

use crate::coin_type::written;
use crate::descriptor::cascade::HARDENED;
use md_codec::tag::Tag;
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::Descriptor;
use std::collections::BTreeMap;

/// The most ways that md compares (its `MATCHING_BOUND`).
const MOST_WAYS: usize = 720;

/// A slot of the md1 card.
struct Slot {
    index: u8,
    fingerprint: Option<[u8; 4]>,
    path: Vec<u32>,
    /// The key that the md1 card itself has for the slot.
    key: Option<[u8; 65]>,
}

/// An mk1 card.
struct Card {
    set: String,
    fingerprint: Option<[u8; 4]>,
    path: Vec<u32>,
    key: [u8; 65],
    test: bool,
    stubs: Vec<[u8; 4]>,
}

/// `fingerprint 73c5da0a at m/84h/0h/0h`.
fn origin(fingerprint: Option<[u8; 4]>, path: &[u32]) -> String {
    let fp = match fingerprint {
        Some(f) => format!("fingerprint {}", bitcoin::bip32::Fingerprint::from(f)),
        None => "no fingerprint".to_string(),
    };
    format!("{fp} at {}", written(path))
}

impl Slot {
    fn origin(&self) -> String {
        origin(self.fingerprint, &self.path)
    }

    /// Where the md1 has the slot's own key, that key says whose card it is, and a
    /// card without a fingerprint says nothing else.
    fn origin_fits(&self, card: &Card) -> bool {
        self.path == card.path
            && (self.fingerprint.is_none()
                || self.fingerprint == card.fingerprint
                || (self.key.is_some() && card.fingerprint.is_none()))
    }

    fn fits(&self, card: &Card) -> bool {
        self.origin_fits(card) && self.key.is_none_or(|k| k == card.key)
    }
}

impl Card {
    fn read(strings: &[&str]) -> Option<Self> {
        let card = mk_codec::decode(strings).ok()?;
        let set = match crate::bundle::parse_line(strings.first()?).ok()? {
            crate::bundle::Parsed::Mk1Chunk { chunk_set_id, .. } => {
                crate::manifest::fmt_chunk_set_id(chunk_set_id)
            }
            _ => return None,
        };
        let mut key = [0u8; 65];
        key[..32].copy_from_slice(card.xpub.chain_code.as_ref());
        key[32..].copy_from_slice(&card.xpub.public_key.serialize());
        Some(Card {
            set,
            fingerprint: card.origin_fingerprint.map(|f| f.to_bytes()),
            path: card
                .origin_path
                .into_iter()
                .map(|c| u32::from(*c))
                .collect(),
            key,
            test: card.xpub.network != bitcoin::NetworkKind::Main,
            stubs: card.policy_id_stubs,
        })
    }

    fn origin(&self) -> String {
        origin(self.fingerprint, &self.path)
    }

    fn name(&self) -> String {
        format!("the mk1 card with {} (set {})", self.origin(), self.set)
    }
}

/// Why the cards do not make a backup, without the tool's prefix; `None` where
/// they do, or where there are not both kinds of card. Each item is the strings of
/// one card.
pub fn conflict(md1: &[Vec<&str>], mk1: &[Vec<&str>]) -> Result<Option<String>, md_codec::Error> {
    if md1.is_empty() || mk1.is_empty() {
        return Ok(None);
    }
    // A second copy of a card is the same card, as md reads it.
    let mut whole: Vec<&Vec<&str>> = Vec::new();
    for strings in mk1 {
        if !whole.contains(&strings) {
            whole.push(strings);
        }
    }
    let cards: Vec<Card> = whole.into_iter().filter_map(|s| Card::read(s)).collect();
    let test = cards.iter().any(|c| c.test);
    let mut policies = Vec::new();
    for strings in md1 {
        let d = match crate::bundle::parse_line(strings[0]) {
            Ok(crate::bundle::Parsed::Md1Single { .. }) => {
                md_codec::decode::decode_md1_string(strings[0])?
            }
            _ => md_codec::chunk::reassemble(strings)?,
        };
        let slots = slots(&d, test)?;
        policies.push((d, slots));
    }
    if let [(d, slots)] = &policies[..] {
        let all: Vec<&Card> = cards.iter().collect();
        return Ok(judge(d, slots, &all)?.map(|why| refusal("the md1 card", &why)));
    }

    // More than one policy: a card belongs to those that its stubs name; one that
    // names none of them, to every one with a slot that it fits.
    let mut own: Vec<Vec<&Card>> = policies.iter().map(|_| Vec::new()).collect();
    let mut ids = Vec::new();
    for (d, _) in &policies {
        let mut stubs = vec![top4(
            md_codec::compute_wallet_descriptor_template_id(d)?.as_bytes(),
        )];
        if d.is_wallet_policy() {
            stubs.push(top4(md_codec::compute_wallet_policy_id(d)?.as_bytes()));
        }
        ids.push(stubs);
    }
    for card in &cards {
        let named = |p: usize| ids[p].iter().any(|id| card.stubs.contains(id));
        let any_named = (0..policies.len()).any(named);
        let mut placed = false;
        for (p, (_, slots)) in policies.iter().enumerate() {
            if named(p) || (!any_named && slots.iter().any(|s| s.fits(card))) {
                own[p].push(card);
                placed = true;
            }
        }
        if !placed {
            let why = Why {
                facts: vec![format!("no md1 card has a key for {}", card.name())],
                remedies: vec![OTHER_WALLET],
            };
            return Ok(Some(refusal("the md1 cards", &why)));
        }
    }
    for (p, (d, slots)) in policies.iter().enumerate() {
        if let Some(why) = judge(d, slots, &own[p])? {
            let name = format!("md1 card {} of {}", p + 1, policies.len());
            return Ok(Some(refusal(&name, &why)));
        }
    }
    Ok(None)
}

/// What is wrong, and what to do.
struct Why {
    facts: Vec<String>,
    remedies: Vec<&'static str>,
}

impl Why {
    fn one(fact: String, remedy: &'static str) -> Self {
        Why {
            facts: vec![fact],
            remedies: vec![remedy],
        }
    }
}

const MISMATCH: &str = "Look up the fingerprint and the path of each key named here in the wallet \
    software or, for a new wallet, on the signer. If the md1 card is wrong, make it again, and then \
    every mk1 card for the new md1. If an mk1 card is wrong, export its key at the right path and \
    make that mk1 card again from it, with its fingerprint and path. If an mk1 card is of another \
    wallet, give this wallet's card.";
const ADD: &str = "Add this wallet's mk1 card for each key that has none, and run this again.";
const OTHER_WALLET: &str = "Leave out a card of another wallet: run this once for each wallet, \
    with its own md1 and mk1 cards.";

fn refusal(md1: &str, why: &Why) -> String {
    format!(
        "{md1} and the mk1 cards do not restore a wallet together: {}. Nothing was written. {} {} \
         does not lift this.",
        why.facts.join("; "),
        why.remedies.join(" "),
        crate::coin_type::FLAG,
    )
}

fn top4(id: &[u8; 16]) -> [u8; 4] {
    [id[0], id[1], id[2], id[3]]
}

/// The slots with the origin md gives them: one that states no path has the
/// standard path of its script, for the network of the cards.
fn slots(d: &Descriptor, test: bool) -> Result<Vec<Slot>, md_codec::Error> {
    let mut standard = md_codec::canonical_origin::canonical_origin(&d.tree);
    if test {
        if let Some(coin) = standard.as_mut().and_then(|o| o.components.get_mut(1)) {
            coin.value = 1;
        }
    }
    let overridden = |i: u8| {
        let mut all = d.tlv.origin_path_overrides.iter().flatten();
        all.any(|(j, _)| *j == i)
    };
    Ok(md_codec::canonicalize::expand_per_at_n(d)?
        .into_iter()
        .map(|k| {
            let path = match &standard {
                Some(s) if k.origin_path.components.is_empty() && !overridden(k.idx) => s,
                _ => &k.origin_path,
            };
            Slot {
                index: k.idx,
                fingerprint: k.fingerprint,
                path: path
                    .components
                    .iter()
                    .map(|c| c.value | if c.hardened { HARDENED } else { 0 })
                    .collect(),
                key: d
                    .tlv
                    .pubkeys
                    .iter()
                    .flatten()
                    .find(|(i, _)| *i == k.idx)
                    .map(|(_, key)| *key),
            }
        })
        .collect())
}

/// md's checks, in md's order.
fn judge(d: &Descriptor, slots: &[Slot], cards: &[&Card]) -> Result<Option<Why>, md_codec::Error> {
    let keyed = d.is_wallet_policy();
    let first = if keyed { None } else { repeated_key(d, slots) };
    if let Some(why) = first
        .or_else(|| networks(cards))
        .or_else(|| card_pair(cards))
    {
        return Ok(Some(why));
    }
    let fits: Vec<Vec<usize>> = slots
        .iter()
        .map(|s| (0..cards.len()).filter(|c| s.fits(cards[*c])).collect())
        .collect();
    let seats = most_seats(&fits, cards.len());
    let empty: Vec<&Slot> = slots
        .iter()
        .zip(&seats)
        .filter(|(_, card)| card.is_none())
        .map(|(slot, _)| slot)
        .collect();
    let over: Vec<&Card> = (0..cards.len())
        .filter(|c| !seats.contains(&Some(*c)))
        .map(|c| cards[c])
        .collect();
    // A keyed md1 needs no card for a slot.
    if !over.is_empty() || (!keyed && !empty.is_empty()) {
        return Ok(Some(no_place(empty, over, keyed)));
    }
    if keyed {
        return Ok(None);
    }
    one_wallet(d, slots, cards, &fits)
}

/// A policy that no set of cards fills: one placeholder in two places, or two
/// slots with one fingerprint and path.
fn repeated_key(d: &Descriptor, slots: &[Slot]) -> Option<Why> {
    let mut uses = BTreeMap::new();
    count_uses(&d.tree, &mut uses);
    if let Some((i, _)) = uses.iter().find(|(_, n)| **n > 1) {
        return Some(Why::one(
            format!(
                "the policy uses key @{i} in more than one place, and md puts no mk1 card into \
                 such a policy"
            ),
            "For a new wallet, give each place its own key (another account of the same signer \
             will do) and make the md1 card and every mk1 card again. For a wallet that exists, \
             keep the descriptor that the wallet software exports: these cards do not restore it.",
        ));
    }
    for (n, a) in slots.iter().enumerate() {
        let twin = slots[n + 1..].iter().find(|b| {
            a.fingerprint.is_some() && a.fingerprint == b.fingerprint && a.path == b.path
        });
        if let Some(b) = twin {
            return Some(Why::one(
                format!(
                    "the policy gives the keys @{} and @{} the same origin, {}, and one signer has \
                     only one key there",
                    a.index,
                    b.index,
                    a.origin()
                ),
                "Look up the fingerprints and paths of both keys in the wallet software or, for a \
                 new wallet, on the signers. Then make the md1 card again, and every mk1 card for \
                 the new md1.",
            ));
        }
    }
    None
}

fn count_uses(node: &Node, uses: &mut BTreeMap<u8, usize>) {
    let mut add = |i: u8| *uses.entry(i).or_default() += 1;
    match &node.body {
        Body::KeyArg { index } => add(*index),
        Body::MultiKeys { indices, .. } => indices.iter().for_each(|i| add(*i)),
        Body::Tr { internal_key, tree } => {
            if let InternalKey::Slot(i) = internal_key {
                add(*i);
            }
            if let Some(t) = tree {
                count_uses(t, uses);
            }
        }
        Body::Children(children) | Body::Variable { children, .. } => {
            children.iter().for_each(|c| count_uses(c, uses));
        }
        Body::Hash256Body(_) | Body::Hash160Body(_) | Body::Timelock(_) | Body::Empty => {}
    }
}

/// Cards of both networks. `me bundle` refuses them before, in its own words.
fn networks(cards: &[&Card]) -> Option<Why> {
    let main = cards.iter().find(|c| !c.test)?;
    let test = cards.iter().find(|c| c.test)?;
    Some(Why::one(
        format!(
            "{} is a mainnet key (xpub), but {} is a test-network key (tpub)",
            main.name(),
            test.name()
        ),
        "The keys of one wallet are all for one network. If these are cards of two wallets, run \
         this once for each wallet. Else export the key of the wrong card again with its signer \
         set to the wallet's network, and make that mk1 card again from it.",
    ))
}

/// Two cards that cannot stand in one wallet.
fn card_pair(cards: &[&Card]) -> Option<Why> {
    let pairs = || {
        let firsts = cards.iter().enumerate();
        firsts.flat_map(|(n, a)| cards[n + 1..].iter().map(move |b| (a, b)))
    };
    let clash = pairs().find(|(a, b)| {
        a.fingerprint.is_some()
            && a.fingerprint == b.fingerprint
            && a.path == b.path
            && a.key != b.key
    });
    if let Some((a, b)) = clash {
        return Some(Why::one(
            format!(
                "the mk1 cards of set {} and set {} have two different keys for the same origin, \
                 {}, and one signer has only one key there",
                a.set,
                b.set,
                a.origin()
            ),
            "Export the key of each signer again with its fingerprint and path, and make the wrong \
             mk1 card again from it.",
        ));
    }
    let (a, b) = pairs().find(|(a, b)| a.key == b.key)?;
    Some(Why::one(
        format!("{} and {} hold the same key", a.name(), b.name()),
        "Every key of a wallet is a different one. If this is one card made twice, give it once. \
         Else export the right key for the wrong card and make that mk1 card again from it.",
    ))
}

/// The slots and cards that stay over: which card was meant for which slot, by
/// fingerprint, then by path, then as the only one left.
fn no_place(mut empty: Vec<&Slot>, mut over: Vec<&Card>, keyed: bool) -> Why {
    let mut why = Why {
        facts: Vec::new(),
        remedies: Vec::new(),
    };
    for step in 0..3 {
        let only = empty.len() == 1 && over.len() == 1;
        let mut rest = Vec::new();
        for card in over {
            let meant = empty.iter().position(|s| match step {
                0 => s.fingerprint.is_some() && s.fingerprint == card.fingerprint,
                1 => s.path == card.path,
                _ => only,
            });
            let Some(at) = meant else {
                rest.push(card);
                continue;
            };
            let slot = empty.remove(at);
            why.facts.push(if slot.origin_fits(card) {
                format!(
                    "the md1 card has another key for @{} than the mk1 card for it (set {}), both \
                     with {}",
                    slot.index,
                    card.set,
                    card.origin()
                )
            } else {
                format!(
                    "the md1 card has key @{} with {}, but the mk1 card for it (set {}) has {}",
                    slot.index,
                    slot.origin(),
                    card.set,
                    card.origin()
                )
            });
        }
        over = rest;
    }
    let missing = !keyed && !empty.is_empty();
    // Cards that stay over beside slots without one can have a wrong path too.
    if !why.facts.is_empty() || (missing && !over.is_empty()) {
        why.remedies.push(MISMATCH);
    } else if !missing {
        why.remedies.push(OTHER_WALLET);
    }
    if missing {
        let key = if empty.len() == 1 { "key" } else { "keys" };
        let list: Vec<String> = empty
            .iter()
            .map(|s| format!("@{} ({})", s.index, s.origin()))
            .collect();
        why.facts
            .push(format!("no mk1 card fits {key} {}", list.join(", ")));
        if over.is_empty() {
            why.remedies.push(ADD);
        }
    }
    for card in over {
        why.facts
            .push(format!("the md1 card has no free key for {}", card.name()));
    }
    why
}

/// The largest number of slots that get a card each: the card of each slot.
fn most_seats(fits: &[Vec<usize>], cards: usize) -> Vec<Option<usize>> {
    fn seat(
        fits: &[Vec<usize>],
        slot: usize,
        seen: &mut [bool],
        holder: &mut [Option<usize>],
    ) -> bool {
        for &card in &fits[slot] {
            if std::mem::replace(&mut seen[card], true) {
                continue;
            }
            if holder[card].is_none_or(|other| seat(fits, other, seen, holder)) {
                holder[card] = Some(slot);
                return true;
            }
        }
        false
    }
    let mut holder = vec![None; cards];
    for slot in 0..fits.len() {
        seat(fits, slot, &mut vec![false; cards], &mut holder);
    }
    (0..fits.len())
        .map(|slot| holder.iter().position(|h| *h == Some(slot)))
        .collect()
}

/// Every way to seat the cards, up to one more than [`MOST_WAYS`].
fn ways(fits: &[Vec<usize>], now: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
    if found.len() > MOST_WAYS {
        return;
    }
    let slot = now.len();
    if slot == fits.len() {
        found.push(now.clone());
        return;
    }
    // A way that leaves a later slot without a card is not followed.
    let dead = |f: &Vec<usize>| f.iter().all(|c| now.contains(c));
    if fits[slot..].iter().any(dead) {
        return;
    }
    for &card in &fits[slot] {
        if !now.contains(&card) {
            now.push(card);
            ways(fits, now, found);
            now.pop();
        }
    }
}

/// The cards seat; every way to seat them must be the same wallet, and md must be
/// able to derive its first address.
fn one_wallet(
    d: &Descriptor,
    slots: &[Slot],
    cards: &[&Card],
    fits: &[Vec<usize>],
) -> Result<Option<Why>, md_codec::Error> {
    let mut found = Vec::new();
    ways(fits, &mut Vec::new(), &mut found);
    let mut same = found.len() <= MOST_WAYS;
    if same && found.len() > 1 {
        let first = compared(&seated(d, cards, &found[0]))?;
        for way in &found[1..] {
            if compared(&seated(d, cards, way))? != first {
                same = false;
                break;
            }
        }
    }
    if !same {
        let alike: Vec<String> = slots
            .iter()
            .zip(fits)
            .filter(|(_, f)| f.len() > 1)
            .map(|(s, _)| format!("@{}", s.index))
            .collect();
        return Ok(Some(Why::one(
            format!(
                "more than one mk1 card fits each of the keys {}, because the md1 card names no \
                 fingerprint for them, and another order of the keys can be another wallet",
                alike.join(", ")
            ),
            "Make the md1 card again with the fingerprint of every key (md encode --fingerprint), \
             and then every mk1 card for the new md1, each with its fingerprint.",
        )));
    }
    let network = if cards.iter().any(|c| c.test) {
        bitcoin::Network::Testnet
    } else {
        bitcoin::Network::Bitcoin
    };
    seated(d, cards, &found[0]).derive_address(0, 0, network)?;
    Ok(None)
}

/// The policy with the cards' keys in its slots, as md composes it.
fn seated(d: &Descriptor, cards: &[&Card], way: &[usize]) -> Descriptor {
    let mut out = d.clone();
    let at = || (0u8..).zip(way.iter().map(|c| cards[*c]));
    out.tlv.pubkeys = Some(at().map(|(i, c)| (i, c.key)).collect());
    let mut fps = out.tlv.fingerprints.take().unwrap_or_default();
    for (i, c) in at() {
        if let (Some(fp), false) = (c.fingerprint, fps.iter().any(|(j, _)| *j == i)) {
            fps.push((i, fp));
        }
    }
    fps.sort_by_key(|(i, _)| *i);
    out.tlv.fingerprints = (!fps.is_empty()).then_some(fps);
    out
}

/// The bytes that md compares two seatings by: the keys of each `sortedmulti` in
/// the order of the keys themselves.
fn compared(seated: &Descriptor) -> Result<(Vec<u8>, usize), md_codec::Error> {
    fn sort(node: &mut Node, keys: &BTreeMap<u8, [u8; 65]>) {
        let sorted = matches!(node.tag, Tag::SortedMulti | Tag::SortedMultiA);
        match &mut node.body {
            Body::MultiKeys { indices, .. } if sorted => {
                indices.sort_by_key(|i| keys.get(i).copied().unwrap_or([0; 65]));
            }
            Body::Tr { tree: Some(t), .. } => sort(t, keys),
            Body::Children(children) | Body::Variable { children, .. } => {
                children.iter_mut().for_each(|c| sort(c, keys));
            }
            _ => {}
        }
    }
    let mut d = seated.clone();
    let keys = d.tlv.pubkeys.iter().flatten().copied().collect();
    sort(&mut d.tree, &keys);
    md_codec::encode::encode_payload_unadmitted(&d)
}
