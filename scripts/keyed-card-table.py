#!/usr/bin/env python3
"""Random keyed wallets: what `me` seats and shows of the md1 card with keys
against what `md` says of it.

    MD=<md> MK=<mk> MS=<ms> scripts/keyed-card-table.py
        makes crates/me-cli/tests/vectors/keyed_random.json, the fixed cases
        that `tests/keyed_card_random.rs` runs
    MD=<md> MK=<mk> MS=<ms> ME=<me> scripts/keyed-card-table.py --check N [--seed S]
        makes N wallets and runs `me` on each, writing nothing; exit 1 if any
        differs

`md` must write the md1 card with keys that holds the parent fingerprint of
each key (field 0x06), at the commit `me` pins. What varies: the script kind,
the number of keys and the threshold, the derivation scheme and account of each
key (shared by all keys or not), fingerprints on the card or not, and key cards
with or without their fingerprint. Published test words, testnet keys. Not
covered: chunk set ids that collide, use-site paths other than <0;1>, mainnet.
"""
import json
import os
import pathlib
import random
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent / "crates/me-cli/tests/vectors/keyed_random.json"
SEED, CASES = 20261230, 14

PHRASES = [
    "abandon " * 11 + "about",
    "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
    "zoo " * 11 + "wrong",
    "abandon " * 23 + "art",
    "void come effort suffer camp survey warrior heavy shoot primary clutch crush "
    "open amazing screen patrol group space point ten exist slush involve unfold",
]
# A phrase no wallet here uses: the key card of another wallet.
OTHER = "ozone drill grab fiber curtain grace pudding thank cruise elder eight picnic"
SCHEMES = ["bip44", "bip49", "bip84", "bip86", "bip48", "bg002h-wsh", "bg002h-tr"]
H = "ab" * 32

# kind -> (number of keys, threshold range) -> template; None: fixed.
SINGLE = {
    "wpkh": "wpkh({0})",
    "pkh": "pkh({0})",
    "sh-wpkh": "sh(wpkh({0}))",
    "tr": "tr({0})",
}
MULTI = {
    "wsh-sortedmulti": "wsh(sortedmulti({k},{keys}))",
    "wsh-multi": "wsh(multi({k},{keys}))",
    "sh-wsh-sortedmulti": "sh(wsh(sortedmulti({k},{keys})))",
    "sh-sortedmulti": "sh(sortedmulti({k},{keys}))",
}
OTHERS = {
    "tr-sortedmulti_a": (3, "tr({0},sortedmulti_a(2,{1},{2}))"),
    "wsh-timelock": (2, "wsh(or_d(pk({0}),and_v(v:pkh({1}),older(144))))"),
    "wsh-no-key-path": (1, "wsh(or_i(pk({0}),and_v(v:sha256(" + H + "),older(1008))))"),
}
KINDS = [*SINGLE, *MULTI, *OTHERS]

# The no-key warning ends in other words in md 0.29 than in `me`, which has
# md 0.28.0's. Only the ending: the rest of the warning is compared.
ENDINGS = (
    " It was minted with --experimental; the card carries no record of that, so this "
    "is derived from the policy itself.",
    " The card carries no record of how it was made; this is read from the policy itself.",
)

MD, MK, MS = (os.environ.get(n, n.lower()) for n in ("MD", "MK", "MS"))
ENV = {"PATH": "/usr/bin:/bin", "HOME": tempfile.gettempdir()}


def run(args, cwd):
    p = subprocess.run(args, capture_output=True, text=True, env=ENV, cwd=cwd)
    return p.returncode, p.stdout, p.stderr


def must(args, cwd):
    rc, out, err = run(args, cwd)
    if rc:
        sys.exit(f"{args[:3]}: exit {rc}\n{err}")
    return out, err


def words(args, cwd, prefix):
    out, _ = must(args, cwd)
    return [w for w in out.split() if w.startswith(prefix)]


def derive(phrase, scheme, account, cwd):
    out = words([MS, "derive", "--allow-argv-secret", "--phrase", phrase.strip(),
                 "--origin-path", scheme, "--account", str(account), "--network", "testnet"],
                cwd, "")
    return tuple(out[out.index(f) + 1]
                 for f in ("master_fingerprint:", "account_path:", "account_xpub:"))


def lines(err, *starts):
    return [line for line in err.splitlines() if line.startswith(starts)]


def wallet(number, rng, cwd):
    """One random wallet and everything `md` says of it."""
    kind = KINDS[number % len(KINDS)]
    k = None
    if kind in SINGLE:
        n, shape = 1, SINGLE[kind]
    elif kind in MULTI:
        n = rng.randint(2, 5)
        k = rng.randint(1, n)
        shape = MULTI[kind]
    else:
        n, shape = OTHERS[kind]
    shared = rng.random() < 0.4
    one = (rng.choice(SCHEMES), rng.randrange(0, 50))
    masters = rng.sample(PHRASES, n)
    keys = []
    for phrase in masters:
        scheme, account = one if shared else (rng.choice(SCHEMES), rng.randrange(0, 2**29))  # md1's limit
        keys.append(derive(phrase, scheme, account, cwd))
    at = [f"@{i}/{p.removeprefix('m/')}/<0;1>/*" for i, (_, p, _) in enumerate(keys)]
    template = shape.format(*at, k=k, keys=",".join(at))
    named = rng.random() < 0.8
    private = rng.random() < 0.15

    def card(with_keys):
        args = [MD, "encode", template, "--network", "testnet", "--group-size", "0"]
        if kind == "wsh-no-key-path":
            args.append("--experimental")
        for i, (fp, _, xpub) in enumerate(keys):
            if named:
                args += ["--fingerprint", f"@{i}={fp}"]
            if with_keys:
                args += ["--key", f"@{i}={xpub}"]
        return words(args, cwd, "md1")

    keyed, keyless = card(True), card(False)
    cards = pathlib.Path(cwd, "card.txt")
    cards.write_text("\n".join(keyed) + "\n")

    def key_card(key, tie):
        fp, path, xpub = key
        origin = ["--privacy-preserving"] if private else ["--origin-fingerprint", fp]
        return words([MK, "encode", "--xpub", xpub, *origin, "--origin-path", path, *tie,
                      "--group-size", "0"], cwd, "mk1")

    mk = [key_card(key, ["--from-md1-set", "card.txt"]) for key in keys]
    other = derive(OTHER, *(one if shared else (rng.choice(SCHEMES), rng.randrange(0, 50))), cwd)
    foreign = key_card(other, ["--untied"])
    pathlib.Path(cwd, "mk.txt").write_text("\n".join(s for c in mk for s in c) + "\n")

    out, _ = must([MD, "inspect", "--json", *keyed], cwd)
    inspect = json.loads(out)
    address, _ = must([MD, "address", *keyed, "--network", "testnet"], cwd)
    descriptor, said = must([MD, "descriptor", *keyed, "--network", "testnet"], cwd)
    rc, _, seated = run([MD, "descriptor", *keyless, "--from-mk1-file", "mk.txt",
                         "--network", "testnet"]
                        + (["--experimental"] if kind == "wsh-no-key-path" else []), cwd)
    return {
        "name": f"{number:03}-{kind}" + ("-shared" if shared else "")
                + ("" if named else "-no-fp") + ("-private-cards" if private else ""),
        "kind": kind,
        "keys": n,
        "card": keyed,
        "keyless": keyless,
        "mk": mk,
        "foreign": foreign,
        "chunk_set_id": "0x" + inspect["md1_encoding_id"]["hex"][:5],
        "address": address.split()[0],
        # The warning about a printed descriptor without key origins is not one
        # about the card: `me bundle` prints no descriptor.
        "warnings": [x for x in lines(said, "warning:")
                     if not x.startswith("warning: this descriptor carries NO key origins")],
        "descriptor": descriptor.strip(),
        "keyless_exit": rc,
        "keyless_says": lines(seated, "note: the key", "note: address 0"),
        # `me`'s descriptor intake reads single-sig and sortedmulti; without
        # fingerprints `md` prints no origin and `me` will not guess the path.
        "me_reads_descriptor": named and (kind in SINGLE or kind in MULTI and "sortedmulti" in kind),
    }


def same_endings(warnings):
    for ending in ENDINGS:
        warnings = [x.replace(ending, "") for x in warnings]
    return warnings


def differences(me, w, cwd):
    """What `me` does with wallet `w` that `md` does not say."""
    bad = []

    def expect(what, got, want):
        if got != want:
            bad.append(f"{what}: me {got!r}, md {want!r}")

    def feed(name, strings):
        pathlib.Path(cwd, name).write_text("\n".join(strings) + "\n")
        return name

    mk = [s for c in w["mk"] for s in c]
    rc, out, err = run([me, "bundle", "--in", feed("set.txt", w["card"] + mk)], cwd)
    expect("bundle exit", rc, 0)
    if rc == 0:
        manifest = json.loads(out)
        plates = manifest["plates"]
        md1 = [p for p in plates if p["kind"] == "md1"]
        expect("md1 plates", [p["string"] for p in md1], w["card"])
        expect("chunk set id", {p.get("chunk_set_id") for p in md1}, {w["chunk_set_id"]})
        expect("mk1 plates", sorted(p["string"] for p in plates if p["kind"].startswith("mk1")), sorted(mk))
        expect("keyless_template", manifest.get("keyless_template"), False)
        expect("missing_keys", manifest.get("missing_keys"), None)
        said = [x.removeprefix("me: ") for x in lines(err, "me: warning:")]
        expect("warnings", same_endings(said), same_endings(w["warnings"]))

    swapped = w["foreign"] + [s for c in w["mk"][1:] for s in c]
    rc, _, _ = run([me, "bundle", "--in", feed("swapped.txt", w["card"] + swapped)], cwd)
    expect("bundle exit with the key card of another wallet", rc, 8)

    rc, _, err = run([me, "sysw", "pack", "--expect", "descriptor,cosigner", "--no-now",
                      "--in", feed("twin.txt", w["keyless"] + mk), "--out", "twin.bin"], cwd)
    expect("keyless twin refused", rc != 0, w["keyless_exit"] != 0)
    # `me` writes a key card's set id as 0x12345, `md` as 12345.
    said = [re.sub(r"\b0x([0-9a-f]{5})\b", r"\1", x.removeprefix("me: "))
            for x in lines(err, "me: note: the key", "me: note: address 0")]
    if w["keyless_exit"] == 0:
        expect("keyless twin notes", said, w["keyless_says"])
        for line in said:
            found = re.match(r"note: address 0 \(chain 0, index 0\) is (\S+)", line)
            if found:
                expect("address 0 of the twin and of the card", found[1], w["address"])

    if w["me_reads_descriptor"]:
        rc, _, err = run([me, "sysw", "pack", "--as", "md1", "--no-now", "--out", "own.bin",
                          "--in", feed("descriptor.txt", [w["descriptor"]])], cwd)
        expect("pack --as md1 exit", rc, 0)
        if rc == 0:
            raw = pathlib.Path(cwd, "own.bin").read_bytes()
            own = [x.decode() for x in re.findall(rb"md1[02-9ac-hj-np-z]+", raw)]
            expect("card that me makes from md's descriptor", own, w["card"])
    return bad


def main():
    args = sys.argv[1:]
    check = int(args[args.index("--check") + 1]) if "--check" in args else 0
    seed = int(args[args.index("--seed") + 1]) if "--seed" in args else SEED
    me = os.environ.get("ME")
    if check and not me:
        sys.exit("--check needs ME=<me>")
    rng = random.Random(seed)
    version = subprocess.run([MD, "--version"], capture_output=True, text=True).stdout.strip()
    with tempfile.TemporaryDirectory() as cwd:
        ENV["HOME"] = cwd
        if not check:
            table = [wallet(i, rng, cwd) for i in range(CASES)]
            OUT.write_text(json.dumps(
                {"made_by": "scripts/keyed-card-table.py", "md": version, "seed": seed,
                 "wallets": table}, indent=1) + "\n")
            print(f"{OUT}: {len(table)} wallets, seed {seed}, {version}")
            return
        seen, failed, tally = 0, 0, {}
        for i in range(check):
            w = wallet(i, rng, cwd)
            bad = differences(me, w, cwd)
            seen += 1
            failed += bool(bad)
            for key in (w["kind"], f"{w['keys']} keys",
                        "shared path" if "-shared" in w["name"] else "paths per key",
                        "no fingerprints" if "-no-fp" in w["name"] else "fingerprints",
                        "keyless twin seated" if w["keyless_exit"] == 0 else "keyless twin refused",
                        "with warnings" if w["warnings"] else "no warnings",
                        "card made from descriptor" if w["me_reads_descriptor"] else "no intake"):
                tally[key] = tally.get(key, 0) + 1
            for line in bad:
                print(w["name"], line)
        print(f"seed {seed}, {version}: {seen} wallets, {failed} differ")
        for key, count in sorted(tally.items()):
            print(f"  {key}: {count}")
        sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
