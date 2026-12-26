#!/usr/bin/env python3
"""Make random scripts and the items beside them, and let Bitcoin Core say of each
whether the input that spends it is finished (`testmempoolaccept`).

It is the test of the opcodes one by one: no wallet writes such scripts. Each stands
in P2SH, in P2WSH or in a taproot leaf, begins with a real signature check, and goes
on with random opcodes over a few small items. The script then asks how many items
are left (OP_DEPTH), folds them into one, or leaves them. Timelocks are not drawn: a
reader that sees only the transaction counts them as met.

The output has the form of signed_by_script_v1.json, so the same test reads it:
SIGNED_BY_SCRIPT=<out.json> cargo nextest run -p mnemonic-engrave the_script_says

Keys are children of BIP-32 test vector 1's master key (published), regtest.

Usage: scripts/gen-random-scripts.py <new-empty-datadir> <count> <seed> <out.json>
Needs bitcoind and bitcoin-cli (31.1) on PATH. RPCPORT in the environment sets the
port.
"""

import base64
import collections
import http.client
import importlib
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
rule = importlib.import_module("gen-tx-signed-rule")
ec = rule.ec

RPCPORT = int(os.environ.get("RPCPORT", "28979"))
COIN, PAID = 100_000, 90_000
# opcode: (items it takes, items it leaves), for those that always leave as many.
EFFECT = {0x61: (0, 0), 0x69: (1, 0), 0x6D: (2, 0), 0x6E: (2, 4), 0x6F: (3, 6), 0x70: (4, 6), 0x71: (6, 6),
          0x72: (4, 4), 0x74: (0, 1), 0x75: (1, 0), 0x76: (1, 2), 0x77: (2, 1), 0x78: (2, 3), 0x7B: (3, 3),
          0x7C: (2, 2), 0x7D: (2, 3), 0x82: (1, 2), 0x87: (2, 1), 0x88: (2, 0), 0xA5: (3, 1), 0x9D: (2, 0)}
EFFECT |= {op: (1, 1) for op in (0x8B, 0x8C, 0x8F, 0x90, 0x91, 0x92, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA)}
EFFECT |= {op: (2, 1) for op in (0x93, 0x94, 0x9A, 0x9B, 0x9C, 0x9E, 0x9F, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4)}
EFFECT |= {op: (0, 1) for op in (0x4F, *range(0x51, 0x61))}
ODD = [0x50, 0x62, 0x65, 0x66, 0x6A, 0x7E, 0x80, 0x83, 0x89, 0x8D, 0x95, 0x99, 0xB0, 0xB9, 0xAB, 0xBB, 0xFE]
SMALL = [b"", b"\x01", b"\x01", b"\x02", b"\x03", b"\x05", b"\x81", b"\x82", b"\x80", b"\x00", b"\x01\x00", b"\xff\x00",
         b"\xff\xff\xff\x7f", b"\xff\xff\xff\xff\x00", b"abc"]


def body(rng, depth, budget):
    """Random opcodes, and the number of items they leave."""
    code = b""
    for _ in range(budget):
        p = rng.random()
        if p < 0.04:
            code += bytes([rng.choice(ODD)])
        elif p < 0.10 and depth:
            code += bytes([rng.choice([0x64, 0x63])])
            one, two = body(rng, depth - 1, 1), body(rng, depth - 1, 1)
            code += one[0]
            if rng.random() < 0.8:
                code += b"\x67" + two[0]
            code += b"\x68"
            depth = one[1]
        elif p < 0.14 and depth > 1:
            code += b"\x6b" + bytes([rng.choice([0x61, 0x76, 0x8B])]) + b"\x6c"
        elif p < 0.19 and depth > 2:
            code += rule.op_n(rng.randrange(1, 3)) + bytes([rng.choice([0x79, 0x7A])])
            depth += code[-1] == 0x79
        elif p < 0.22:
            code += bytes([0x73])
        elif p < 0.26:
            data = rng.choice([x for x in SMALL if len(x) > 1])
            code += rule.push(data)
            depth += 1
        else:
            fits = [op for op, (take, _) in EFFECT.items() if take <= depth]
            op = rng.choice(fits)
            code += bytes([op])
            depth += EFFECT[op][1] - EFFECT[op][0]
    return code, max(depth, 0)


def script(rng, key, where):
    items = [rng.choice(SMALL) for _ in range(rng.randrange(0, 6))]
    code, left = body(rng, len(items), rng.randrange(1, 6))
    end = rng.random()
    if end < 0.35 and left <= 16:
        code += b"\x74" + (rule.op_n(left) if left else b"\x00") + b"\x88" + b"\x75" * left + b"\x51"
    elif end < 0.8:
        code += bytes([rng.choice([0x93, 0x9B, 0x77, 0xA4])]) * max(0, left - 1)
    elif end < 0.9:
        code += b"\x75" * max(0, left - 1)
    if where == "leaf":
        return items, rule.push(key.x) + b"\xad" + code
    return items, rule.push(key.pub) + b"\xad" + code


def main(datadir, count, seed, out):
    rng = random.Random(seed)
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]
    os.makedirs(datadir)
    subprocess.run(["bitcoind", *base, "-daemonwait", "-listen=0", "-connect=0", "-disablewallet"], check=True)
    with open(f"{datadir}/regtest/.cookie") as f:
        login = {"Authorization": "Basic " + base64.b64encode(f.read().encode()).decode()}

    def rpc(method, *params):
        c = http.client.HTTPConnection("127.0.0.1", RPCPORT, timeout=900)
        c.request("POST", "/", json.dumps({"method": method, "params": params, "id": 1}), login)
        r = json.loads(c.getresponse().read())
        c.close()
        if r["error"]:
            raise RuntimeError(f"{method}: {r['error']}")
        return r["result"]

    miner, inner, keys = rule.Key(100), rule.Key(101), [rule.Key(200 + i) for i in range(20)]
    program = b"\x00" + rule.push(rule.h160(miner.pub))
    rows, why = [], collections.Counter()
    try:
        node = rpc("getnetworkinfo")["subversion"]
        mine = rpc("getdescriptorinfo", f"wpkh({miner.pub.hex()})")["descriptor"]
        groups = -(-count // 200)
        blocks = rpc("generatetodescriptor", 101 + groups, mine)
        for group in range(groups):
            made = []
            for _ in range(min(200, count - 200 * group)):
                where, key = rng.choice(["p2sh", "p2wsh", "p2wsh", "leaf", "leaf"]), rng.choice(keys)
                items, code = script(rng, key, where)
                control = b""
                if where == "p2sh":
                    spk = b"\xa9" + rule.push(rule.h160(code)) + b"\x87"
                elif where == "p2wsh":
                    spk = b"\x00" + rule.push(rule.sha(code))
                else:
                    tweak = int.from_bytes(rule.tagged(b"TapTweak", inner.x + rule.leaf(code)), "big")
                    x, y = rule.point((inner.even + tweak) % ec.N)
                    spk = b"\x51" + rule.push(x.to_bytes(32, "big"))
                    control = bytes([0xC0 + y % 2]) + inner.x
                made.append((where, key, items, code, spk, control))
            coin = (rpc("getblock", blocks[group])["tx"][0], 0)
            total = 50 * 100_000_000
            entry = {"coin": coin, "value": total, "script_sig": b"", "witness": []}
            pay = [(COIN, m[4]) for m in made] + [(total - COIN * len(made) - 1_000_000, program)]
            fund = rule.Tx([entry], pay)
            entry["witness"] = [miner.ecdsa(fund.v0(0, rule.p2pkh(miner.pub))), miner.pub]
            rpc("generateblock", mine, [fund.hex()])
            txid = rpc("decoderawtransaction", fund.hex())["txid"]
            for vout, (where, key, items, code, spk, control) in enumerate(made):
                entry = {"coin": (txid, vout), "value": COIN, "script_sig": b"", "witness": [], "spk": spk}
                tx = rule.Tx([entry], [(PAID, program)])
                if where == "leaf":
                    stack = [*items, rule.schnorr(key.d, tx.v1(0, 0, rule.leaf(code)))]
                    entry["witness"] = [*stack, code, control]
                elif where == "p2wsh":
                    entry["witness"] = [*items, key.ecdsa(tx.v0(0, code)), code]
                else:
                    stack = [*items, key.ecdsa(tx.legacy(0, code)), code]
                    # The shortest push of each item, as a node asks for it.
                    small = {b"": b"\x00", b"\x81": b"\x4f"} | {bytes([n]): rule.op_n(n) for n in range(1, 17)}
                    entry["script_sig"] = b"".join(small.get(x) or rule.push(x) for x in stack)
                raw = tx.hex()
                verdict = rpc("testmempoolaccept", [raw], 0)[0]
                why[verdict.get("reject-reason", "finished")] += 1
                core = verdict["allowed"]
                says = "signed" if core else "unsigned"
                about = {"kind": where, "form": code.hex(), "core": core, "says": says, "not_all": []}
                about["why"] = verdict.get("reject-details", "")
                rows.append({"name": f"random_{len(rows)}", "inputs": [about], "hex": raw})
    finally:
        subprocess.run(["bitcoin-cli", *base, "stop"], check=False, stdout=subprocess.DEVNULL)
    head = {"source": "mnemonic-engrave scripts/gen-random-scripts.py", "node": node, "seed": seed}
    with open(out, "w") as f:
        f.write("{" + json.dumps(head, indent=1)[1:-2] + ',\n "vectors": [\n')
        f.write(",\n".join("  " + json.dumps(r) for r in rows) + "\n ]\n}\n")
    for reason, n in why.most_common():
        print(n, reason)


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
