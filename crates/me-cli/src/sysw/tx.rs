//! Minimal structural parser for a serialized Bitcoin transaction, and its
//! txid.
//!
//! Exists for TWO consumers, both in this container's mt handling:
//!
//! 1. `[mt-decode]` confirmation (`sysw::mt`): an `mt1` chunk set reassembles
//!    to bytes with **no semantic decoder of its own** — any complete set of
//!    BCH-valid strings "decodes", which is exactly the entropy-smuggling
//!    channel `[mdmk-decode]` closes for md/mk with their real decoders. The
//!    semantic arbiter mt has is this: the bytes must parse as a transaction,
//!    and the set's 20-bit `chunk_set_id` must equal the top 20 bits of the
//!    parsed transaction's display wtxid (SPEC_mt_v0_1 §10.13 c). A wrapped
//!    32-byte seed fails the parse; a forged transaction with a random header
//!    fails the wtxid binding at 1 in 2^20.
//!
//! 2. The `tx:` record class (`sysw::record::TX_PREFIX`): a raw signed
//!    transaction delivered for QR engraving. Classification requires the body
//!    to parse, so a payload cannot smuggle arbitrary bytes under the prefix.
//!
//! This is a STRUCTURAL parser only. It checks the serialization shape —
//! version, inputs, outputs, optional BIP-144 witness section, locktime,
//! nothing trailing — and computes the txid over the witness-stripped form
//! and the wtxid over every byte.
//! It validates no script, checks no signature, and does not judge whether
//! the transaction is signed; `mt` owns those refusals at encode time.
//!
//! The Go port is `seedhammer.com/mt`'s `ParseTx`; the two are bound by the
//! vectors in `mt-codec/src/test_vectors/mt1_v1.json`, whose `raw_hex`/`txid`
//! pairs were produced by a real node.

use super::script::{self, Rules};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// What a structural parse learns. Everything a review screen needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxSummary {
    /// The txid in DISPLAY form: byte-reversed, lowercase hex — the form a
    /// user reads.
    pub txid_display: String,
    /// The wtxid in the same form: the hash of every byte, the signatures
    /// included (BIP-141). `chunk_set_id` binds to it. It is the txid when no
    /// input has a witness.
    pub wtxid_display: String,
    /// Serialized length, witness included.
    pub size: usize,
    pub inputs: usize,
    pub outputs: usize,
    pub segwit: bool,
    /// **No input lacks a signature that can be seen to lack one**: the script it
    /// spends, where the input holds it, has all it asks for (`sysw::script`).
    /// False means the transaction cannot be broadcast, or that an input needs no
    /// signature and anyone can take its coin. True is not a proof that it can: no
    /// signature is verified, and an input in
    /// [`TxSummary::signature_count_unknown`] is not checked.
    ///
    /// This is the ONLY thing that separates a signature-stripped transaction
    /// from the honest one it was made from: stripping the witness is precisely
    /// the operation the txid is defined to ignore, so **both have the same
    /// txid**, and no carried identifier can tell them apart.
    ///
    /// The design this replaces carried a second identifier (a `wtxid`) to
    /// catch it, and could only catch the case where the carried wtxid was
    /// *inconsistent* with the body — an encoder bug. A body whose txid and
    /// wtxid were both recomputed from stripped bytes passed, and that document
    /// called the gap unclosable *"because it IS an honest witness-free
    /// transaction"*. **It is not.** An honest witness-free transaction is a
    /// legacy transaction, and a signed one has non-empty scriptSigs. This
    /// predicate catches both cases and carries no field at all.
    pub every_input_signed: bool,
    /// The INDICES of the inputs that are not fully signed. Empty exactly when
    /// [`TxSummary::every_input_signed`] is true.
    ///
    /// Carried rather than recomputed by the caller because a refusal that
    /// says only *"an input is unsigned"* sends the operator back to a wallet
    /// with nothing to look at.
    pub unsigned_inputs: Vec<usize>,
    /// The inputs with no scriptSig and no witness, each with the coin it spends (the
    /// txid as a user reads it, and the output). All are in
    /// [`TxSummary::unsigned_inputs`] until [`Parents::settle`] proves one an anchor.
    pub empty_inputs: Vec<(usize, String, u32)>,
    /// The inputs that a [`Parents`] proved to spend a pay-to-anchor output. They need
    /// no signature.
    pub anchor_inputs: Vec<usize>,
    /// The outputs that are pay-to-anchor.
    pub anchor_outputs: Vec<u32>,
    /// Inputs that are NOT CHECKED: they hold signatures, and the script that says
    /// what is needed is in the coin. `0 <signature>` is a finished 1-of-2 and a
    /// half-signed 2-of-2. The input, and the signatures it holds. None of them is in
    /// [`TxSummary::unsigned_inputs`]; a transaction with one is not called signed,
    /// and each gets a warning.
    pub signature_count_unknown: Vec<(usize, usize)>,
    /// The hash types other than SIGHASH_ALL that stand on a signature, each with
    /// its inputs. Taproot's default (64 bytes) is ALL. Such a signature does not
    /// fix the whole payment, and each type gets a warning.
    pub sighash_not_all: std::collections::BTreeMap<u8, Vec<usize>>,
}

impl TxSummary {
    /// The top 20 bits of the display wtxid — the value an `mt1` chunk set's
    /// `chunk_set_id` must carry. First five hex characters, read as a number,
    /// exactly as `mt-codec`'s `content_id_from_wtxid_display` reads them.
    pub fn chunk_set_id(&self) -> u32 {
        mt_codec::pipeline::content_id_from_wtxid_display(&self.wtxid_display)
            .expect("wtxid_display is 64 lowercase hex characters")
    }
}

/// The script of a pay-to-anchor output, `OP_1 <4e73>`, whose spend is empty (Bitcoin
/// Core `CScript::IsPayToAnchor`).
const PAY_TO_ANCHOR: [u8; 4] = [0x51, 0x02, 0x4e, 0x73];

/// The `parent:` records of a payload: transactions that made a coin which another one
/// in it spends. Nothing is cut from them.
///
/// The txid is the hash of a transaction without its witnesses, so these bytes prove the
/// script of the coin that an input names. That is the only way to tell the empty spend
/// of a pay-to-anchor output from an input that nobody signed.
#[derive(Debug, Default)]
pub struct Parents(Vec<(usize, TxSummary)>);

impl Parents {
    pub fn of(records: &[String]) -> Self {
        let parent = |r: &String| parent(&super::record::decode_body(r).ok()?).ok();
        Self(
            (0..)
                .zip(records)
                .filter(|(_, r)| r.starts_with(super::record::PARENT_PREFIX))
                .filter_map(|(i, r)| Some((i, parent(r)?)))
                .collect(),
        )
    }

    /// Take the inputs that spend a proven anchor out of the unsigned ones. Of two inputs
    /// that name one output only the first is: no node takes such a transaction. The
    /// answer is the `parent:` records that did it, by their index.
    pub fn settle(&self, t: &mut TxSummary) -> Vec<usize> {
        let mut used = vec![];
        let mut spent = std::collections::BTreeSet::new();
        for (input, txid, vout) in &t.empty_inputs {
            if !spent.insert((txid, vout)) {
                continue;
            }
            let made = |p: &TxSummary| p.txid_display == *txid && p.anchor_outputs.contains(vout);
            let Some((record, _)) = self.0.iter().find(|(_, p)| made(p)) else {
                continue;
            };
            used.push(*record);
            t.anchor_inputs.push(*input);
        }
        t.unsigned_inputs.retain(|i| !t.anchor_inputs.contains(i));
        t.every_input_signed = t.unsigned_inputs.is_empty();
        used
    }
}

/// Why the body of a `parent:` record is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentError {
    NotATransaction(TxError),
    /// It holds witnesses. The record goes without them: the txid does not cover them,
    /// and nothing here needs them.
    HoldsWitnesses,
}

/// Read the body of a `parent:` record. Whether it is signed is not asked.
pub fn parent(bytes: &[u8]) -> Result<TxSummary, ParentError> {
    match parse(bytes) {
        Err(e) => Err(ParentError::NotATransaction(e)),
        Ok(t) if t.segwit => Err(ParentError::HoldsWitnesses),
        Ok(t) => Ok(t),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxError {
    /// Ran out of bytes mid-field.
    Truncated,
    /// Parsed cleanly but bytes remain — this is not one transaction.
    TrailingBytes,
    /// A compactSize encoded non-canonically. Bitcoin Core's `ReadCompactSize`
    /// rejects these, so accepting one here would admit bytes no node would.
    NonCanonicalVarInt,
    /// Zero inputs. (A zero first varint is how the segwit marker is
    /// recognised; a zero input count WITH a valid marker is still refused.)
    NoInputs,
    NoOutputs,
    /// Marker byte 0x00 not followed by flag 0x01 (BIP-144).
    BadSegwitFlag,
    /// P5 M-6 — the segwit marker and flag are present, and EVERY witness stack
    /// is empty.
    ///
    /// Both this parser and the device's accepted that shape, and if every
    /// scriptSig is non-empty it also passed the signature predicate — so a QR
    /// plate could be cut, under a legend saying "raw signed bitcoin tx … then
    /// broadcast", for bytes **no node will accept**. Bitcoin Core's
    /// deserializer rejects it ("Superfluous witness record") and its legacy
    /// re-parse then fails on the 0x00 input count.
    ///
    /// A transaction that carries the marker is claiming witness data. If it
    /// has none, the honest serialization is the legacy one, without the
    /// marker.
    EmptyWitnessOnSegwitMarker,
    /// A declared length larger than the buffer could ever satisfy.
    LengthOverflow,
}

impl std::fmt::Display for TxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            TxError::Truncated => "transaction truncated",
            TxError::TrailingBytes => "trailing bytes after the transaction",
            TxError::NonCanonicalVarInt => "non-canonical compactSize",
            TxError::NoInputs => "transaction has no inputs",
            TxError::NoOutputs => "transaction has no outputs",
            TxError::BadSegwitFlag => "segwit marker without the 0x01 flag",
            TxError::EmptyWitnessOnSegwitMarker => "the segwit marker is set but every witness stack is empty; no node will accept these bytes",
            TxError::LengthOverflow => "declared length exceeds the data",
        };
        f.write_str(s)
    }
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], TxError> {
        // Checked against the REMAINDER, not `pos + n`, so a huge declared
        // length cannot wrap the addition.
        if n > self.buf.len() - self.pos {
            return Err(TxError::Truncated);
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, TxError> {
        Ok(self.take(1)?[0])
    }

    /// Bitcoin compactSize, canonical form required.
    fn varint(&mut self) -> Result<u64, TxError> {
        let first = self.u8()?;
        let v = match first {
            0..=0xFC => u64::from(first),
            0xFD => {
                let b = self.take(2)?;
                let v = u64::from(u16::from_le_bytes([b[0], b[1]]));
                if v < 0xFD {
                    return Err(TxError::NonCanonicalVarInt);
                }
                v
            }
            0xFE => {
                let b = self.take(4)?;
                let v = u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                if v <= u64::from(u16::MAX) {
                    return Err(TxError::NonCanonicalVarInt);
                }
                v
            }
            0xFF => {
                let b = self.take(8)?;
                let v = u64::from_le_bytes(b.try_into().unwrap());
                if v <= u64::from(u32::MAX) {
                    return Err(TxError::NonCanonicalVarInt);
                }
                v
            }
        };
        Ok(v)
    }

    /// A count that will drive a loop. Bounded by what the buffer could hold
    /// at ≥1 byte per element, so a hostile count cannot spin the parser.
    fn count(&mut self) -> Result<usize, TxError> {
        let v = self.varint()?;
        if v > (self.buf.len() - self.pos) as u64 {
            return Err(TxError::LengthOverflow);
        }
        Ok(v as usize)
    }

    /// A length-prefixed byte string (script, witness item). **Returns it**,
    /// because the signature predicate needs to know whether a scriptSig was
    /// empty and `()` cannot say.
    fn skip_bytes(&mut self) -> Result<&'a [u8], TxError> {
        let n = self.varint()?;
        if n > (self.buf.len() - self.pos) as u64 {
            return Err(TxError::LengthOverflow);
        }
        self.take(n as usize)
    }
}

/// The scriptSig of a nested segwit input: one push of a version 0 witness
/// program (BIP-141, "P2SH witness program"). It names the script and signs
/// nothing; the signature is in the witness.
fn is_nested_segwit_push(script_sig: &[u8]) -> bool {
    matches!(script_sig, [0x16, 0x00, 0x14, h @ ..] if h.len() == 20)
        || matches!(script_sig, [0x22, 0x00, 0x20, h @ ..] if h.len() == 32)
}

/// Whether an item has the shape of a DER signature and its hash type byte: 9 to
/// 73 bytes, `0x30`, then the length of what follows, less the hash type byte.
pub(super) fn is_signature(item: &[u8]) -> bool {
    (9..=73).contains(&item.len())
        && item[0] == 0x30
        && usize::from(item[1]) == item.len() - 3
        && !is_filled_with_zeros(item)
}

/// What a wallet puts in place of a signature to measure a transaction is mostly
/// zeros: 64 of them, or two numbers that are a one and 31 zeros (Bitcoin Core's
/// `DummySignatureCreator`). A signature has no such run.
fn is_filled_with_zeros(item: &[u8]) -> bool {
    item.windows(24).any(|run| run.iter().all(|b| *b == 0))
}

/// The hash type of a DER signature that is not SIGHASH_ALL. This asks for the two
/// numbers of the signature as well (BIP-66): a preimage of 32 bytes may begin like
/// a signature, and a warning about it would be false.
fn der_not_all(item: &[u8]) -> Option<u8> {
    let r = usize::from(*item.get(3)?);
    let s = usize::from(*item.get(5 + r)?);
    let whole = item[2] == 2 && item[4 + r] == 2 && item.len() == r + s + 7;
    let hash_type = item[item.len() - 1];
    (is_signature(item) && whole && hash_type != 1).then_some(hash_type)
}

/// The hash type of a taproot signature that is not SIGHASH_ALL or the default.
fn taproot_not_all(item: &[u8]) -> Option<u8> {
    let hash_type = *item.get(64)?;
    (is_taproot_signature(item) && hash_type != 1).then_some(hash_type)
}

/// Whether an item has the shape of a public key: 33 bytes from 02 or 03, or 65
/// bytes from 04.
pub(super) fn is_public_key(item: &[u8]) -> bool {
    matches!(
        (item.len(), item.first()),
        (33, Some(2 | 3)) | (65, Some(4))
    )
}

/// Whether an item has the shape of a taproot signature: 64 bytes, or 65 with one
/// of BIP-341's hash types at the end.
pub(super) fn is_taproot_signature(item: &[u8]) -> bool {
    let whole = match item.len() {
        64 => true,
        65 => matches!(item[64], 1..=3 | 0x81..=0x83),
        _ => false,
    };
    whole && !is_filled_with_zeros(item)
}

/// Whether an item reads from its first byte to its last as a script that checks
/// a signature: a public key (`21 02` or `21 03`) or the hash of one (`a9 14`, 20
/// bytes, `88`), and after it OP_CHECKSIG, OP_CHECKMULTISIG or their VERIFY forms.
/// It pushes only what the scripts of wallets push: numbers of up to 5 bytes, keys,
/// and digests of 20 or 32 bytes between a hash opcode and OP_EQUAL(VERIFY).
///
/// A transaction does not hold the coin it spends, and both a taproot signature and
/// a script without a signature are one item, so the bytes are all there is to go
/// by. One random signature in about 380 billion reads as such a script.
fn reads_as_key_script(item: &[u8]) -> bool {
    let (mut key, mut checked, mut hash_op) = (false, false, 0);
    let mut rest = item;
    while let [op, tail @ ..] = rest {
        let push = match op {
            1..=5 => usize::from(*op),
            20 | 32 if hash_op != 0 && matches!(tail.get(usize::from(*op)), Some(0x87 | 0x88)) => {
                key |= hash_op == 0xa9 && *op == 20 && tail[20] == 0x88;
                usize::from(*op)
            }
            33 if matches!(tail.first(), Some(2 | 3)) => {
                key = true;
                33
            }
            6..=0x4e | 0xba.. => return false,
            _ => 0,
        };
        if push > tail.len() {
            return false;
        }
        checked |= key && matches!(op, 0xac..=0xaf);
        hash_op = if matches!(op, 0xa6..=0xaa) { *op } else { 0 };
        rest = &tail[push..];
    }
    checked
}

/// Whether the last of `count` witness items is the control block of a taproot
/// script path (BIP-341): 33 bytes and 32 for each step. A leaf version other than
/// `c0` is read only where the item cannot be a public key or a version 0 script,
/// as `mt` reads it.
fn is_control_block(item: &[u8], count: usize) -> bool {
    let Some(&tag) = item.first() else {
        return false;
    };
    let (leaf, hashes) = (tag & 0xfe, (item.len() - 1) / 32);
    if count < 2 || (item.len() - 1) % 32 != 0 || hashes > 129 {
        return false;
    }
    if leaf == 0xc0 && hashes > 0 {
        return true;
    }
    let never_v0 = matches!(leaf, 0x66 | 0x7e | 0x80 | 0x84 | 0x96 | 0x98 | 0xba..);
    count > 2 && never_v0 && (hashes > 0 || tag == 0xc1)
}

/// Where a signature can stand among the items of a witness, by what the last of
/// them is. An annex (BIP-341) is passed over.
enum Witness<'a> {
    /// Taproot's key path: one item, the signature.
    KeyPath(&'a [u8]),
    /// Taproot's script path: the items before the leaf script, the script, and the
    /// control block.
    Leaf(&'a [&'a [u8]], &'a [u8], &'a [u8]),
    /// Version 0: the items before the last one, and that one, a script or a key.
    V0(&'a [&'a [u8]], &'a [u8]),
}

/// Without a scriptSig a witness can be taproot's; with one it is of version 0.
fn read_witness<'a>(items: &'a [&'a [u8]], no_script_sig: bool) -> Option<Witness<'a>> {
    let items = match items {
        [before @ .., annex] if !before.is_empty() && annex.first() == Some(&0x50) => before,
        _ => items,
    };
    Some(match items {
        [] => return None,
        [one] if no_script_sig => Witness::KeyPath(one),
        [before @ .., script, control]
            if no_script_sig && is_control_block(control, items.len()) =>
        {
            Witness::Leaf(before, script, control)
        }
        [before @ .., last] => Witness::V0(before, last),
    })
}

/// Whether a witness has a signature where one can stand, and every one that its
/// script asks for. A script or a key alone is what Bitcoin Core writes for an input
/// it cannot sign ("complete": false). Where the script is missing (an empty item stands
/// in its place) nothing checks the signature beside it, so that is not finished.
///
/// A leaf of another version than `c0` has rules nobody has made yet, and Bitcoin Core
/// passes no such input on, so it is not finished.
fn witness_is_signed(witness: &Witness<'_>) -> bool {
    match *witness {
        Witness::KeyPath(item) => is_taproot_signature(item) && !reads_as_key_script(item),
        Witness::Leaf(items, script, control) => {
            control[0] & 0xfe == 0xc0
                && control.len() >= 33
                && items.iter().any(|item| is_taproot_signature(item))
                && script::checks_signature(script, Rules::Tapscript)
                && script::holds(script, items, Rules::Tapscript)
        }
        // P2WPKH, whose key has 33 bytes (BIP-143).
        Witness::V0([one], key) if key.len() == 33 && is_public_key(key) => is_signature(one),
        Witness::V0(items, script) => {
            items.iter().any(|item| is_signature(item))
                && script::checks_signature(script, Rules::WitnessV0)
                && script::holds(script, items, Rules::WitnessV0)
        }
    }
}

/// The hash types other than ALL in a witness, on the items where a signature can
/// stand.
fn witness_not_all(witness: &Witness<'_>) -> Vec<u8> {
    match *witness {
        Witness::KeyPath(item) if reads_as_key_script(item) => vec![],
        Witness::KeyPath(item) => taproot_not_all(item).into_iter().collect(),
        Witness::Leaf(items, ..) => items.iter().filter_map(|i| taproot_not_all(i)).collect(),
        Witness::V0(items, _) => items.iter().filter_map(|i| der_not_all(i)).collect(),
    }
}

/// The items of a scriptSig, up to the first opcode that is no push, and whether
/// that is all of it.
fn script_sig_items(script_sig: &[u8]) -> (Vec<&[u8]>, bool) {
    // What OP_1 to OP_16 push.
    const NUMBERS: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let mut items: Vec<&[u8]> = vec![];
    let mut rest = script_sig;
    while !rest.is_empty() {
        let Some((op, data, next)) = script::next_op(rest) else {
            return (items, false);
        };
        items.push(match op {
            0..=0x4e => data,
            0x4f => &[0x81],
            0x51..=0x60 => {
                let i = usize::from(op - 0x51);
                &NUMBERS[i..=i]
            }
            _ => return (items, false),
        });
        rest = next;
    }
    (items, true)
}

/// What an input says of itself.
enum Signed {
    /// No signature, or fewer than its script asks for.
    No,
    Yes,
    /// The signatures it holds, and nothing that says how many are needed: the script
    /// is in the coin.
    NotChecked(usize),
}

/// An input by its scriptSig and its witness.
///
/// A scriptSig that is empty, or the one push of nested segwit, leaves it to the
/// witness. Beside any other scriptSig a witness makes the transaction invalid
/// (BIP-141). Such a scriptSig holds a signature (P2PK), a signature and its key
/// (P2PKH), or P2SH's script as its last item, which is run. Of every other one the
/// script is in the coin: a bare multisig's is an empty item and the signatures, and a
/// second empty item there is the place of a signature that is missing.
fn read_input(script_sig: &[u8], witness: &[&[u8]]) -> Signed {
    let answer = |yes: bool| if yes { Signed::Yes } else { Signed::No };
    if script_sig.is_empty() || is_nested_segwit_push(script_sig) {
        let read = read_witness(witness, script_sig.is_empty());
        return answer(read.is_some_and(|w| witness_is_signed(&w)));
    }
    let (items, whole) = script_sig_items(script_sig);
    let held = items.iter().filter(|item| is_signature(item)).count();
    if held == 0 || !witness.is_empty() {
        return Signed::No;
    }
    let empty = items.iter().filter(|item| item.is_empty()).count();
    match items[..] {
        _ if !whole => Signed::NotChecked(held),
        [one] if is_signature(one) => Signed::Yes,
        [one, key] if is_signature(one) && is_public_key(key) => Signed::Yes,
        [[], ..] if held + empty == items.len() => match empty {
            1 => Signed::NotChecked(held),
            _ => Signed::No,
        },
        [.., last] if is_signature(last) || is_public_key(last) => Signed::NotChecked(held),
        [ref before @ .., last] if script::checks_signature(last, Rules::Legacy) => {
            answer(script::holds(last, before, Rules::Legacy))
        }
        _ => Signed::NotChecked(held),
    }
}

/// A transaction without its witnesses: the bytes that its txid is the hash of.
pub fn without_witnesses(bytes: &[u8]) -> Result<Vec<u8>, TxError> {
    read(bytes).map(|(_, bare)| bare)
}

/// Parse one serialized transaction. The WHOLE buffer must be consumed.
pub fn parse(bytes: &[u8]) -> Result<TxSummary, TxError> {
    read(bytes).map(|(t, _)| t)
}

fn read(bytes: &[u8]) -> Result<(TxSummary, Vec<u8>), TxError> {
    let mut c = Cursor { buf: bytes, pos: 0 };
    let version = c.take(4)?;

    // BIP-144: a 0x00 where the input count belongs is the witness marker —
    // unambiguous because a real input count of zero is invalid either way.
    let mark = c.pos;
    let mut segwit = false;
    if c.u8()? == 0x00 {
        if c.u8()? != 0x01 {
            return Err(TxError::BadSegwitFlag);
        }
        segwit = true;
    } else {
        c.pos = mark;
    }

    // The witness-stripped span: everything from the input count through the
    // last output. Recorded rather than re-serialized, so the txid is computed
    // over bytes that provably came from the wire.
    let core_start = c.pos;
    let n_in = c.count()?;
    if n_in == 0 {
        return Err(TxError::NoInputs);
    }
    // Per input, not per transaction: a mixed transaction keeps its legacy
    // scriptSigs when the witnesses are stripped, so a whole-transaction test
    // would pass while the segwit inputs were left unsigned.
    let mut script_sigs = Vec::with_capacity(n_in);
    let mut coins = vec![];
    let mut sighash_not_all = std::collections::BTreeMap::<u8, Vec<usize>>::new();
    let mut not_all = |input: usize, hash_type: u8| {
        let inputs = sighash_not_all.entry(hash_type).or_default();
        if inputs.last() != Some(&input) {
            inputs.push(input);
        }
    };
    for i in 0..n_in {
        coins.push(c.take(36)?); // outpoint: txid + vout
        let script_sig = c.skip_bytes()?;
        script_sigs.push(script_sig);
        for hash_type in script_sig_items(script_sig)
            .0
            .into_iter()
            .filter_map(der_not_all)
        {
            not_all(i, hash_type);
        }
        c.take(4)?; // sequence
    }
    let n_out = c.count()?;
    if n_out == 0 {
        return Err(TxError::NoOutputs);
    }
    let mut anchor_outputs = vec![];
    for i in 0..n_out {
        c.take(8)?; // value
        let script = c.skip_bytes()?; // scriptPubKey
        if script == PAY_TO_ANCHOR {
            anchor_outputs.push(i as u32);
        }
    }
    let core_end = c.pos;

    let mut witnesses = vec![vec![]; n_in];
    if segwit {
        let mut any_item = false;
        for (i, items) in witnesses.iter_mut().enumerate() {
            let n_items = c.count()?;
            for _ in 0..n_items {
                items.push(c.skip_bytes()?);
            }
            let read = read_witness(items, script_sigs[i].is_empty());
            for hash_type in read.iter().flat_map(witness_not_all) {
                not_all(i, hash_type);
            }
            any_item |= n_items > 0;
        }
        // P5 M-6 — the marker CLAIMS witness data. All-empty stacks means the
        // bytes are neither a valid segwit transaction (Core: "Superfluous
        // witness record") nor a legacy one (its re-parse hits the 0x00 input
        // count). Accepting them lets a plate be cut for a transaction that
        // cannot be broadcast, under a legend that says it can.
        if !any_item {
            return Err(TxError::EmptyWitnessOnSegwitMarker);
        }
    }
    let locktime = c.take(4)?;
    if c.pos != bytes.len() {
        return Err(TxError::TrailingBytes);
    }

    // PER INPUT, and the list is the answer rather than a bool derived from a
    // list: `unsigned_inputs` is what the messages print and `every_input_signed`
    // is defined from it, so the two cannot drift.
    let (mut unsigned, mut signature_count_unknown) = (vec![], vec![]);
    for (i, script_sig) in script_sigs.iter().enumerate() {
        match read_input(script_sig, &witnesses[i]) {
            Signed::No => unsigned.push(i),
            Signed::Yes => {}
            Signed::NotChecked(held) => signature_count_unknown.push((i, held)),
        }
    }

    // txid = SHA256d(version ‖ inputs ‖ outputs ‖ locktime) — the
    // witness-STRIPPED serialization (BIP-141), displayed byte-reversed.
    let bare = [version, &bytes[core_start..core_end], locktime].concat();
    let empty_inputs = (0..n_in)
        .filter(|&i| script_sigs[i].is_empty() && witnesses[i].is_empty())
        .map(|i| {
            let (txid, vout) = coins[i].split_at(32);
            let vout = vout.iter().rev().fold(0, |n, &b| (n << 8) | u32::from(b));
            (i, reversed_hex(txid), vout)
        })
        .collect();

    let summary = TxSummary {
        txid_display: display_hash(&Sha256::digest(&bare)),
        // The whole buffer is the serialization with its witnesses: every
        // length in it is written the one shortest way, and nothing trails.
        wtxid_display: display_hash(&Sha256::digest(bytes)),
        size: bytes.len(),
        inputs: n_in,
        outputs: n_out,
        segwit,
        every_input_signed: unsigned.is_empty(),
        unsigned_inputs: unsigned,
        empty_inputs,
        anchor_inputs: vec![],
        anchor_outputs,
        signature_count_unknown,
        sighash_not_all,
    };
    Ok((summary, bare))
}

/// Hashes a SHA-256 digest once more and writes the result as a user reads a
/// transaction id: byte-reversed lowercase hex.
fn display_hash(digest: &[u8]) -> String {
    reversed_hex(&Sha256::digest(digest))
}

fn reversed_hex(bytes: &[u8]) -> String {
    bytes.iter().rev().fold(String::new(), |mut acc, b| {
        let _ = write!(acc, "{b:02x}");
        acc
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The "even" vector from `mt-codec/src/test_vectors/mt1_v1.json` — a REAL
    /// signed 1-in/2-out P2WPKH transaction, txid from the node that made it.
    /// 222 bytes.
    pub const EVEN_RAW_HEX: &str = "020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000";

    /// The SAME transaction with every witness stripped: 113 bytes, and its
    /// txid is **byte-identical** to the 222-byte original, because stripping
    /// the witness is precisely the operation the txid is defined to ignore.
    /// Built by parsing `EVEN_RAW_HEX` and re-emitting the legacy form.
    ///
    /// This is the artifact the whole signature check exists for: it parses,
    /// it round-trips, its txid matches what an operator would compare against
    /// `mt inspect` — and **not one input carries a signature**, so a plate cut
    /// from it can never be broadcast.
    pub const EVEN_STRIPPED_HEX: &str = "02000000017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e60000000";

    /// A MIXED transaction with its witnesses stripped: input 0 is legacy and
    /// still carries its scriptSig, input 1 is a segwit input whose witness was
    /// removed. **A whole-transaction test passes this** — some input is signed
    /// — while input 1 is unspendable. Only the PER-INPUT predicate catches it,
    /// and mutation testing is what proved the difference is real.
    pub const MIXED_STRIPPED_HEX: &str = "020000000211111111111111111111111111111111111111111111111111111111111111110000000048473044022030303030303030303030303030303030303030303030303030303030303030300220303030303030303030303030303030303030303030303030303030303030303001ffffffff22222222222222222222222222222222222222222222222222222222222222220100000000ffffffff0150c3000000000000160014333333333333333333333333333333333333333300000000";
    pub const EVEN_TXID: &str = "2dcf2b973d52044b1e58c988a5a59d388073ff05598b0a1e93eeb04c72ebf630";
    pub const EVEN_WTXID: &str = "d5717c031917116bbd4fcaff0bcc3abe9d456899991414f2177a5281ed836f51";

    pub fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn parses_a_real_signed_segwit_tx_and_reproduces_its_txid() {
        let b = unhex(EVEN_RAW_HEX);
        let t = parse(&b).unwrap();
        assert_eq!(t.txid_display, EVEN_TXID);
        assert_eq!(t.wtxid_display, EVEN_WTXID);
        assert_eq!((t.size, t.inputs, t.outputs, t.segwit), (222, 1, 2, true));
        assert_eq!(t.chunk_set_id(), 0xd5717);
        assert_eq!(
            t.chunk_set_id(),
            mt_codec::pipeline::content_id_from_wtxid_display(EVEN_WTXID).unwrap()
        );
    }

    /// A legacy (pre-segwit) shape: txid == sha256d(whole serialization).
    /// Hand-built: 1 input with an empty scriptSig, 1 output, so it parses but
    /// is unsigned — this parser deliberately does not care.
    #[test]
    fn parses_a_legacy_tx() {
        let mut b = vec![0x01, 0x00, 0x00, 0x00]; // version
        b.push(0x01); // one input
        b.extend_from_slice(&[0xAA; 36]); // outpoint
        b.push(0x00); // empty scriptSig
        b.extend_from_slice(&[0xFF; 4]); // sequence
        b.push(0x01); // one output
        b.extend_from_slice(&[0x00; 8]); // value
        b.extend_from_slice(&[0x02, 0x51, 0x51]); // 2-byte script
        b.extend_from_slice(&[0x00; 4]); // locktime
        let t = parse(&b).unwrap();
        assert!(!t.segwit);
        assert_eq!((t.inputs, t.outputs), (1, 1));
        // Legacy: the stripped form IS the wire form.
        let d = Sha256::digest(Sha256::digest(&b));
        let want: String = d.iter().rev().fold(String::new(), |mut acc, x| {
            let _ = write!(acc, "{x:02x}");
            acc
        });
        assert_eq!(t.txid_display, want);
        assert_eq!(t.wtxid_display, want, "no witness: the wtxid is the txid");
    }

    #[test]
    fn refuses_the_shapes_a_smuggler_or_a_scratch_produces() {
        let good = unhex(EVEN_RAW_HEX);
        // 32 bytes of entropy — the §5.3.2 smuggling case, now aimed at mt.
        assert!(parse(&[0xAB; 32]).is_err());
        // Truncated at every prefix length: never a panic, never an accept.
        for n in 0..good.len() {
            assert!(parse(&good[..n]).is_err(), "prefix of {n} bytes accepted");
        }
        // One trailing byte.
        let mut long = good.clone();
        long.push(0x00);
        assert_eq!(parse(&long), Err(TxError::TrailingBytes));
        // Marker without flag.
        let mut bad = good.clone();
        bad[5] = 0x02;
        assert_eq!(parse(&bad), Err(TxError::BadSegwitFlag));
        assert!(parse(&[]).is_err());
    }

    #[test]
    fn refuses_zero_inputs_and_zero_outputs() {
        // version + 0x00 0x01 (segwit) + zero input count.
        let b = [0u8, 0, 0, 0, 0x00, 0x01, 0x00];
        assert_eq!(parse(&b), Err(TxError::NoInputs));
        let mut b = vec![0x01, 0x00, 0x00, 0x00, 0x01];
        b.extend_from_slice(&[0xAA; 36]);
        b.push(0x00);
        b.extend_from_slice(&[0xFF; 4]);
        b.push(0x00); // zero outputs
        b.extend_from_slice(&[0x00; 4]);
        assert_eq!(parse(&b), Err(TxError::NoOutputs));
    }

    #[test]
    fn refuses_non_canonical_varints() {
        // Input count as 0xFD 0x01 0x00 — the value 1 in the 3-byte form.
        let mut b = vec![0x01, 0x00, 0x00, 0x00, 0xFD, 0x01, 0x00];
        b.extend_from_slice(&[0xAA; 36]);
        b.push(0x00);
        b.extend_from_slice(&[0xFF; 4]);
        b.push(0x01);
        b.extend_from_slice(&[0x00; 8]);
        b.push(0x00);
        b.extend_from_slice(&[0x00; 4]);
        assert_eq!(parse(&b), Err(TxError::NonCanonicalVarInt));
    }

    /// A hostile count cannot make the parser loop past the buffer: a declared
    /// script length of u32::MAX against a 300-byte buffer is LengthOverflow,
    /// not 4 GiB of takes.
    #[test]
    fn a_huge_declared_length_fails_fast() {
        let mut b = vec![0x01, 0x00, 0x00, 0x00, 0x01];
        b.extend_from_slice(&[0xAA; 36]);
        b.extend_from_slice(&[0xFE, 0xFF, 0xFF, 0xFF, 0xFF]); // scriptSig len u32::MAX
        b.extend_from_slice(&[0x00; 64]);
        assert_eq!(parse(&b), Err(TxError::LengthOverflow));
    }
}

#[cfg(test)]
mod signature_predicate_tests {
    use super::tests::{unhex, EVEN_RAW_HEX, EVEN_STRIPPED_HEX, MIXED_STRIPPED_HEX};
    use super::*;

    /// RED FIRST. A witness-stripped transaction has the SAME txid as the
    /// honest one, so no identifier — carried or computed — distinguishes them.
    /// What distinguishes them is that no input carries a signature.
    #[test]
    fn a_signature_stripped_transaction_is_refused() {
        let stripped = unhex(EVEN_STRIPPED_HEX);
        let honest = unhex(EVEN_RAW_HEX);

        // The premise, asserted rather than assumed: the txids are identical.
        let s = parse(&stripped).expect("the stripped body still parses — that is the problem");
        let h = parse(&honest).expect("the honest body parses");
        assert_eq!(
            s.txid_display, h.txid_display,
            "premise broken: if the txids differed, the txid alone would catch this"
        );

        assert_eq!(s.wtxid_display, s.txid_display);
        assert_ne!(h.wtxid_display, h.txid_display);

        assert!(
            !s.every_input_signed,
            "the stripped body has no witness and empty scriptSigs — it is unsigned"
        );
        assert!(
            h.every_input_signed,
            "the honest body's single input carries a witness"
        );
    }

    /// The predicate is PER INPUT, and this is the vector that proves it.
    /// Mutation-tested: replacing the `all` with an `any` over the whole
    /// transaction leaves `a_signature_stripped_transaction_is_refused` GREEN
    /// and turns this one RED.
    #[test]
    fn one_signed_input_does_not_vouch_for_the_others() {
        let t = parse(&unhex(MIXED_STRIPPED_HEX)).expect("a mixed stripped body parses");
        assert_eq!(t.inputs, 2);
        assert!(
            !t.every_input_signed,
            "input 1 has no scriptSig and no witness — input 0 being signed does not make the \
             transaction spendable, and a whole-transaction test would call this signed"
        );
        // The INDICES, not just the verdict: this is what the refusal prints, and naming input 0 would send the operator
        // to the one input that is fine.
        assert_eq!(t.unsigned_inputs, vec![1]);
    }

    /// `every_input_signed` is DEFINED from `unsigned_inputs`, and this asserts
    /// the two agree on all three shapes rather than trusting the definition to
    /// stay that way.
    #[test]
    fn the_verdict_and_the_index_list_are_one_answer() {
        for hex in [EVEN_RAW_HEX, EVEN_STRIPPED_HEX, MIXED_STRIPPED_HEX] {
            let t = parse(&unhex(hex)).unwrap();
            assert_eq!(t.every_input_signed, t.unsigned_inputs.is_empty(), "{hex}");
            assert!(t.unsigned_inputs.iter().all(|&i| i < t.inputs), "{hex}");
        }
        assert_eq!(
            parse(&unhex(EVEN_STRIPPED_HEX)).unwrap().unsigned_inputs,
            vec![0]
        );
        assert!(parse(&unhex(EVEN_RAW_HEX))
            .unwrap()
            .unsigned_inputs
            .is_empty());
    }

    /// A nested segwit (P2SH-P2WPKH) input keeps its redeem script in the
    /// scriptSig when the witness is stripped. The scriptSig is not empty and
    /// holds no signature, so a test of emptiness alone calls it signed.
    #[test]
    fn a_nested_segwit_input_without_its_witness_is_unsigned() {
        let body = |script_sig: &[u8]| {
            let mut b = vec![0x02, 0, 0, 0, 0x01];
            b.extend_from_slice(&[0x11; 32]);
            b.extend_from_slice(&[0, 0, 0, 0]);
            b.push(script_sig.len() as u8);
            b.extend_from_slice(script_sig);
            b.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, 0x01]);
            b.extend_from_slice(&[0x10, 0x27, 0, 0, 0, 0, 0, 0, 0x01, 0x51]);
            b.extend_from_slice(&[0, 0, 0, 0]);
            b
        };
        let mut p2wpkh = vec![0x16, 0x00, 0x14];
        p2wpkh.extend_from_slice(&[0x22; 20]);
        let mut p2wsh = vec![0x22, 0x00, 0x20];
        p2wsh.extend_from_slice(&[0x33; 32]);
        for redeem in [&p2wpkh, &p2wsh] {
            let t = parse(&body(redeem)).expect("the stripped body still parses");
            assert_eq!(t.unsigned_inputs, vec![0], "{redeem:02x?}");
        }
        // THE CONTROL: a legacy scriptSig (signature, then public key).
        let mut legacy = unhex(&format!("47{}", one_signature()));
        legacy.push(0x21);
        legacy.extend_from_slice(&[0x02; 0x21]);
        assert!(parse(&body(&legacy)).unwrap().every_input_signed);
    }

    /// One item alone is a taproot signature or a script. The scripts are as long as
    /// one, and an item with a hash type that BIP-341 does not have is no signature.
    #[test]
    fn a_script_with_nothing_beside_it_is_unsigned() {
        let key = format!("21{}", "02".repeat(33));
        let hash = "33".repeat(20);
        let scripts = [
            // or_d(pk(A),and_v(v:pkh(B),older(10)))
            format!("{key}ac736476a914{hash}88ad5ab268"),
            // and_v(and_v(v:pk(A),v:hash160(H)),older(10)), and the hash first
            format!("{key}ad82012088a914{hash}885ab2"),
            format!("82012088a914{hash}88{key}ad5ab2"),
            // and_v(v:multi(1,A),hash160(H))
            format!("51{key}51af82012088a914{hash}87"),
            // or_i(pkh(A),pkh(B)) and older(10), filled up to 65 bytes
            format!("6376a914{hash}88ac6776a914{hash}88ac68695ab2695161616161616161"),
        ];
        let lone = |item: &str| {
            let witness = format!("01{:02x}{item}", item.len() / 2);
            parse(&one_input("00", Some(&witness))).unwrap()
        };
        for script in &scripts {
            assert!(matches!(script.len() / 2, 64 | 65), "{}", script.len() / 2);
            assert_eq!(lone(script).unsigned_inputs, [0], "{script}");
        }
        // THE CONTROLS: BIP-340 test vector 1, bare and with each hash type, and a
        // P2PK scriptSig (block 170).
        let schnorr = "6896bd60eeae296db48a229ff71dfe071bde413e6d43f917dc8dcf8c78de33418906d11ac976abccb20b091292bff4ea897efcb639ea871cfa95f6de339e4b0a";
        for end in ["", "01", "02", "03", "81", "82", "83"] {
            assert!(lone(&format!("{schnorr}{end}")).every_input_signed, "{end}");
        }
        // 64 bytes that open like a script and push what no script of a wallet does: 28
        // bytes, 20 without a hash opcode, 20 after one and no comparison.
        for not_a_script in [
            format!("{key}ac1c{}", "44".repeat(28)),
            format!("{key}ac14{}5151515151515151", "44".repeat(19) + "87"),
            format!("{key}aca914{hash}51515151515151"),
        ] {
            assert_eq!(not_a_script.len(), 128);
            assert!(lone(&not_a_script).every_input_signed, "{not_a_script}");
        }
        for end in ["00", "04", "80", "84"] {
            assert!(
                !lone(&format!("{schnorr}{end}")).every_input_signed,
                "{end}"
            );
        }
        let p2pk = "4847304402204e45e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8eca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d0901";
        assert!(parse(&one_input(p2pk, None)).unwrap().every_input_signed);
    }

    /// Where a signature can stand in a witness: before the leaf script and the
    /// control block (taproot), before the script or the public key (version 0). An
    /// annex is passed over, and nothing at the end counts, whatever its length.
    #[test]
    fn a_signature_counts_only_where_one_can_stand() {
        let item = |hex: &str| match hex.len() / 2 {
            n @ ..=252 => format!("{n:02x}{hex}"),
            n => format!("fd{:02x}{:02x}{hex}", n % 256, n / 256),
        };
        let signed = |script_sig: &str, items: &[&str]| {
            let all: String = items.iter().map(|i| item(i)).collect();
            let witness = format!("{:02x}{all}", items.len());
            parse(&one_input(script_sig, Some(&witness)))
                .unwrap()
                .every_input_signed
        };
        let (sig, schnorr) = (one_signature(), "07".repeat(64));
        let control = format!("c1{}", "11".repeat(32));
        // As long as a signature: a control block with one step, with a hash type.
        let long = format!("c0{}01", "11".repeat(63));
        let nested = format!("220020{}", "33".repeat(32));
        let nested = format!("{:02x}{nested}", nested.len() / 2);
        // pk(A) in a leaf and in a version 0 script.
        let leaf = &format!("20{}ac", "11".repeat(32))[..];
        let script = &format!("2102{}ac", "11".repeat(32))[..];
        let (wide_leaf, annex) = ("08".repeat(64), "50aa");
        let wide_annex = format!("50{}", "11".repeat(63));

        for (items, want) in [
            (vec![&schnorr[..], leaf, &control], true),
            (vec![&schnorr, leaf, &long], true),
            (vec![&schnorr, leaf, &control, annex], true),
            (vec!["", &schnorr, leaf, &control], false),
            (vec![&schnorr, annex], true),
            (vec!["aa", leaf, &control], false),
            (vec!["aa", leaf, &long], false),
            (vec!["aa", &wide_leaf, &control], false),
            (vec!["aa", &wide_leaf, &long, &wide_annex], false),
            // A DER signature is none in taproot, a Schnorr one none in version 0.
            (vec![&sig, leaf, &control], false),
            (vec![&schnorr, script], false),
            (vec![&sig, script], true),
            (vec!["", &sig], false),
            // Leaf versions that have no rules yet.
            (
                vec![&schnorr, leaf, &format!("c4{}", "11".repeat(32))],
                false,
            ),
            (
                vec![&schnorr, leaf, &format!("66{}", "11".repeat(32))],
                false,
            ),
            (vec![&schnorr, &format!("c4{}", "11".repeat(32))], false),
            (vec![&schnorr, leaf, "c1"], false),
            (vec![&schnorr, leaf, "c0"], false),
            (
                vec![&schnorr, leaf, &format!("c0{}", "11".repeat(4128))],
                true,
            ),
            (
                vec![&schnorr, leaf, &format!("c0{}", "11".repeat(4160))],
                false,
            ),
        ] {
            assert_eq!(signed("00", &items), want, "{items:.12?}");
        }
        // With a scriptSig the witness is of version 0.
        assert!(!signed(&nested, &[&schnorr]));
        assert!(!signed(&nested, &[&schnorr, leaf, &control]));
        assert!(signed(&nested, &[&sig, script]));
    }

    /// The one file of rows that this test, `mt`'s rows and the device's test share
    /// (seedhammer `mt/testdata/signed_shared_v1.json`). Bitcoin Core judged every
    /// input; `says` is the answer without the script an input spends. Where that script
    /// is in the input it is run now, so some answers are other ones (`CHANGED`).
    fn shared() -> Vec<serde_json::Value> {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/vectors/signed_shared_v1.json"))
                .unwrap();
        doc["vectors"].as_array().unwrap().clone()
    }

    /// The inputs of the shared rows that get another answer than `says`: an item too
    /// many or one missing, and bare scripts, which are in the coin.
    const CHANGED: [(&str, usize); 11] = [
        ("bare_if_key complete: signed, not unknown", 3),
        ("bare_multisig no_dummy: signed, not unknown", 8),
        ("bare_not complete: signed, not unknown", 2),
        (
            "bare_or_like_it bare_op_not_op_verify_signature_op_0: signed, not unknown",
            1,
        ),
        ("p2sh_multisig extra_empty: signed, not unsigned", 8),
        ("p2sh_multisig no_dummy: signed, not unsigned", 6),
        ("p2sh_multisig slots_full: signed, not unsigned", 1),
        ("p2sh_p2wsh_multisig no_dummy: signed, not unsigned", 4),
        (
            "p2sh_p2wsh_multisig p2wsh_item_too_many: signed, not unsigned",
            8,
        ),
        ("p2wsh_multisig no_dummy: signed, not unsigned", 5),
        (
            "p2wsh_multisig p2wsh_item_too_many: signed, not unsigned",
            13,
        ),
    ];

    #[test]
    fn every_shared_row_gets_the_answer_it_shows() {
        let mut changed = std::collections::BTreeMap::<String, usize>::new();
        let mut rows = std::collections::BTreeMap::<String, usize>::new();
        let mut seen = std::collections::BTreeSet::<String>::new();
        // Where the answer is not Bitcoin Core's, by form.
        let (mut missed, mut refused) = (seen.clone(), seen.clone());
        for v in shared() {
            let text = |k: &str| v[k].as_str().unwrap().to_string();
            let (from, name) = (text("from"), text("name"));
            let t = parse(&unhex(&text("hex"))).expect(&name);
            if let Some(txid) = v["txid"].as_str() {
                assert_eq!(t.txid_display, txid, "{name}");
            }
            let inputs = v["inputs"].as_array().unwrap();
            for (i, input) in inputs.iter().enumerate() {
                let field = |k: &str| input[k].as_str().unwrap().to_string();
                let unknown = t.signature_count_unknown.iter().any(|(n, _)| *n == i);
                let got = match (t.unsigned_inputs.contains(&i), unknown) {
                    (true, false) => "unsigned",
                    (false, true) => "unknown",
                    (false, false) => "signed",
                    (true, true) => "both",
                };
                let (kind, form) = (field("kind"), field("form"));
                if got != field("says") {
                    let one = format!("{kind} {form}: {}, not {got}", field("says"));
                    *changed.entry(one).or_default() += 1;
                }
                let form_from = format!("{from} {form}");
                match (got, input["core"].as_bool().unwrap()) {
                    ("signed", false) => missed.insert(form_from),
                    ("unsigned", true) => refused.insert(form_from),
                    _ => false,
                };
                seen.insert(format!("{from} {kind} {form}"));
            }
            *rows.entry(from).or_default() += 1;
        }
        let changed: Vec<(&str, usize)> = changed.iter().map(|(k, n)| (&k[..], *n)).collect();
        assert_eq!(changed, CHANGED);
        let rows: Vec<(&str, usize)> = rows.iter().map(|(k, n)| (k.as_str(), *n)).collect();
        assert_eq!(
            rows,
            [
                ("bare", 149),
                ("core", 200),
                ("keyless", 3),
                ("kinds", 15),
                ("lone_script", 9),
                ("mix", 160),
                ("multisig", 46),
                ("rule", 500),
            ]
        );
        // No row that Core signed is among them. `mt`'s own rows are each their own
        // form: they are counted.
        let forms = |set: &std::collections::BTreeSet<String>| {
            let (bare, other): (Vec<_>, Vec<_>) =
                set.iter().cloned().partition(|f| f.starts_with("bare "));
            (bare.len(), other)
        };
        assert_eq!(
            forms(&missed),
            // One signature alone, which is all that P2PK needs.
            (0, vec!["rule no_dummy".into()])
        );
        assert_eq!(
            forms(&refused),
            (
                1,
                vec![
                    "rule bare_branch_empty_last".into(),
                    "rule bare_extra_empty".into(),
                    "rule bare_slots_last_filled".into(),
                    // An item too many in P2SH: valid in a block, and passed on by
                    // no node.
                    "rule extra_empty".into(),
                    "rule no_signature_needed".into(),
                    "rule slots_full".into(),
                ]
            )
        );
        // The file holds what this test is for.
        for row in [
            "rule bare_multisig part_unpadded",
            "rule p2wpkh empty_signature",
            "rule p2pkh_uncompressed empty_signature",
            "rule p2wsh_timelock no_signature_needed",
            "rule p2sh_if_key no_signature_beside_script",
            "rule taproot_key_all signature_begins_04",
            "rule taproot_script_empty_item complete",
            "multisig p2sh_15of15 14",
            "multisig p2wsh_2of3 1",
            "core p2wsh_older all_keys_sequence_not_set",
            "core p2sh_p2wsh_decaying some_keys",
            "core p2wsh_hash_older all_keys",
            "core p2wsh_key_hash_older all_keys",
            "core p2sh_pkh no_key",
            "core taproot_multi_a some_keys",
        ] {
            assert!(seen.contains(row), "no input {row}: {seen:#?}");
        }
    }

    /// What `parse` says of each input.
    fn answers(hex: &str) -> Vec<&'static str> {
        let t = parse(&unhex(hex)).expect(hex);
        let unknown = |i: &usize| t.signature_count_unknown.iter().any(|(n, _)| n == i);
        (0..t.inputs)
            .map(|i| match (t.unsigned_inputs.contains(&i), unknown(&i)) {
                (true, false) => "unsigned",
                (false, true) => "unknown",
                (false, false) => "signed",
                (true, true) => "both",
            })
            .collect()
    }

    /// How many inputs of a file of judged transactions are signed, not checked and
    /// unsigned. Each must get the answer its row shows.
    fn judged(text: &str) -> [usize; 3] {
        let doc: serde_json::Value = serde_json::from_str(text).unwrap();
        let (mut wrong, mut seen) = (vec![], [0; 3]);
        for v in doc["vectors"].as_array().unwrap() {
            let got = answers(v["hex"].as_str().unwrap());
            for (input, got) in v["inputs"].as_array().unwrap().iter().zip(got) {
                if got != input["says"] {
                    wrong.push(format!("{} {input}: {got}", v["name"]));
                }
                let one = ["signed", "unknown", "unsigned"]
                    .iter()
                    .position(|s| *s == got);
                seen[one.expect("one answer")] += 1;
            }
        }
        assert!(wrong.is_empty(), "{} inputs: {wrong:#?}", wrong.len());
        seen
    }

    /// Transactions that Bitcoin Core made and judged: `thresh`, a choice between
    /// multisigs, `multi_a` and every other form, whole and with a signature missing
    /// (the file of the device's own test, seedhammer `mt/testdata/`), with an item too
    /// many or something in place of a signature (scripts/gen-signed-by-script.py), and
    /// random scripts of every opcode (scripts/gen-random-scripts.py).
    /// SIGNED_BY_SCRIPT names one more file of rows.
    #[test]
    fn the_script_says_how_many_signatures_an_input_needs() {
        if let Some(path) = std::env::var_os("SIGNED_BY_SCRIPT") {
            let seen = judged(&std::fs::read_to_string(path).unwrap());
            println!("signed, not checked, unsigned inputs: {seen:?}");
        }
        for (file, want) in [
            (
                include_str!("../../tests/vectors/signed_by_script_v1.json"),
                [265, 25, 220],
            ),
            (
                include_str!("../../tests/vectors/signed_wrong_items_v1.json"),
                [111, 11, 88],
            ),
            (
                include_str!("../../tests/vectors/random_scripts_v1.json"),
                [78, 0, 172],
            ),
        ] {
            assert_eq!(judged(file), want);
        }
    }

    /// An item too many, one missing, or something in place of a signature.
    #[test]
    fn an_input_with_a_wrong_item_is_not_called_signed() {
        let sig = one_signature();
        let (key, x_only) = (format!("02{}", "11".repeat(32)), "11".repeat(32));
        let schnorr = "07".repeat(64);
        let wsh = format!("5221{key}21{key}21{key}53ae");
        let leaf = format!("20{x_only}ac20{x_only}ba529c");
        let control = format!("c0{x_only}");
        let witness = |items: &[&str]| {
            let item = |i: &&str| format!("{:02x}{i}", i.len() / 2);
            let all: String = items.iter().map(item).collect();
            answers(&hex(&one_input(
                "00",
                Some(&format!("{:02x}{all}", items.len())),
            )))[0]
        };
        for (items, want) in [
            (vec!["", &sig[..], &sig, &wsh], "signed"),
            (vec![&sig, &sig, &wsh], "unsigned"),
            (vec!["", "", &sig, &sig, &wsh], "unsigned"),
            (vec!["", &sig, "ff", &wsh], "unsigned"),
            (vec!["", &sig, &schnorr, &wsh], "unsigned"),
            (vec![&sig, &key], "signed"),
            (vec!["", &sig, &key], "unsigned"),
            (vec![&schnorr, &schnorr, &leaf, &control], "signed"),
            (vec!["", &schnorr, &leaf, &control], "unsigned"),
            (vec!["ff", &schnorr, &leaf, &control], "unsigned"),
        ] {
            assert_eq!(witness(&items), want, "{items:.10?}");
        }
        // A scriptSig. Where the script is in the coin, nothing here can say what it
        // needs: neither signed nor unsigned.
        let push = |i: &str| match i.len() / 2 {
            n @ 0..=75 => format!("{n:02x}{i}"),
            n => format!("4c{n:02x}{i}"),
        };
        let long = format!("5221{key}21{key}52ae");
        for (items, want) in [
            (vec![&sig[..]], "signed"),
            (vec![&sig, &key], "signed"),
            (vec!["", &sig, &sig, &long], "signed"),
            (vec![&sig, &sig, &long], "unsigned"),
            (vec!["", &sig, "ff", &long], "unsigned"),
            (vec!["", "", &sig, &sig, &long], "unsigned"),
            (vec!["", &sig], "unknown"),
            (vec!["", &sig, &sig], "unknown"),
            (vec!["", &sig, ""], "unsigned"),
            (vec![&sig, &sig], "unknown"),
            (vec![&sig, "ff"], "unknown"),
            (vec!["", &sig, &key], "unknown"),
        ] {
            let all: String = items.iter().map(|i| push(i)).collect();
            let len = all.len() / 2;
            let script_sig = match len {
                0..=252 => format!("{len:02x}{all}"),
                _ => format!("fd{:02x}{:02x}{all}", len % 256, len / 256),
            };
            assert_eq!(
                answers(&hex(&one_input(&script_sig, None)))[0],
                want,
                "{items:.10?}"
            );
        }
        // Beside a scriptSig of its own a witness makes the transaction invalid.
        let p2pkh = format!("6a{}{}", push(&sig), push(&key));
        let witness = format!("0247{sig}21{key}");
        assert_eq!(answers(&hex(&one_input(&p2pkh, None))), ["signed"]);
        assert_eq!(
            answers(&hex(&one_input(&p2pkh, Some(&witness)))),
            ["unsigned"]
        );
    }

    fn hex(bytes: &[u8]) -> String {
        let add = |all: String, b| all + &format!("{b:02x}");
        bytes.iter().fold(String::new(), add)
    }

    /// `0 <signature A> 0 <signature C>` of a 2-of-3 holds two signatures, and
    /// CHECKMULTISIG reads the last two items: one of them is empty.
    #[test]
    fn an_empty_item_among_the_last_k_is_a_missing_signature() {
        let sig = format!("47{}", one_signature());
        let key = |b: &str| format!("21{}", b.repeat(33));
        let script = format!("52{}{}{}53ae", key("02"), key("03"), key("02"));
        let with = |items: &str| {
            let body = format!("{items}4c69{script}");
            // 252 bytes is the longest script with a one-byte length.
            let len = match body.len() / 2 {
                n @ ..=252 => format!("{n:02x}"),
                n => format!("fd{n:02x}00"),
            };
            let raw = one_input(&format!("{len}{body}"), None);
            parse(&raw).unwrap()
        };
        assert_eq!(with(&format!("00{sig}00{sig}")).unsigned_inputs, [0]);
        assert_eq!(with(&format!("00{sig}{sig}00")).unsigned_inputs, [0]);
        // OP_1 and OP_1NEGATE are one item each, so one is missing.
        assert_eq!(with("000051").unsigned_inputs, [0]);
        assert_eq!(with("00004f").unsigned_inputs, [0]);
        let finished = with(&format!("00{sig}{sig}"));
        assert!(finished.every_input_signed && finished.signature_count_unknown.is_empty());
        // An item too many: Bitcoin Core passes such an input on to nobody.
        assert_eq!(with(&format!("0000{sig}{sig}")).unsigned_inputs, [0]);
    }

    /// 71 bytes with the shape of a DER signature and its hash type byte.
    fn one_signature() -> String {
        format!(
            "3044022{}0220{}01",
            format_args!("0{}", "11".repeat(32)),
            "22".repeat(32)
        )
    }

    /// Every push opcode counts, as `mt` reads them. What an input with any other opcode
    /// needs cannot be told.
    #[test]
    fn a_script_sig_is_read_with_every_push_opcode() {
        let sig = one_signature();
        for push in [
            format!("47{sig}"),
            format!("4c47{sig}"),
            format!("4d4700{sig}"),
            format!("4e47000000{sig}"),
        ] {
            let one = |items: &str| {
                parse(&one_input(&format!("{:02x}{items}", items.len() / 2), None)).unwrap()
            };
            let t = one(&format!("00{push}"));
            assert!(t.unsigned_inputs.is_empty(), "{push}");
            assert_eq!(t.signature_count_unknown, [(0, 1)], "{push}");
            assert_eq!(one(&format!("00{push}00")).unsigned_inputs, [0], "{push}");
            // OP_1 and OP_1NEGATE are items with bytes in them, and no signatures;
            // OP_NOP is no push.
            for other in ["51", "4f", "61"] {
                let t = one(&format!("00{push}00{other}"));
                assert_eq!(t.signature_count_unknown, [(0, 1)], "{push} {other}");
            }
        }
    }

    /// An empty item where the signature belongs, then only a public key. The
    /// controls are the inputs this must not touch.
    #[test]
    fn an_empty_item_and_a_public_key_alone_is_unsigned() {
        let (short, long) = (
            format!("02{}", "11".repeat(32)),
            format!("04{}", "11".repeat(64)),
        );
        let wit = |items: &str| parse(&one_input("00", Some(items))).unwrap();
        assert_eq!(wit(&format!("020021{short}")).unsigned_inputs, [0]);
        assert_eq!(wit(&format!("020041{long}")).unsigned_inputs, [0]);
        assert_eq!(
            parse(&one_input(&format!("230021{short}"), None))
                .unwrap()
                .unsigned_inputs,
            [0]
        );
        // One item alone: a taproot signature of 65 bytes may begin with 04.
        let taproot = format!("04{}01", "11".repeat(63));
        assert!(wit(&format!("0141{taproot}")).every_input_signed);
        // A signature in that place.
        let sig = one_signature();
        assert!(wit(&format!("0247{sig}21{short}")).every_input_signed);
        // A script with a timelock branch asks for none, and holds none.
        assert_eq!(wit("02000451b27551").unsigned_inputs, [0]);
    }

    /// One input, one output, the given scriptSig (with its length byte) and,
    /// for a segwit transaction, the given witness stack (with its count).
    fn one_input(script_sig: &str, witness: Option<&str>) -> Vec<u8> {
        let marker = if witness.is_some() { "0001" } else { "" };
        unhex(&format!(
            "02000000{marker}01{}00000000{script_sig}fdffffff01e803000000000000160014{}{}00000000",
            "11".repeat(32),
            "22".repeat(20),
            witness.unwrap_or(""),
        ))
    }

    /// One, two and three items, every one empty: nothing in them can be a
    /// signature, whatever the script.
    const ONLY_EMPTY_ITEMS: [&str; 3] = ["0100", "020000", "03000000"];

    #[test]
    fn a_script_sig_of_only_empty_items_is_unsigned() {
        for script_sig in ONLY_EMPTY_ITEMS {
            let t = parse(&one_input(script_sig, None)).expect(script_sig);
            assert_eq!(t.unsigned_inputs, vec![0], "{script_sig}");
        }
        // Bytes that are no signature.
        for script_sig in ["020151", "0401510151", "0161"] {
            let t = parse(&one_input(script_sig, None)).unwrap();
            assert_eq!(t.unsigned_inputs, [0], "{script_sig}");
        }
    }

    /// Random opcodes and items in every place where a script stands: an answer each time,
    /// and no panic. ROUNDS in the environment sets how many.
    #[test]
    fn random_scripts_get_an_answer() {
        let rounds: usize = std::env::var("ROUNDS").map_or(20_000, |n| n.parse().unwrap());
        let mut state = 0x1226_1226_1226_1226u64;
        let mut below = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 16) as usize % n
        };
        let with_len = |b: &[u8]| {
            let mut v = vec![0xfd];
            v.extend((b.len() as u16).to_le_bytes());
            if b.len() < 0xfd {
                v = vec![b.len() as u8];
            }
            v.extend(b);
            v
        };
        let whole = [
            unhex(&one_signature()),
            vec![0x33; 64],
            [vec![2], vec![0x22; 32]].concat(),
            vec![0x22; 32],
        ];
        let mut signed = 0;
        for round in 0..rounds {
            let mut items: Vec<Vec<u8>> = (0..below(6))
                .map(|_| match below(4) {
                    0 => vec![],
                    1 => (0..below(6)).map(|_| below(256) as u8).collect(),
                    2 => vec![1],
                    _ => whole[below(4)].clone(),
                })
                .collect();
            let mut script = vec![];
            for _ in 0..below(30) {
                match below(5) {
                    0 => {
                        let item = &whole[below(4)];
                        script.push(item.len() as u8);
                        script.extend(item);
                    }
                    1 => script.push(0x50 + below(17) as u8),
                    2 => script.push(0xac + below(4) as u8),
                    _ => script.push(below(256) as u8),
                }
            }
            items.push(script);
            if round % 3 == 0 {
                items.push([vec![0xc0], vec![0x22; 32 * (1 + below(2))]].concat());
            }
            let bytes = if round % 3 == 1 {
                let script_sig: Vec<u8> = items
                    .iter()
                    .flat_map(|i| [&[0x4d], &(i.len() as u16).to_le_bytes()[..], i].concat())
                    .collect();
                one_input(&hex(&with_len(&script_sig)), None)
            } else {
                let mut witness = vec![items.len() as u8];
                witness.extend(items.iter().flat_map(|i| with_len(i)));
                one_input("00", Some(&hex(&witness)))
            };
            signed += usize::from(parse(&bytes).unwrap().every_input_signed);
            // Cut or changed anywhere, it is refused or answered.
            let _ = parse(&bytes[..below(bytes.len())]);
            let mut other = bytes;
            let at = below(other.len());
            other[at] = below(256) as u8;
            let _ = parse(&other);
        }
        assert!(signed > 0);
    }

    /// `<signature> <empty>`: the script is missing, and an empty one leaves the signature
    /// as a true item that nothing has checked.
    #[test]
    fn a_signature_beside_a_script_that_checks_none_is_unsigned() {
        let sig = one_signature();
        let len = sig.len() / 2;
        let schnorr = "33".repeat(64);
        let control = format!("c0{}", "22".repeat(32));
        for witness in [
            format!("02{len:02x}{sig}00"),
            // OP_NOP: a script, and it asks for nothing.
            format!("02{len:02x}{sig}0161"),
            format!("0340{schnorr}0021{control}"),
        ] {
            let tx = parse(&one_input("00", Some(&witness))).unwrap();
            assert_eq!(tx.unsigned_inputs, [0], "{witness}");
        }
        // OP_CHECKSIGADD alone asks for one: 0 <key> OP_CHECKSIGADD.
        let leaf = format!("0020{}ba", "22".repeat(32));
        let witness = format!("0340{schnorr}23{leaf}21{control}");
        let tx = parse(&one_input("00", Some(&witness))).unwrap();
        assert!(tx.every_input_signed);
    }

    #[test]
    fn a_witness_of_only_empty_items_is_unsigned() {
        for witness in ONLY_EMPTY_ITEMS {
            let t = parse(&one_input("00", Some(witness))).expect(witness);
            assert_eq!(t.unsigned_inputs, vec![0], "{witness}");
        }
        let t = parse(&one_input("00", Some("0201510151"))).unwrap();
        assert_eq!(t.unsigned_inputs, [0]);
    }

    /// P5 M-6 — a segwit-marked transaction whose every witness stack is empty
    /// parses as well-formed in both implementations and, with non-empty
    /// scriptSigs, passes the signature predicate too. Bitcoin Core rejects
    /// exactly these bytes, so a plate cut from them could never be broadcast.
    #[test]
    fn a_segwit_marker_with_no_witness_data_is_refused() {
        // version | 00 01 | 1 input (prevout, 1-byte scriptSig, sequence)
        // | 1 output (value, 1-byte script) | empty witness stack | locktime
        let mut b = Vec::new();
        b.extend_from_slice(&[0x02, 0, 0, 0]); // version
        b.extend_from_slice(&[0x00, 0x01]); // segwit marker + flag
        b.push(0x01); // 1 input
        b.extend_from_slice(&[0x11; 32]); // prevout txid
        b.extend_from_slice(&[0, 0, 0, 0]); // prevout vout
        b.push(0x01); // scriptSig length
        b.push(0x51); // a non-empty scriptSig -> "signed" by the predicate
        b.extend_from_slice(&[0xff, 0xff, 0xff, 0xff]); // sequence
        b.push(0x01); // 1 output
        b.extend_from_slice(&[0x10, 0x27, 0, 0, 0, 0, 0, 0]); // value
        b.push(0x01); // scriptPubKey length
        b.push(0x51);
        b.push(0x00); // THE DEFECT: witness stack with ZERO items
        b.extend_from_slice(&[0, 0, 0, 0]); // locktime

        assert_eq!(
            parse(&b),
            Err(TxError::EmptyWitnessOnSegwitMarker),
            "the marker claims witness data; with none, no node accepts these bytes"
        );
    }

    /// THE CONTROL: the corpus's real segwit transaction, which DOES carry
    /// witness data, must still parse. Without this, refusing every segwit
    /// transaction would satisfy the test above.
    #[test]
    fn a_real_segwit_transaction_still_parses() {
        let raw = unhex(EVEN_RAW_HEX);
        let s = parse(&raw).expect("the pinned segwit vector must still parse");
        assert!(s.every_input_signed, "and still report its inputs signed");
    }
}
