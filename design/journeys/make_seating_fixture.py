#!/usr/bin/env python3
"""Mint the fixture for the key-card seating walk.

A KEYLESS template, one mk1 key card per slot, and the addresses the HOST
derives for the seated wallet — everything from the conformance corpus, so the
expected values have the primary Rust implementation behind them rather than
this script.

    python3 make_seating_fixture.py

Writes out/seating/seating-fixture.json, which capture_seating.py reads.
"""
import json
import os
import subprocess
import sys

W = os.path.dirname(os.path.abspath(__file__))
C = os.environ.get("JOURNEY_ROOT", "/scratch/code/shibboleth")
MD = f"{C}/descriptor-mnemonic/target/release/md"
MK = f"{C}/mnemonic-key/target/release/mk"
V = f"{C}/seedhammer/md/testdata/vectors"
OUT = os.path.join(W, "out", "seating")
VECTOR = "keyed_tr_with_leaf"
# The tie of some other wallet (wallet 1 of the key card tie's spec).
OTHER_TIE = "4bb3aabd"


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"{' '.join(cmd[:3])}… failed ({r.returncode}):\n{r.stderr}")
    return r.stdout


def main():
    os.makedirs(OUT, exist_ok=True)
    rec = json.load(open(f"{V}/{VECTOR}.conformance.json"))
    xpub = {k["index"]: k["xpub"] for k in rec["keys"]}
    template_text = open(f"{V}/{VECTOR}.template").read().strip()

    # The KEYLESS template: the same policy text with no --key at all.
    tmpl = [l for l in run([MD, "encode", template_text,
                            "--group-size", "0", "--force-chunked"]).splitlines()
            if l.startswith("md1")]

    ins = run([MD, "inspect"] + tmpl)
    tid = next(l.split(": ", 1)[1].strip() for l in ins.splitlines()
               if l.startswith("wallet-descriptor-template-id:"))

    # Every key card names the WALLET by its tie, which mk works out from the
    # md1 that holds the keys: the KEYED form of the same policy.
    keyed = [l.strip().replace(" ", "") for l in open(f"{V}/{VECTOR}.phrase.txt")
             if l.strip().startswith("md1")]
    names_wallet = [a for s in keyed for a in ("--from-md1", s)]

    # One card per slot, each declaring its own origin.
    def key_card(i, wallet):
        path = origins[i]
        if not path.startswith("m/"):
            path = "m/" + path
        return [l.strip() for l in run([
            MK, "encode", "--xpub", xpub[i], "--origin-path", path,
            "--origin-fingerprint", "73c5da0a", *wallet,
            "--group-size", "0"]).splitlines() if l.strip().startswith("mk1")]

    origins = {}
    for line in ins.splitlines():
        line = line.strip()
        if line.startswith("@") and ":" in line:
            slot, path = line.split(":", 1)
            origins[int(slot[1:])] = path.strip().strip("[]")
    if not origins:
        sys.exit("md inspect reported no origins; cannot build key cards")

    cards = [key_card(i, names_wallet) for i in sorted(origins)]

    # PRESENT THEM IN REVERSE. Seating is by declaration, never by gather order,
    # and a fixture that happens to be in slot order would not notice if that
    # stopped being true.
    cards.reverse()

    # What the host derives — from the KEYED form of the same policy, which is
    # the wallet the seating must reconstruct.
    keyargs = []
    for i in sorted(xpub):
        keyargs += ["--key", f"@{i}={xpub[i]}"]
    addrs = []
    for chain in ("0", "1"):
        flag = ["--change"] if chain == "1" else []
        addrs += [l for l in run([MD, "address", "--template", template_text]
                                 + keyargs + flag + ["--count", "2"]).splitlines()
                  if l.startswith("bc1")]

    # THE ID THE SCREEN WILL SHOW IS THE TEMPLATE ID, not the policy id, and
    # that is correct rather than a limitation. The gathered card IS a keyless
    # template; its authoritative identity is the key-STABLE template id, and
    # `FormAwareIdChunks` returns exactly that. Showing the key-DEPENDENT policy
    # id after seating would claim the card carries keys it does not — the
    # engraved plate would still decode to a template, and an operator
    # comparing that id against the plate later would find it absent.
    #
    # What proves WHICH wallet the seating produced is the addresses, which is
    # why they are the substantive half of this fixture.
    pid = tid

    # The refusal arm's cards: PERFECTLY VALID, the same keys at the same
    # places, but every one names another wallet. No key and no origin is
    # wrong, so only the tie can tell.
    #
    # Not corrupted ones: mk1 carries a BCH checksum, so a mangled card is
    # dropped at the SCANNER and never reaches seating at all (measured: the
    # gather tally stayed at 0 key cards). And not one card only: beside a card
    # that names this wallet the device warns and still shows the addresses.
    other = [key_card(i, ["--tie", OTHER_TIE]) for i in sorted(origins)]
    other.reverse()

    fx = {"template": tmpl, "keyCards": cards, "policyId": pid,
          "addresses": addrs, "otherWalletCards": other}
    p = os.path.join(OUT, "seating-fixture.json")
    with open(p, "w") as f:
        json.dump(fx, f, indent=1)
    print(f"wrote {p}")
    print(f"  template {len(tmpl)} chunk(s), {len(cards)} key card(s) (reversed), "
          f"template id {pid}")
    for a in addrs:
        print(f"  {a}")
    print(f"  refusal cards: {len(other)}, each naming wallet {OTHER_TIE}")


if __name__ == "__main__":
    main()
