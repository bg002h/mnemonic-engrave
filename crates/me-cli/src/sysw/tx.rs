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
//!    parsed transaction's display txid (SPEC_mt_v0_1 §10.13 c). A wrapped
//!    32-byte seed fails the parse; a forged transaction with a random header
//!    fails the txid binding at 1 in 2^20.
//!
//! 2. The `tx:` record class (`sysw::record::TX_PREFIX`): a raw signed
//!    transaction delivered for QR engraving. Classification requires the body
//!    to parse, so a payload cannot smuggle arbitrary bytes under the prefix.
//!
//! This is a STRUCTURAL parser only. It checks the serialization shape —
//! version, inputs, outputs, optional BIP-144 witness section, locktime,
//! nothing trailing — and computes the txid over the witness-stripped form.
//! It validates no script, checks no signature, and does not judge whether
//! the transaction is signed; `mt` owns those refusals at encode time.
//!
//! The Go port is `seedhammer.com/mt`'s `ParseTx`; the two are bound by the
//! vectors in `mt-codec/src/test_vectors/mt1_v1.json`, whose `raw_hex`/`txid`
//! pairs were produced by a real node.

use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// What a structural parse learns. Everything a review screen needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxSummary {
    /// The txid in DISPLAY form: byte-reversed, lowercase hex — the form a
    /// user reads and the form `chunk_set_id` binds to.
    pub txid_display: String,
    /// Serialized length, witness included.
    pub size: usize,
    pub inputs: usize,
    pub outputs: usize,
    pub segwit: bool,
    /// **Every input carries a signature** — at least one witness item, or a
    /// scriptSig that holds more than a nested segwit redeem script; not only
    /// empty items; no empty item where a multisig script or a public key reads a
    /// signature. False means the transaction cannot be broadcast. True is not
    /// a proof that it can: no signature is verified, and see
    /// [`TxSummary::signature_count_unknown`].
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
    /// with nothing to look at, and because `--allow-unsigned-inputs` has to
    /// name what it let through -- an override whose warning is as vague as
    /// the refusal it replaces is a switch, not a decision.
    pub unsigned_inputs: Vec<usize>,
    /// Inputs that hold signatures and do not say how many are needed: a bare
    /// multisig's scriptSig is an empty item and the signatures, and the script
    /// is in the coin. `0 <signature>` is a finished 1-of-2 and a half-signed
    /// 2-of-2. The input, and the signatures it holds. None of them is in
    /// [`TxSummary::unsigned_inputs`]; each gets a warning where the transaction
    /// is called signed.
    pub signature_count_unknown: Vec<(usize, usize)>,
}

impl TxSummary {
    /// The top 20 bits of the display txid — the value an `mt1` chunk set's
    /// `chunk_set_id` must carry. First five hex characters, read as a number,
    /// exactly as `mt-codec`'s `content_id_from_txid_display` reads them.
    pub fn chunk_set_id(&self) -> u32 {
        mt_codec::pipeline::content_id_from_txid_display(&self.txid_display)
            .expect("txid_display is 64 lowercase hex characters")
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

/// The number of signatures a multisig script asks for: `k`, `n` keys, `n`,
/// OP_CHECKMULTISIG. `None` for every other script.
fn multisig_threshold(script: &[u8]) -> Option<usize> {
    // OP_1 to OP_16, or a push of 17 to 20.
    fn number(s: &[u8]) -> Option<(usize, &[u8])> {
        match s {
            [op @ 0x51..=0x60, rest @ ..] => Some(((op - 0x50) as usize, rest)),
            [0x01, v @ 17..=20, rest @ ..] => Some((*v as usize, rest)),
            _ => None,
        }
    }
    let (k, mut rest) = number(script)?;
    let mut keys = 0;
    while let [len @ (33 | 65), tail @ ..] = rest {
        rest = tail.get(*len as usize..)?;
        keys += 1;
    }
    let (n, end) = number(rest)?;
    (end == [0xae] && n == keys && k <= n).then_some(k)
}

/// Whether an item has the shape of a DER signature and its hash type byte: 9 to
/// 73 bytes, `0x30`, then the length of what follows, less the hash type byte.
fn is_signature(item: &[u8]) -> bool {
    (9..=73).contains(&item.len()) && item[0] == 0x30 && usize::from(item[1]) == item.len() - 3
}

/// Whether an item has the shape of a public key: 33 bytes from 02 or 03, or 65
/// bytes from 04.
fn is_public_key(item: &[u8]) -> bool {
    matches!(
        (item.len(), item.first()),
        (33, Some(2 | 3)) | (65, Some(4))
    )
}

/// An item that signs an input all by itself in a witness: a taproot key path
/// signature, 64 bytes, or 65 with one of BIP-341's sighash types. Any other
/// lone item is a witness script with nothing beside it, which is what Bitcoin
/// Core writes for a P2WSH input it cannot sign: a timelock that is not over, a
/// key that is not in the wallet, one signature of two.
fn is_key_path_signature(item: &[u8]) -> bool {
    match item.len() {
        64 => !(item[0] == 0x21 && matches!(item[1], 2 | 3) && matches!(item[34], 0xac | 0xad)),
        65 => matches!(item[64], 1..=3 | 0x81..=0x83),
        _ => false,
    }
}

/// What an input puts on the stack, read item by item.
#[derive(Default)]
struct Items<'a> {
    last: &'a [u8],
    count: usize,
    /// Items with a byte in them.
    filled: usize,
    /// Items with a byte in them that stand right before the last one.
    run: usize,
    /// Items with the shape of a signature.
    signatures: usize,
    first_empty: bool,
}

impl<'a> Items<'a> {
    fn push(&mut self, item: &'a [u8]) {
        if self.count == 0 {
            self.first_empty = item.is_empty();
        } else {
            self.run = if self.last.is_empty() {
                0
            } else {
                self.run + 1
            };
        }
        self.count += 1;
        self.filled += usize::from(!item.is_empty());
        self.signatures += usize::from(is_signature(item));
        self.last = item;
    }

    /// The stack of an input that is not fully signed, in one of three shapes.
    ///
    /// - No item has a byte in it, so nothing in it can be a signature,
    ///   whatever the script (bare multisig with no key: the script is not in
    ///   the input, and the signer writes empty items only).
    /// - The last item is a multisig script, and the items right before it that
    ///   are not empty are fewer than the signatures it asks for. The script reads
    ///   exactly those, so an empty one among them is a missing signature, however
    ///   many the input holds. Bitcoin Core writes this for a multisig input it
    ///   has too few keys for ("complete": false).
    /// - Its only item with bytes is the last one, that item is a public key, and
    ///   an empty item stands where the signature belongs (P2PKH, P2WPKH).
    ///
    /// Not so for other scripts: an empty item may choose a timelock. One item
    /// alone is not judged as a key: a taproot signature may look like one.
    fn is_unsigned(&self) -> bool {
        self.filled == 0
            || multisig_threshold(self.last).is_some_and(|k| self.run < k)
            || (self.filled == 1 && self.count > 1 && is_public_key(self.last))
    }

    /// A scriptSig of an empty item, then signatures and perhaps more empty
    /// items, and nothing else: a bare multisig's. Its script is in the coin.
    fn is_bare_multisig(&self) -> bool {
        self.first_empty && self.signatures > 0 && self.signatures == self.filled
    }
}

/// The items of a scriptSig. `None` when it does more than push: such an input
/// is not judged.
fn script_sig_items(script_sig: &[u8]) -> Option<Items<'_>> {
    // What OP_1 to OP_16 push.
    const NUMBERS: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let mut items = Items::default();
    let mut rest = script_sig;
    while let [op, tail @ ..] = rest {
        let (len, tail) = match (*op, tail) {
            (n @ 0..=0x4b, t) => (n as usize, t),
            (0x4c, [n, t @ ..]) => (*n as usize, t),
            (0x4d, [a, b, t @ ..]) => (u16::from_le_bytes([*a, *b]) as usize, t),
            (0x4e, [a, b, c, d, t @ ..]) => (u32::from_le_bytes([*a, *b, *c, *d]) as usize, t),
            (0x4f, t) => {
                items.push(&[0x81]);
                rest = t;
                continue;
            }
            (n @ 0x51..=0x60, t) => {
                let i = usize::from(n - 0x51);
                items.push(&NUMBERS[i..=i]);
                rest = t;
                continue;
            }
            _ => return None,
        };
        if len > tail.len() {
            return None;
        }
        let (item, after) = tail.split_at(len);
        items.push(item);
        rest = after;
    }
    Some(items)
}

/// What a scriptSig says of its input.
enum ScriptSig {
    /// Nothing, or a redeem script alone, or a missing signature.
    Unsigned,
    Signed,
    /// A bare multisig's signatures, and nothing that says how many are needed.
    CountUnknown(usize),
}

/// A bare multisig's scriptSig with a second empty item has a place for a
/// signature that is not there. A bare script of another kind, which no wallet
/// makes, may read that item as a branch; only the coin could tell.
fn read_script_sig(script_sig: &[u8]) -> ScriptSig {
    if script_sig.is_empty() || is_nested_segwit_push(script_sig) {
        return ScriptSig::Unsigned;
    }
    match script_sig_items(script_sig) {
        None => ScriptSig::Signed,
        Some(items) if items.is_unsigned() => ScriptSig::Unsigned,
        // P2PK: a signature alone. Any other lone push is a redeem script.
        Some(items) if items.count == 1 && !is_signature(items.last) => ScriptSig::Unsigned,
        Some(items) if !items.is_bare_multisig() => ScriptSig::Signed,
        Some(items) if items.count - items.filled > 1 => ScriptSig::Unsigned,
        Some(items) => ScriptSig::CountUnknown(items.signatures),
    }
}

/// Parse one serialized transaction. The WHOLE buffer must be consumed.
pub fn parse(bytes: &[u8]) -> Result<TxSummary, TxError> {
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
    for _ in 0..n_in {
        c.take(36)?; // outpoint: txid + vout
        let script_sig = c.skip_bytes()?;
        script_sigs.push(read_script_sig(script_sig));
        c.take(4)?; // sequence
    }
    let n_out = c.count()?;
    if n_out == 0 {
        return Err(TxError::NoOutputs);
    }
    for _ in 0..n_out {
        c.take(8)?; // value
        c.skip_bytes()?; // scriptPubKey
    }
    let core_end = c.pos;

    let mut witness_signed = vec![false; n_in];
    let mut witness_empty = vec![true; n_in];
    if segwit {
        let mut any_item = false;
        for i in 0..n_in {
            let n_items = c.count()?;
            let mut items = Items::default();
            for _ in 0..n_items {
                items.push(c.skip_bytes()?);
            }
            any_item |= n_items > 0;
            witness_empty[i] = n_items == 0;
            witness_signed[i] = n_items > 0
                && !items.is_unsigned()
                && (n_items > 1 || is_key_path_signature(items.last));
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
    let unsigned: Vec<usize> = (0..n_in)
        .filter(|&i| matches!(script_sigs[i], ScriptSig::Unsigned) && !witness_signed[i])
        .collect();
    let signature_count_unknown = (0..n_in)
        .filter(|&i| witness_empty[i])
        .filter_map(|i| match script_sigs[i] {
            ScriptSig::CountUnknown(held) => Some((i, held)),
            _ => None,
        })
        .collect();

    // txid = SHA256d(version ‖ inputs ‖ outputs ‖ locktime) — the
    // witness-STRIPPED serialization (BIP-141), displayed byte-reversed.
    let mut h = Sha256::new();
    h.update(version);
    h.update(&bytes[core_start..core_end]);
    h.update(locktime);
    let d1 = h.finalize();
    let d2 = Sha256::digest(d1);
    let txid_display: String = d2.iter().rev().fold(String::new(), |mut acc, b| {
        let _ = write!(acc, "{b:02x}");
        acc
    });

    Ok(TxSummary {
        txid_display,
        size: bytes.len(),
        inputs: n_in,
        outputs: n_out,
        segwit,
        every_input_signed: unsigned.is_empty(),
        unsigned_inputs: unsigned,
        signature_count_unknown,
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
        assert_eq!((t.size, t.inputs, t.outputs, t.segwit), (222, 1, 2, true));
        assert_eq!(t.chunk_set_id(), 0x2dcf2);
        assert_eq!(
            t.chunk_set_id(),
            mt_codec::pipeline::content_id_from_txid_display(EVEN_TXID).unwrap()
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
        // The INDICES, not just the verdict: this is what `--allow-unsigned-inputs`
        // and the refusal both print, and naming input 0 would send the operator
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

    /// What Bitcoin Core 25 `signrawtransactionwithkey` returns ("complete":
    /// false) for a 2-of-3 with none of its keys: it writes the script and an
    /// empty place for each signature. Its `testmempoolaccept` refuses all three
    /// ("Operation not valid with the current stack size"). The device's test
    /// has the same rows (seedhammer `mt/signed_inputs_test.go`).
    const KEYLESS_MULTISIG: [(&str, &str); 3] = [
        ("p2sh", "02000000016c56c71a4971f191e4df2fe1da8aafd64e61d538522249a406315bee3ac2cc1e010000006d00004c6952210320b84800ddac383c398d81511c191c71c4023587fad2cd4f3291c5edbbfa51772103bdf4c8bb63f0cb61539090c8c24c824a4a221172e0883b7e6552db3ac01fc84f2102348bb8c38be3c6f05767c5e6f88fd0a0f6235b2d74dc0fdd2072ff786d3098ca53aefdffffff0130d397000000000016001442007ee5ce162cfe3c01cfff56a260008d6b2a5600000000"),
        ("p2wsh", "020000000001016c56c71a4971f191e4df2fe1da8aafd64e61d538522249a406315bee3ac2cc1e0300000000fdffffff0130d397000000000016001442007ee5ce162cfe3c01cfff56a260008d6b2a5603000069522102558a588e4dbc1dbe46d457e3b2707d849224a39fada26acc6ecc23986593fe592103c7d8b39e3fa5a36156359228ada284710e3541820c14863ce04b7f1995bbe32621024d5145d0bd47a63a328cd1d2eb63f9a8e2c6df86beb45791a39e25d5abeb78ce53ae00000000"),
        ("p2sh_p2wsh", "020000000001016c56c71a4971f191e4df2fe1da8aafd64e61d538522249a406315bee3ac2cc1e06000000232200201db08fb6c738592b6801ac6e0609995eea6707d2c019e921a497d1e2567c3933fdffffff0130d397000000000016001442007ee5ce162cfe3c01cfff56a260008d6b2a5603000069522103d94cde6259ce76f49e736852e172e63e471a33be690ea6c509ffbb19ffe5ae252103f5b414ae18b3d838e5c7202d9d031e1af2bd3331736d0876cc2abf2269d3d10221027ee0cb50189ab566b1a801ff41064aadf900c8dddc35495684b0f76078745cd653ae00000000"),
    ];

    #[test]
    fn a_multisig_script_with_no_signature_beside_it_is_unsigned() {
        for (name, raw) in KEYLESS_MULTISIG {
            let t = parse(&unhex(raw)).expect(name);
            assert_eq!(t.unsigned_inputs, vec![0], "{name}");
        }
        // THE CONTROL: the same shape with a script that is no multisig. A
        // timelock branch is met by an empty item, so it stays as it was.
        let (_, p2wsh) = KEYLESS_MULTISIG[1];
        let t = parse(&unhex(&p2wsh.replace("53ae00000000", "53ac00000000"))).unwrap();
        assert!(t.every_input_signed);
    }

    /// What Bitcoin Core 31.1 `signrawtransactionwithwallet` returns
    /// ("complete": false) for an input it cannot sign: the witness script or
    /// the redeem script alone, whatever signatures it could make. Its
    /// `testmempoolaccept` refuses every row.
    const LONE_SCRIPT: [(&str, &str); 9] = [
        ("p2wsh_older_too_early", "020000000001016ba1300cc64f7b9610fd1756873a0e6fdbdbba093df5e60ecbd017c168b7c1ef0000000000fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b0125210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ad5ab200000000"),
        ("p2wsh_and_v_one_key_of_two", "02000000000101514a33829b8951920ea81750a66735e9a237bc060e908ad64ee9db61f77048c90100000000fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b0146210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ad2102c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5ac00000000"),
        ("p2wsh_older_key_not_here", "0200000000010133c8fbb222b524c332a9678fe326c53c040ca0ffafd74b8353b334c963306b1f01000000000100000001f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b01252102c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5ad51b200000000"),
        ("p2sh_p2wsh_older_too_early", "02000000000101e132e21edd683ce3b75b5a974af886ec5cec74d1559f3fe24d578170960cd9ed0000000023220020c1cf2070a1d3b3192622394e4220c261d423b9550abbd53543c8c9da95d868c3fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b0125210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ad5ab200000000"),
        ("p2sh_pkh_key_not_here", "0200000001ac39fc737716b35d0dd8e1461d66dbab3f84eeb5cac1ce4c6f0e6dce5672b868010000001a1976a914751e76e8199196d454941c45d1b3a323f1433bd688acfdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b00000000"),
        ("p2sh_pk_key_not_here", "0200000001f06edbed629a7d12353105d7fed7c2f2f24b365017ab4efab69a5bf277a13299010000002423210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798acfdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b00000000"),
        ("p2wsh_pk_key_not_here", "0200000000010121ad9a987ee61193804cf965614258efef04935d519425dc84a0adfc1dc036190000000000fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b0123210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ac00000000"),
        ("p2wsh_pkh_key_not_here", "02000000000101a147f6508b79ad11c460e41beb5dbe7eaf2022983ae0728f38cf75fa4538906f0100000000fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b011976a914751e76e8199196d454941c45d1b3a323f1433bd688ac00000000"),
        ("p2wsh_thresh_decaying_too_early", "020000000001017e8417e558c323b63f904669fa6a97bbde37320f502bdb17141412b5dfc64ff90100000000fdffffff01f0b9f505000000001600144bf8fa1d7a84ed04f4561ccf02e55bbc672ab56b0153210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ac7c2102c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5ac937c6300675ab2926893528700000000"),
    ];

    #[test]
    fn a_script_with_nothing_beside_it_is_unsigned() {
        let mut wrong = vec![];
        for (name, raw) in LONE_SCRIPT {
            if parse(&unhex(raw)).expect(name).unsigned_inputs != [0] {
                wrong.push(name);
            }
        }
        // Scripts as long as a taproot signature: `or_d(pk(A),and_v(v:pkh(B),
        // older(10)))` has 65 bytes, `and_v(and_v(v:pk(A),v:hash160(H)),older(10))` 64.
        let key = format!("21{}", "02".repeat(33));
        let script_65 = format!("{key}ac736476a914{}88ad5ab268", "33".repeat(20));
        let script_64 = format!("{key}ad82012088a914{}885ab2", "33".repeat(20));
        for (name, script) in [("script_65", script_65), ("script_64", script_64)] {
            let witness = format!("01{:02x}{script}", script.len() / 2);
            if parse(&one_input("00", Some(&witness)))
                .unwrap()
                .unsigned_inputs
                != [0]
            {
                wrong.push(name);
            }
        }
        assert!(wrong.is_empty(), "called signed: {wrong:#?}");
        // THE CONTROLS: one item that is a signature. BIP-340 test vector 1, bare
        // and with SIGHASH_ALL, and a P2PK scriptSig (block 170).
        let schnorr = "6896bd60eeae296db48a229ff71dfe071bde413e6d43f917dc8dcf8c78de33418906d11ac976abccb20b091292bff4ea897efcb639ea871cfa95f6de339e4b0a";
        for witness in [format!("0140{schnorr}"), format!("0141{schnorr}01")] {
            assert!(
                parse(&one_input("00", Some(&witness)))
                    .unwrap()
                    .every_input_signed
            );
        }
        let p2pk = "4847304402204e45e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8eca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d0901";
        assert!(parse(&one_input(p2pk, None)).unwrap().every_input_signed);
    }

    /// Multisig inputs with every number of signatures, in P2SH, P2WSH and
    /// P2SH-P2WSH, and mixed transactions with one half-signed input. A regtest
    /// node judged every input, and the same file is the device's. An empty item
    /// that stands for a missing signature is not a signature.
    #[test]
    fn a_half_signed_multisig_input_is_unsigned() {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/vectors/signed_multisig_v1.json"))
                .unwrap();
        let mut wrong = vec![];
        let mut names = vec![];
        for v in doc["vectors"].as_array().unwrap() {
            let name = v["name"].as_str().unwrap();
            names.push(name);
            let t = parse(&unhex(v["hex"].as_str().unwrap())).expect(name);
            assert_eq!(t.txid_display, v["txid"].as_str().unwrap(), "{name}");
            let want: Vec<usize> = serde_json::from_value(v["unsigned_inputs"].clone()).unwrap();
            if t.unsigned_inputs != want {
                wrong.push(format!("{name}: {:?}, want {want:?}", t.unsigned_inputs));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // The file holds what this test is for.
        for kind in ["p2sh", "p2wsh", "p2sh_p2wsh"] {
            for row in [
                "1of1_sigs1",
                "1of2_sigs1",
                "2of2_sigs1",
                "2of2_sigs2",
                "2of3_sigs1",
                "15of15_sigs14",
                "15of15_sigs15",
            ] {
                let row = format!("{kind}_{row}");
                assert!(names.contains(&row.as_str()), "no row {row}");
            }
        }
        assert_eq!(names.len(), 46);
    }

    /// The random comparison, kept: transactions of mixed input kinds with
    /// inputs left short or damaged. A regtest node judged every input, and
    /// `mt encode` every transaction when the file was made
    /// (`scripts/gen-tx-signed-mix.py`); the device's test reads the same file.
    #[test]
    fn random_transactions_agree_with_bitcoin_core_and_mt() {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/vectors/signed_random_v1.json"))
                .unwrap();
        let rows = doc["vectors"].as_array().unwrap();
        assert_eq!(rows.len(), 160);
        let (mut signed, mut wrong) = (0, vec![]);
        for v in rows {
            let name = v["name"].as_str().unwrap();
            let t = parse(&unhex(v["hex"].as_str().unwrap())).expect(name);
            assert_eq!(t.txid_display, v["txid"].as_str().unwrap(), "{name}");
            let want: Vec<usize> = serde_json::from_value(v["unsigned_inputs"].clone()).unwrap();
            if t.unsigned_inputs != want {
                let inputs = &v["inputs"];
                wrong.push(format!(
                    "{name} {inputs}: {:?}, want {want:?}",
                    t.unsigned_inputs
                ));
            }
            // What `mt encode` said: it refuses exactly the unsigned ones, and
            // names one of their unsigned inputs.
            match v["mt_refused_input"].as_u64() {
                Some(i) => assert!(want.contains(&(i as usize)), "{name}: mt names {i}"),
                None => assert!(want.is_empty(), "{name}: mt took it"),
            }
            signed += usize::from(want.is_empty());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(signed, 77);
    }

    /// Random transactions with inputs of every kind, finished and not, each
    /// judged by Bitcoin Core (`scripts/gen-tx-signed-rule.py`). `says` is the
    /// answer without the script an input spends; the device's test reads the same
    /// file.
    #[test]
    fn every_kind_of_input_gets_the_answer_it_shows() {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/vectors/signed_rule_v1.json")).unwrap();
        let rows = doc["vectors"].as_array().unwrap();
        assert_eq!(rows.len(), 500);
        let mut wrong = vec![];
        // Where the answer is not Bitcoin Core's, by form.
        let (mut missed, mut refused) = (vec![], vec![]);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for v in rows {
            let name = v["name"].as_str().unwrap();
            let t = parse(&unhex(v["hex"].as_str().unwrap())).expect(name);
            for (i, input) in v["inputs"].as_array().unwrap().iter().enumerate() {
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
                    wrong.push(format!("{name} {i} {kind} {form}: {got}"));
                }
                match (got, input["core"].as_bool().unwrap()) {
                    ("signed", false) => missed.push(form.clone()),
                    ("unsigned", true) => refused.push(form.clone()),
                    _ => {}
                }
                *seen.entry(format!("{kind} {form}")).or_default() += 1;
            }
        }
        assert!(wrong.is_empty(), "{} inputs: {wrong:#?}", wrong.len());
        for l in [&mut missed, &mut refused] {
            l.sort();
            l.dedup();
        }
        assert_eq!(
            missed,
            [
                "no_dummy",
                "no_signature_beside_script",
                "p2wsh_item_too_many"
            ]
        );
        assert_eq!(
            refused,
            [
                "bare_branch_empty_last",
                "bare_extra_empty",
                "bare_slots_last_filled"
            ]
        );
        // The file holds what this test is for.
        for row in [
            "bare_multisig part_unpadded",
            "p2wpkh empty_signature",
            "p2pkh empty_signature",
            "p2pkh_uncompressed empty_signature",
            "p2sh_p2wpkh empty_signature",
            "p2wsh_timelock complete",
            "taproot_key_all signature_begins_04",
            "taproot_script_empty_item complete",
        ] {
            assert!(seen.contains_key(row), "no input {row}: {seen:#?}");
        }
    }

    /// Bare inputs, and the scripts that look like one: `mt encode`'s own rows
    /// (mnemonic-transaction `bare_multisig_signed_v1.json`, copied unchanged).
    #[test]
    fn a_bare_input_gets_the_answer_mt_gives() {
        let doc: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/vectors/bare_multisig_signed_v1.json"
        ))
        .unwrap();
        let rows = doc["vectors"].as_array().unwrap();
        assert_eq!(rows.len(), 149);
        let mut wrong = vec![];
        for v in rows {
            let name = v["name"].as_str().unwrap();
            let t = parse(&unhex(v["hex"].as_str().unwrap())).expect(name);
            let i = v["input"].as_u64().unwrap_or(0) as usize;
            let unknown: Vec<usize> = t.signature_count_unknown.iter().map(|u| u.0).collect();
            let want: (&[usize], &[usize]) = match v["script_sig_alone"].as_str().unwrap() {
                "signed" => (&[], &[]),
                "not_signed" => (&[i], &[]),
                "cannot_tell" => (&[], &[i]),
                other => panic!("{other}"),
            };
            if (&t.unsigned_inputs[..], &unknown[..]) != want {
                wrong.push(format!("{name}: {:?} {unknown:?}", t.unsigned_inputs));
            }
        }
        assert!(wrong.is_empty(), "{} rows: {wrong:#?}", wrong.len());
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
        for finished in [format!("00{sig}{sig}"), format!("0000{sig}{sig}")] {
            let t = with(&finished);
            assert!(t.every_input_signed, "{finished}");
            assert!(t.signature_count_unknown.is_empty(), "{finished}");
        }
    }

    /// 71 bytes with the shape of a DER signature and its hash type byte.
    fn one_signature() -> String {
        format!(
            "3044022{}0220{}01",
            format_args!("0{}", "11".repeat(32)),
            "22".repeat(32)
        )
    }

    /// Every push opcode counts, as `mt` reads them; an input with any other
    /// opcode is not judged.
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
                assert!(t.every_input_signed, "{push} {other}");
                assert!(t.signature_count_unknown.is_empty(), "{push} {other}");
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
        // A script with a timelock branch, and a key beside anything with bytes.
        assert!(wit("02000451b27551").every_input_signed);
        assert!(wit(&format!("0300010121{short}")).every_input_signed);
        // 33 bytes that begin with neither 02 nor 03.
        assert!(wit(&format!("020021c0{}", "11".repeat(32))).every_input_signed);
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
        // THE CONTROL: two items with a byte in them are left as they were.
        assert!(
            parse(&one_input("0401510151", None))
                .unwrap()
                .every_input_signed
        );
    }

    #[test]
    fn a_witness_of_only_empty_items_is_unsigned() {
        for witness in ONLY_EMPTY_ITEMS {
            let t = parse(&one_input("00", Some(witness))).expect(witness);
            assert_eq!(t.unsigned_inputs, vec![0], "{witness}");
        }
        assert!(
            parse(&one_input("00", Some("0201510151")))
                .unwrap()
                .every_input_signed
        );
    }

    /// Real transactions from a regtest node, one row per kind of input; the
    /// same file is the device's (`seedhammer` `mt/testdata/`). The node
    /// accepted every signed row and refused every row with a witness removed.
    fn signed_input_vectors() -> Vec<(String, Vec<u8>, String, Vec<usize>)> {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/vectors/signed_inputs_v1.json"))
                .unwrap();
        doc["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                (
                    v["name"].as_str().unwrap().to_string(),
                    unhex(v["hex"].as_str().unwrap()),
                    v["txid"].as_str().unwrap().to_string(),
                    v["unsigned_inputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|i| i.as_u64().unwrap() as usize)
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn every_kind_of_signed_input_is_taken() {
        let rows = signed_input_vectors();
        let signed: Vec<&str> = rows
            .iter()
            .filter(|r| r.3.is_empty())
            .map(|r| r.0.as_str())
            .collect();
        assert_eq!(
            signed,
            [
                "p2pkh",
                "p2sh_multisig",
                "p2wpkh",
                "p2wsh",
                "p2sh_p2wpkh",
                "p2sh_p2wsh",
                "taproot_key_path",
                "taproot_script_path",
                "bare_multisig",
            ]
        );
        for (name, raw, txid, _) in rows.iter().filter(|r| r.3.is_empty()) {
            let t = parse(raw).expect(name);
            assert_eq!(&t.txid_display, txid, "{name}");
            assert!(t.every_input_signed, "{name}: {:?}", t.unsigned_inputs);
        }
    }

    #[test]
    fn a_vector_with_a_witness_removed_names_its_unsigned_input() {
        let rows = signed_input_vectors();
        let mut seen = 0;
        for (name, raw, txid, unsigned) in rows.iter().filter(|r| r.0.ends_with("_witness_removed"))
        {
            let t = parse(raw).expect(name);
            assert_eq!(&t.txid_display, txid, "{name}");
            assert_eq!(&t.unsigned_inputs, unsigned, "{name}");
            seen += 1;
        }
        assert_eq!(seen, 3);
    }

    /// Bare multisig as the signer writes it with no key, and signed inputs
    /// with every item replaced by an empty one. The node refused each.
    #[test]
    fn a_vector_of_only_empty_items_is_unsigned() {
        let rows = signed_input_vectors();
        let mut seen = vec![];
        for (name, raw, txid, unsigned) in rows
            .iter()
            .filter(|r| !r.3.is_empty() && !r.0.ends_with("_witness_removed"))
        {
            let t = parse(raw).expect(name);
            assert_eq!(&t.txid_display, txid, "{name}");
            assert_eq!(&t.unsigned_inputs, unsigned, "{name}");
            seen.push(name.as_str());
        }
        assert_eq!(
            seen,
            [
                "bare_multisig_no_keys",
                "p2pkh_script_sig_of_empty_pushes",
                "p2wpkh_witness_of_empty_items",
            ]
        );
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
