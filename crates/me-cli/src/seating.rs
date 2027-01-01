//! Do an md1 card and its mk1 cards restore one wallet?
//!
//! One md1 card at a time. Cards often do not show which wallet they are of, so
//! nobody can share them out between several md1 cards: with two or more
//! different ones there is no verdict ([`Verdict::Several`]).
//!
//! The judge is `md address MD1... --from-mk1 MK1...`: a set that md does not
//! seat is no backup. md's engine is in md-cli, a program, so its rule stands
//! here a second time, on the same md-codec functions, with the notes that md
//! prints. `tests/bundle_seating.rs` and `tests/bundle_notes.rs` hold md's own
//! answers for each kind of set.
//!
//! The rule for a key-less md1: a card fits a slot when the paths are equal and
//! the md1 card names no fingerprint there or the card's own; every slot gets one
//! card and every card one slot; and where the cards fit in more than one way,
//! every way must be the same wallet, or the cards must name the wallet of one.
//!
//! Then the wallet that the keys make is compared with those that the cards name
//! ([`ties`]): where cards are tied and none names it, md refuses the set.
//!
//! An md1 that carries keys restores without the cards, and md takes no mk1 cards
//! with it. There each card must still fit a slot of its own and, where the md1
//! has the slot's key, hold that key.
//!
//! Before all that, a policy that md refuses, or a keyed md1 that gives no address,
//! is no backup, whatever cards are given.
//!
//! A set that only lacks key cards conflicts with nothing: a co-signer engraves
//! the wallet card and their own key card. It is [`Verdict::Incomplete`], never a
//! backup. An md1 with some of its keys is incomplete whatever cards are given,
//! because md puts no mk1 card into it.

use crate::coin_type::written;
use crate::descriptor::cascade::HARDENED;
use md_codec::same_key::KeyAtSteps;
use md_codec::tag::Tag;
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::use_site_path::{Alternative, UseSitePath};
use md_codec::Descriptor;
use std::borrow::Cow;
use std::collections::BTreeMap;

mod no_key;
mod notes;
mod ties;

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
    /// The wallets that the card names; none on an untied card.
    ties: Vec<[u8; 4]>,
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
            ties: card.wallet_ties,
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
            ties: Vec::new(),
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
    /// They restore the wallet, or there is no md1 card to judge by.
    Whole,
    /// Nothing conflicts, but keys are missing.
    Incomplete(Words),
    /// A card cannot sit where it belongs, md seats no such set, or md restores no
    /// wallet from the md1 card at all.
    Conflict(Words),
    /// Two or more different md1 cards: not judged.
    Several(Words),
}

/// The two ways to say it: one for a run that stops, one for a run that goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub refusal: String,
    pub warning: String,
}

/// The verdict, and what md says about the cards of a set that it seats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub verdict: Verdict,
    /// md's notes and warnings, in md's words and order, each `note: ...` or
    /// `warning: ...`. For a set that lacks keys at most one, that two cards name
    /// different wallets; empty for a conflict and for several md1 cards.
    pub notes: Vec<String>,
}

impl From<Verdict> for Judged {
    fn from(verdict: Verdict) -> Self {
        Judged {
            verdict,
            notes: Vec::new(),
        }
    }
}

/// Judge a set. Each item is the strings of one card.
pub fn judge_set(md1: &[Vec<&str>], mk1: &[Vec<&str>]) -> Result<Judged, md_codec::Error> {
    // A second copy of a card is the same card, as md reads it.
    let mut policies: Vec<(&Vec<&str>, Result<Descriptor, md_codec::Error>)> = Vec::new();
    for strings in md1 {
        let policy = read_policy(strings);
        let twin = |(s, p): &(&Vec<&str>, Result<Descriptor, _>)| {
            *s == strings || matches!((p, &policy), (Ok(a), Ok(b)) if a == b)
        };
        if !policies.iter().any(twin) {
            policies.push((strings, policy));
        }
    }
    if policies.len() > 1 {
        return Ok(Verdict::Several(several(policies.len())).into());
    }
    let Some((_, policy)) = policies.pop() else {
        // No policy to seat against, but two tied cards can already
        // disagree. Use the same N1 note as for an incomplete wallet.
        let cards: Vec<Card> = mk1.iter().filter_map(|s| Card::read(s)).collect();
        let refs: Vec<_> = cards.iter().collect();
        return Ok(Judged {
            verdict: Verdict::Whole,
            notes: ties::different_wallets(&refs).into_iter().collect(),
        });
    };
    if let Some(words) = policy.as_ref().err().and_then(unspendable) {
        return Ok(Verdict::Conflict(words).into());
    }
    let mut whole: Vec<&Vec<&str>> = Vec::new();
    for strings in mk1 {
        if !whole.contains(&strings) {
            whole.push(strings);
        }
    }
    let cards: Vec<Card> = whole.into_iter().filter_map(|s| Card::read(s)).collect();
    judge(&policy?, &cards)
}

/// The strings of one md1 card, read.
fn read_policy(strings: &[&str]) -> Result<Descriptor, md_codec::Error> {
    match crate::bundle::parse_line(strings[0]) {
        Ok(crate::bundle::Parsed::Md1Single { .. }) => {
            md_codec::decode::decode_md1_string(strings[0])
        }
        _ => md_codec::chunk::reassemble(strings),
    }
}

/// The words for an md1 card that md-codec does not read because money sent to its
/// wallet can never be spent; `None` for every other card.
pub fn not_read_as_unspendable(strings: &[&str]) -> Option<Words> {
    read_policy(strings).err().as_ref().and_then(unspendable)
}

/// The words for an md1 card that is no backup whatever key cards go with it: the
/// verdict that [`judge_set`] gives on it alone.
pub fn no_backup_alone(strings: &[&str]) -> Option<Words> {
    match read_policy(strings) {
        Ok(policy) => no_wallet(&policy).ok().flatten(),
        Err(e) => unspendable(&e),
    }
}

pub(crate) fn unspendable(e: &md_codec::Error) -> Option<Words> {
    matches!(e, md_codec::Error::MultisigKeyCount { .. }).then(|| no_backup(&e.to_string()))
}

/// The words for an md1 card from whose keys md restores no wallet ([`bad_keys`]).
pub fn fault_in_keys(strings: &[&str]) -> Option<Words> {
    let opts = md_codec::decode::DecodeOpts::partial();
    let d = match strings {
        [one] => md_codec::decode_md1_string_with_opts(one, opts),
        _ => md_codec::reassemble_with_opts(strings, opts),
    };
    bad_keys(&d.ok()?)
}

/// What is wrong with the keys that a card has: two of them give one public key at the
/// same address, so whoever holds it holds two of the seats; one placeholder stands in
/// two places; or two are one extended key at two branches, which is a good wallet that
/// md1 cannot hold (R-N1d of descriptor-mnemonic). `None` for a card without keys.
fn bad_keys(d: &Descriptor) -> Option<Words> {
    if let Err(e) = md_codec::validate::validate_no_duplicate_key_slots(d) {
        return Some(no_backup(&e.to_string()));
    }
    let keys = d.tlv.pubkeys.as_deref().unwrap_or_default();
    keys.first()?;
    if let Some(i) = repeated_place(d) {
        return Some(no_backup_but(
            &format!("the policy uses key @{i} in more than one place"),
            KEY_IN_TWO_PLACES,
        ));
    }
    let twins = |(n, (_, key)): (usize, &(u8, md_codec::AccountKey))| {
        let twin = keys[n + 1..]
            .iter()
            .find(|(_, other)| other.key == key.key)?;
        Some((keys[n].0, twin.0))
    };
    let (a, b) = keys.iter().enumerate().find_map(twins)?;
    // The text says that the wallet is good, so its policy must be.
    md_codec::policy_shape::policy_type_checks(d).then(|| {
        let fact = format!("its keys {}", two_branches(d, a, b));
        no_backup_but(&fact, &keep_the_text(d))
    })
}

/// `@0 and @1 are one extended public key at two branches, ...`.
fn two_branches(d: &Descriptor, a: u8, b: u8) -> String {
    let steps = |slot| {
        let path = path_of(d, slot);
        let mark = |hardened| if hardened { "h" } else { "" };
        let wildcard = format!("*{}", mark(path.wildcard_hardened));
        match &path.multipath {
            None => wildcard,
            Some(all) => {
                let one = |a: &Alternative| format!("{}{}", a.value, mark(a.hardened));
                let all: Vec<String> = all.iter().map(one).collect();
                format!("<{}>/{wildcard}", all.join(";"))
            }
        }
    };
    format!(
        "@{a} and @{b} are one extended public key at two branches, {} and {}, and no md1 card \
         can hold such a wallet",
        steps(a),
        steps(b)
    )
}

fn path_of(d: &Descriptor, slot: u8) -> &UseSitePath {
    let mut own = d.tlv.use_site_path_overrides.iter().flatten();
    own.find(|(i, _)| *i == slot)
        .map_or(&d.use_site_path, |(_, path)| path)
}

/// What to do for a good wallet that md1 cannot hold. `me sysw pack --as descriptor` is
/// named only where it takes the wallet: one sortedmulti, each key at `<i;i+1>/*` or `/*`.
fn keep_the_text(d: &Descriptor) -> String {
    let below = |node: &Node| match &node.body {
        Body::Children(children) => children.first().map(|c| c.tag),
        _ => None,
    };
    let sorted = match (&d.tree.tag, &d.tree.body) {
        (Tag::Wsh, _) => below(&d.tree) == Some(Tag::SortedMulti),
        (Tag::Sh, Body::Children(children)) => children.first().is_some_and(|c| {
            c.tag == Tag::SortedMulti || (c.tag == Tag::Wsh && below(c) == Some(Tag::SortedMulti))
        }),
        _ => false,
    };
    let plain = |slot| {
        let path = path_of(d, slot);
        !path.wildcard_hardened
            && path.multipath.as_ref().is_none_or(|all| {
                all.len() == 2
                    && !all[0].hardened
                    && !all[1].hardened
                    && all[1].value == all[0].value.wrapping_add(1)
            })
    };
    let pack = if sorted && (0..d.n).all(plain) {
        " `me sysw pack --as descriptor` makes a payload from that text."
    } else {
        ""
    };
    format!(
        "The wallet itself is good. Keep its descriptor text, as the wallet software exports it, \
         whole and with its `#` checksum; and keep this card until you have that text.{pack}"
    )
}

/// The words for `n` different md1 cards. No flag lifts the refusal.
fn several(n: usize) -> Words {
    let once = "run me bundle once for each md1 card, with that wallet's own mk1 cards.";
    Words {
        refusal: format!(
            "there are {n} md1 cards, so these are cards of {n} wallets or of one wallet written \
             in several ways, and me can tell only for one wallet at a time whether a backup is \
             whole. Nothing was written. Change no card: {once}"
        ),
        warning: format!(
            "there are {n} md1 cards, so their key cards (mk1) were not compared with them, and \
             nothing here says that a backup is whole. To check that, {once}"
        ),
    }
}

/// Keys are missing: `keys` as [`name_keys`] writes them. `partial`: the md1 card
/// has some of its keys.
fn lacks(keys: &str, partial: bool) -> Verdict {
    let (fact, remedy, add) = if partial {
        let fact = format!(
            "the md1 card has some of its keys but not {keys}, and md puts no mk1 card into such \
             an md1"
        );
        (fact, PARTIAL, PARTIAL)
    } else {
        (format!("no mk1 card is given for {keys}"), ADD, WHOLE)
    };
    let warning = format!(
        "WARNING — {fact}, so the wallet cannot be restored from these plates alone. {add}\n"
    );
    Verdict::Incomplete(Words {
        refusal: words(&Why::one(fact, remedy)).refusal,
        warning,
    })
}

/// What is wrong, and what to do.
struct Why {
    facts: Vec<String>,
    remedies: Vec<Cow<'static, str>>,
}

impl Why {
    fn one(fact: String, remedy: &'static str) -> Self {
        Why {
            facts: vec![fact],
            remedies: vec![remedy.into()],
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
const PARTIAL: &str = "For the whole backup, make the md1 card again with the keys of all its \
    signers; or make it with no keys, and then an mk1 card of every key for the new md1.";
const OTHER_WALLET: &str = "Leave out a card of another wallet: run this once for each wallet, \
    with its own md1 and mk1 cards.";

const ONE_KEY: &str = "Every key of a wallet is a different one. If this is one card made twice, \
    give it once. Else export the right key for the wrong card and make that mk1 card again from it.";

fn words(why: &Why) -> Words {
    let what = format!(
        "the md1 card and the mk1 cards do not restore a wallet together: {}.",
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
                    .map(|(_, key)| key.key),
                either_network: left_out && no_card && path.components.len() > 1,
            }
        })
        .collect())
}

/// The words for an md1 card that md restores no wallet from, whatever cards are
/// given: its policy fails md's rules, its keys do ([`bad_keys`]), or it has all its
/// keys and gives no address.
fn no_wallet(d: &Descriptor) -> Result<Option<Words>, md_codec::Error> {
    // This comes first: md-codec stops the program when it derives from some of the
    // policies that fail here.
    let why = if !md_codec::policy_shape::policy_type_checks(d) {
        "it fails a miniscript type, timelock or size rule, or has a taproot leaf that can never \
         be satisfied"
            .to_string()
    } else if let Some(words) = bad_keys(d) {
        return Ok(Some(words));
    } else {
        let keys = md_codec::canonicalize::expand_per_at_n(d)?;
        let has = |i: u8| d.tlv.pubkeys.iter().flatten().any(|(j, _)| *j == i);
        // The answer does not depend on the network, and the md1 does not name one.
        let first = || d.derive_address(0, 0, bitcoin::Network::Bitcoin);
        match keys.iter().all(|k| has(k.idx)).then(first) {
            Some(Err(e)) => format!("no address can be derived from its keys ({e})"),
            _ => return Ok(None),
        }
    };
    Ok(Some(no_backup(&why)))
}

/// An md1 card that no wallet is restored from, for the reason `why`.
fn no_backup(why: &str) -> Words {
    let todo = "Send no money to this wallet; if it holds some, keep this card and every seed. \
                For a wallet that can be restored, write the policy without this fault, and make \
                a new md1 card and then every mk1 card for it.";
    no_backup_but(why, todo)
}

/// The same with its own advice.
fn no_backup_but(why: &str, todo: &str) -> Words {
    let what = format!("this md1 card is no backup, because md restores no wallet from it: {why}.");
    Words {
        refusal: format!(
            "{what} Nothing was written. {todo} {} does not lift this.",
            crate::coin_type::FLAG
        ),
        warning: format!("{what} {todo}"),
    }
}

/// md's checks, in md's order.
fn judge(d: &Descriptor, cards: &[Card]) -> Result<Judged, md_codec::Error> {
    if let Some(words) = no_wallet(d)? {
        return Ok(Verdict::Conflict(words).into());
    }
    let test = cards.iter().any(|c| c.test);
    let slots = &slots(d, test, cards.is_empty())?[..];
    let cards = &cards.iter().collect::<Vec<_>>()[..];
    let conflict = |why| Ok(Verdict::Conflict(words(&why)).into());
    let keyed = slots.iter().any(|s| s.key.is_some());
    let first = if keyed { None } else { repeated_key(d, slots) };
    if let Some(why) = first
        .or_else(|| networks(cards))
        .or_else(|| card_pair(cards, slots.len()))
    {
        return conflict(why);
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
        // A card that fits a slot stays over by chance: another could as well.
        let chance = |card: &&&Card| slots.iter().any(|s| s.fits(card));
        return conflict(
            if cards.len() > slots.len() && over.iter().any(|c| chance(&c)) {
                ties::too_many(slots.len(), cards)
            } else {
                no_place(empty, over, keyed)
            },
        );
    }
    let lacks = |keys: &str, partial| {
        Ok(Judged {
            verdict: lacks(keys, partial),
            notes: ties::different_wallets(cards).into_iter().collect(),
        })
    };
    if keyed {
        // md takes no card with it: only the md1's own keys count.
        let none: Vec<&Slot> = slots.iter().filter(|s| s.key.is_none()).collect();
        return if none.is_empty() {
            Ok(Judged {
                verdict: Verdict::Whole,
                notes: notes::of_keyed(d, cards)?,
            })
        } else {
            lacks(&name_keys(&none, none.len()), true)
        };
    }
    if empty.is_empty() {
        let way = match one_wallet(d, slots, cards, &fits, true)? {
            Ok(way) => way,
            Err(why) => return conflict(why),
        };
        return match notes::of_seated(d, cards, &way)? {
            Ok(notes) => Ok(Judged {
                verdict: Verdict::Whole,
                notes,
            }),
            Err(why) => conflict(why),
        };
    }
    // Would md seat the set once a card is there for each key without one? Else
    // more cards do not help, and the md1 must be made again.
    let blanks: Vec<Card> = empty.iter().map(|s| Card::blank(s, test)).collect();
    let full: Vec<&Card> = cards.iter().copied().chain(&blanks).collect();
    let fits: Vec<Vec<usize>> = slots
        .iter()
        .map(|s| (0..full.len()).filter(|c| s.fits(full[*c])).collect())
        .collect();
    if let Err(why) = one_wallet(d, slots, &full, &fits, false)? {
        return conflict(why);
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
    lacks(&name_keys(&can, empty.len()), false)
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

/// `@0, @1`.
fn at_list(slots: &[u8]) -> String {
    let list: Vec<String> = slots.iter().map(|i| format!("@{i}")).collect();
    list.join(", ")
}

const KEY_IN_TWO_PLACES: &str = "For a new wallet, give each place its own key (another account \
    of the same signer will do) and make the md1 card and every mk1 card again. For a wallet that \
    exists, keep the descriptor that the wallet software exports: these cards do not restore it.";

/// The first placeholder that stands in more than one place of the policy.
fn repeated_place(d: &Descriptor) -> Option<u8> {
    let mut uses = BTreeMap::new();
    count_uses(&d.tree, &mut uses);
    uses.into_iter().find(|(_, n)| *n > 1).map(|(i, _)| i)
}

/// A policy that no set of cards fills: one placeholder in two places, or two
/// slots with one fingerprint and path.
fn repeated_key(d: &Descriptor, slots: &[Slot]) -> Option<Why> {
    if let Some(i) = repeated_place(d) {
        return Some(Why::one(
            format!(
                "the policy uses key @{i} in more than one place, and md puts no mk1 card into \
                 such a policy"
            ),
            KEY_IN_TWO_PLACES,
        ));
    }
    // Every two slots of one fingerprint and path, in slot order.
    let pairs = || {
        slots.iter().enumerate().flat_map(|(n, a)| {
            let later = slots[n + 1..].iter().filter(|b| {
                a.fingerprint.is_some() && a.fingerprint == b.fingerprint && a.path == b.path
            });
            later.map(move |b| (a, b))
        })
    };
    // One key at steps that do not meet: any 65 bytes stand for it here.
    let at = |slot: &Slot| KeyAtSteps::on_card([0; 65], path_of(d, slot.index));
    // Two that meet are one key in two seats, wherever they stand.
    if let Some((a, b)) = pairs().find(|(a, b)| at(a).same_key_as(&at(b))) {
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
    let (a, b) = pairs().next()?;
    Some(Why {
        facts: vec![two_branches(d, a.index, b.index)],
        remedies: vec![keep_the_text(d).into()],
    })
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

/// Two cards that cannot stand in one wallet. Among more cards than `places`, one key on
/// two cards that name different wallets is no such fault: each can be right, and
/// [`ties::too_many`] lists them by wallet.
fn card_pair(cards: &[&Card], places: usize) -> Option<Why> {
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
    let parted = |a, b| cards.len() > places && ties::part(a, b);
    let (a, b) = pairs().find(|(a, b)| a.key == b.key && !parted(a, b))?;
    Some(Why::one(
        format!("{} and {} hold the same key", a.name(), b.name()),
        ONE_KEY,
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
        why.remedies.push(MISMATCH.into());
    } else if !missing {
        why.remedies.push(OTHER_WALLET.into());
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

/// The cards seat; every way to seat them must be the same wallet or, for a `whole`
/// set, the cards must name the wallet of one. md must be able to derive its first
/// address. A set that lacks cards and has a tied one can still get such a name.
fn one_wallet(
    d: &Descriptor,
    slots: &[Slot],
    cards: &[&Card],
    fits: &[Vec<usize>],
    whole: bool,
) -> Result<Result<Vec<usize>, Why>, md_codec::Error> {
    let mut found = Vec::new();
    ways(fits, &mut Vec::new(), &mut found);
    let mut open = found.len() > MOST_WAYS;
    if !open && found.len() > 1 {
        let made: Vec<Descriptor> = found.iter().map(|way| seated(d, cards, way)).collect();
        let first = compared(&made[0])?;
        for other in &made[1..] {
            if compared(other)? != first {
                open = true;
                break;
            }
        }
        if open && whole {
            match ties::choose(&made, cards) {
                ties::Named::Ways(stay) => {
                    found = stay.into_iter().map(|w| found[w].clone()).collect();
                    open = false;
                }
                ties::Named::None => return Ok(Err(ties::no_way_named(found.len(), cards))),
                ties::Named::Open => {}
            }
        } else if open {
            open = !ties::any(cards);
        }
    }
    if open {
        let alike = slots.iter().zip(fits).filter(|(_, f)| f.len() > 1);
        let alike: Vec<u8> = alike.map(|(s, _)| s.index).collect();
        return Ok(Err(Why::one(
            format!(
                "the md1 card names no fingerprint for the keys {}, so an mk1 card fits more than \
                 one of them, and another order of the keys can be another wallet",
                at_list(&alike)
            ),
            "Make the md1 card again with the fingerprint of every key (md encode --fingerprint), \
             and then every mk1 card for the new md1, each with its fingerprint.",
        )));
    }
    seated(d, cards, &found[0]).derive_address(0, 0, network(cards))?;
    // Of ways that are one wallet, md takes the first by the cards' set ids.
    let way = found
        .into_iter()
        .min_by_key(|way| way.iter().map(|c| &cards[*c].set).collect::<Vec<_>>())
        .expect("every slot has a card");
    let wallet = seated(d, cards, &way);
    Ok(match md_codec::same_key::same_key_slots(&wallet) {
        None => Ok(way),
        Some((a, b)) => {
            let name = |slot: u8| cards[way[usize::from(slot)]].name();
            Err(Why::one(
                format!(
                    "{} and {} give the same key at the same address",
                    name(a),
                    name(b)
                ),
                ONE_KEY,
            ))
        }
    })
}

fn network(cards: &[&Card]) -> bitcoin::Network {
    if cards.iter().any(|c| c.test) {
        bitcoin::Network::Testnet
    } else {
        bitcoin::Network::Bitcoin
    }
}

/// The policy with the cards' keys in its slots, as md composes it.
fn seated(d: &Descriptor, cards: &[&Card], way: &[usize]) -> Descriptor {
    let mut out = d.clone();
    let at = || (0u8..).zip(way.iter().map(|c| cards[*c]));
    out.tlv.pubkeys = Some(
        at().map(|(i, c)| (i, md_codec::AccountKey::with_unknown_parent(c.key)))
            .collect(),
    );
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
    let keys = d
        .tlv
        .pubkeys
        .iter()
        .flatten()
        .map(|(i, k)| (*i, k.key))
        .collect();
    sort(&mut d.tree, &keys);
    md_codec::encode::encode_payload_unadmitted(&d)
}
