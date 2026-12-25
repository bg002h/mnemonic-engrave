#!/usr/bin/env python3
"""Make crates/me-cli/tests/vectors/wallet_tie_cards.txt: the key cards and the policy
cards of `tests/wallet_tie.rs`.

    MD=<md 0.28.0-dev> MK=<mk 0.24.0-dev> MD_REPO=<descriptor-mnemonic at that version> \\
        scripts/wallet-tie-cards.py [OUT]

The key cards are descriptor-mnemonic's own fixture (its scripts/wallet-tie-oracle.py, a
second program, made them); md makes the policy cards of the same keys. Published test
words, test network.
"""
import json, os, pathlib, subprocess, sys

MD, MK = os.environ.get("MD", "md"), os.environ.get("MK", "mk")
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else (
    pathlib.Path(__file__).resolve().parent.parent
    / "crates/me-cli/tests/vectors/wallet_tie_cards.txt")
CARDS = (pathlib.Path(os.environ["MD_REPO"])
         / "crates/md-cli/tests/fixtures/wallet_tie/cards.txt").read_text()


def must(args):
    return subprocess.run(args, capture_output=True, text=True, check=True).stdout


KEYS = {}
for line in CARDS.splitlines():
    row = line.split("\t")
    if row[0] in ("A", "B", "C", "D"):
        got = json.loads(must([MK, "decode", *row[3].split(), "--json"]))
        KEYS[row[0]] = got["origin_fingerprint"], got["xpub"]


def policy(name, template, who, fps=(), keys=()):
    a = [MD, "encode", template, "--network", "signet", "--group-size", "0"]
    for i, w in enumerate(who):
        a += ["--fingerprint", f"@{i}={KEYS[w][0]}"] if i in fps else []
        a += ["--key", f"@{i}={KEYS[w][1]}"] if i in keys else []
    return f"{name}\t" + " ".join(l for l in must(a).split() if l.startswith("md1"))


def multi(fn):
    return f"wsh({fn}(2," + ",".join(f"@{i}/48'/1'/0'/2'/<0;1>/*" for i in range(3)) + "))"


ROWS = [
    policy("one", multi("sortedmulti"), "ABC"),
    policy("one_named", multi("sortedmulti"), "ABC", range(3)),
    policy("one_keyed", multi("sortedmulti"), "ABC", range(3), range(3)),
    policy("one_partly", multi("sortedmulti"), "ABC", range(3), (0, 1)),
    policy("multi", multi("multi"), "ABC"),
    # `multi` of A, C, B has the first address of `sortedmulti` of A, B, C, not the second.
    policy("multi_acb", multi("multi"), "ACB", range(3)),
    policy("single", "wpkh(@0/48'/1'/0'/2'/<0;1>/*)", "A"),
]
OUT.write_text(CARDS + "\n# Policy cards of the same keys, made by md with this repository's scripts/wallet-tie-cards.py: name, strings.\n"
               + "\n".join(ROWS) + "\n")
