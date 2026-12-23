//! The faults T1 to T5 of `SPEC_versioning_v0_1` in an `md1`, `mk1`, `mt1` or
//! `mr1` record, with the sentence each has (ruled 12-22: the commands of `me`
//! that write refuse them, `sysw show` names them).
//!
//! A string with whitespace, `-`, mixed case or a checksum that does not hold
//! as written has no fault here: it is refused or read as it was before. A set
//! fault is seen only when the whole set is there.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::sysw::{mr, record};

/// One record with a fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Position in the list as given, from 0.
    pub record: usize,
    /// The codec's sentence.
    pub sentence: String,
}

/// The sentence of an `mr1` set whose content has another version.
pub fn mr_content_version_sentence(got: u8) -> String {
    format!("mr1: the strings say version 1 and their content says version {got}")
}

/// Every record with a fault, in record order. With `capitals` false a record
/// with a capital letter is left alone (for a command that refuses capitals by
/// their own text).
pub fn faults<S: AsRef<str>>(records: &[S], capitals: bool) -> Vec<Fault> {
    let lower: Vec<String> = records
        .iter()
        .map(|r| readable(r.as_ref(), capitals))
        .collect();
    let mut found: BTreeMap<usize, String> = BTreeMap::new();
    for (i, s) in lower.iter().enumerate() {
        if let Some(sentence) = string_fault(s) {
            found.insert(i, sentence);
        }
    }
    card_faults(&lower, &mut found);
    found
        .into_iter()
        .map(|(record, sentence)| Fault { record, sentence })
        .collect()
}

/// The record in lowercase, or empty when it is not in a form that is read.
fn readable(record: &str, capitals: bool) -> String {
    let t = record.trim();
    // Nothing else is copied: the other records may be secrets.
    let card = [b"md1", b"mk1", b"mt1", b"mr1"].iter().any(|hrp| {
        t.as_bytes()
            .get(..3)
            .is_some_and(|p| p.eq_ignore_ascii_case(*hrp))
    });
    if !card {
        return String::new();
    }
    let upper = t.chars().any(|c| c.is_ascii_uppercase());
    let mixed = upper && t.chars().any(|c| c.is_ascii_lowercase());
    if crate::validate::first_noncanonical(t).is_some() || mixed || (upper && !capitals) {
        return String::new();
    }
    t.to_ascii_lowercase()
}

/// The fault one string shows by itself: its version, or its `mk1` type.
fn string_fault(s: &str) -> Option<String> {
    if s.starts_with("md1") {
        match md_codec::decode_md1_string(s) {
            Err(e @ md_codec::Error::WireVersionMismatch { .. }) => Some(e.to_string()),
            _ => None,
        }
    } else if s.starts_with("mk1") {
        let d = mk_codec::string_layer::decode_string(s).ok()?;
        if d.corrections_applied != 0 {
            return None;
        }
        match mk_codec::decode(&[s]) {
            Err(
                e @ (mk_codec::Error::UnsupportedVersion(_)
                | mk_codec::Error::UnsupportedCardType(_)),
            ) => Some(e.to_string()),
            _ => None,
        }
    } else if s.starts_with("mt1") {
        let c = mt_codec::pipeline::check_string(s).ok()?;
        if c.corrected != 0 {
            return None;
        }
        c.unread_version().map(|e| e.to_string())
    } else if s.starts_with("mr1") {
        match mr::check_string(s) {
            // The version is the first data symbol, the fourth character.
            Err(mr::MrReason::Version) => {
                let n = s
                    .chars()
                    .nth(3)
                    .and_then(|c| "qpzry9x8gf2tvdw0s3jn54khce6mua7l".find(c))?;
                Some(format!(
                    "mr1 version {n} is not one this release reads (it reads 1)"
                ))
            }
            _ => None,
        }
    } else {
        None
    }
}

/// The most sets read whole for one chunk-set id. Above it, see [`choices`].
const MAX_CHOICES: usize = 256;

/// The faults a card shows only when it is read whole (`md1`, `mk1`, `mr1`).
///
/// The strings are grouped by chunk-set id and count, not by their place in the
/// list, and each different string counts once: a set is put together from one
/// string at each index, so a repeated string or another card with the same set
/// id cannot hide a set.
fn card_faults(records: &[String], found: &mut BTreeMap<usize, String>) {
    // Each different string, with every record that holds it.
    let mut copies: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut order: Vec<usize> = Vec::new();
    for (i, s) in records.iter().enumerate() {
        if s.is_empty() || found.contains_key(&i) {
            continue;
        }
        let held = copies.entry(s.as_str()).or_default();
        if held.is_empty() {
            order.push(i);
        }
        held.push(i);
    }
    // (hrp, chunk-set id, count) -> the different strings at each index.
    type Set<'a> = BTreeMap<u8, Vec<&'a str>>;
    let mut sets: BTreeMap<(char, u32, u8), Set<'_>> = BTreeMap::new();
    for i in order {
        let s = records[i].as_str();
        let chunk = if s.starts_with("mr1") {
            match mr::check_string(s) {
                Ok(mr::MrString { chunk: Some(c) }) => Some(('r', c.csid, c.count, c.index)),
                _ => None,
            }
        } else if s.starts_with("md1") || s.starts_with("mk1") {
            let card = record::mdmk_cards(std::slice::from_ref(&records[i])).pop();
            match card {
                Some(c) => match c.csid {
                    Some(csid) => Some((c.hrp, csid, c.count, c.members[0].1)),
                    // A card of one string is read on its own.
                    None => {
                        if let Some(sentence) = record::unread_in(c.hrp, false, &[s]) {
                            mark(found, &copies[s], &sentence);
                        }
                        None
                    }
                },
                None => None,
            }
        } else {
            None
        };
        if let Some((hrp, csid, count, index)) = chunk {
            if index < count {
                let at = sets.entry((hrp, csid, count)).or_default();
                at.entry(index).or_default().push(s);
            }
        }
    }
    for ((hrp, _, count), at) in sets {
        if at.len() < usize::from(count) {
            continue;
        }
        let at: Vec<Vec<&str>> = at.into_values().collect();
        let mut good: HashSet<&str> = HashSet::new();
        let mut faulty: Vec<(String, Vec<&str>)> = Vec::new();
        for set in choices(&at) {
            match set_fault(hrp, &set) {
                Some(sentence) => faulty.push((sentence, set)),
                None if reads_whole(hrp, &set) => good.extend(set),
                None => {}
            }
        }
        // R49: a string of a good card is never blamed for another set. A
        // stray gets its sentence from the set with the fewest other strays.
        faulty.sort_by_cached_key(|(_, set)| set.iter().filter(|s| !good.contains(*s)).count());
        let all_read = set_count(&at).is_some();
        for (sentence, set) in faulty {
            // Where not every set is read, a good card may be unseen, so only a
            // string that cannot be in one is blamed. An `mk1` set with a fault
            // has passed its card's hash. An `md1` or `mr1` content version is
            // set by the string at index 0; no other `md1` or `mr1` fault can
            // be laid on one string.
            let blamed = if all_read || hrp == 'k' {
                set.len()
            } else {
                usize::from(first_string_fault(hrp, &set))
            };
            for &s in set.iter().take(blamed) {
                if !good.contains(s) {
                    mark(found, &copies[s], &sentence);
                }
            }
        }
    }
}

/// The fault of one set of strings read as a card.
fn set_fault(hrp: char, set: &[&str]) -> Option<String> {
    if hrp != 'r' {
        return record::unread_in(hrp, true, set);
    }
    let owned: Vec<String> = set.iter().map(|s| s.to_string()).collect();
    match mr::check_sets(&owned) {
        Err(mr::Refusal {
            detail: mr::Detail::ContentVersion { got, .. },
            ..
        }) => Some(mr_content_version_sentence(got)),
        _ => None,
    }
}

/// Whether the set reads as a whole good card.
fn reads_whole(hrp: char, set: &[&str]) -> bool {
    match hrp {
        'r' => {
            let owned: Vec<String> = set.iter().map(|s| s.to_string()).collect();
            mr::check_sets(&owned).is_ok()
        }
        'k' => mk_codec::decode(set).is_ok(),
        _ => md_codec::chunk::reassemble_with_opts(set, md_codec::decode::DecodeOpts::partial())
            .is_ok(),
    }
}

/// Whether the fault of an `md1` or `mr1` set comes from its first string alone.
fn first_string_fault(hrp: char, set: &[&str]) -> bool {
    hrp == 'r'
        || matches!(
            md_codec::reassemble(set),
            Err(md_codec::Error::VersionDisagrees { .. })
        )
}

/// Give every one of `records` the sentence, unless it has one.
fn mark(found: &mut BTreeMap<usize, String>, records: &[usize], sentence: &str) {
    for &i in records {
        found.entry(i).or_insert_with(|| sentence.to_string());
    }
}

/// How many sets there are, when all of them are read.
fn set_count(at: &[Vec<&str>]) -> Option<usize> {
    at.iter()
        .try_fold(1usize, |n, v| n.checked_mul(v.len()))
        .filter(|&n| n <= MAX_CHOICES)
}

/// The sets that the strings at each index make: every choice of one string per
/// index, up to [`MAX_CHOICES`]. Above that the number grows too fast to read
/// them all, and only these are read: the k-th string at every index, and the
/// first set with one string changed.
fn choices<'a>(at: &[Vec<&'a str>]) -> Vec<Vec<&'a str>> {
    if let Some(n) = set_count(at) {
        return (0..n)
            .map(|mut k| {
                at.iter()
                    .map(|v| {
                        let s = v[k % v.len()];
                        k /= v.len();
                        s
                    })
                    .collect()
            })
            .collect();
    }
    let deepest = at.iter().map(Vec::len).max().unwrap_or(0);
    let mut sets: Vec<Vec<&str>> = (0..deepest)
        .map(|k| at.iter().map(|v| v[k.min(v.len() - 1)]).collect())
        .collect();
    let first: Vec<&str> = at.iter().map(|v| v[0]).collect();
    for (index, v) in at.iter().enumerate() {
        for s in &v[1..] {
            let mut set = first.clone();
            set[index] = s;
            sets.push(set);
        }
    }
    sets
}
