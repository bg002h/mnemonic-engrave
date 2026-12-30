//! §6.4 — the LF section encoding. Used identically for the public and the
//! encrypted section; the `1..1024` cap is over the TOTAL across both, enforced by
//! the caller.

use zeroize::Zeroizing;

/// Set above the most records a byte-legal payload can hold, so that only the
/// byte cap refuses a real wallet. The shortest record that classifies is 16
/// bytes, so one 8191-byte section holds at most 481 records and two sections
/// at most 962; 1024 is the smallest power of two above that. The count cap
/// is a guard on the record count only. (Earlier drafts capped this
/// at 7 and then 24, both too small for real multisig wallets.)
pub const MAX_RECORDS: usize = 1024;
pub const MAX_RECORD_LEN: usize = 512;

#[derive(Debug, PartialEq, Eq)]
pub enum ContainerError {
    RecordCount(usize),
    RecordTooLong {
        index: usize,
        len: usize,
    },
    StoredCr {
        index: usize,
    },
    EmbeddedSeparator {
        index: usize,
        ch: char,
    },
    /// A section that is not UTF-8 (read side only: `open`).
    NotUtf8,
}

impl std::fmt::Display for ContainerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContainerError::RecordCount(n) => write!(
                f,
                "{n} records; one payload holds at most {MAX_RECORDS}. Seal the records as two or more payloads (split the input file and run `me seal` on each part)"
            ),
            ContainerError::RecordTooLong { index, len } => write!(
                f,
                "record {index} is {len} bytes; must be 1..={MAX_RECORD_LEN}"
            ),
            ContainerError::StoredCr { index } => write!(f, "record {index} contains a carriage return (CR); a stored section cannot contain CR"),
            ContainerError::EmbeddedSeparator { index, ch: '\r' } => write!(
                f,
                "record {index} contains a carriage return (CR); only one CR directly before a line end is removed"
            ),
            ContainerError::EmbeddedSeparator { index, ch } => write!(
                f,
                "record {index} contains {ch:?}, which is the record separator"
            ),
            ContainerError::NotUtf8 => write!(f, "section is not valid UTF-8"),
        }
    }
}
impl std::error::Error for ContainerError {}

/// Trim ONCE, then validate and encode the SAME trimmed form. Validating one
/// string and emitting another is how a trailing space survives to the device,
/// where `codex32.inputChar` has no mapping for `0x20`.
pub fn encode_section(records: &[String]) -> Result<Zeroizing<String>, ContainerError> {
    if records.is_empty() || records.len() > MAX_RECORDS {
        return Err(ContainerError::RecordCount(records.len()));
    }
    // §6.4: "No CR. A 0x0D anywhere is a malformed bundle. The bundle never
    // carries one. `me seal` reads its input records as §6j J4 says: one CR
    // before each LF is removed first, so a CRLF file seals; a CR anywhere else
    // in a record is refused." `\r` is `char::is_whitespace`, so trimming FIRST
    // would silently normalise a trailing CR away instead of refusing it. Scan
    // the UNTRIMMED records before trimming.
    for (i, r) in records.iter().enumerate() {
        if let Some(pos) = r.find('\r') {
            return Err(ContainerError::EmbeddedSeparator {
                index: i,
                ch: r[pos..].chars().next().unwrap(),
            });
        }
    }
    let trimmed: Vec<&str> = records.iter().map(|r| r.trim()).collect();
    for (i, r) in trimmed.iter().enumerate() {
        if r.is_empty() || r.len() > MAX_RECORD_LEN {
            return Err(ContainerError::RecordTooLong {
                index: i,
                len: r.len(),
            });
        }
        if let Some(pos) = r.find(['\n', '\r']) {
            return Err(ContainerError::EmbeddedSeparator {
                index: i,
                ch: r[pos..].chars().next().unwrap(),
            });
        }
    }
    Ok(Zeroizing::new(trimmed.join("\n")))
}

/// Writers and reader count the same records, including any v2 titles record.
pub(super) fn check_total(public: &[String], secret: &[String]) -> Result<(), ContainerError> {
    let total = public.len() + secret.len();
    if total > MAX_RECORDS {
        return Err(ContainerError::RecordCount(total));
    }
    Ok(())
}

/// The read side of [`encode_section`] (§6.4): LF-separated records, each 1 to
/// [`MAX_RECORD_LEN`] bytes with no CR. An empty section holds no records (the
/// public section of a payload that has none). Check each section before
/// splitting it. The caller also checks the combined count.
pub fn decode_section(bytes: &[u8]) -> Result<Vec<String>, ContainerError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    // Match SeedHammer seal.SplitSection, including public-only payloads.
    let n = 1 + bytes.iter().filter(|&&b| b == b'\n').count();
    if n > MAX_RECORDS {
        return Err(ContainerError::RecordCount(n));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| ContainerError::NotUtf8)?;
    let records: Vec<String> = text.split('\n').map(str::to_string).collect();
    for (i, r) in records.iter().enumerate() {
        if r.contains('\r') {
            return Err(ContainerError::StoredCr { index: i });
        }
        if r.is_empty() || r.len() > MAX_RECORD_LEN {
            return Err(ContainerError::RecordTooLong {
                index: i,
                len: r.len(),
            });
        }
    }
    Ok(records)
}

#[test]
fn container_cr_never_claims_input_normalization() {
    let e = decode_section(b"first\nsecond\r").unwrap_err();
    assert_eq!(
        e.to_string(),
        "record 1 contains a carriage return (CR); a stored section cannot contain CR"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk";
    const B: &str = "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax";

    #[test]
    fn joins_with_lf_and_no_trailing_lf() {
        let out = encode_section(&[A.into(), B.into()]).unwrap();
        assert_eq!(*out, format!("{A}\n{B}"));
        assert!(!out.ends_with('\n'));
    }

    /// Validate-one-form-emit-another is the defect shape behind the round-3
    /// Critical. These must be byte-identical.
    #[test]
    fn surrounding_whitespace_does_not_change_the_encoding() {
        assert_eq!(
            *encode_section(&[A.into(), B.into()]).unwrap(),
            *encode_section(&[format!("  {A}  "), format!("\t{B}\n")]).unwrap()
        );
    }

    #[test]
    fn refuses_bad_record_counts() {
        assert!(matches!(
            encode_section(&[]),
            Err(ContainerError::RecordCount(0))
        ));
        let many: Vec<String> = std::iter::repeat_n(A.to_string(), MAX_RECORDS + 1).collect();
        assert!(matches!(
            encode_section(&many),
            Err(ContainerError::RecordCount(n)) if n == MAX_RECORDS + 1
        ));
        let ok: Vec<String> = std::iter::repeat_n(A.to_string(), MAX_RECORDS).collect();
        assert!(encode_section(&ok).is_ok(), "{MAX_RECORDS} is legal");
    }

    // Both writers check the byte budget first. Check their shared count
    // rule directly, since valid cards cannot fill that many slots.
    #[test]
    fn total_counts_each_section_once() {
        let records = vec![String::new(); MAX_RECORDS + 1];
        let (public, secret) = records.split_at(5);
        assert_eq!(check_total(public, &secret[..secret.len() - 1]), Ok(()));
        assert_eq!(
            check_total(public, secret),
            Err(ContainerError::RecordCount(MAX_RECORDS + 1))
        );
    }

    #[test]
    fn refuses_embedded_separators_and_bad_lengths() {
        assert!(encode_section(&["".into()]).is_err());
        assert!(encode_section(&[format!("{A}\n{A}")]).is_err());
        assert!(encode_section(&[format!("{A}\r")]).is_err());
        assert!(matches!(
            encode_section(&[format!("md1{}", "q".repeat(600))]),
            Err(ContainerError::RecordTooLong { .. })
        ));
    }
}
