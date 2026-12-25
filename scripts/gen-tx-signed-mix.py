#!/usr/bin/env python3
"""Make signed_multisig_v1.json: fully, half and not signed multisig inputs,
judged by a throwaway regtest node (Bitcoin Core) and by `mt encode`.

Keys are hardened children of BIP-32 test vector 1's master key (published).
The node judges every input (signrawtransactionwithkey with no key runs the
script check and names the inputs that fail) and every transaction
(testmempoolaccept); `mt encode --qr --offline` judges every transaction too.
Nothing is written unless all three agree with how the row was made. Txids
differ from run to run (coinbase inputs), so a committed file is not reproduced
byte for byte; it is copied unchanged to seedhammer mt/testdata/.

Usage: scripts/gen-tx-signed-mix.py <new-empty-datadir> <multisig-out.json>
"""

import hashlib
import hmac
import importlib
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
gen = importlib.import_module("gen-tx-signed-kinds")

RPCPORT = 18939
CURVE_N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
# (k, n): a k-of-n multisig. Each is made in all three script kinds.
SHAPES = [(1, 1), (1, 2), (2, 2), (2, 3), (15, 15)]
MULTISIG_KINDS = [("p2sh", "legacy"), ("p2wsh", "bech32"), ("p2sh_p2wsh", "p2sh-segwit")]
SEGWIT = ("p2wsh", "p2sh_p2wsh", "p2wpkh", "p2sh_p2wpkh", "taproot_key", "taproot_script")


def varint(n):
    return bytes([n]) if n < 0xFD else b"\xfd" + n.to_bytes(2, "little")


def split(hex_tx):
    """A serialized transaction as [version, inputs, outputs, locktime]; an
    input is [outpoint, scriptSig, sequence, witness items]."""
    d = bytes.fromhex(hex_tx)
    pos = 4
    segwit = d[4:6] == b"\x00\x01"
    if segwit:
        pos = 6
    n, pos = gen.compact(d, pos)
    inputs = []
    for _ in range(n):
        outpoint = d[pos : pos + 36]
        pos += 36
        length, pos = gen.compact(d, pos)
        script_sig = d[pos : pos + length]
        pos += length
        inputs.append([outpoint, script_sig, d[pos : pos + 4], []])
        pos += 4
    start = pos
    n_out, pos = gen.compact(d, pos)
    for _ in range(n_out):
        pos += 8
        length, pos = gen.compact(d, pos)
        pos += length
    outputs = d[start:pos]
    if segwit:
        for i in inputs:
            count, pos = gen.compact(d, pos)
            for _ in range(count):
                length, pos = gen.compact(d, pos)
                i[3].append(d[pos : pos + length])
                pos += length
    return [d[:4], inputs, outputs, d[pos:]]


def join(tx):
    version, inputs, outputs, locktime = tx
    segwit = any(i[3] for i in inputs)
    b = version + (b"\x00\x01" if segwit else b"") + varint(len(inputs))
    for outpoint, script_sig, sequence, _ in inputs:
        b += outpoint + varint(len(script_sig)) + script_sig + sequence
    b += outputs
    if segwit:
        for i in inputs:
            b += varint(len(i[3]))
            for item in i[3]:
                b += varint(len(item)) + item
    return (b + locktime).hex()


class Node:
    """A regtest node with one coin per script kind, and the keys to spend it."""

    def __init__(self, datadir):
        self.base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]
        subprocess.run(["bitcoind", *self.base, "-daemon", "-listen=0", "-connect=0"], check=True)

    def cli(self, *args):
        # -named is an option; every other word goes in on stdin, which keeps
        # keys and long scripts off the command line.
        options = ["-named"] if args[0] == "-named" else []
        words = [str(a) for a in args[len(options) :]]
        cmd = ["bitcoin-cli", *self.base, "-rpcwait", *options, "-stdin"]
        r = subprocess.run(cmd, input="\n".join(words) + "\n", capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError(f"{words[0]}: {r.stderr.strip()}")
        text = r.stdout.strip()
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            return text

    def stop(self):
        subprocess.run(["bitcoin-cli", *self.base, "stop"], check=False)

    def setup(self):
        body = gen.b58check_decode(gen.XPRV)
        tprv = gen.b58check_encode(bytes.fromhex("04358394") + body[4:])
        master, chain = int.from_bytes(body[46:78], "big"), body[13:45]

        def child(key, code, index):
            data = b"\x00" + key.to_bytes(32, "big") + (index + 2**31).to_bytes(4, "big")
            h = hmac.new(code, data, hashlib.sha512).digest()
            return (int.from_bytes(h[:32], "big") + key) % CURVE_N, h[32:]

        def wif(key):
            return gen.b58check_encode(b"\xef" + key.to_bytes(32, "big") + b"\x01")

        def pubkey(secret):
            d = self.cli("getdescriptorinfo", f"pkh({secret})")["descriptor"]
            return d[4 : d.index(")")]

        single = {
            "p2pkh": f"pkh({tprv}/0h/0)",
            "p2wpkh": f"wpkh({tprv}/2h/0)",
            "p2sh_p2wpkh": f"sh(wpkh({tprv}/4h/0))",
            "taproot_key": f"tr({tprv}/6h/0)",
            "taproot_script": f"tr({gen.NUMS},pk({tprv}/7h/0))",
        }
        self.cli("-named", "createwallet", "wallet_name=w", "blank=true", "descriptors=true")
        self.scripts = {}
        imports = []
        for name, desc in single.items():
            full = desc + "#" + self.cli("getdescriptorinfo", desc)["checksum"]
            imports.append({"desc": full, "timestamp": "now"})
            self.scripts[name] = {"address": self.cli("deriveaddresses", full)[0]}
        assert all(r["success"] for r in self.cli("importdescriptors", json.dumps(imports)))

        number = 100
        for kind, address_type in MULTISIG_KINDS:
            for k, n in SHAPES:
                number += 1
                account = child(master, chain, number)
                keys = [wif(child(*account, i)[0]) for i in range(n)]
                made = self.cli(
                    "createmultisig", k, json.dumps([pubkey(s) for s in keys]), address_type
                )
                script = {"address": made["address"], "kind": kind, "k": k, "keys": keys}
                if kind == "p2sh":
                    script["prev"] = {"redeemScript": made["redeemScript"]}
                else:
                    script["prev"] = {"witnessScript": made["redeemScript"]}
                    if kind == "p2sh_p2wsh":
                        program = hashlib.sha256(bytes.fromhex(made["redeemScript"])).hexdigest()
                        script["prev"]["redeemScript"] = "0020" + program
                self.scripts[f"{kind}_{k}of{n}"] = script

        for name, script in self.scripts.items():
            block = self.cli("generatetoaddress", 1, script["address"])[0]
            script["txid"] = self.cli("getblock", block)["tx"][0]
        self.dest = self.scripts["p2wpkh"]["address"]
        self.cli("generatetoaddress", 101, self.dest)
        for script in self.scripts.values():
            out = self.cli("gettxout", script["txid"], 0)
            script["amount"] = out["value"]
            script["spk"] = out["scriptPubKey"]["hex"]

    def prevout(self, name):
        s = self.scripts[name]
        return {
            "txid": s["txid"],
            "vout": 0,
            "scriptPubKey": s["spk"],
            "amount": s["amount"],
            **s.get("prev", {}),
        }

    def spend(self, plan):
        """`plan` is [(script name, how)]. `how` is a number of signatures, or
        "blank" (no scriptSig, no witness) or "nowitness" (signed, then the
        witness taken out). A single-key input takes the number 1."""
        names = [name for name, _ in plan]
        assert len(set(names)) == len(names), names
        inputs = [{"txid": self.scripts[n]["txid"], "vout": 0} for n in names]
        total = sum(self.scripts[n]["amount"] for n in names)
        raw = self.cli(
            "createrawtransaction", json.dumps(inputs), json.dumps({self.dest: round(total - 0.001, 8)})
        )
        signed = self.cli("signrawtransactionwithwallet", raw)["hex"]
        keys, prevs = [], []
        for name, how in plan:
            script = self.scripts[name]
            if "keys" not in script:
                continue
            count = script["k"] if isinstance(how, str) else how
            keys += script["keys"][:count]
            prevs.append(self.prevout(name))
        if prevs:
            signed = self.cli(
                "signrawtransactionwithkey", signed, json.dumps(keys), json.dumps(prevs)
            )["hex"]
        tx = split(signed)
        for item, (name, how) in zip(tx[1], plan):
            if how == "blank":
                item[1], item[3] = b"", []
            elif how == "nowitness":
                item[3] = []
        return join(tx)

    def intended(self, plan):
        unsigned = []
        for i, (name, how) in enumerate(plan):
            needed = self.scripts[name].get("k", 1)
            if isinstance(how, str) or how < needed:
                unsigned.append(i)
        return unsigned

    def judged(self, plan, hex_tx):
        """The inputs whose script check the node fails."""
        # The node knows every coin; it needs only the multisig scripts.
        prevs = [self.prevout(name) for name, _ in plan if "keys" in self.scripts[name]]
        checked = self.cli("signrawtransactionwithkey", hex_tx, "[]", json.dumps(prevs))
        failed = {(e["txid"], e["vout"]) for e in checked.get("errors", [])}
        return [i for i, (name, _) in enumerate(plan) if (self.scripts[name]["txid"], 0) in failed]

    def row(self, name, plan):
        hex_tx = self.spend(plan)
        unsigned = self.intended(plan)
        said = self.judged(plan, hex_tx)
        assert said == unsigned, (name, plan, "made", unsigned, "node", said)
        verdict = self.cli("testmempoolaccept", json.dumps([hex_tx]))[0]
        assert verdict["allowed"] == (not unsigned), (name, plan, verdict)
        return {
            "name": name,
            "inputs": [f"{n}:{how}" for n, how in plan],
            "unsigned_inputs": unsigned,
            "mt_refused_input": mt_refused(hex_tx, unsigned),
            "txid": self.cli("decoderawtransaction", hex_tx)["txid"],
            "hex": hex_tx,
        }


def mt_refused(hex_tx, unsigned):
    """The input `mt encode` refuses the transaction for, or None."""
    r = subprocess.run(
        ["mt", "encode", "--qr", "--offline"], input=hex_tx + "\n", capture_output=True, text=True
    )
    if not unsigned:
        assert r.returncode == 0, ("mt refuses a signed transaction", r.stderr)
        return None
    assert r.returncode != 0, ("mt takes an unsigned transaction", hex_tx)
    first = r.stderr.split("\n", 1)[0]
    words = first.replace("'s", " ").split()
    assert "input" in words, ("mt names no input", r.stderr)
    number = int(words[words.index("input") + 1])
    assert number in unsigned, ("mt names a signed input", number, unsigned, first)
    return number


def grid(node):
    rows = []
    for kind, _ in MULTISIG_KINDS:
        for k, n in SHAPES:
            counts = range(k + 1) if k < 3 else [0, 1, k - 1, k]
            for sigs in counts:
                rows.append(node.row(f"{kind}_{k}of{n}_sigs{sigs}", [(f"{kind}_{k}of{n}", sigs)]))
    # Mixed transactions with one half-signed input among signed ones.
    mixed = [
        ("mixed_p2wsh", [("p2wpkh", 1), ("p2wsh_2of2", 1), ("p2pkh", 1)]),
        ("mixed_p2sh", [("p2sh_2of3", 1), ("p2sh_p2wsh_2of3", 2)]),
        ("mixed_nested", [("taproot_key", 1), ("p2sh_2of3", 2), ("p2sh_p2wsh_2of2", 1)]),
        ("mixed_15of15", [("p2wsh_15of15", 14), ("p2sh_p2wpkh", 1)]),
    ]
    rows += [node.row(name, plan) for name, plan in mixed]
    return rows


def write(path, node, rows):
    doc = {
        "source": "mnemonic-engrave scripts/gen-tx-signed-mix.py",
        "node": node.cli("getnetworkinfo")["subversion"],
        "mt": subprocess.run(["mt", "--version"], capture_output=True, text=True).stdout.strip(),
        "keys": "BIP-32 test vector 1 master key, regtest",
        "vectors": rows,
    }
    with open(path, "w", encoding="utf-8") as f:
        # One vector a line, so a diff names the row.
        head = json.dumps({k: v for k, v in doc.items() if k != "vectors"}, indent=1)
        f.write(head[:-2] + ',\n "vectors": [\n')
        f.write(",\n".join("  " + json.dumps(r) for r in rows))
        f.write("\n ]\n}\n")
    unsigned = sum(bool(r["unsigned_inputs"]) for r in rows)
    print(path, len(rows), "rows,", unsigned, "with an unsigned input")


def main(datadir, multisig_out):
    node = Node(datadir)
    try:
        node.setup()
        write(multisig_out, node, grid(node))
    finally:
        node.stop()


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
