//! What md 0.27.0 prints about the cards of a set that it seats, in md's words and
//! order. md-cli is a program, so its lines stand here a second time; the tables of
//! `tests/bundle_notes.rs` hold md's own. [`no_key`] says where `me` differs.
//!
//! Not here: the lines that are not about the cards (the network of `--network`,
//! and that stdout is watch-only), and the chunk-set-id warning, which
//! `crate::csid_warn` prints for every run.

use super::{at_list, network, no_key, seated, Card};
use md_codec::origin_path::{OriginPath, PathDeclPaths};
use md_codec::Descriptor;

fn top4(id: &[u8; 16]) -> [u8; 4] {
    [id[0], id[1], id[2], id[3]]
}

/// The wallet md composes: the keys in their slots, and each path that the md1
/// card leaves out written as the script's standard one. With the slots that got
/// that path.
fn compose(d: &Descriptor, cards: &[&Card], way: &[usize]) -> (Descriptor, Vec<u8>) {
    let mut out = seated(d, cards, way);
    let mut filled = Vec::new();
    let Some(mut standard) = md_codec::canonical_origin::canonical_origin(&out.tree) else {
        return (out, filled);
    };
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
    for (i, path) in (0..n).zip(paths.iter_mut()) {
        let mut all = out.tlv.origin_path_overrides.iter().flatten();
        if path.components.is_empty() && !all.any(|(j, _)| *j == i) {
            *path = standard.clone();
            filled.push(i);
        }
    }
    if !filled.is_empty() {
        out.path_decl.paths = if paths.iter().all(|p| *p == paths[0]) {
            PathDeclPaths::Shared(paths[0].clone())
        } else {
            PathDeclPaths::Divergent(paths)
        };
    }
    (out, filled)
}

/// The lines for the seating `way`, each `note: ...` or `warning: ...`.
pub fn of_seated(
    d: &Descriptor,
    cards: &[&Card],
    way: &[usize],
) -> Result<Vec<String>, md_codec::Error> {
    let (wallet, filled) = compose(d, cards, way);
    let id = top4(md_codec::compute_wallet_policy_id(&wallet)?.as_bytes());
    let shape = top4(md_codec::compute_wallet_descriptor_template_id(d)?.as_bytes());
    let mut cards = cards.to_vec();
    cards.sort_by(|a, b| a.set.cmp(&b.set));
    let (confirmed, rest): (Vec<&Card>, Vec<_>) = cards.iter().partition(|c| c.stubs.contains(&id));
    let (shaped, strange): (Vec<&Card>, Vec<_>) =
        rest.into_iter().partition(|c| c.stubs.contains(&shape));
    let sets = |cards: &[&Card]| {
        let sets: Vec<&str> = cards.iter().map(|c| c.set.as_str()).collect();
        sets.join(", ")
    };
    let hex = |id: [u8; 4]| format!("{:08x}", u32::from_be_bytes(id));
    let mut out: Vec<String> = no_origin(&wallet).into_iter().collect();
    out.push(format!(
        "note: composed wallet id {} · policy shape id {}",
        hex(id),
        hex(shape)
    ));
    if !confirmed.is_empty() {
        out.push(format!(
            "note: {} card(s) WALLET-CONFIRMED — stub matches this exact composed wallet: {}",
            confirmed.len(),
            sets(&confirmed)
        ));
    }
    if !shaped.is_empty() {
        out.push(format!(
            "note: {} card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this \
             composed wallet; a card minted for a different wallet of the same shape would look \
             identical here: {}",
            shaped.len(),
            sets(&shaped)
        ));
    }
    out.extend(strange.iter().map(|card| {
        format!(
            "warning: card {}'s stub matches neither this policy's shape id nor the composed \
             wallet id — minted under different origin metadata (legitimate), or a different \
             wallet; verify address 0 before trusting.",
            card.set
        )
    }));
    out.push(format!(
        "note: address 0 (chain 0, index 0) is {} — compare against your wallet software before \
         trusting.",
        wallet
            .derive_address(0, 0, network(&cards))?
            .assume_checked()
    ));
    if let Some(first) = filled.first() {
        let path = match &wallet.path_decl.paths {
            PathDeclPaths::Shared(p) => p,
            PathDeclPaths::Divergent(v) => &v[usize::from(*first)],
        };
        let path = path.components.iter().fold("m".to_string(), |text, c| {
            format!("{text}/{}{}", c.value, if c.hardened { "'" } else { "" })
        });
        let slots = at_list(&filled);
        out.push(format!(
            "note: the policy card states no path for {slots}, so md wrote {path} for {slots}, the \
             standard one for this script type. Each seated key card states that path; if a key \
             was derived elsewhere, make its key card again with the right path, and make the \
             policy card again with each key's path written after its placeholder \
             (@N/PATH/<0;1>/*): this policy card seats a key card at {path} only."
        ));
    }
    out.extend(no_key::warnings(&wallet));
    Ok(out)
}

/// The lines for an md1 card with all its keys, which md reads without mk1 cards.
pub fn of_keyed(d: &Descriptor) -> Vec<String> {
    no_origin(d)
        .into_iter()
        .chain(no_key::warnings(d))
        .collect()
}

/// md's warning for keys whose path is not on the md1 card.
fn no_origin(d: &Descriptor) -> Option<String> {
    let mut idx = d.unresolved_origin_indices();
    if let Ok(keys) = md_codec::canonicalize::expand_per_at_n(d) {
        let bare = keys.iter().filter(|k| k.origin_path.components.is_empty());
        idx.extend(bare.map(|k| k.idx));
    }
    idx.sort_unstable();
    idx.dedup();
    (!idx.is_empty()).then(|| {
        format!(
            "warning: the origin path of {} is NOT on this card, and md does not guess it (it is \
             neither the master key nor assumed to be the standard path). A signer will not \
             recognise the key until the path it was derived at is supplied. Addresses do not \
             depend on the path.",
            at_list(&idx)
        )
    })
}
