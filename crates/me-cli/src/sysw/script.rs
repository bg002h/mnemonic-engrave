//! Whether the script an input spends has all it asks for.
//!
//! [`holds`] runs the script on the items beside it, as Bitcoin Core does
//! (`EvalScript`), and says whether it ends with true and nothing else. So the
//! number of signatures, and the branch that asks for them, are read from the script
//! itself: `thresh`, a choice between multisigs and taproot's `multi_a` are no special
//! cases.
//!
//! Two things stay open. An item with the shape of a signature counts as a good one
//! where one is asked for: no signature is verified. A timelock counts as met: that is
//! no question of signatures.
//!
//! What this does not know counts as not finished: an opcode that is disabled, unknown
//! or left for later (OP_SUCCESS), and a script cut short. Core's standard rules hold
//! too, because a node passes on nothing that breaks them: a multisig's first item is
//! empty, so are the items of a failed check, a branch in a witness is chosen by an
//! empty item or 01, and no item is left over.
//!
//! The rule is that of the SeedHammer fork (`mt/script.go`). The two are bound by
//! `tests/vectors/signed_by_script_v1.json`, which Bitcoin Core judged.

use super::tx::{is_public_key, is_signature, is_taproot_signature};
use bitcoin::hashes::{hash160, ripemd160, sha1, sha256, sha256d, Hash};

/// The rules a script is run by, which go by where it stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Rules {
    /// P2SH.
    Legacy,
    /// P2WSH (BIP-143).
    WitnessV0,
    /// A taproot leaf (BIP-342).
    Tapscript,
}

/// The most items a script may have (`MAX_STACK_SIZE`), and the most bytes in one
/// (`MAX_SCRIPT_ELEMENT_SIZE`).
const MAX_ITEMS: usize = 1000;
const MAX_ITEM: usize = 520;

pub(super) fn holds(script: &[u8], items: &[&[u8]], rules: Rules) -> bool {
    run(script, items, rules).is_some()
}

/// Whether an item is a whole script with an opcode that checks a signature.
/// OP_CHECKSIGADD is one in a taproot leaf only.
pub(super) fn checks_signature(item: &[u8], rules: Rules) -> bool {
    let (mut rest, mut found) = (item, false);
    while !rest.is_empty() {
        let Some((op, _, next)) = next_op(rest) else {
            return false;
        };
        found |= matches!(op, 0xac..=0xaf) || (op == 0xba && rules == Rules::Tapscript);
        rest = next;
    }
    found
}

fn run(script: &[u8], items: &[&[u8]], rules: Rules) -> Option<()> {
    if items.iter().any(|item| item.len() > MAX_ITEM) {
        return None;
    }
    let mut r = Run {
        stack: items.iter().map(|item| item.to_vec()).collect(),
        alt: vec![],
        branches: vec![],
        not_run: 0,
        rules,
    };
    let mut rest = script;
    while !rest.is_empty() {
        let (op, data, next) = next_op(rest)?;
        if data.len() > MAX_ITEM || never(op, rules) {
            return None;
        }
        r.step(op, data)?;
        if r.stack.len() + r.alt.len() > MAX_ITEMS {
            return None;
        }
        rest = next;
    }
    (r.branches.is_empty() && r.stack.len() == 1 && truth(&r.stack[0])).then_some(())
}

/// One opcode, the data of a push, and what follows. `None` for a push cut short.
pub(super) fn next_op(script: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&op, rest) = script.split_first()?;
    let (len, rest) = match (op, rest) {
        (0..=0x4b, t) => (usize::from(op), t),
        (0x4c, [n, t @ ..]) => (usize::from(*n), t),
        (0x4d, [a, b, t @ ..]) => (usize::from(u16::from_le_bytes([*a, *b])), t),
        (0x4e, [a, b, c, d, t @ ..]) => (u32::from_le_bytes([*a, *b, *c, *d]) as usize, t),
        (0x4c..=0x4e, _) => return None,
        (_, t) => (0, t),
    };
    (len <= rest.len()).then(|| (op, &rest[..len], &rest[len..]))
}

/// The opcodes that end a script even in a branch that is not run: the disabled ones
/// with OP_VERIF and OP_VERNOTIF, in a leaf the OP_SUCCESS ones too, and in P2SH
/// OP_CODESEPARATOR.
fn never(op: u8, rules: Rules) -> bool {
    matches!(op, 0x65 | 0x66 | 0x7e..=0x81 | 0x83..=0x86 | 0x8d | 0x8e | 0x95..=0x99)
        || (rules == Rules::Legacy && op == 0xab)
        || (rules == Rules::Tapscript && matches!(op, 0x50 | 0x62 | 0x89 | 0x8a | 0xbb..=0xfe))
}

/// An item as a yes or no: zero in any length, and negative zero, is no.
fn truth(item: &[u8]) -> bool {
    match item.split_last() {
        Some((last, before)) => before.iter().any(|b| *b != 0) || !matches!(last, 0 | 0x80),
        None => false,
    }
}

fn number_item(v: i64) -> Vec<u8> {
    let mut bytes = v.unsigned_abs().to_le_bytes().to_vec();
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    if bytes.last().is_some_and(|b| b & 0x80 != 0) {
        bytes.push(0);
    }
    if v < 0 {
        *bytes.last_mut().expect("a negative number has a byte") |= 0x80;
    }
    bytes
}

/// A number of up to 4 bytes, in its shortest form.
fn number(item: &[u8]) -> Option<i64> {
    let (last, before) = match item.split_last() {
        None => return Some(0),
        Some(_) if item.len() > 4 => return None,
        Some(parts) => parts,
    };
    let v = before
        .iter()
        .rev()
        .fold(i64::from(last & 0x7f), |v, b| (v << 8) | i64::from(*b));
    let v = if last & 0x80 == 0 { v } else { -v };
    (number_item(v) == item).then_some(v)
}

struct Run {
    stack: Vec<Vec<u8>>,
    alt: Vec<Vec<u8>>,
    /// Of each open OP_IF, whether its present branch is run.
    branches: Vec<bool>,
    /// How many of them are not run. Counted, because a hand-made script opens a
    /// hundred thousand, and a look at each for every opcode takes minutes.
    not_run: usize,
    rules: Rules,
}

impl Run {
    fn push(&mut self, item: impl Into<Vec<u8>>) -> Option<()> {
        self.stack.push(item.into());
        Some(())
    }

    fn pop(&mut self) -> Option<Vec<u8>> {
        self.stack.pop()
    }

    /// The top `n` items, the deepest first.
    fn take(&mut self, n: usize) -> Option<Vec<Vec<u8>>> {
        let at = self.stack.len().checked_sub(n)?;
        Some(self.stack.split_off(at))
    }

    fn number(&mut self) -> Option<i64> {
        number(&self.pop()?)
    }

    /// The result of a check, or for its VERIFY form the wish that it be true.
    fn answer(&mut self, yes: bool, verify: bool) -> Option<()> {
        match verify {
            true => yes.then_some(()),
            false => self.push(number_item(i64::from(yes))),
        }
    }

    /// Takes `n` items and puts these back, each by its place from the top.
    fn moves(&mut self, n: usize, put: &[usize]) -> Option<()> {
        let items = self.take(n)?;
        let back = put.iter().map(|from_top| items[n - 1 - from_top].clone());
        self.stack.extend(back);
        Some(())
    }

    fn step(&mut self, op: u8, data: &[u8]) -> Option<()> {
        let run = self.not_run == 0;
        match op {
            // OP_IF, OP_NOTIF
            0x63 | 0x64 => {
                let mut taken = false;
                if run {
                    let item = self.pop()?;
                    if self.rules != Rules::Legacy && !matches!(item[..], [] | [1]) {
                        return None;
                    }
                    taken = truth(&item) == (op == 0x63);
                }
                self.branches.push(taken);
                self.not_run += usize::from(!taken);
                return Some(());
            }
            // OP_ELSE
            0x67 => {
                let last = self.branches.last_mut()?;
                *last = !*last;
                match *last {
                    true => self.not_run -= 1,
                    false => self.not_run += 1,
                }
                return Some(());
            }
            // OP_ENDIF
            0x68 => {
                let taken = self.branches.pop()?;
                self.not_run -= usize::from(!taken);
                return Some(());
            }
            _ if !run => return Some(()),
            _ => {}
        }
        match op {
            0..=0x4e => self.push(data),
            // OP_1NEGATE, OP_1 to OP_16
            0x4f | 0x51..=0x60 => self.push(number_item(i64::from(op) - 0x50)),
            // OP_NOP, OP_CODESEPARATOR
            0x61 | 0xab => Some(()),
            // OP_CHECKLOCKTIMEVERIFY, OP_CHECKSEQUENCEVERIFY
            0xb1 | 0xb2 => self.stack.last().map(|_| ()),
            // OP_VERIFY
            0x69 => truth(&self.pop()?).then_some(()),
            // OP_TOALTSTACK, OP_FROMALTSTACK
            0x6b => {
                let item = self.pop()?;
                self.alt.push(item);
                Some(())
            }
            0x6c => {
                let item = self.alt.pop()?;
                self.push(item)
            }
            0x6d => self.moves(2, &[]),                 // OP_2DROP
            0x6e => self.moves(2, &[1, 0, 1, 0]),       // OP_2DUP
            0x6f => self.moves(3, &[2, 1, 0, 2, 1, 0]), // OP_3DUP
            0x70 => self.moves(4, &[3, 2, 1, 0, 3, 2]), // OP_2OVER
            0x71 => self.moves(6, &[3, 2, 1, 0, 5, 4]), // OP_2ROT
            0x72 => self.moves(4, &[1, 0, 3, 2]),       // OP_2SWAP
            0x75 => self.moves(1, &[]),                 // OP_DROP
            0x76 => self.moves(1, &[0, 0]),             // OP_DUP
            0x77 => self.moves(2, &[0]),                // OP_NIP
            0x78 => self.moves(2, &[1, 0, 1]),          // OP_OVER
            0x7b => self.moves(3, &[1, 0, 2]),          // OP_ROT
            0x7c => self.moves(2, &[0, 1]),             // OP_SWAP
            0x7d => self.moves(2, &[0, 1, 0]),          // OP_TUCK
            // OP_IFDUP
            0x73 => {
                let item = self.stack.last()?.clone();
                match truth(&item) {
                    true => self.push(item),
                    false => Some(()),
                }
            }
            // OP_DEPTH
            0x74 => self.push(number_item(self.stack.len() as i64)),
            // OP_PICK, OP_ROLL
            0x79 | 0x7a => {
                let from_top = usize::try_from(self.number()?).ok()?;
                let at = self.stack.len().checked_sub(from_top + 1)?;
                let item = match op {
                    0x79 => self.stack[at].clone(),
                    _ => self.stack.remove(at),
                };
                self.push(item)
            }
            // OP_SIZE
            0x82 => {
                let len = self.stack.last()?.len();
                self.push(number_item(len as i64))
            }
            // OP_EQUAL, OP_EQUALVERIFY
            0x87 | 0x88 => {
                let same = self.pop()? == self.pop()?;
                self.answer(same, op == 0x88)
            }
            0x8b..=0xa5 => self.arithmetic(op),
            0xa6 => self.hash(|b| ripemd160::Hash::hash(b).to_byte_array().to_vec()),
            0xa7 => self.hash(|b| sha1::Hash::hash(b).to_byte_array().to_vec()),
            0xa8 => self.hash(|b| sha256::Hash::hash(b).to_byte_array().to_vec()),
            0xa9 => self.hash(|b| hash160::Hash::hash(b).to_byte_array().to_vec()),
            0xaa => self.hash(|b| sha256d::Hash::hash(b).to_byte_array().to_vec()),
            // OP_CHECKSIG, OP_CHECKSIGVERIFY
            0xac | 0xad => {
                let (key, item) = (self.pop()?, self.pop()?);
                let yes = self.signed(&item, &key)?;
                self.answer(yes, op == 0xad)
            }
            0xae | 0xaf => self.multisig(op == 0xaf),
            // OP_CHECKSIGADD
            0xba if self.rules == Rules::Tapscript => {
                let (key, n, item) = (self.pop()?, self.number()?, self.pop()?);
                let yes = self.signed(&item, &key)?;
                self.push(number_item(n + i64::from(yes)))
            }
            _ => None,
        }
    }

    fn hash(&mut self, of: fn(&[u8]) -> Vec<u8>) -> Option<()> {
        let item = self.pop()?;
        self.push(of(&item))
    }

    fn arithmetic(&mut self, op: u8) -> Option<()> {
        let b = self.number()?;
        let one = match op {
            0x8b => Some(b + 1),             // OP_1ADD
            0x8c => Some(b - 1),             // OP_1SUB
            0x8f => Some(-b),                // OP_NEGATE
            0x90 => Some(b.abs()),           // OP_ABS
            0x91 => Some(i64::from(b == 0)), // OP_NOT
            0x92 => Some(i64::from(b != 0)), // OP_0NOTEQUAL
            _ => None,
        };
        if let Some(v) = one {
            return self.push(number_item(v));
        }
        let a = self.number()?;
        let v = match op {
            0x93 => a + b,                                         // OP_ADD
            0x94 => a - b,                                         // OP_SUB
            0x9a => i64::from(a != 0 && b != 0),                   // OP_BOOLAND
            0x9b => i64::from(a != 0 || b != 0),                   // OP_BOOLOR
            0x9c | 0x9d => return self.answer(a == b, op == 0x9d), // OP_NUMEQUAL(VERIFY)
            0x9e => i64::from(a != b),                             // OP_NUMNOTEQUAL
            0x9f => i64::from(a < b),                              // OP_LESSTHAN
            0xa0 => i64::from(a > b),                              // OP_GREATERTHAN
            0xa1 => i64::from(a <= b),                             // OP_LESSTHANOREQUAL
            0xa2 => i64::from(a >= b),                             // OP_GREATERTHANOREQUAL
            0xa3 => a.min(b),                                      // OP_MIN
            0xa4 => a.max(b),                                      // OP_MAX
            // OP_WITHIN: a number, the least one, and the one after the greatest.
            0xa5 => i64::from((a..b).contains(&self.number()?)),
            _ => return None,
        };
        self.push(number_item(v))
    }

    /// One item where a script asks for a signature of this key: a good one, none (an
    /// empty item), or something else, which ends the script (BIP-146, BIP-342). So
    /// does a key that these rules do not take.
    fn signed(&self, item: &[u8], key: &[u8]) -> Option<bool> {
        let (key_fits, shape): (bool, fn(&[u8]) -> bool) = match self.rules {
            Rules::Legacy => (is_public_key(key), is_signature),
            Rules::WitnessV0 => (is_public_key(key) && key.len() == 33, is_signature),
            Rules::Tapscript => (key.len() == 32, is_taproot_signature),
        };
        match item {
            _ if !key_fits => None,
            [] => Some(false),
            _ => shape(item).then_some(true),
        }
    }

    /// OP_CHECKMULTISIG and its VERIFY form: an empty item, `k` signatures, `k`, `n`
    /// keys, `n`.
    fn multisig(&mut self, verify: bool) -> Option<()> {
        if self.rules == Rules::Tapscript {
            return None;
        }
        let n = usize::try_from(self.number()?).ok().filter(|n| *n <= 20)?;
        let keys = self.take(n)?;
        let k = usize::try_from(self.number()?).ok().filter(|k| *k <= n)?;
        let items = self.take(k)?;
        if !self.pop()?.is_empty() {
            return None;
        }
        // Any key of the script may have made a signature: each must be one that these
        // rules take.
        let mut held = 0;
        for item in &items {
            let answers: Option<Vec<bool>> = keys.iter().map(|k| self.signed(item, k)).collect();
            held += usize::from(answers?.contains(&true));
        }
        // All of them, or all empty: anything between fails whole (BIP-146).
        if held != 0 && held != k {
            return None;
        }
        self.answer(held == k, verify)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tx::tests::unhex;
    use super::*;

    /// Whether `script` holds on `items`, in a witness of version 0.
    fn v0(script: &str, items: &[&str]) -> bool {
        with(script, items, Rules::WitnessV0)
    }

    fn with(script: &str, items: &[&str], rules: Rules) -> bool {
        let items: Vec<Vec<u8>> = items.iter().map(|i| unhex(i)).collect();
        let items: Vec<&[u8]> = items.iter().map(Vec::as_slice).collect();
        holds(&unhex(script), &items, rules)
    }

    /// Each opcode, with what it leaves compared inside the script.
    #[test]
    fn every_opcode_does_what_bitcoin_core_does() {
        for (script, items, want) in [
            // Numbers.
            ("8b5387", &["02"][..], true),
            ("8c5187", &["02"], true),
            ("8f4f87", &["01"], true),
            ("905287", &["82"], true),
            ("91", &[""], true),
            ("91", &["01"], false),
            ("92", &["05"], true),
            ("935587", &["02", "03"], true),
            ("945187", &["03", "02"], true),
            ("944f87", &["02", "03"], true),
            ("9a", &["01", "02"], true),
            ("9a", &["01", ""], false),
            ("9b", &["", "02"], true),
            ("9c", &["04", "04"], true),
            ("9d51", &["04", "05"], false),
            ("9e", &["04", "05"], true),
            ("9f", &["04", "05"], true),
            ("9f", &["05", "05"], false),
            ("a0", &["05", "04"], true),
            ("a1", &["05", "05"], true),
            ("a2", &["05", "05"], true),
            ("a2", &["04", "05"], false),
            ("a35487", &["04", "05"], true),
            ("a45587", &["04", "05"], true),
            ("a5", &["03", "03", "05"], true),
            ("a5", &["05", "03", "05"], false),
            // A number has its shortest form and up to 4 bytes.
            ("8b", &["0200"], false),
            ("8b", &["ffffff7f"], true),
            ("8b", &["ffffffff00"], false),
            // Moves. What is left is compared from the top down.
            ("6b6c", &["01"], true),
            ("6c", &["01"], false),
            ("6d", &["01", "02", "03"], true),
            ("6e528851885287", &["01", "02"], false),
            ("6e52885188528851 87", &["01", "02"], true),
            ("6f538852885188538852885187", &["01", "02", "03"], true),
            (
                "70528851885488538852885187",
                &["01", "02", "03", "04"],
                true,
            ),
            (
                "71528851885688558854885387",
                &["01", "02", "03", "04", "05", "06"],
                true,
            ),
            ("7252885188548853 87", &["01", "02", "03", "04"], true),
            ("75", &["01", "02"], true),
            ("7687", &["07"], true),
            ("775287", &["01", "02"], true),
            ("77", &["01", "02"], true),
            ("7851885288 5187", &["01", "02"], true),
            ("7b518853885287", &["01", "02", "03"], true),
            ("7c51885287", &["01", "02"], true),
            ("7d528851885287", &["01", "02"], true),
            ("7387", &["05"], true),
            ("7387", &[""], false),
            ("74528853885287", &["02", "03"], true),
            ("51795288538852885187", &["01", "02", "03"], true),
            ("517a528853885187", &["01", "02", "03"], true),
            ("4f79", &["01"], false),
            ("5179", &["01"], false),
            ("82538803aabbcc87", &["aabbcc"], true),
            // Hashes of "abc".
            (
                "a6148eb208f7e05d987a9b044a8e98c6b087f15a0bfc87",
                &["616263"],
                true,
            ),
            (
                "a714a9993e364706816aba3e25717850c26c9cd0d89d87",
                &["616263"],
                true,
            ),
            (
                "a820ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad87",
                &["616263"],
                true,
            ),
            (
                "a914bb1be98c142444d7a56aa3981c3942a978e4dc3387",
                &["616263"],
                true,
            ),
            (
                "aa204f8b42c22dd3729b519ba6f68d2da7cc5b2d606d05daed5ad5128cc03e6c635887",
                &["616263"],
                true,
            ),
            // Branches.
            ("6351670068", &["01"], true),
            ("6351670068", &[""], false),
            ("6451670068", &[""], true),
            ("63516700", &["01"], false),
            ("6751", &[], false),
            ("6851", &[], false),
            ("6351670068", &["02"], false),
            // Timelocks count as met, and need an item.
            ("5ab1", &[], true),
            ("5ab2", &[], true),
            ("b2", &[], false),
            // Left over, or nothing left.
            ("51", &["01"], false),
            ("", &[], false),
            ("", &["01"], true),
            ("", &["80"], false),
            ("", &["0080"], false),
            ("", &["8000"], true),
            // Disabled, unknown, or a push cut short: also in a branch not run.
            ("0063ac6851", &[], true),
            ("00637e6851", &[], false),
            ("0063656851", &[], false),
            ("5150", &[], false),
            ("51ff", &[], false),
            ("5102aa", &[], false),
        ] {
            let script = script.replace(' ', "");
            assert_eq!(v0(&script, items), want, "{script} {items:?}");
        }
        // In P2SH any item chooses a branch.
        assert!(with("6351670068", &["02"], Rules::Legacy));
        // OP_SUCCESS in a leaf is left for later.
        assert!(v0("0063506851", &[]));
        assert!(!with("0063506851", &[], Rules::Tapscript));
    }

    /// 100,000 open branches, run and not run. With a look at each of them for every
    /// opcode this takes minutes.
    #[test]
    fn a_script_of_a_hundred_thousand_open_branches_is_read_at_once() {
        let start = std::time::Instant::now();
        let n = 100_000;
        let run = format!("{}51{}", "5163".repeat(n), "68".repeat(n));
        assert!(v0(&run, &[]));
        // The last one not run, and then its other half.
        let (open, close) = ("5163".repeat(n), "68".repeat(n - 1));
        let other = format!("{open}006352675168516875{close}");
        assert!(v0(&other, &[]));
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn a_check_asks_for_every_signature_and_for_nothing_in_place_of_one() {
        let sig = format!("3044022001{0}022001{0}01", "11".repeat(31));
        let (key, x_only) = (format!("02{}", "22".repeat(32)), "22".repeat(32));
        let long = format!("04{}", "22".repeat(64));
        let schnorr = "33".repeat(64);
        let one = format!("21{key}ac");
        assert!(v0(&one, &[&sig]));
        for item in ["", "ff", "01", &schnorr] {
            assert!(!v0(&one, &[item]), "{item}");
        }
        assert!(!v0(&format!("41{long}ac"), &[&sig]));
        assert!(with(&format!("41{long}ac"), &[&sig], Rules::Legacy));

        let multi = format!("52{0}{0}{0}53ae", format!("21{key}"));
        for (items, want) in [
            (vec!["", &sig, &sig], true),
            (vec!["", &sig], false),
            (vec![&sig[..], &sig], false),
            (vec!["", "", &sig], false),
            (vec!["", &sig, ""], false),
            (vec!["", &sig, "ff"], false),
            (vec!["01", &sig, &sig], false),
            (vec!["", "", &sig, &sig], false),
            (vec!["", &sig, &sig, &sig], false),
        ] {
            assert_eq!(v0(&multi, &items), want, "{items:?}");
            assert_eq!(with(&multi, &items, Rules::Legacy), want, "{items:?}");
        }
        assert!(!with(&multi, &["", &sig, &sig], Rules::Tapscript));

        // or_d(pk(A),pk(B)) and or_d(multi(2,A,A,A),pk(B)): only empty items lead to B. A
        // part of the signatures, or something else, ends the script (BIP-146).
        let either = format!("{one}736421{key}ac68");
        let or_multi = format!("{multi}736421{key}ac68");
        for (script, items, want) in [
            (&either, vec![&sig[..], ""], true),
            (&either, vec![&sig, "ff"], false),
            (&or_multi, vec![&sig, "", "", ""], true),
            (&or_multi, vec![&sig, "", &sig, ""], false),
            (&or_multi, vec![&sig, "", "", &sig], false),
        ] {
            assert_eq!(v0(script, &items), want, "{items:?}");
        }

        // multi_a(2,A,B,C): the item of A is on top.
        let leaf = format!("20{x_only}ac20{x_only}ba20{x_only}ba529c");
        for (items, want) in [
            (["", &schnorr[..], &schnorr], true),
            ([&schnorr, "", &schnorr], true),
            (["", "", &schnorr], false),
            ([&schnorr, &schnorr, &schnorr], false),
            (["", "ff", &schnorr], false),
            (["", &sig, &schnorr], false),
        ] {
            assert_eq!(with(&leaf, &items, Rules::Tapscript), want, "{items:?}");
        }
        assert!(!v0(&leaf, &["", &schnorr, &schnorr]));
    }
}
