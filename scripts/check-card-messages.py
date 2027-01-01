"""Compare two me binaries offline on shuffled public cards. Usage: BASE HEAD [seed]."""
import json
from pathlib import Path
import random
import subprocess
import sys

VECTORS = Path(__file__).resolve().parents[1] / "crates/me-cli/tests/vectors"


def policy(file, name):
    rows = json.loads((VECTORS / file).read_text())["rows"]
    return next(row["md1"] for row in rows if row["name"] == name)


def run(binary, args, rows):
    return subprocess.run([binary, *args], capture_output=True, timeout=10,
                          input=("\n".join(rows) + "\n").encode())


def check(base, head, rng):
    bad = policy("bundle_not_valid.json", "seated-sh-sortedmulti-16")
    good = policy("bundle_seating.json", "signet-single")
    pack = ["sysw", "pack", "--no-now", "--out", "-"]
    warning = run(base, pack, bad).stderr.splitlines()[0]
    assert b"money sent to it can never be spent" in warning
    for case in range(48):
        rows = [bad + good, good, bad, bad + good + good][case % 4].copy()
        rng.shuffle(rows)
        before, after = [run(binary, pack, rows) for binary in (base, head)]
        assert before.returncode == after.returncode == 0 and before.stdout
        assert before.stdout == after.stdout
        expected = before.stderr.splitlines(keepends=True)
        if case % 4 in (0, 3):
            first = next(i for i, row in enumerate(rows) if row in bad)
            at = next(i for i, line in enumerate(expected) if line.startswith(b"warning: there are 2 md1 cards"))
            expected.insert(at + 1, f"warning: md1 card starting at record {first}, as given (records count from 0): ".encode()
                            + warning.removeprefix(b"warning: ") + b"\n")
        assert after.stderr == b"".join(expected), case


def check_keys(base, head, rng):
    keys = {}
    for line in (VECTORS / "wallet_tie_cards.txt").read_text().splitlines():
        if line.startswith("#") or not line:
            continue
        name, ident, *rest = line.split()
        if ident.startswith("md1"):
            break
        ties, *chunks = rest
        keys[name] = (ident, set() if ties == "-" else set(ties.split(",")), chunks)
    for case in range(64):
        a, b = [("C", "D"), ("B", "C"), ("A0", "C"), ("A_both", "D"),
                ("B_acb", "A_two_orders"), ("A_acb", "C"), ("A0", "D0"), ("A", "D")][case % 8]
        first, second = sorted([keys[a], keys[b]])
        rows = first[2] + second[2]
        rng.shuffle(rows)
        before, after = [run(binary, ["bundle"], rows) for binary in (base, head)]
        assert before.returncode == after.returncode == 0 and before.stdout
        assert before.stdout == after.stdout
        expected = before.stderr
        assert expected.startswith("me: WARNING — the policy card (md1) is missing".encode())
        if first[1] and second[1] and first[1].isdisjoint(second[1]):
            expected = (f"me: note: key cards 0x{first[0]} and 0x{second[0]} name different wallets\n"
                        .encode() + expected)
        assert after.stderr == expected, case

        # Row 31 already names the repeated card. No new warning on a refusal.
        repeated = first[2] * 2
        rng.shuffle(repeated)
        old, new = [run(binary, ["bundle"], repeated) for binary in (base, head)]
        assert old.returncode == new.returncode == 2 and old.stdout == new.stdout == b""
        assert old.stderr == new.stderr == (
            f"me: the strings of card 0x{first[0]} were given more than once; give each once\n".encode()
        )


if __name__ == "__main__":
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else random.SystemRandom().getrandbits(64)
    print("seed", seed, flush=True)
    check(sys.argv[1], sys.argv[2], random.Random(seed))
    check_keys(sys.argv[1], sys.argv[2], random.Random(seed))
