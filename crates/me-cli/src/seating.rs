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
//!
//! A set that only lacks key cards conflicts with nothing: a co-signer engraves
//! the wallet card and their own key card. It is [`Verdict::Incomplete`], never a
//! backup. An md1 with some of its keys is incomplete whatever cards are given,
//! because md puts no mk1 card into it.

use crate::coin_type::written;
use crate::descriptor::cascade::HARDENED;
use md_codec::origin_path::{OriginPath, PathDeclPaths};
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
    /// The path is the script's standard one, and no card tells the network.
    either_network: bool,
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
        let mut text = origin(self.fingerprint, &self.path);
        if self.either_network {
            let mut test = self.path.clone();
            test[1] = 1 | HARDENED;
            text.push_str(&format!(", or {} on a test network", written(&test)));
        }
        text
    }

    /// The md1 card itself says that this is the slot's card: by the key, or by the
    /// fingerprint and the path. An equal path alone says nothing.
    fn identifies(&self, card: &Card) -> bool {
        self.fits(card)
            && (self.key.is_some()
                || (self.fingerprint.is_some() && self.fingerprint == card.fingerprint))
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

    /// A stand-in for the card that `slot` has not got, with a key of its own.
    fn blank(slot: &Slot, test: bool) -> Self {
        use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
        let secret = SecretKey::from_slice(&[slot.index + 1; 32]).expect("inside the group order");
        let mut key = [slot.index + 1; 65];
        key[32..]
            .copy_from_slice(&PublicKey::from_secret_key(&Secp256k1::new(), &secret).serialize());
        Card {
            set: String::new(),
            // A card without one would fit the keys of other signers too.
            fingerprint: slot.fingerprint.or(Some([0xff, 0xff, 0xff, slot.index])),
            path: slot.path.clone(),
            key,
            test,
            stubs: Vec::new(),
        }
    }

    fn origin(&self) -> String {
        origin(self.fingerprint, &self.path)
    }

    fn name(&self) -> String {
        format!("the mk1 card with {} (set {})", self.origin(), self.set)
    }
}

/// What the cards are together. No text has the tool's prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// They restore each wallet, or there is no md1 card to judge by.
    Whole,
    /// Nothing conflicts, but keys are missing.
    Incomplete(Words),
    /// A card cannot sit where it belongs, or md seats no such set.
    Conflict(Words),
}

/// The two ways to say it: one for a run that stops, one for a run that goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub refusal: String,
    pub warning: String,
}

/// The verdict, and the mk1 cards that md would warn about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub verdict: Verdict,
    /// Set ids of the cards that sit in a wallet which their stub does not name:
    /// neither the shape of a given md1 card nor a wallet of one. Each once, in
    /// md's order. Empty for a set that is refused.
    pub unconfirmed: Vec<String>,
}

/// A key-less md1 card with all its keys: the wallet md composes from it.
struct Composed {
    wallet: [u8; 4],
    cards: Vec<(String, Vec<[u8; 4]>)>,
}

/// The cards that no id in `named` or in `wallets` is a stub of.
fn unconfirmed(mut named: Vec<[u8; 4]>, wallets: Vec<Composed>) -> Vec<String> {
    named.extend(wallets.iter().map(|w| w.wallet));
    let mut out: Vec<String> = wallets
        .into_iter()
        .flat_map(|w| w.cards)
        .filter(|(_, stubs)| !stubs.iter().any(|s| named.contains(s)))
        .map(|(set, _)| set)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// One md1 card with the mk1 cards that belong to it.
enum Seating {
    Whole(Option<Composed>),
    Lacks(Gap),
    Conflict(Why),
}

/// The keys that an md1 card and its mk1 cards do not have.
struct Gap {
    /// `key @2 (fingerprint 28645006 at m/48h/0h/2h/2h)`.
    keys: String,
    /// The md1 card has some of its keys.
    partial: bool,
    /// Cards of other wallets that have the path of a key without a card.
    foreign: Vec<String>,
}

/// Judge a set. Each item is the strings of one card.
pub fn judge_set(md1: &[Vec<&str>], mk1: &[Vec<&str>]) -> Result<Judged, md_codec::Error> {
    if md1.is_empty() {
        return Ok(Judged {
            verdict: Verdict::Whole,
            unconfirmed: Vec::new(),
        });
    }
    let refused = |verdict| Judged {
        verdict,
        unconfirmed: Vec::new(),
    };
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
        let slots = slots(&d, test, cards.is_empty())?;
        policies.push((d, slots));
    }
    if let [(d, slots)] = &policies[..] {
        let all: Vec<&Card> = cards.iter().collect();
        return Ok(match judge(d, slots, &all)? {
            Seating::Whole(composed) => Judged {
                verdict: Verdict::Whole,
                unconfirmed: unconfirmed(
                    vec![top4(
                        md_codec::compute_wallet_descriptor_template_id(d)?.as_bytes(),
                    )],
                    composed.into_iter().collect(),
                ),
            },
            Seating::Lacks(gap) => refused(lacks(
                "the md1 card",
                vec![("the md1 card".to_string(), gap)],
            )),
            Seating::Conflict(why) => refused(Verdict::Conflict(words("the md1 card", &why))),
        });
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
            return Ok(refused(Verdict::Conflict(words("the md1 cards", &why))));
        }
    }
    let mut gaps = Vec::new();
    let mut wallets = Vec::new();
    for (p, (d, slots)) in policies.iter().enumerate() {
        let name = format!("md1 card {} of {}", p + 1, policies.len());
        let mut seating = judge(d, slots, &own[p])?;
        // A card made for another of these md1 cards can hold this one's key too, but
        // only where this md1 says so: else any wallet's card at the same path would
        // fill a key whose fingerprint the md1 does not name.
        let mut foreign = Vec::new();
        for card in &cards {
            if !matches!(seating, Seating::Lacks(_)) {
                break;
            }
            if own[p].iter().any(|c| std::ptr::eq(*c, card)) {
                continue;
            }
            own[p].push(card);
            match judge(d, slots, &own[p])? {
                Seating::Conflict(_) => {
                    own[p].pop();
                }
                _ if !slots.iter().any(|s| s.identifies(card)) => {
                    foreign.push(card.name());
                    own[p].pop();
                }
                with => seating = with,
            }
        }
        if let Seating::Lacks(gap) = &mut seating {
            gap.foreign = foreign;
        }
        match seating {
            Seating::Whole(composed) => wallets.extend(composed),
            Seating::Conflict(why) => return Ok(refused(Verdict::Conflict(words(&name, &why)))),
            // Another md1 card has the same wallet with all its keys.
            Seating::Lacks(_)
                if policies
                    .iter()
                    .zip(&ids)
                    .any(|((_, all), id)| id[0] == ids[p][0] && has_all_of(all, slots)) => {}
            Seating::Lacks(gap) => gaps.push((name, gap)),
        }
    }
    let verdict = if gaps.is_empty() {
        Verdict::Whole
    } else {
        lacks("the md1 cards", gaps)
    };
    Ok(Judged {
        verdict,
        unconfirmed: unconfirmed(ids.concat(), wallets),
    })
}

/// Every slot of `all` has its key, and each is the same key as in `some`.
fn has_all_of(all: &[Slot], some: &[Slot]) -> bool {
    all.len() == some.len()
        && all.iter().zip(some).all(|(a, s)| {
            a.key.is_some()
                && a.path == s.path
                && match s.key {
                    Some(_) => a.key == s.key,
                    None => s.fingerprint.is_some() && a.fingerprint == s.fingerprint,
                }
        })
}

fn lacks(md1: &str, gaps: Vec<(String, Gap)>) -> Verdict {
    let one = gaps.len() == 1;
    let mut why = Why {
        facts: Vec::new(),
        remedies: Vec::new(),
    };
    let mut warning = String::new();
    for (name, gap) in gaps {
        let (fact, remedy, add) = if gap.partial {
            (
                format!(
                    "{name} has some of its keys but not {}, and md puts no mk1 card into such an \
                     md1",
                    gap.keys
                ),
                PARTIAL,
                PARTIAL,
            )
        } else if one && name == md1 {
            (format!("no mk1 card is given for {}", gap.keys), ADD, WHOLE)
        } else {
            (
                format!("no mk1 card is given for {} of {name}", gap.keys),
                ADD,
                WHOLE,
            )
        };
        let (mut other, mut shared) = (String::new(), "");
        if !gap.partial && !gap.foreign.is_empty() {
            other = format!(
                "; {} {} of another wallet, at the same path",
                gap.foreign.join(" and "),
                if gap.foreign.len() == 1 { "is" } else { "are" }
            );
            shared = SHARED;
        }
        warning.push_str(&format!(
            "WARNING — {fact}, so the wallet cannot be restored from these plates alone{other}. \
             {add}{}{shared}\n",
            if shared.is_empty() { "" } else { " " }
        ));
        why.facts.push(format!("{fact}{other}"));
        for remedy in [remedy, shared] {
            if !remedy.is_empty() && !why.remedies.contains(&remedy) {
                why.remedies.push(remedy);
            }
        }
    }
    Verdict::Incomplete(Words {
        refusal: words(md1, &why).refusal,
        warning,
    })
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
const WHOLE: &str = "To plan the whole backup, add the mk1 card of each such key and run \
    `me bundle` again.";
const SHARED: &str = "If both wallets have that key, make an mk1 card of it for this md1 card too \
    (mk encode --from-md1).";
const PARTIAL: &str = "For the whole backup, make the md1 card again with the keys of all its \
    signers; or make it with no keys, and then an mk1 card of every key for the new md1.";
const OTHER_WALLET: &str = "Leave out a card of another wallet: run this once for each wallet, \
    with its own md1 and mk1 cards.";

fn words(md1: &str, why: &Why) -> Words {
    let what = format!(
        "{md1} and the mk1 cards do not restore a wallet together: {}.",
        why.facts.join("; ")
    );
    let todo = why.remedies.join(" ");
    Words {
        refusal: format!(
            "{what} Nothing was written. {todo} {} does not lift this.",
            crate::coin_type::FLAG
        ),
        warning: format!("{what} {todo}"),
    }
}

fn top4(id: &[u8; 16]) -> [u8; 4] {
    [id[0], id[1], id[2], id[3]]
}

/// The slots with the origin md gives them: one that states no path has the
/// standard path of its script, for the network of the cards.
fn slots(d: &Descriptor, test: bool, no_card: bool) -> Result<Vec<Slot>, md_codec::Error> {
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
            let (path, left_out) = match &standard {
                Some(s) if k.origin_path.components.is_empty() && !overridden(k.idx) => (s, true),
                _ => (&k.origin_path, false),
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
                either_network: left_out && no_card && path.components.len() > 1,
            }
        })
        .collect())
}

/// md's checks, in md's order.
fn judge(d: &Descriptor, slots: &[Slot], cards: &[&Card]) -> Result<Seating, md_codec::Error> {
    let keyed = slots.iter().any(|s| s.key.is_some());
    if cards.is_empty() && keyed {
        let empty: Vec<&Slot> = slots.iter().filter(|s| s.key.is_none()).collect();
        return Ok(match empty.len() {
            0 => Seating::Whole(None),
            n => Seating::Lacks(Gap {
                keys: name_keys(&empty, n),
                partial: true,
                foreign: Vec::new(),
            }),
        });
    }
    let first = if keyed { None } else { repeated_key(d, slots) };
    if let Some(why) = first
        .or_else(|| networks(cards))
        .or_else(|| card_pair(cards))
    {
        return Ok(Seating::Conflict(why));
    }
    // A card with a key that the md1 has is that key's card and no other's.
    let known = |card: &Card| slots.iter().any(|s| s.key == Some(card.key));
    let fits: Vec<Vec<usize>> = slots
        .iter()
        .map(|s| {
            let mine = |c: &usize| s.fits(cards[*c]) && (s.key.is_some() || !known(cards[*c]));
            (0..cards.len()).filter(mine).collect()
        })
        .collect();
    // The slots that fewest cards fit come first, so that one left empty is one
    // that any card still to come can fill.
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by_key(|s| slots[*s].fingerprint.is_none());
    let seats = most_seats(&fits, &order, cards.len());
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
    if !over.is_empty() {
        return Ok(Seating::Conflict(no_place(empty, over, keyed)));
    }
    if keyed {
        // md takes no card with it: only the md1's own keys count.
        let none: Vec<&Slot> = slots.iter().filter(|s| s.key.is_none()).collect();
        return Ok(match none.len() {
            0 => Seating::Whole(None),
            n => Seating::Lacks(Gap {
                keys: name_keys(&none, n),
                partial: true,
                foreign: Vec::new(),
            }),
        });
    }
    if empty.is_empty() {
        return Ok(match one_wallet(d, slots, cards, &fits)? {
            Ok(way) => Seating::Whole(Some(compose(d, cards, &way)?)),
            Err(why) => Seating::Conflict(why),
        });
    }
    // Would md seat the set once a card is there for each key without one? Else
    // more cards do not help, and the md1 must be made again.
    let blanks: Vec<Card> = empty
        .iter()
        .map(|s| Card::blank(s, cards.first().is_some_and(|c| c.test)))
        .collect();
    let full: Vec<&Card> = cards.iter().copied().chain(&blanks).collect();
    let fits: Vec<Vec<usize>> = slots
        .iter()
        .map(|s| (0..full.len()).filter(|c| s.fits(full[*c])).collect())
        .collect();
    if let Err(why) = one_wallet(d, slots, &full, &fits)? {
        return Ok(Seating::Conflict(why));
    }
    // Where a card fits more than one slot, any of those can be the one without. A
    // slot whose fingerprint a card has is that card's, though.
    let mut can = vec![false; slots.len()];
    for named in [true, false] {
        let mut seen = vec![false; slots.len()];
        let start = |s: &usize| seats[*s].is_none() && slots[*s].fingerprint.is_some() == named;
        let mut next: Vec<usize> = (0..slots.len()).filter(start).collect();
        while let Some(slot) = next.pop() {
            if std::mem::replace(&mut seen[slot], true) {
                continue;
            }
            can[slot] |= slots[slot].fingerprint.is_some() == named;
            let taken = |s: &usize| seats[*s].is_some_and(|c| slots[slot].fits(cards[c]));
            next.extend((0..slots.len()).filter(taken));
        }
    }
    let can: Vec<&Slot> = slots.iter().zip(can).filter(|x| x.1).map(|x| x.0).collect();
    Ok(Seating::Lacks(Gap {
        keys: name_keys(&can, empty.len()),
        partial: false,
        foreign: Vec::new(),
    }))
}

/// `key @0 (...)`, `keys @0 (...), @1 (...)`, or `1 of the keys @0 (...), @1 (...)`
/// where nobody can tell which `missing` of them.
fn name_keys(slots: &[&Slot], missing: usize) -> String {
    let list: Vec<String> = slots
        .iter()
        .map(|s| format!("@{} ({})", s.index, s.origin()))
        .collect();
    let list = list.join(", ");
    match (missing, slots.len()) {
        (1, 1) => format!("key {list}"),
        (m, n) if m == n => format!("keys {list}"),
        (m, _) => format!("{m} of the keys {list}"),
    }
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
        let keys = name_keys(&empty, empty.len());
        why.facts.push(format!("no mk1 card fits {keys}"));
    }
    for card in over {
        why.facts
            .push(format!("the md1 card has no free key for {}", card.name()));
    }
    why
}

/// The largest number of slots that get a card each: the card of each slot.
fn most_seats(fits: &[Vec<usize>], order: &[usize], cards: usize) -> Vec<Option<usize>> {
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
    for &slot in order {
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
) -> Result<Result<Vec<usize>, Why>, md_codec::Error> {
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
        return Ok(Err(Why::one(
            format!(
                "the md1 card names no fingerprint for the keys {}, so an mk1 card fits more than \
                 one of them, and another order of the keys can be another wallet",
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
    // Of ways that are one wallet, md takes the first by the cards' set ids.
    let way = found
        .into_iter()
        .min_by_key(|way| way.iter().map(|c| &cards[*c].set).collect::<Vec<_>>());
    Ok(Ok(way.expect("every slot has a card")))
}

/// The wallet md composes: the keys in their slots, and each path that the md1
/// card leaves out written as the script's standard one.
fn compose(d: &Descriptor, cards: &[&Card], way: &[usize]) -> Result<Composed, md_codec::Error> {
    let mut out = seated(d, cards, way);
    if let Some(mut standard) = md_codec::canonical_origin::canonical_origin(&out.tree) {
        if way.iter().any(|c| cards[*c].test) {
            if let Some(coin) = standard.components.get_mut(1) {
                coin.value = 1;
            }
        }
        let n = out.path_decl.n;
        let mut paths: Vec<OriginPath> = (0..n)
            .map(|i| match &out.path_decl.paths {
                PathDeclPaths::Shared(p) => p.clone(),
                PathDeclPaths::Divergent(v) => v[usize::from(i)].clone(),
            })
            .collect();
        let mut filled = false;
        for (i, path) in (0..n).zip(paths.iter_mut()) {
            let mut all = out.tlv.origin_path_overrides.iter().flatten();
            if path.components.is_empty() && !all.any(|(j, _)| *j == i) {
                *path = standard.clone();
                filled = true;
            }
        }
        if filled {
            out.path_decl.paths = if paths.iter().all(|p| *p == paths[0]) {
                PathDeclPaths::Shared(paths[0].clone())
            } else {
                PathDeclPaths::Divergent(paths)
            };
        }
    }
    Ok(Composed {
        wallet: top4(md_codec::compute_wallet_policy_id(&out)?.as_bytes()),
        cards: way
            .iter()
            .map(|c| (cards[*c].set.clone(), cards[*c].stubs.clone()))
            .collect(),
    })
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
