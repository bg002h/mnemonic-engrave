#!/usr/bin/env python3
"""Make one real signed transaction per input kind, from
a throwaway regtest node, plus the nested segwit ones with the witness removed
and inputs whose scriptSig or witness holds only empty items.

The keys are BIP-32 test vector 1's master key (published), re-encoded for the
test network. The node judges every row with testmempoolaccept: a signed row
must be accepted and a stripped row refused, or nothing is written. Txids differ
from run to run (coinbase inputs), so the committed rows are not reproduced byte
for byte. The tests read them in signed_shared_v1.json (tx-signed-shared.py, from
`kinds`).

Usage: scripts/gen-tx-signed-kinds.py <new-empty-datadir> <out.json>
"""

import hashlib
import json
import subprocess
import sys

XPRV = (
    "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi"
)
# BIP-341's point with no known discrete logarithm: forces the script path.
NUMS = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0"
ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
RPCPORT = 18937


def b58check_decode(s):
    n = 0
    for ch in s:
        n = n * 58 + ALPHABET.index(ch)
    raw = n.to_bytes(82, "big")
    body, check = raw[:-4], raw[-4:]
    assert hashlib.sha256(hashlib.sha256(body).digest()).digest()[:4] == check
    return body


def b58check_encode(body):
    raw = body + hashlib.sha256(hashlib.sha256(body).digest()).digest()[:4]
    n = int.from_bytes(raw, "big")
    out = ""
    while n:
        n, r = divmod(n, 58)
        out = ALPHABET[r] + out
    return out


def compact(data, pos):
    first = data[pos]
    if first < 0xFD:
        return first, pos + 1
    width = {0xFD: 2, 0xFE: 4, 0xFF: 8}[first]
    return int.from_bytes(data[pos + 1 : pos + 1 + width], "little"), pos + 1 + width


def strip_witness(hex_tx):
    """The legacy serialization of a segwit transaction (BIP-144)."""
    data = bytes.fromhex(hex_tx)
    assert data[4:6] == b"\x00\x01", "not a segwit serialization"
    pos = 6
    n_in, pos = compact(data, pos)
    for _ in range(n_in):
        pos += 36
        length, pos = compact(data, pos)
        pos += length + 4
    n_out, pos = compact(data, pos)
    for _ in range(n_out):
        pos += 8
        length, pos = compact(data, pos)
        pos += length
    return (data[:4] + data[6:pos] + data[-4:]).hex()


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
    n, pos = compact(d, pos)
    inputs = []
    for _ in range(n):
        outpoint = d[pos : pos + 36]
        pos += 36
        length, pos = compact(d, pos)
        script_sig = d[pos : pos + length]
        pos += length
        inputs.append([outpoint, script_sig, d[pos : pos + 4], []])
        pos += 4
    start = pos
    n_out, pos = compact(d, pos)
    for _ in range(n_out):
        pos += 8
        length, pos = compact(d, pos)
        pos += length
    outputs = d[start:pos]
    if segwit:
        for i in inputs:
            count, pos = compact(d, pos)
            for _ in range(count):
                length, pos = compact(d, pos)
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


def main(datadir, out):
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]

    def cli(*args):
        cmd = ["bitcoin-cli", *base, "-rpcwait", *[str(a) for a in args]]
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError(f"{args[0]}: {r.stderr.strip()}")
        text = r.stdout.strip()
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            return text

    subprocess.run(["bitcoind", *base, "-daemon", "-listen=0", "-connect=0"], check=True)
    try:
        body = b58check_decode(XPRV)
        tprv = b58check_encode(bytes.fromhex("04358394") + body[4:])

        def key(kind, i):
            return f"{tprv}/{kind}h/{i}"

        def multi(kind):
            return f"multi(2,{key(kind, 0)},{key(kind, 1)},{key(kind, 2)})"

        kinds = [
            ("p2pkh", f"pkh({key(0, 0)})"),
            ("p2sh_multisig", f"sh({multi(1)})"),
            ("p2wpkh", f"wpkh({key(2, 0)})"),
            ("p2wsh", f"wsh({multi(3)})"),
            ("p2sh_p2wpkh", f"sh(wpkh({key(4, 0)}))"),
            ("p2sh_p2wsh", f"sh(wsh({multi(5)}))"),
            ("taproot_key_path", f"tr({key(6, 0)})"),
            ("taproot_script_path", f"tr({NUMS},pk({key(7, 0)}))"),
        ]
        def checked(desc):
            return f"{desc}#{cli('getdescriptorinfo', desc)['checksum']}"

        # A bare multisig output has no address, so its coin is mined to the
        # descriptor itself.
        bare = checked(multi(8))
        cli("-named", "createwallet", "wallet_name=w", "blank=true", "descriptors=true")
        address = {}
        imports = [{"desc": bare, "timestamp": "now"}]
        for name, desc in kinds:
            full = checked(desc)
            imports.append({"desc": full, "timestamp": "now"})
            address[name] = cli("deriveaddresses", full)[0]
        assert all(r["success"] for r in cli("importdescriptors", json.dumps(imports)))

        def coinbase(name):
            if name == "bare_multisig":
                block = cli("generatetodescriptor", 1, bare)[0]
            else:
                block = cli("generatetoaddress", 1, address[name])[0]
            return cli("getblock", block)["tx"][0]

        coins = {name: coinbase(name) for name, _ in kinds}
        mixed = [coinbase("p2pkh"), coinbase("p2sh_p2wpkh")]
        coins["bare_multisig"] = coinbase("bare_multisig")
        cli("generatetoaddress", 101, address["p2wpkh"])
        dest = address["p2wpkh"]

        def signed(txids, amount):
            inputs = [{"txid": t, "vout": 0} for t in txids]
            raw = cli("createrawtransaction", json.dumps(inputs), json.dumps({dest: amount}))
            r = cli("signrawtransactionwithwallet", raw)
            assert r["complete"], r
            return r["hex"]

        vectors = []

        def row(name, hex_tx, unsigned):
            verdict = cli("testmempoolaccept", json.dumps([hex_tx]))[0]
            assert verdict["allowed"] == (not unsigned), (name, verdict)
            entry = {
                "name": name,
                "unsigned_inputs": unsigned,
                "txid": cli("decoderawtransaction", hex_tx)["txid"],
                "hex": hex_tx,
            }
            if unsigned:
                entry["node_reject_reason"] = verdict["reject-reason"]
            vectors.append(entry)

        for name, _ in kinds:
            hex_tx = signed([coins[name]], "49.999")
            row(name, hex_tx, [])
            if name.startswith("p2sh_p2w"):
                row(f"{name}_witness_removed", strip_witness(hex_tx), [0])
        row("p2pkh_and_p2sh_p2wpkh_witness_removed", strip_witness(signed(mixed, "99.999")), [1])

        # Bare multisig: signed; then what the signer writes with no key, which
        # is empty items only (no script is in the input).
        row("bare_multisig", signed([coins["bare_multisig"]], "49.999"), [])
        spk = cli("gettxout", coins["bare_multisig"], 0)["scriptPubKey"]["hex"]
        inputs = [{"txid": coins["bare_multisig"], "vout": 0}]
        raw = cli("createrawtransaction", json.dumps(inputs), json.dumps({dest: "49.999"}))
        prevs = [{"txid": coins["bare_multisig"], "vout": 0, "scriptPubKey": spk}]
        r = cli("signrawtransactionwithkey", raw, "[]", json.dumps(prevs))
        assert not r["complete"], r
        assert split(r["hex"])[1][0][1] in (b"\x00\x00", b"\x00\x00\x00"), r["hex"]
        row("bare_multisig_no_keys", r["hex"], [0])

        # Every item of a signed input replaced by an empty one.
        tx = split(signed([coins["p2pkh"]], "49.999"))
        tx[1][0][1] = b"\x00\x00"
        row("p2pkh_script_sig_of_empty_pushes", join(tx), [0])
        tx = split(signed([coins["p2wpkh"]], "49.999"))
        tx[1][0][3] = [b"", b""]
        row("p2wpkh_witness_of_empty_items", join(tx), [0])

        doc = {
            "source": "mnemonic-engrave scripts/gen-tx-signed-kinds.py",
            "node": cli("getnetworkinfo")["subversion"],
            "keys": "BIP-32 test vector 1 master key, regtest",
            "vectors": vectors,
        }
        with open(out, "w", encoding="utf-8") as f:
            json.dump(doc, f, indent=1)
            f.write("\n")
        for v in vectors:
            print(v["name"], v["unsigned_inputs"], v.get("node_reject_reason", "accepted"))
    finally:
        subprocess.run(["bitcoin-cli", *base, "stop"], check=False)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
