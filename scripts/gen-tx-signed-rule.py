#!/usr/bin/env python3
"""Make random transactions with inputs of every kind, some finished and some not,
with Bitcoin Core's verdict and what `me` and the device say of each input. Forms
that no signer writes are among them; gen-tx-signed-core.py has Core's own signer.

The input comes first and its items are written from it, so the row knows whether
it is finished (`core`). A regtest node judges each whole transaction (a block
that holds it is valid, `generateblock`); nothing is written unless it agrees with
how every row was built. `says` is the answer of a reader that sees only the
transaction and not the script it spends: `signed`, `unsigned`, or `unknown` (a
bare multisig's signatures, and nothing that says how many are needed).

`says` is not always `core`. The forms where it differs are in FORMS_MISSED (not
finished, and nothing in the input shows it) and FORMS_REFUSED (finished, in a
shape no wallet writes, or needing no signature).

Keys are children of BIP-32 test vector 1's master key (published). The tests read
the rows in signed_shared_v1.json (tx-signed-shared.py, from `rule`).

Usage: scripts/gen-tx-signed-rule.py <new-empty-datadir> <count> <seed> <out.json>
Needs bitcoind and bitcoin-cli on PATH.
"""

import hashlib
import importlib
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ec = importlib.import_module("gen-multisig-files")

RPCPORT = 18963
COIN, PAID = 100_000, 90_000
SUBSIDY = 50 * 100_000_000
# Not finished, and nothing in the input shows it.
FORMS_MISSED = {"no_dummy"}
# Finished: an empty item more than the script reads, or one that picks a branch,
# or a branch that asks for no signature, so that anyone can take the coin.
FORMS_REFUSED = {"bare_extra_empty", "bare_branch_empty_last", "bare_slots_last_filled", "no_signature_needed"}


def sha(b):
    return hashlib.sha256(b).digest()


def h160(b):
    return hashlib.new("ripemd160", sha(b)).digest()


def tagged(tag, b):
    return sha(sha(tag) * 2 + b)


def varint(n):
    return bytes([n]) if n < 0xFD else b"\xfd" + n.to_bytes(2, "little")


def push(data):
    n = len(data)
    if n < 0x4C:
        return bytes([n]) + data
    return (b"\x4c" + bytes([n]) if n < 0x100 else b"\x4d" + n.to_bytes(2, "little")) + data


def op_n(n):
    return bytes([0x50 + n])


def point(k):
    c = ec.public(k)
    x = int.from_bytes(c[1:], "big")
    y = pow(x**3 + 7, (ec.P + 1) // 4, ec.P)
    return (x, y if y % 2 == c[0] - 2 else ec.P - y)


class Key:
    def __init__(self, number):
        self.d = ec.master(0).child(ec.H + number).key
        x, y = point(self.d)
        self.x = x.to_bytes(32, "big")
        self.pub = bytes([2 + y % 2]) + self.x
        self.full = b"\x04" + self.x + y.to_bytes(32, "big")
        self.even = self.d if y % 2 == 0 else ec.N - self.d

    def ecdsa(self, digest):
        """A low-S DER signature with the SIGHASH_ALL byte."""
        k = int.from_bytes(sha(self.d.to_bytes(32, "big") + digest), "big") % ec.N
        r = point(k)[0] % ec.N
        s = pow(k, -1, ec.N) * (int.from_bytes(digest, "big") + r * self.d) % ec.N
        s = min(s, ec.N - s)

        def number(v):
            b = v.to_bytes(33, "big").lstrip(b"\x00")
            b = b"\x00" + b if b[0] & 0x80 else b
            return b"\x02" + bytes([len(b)]) + b

        body = number(r) + number(s)
        return b"\x30" + bytes([len(body)]) + body + b"\x01"


def schnorr(d, digest, first=None):
    """BIP-340. With `first`, the nonce is drawn until the signature begins so."""
    x, y = point(d)
    d = d if y % 2 == 0 else ec.N - d
    salt = 0
    while True:
        k = tagged(b"BIP0340/nonce", d.to_bytes(32, "big") + digest + salt.to_bytes(4, "big"))
        k = int.from_bytes(k, "big") % ec.N
        rx, ry = point(k)
        r = rx.to_bytes(32, "big")
        if first is None or r[0] == first:
            break
        salt += 1
    k = k if ry % 2 == 0 else ec.N - k
    e = tagged(b"BIP0340/challenge", r + x.to_bytes(32, "big") + digest)
    return r + ((k + int.from_bytes(e, "big") * d) % ec.N).to_bytes(32, "big")


def p2pk(key):
    return push(key.pub) + b"\xac"


def p2pkh(pub):
    return b"\x76\xa9" + push(h160(pub)) + b"\x88\xac"


def multisig(k, pubs):
    return op_n(k) + b"".join(push(p) for p in pubs) + op_n(len(pubs)) + b"\xae"


def leaf(script):
    return tagged(b"TapLeaf", b"\xc0" + varint(len(script)) + script)


class Tx:
    """A version 2 transaction with one output."""

    def __init__(self, inputs, pay):
        self.inputs = inputs
        self.outputs = pay

    def outpoint(self, i):
        txid, vout = i["coin"]
        return bytes.fromhex(txid)[::-1] + vout.to_bytes(4, "little")

    def sequence(self, i):
        return i.get("sequence", 0xFFFFFFFD).to_bytes(4, "little")

    def outs(self):
        return b"".join(v.to_bytes(8, "little") + varint(len(s)) + s for v, s in self.outputs)

    def hex(self):
        segwit = any(i["witness"] for i in self.inputs)
        b = b"\x02\x00\x00\x00" + (b"\x00\x01" if segwit else b"") + varint(len(self.inputs))
        for i in self.inputs:
            b += self.outpoint(i) + varint(len(i["script_sig"])) + i["script_sig"] + self.sequence(i)
        b += varint(len(self.outputs)) + self.outs()
        for i in self.inputs if segwit else []:
            b += varint(len(i["witness"])) + b"".join(varint(len(x)) + x for x in i["witness"])
        return (b + bytes(4)).hex()

    def legacy(self, n, code):
        b = b"\x02\x00\x00\x00" + varint(len(self.inputs))
        for j, i in enumerate(self.inputs):
            c = code if j == n else b""
            b += self.outpoint(i) + varint(len(c)) + c + self.sequence(i)
        b += varint(len(self.outputs)) + self.outs() + bytes(4) + b"\x01\x00\x00\x00"
        return sha(sha(b))

    def v0(self, n, code):
        prevouts = sha(sha(b"".join(self.outpoint(i) for i in self.inputs)))
        sequences = sha(sha(b"".join(self.sequence(i) for i in self.inputs)))
        i = self.inputs[n]
        b = b"\x02\x00\x00\x00" + prevouts + sequences + self.outpoint(i) + varint(len(code)) + code
        b += i["value"].to_bytes(8, "little") + self.sequence(i) + sha(sha(self.outs()))
        return sha(sha(b + bytes(4) + b"\x01\x00\x00\x00"))

    def v1(self, n, hash_type, tapleaf=None):
        b = bytes([0, hash_type]) + b"\x02\x00\x00\x00" + bytes(4)
        b += sha(b"".join(self.outpoint(i) for i in self.inputs))
        b += sha(b"".join(i["value"].to_bytes(8, "little") for i in self.inputs))
        b += sha(b"".join(varint(len(i["spk"])) + i["spk"] for i in self.inputs))
        b += sha(b"".join(self.sequence(i) for i in self.inputs)) + sha(self.outs())
        b += bytes([2 if tapleaf else 0]) + n.to_bytes(4, "little")
        return tagged(b"TapSighash", b + (tapleaf + b"\x00\xff\xff\xff\xff" if tapleaf else b""))


def script_input(kind, form, where, script, items, says, core, **more):
    """An input whose script is bare or in P2SH, P2WSH or P2SH-P2WSH. `items` gets
    a function that signs."""
    witness_script = b"\x00" + push(sha(script))
    spk = {
        "bare": script,
        "p2sh": b"\xa9" + push(h160(script)) + b"\x87",
        "p2wsh": witness_script,
        "p2sh_p2wsh": b"\xa9" + push(h160(witness_script)) + b"\x87",
    }[where]

    def finish(tx, n):
        v0 = where in ("p2wsh", "p2sh_p2wsh")
        digest = tx.v0(n, script) if v0 else tx.legacy(n, script)
        stack = items(lambda key: key.ecdsa(digest))
        if v0:
            nested = push(witness_script) if where == "p2sh_p2wsh" else b""
            return nested, [*stack, script]
        return b"".join(push(x) for x in (stack if where == "bare" else [*stack, script])), []

    return dict(kind=f"{where}_{kind}", form=form, spk=spk, finish=finish, says=says, core=core, **more)


def multisig_input(rng, pool, where):
    n = rng.randrange(4, 7) if rng.random() < 0.12 else rng.randrange(1, 4)
    k = rng.randrange(1, n + 1)
    forms = ["complete"] * 9 + ["none", "no_dummy", "extra_empty"]
    forms += ["slots_full"] * 2 if n > k else []
    forms += ["part_padded", "part_padded_front", "part_unpadded", "part_unpadded", "part_slots"] if k > 1 else []
    form = rng.choice(forms)
    keys = rng.sample(pool, n)
    full = where in ("bare", "p2sh") and n <= 3 and rng.random() < 0.2
    script = multisig(k, [x.full if full else x.pub for x in keys])
    have = sorted(rng.sample(range(n), k))
    if form.startswith("part"):
        have = sorted(have[: rng.randrange(1, k)])
    slots = [i in have for i in range(n)]
    lay = {
        "complete": [False] + [True] * k,
        "extra_empty": [False, False] + [True] * k,
        "no_dummy": [True] * k,
        "none": [False] * (k + 1),
        "part_padded": [False] + [True] * len(have) + [False] * (k - len(have)),
        "part_padded_front": [False] * (1 + k - len(have)) + [True] * len(have),
        "part_unpadded": [False] + [True] * len(have),
    }.get(form, [False] + slots)

    def items(sign):
        signers = iter(have)
        return [sign(keys[next(signers)]) if full_place else b"" for full_place in lay]

    # CHECKMULTISIG reads the last k items, and the one before them is the dummy.
    core = len(lay) > k and all(lay[-k:]) and not lay[-k - 1]
    # P2WSH leaves exactly one item (consensus), the older forms may leave more.
    if where in ("p2wsh", "p2sh_p2wsh") and len(lay) != k + 1:
        core = False
    if where != "bare":
        says = "signed" if form == "no_dummy" or all(lay[-k:]) else "unsigned"
        if core is False and says == "signed" and form != "no_dummy":
            form = "p2wsh_item_too_many"
    elif form == "no_dummy":
        says = "signed"
    elif not any(lay) or not all(lay[1:]):
        says = "unsigned"
        if core:
            form = "bare_extra_empty" if form == "extra_empty" else "bare_slots_last_filled"
    else:
        says = "unknown"
    return script_input("multisig", form, where, script, items, says, core, k=k, n=n)


def one_key_input(rng, pool):
    """P2PK, P2PKH, P2WPKH and P2SH-P2WPKH: signed, with an empty item where the
    signature belongs, or with nothing at all."""
    key = rng.choice(pool)
    kind = rng.choice(["p2pk", "p2pkh", "p2pkh_uncompressed", "p2wpkh", "p2sh_p2wpkh"])
    form = rng.choice(["complete", "complete", "empty_signature", "blank"])
    pub = key.full if kind == "p2pkh_uncompressed" else key.pub
    program = b"\x00" + push(h160(key.pub))
    spk = {
        "p2pk": p2pk(key),
        "p2wpkh": program,
        "p2sh_p2wpkh": b"\xa9" + push(h160(program)) + b"\x87",
    }.get(kind, p2pkh(pub))

    def finish(tx, n):
        v0 = "wpkh" in kind
        nested = push(program) if kind == "p2sh_p2wpkh" else b""
        if form == "blank":
            return nested, []
        digest = tx.v0(n, p2pkh(pub)) if v0 else tx.legacy(n, spk)
        sig = key.ecdsa(digest) if form == "complete" else b""
        if v0:
            return nested, [sig, pub]
        return push(sig) + (b"" if kind == "p2pk" else push(pub)), []

    done = form == "complete"
    return dict(kind=kind, form=form, spk=spk, finish=finish, says="signed" if done else "unsigned", core=done)


def taproot_input(rng, pool):
    key, other = rng.sample(pool, 2)
    kind = rng.choice(["key", "key_all", "key_all", "script", "script_empty_item"])
    # One of two keys: the empty item stands for the key not used.
    script = push(key.x) + b"\xac" + push(other.x) + b"\xba\x51\x9c"
    if kind == "script":
        script = push(key.x) + b"\xac"
    path = kind.startswith("script")
    root = leaf(script) if path else b""
    tweak = int.from_bytes(tagged(b"TapTweak", key.x + root), "big")
    d = (key.even + tweak) % ec.N
    qx, qy = point(d)
    first = 4 if kind == "key_all" and rng.random() < 0.15 else None

    def finish(tx, n):
        if not path:
            hash_type = 1 if kind == "key_all" else 0
            sig = schnorr(d, tx.v1(n, hash_type), first)
            return b"", [sig + (b"\x01" if hash_type else b"")]
        sig = schnorr(key.d, tx.v1(n, 0, root))
        stack = [sig] if kind == "script" else [b"", sig]
        return b"", [*stack, script, bytes([0xC0 + qy % 2]) + key.x]

    form = "complete" if first is None else "signature_begins_04"
    spk = b"\x51" + push(qx.to_bytes(32, "big"))
    return dict(kind=f"taproot_{kind}", form=form, spk=spk, finish=finish, says="signed", core=True)


def branch_input(rng, pool):
    """Scripts that read an empty item as a choice: refused where the input holds no
    signature, and in a bare output also in a shape no wallet writes."""
    a, b, c = rng.sample(pool, 3)
    where = rng.choice(["bare", "p2sh", "p2wsh", "p2sh_p2wsh"])
    kind = rng.choice(["if_key", "if_multisig", "thresh", "timelock", "not"])
    done = rng.random() < 0.6
    more = {}
    if kind == "if_key":
        script = b"\x63" + push(a.pub) + b"\x67" + push(b.pub) + b"\x68\xac"
        good, short = [b, None], [None, None]
    elif kind == "if_multisig":
        script = b"\x63" + p2pk(a) + b"\x67" + multisig(1, [b.pub, c.pub]) + b"\x68"
        good, short = [None, c, None], [None, None, None]
    elif kind == "thresh":
        # thresh(1,pk(a),s:pk(b),s:pk(c))
        script = push(a.pub) + b"\xac\x7c" + push(b.pub) + b"\xac\x93\x7c" + push(c.pub) + b"\xac\x93\x51\x87"
        good, short = [None, b, None], [None, None, None]
    elif kind == "timelock":
        # A key, or nothing after one block: a lone script with an empty item.
        script = b"\x63" + p2pk(a) + b"\x67\x51\xb2\x68"
        good, short, done = [None], [None], where != "bare"
        more = {"sequence": 1 if done else 0xFFFFFFFD}
    else:
        script = b"\x91\x69" + p2pk(a)
        good, short = [a, None], [None, None]
    lay = good if done else short
    form = "complete" if done else "no_signature_beside_script" if where != "bare" else "none"
    says = "signed" if done else "unsigned"
    if done and kind == "timelock":
        form, says = "no_signature_needed", "unsigned"
    if where == "bare" and done and kind in ("if_multisig", "thresh"):
        form, says = "bare_branch_empty_last", "unsigned"
    items = lambda sign: [sign(key) if key else b"" for key in lay]  # noqa: E731
    return script_input(kind, form, where, script, items, says, done, **more)


def draw(rng, pool):
    r = rng.random()
    if r < 0.32:
        return multisig_input(rng, pool, "bare")
    if r < 0.56:
        return multisig_input(rng, pool, rng.choice(["p2sh", "p2wsh", "p2sh_p2wsh"]))
    if r < 0.78:
        return one_key_input(rng, pool)
    if r < 0.88:
        return taproot_input(rng, pool)
    return branch_input(rng, pool)


def main(datadir, count, seed, out):
    rng = random.Random(seed)
    pool = [Key(i) for i in range(12)]
    miner = Key(100)
    txs = [[draw(rng, pool) for _ in range(rng.choice([1, 1, 1, 2, 2, 3, 4]))] for _ in range(count)]
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]

    def cli(*args):
        cmd = ["bitcoin-cli", *base, "-rpcwait", "-stdin", str(args[0])]
        given = "".join(f"{a}\n" for a in args[1:])
        r = subprocess.run(cmd, input=given, capture_output=True, text=True, check=False)
        if r.returncode:
            raise RuntimeError(f"{args[0]}: {r.stderr.strip()}")
        try:
            return json.loads(r.stdout)
        except json.JSONDecodeError:
            return r.stdout.strip()

    subprocess.run(["bitcoind", *base, "-daemonwait", "-listen=0", "-connect=0"], check=True)
    rows = []
    try:
        node = cli("getnetworkinfo")["subversion"]
        program = b"\x00" + push(h160(miner.pub))
        mine = cli("getdescriptorinfo", f"wpkh({miner.pub.hex()})")["descriptor"]
        flat = [i for tx in txs for i in tx]
        groups = [flat[x : x + 200] for x in range(0, len(flat), 200)]
        blocks = cli("generatetodescriptor", 101 + len(groups), mine)
        for group, block in zip(groups, blocks):
            coin = (cli("getblock", block)["tx"][0], 0)
            back = SUBSIDY - COIN * len(group) - 1_000_000
            entry = {"coin": coin, "value": SUBSIDY, "script_sig": b"", "witness": []}
            fund = Tx([entry], [(COIN, i["spk"]) for i in group] + [(back, program)])
            entry["witness"] = [miner.ecdsa(fund.v0(0, p2pkh(miner.pub))), miner.pub]
            cli("generateblock", mine, json.dumps([fund.hex()]))
            txid = cli("decoderawtransaction", fund.hex())["txid"]
            for vout, i in enumerate(group):
                i["coin"], i["value"] = (txid, vout), COIN
        wrong = []
        for number, inputs in enumerate(txs):
            tx = Tx(inputs, [(PAID, program)])
            done = [i["finish"](tx, n) for n, i in enumerate(inputs)]
            for i, (i["script_sig"], i["witness"]) in zip(inputs, done):
                pass
            raw = tx.hex()
            try:
                cli("generateblock", mine, json.dumps([raw]), "false")
                valid, why = True, ""
            except RuntimeError as e:
                valid, why = False, str(e).splitlines()[-1]
            built = [{key: i[key] for key in ("kind", "form", "core", "says")} for i in inputs]
            if valid != all(i["core"] for i in inputs):
                wrong.append((number, valid, why, built))
            for i in inputs:
                if i["core"] and i["says"] == "unsigned":
                    assert i["form"] in FORMS_REFUSED, i["form"]
                if not i["core"] and i["says"] == "signed":
                    assert i["form"] in FORMS_MISSED | {"p2wsh_item_too_many"}, i["form"]
            rows.append({"name": f"random_{number}", "valid": valid, "inputs": built, "hex": raw})
        assert not wrong, f"{len(wrong)} rows were not built right, the first: {wrong[0]}"
    finally:
        subprocess.run(["bitcoin-cli", *base, "stop"], check=False, stdout=subprocess.DEVNULL)
    head = {
        "source": "mnemonic-engrave scripts/gen-tx-signed-rule.py",
        "node": node,
        "keys": "hardened children of the BIP-32 test vector 1 master key, regtest",
        "seed": seed,
        "valid": "a block holding the transaction is valid to the node",
        "core": "whether the input is finished; the node's verdict on the whole agrees",
        "says": "what the input says without the script it spends",
    }
    with open(out, "w") as f:
        f.write("{" + json.dumps(head, indent=1)[1:-2] + ',\n "vectors": [\n')
        f.write(",\n".join("  " + json.dumps(r) for r in rows) + "\n ]\n}\n")
    print(f"{len(rows)} transactions, {len(flat)} inputs, {sum(r['valid'] for r in rows)} valid")


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
