#!/usr/bin/env python3
"""Make multisig_files_v1.json: random multisig wallets written as setup files the
way BlueWallet, Coldcard and Sparrow write them, with the keys, the paths and the
first two addresses of each wallet.

The wallet comes first and the file is written from it, so the row knows what a
right reader finds. The three writers follow the published sources (2026-12-25):
BlueWallet class/wallets/multisig-hd-wallet.ts `getSecret`, Coldcard
shared/multisig.py `render_export`, Sparrow io/ColdcardMultisig.java
`exportWallet`. The addresses are Bitcoin Core's (`deriveaddresses`, a mainnet
and a signet node with no peers). Every key is a child of a master made from
the seed of BIP-32 test vector 1 (published) and a number.

`told` names what `me` refuses first, so that its printed way out is followed:
  format  a Coldcard writes no `Format:` for a P2SH wallet
  ypub    BlueWallet keeps a cosigner in the spelling it was given in

Usage: scripts/gen-multisig-files.py <new-empty-datadir> <count> <seed> <out.json>
Needs bitcoind and bitcoin-cli on PATH.
"""

import base64
import hashlib
import hmac
import http.client
import json
import os
import random
import subprocess
import sys
import time

ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (
    0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
    0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8,
)
H = 2**31
VECTOR_1_SEED = bytes.fromhex("000102030405060708090a0b0c0d0e0f")
MASTERS = 48
PORTS = {"main": 18951, "signet": 18952}
# SLIP-132 version bytes.
VERSIONS = {
    "xpub": 0x0488B21E,
    "ypub": 0x049D7CB2,
    "zpub": 0x04B24746,
    "Ypub": 0x0295B43F,
    "Zpub": 0x02AA7ED3,
    "tpub": 0x043587CF,
}
FORMATS = ["P2WSH", "P2SH-P2WSH", "P2SH"]
WRAP = {
    "P2WSH": "wsh(sortedmulti({}))",
    "P2SH-P2WSH": "sh(wsh(sortedmulti({})))",
    "P2SH": "sh(sortedmulti({}))",
}


def sha(b):
    return hashlib.sha256(b).digest()


def add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    if a[0] == b[0]:
        if (a[1] + b[1]) % P == 0:
            return None
        lam = 3 * a[0] * a[0] * pow(2 * a[1], -1, P) % P
    else:
        lam = (b[1] - a[1]) * pow(b[0] - a[0], -1, P) % P
    x = (lam * lam - a[0] - b[0]) % P
    return (x, (lam * (a[0] - x) - a[1]) % P)


DOUBLES = [G]
for _ in range(255):
    DOUBLES.append(add(DOUBLES[-1], DOUBLES[-1]))


def public(k):
    point = None
    for i in range(256):
        if k >> i & 1:
            point = add(point, DOUBLES[i])
    return bytes([2 + (point[1] & 1)]) + point[0].to_bytes(32, "big")


def base58check(body):
    raw = body + sha(sha(body))[:4]
    n, out = int.from_bytes(raw, "big"), ""
    while n:
        n, r = divmod(n, 58)
        out = ALPHABET[r] + out
    return "1" * (len(raw) - len(raw.lstrip(b"\x00"))) + out


class Node:
    """An extended private key (BIP-32); children are kept."""

    def __init__(self, key, chain, depth=0, parent=b"\x00" * 4, number=0):
        self.key, self.chain, self.depth = key, chain, depth
        self.parent, self.number = parent, number
        self.pub = public(key)
        self.fingerprint = hashlib.new("ripemd160", sha(self.pub)).digest()[:4]
        self.children = {}

    def child(self, number):
        if number not in self.children:
            head = b"\x00" + self.key.to_bytes(32, "big") if number >= H else self.pub
            left = hmac.new(self.chain, head + number.to_bytes(4, "big"), hashlib.sha512).digest()
            key = (int.from_bytes(left[:32], "big") + self.key) % N
            node = Node(key, left[32:], self.depth + 1, self.fingerprint, number)
            self.children[number] = node
        return self.children[number]

    def at(self, path):
        node = self
        for number in path:
            node = node.child(number)
        return node

    def text(self, version):
        body = VERSIONS[version].to_bytes(4, "big") + bytes([self.depth]) + self.parent
        return base58check(body + self.number.to_bytes(4, "big") + self.chain + self.pub)


def master(i):
    seed = VECTOR_1_SEED if i == 0 else VECTOR_1_SEED + i.to_bytes(2, "big")
    left = hmac.new(b"Bitcoin seed", seed, hashlib.sha512).digest()
    return Node(int.from_bytes(left[:32], "big"), left[32:])


def path_text(path, mark):
    return "m" + "".join(f"/{n - H}{mark}" if n >= H else f"/{n}" for n in path)


class Core:
    """A node with no peers, asked in batches."""

    def __init__(self, chain, datadir):
        self.chain, self.dir = chain, os.path.join(datadir, chain)
        os.makedirs(self.dir)
        self.base = [f"-chain={chain}", f"-datadir={self.dir}", f"-rpcport={PORTS[chain]}"]
        subprocess.run(
            ["bitcoind", *self.base, "-daemonwait", "-listen=0", "-connect=0", "-dnsseed=0",
             "-disablewallet", "-server"],
            check=True,
        )

    def batch(self, method, params):
        sub = "" if self.chain == "main" else self.chain
        with open(os.path.join(self.dir, sub, ".cookie"), encoding="ascii") as f:
            auth = base64.b64encode(f.read().encode()).decode()
        c = http.client.HTTPConnection("127.0.0.1", PORTS[self.chain], timeout=600)
        body = [{"id": i, "method": method, "params": p} for i, p in enumerate(params)]
        c.request("POST", "/", json.dumps(body), {"Authorization": f"Basic {auth}"})
        said = json.loads(c.getresponse().read())
        assert all(r["error"] is None for r in said), [r for r in said if r["error"]][:2]
        return [r["result"] for r in sorted(said, key=lambda r: r["id"])]

    def addresses(self, bodies):
        """Receive addresses 0 and 1 of descriptors without a checksum."""
        if not bodies:
            return []
        sums = [r["checksum"] for r in self.batch("getdescriptorinfo", [[b] for b in bodies])]
        return self.batch("deriveaddresses", [[f"{b}#{s}", [0, 1]] for b, s in zip(bodies, sums)])

    def version(self):
        return self.batch("getnetworkinfo", [[]])[0]["subversion"]

    def stop(self):
        subprocess.run(["bitcoin-cli", *self.base, "stop"], check=False, stdout=subprocess.DEVNULL)
        while os.path.exists(os.path.join(self.dir, "bitcoind.pid")):
            time.sleep(0.2)


def draw_path(rng, script, coin, account):
    """The standard path of the script, or any other path."""
    if rng.random() < 0.8:
        if script == "P2SH":
            return [H + 45]
        return [H + 48, H + coin, H + account, H + (2 if script == "P2WSH" else 1)]
    return [rng.choice([H, 0]) + rng.randrange(0, 200) for _ in range(rng.randrange(1, 7))]


def draw_wallet(rng, masters):
    writer = rng.choice(["BlueWallet", "BlueWallet", "Coldcard", "Sparrow"])
    script = rng.choice(FORMATS)
    test = rng.random() < 0.12
    n = rng.choice([1, 2, 2, 2, 3, 3, 3, 3, 4, 5, 5, 7])
    if rng.random() < 0.02:
        n = 15 if script == "P2SH" else 20
    ways = ["common", "own", "some"] if n > 1 else ["common"]
    way = rng.choice(ways)
    coin = 1 if test else 0
    common = draw_path(rng, script, coin, rng.randrange(0, 3))
    seeds = rng.sample(range(len(masters)), n)
    if n > 1 and rng.random() < 0.1:
        # One seed holds two keys, so it needs two paths.
        seeds[1] = seeds[0]
        way = "own"
    keys, used = [], set()
    for i, seed in enumerate(seeds):
        path = common
        if way == "own" or (way == "some" and rng.random() < 0.5):
            path = draw_path(rng, script, coin, i)
        while (seed, tuple(path)) in used:
            path = draw_path(rng, script, coin, rng.randrange(20, 90))
        used.add((seed, tuple(path)))
        # A wallet that knows no master writes 00000000 (BlueWallet and Sparrow).
        unknown = writer != "Coldcard" and rng.random() < 0.06
        node = masters[seed].at(path)
        keys.append({
            "fingerprint": "00000000" if unknown else masters[seed].fingerprint.hex(),
            "path": path,
            "node": node,
        })
    return {
        "writer": writer, "script": script, "test": test, "way": way,
        "k": rng.randrange(1, n + 1), "common": common, "keys": keys,
        "name": rng.choice(["vault", "Family Safe", "2 of 3 # cold", "Bank: old", "ü wallet"]),
    }


def spelled(rng, w):
    """Each cosigner's key as this writer writes it, and what `me` refuses."""
    plain = "tpub" if w["test"] else "xpub"
    told = []
    out = []
    # BlueWallet converts the keys it makes itself, and keeps the others as given.
    slip132 = {"P2WSH": ["Zpub", "xpub", "zpub"], "P2SH-P2WSH": ["Ypub", "xpub", "ypub"]}
    for key in w["keys"]:
        spelling = plain
        if w["writer"] == "BlueWallet" and not w["test"] and w["script"] in slip132:
            spelling = rng.choices(slip132[w["script"]], [5, 4, 1])[0]
        if spelling == "ypub" and "ypub" not in told:
            told.append("ypub")
        out.append(key["node"].text(spelling))
    return out, told


def bluewallet(rng, w, spellings):
    """`getSecret`, with `_derivationPath` = common and a custom path per cosigner."""
    lines = ["# BlueWallet Multisig setup file"]
    if rng.random() < 0.8:
        lines += ["# this file contains only public keys and is safe to",
                  "# distribute among cosigners"]
    else:
        lines += ["# this file may contain private information"]
    lines += ["#", f"Name: {w['name']}", f"Policy: {w['k']} of {len(w['keys'])}"]
    common = path_text(w["common"], "'")
    # A cosigner at the common path may have it as a custom path, or none.
    custom = []
    for key in w["keys"]:
        own = path_text(key["path"], "'")
        custom.append(own if own != common or rng.random() < 0.5 else None)
    paths = {c for c in custom if c} | {common}
    printed = False
    if len(paths) == 1:
        lines.append(f"Derivation: {common}")
        printed = True
    if None in custom and not printed:
        lines.append(f"Derivation: {common}")
        printed = True
    lines += [f"Format: {w['script']}", ""]
    for key, c, text in zip(w["keys"], custom, spellings):
        if c and (not printed or c != common):
            lines.append(f"# derivation: {c}")
        lines += [f"{key['fingerprint'].upper()}: {text}", ""]
    return "\n".join(lines) + "\n"


def coldcard(rng, w, spellings):
    """`render_export`: no `Format:` for P2SH, a path where it changes."""
    lines = ["# Coldcard Multisig setup file (exported from 3442193E)", "#",
             f"Name: {w['name']}", f"Policy: {w['k']} of {len(w['keys'])}"]
    if w["script"] != "P2SH":
        lines.append(f"Format: {w['script']}")
    mark, last = rng.choice(["h", "'"]), None
    for key, text in zip(w["keys"], spellings):
        path = path_text(key["path"], mark)
        if path != last:
            lines += ["", f"Derivation: {path}", ""]
            last = path
        lines.append(f"{key['fingerprint'].upper()}: {text}")
    return "\n".join(lines) + "\n"


def sparrow(rng, w, spellings):
    """`exportWallet`: one path, or one before each key; the older Format word."""
    paths = [path_text(key["path"], "'") for key in w["keys"]]
    several = len(set(paths)) > 1
    lines = ["# Coldcard Multisig setup file (created by Sparrow)", "#",
             f"Name: {w['name']}", f"Policy: {w['k']} of {len(w['keys'])}"]
    if not several:
        lines.append(f"Derivation: {paths[0]}")
    lines += [f"Format: {w['script'].replace('P2SH-P2WSH', 'P2WSH-P2SH')}", ""]
    for key, path, text in zip(w["keys"], paths, spellings):
        if several:
            lines.append(f"Derivation: {path}")
        lines.append(f"{key['fingerprint'].upper()}: {text}")
        if several:
            lines.append("")
    return "\n".join(lines) + "\n"


WRITERS = {"BlueWallet": bluewallet, "Coldcard": coldcard, "Sparrow": sparrow}


def body(w):
    """The wallet as a descriptor of its receive addresses, for the node."""
    version = "tpub" if w["test"] else "xpub"
    keys = []
    for key in w["keys"]:
        origin = path_text(key["path"], "h")[1:]
        keys.append(f"[{key['fingerprint']}{origin}]{key['node'].text(version)}/0/*")
    return WRAP[w["script"]].format(",".join([str(w["k"]), *keys]))


def main(datadir, count, seed, out):
    rng = random.Random(seed)
    masters = [master(i) for i in range(MASTERS)]
    vector_1 = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8"
    assert masters[0].text("xpub") == vector_1
    wallets = [draw_wallet(rng, masters) for _ in range(count)]
    rows = []
    for i, w in enumerate(wallets):
        spellings, told = spelled(rng, w)
        text = WRITERS[w["writer"]](rng, w, spellings)
        if w["writer"] == "Coldcard" and w["script"] == "P2SH":
            told.append("format")
        if rng.random() < 0.15:
            text = text.replace("\n", "\r\n")
        version = "tpub" if w["test"] else "xpub"
        rows.append({
            "name": f"{i:04} {w['writer']} {w['script']} {w['k']}of{len(w['keys'])} {w['way']}",
            "script": w["script"],
            "k": w["k"],
            "keys": [
                [k["fingerprint"], path_text(k["path"], "h"), k["node"].text(version)]
                for k in w["keys"]
            ],
            "told": told,
            "file": text,
        })
    cores = {}
    try:
        for chain in PORTS:
            cores[chain] = Core(chain, datadir)
        for chain, core in cores.items():
            mine = [i for i, w in enumerate(wallets) if w["test"] == (chain == "signet")]
            for i, found in zip(mine, core.addresses([body(wallets[i]) for i in mine])):
                rows[i]["addresses"] = found
        node = cores["main"].version()
    finally:
        for core in cores.values():
            core.stop()
    doc = {
        "source": "mnemonic-engrave scripts/gen-multisig-files.py",
        "node": node,
        "seed": seed,
        "keys": "masters from the seed of BIP-32 test vector 1 and a number",
    }
    with open(out, "w", encoding="utf-8") as f:
        # One wallet a line, so a diff names the row.
        f.write(json.dumps(doc, indent=1)[:-2] + ',\n "wallets": [\n')
        f.write(",\n".join("  " + json.dumps(r, separators=(",", ":")) for r in rows))
        f.write("\n ]\n}\n")
    print(out, len(rows), "wallets,", sum(bool(r["told"]) for r in rows), "refused at first")


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
