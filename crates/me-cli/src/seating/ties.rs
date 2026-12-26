//! What the cards say of the wallet that their keys make: a tied card names its wallet
//! by four bytes, the tie; an untied one names none. The rules and the sentences are
//! md's (SPEC_mk1_optional_wallet_tie v0.4, 5.1 to 5.4). What md refuses is no backup.

use super::{Card, Why};
use md_codec::Descriptor;
use std::collections::BTreeSet;

type Tie = [u8; 4];

fn hex(tie: Tie) -> String {
    format!("{:08x}", u32::from_be_bytes(tie))
}

fn list<T>(items: impl IntoIterator<Item = T>, text: impl Fn(T) -> String, by: &str) -> String {
    items.into_iter().map(text).collect::<Vec<_>>().join(by)
}

fn ties(card: &Card) -> String {
    list(&card.ties, |t| hex(*t), ", ")
}

/// md takes the cards by their set ids.
fn sorted<'a>(cards: &[&'a Card]) -> Vec<&'a Card> {
    let mut cards = cards.to_vec();
    cards.sort_by(|a, b| a.set.cmp(&b.set));
    cards
}

/// `<id> names <ties>; <id> names no wallet`.
fn facts(cards: &[&Card]) -> String {
    let one = |c: &Card| match c.ties[..] {
        [] => format!("{} names no wallet", c.set),
        _ => format!("{} names {}", c.set, ties(c)),
    };
    list(sorted(cards), one, "; ")
}

pub fn any(cards: &[&Card]) -> bool {
    cards.iter().any(|c| !c.ties.is_empty())
}

/// Whether two cards name different wallets, or only one of them names any.
pub fn part(a: &Card, b: &Card) -> bool {
    let both_untied = a.ties.is_empty() && b.ties.is_empty();
    !both_untied && !a.ties.iter().any(|t| b.ties.contains(t))
}

/// Of the ways to seat the cards that make different wallets, those that stay (V5).
pub enum Named {
    /// These make the one wallet that a card names, or all make one that none names.
    Ways(Vec<usize>),
    /// A card is tied, and none names the wallet of any way.
    None,
    /// No card is tied, or the cards name the wallets of more than one way.
    Open,
}

pub fn choose(made: &[Descriptor], cards: &[&Card]) -> Named {
    if !any(cards) {
        return Named::Open;
    }
    let ties: Result<Vec<Tie>, _> = made.iter().map(md_codec::compute_wallet_tie).collect();
    let Ok(ties) = ties else {
        return Named::Open;
    };
    let wallets: BTreeSet<Tie> = ties.iter().copied().collect();
    let named: Vec<&Tie> = wallets
        .iter()
        .filter(|t| cards.iter().any(|c| c.ties.contains(t)))
        .collect();
    match named[..] {
        [one] => Named::Ways((0..made.len()).filter(|w| ties[*w] == *one).collect()),
        [] if wallets.len() == 1 => Named::Ways((0..made.len()).collect()),
        [] => Named::None,
        _ => Named::Open,
    }
}

const NOT_THIS_WALLET: &str =
    "A card of another wallet may be among them: give only this wallet's \
    mk1 cards.";

/// V2 where the cards fit in `ways` ways: none makes a wallet that a card names.
pub fn no_way_named(ways: usize, cards: &[&Card]) -> Why {
    Why {
        facts: vec![format!(
            "in none of the {ways} orders in which they fit do the keys make a wallet that a key \
             card names: {}",
            facts(cards)
        )],
        remedies: vec![
            NOT_THIS_WALLET.into(),
            "If you know which place each card has, say it to md address with --seat; if the \
             wallet they then make is still named by no card, --accept-tie-mismatch goes with it. \
             Compare the first two addresses before you trust it."
                .into(),
        ],
    }
}

/// What md says of the cards in the wallet that they make, but for the address: V1 and
/// V3. The refusal of V2.
pub fn verdict(wallet: &Descriptor, cards: &[&Card]) -> Result<Result<Said, Why>, md_codec::Error> {
    let tie = md_codec::compute_wallet_tie(wallet)?;
    let (t, one) = (hex(tie), cards.len() == 1);
    if !any(cards) {
        let line = if one {
            "warning: the key card names no wallet, so nothing shows that it belongs to this \
             policy. Compare the first two addresses with ones you know before you trust it."
        } else {
            "warning: no key card names its wallet, so nothing shows that these keys belong \
             together. Compare the first two addresses with ones you know before you trust it."
        };
        return Ok(Ok(Said {
            lines: vec![line.to_string()],
            addresses: 2,
        }));
    }
    let cards = sorted(cards);
    let naming: Vec<&&Card> = cards.iter().filter(|c| c.ties.contains(&tie)).collect();
    if naming.is_empty() {
        return Ok(Err(Why {
            facts: vec![format!(
                "the keys make wallet {t}, and no key card names it: {}",
                facts(&cards)
            )],
            remedies: vec![
                NOT_THIS_WALLET.into(),
                "If you know that these keys belong together, give the cards to md address with \
                 --accept-tie-mismatch, and compare the first two addresses before you trust it."
                    .into(),
            ],
        }));
    }
    let ids = list(&naming, |c| c.set.clone(), ", ");
    let mut lines = vec![if one {
        format!("note: the key makes wallet {t}, and the key card names it: {ids}")
    } else {
        format!(
            "note: the keys make wallet {t}, and {} of {} key cards name it: {ids}",
            naming.len(),
            cards.len()
        )
    }];
    lines.extend(others(tie, &cards));
    // A card that names others asks for two: `multi` for `sortedmulti` can share address 0.
    let addresses = 1 + u32::from(cards.iter().any(|c| foreign(c, tie)));
    Ok(Ok(Said { lines, addresses }))
}

/// A tied card that does not name the wallet `tie`.
fn foreign(card: &Card, tie: Tie) -> bool {
    !card.ties.is_empty() && !card.ties.contains(&tie)
}

/// Lines on the cards, and how many addresses the holder is to compare.
pub struct Said {
    pub lines: Vec<String>,
    pub addresses: u32,
}

/// The lines for the cards of the wallet `tie` that do not name it. For an md1 with
/// all its keys, which decide there, they are the only ones on ties (V7).
pub fn others(tie: Tie, cards: &[&Card]) -> Vec<String> {
    let cards = sorted(cards);
    let untied = cards.iter().filter(|c| c.ties.is_empty()).map(|c| {
        format!(
            "note: key card {} names no wallet; its key is one of this wallet's",
            c.set
        )
    });
    let others = cards.iter().filter(|c| foreign(c, tie)).map(|c| {
        format!(
            "warning: key card {} names another wallet ({}), not the one that these keys make. \
             That is right only if its key is also used in wallet {}. Compare the first two \
             addresses with ones you know before you trust it.",
            c.set,
            ties(c),
            hex(tie)
        )
    });
    untied.chain(others).collect()
}

/// N1: a key is missing, and two tied cards have no wallet in common.
pub fn different_wallets(cards: &[&Card]) -> Option<String> {
    let mut tied = sorted(cards);
    tied.retain(|c| !c.ties.is_empty());
    tied.iter().enumerate().find_map(|(i, a)| {
        let b = tied[i + 1..].iter().find(|b| part(a, b))?;
        Some(format!(
            "note: key cards {} and {} name different wallets",
            a.set, b.set
        ))
    })
}

/// X1 to X3: more cards than places, and it is chance which of them stay over. So none
/// is picked: they are listed by the wallet they name, in the order given.
pub fn too_many(places: usize, cards: &[&Card]) -> Why {
    let sets =
        |of: &dyn Fn(&Card) -> bool| list(cards.iter().filter(|c| of(c)), |c| c.set.clone(), ", ");
    let wallets: BTreeSet<Tie> = cards.iter().flat_map(|c| c.ties.clone()).collect();
    let mut groups: Vec<String> = wallets
        .iter()
        .map(|t| format!("{}: {}", hex(*t), sets(&|c| c.ties.contains(t))))
        .collect();
    if cards.iter().any(|c| c.ties.is_empty()) {
        groups.push(format!("none: {}", sets(&|c| c.ties.is_empty())));
    }
    let s = if places == 1 { "" } else { "s" };
    Why {
        facts: vec![format!(
            "{} key cards for {places} place{s}. By the wallet they name: {}",
            cards.len(),
            groups.join("; ")
        )],
        remedies: vec![if wallets.is_empty() {
            format!(
                "None names its wallet, so me cannot tell which belong together. If you know an \
             address of the wallet and have one of its seeds, let mnemonic restore search: give it \
             the seed with --from, each other key card once with --cosigner, and \
             --search-cosigner-subset and --search-address. Without a seed, try {places} \
             card{s} at a time and compare the first two addresses with ones you know."
            )
        } else {
            format!(
                "Give the cards of one wallet. A wallet made after its cards were cut can need cards \
             from another group: if a group has fewer than {places} card{s}, try it with cards \
             of the others."
            )
        }
        .into()],
    }
}
