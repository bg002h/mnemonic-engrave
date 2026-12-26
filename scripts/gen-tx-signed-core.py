#!/usr/bin/env python3
"""Make random transactions that Bitcoin Core itself signs, with inputs of every
kind, some with all their keys, some with a part of them, some with none, and
timelocks whose sequence number is set or not; with Core's verdict on each input.

Core's signer writes every scriptSig and witness here; this script writes none.
Each input is a descriptor of its own, imported with the private keys that input
is to have: into a wallet with keys, or into a watch-only wallet when it has none.
`signrawtransactionwithwallet` runs in both, and its `errors` name the inputs that
are not finished. A block that holds the transaction is judged too
(`generateblock`), and nothing is written unless the two verdicts agree.

`says` is what a reader that sees only the transaction can say: `signed`,
`unsigned`, or `unknown` (a bare multisig's signatures: the script that says how
many are needed is in the coin). It is written from `core` and the kind alone.

Keys are children of BIP-32 test vector 1's master key (published), regtest.

Usage: scripts/gen-tx-signed-core.py <new-empty-datadir> <count> <seed> <out.json>
Needs bitcoind and bitcoin-cli (31.1) on PATH. `count` is at most 2000.
"""

import importlib
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
rule = importlib.import_module("gen-tx-signed-rule")
ec = rule.ec

RPCPORT = 18965
COIN, PAID = 100_000, 90_000
SUBSIDY = 50 * 100_000_000
NOT_SET = 0xFFFFFFFD
# No wallet here knows its preimage, so Core never finishes such an input.
HASH = rule.h160(b"\x07" * 32).hex()

# kind: (descriptor, number of keys). {0} is a key, {s} the blocks of a timelock,
# {h} a hash whose preimage no wallet has.
KINDS = {
    "p2pk": ("pk({0})", 1),
    "p2pkh": ("pkh({0})", 1),
    "p2wpkh": ("wpkh({0})", 1),
    "p2sh_p2wpkh": ("sh(wpkh({0}))", 1),
    "p2sh_pk": ("sh(pk({0}))", 1),
    "p2sh_pkh": ("sh(pkh({0}))", 1),
    "taproot": ("tr({0})", 1),
    "taproot_pk": ("tr({0},pk({1}))", 2),
    "taproot_multi_a": ("tr({0},multi_a(2,{1},{2}))", 3),
    "taproot_older": ("tr({0},and_v(v:pk({1}),older({s})))", 2),
}
for name, wrap in {"p2wsh": "wsh(%s)", "p2sh_p2wsh": "sh(wsh(%s))"}.items():
    for script, body, keys in [
        ("pk", "pk({0})", 1),
        ("pkh", "pkh({0})", 1),
        ("older", "and_v(v:pk({0}),older({s}))", 1),
        ("both", "and_v(v:pk({0}),pk({1}))", 2),
        ("either", "or_i(pk({0}),pk({1}))", 2),
        ("or_later", "or_d(pk({0}),and_v(v:pkh({1}),older({s})))", 2),
        ("decaying", "thresh(2,pk({0}),s:pk({1}),sln:older({s}))", 2),
        ("multi_older", "and_v(v:multi(2,{0},{1}),older({s}))", 2),
        ("multi_or_later", "or_d(multi(2,{0},{1}),and_v(v:pk({2}),older({s})))", 3),
        # 64 bytes, as long as a taproot signature.
        ("hash_older", "and_v(and_v(v:hash160({h}),v:pk({0})),older({s}))", 1),
        ("key_hash_older", "and_v(and_v(v:pk({0}),v:hash160({h})),older({s}))", 1),
    ]:
        KINDS[f"{name}_{script}"] = (wrap % body, keys)
MULTISIG = {"bare": "%s", "p2sh": "sh(%s)", "p2wsh": "wsh(%s)", "p2sh_p2wsh": "sh(wsh(%s))"}


def wif(key):
    return ec.base58check(b"\xef" + key.d.to_bytes(32, "big") + b"\x01")


class Input:
    def __init__(self, rng, fresh):
        self.k = 0
        if rng.random() < 0.4:
            where = rng.choice(list(MULTISIG))
            n = rng.randrange(1, 4 if where == "bare" else 6)
            self.k = rng.randrange(1, n + 1)
            places = ",".join("{%d}" % i for i in range(n))
            text, self.kind = MULTISIG[where] % f"multi({self.k},{places})", f"{where}_multisig"
        else:
            self.kind = rng.choice(list(KINDS))
            text, n = KINDS[self.kind]
        self.keys = [fresh() for _ in range(n)]
        self.have = rng.random()
        self.have = n if self.have < 0.5 else rng.randrange(0, n + 1)
        have = set(rng.sample(range(n), self.have))
        blocks = rng.randrange(1, 11)
        self.sequence = NOT_SET
        if "{s}" in text:
            self.sequence = blocks if rng.random() < 0.6 else NOT_SET
        self.form = "all_keys" if self.have == n else "some_keys" if self.have else "no_key"
        if "{s}" in text and self.sequence == NOT_SET:
            self.form += "_sequence_not_set"
        fill = [wif(k) if i in have else k.pub.hex() for i, k in enumerate(self.keys)]
        self.text = text.format(*fill, s=blocks, h=HASH)
        self.public = text.format(*[k.pub.hex() for k in self.keys], s=blocks, h=HASH)

    def bare_script(self):
        if self.kind == "p2pk":
            return rule.p2pk(self.keys[0])
        if self.kind == "bare_multisig":
            return rule.multisig(self.k, [k.pub for k in self.keys])
        return None


def main(datadir, count, seed, out):
    assert 0 < count <= 2000
    rng = random.Random(seed)
    number = iter(range(1000, 10**6))
    fresh = lambda: rule.Key(next(number))  # noqa: E731
    miner = rule.Key(100)
    txs = [[Input(rng, fresh) for _ in range(rng.choice([1, 1, 1, 2, 2, 3, 4]))] for _ in range(count)]
    flat = [i for tx in txs for i in tx]
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]

    def cli(*args, wallet=None):
        cmd = ["bitcoin-cli", *base, "-rpcwait", "-rpcclienttimeout=0"]
        cmd += [f"-rpcwallet={wallet}"] if wallet else []
        given = "".join(f"{a if isinstance(a, str) else json.dumps(a)}\n" for a in args[1:])
        r = subprocess.run([*cmd, "-stdin", args[0]], input=given, capture_output=True, text=True, check=False)
        if r.returncode:
            raise RuntimeError(f"{args[0]}: {r.stderr.strip()}")
        try:
            return json.loads(r.stdout)
        except json.JSONDecodeError:
            return r.stdout.strip()

    subprocess.run(["bitcoind", *base, "-daemonwait", "-listen=0", "-connect=0", "-keypool=1"], check=True)
    rows = []
    try:
        node = cli("getnetworkinfo")["subversion"]
        cli("createwallet", "hot", "false", "true")
        cli("createwallet", "cold", "true", "true")
        for wallet, held in (("hot", True), ("cold", False)):
            mine = [i for i in flat if bool(i.have) == held]
            descs = []
            for i in mine:
                check = cli("getdescriptorinfo", i.text)["checksum"]
                descs.append({"desc": f"{i.text}#{check}", "timestamp": "now"})
            for x in range(0, len(descs), 100):
                for i, r in zip(mine[x : x + 100], cli("importdescriptors", descs[x : x + 100], wallet=wallet)):
                    assert r["success"], (i.text, r)
        for i in flat:
            script = i.bare_script()
            if script is None:
                desc = cli("getdescriptorinfo", i.public)["descriptor"]
                address = cli("deriveaddresses", desc)[0]
                script = bytes.fromhex(cli("validateaddress", address)["scriptPubKey"])
            i.spk = script
        program = b"\x00" + rule.push(rule.h160(miner.pub))
        mine = cli("getdescriptorinfo", f"wpkh({miner.pub.hex()})")["descriptor"]
        groups = [flat[x : x + 200] for x in range(0, len(flat), 200)]
        blocks = cli("generatetodescriptor", str(101 + len(groups)), mine)
        for group, block in zip(groups, blocks):
            coin = (cli("getblock", block)["tx"][0], 0)
            back = SUBSIDY - COIN * len(group) - 1_000_000
            entry = {"coin": coin, "value": SUBSIDY, "script_sig": b"", "witness": []}
            fund = rule.Tx([entry], [(COIN, i.spk) for i in group] + [(back, program)])
            entry["witness"] = [miner.ecdsa(fund.v0(0, rule.p2pkh(miner.pub))), miner.pub]
            cli("generateblock", mine, [fund.hex()])
            txid = cli("decoderawtransaction", fund.hex())["txid"]
            for vout, i in enumerate(group):
                i.coin = (txid, vout)
        # Every relative timelock here is over.
        cli("generatetodescriptor", "11", mine)
        for row, inputs in enumerate(txs):
            entries = [
                {"coin": i.coin, "value": COIN, "script_sig": b"", "witness": [], "sequence": i.sequence}
                for i in inputs
            ]
            raw = rule.Tx(entries, [(PAID, program)]).hex()
            half = cli("signrawtransactionwithwallet", raw, wallet="hot")["hex"]
            done = cli("signrawtransactionwithwallet", half, wallet="cold")
            coins = {i.coin: n for n, i in enumerate(inputs)}
            open_inputs = {coins[e["txid"], e["vout"]] for e in done.get("errors", [])}
            try:
                cli("generateblock", mine, [done["hex"]], "false")
                valid = True
            except RuntimeError:
                valid = False
            assert valid == done["complete"] == (not open_inputs), (row, valid, done)
            built = []
            for n, i in enumerate(inputs):
                core = n not in open_inputs
                says = "unsigned" if not core else "unknown" if i.kind == "bare_multisig" else "signed"
                built.append({"kind": i.kind, "form": i.form, "core": core, "says": says})
            rows.append({"name": f"core_{row}", "valid": valid, "inputs": built, "hex": done["hex"]})
    finally:
        subprocess.run(["bitcoin-cli", *base, "stop"], check=False, stdout=subprocess.DEVNULL)
    head = {
        "source": "mnemonic-engrave scripts/gen-tx-signed-core.py",
        "node": node,
        "keys": "hardened children of the BIP-32 test vector 1 master key, regtest",
        "seed": seed,
        "valid": "a block holding the transaction is valid to the node",
        "core": "whether the node's signer calls the input finished",
        "says": "what the input says without the script it spends",
    }
    with open(out, "w") as f:
        f.write("{" + json.dumps(head, indent=1)[1:-2] + ',\n "vectors": [\n')
        f.write(",\n".join("  " + json.dumps(r) for r in rows) + "\n ]\n}\n")
    finished = sum(i["core"] for r in rows for i in r["inputs"])
    print(f"{len(rows)} transactions, {len(flat)} inputs ({finished} finished), {sum(r['valid'] for r in rows)} valid")


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
