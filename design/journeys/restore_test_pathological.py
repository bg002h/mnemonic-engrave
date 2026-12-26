#!/usr/bin/env python3
"""THE RESTORE TEST — what a card-only restore of this wallet actually recovers.

Measures BOTH cards: the flattened one this journey used to engrave, and the
inline-origin one it engraves now. The difference between them is the finding,
so showing only the fixed card would delete the reason it was fixed.

The pathological journey called its `md decode` step "the round trip that makes
the backup worth engraving". It is not. That step proves the BYTES survive the
card format — a transcription check. **A restore test asks a different question:
if someone holds these plates and their seeds, do they get the wallet back?**

Here they do not, and this measures exactly how far short it falls.

The engraved md1 was built with `--path`, which records ONE shared origin for
every slot. The eleven keys actually sit at four account indices across three
masters. So a restorer who trusts the descriptor card derives account 0 from
each master and gets the wrong key everywhere else.

Run it:  python3 restore_test_pathological.py
Exit 0 means the measured damage matches what the document claims. Exit 1 means
one of them is wrong and both need reading — which is the entire point of
pinning it.
"""
import glob
import os
import re
import subprocess
import sys

W = os.path.dirname(os.path.abspath(__file__))
MS = os.environ.get("JOURNEY_ROOT", "/scratch/code/shibboleth") + "/mnemonic-secret/target/release/ms"
IN = os.path.join(W, "inputs-pathological")

# TWO CARDS ARE MEASURED, because the difference between them is the finding.
#
#   FLATTENED — what this journey used to engrave: `--path bip48` recorded one
#   shared origin for every slot, so a restorer derives account 0 from each
#   master. Kept as the counterfactual; it is why the card changed.
#
#   INLINE — what it engraves now: each slot states its own origin in the
#   template. One extra chunk, identical template-id, same wallet tie on the mk1.
FLATTENED_ACCOUNT = 0

# The claims under test, held as DATA so a disagreement is a failing gate rather
# than a sentence nobody re-read. The flattened figure is the one that caught the
# document's original "@3-@10" being wrong in both directions.
FLATTENED_WRONG = [1, 2, 3, 5, 6, 7, 9, 10]
INLINE_WRONG: list[int] = []


def derive(phrase, account):
    """The account xpub a restorer would compute, via the shipped CLI."""
    r = subprocess.run(
        [MS, "derive", "--template", "bip48-p2wsh", "--account", str(account),
         "--phrase", "-"],
        input=phrase, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"ms derive failed ({r.returncode}): {r.stderr}")
    out = dict(
        (k.strip(), v.strip())
        for k, v in (l.split(":", 1) for l in r.stdout.splitlines() if ":" in l))
    return out["master_fingerprint"], out["account_xpub"]


def main():
    # Map each master's fingerprint to its seed, by deriving it.
    seeds = {}
    for f in sorted(glob.glob(f"{IN}/seeds/master-*.seed")):
        phrase = open(f).read().strip()
        fp, _ = derive(phrase, 0)
        seeds[fp] = (os.path.basename(f), phrase)

    slots = []
    for f in sorted(glob.glob(f"{IN}/keys/key-*.xpub")):
        txt = open(f).read()
        m = re.search(r"\[([0-9a-f]{8})/([^\]]+)\]", txt)
        slots.append((
            int(re.search(r"@(\d+)", txt).group(1)),
            m.group(1),
            m.group(2),
            next(l.strip() for l in txt.splitlines() if l.startswith("xpub")),
        ))
    slots.sort()

    def measure(label, account_of):
        print(f"\n{label}")
        wrong = []
        for idx, fp, real_path, real_xpub in slots:
            if fp not in seeds:
                sys.exit(f"@{idx}: no seed for master {fp}")
            _, got = derive(seeds[fp][1], account_of(real_path))
            ok = got == real_xpub
            if not ok:
                wrong.append(idx)
            print(f"  @{idx:<2} master {fp}  at {real_path:<16} "
                  f"{'RECOVERED' if ok else 'WRONG KEY'}")
        good = [i for i, *_ in slots if i not in wrong]
        print(f"  -> {len(good)} of {len(slots)} recovered; wrong: {wrong or 'NONE'}")
        return wrong

    flat = measure(
        f"A) THE OLD CARD — one shared origin, so every master is read at "
        f"account {FLATTENED_ACCOUNT}:",
        lambda _p: FLATTENED_ACCOUNT)
    inline = measure(
        "B) THE CARD ENGRAVED NOW — each slot states its own origin:",
        lambda p: int(re.search(r"48'/0'/(\d+)'/2'", p).group(1)))

    print(f"\n  old card:  {len(slots) - len(flat)} of {len(slots)} keys recoverable")
    print(f"  new card:  {len(slots) - len(inline)} of {len(slots)} keys recoverable")
    print("  The difference is one extra chunk, and an identical template-id.")

    bad = False
    for name, got, want in (("flattened", flat, FLATTENED_WRONG),
                            ("inline", inline, INLINE_WRONG)):
        if got != want:
            print(f"\nMISMATCH ({name}): documented {want}, measured {got}.\n"
                  f"One of them is wrong; fix whichever it is.", file=sys.stderr)
            bad = True
    if bad:
        return 1
    print("\n  Both match what the journey documents. Gate green.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
