//! The faults T1 to T5 of `SPEC_versioning_v0_1` in an `md1`, `mk1`, `mt1` or
//! `mr1` record, with the sentence each has (ruled 12-22: the commands of `me`
//! that write refuse them, `sysw show` names them).
//!
//! A string with whitespace, `-`, mixed case or a checksum that does not hold
//! as written has no fault here: it is refused or read as it was before. A set
//! fault is seen only when the whole set is there.

use std::collections::BTreeMap;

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
    mr_set_faults(&lower, &mut found);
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

/// The faults an `md1` or `mk1` card shows only when it is read whole.
fn card_faults(records: &[String], found: &mut BTreeMap<usize, String>) {
    for card in record::mdmk_cards(records) {
        if card.members.iter().any(|(m, _)| found.contains_key(m)) {
            continue;
        }
        if let Some(sentence) = record::unread_sentence(records, card.members[0].0) {
            for (m, _) in card.members {
                found.insert(m, sentence.clone());
            }
        }
    }
}

/// The `mr1` sets whose content has another version, one chunk-set id at a
/// time, so that one broken set does not hide another.
fn mr_set_faults(records: &[String], found: &mut BTreeMap<usize, String>) {
    let mut sets: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, s) in records.iter().enumerate() {
        if !mr::is_candidate(s) {
            continue;
        }
        if let Ok(mr::MrString { chunk: Some(c) }) = mr::check_string(s) {
            sets.entry(c.csid).or_default().push(i);
        }
    }
    for members in sets.into_values() {
        let alone: Vec<String> = records
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if members.contains(&i) {
                    s.clone()
                } else {
                    String::new()
                }
            })
            .collect();
        let Err(mr::Refusal {
            detail: mr::Detail::ContentVersion { got, .. },
            ..
        }) = mr::check_sets(&alone)
        else {
            continue;
        };
        for i in members {
            found.insert(i, mr_content_version_sentence(got));
        }
    }
}
