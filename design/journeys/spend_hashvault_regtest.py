#!/usr/bin/env python3
"""Spend EVERY tier of the hashvault journey's wallet on a private regtest node.

The journey's policy is a taproot tree of four tiers. This rebuilds the four
leaf scripts from the committed inputs, requires that the address they give is
the one the transcript's `md address` printed (so these ARE the journey's
scripts), funds that output four times, and spends each tier by its script path.
Bitcoin Core is the judge: every signature, preimage and timelock is checked by
its consensus and policy code, not by this file.

Each tier is tried three ways, and all three must answer as expected:
  too early      refused (tiers 2, 3 and 4: the timelock)
  wrong preimage refused (tiers 1, 2 and 4: the hashlock)
  right          accepted, broadcast and mined

The keys come from inputs-hashvault/seeds (public test entropy). A preimage is
preimages/preimage-N.hex when that file exists, else the bytes of
preimage-N.txt.

    python3 spend_hashvault_regtest.py --bitcoin-bin <dir with bitcoind>

Mines about 1.4 million empty regtest blocks (tier 4's height), so it takes
tens of minutes. Exit 0 only if all four tiers were spent.
"""
import argparse
import hashlib
import hmac
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time

W = os.path.dirname(os.path.abspath(__file__))
IN = os.path.join(W, "inputs-hashvault")

# ── secp256k1, BIP-32, BIP-340 ───────────────────────────────────────────────
P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
     0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)


def add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    if a[0] == b[0]:
        if (a[1] + b[1]) % P == 0:
            return None
        m = 3 * a[0] * a[0] * pow(2 * a[1], -1, P) % P
    else:
        m = (b[1] - a[1]) * pow(b[0] - a[0], -1, P) % P
    x = (m * m - a[0] - b[0]) % P
    return (x, (m * (a[0] - x) - a[1]) % P)


def mul(k, pt=G):
    r = None
    while k:
        if k & 1:
            r = add(r, pt)
        pt = add(pt, pt)
        k >>= 1
    return r


def b32(i):
    return i.to_bytes(32, "big")


def sha(b):
    return hashlib.sha256(b).digest()


def tagged(tag, b):
    t = sha(tag.encode())
    return sha(t + t + b)


def compressed(pt):
    return bytes([2 + (pt[1] & 1)]) + b32(pt[0])


def master(phrase):
    seed = hashlib.pbkdf2_hmac("sha512", phrase.encode(), b"mnemonic", 2048)
    i = hmac.new(b"Bitcoin seed", seed, hashlib.sha512).digest()
    return int.from_bytes(i[:32], "big"), i[32:]


def child(k, c, index):
    data = (b"\x00" + b32(k)) if index >= 2**31 else compressed(mul(k))
    i = hmac.new(c, data + index.to_bytes(4, "big"), hashlib.sha512).digest()
    return (int.from_bytes(i[:32], "big") + k) % N, i[32:]


def derive(node, path):
    for step in path:
        node = child(*node, step)
    return node


def schnorr_sign(msg, k):
    pt = mul(k)
    d = k if pt[1] % 2 == 0 else N - k
    t = d ^ int.from_bytes(tagged("BIP0340/aux", bytes(32)), "big")
    nonce = int.from_bytes(tagged("BIP0340/nonce", b32(t) + b32(pt[0]) + msg), "big") % N
    r = mul(nonce)
    nonce = nonce if r[1] % 2 == 0 else N - nonce
    e = int.from_bytes(tagged("BIP0340/challenge", b32(r[0]) + b32(pt[0]) + msg), "big") % N
    return b32(r[0]) + b32((nonce + e * d) % N)


# ── encodings ────────────────────────────────────────────────────────────────
B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def xpub_key(xpub):
    n = 0
    for ch in xpub:
        n = n * 58 + B58.index(ch)
    raw = n.to_bytes(82, "big")
    if sha(sha(raw[:78]))[:4] != raw[78:]:
        sys.exit(f"bad xpub checksum: {xpub}")
    return raw[45:78]


def bech32m(hrp, program):
    charset = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"
    acc = bits = 0
    data = [1]
    for byte in program:
        acc = (acc << 8) | byte
        bits += 8
        while bits >= 5:
            bits -= 5
            data.append((acc >> bits) & 31)
    if bits:
        data.append((acc << (5 - bits)) & 31)
    chk = 1
    for v in [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp] + data + [0] * 6:
        top = chk >> 25
        chk = ((chk & 0x1FFFFFF) << 5) ^ v
        for i, g in enumerate((0x3B6A57B2, 0x26508E6D, 0x1EA119FA, 0x3D4233DD, 0x2A1462B3)):
            if (top >> i) & 1:
                chk ^= g
    chk ^= 0x2BC830A3
    data += [(chk >> 5 * (5 - i)) & 31 for i in range(6)]
    return hrp + "1" + "".join(charset[d] for d in data)


def varint(n):
    if n < 0xFD:
        return bytes([n])
    return b"\xfd" + n.to_bytes(2, "little")


def item(b):
    return varint(len(b)) + b


def num(n):
    out = n.to_bytes((n.bit_length() + 8) // 8, "little")
    return item(out)


CHECKSIG, CHECKSIGADD, NUMEQUAL = b"\xac", b"\xba", b"\x9c"
VERIFY, EQUAL, EQUALVERIFY, SIZE, SHA256 = b"\x69", b"\x87", b"\x88", b"\x82", b"\xa8"
CLTV, CSV = b"\xb1", b"\xb2"


def hashlock(h, verify):
    return SIZE + num(32) + EQUALVERIFY + SHA256 + item(h) + (EQUALVERIFY if verify else EQUAL)


def multi_a(keys):
    s = item(keys[0]) + CHECKSIG
    for k in keys[1:]:
        s += item(k) + CHECKSIGADD
    return s + bytes([0x50 + len(keys)]) + NUMEQUAL


def leaf_hash(script):
    return tagged("TapLeaf", b"\xc0" + item(script))


def branch(a, b):
    return tagged("TapBranch", min(a, b) + max(a, b))


# ── the journey's wallet ─────────────────────────────────────────────────────
def load():
    policy = open(os.path.join(IN, "wallet-policy-hashvault.txt")).read().strip()
    h = [bytes.fromhex(x) for x in re.findall(r"sha256\(([0-9a-f]{64})\)", policy)]
    older = int(re.search(r"older\((\d+)\)", policy).group(1))
    after = [int(x) for x in re.findall(r"after\((\d+)\)", policy)]
    # The shape this file knows how to spend. A changed policy must stop here,
    # not be spent as something it no longer is.
    o = "270028'/0'/0'/0'"
    k = lambda i: f"@{i}/{o}/<0;1>/*"
    nums = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0"
    want = (
        f"tr({nums},{{and_v(v:sha256({h[0].hex()}),multi_a(3,{k(0)},{k(1)},{k(2)})),"
        f"{{and_v(v:older({older}),and_v(v:sha256({h[1].hex()}),multi_a(2,{k(3)},{k(4)}))),"
        f"{{and_v(v:after({after[0]}),pk({k(5)})),"
        f"and_v(v:after({after[1]}),sha256({h[2].hex()}))}}}}}})"
    )
    if policy != want:
        sys.exit("the policy is no longer the four-tier shape this script spends:\n" + policy)

    secrets, pubs = [], []
    for i in range(6):
        phrase = open(os.path.join(IN, "seeds", f"key-{i}.seed")).read().strip()
        node = derive(master(phrase), [2**31 + 270028, 2**31, 2**31, 2**31])
        xpub = re.search(r"^(xpub\S+)", open(os.path.join(IN, "keys", f"key-{i}.xpub")).read(), re.M)
        if compressed(mul(node[0])) != xpub_key(xpub.group(1)):
            sys.exit(f"key-{i}: the seed does not derive the committed xpub")
        kk = derive(node, [0, 0])[0]
        secrets.append(kk)
        pubs.append(b32(mul(kk)[0]))

    pre = []
    for i in range(3):
        base = os.path.join(IN, "preimages", f"preimage-{i}")
        if os.path.exists(base + ".hex"):
            x = bytes.fromhex(open(base + ".hex").read().strip())
        else:
            x = open(base + ".txt", "rb").read()
        if sha(x) != h[i]:
            sys.exit(f"preimage-{i}: sha256 is not the digest the policy commits to")
        pre.append(x)
        print(f"preimage-{i}: {len(x)} bytes")

    leaves = [
        hashlock(h[0], True) + multi_a(pubs[0:3]),
        num(older) + CSV + VERIFY + hashlock(h[1], True) + multi_a(pubs[3:5]),
        num(after[0]) + CLTV + VERIFY + item(pubs[5]) + CHECKSIG,
        num(after[1]) + CLTV + VERIFY + hashlock(h[2], False),
    ]
    lh = [leaf_hash(s) for s in leaves]
    n34 = branch(lh[2], lh[3])
    n234 = branch(lh[1], n34)
    root = branch(lh[0], n234)
    paths = [[n234], [n34, lh[0]], [lh[3], lh[1], lh[0]], [lh[2], lh[1], lh[0]]]

    internal = int(nums, 16)
    y = pow(internal**3 + 7, (P + 1) // 4, P)
    point = (internal, y if y % 2 == 0 else P - y)
    q = add(point, mul(int.from_bytes(tagged("TapTweak", b32(internal) + root), "big")))
    control = [bytes([0xC0 | (q[1] & 1)]) + b32(internal) + b"".join(p) for p in paths]

    address = bech32m("bc", b32(q[0]))
    transcript = open(os.path.join(W, "transcript_hashvault.txt")).read()
    if address not in transcript:
        sys.exit(f"these scripts give {address}, which the transcript does not print")
    print(f"receive address 0 is the transcript's: {address}")

    tiers = [
        # name, signer indexes in script order, preimage index, sequence, locktime
        ("tier 1", [0, 1, 2], 0, 0xFFFFFFFD, 0),
        ("tier 2", [3, 4], 1, older, 0),
        ("tier 3", [5], None, 0xFFFFFFFD, after[0]),
        ("tier 4", [], 2, 0xFFFFFFFD, after[1]),
    ]
    return b32(q[0]), secrets, pre, leaves, control, tiers, older, after


# ── the node ─────────────────────────────────────────────────────────────────
class Node:
    def __init__(self, bindir, datadir):
        self.cli_bin = os.path.join(bindir, "bitcoin-cli")
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        self.base = [f"-datadir={datadir}", f"-rpcport={port}"]
        subprocess.run(
            [os.path.join(bindir, "bitcoind"), "-regtest", *self.base, "-listen=0",
             "-fallbackfee=0.0001", "-daemonwait",
             # Regtest re-checks the whole block index on every block by
             # default, which makes 1.4 million blocks take most of a day.
             "-checkblockindex=0", "-checkmempool=0"],
            check=True, stdout=subprocess.DEVNULL)
        self.clock = int(time.time())

    def cli(self, *args, ok=True):
        r = subprocess.run(
            [self.cli_bin, "-regtest", *self.base, "-rpcclienttimeout=0", *args],
            capture_output=True, text=True)
        if r.returncode:
            if not ok:
                return None
            sys.exit(f"bitcoin-cli {args[0]}: {r.stderr.strip()}")
        try:
            return json.loads(r.stdout)
        except ValueError:
            return r.stdout.strip()

    def mine_to(self, height, descriptor):
        """Mine up to `height`. The node's clock moves with the chain: without
        it, block times run ahead of the wall clock and Core refuses them."""
        have = self.cli("getblockcount")
        told = have
        while have < height:
            n = min(2000, height - have)
            self.clock += n
            self.cli("setmocktime", str(self.clock))
            self.cli("generatetodescriptor", str(n), descriptor)
            have += n
            if have - told >= 100000:
                print(f"  ... block {have}", flush=True)
                told = have


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bitcoin-bin", default=os.environ.get("BITCOIN_BIN"),
                    help="directory holding bitcoind and bitcoin-cli (default: $BITCOIN_BIN or PATH)")
    a = ap.parse_args()
    bindir = a.bitcoin_bin
    if not bindir:
        found = shutil.which("bitcoind")
        if not found:
            sys.exit("no bitcoind: pass --bitcoin-bin or set BITCOIN_BIN")
        bindir = os.path.dirname(found)

    program, secrets, pre, leaves, control, tiers, older, after = load()
    spk = b"\x51\x20" + program

    with tempfile.TemporaryDirectory(prefix="hashvault-regtest.") as datadir:
        node = Node(bindir, datadir)
        try:
            failed = run(node, spk, program, secrets, pre, leaves, control, tiers, older, after)
        finally:
            node.cli("stop", ok=False)
            time.sleep(3)
    if failed:
        sys.exit("FAILED: " + "; ".join(failed))
    print("ALL FOUR TIERS SPENT.")


def run(node, spk, program, secrets, pre, leaves, control, tiers, older, after):
    node.cli("createwallet", "w")
    mine = node.cli("-rpcwallet=w", "getnewaddress")
    node.cli("generatetoaddress", "110", mine)
    sink = node.cli("getdescriptorinfo", "raw(51)")["descriptor"]
    back = bytes.fromhex(node.cli("-rpcwallet=w", "getaddressinfo", mine)["scriptPubKey"])
    address = bech32m("bcrt", program)

    # One output per tier, all funded before any timelock height.
    coins = []
    for _ in tiers:
        txid = node.cli("-rpcwallet=w", "sendtoaddress", address, "1.0")
        tx = node.cli("getrawtransaction", txid, "true")
        vout = next(o["n"] for o in tx["vout"] if o["scriptPubKey"]["hex"] == spk.hex())
        coins.append((txid, vout))
    node.cli("generatetoaddress", "1", mine)
    funded = node.cli("getblockcount")

    def build(i, preimage):
        _, signers, hash_index, sequence, locktime = tiers[i]
        txid, vout = coins[i]
        outpoint = bytes.fromhex(txid)[::-1] + vout.to_bytes(4, "little")
        amount = (100_000_000).to_bytes(8, "little")
        outputs = (99_900_000).to_bytes(8, "little") + item(back)
        version = (2).to_bytes(4, "little")
        lock = locktime.to_bytes(4, "little")
        seq = sequence.to_bytes(4, "little")
        msg = (b"\x00\x00" + version + lock + sha(outpoint) + sha(amount) + sha(item(spk))
               + sha(seq) + sha(outputs) + b"\x02" + bytes(4)
               + leaf_hash(leaves[i]) + b"\x00" + b"\xff" * 4)
        digest = tagged("TapSighash", msg)
        stack = [schnorr_sign(digest, secrets[s]) for s in reversed(signers)]
        if hash_index is not None:
            stack.append(preimage)
        stack += [leaves[i], control[i]]
        witness = varint(len(stack)) + b"".join(item(x) for x in stack)
        return (version + b"\x00\x01\x01" + outpoint + b"\x00" + seq + b"\x01" + outputs
                + witness + lock).hex()

    def judge(raw):
        r = node.cli("testmempoolaccept", json.dumps([raw]))[0]
        return None if r["allowed"] else r.get("reject-reason", "?")

    failed = []
    # The height each tier's transaction first fits in the next block.
    ready = [funded, funded + older - 1, after[0], after[1]]
    for i, (name, _, hash_index, _, _) in enumerate(tiers):
        good = pre[hash_index] if hash_index is not None else b""
        if ready[i] > node.cli("getblockcount"):
            node.mine_to(ready[i] - 1, sink)
            why = judge(build(i, good))
            print(f"{name} at block {node.cli('getblockcount')}: "
                  + (f"refused ({why})" if why else "ACCEPTED TOO EARLY"))
            if not why:
                failed.append(f"{name} accepted before its timelock")
            node.mine_to(ready[i], sink)
        if hash_index is not None:
            wrong = bytes([good[0] ^ 1]) + good[1:]
            why = judge(build(i, wrong))
            print(f"{name} with a wrong preimage: " + (f"refused ({why})" if why else "ACCEPTED"))
            if not why:
                failed.append(f"{name} accepted a wrong preimage")
        raw = build(i, good)
        why = judge(raw)
        if why:
            print(f"{name}: REFUSED ({why})")
            failed.append(f"{name} cannot be spent: {why}")
            continue
        txid = node.cli("sendrawtransaction", raw)
        block = node.cli("generatetoaddress", "1", mine)[0]
        if txid not in node.cli("getblock", block)["tx"]:
            failed.append(f"{name} was accepted but not mined")
            continue
        print(f"{name}: SPENT in block {node.cli('getblockcount')}, txid {txid}", flush=True)
    return failed


if __name__ == "__main__":
    main()
