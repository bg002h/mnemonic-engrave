#!/usr/bin/env python3
"""Make crates/me-cli/tests/vectors/bundle_seating.json: sets of md1 and mk1
cards with md's own verdict on each. `tests/bundle_seating.rs` runs `me bundle`
on every row and wants the same verdict.

    MD=<md 0.28.0-dev> MK=<mk 0.24.0-dev> MD_REPO=<descriptor-mnemonic at that
        version> scripts/bundle-seating-table.py [OUT]

It needs md, mk (env MD and MK) and mnemonic (PATH). The keys are of published
test words only. The cards made here name no wallet, so only paths, fingerprints
and keys decide; `bundle-notes-table.py` has the cards that name one. The last
rows are md's own seating fixtures. Not covered: chunk-set ids that collide (md's
v-ap and v-collide rows), and `--seat`.
"""
import json, os, pathlib, subprocess, sys

MD, MK, MN = os.environ.get("MD", "md"), os.environ.get("MK", "mk"), "mnemonic"
WANT_MD = "md 0.28.0-dev"
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else (
    pathlib.Path(__file__).resolve().parent.parent
    / "crates/me-cli/tests/vectors/bundle_seating.json")
WORDS = {
    "A": "abandon " * 11 + "about",
    "B": "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "C": "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
    "D": "zoo " * 11 + "wrong",
    "E": "void come effort suffer camp survey warrior heavy shoot primary clutch crush "
         "open amazing screen patrol group space point ten exist slush involve unfold",
}


def run(args, stdin=None):
    p = subprocess.run(args, input=stdin or "", capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def must(args, stdin=None):
    rc, out, err = run(args, stdin)
    if rc:
        sys.exit(f"{args}: exit {rc}\n{err}")
    return out


_keys = {}


def key(who, path, net="mainnet"):
    """(fingerprint, xpub) of a signer at a path."""
    path = "m/" + path.removeprefix("m/")
    k = (who, path, net)
    if k not in _keys:
        got = must([MN, "convert", "--from", "phrase=-", "--to", "fingerprint", "--to", "xpub",
                    "--path", path, "--network", net, "--accept-coin-type-mismatch",
                    "--json"], WORDS[who])
        o = {x["node"]: x["value"] for x in json.loads(got)["to"]}
        _keys[k] = (o["fingerprint"], o["xpub"])
    return _keys[k]


def md1(template, net="mainnet", fps=(), keys=(), path=None, more=()):
    a = [MD, "encode", template, "--network", net, "--group-size", "0",
         "--accept-coin-type-mismatch", *more]
    for i, f in fps:
        a += ["--fingerprint", f"@{i}={f}"]
    for i, x in keys:
        a += ["--key", f"@{i}={x}"]
    if path:
        a += ["--path", path]
    return [l for l in must(a).split() if l.startswith("md1")]


_ties = {}


def tie_of(md):
    """The tie of the wallet of an md1 with all its keys."""
    if tuple(md) not in _ties:
        _ties[tuple(md)] = json.loads(must([MD, "inspect", *md, "--json"]))["wallet_tie"]
    return _ties[tuple(md)]


def mk1(who, path, ties=(), net="mainnet", fp=True, fingerprint=None):
    """A key card that names the wallets `ties`, or none."""
    f, x = key(who, path, net)
    a = [MK, "encode", "--xpub", x, "--origin-path", path, "--group-size", "0"]
    a += [x for t in ties for x in ("--tie", t)] or ["--untied"]
    a += ["--origin-fingerprint", fingerprint or f] if fp else ["--privacy-preserving"]
    return [l for l in must(a).split() if l.startswith("mk1")]


ROWS = []


def row(name, md, mk, net="mainnet", judged=None):
    """`judged`: the key-less md1 that md judges for a keyed `md`; the wallet it
    seats must then have the addresses of the keyed one."""
    mk = [s for card in mk for s in card]
    a = [MD, "address", *(judged or md), "--network", net, "--accept-coin-type-mismatch"]
    rc, out, err = run(a + ["--from-mk1", *mk])
    if judged and rc == 0 and out != must([MD, "address", *md, "--network", net]):
        rc, err = 1, "md: the seated wallet has other addresses than the md1 with its keys"
    why = "" if rc == 0 else next(
        (l for l in err.splitlines() if l.startswith("md: ") and "warning" not in l), err.strip())
    ROWS.append({"name": name, "keyed": bool(judged), "md1": md, "mk1": mk, "seats": rc == 0,
                 "md_exit": rc, "md_says": why[:200]})


# Lines of `md address` that are not about the cards: the network md was told, and
# what its stdout holds.
NOT_OF_CARDS = ("note: network ", "note: stdout is ")


def md_notes(md, cards, net):
    """(exit code, what md says about the cards) for md1 strings and key cards."""
    a = [MD, "address", *md, "--network", net]
    for c in cards:
        a += ["--from-mk1", *c]
    rc, _, err = run(a)
    said = [l for l in err.splitlines() if l and not l.startswith(NOT_OF_CARDS)]
    return rc, said


def set_id(card):
    """The chunk-set id on the card, as md writes it: the four letters after `mk1pp`."""
    n = 0
    for letter in card[0][5:9]:
        n = n << 5 | "qpzry9x8gf2tvdw0s3jn54khce6mua7l".index(letter)
    return f"{n:05x}"


_named = {}


def ties(card):
    """The wallets that a card names."""
    if tuple(card) not in _named:
        _named[tuple(card)] = json.loads(must([MK, "decode", *card, "--json"]))["wallet_ties"]
    return _named[tuple(card)]


def with_ties(said, tie, cards):
    """`said`, md's lines for an md1 with all its keys, and rule V7: the md1's keys
    decide, and each card that does not name its wallet `tie` gets a line, after the one
    on a path that the md1 does not have."""
    lines = []
    for named in (False, True):
        for card in sorted(cards, key=set_id):
            its = ties(card)
            if tie in its or bool(its) != named:
                continue
            lines.append(
                f"warning: key card {set_id(card)} names another wallet ({', '.join(its)}), not "
                f"the one that these keys make. That is right only if its key is also used in "
                f"wallet {tie}. Compare the first two addresses with ones you know before you trust it."
                if named else
                f"note: key card {set_id(card)} names no wallet; its key is one of this wallet's")
    at = sum(l.startswith("warning: the origin path of ") for l in said)
    return said[:at] + lines + said[at:]


def multi(k, n, fn="sortedmulti", use="/<0;1>/*"):
    return f"wsh({fn}({k}," + ",".join(f"@{i}{use}" for i in range(n)) + "))"


def own_paths(k, paths, fn="sortedmulti"):
    return f"wsh({fn}({k}," + ",".join(
        f"@{i}/{p}/<0;1>/*" for i, p in enumerate(paths)) + "))"


W = "wpkh(@0/{}/<0;1>/*)"
for net, c, other in (("mainnet", 0, 1), ("signet", 1, 0)):
    p = f"84'/{c}'/0'"
    f, x = key("A", p, net)
    t = md1(W.format(p), net, [(0, f)])
    nofp = md1(W.format(p), net)
    row(f"{net}-single", t, [mk1("A", p, (), net)], net)
    row(f"{net}-single-no-fingerprint", nofp, [mk1("A", p, (), net)], net)
    row(f"{net}-single-bare-card", nofp, [mk1("A", p, (), net, fp=False)], net)
    row(f"{net}-single-bare-card-fingerprint-wanted", t, [mk1("A", p, (), net, fp=False)], net)
    row(f"{net}-single-other-signer", t, [mk1("B", p, (), net)], net)
    row(f"{net}-single-other-signer-no-fingerprint", nofp, [mk1("B", p, (), net)], net)
    # The two findings.
    five = md1(W.format(f"84'/{c}'/5'"), net, [(0, f)])
    row(f"{net}-single-path-differs", five, [mk1("A", p, (), net)], net)
    coin = md1(W.format(f"84'/{other}'/0'"), net)
    row(f"{net}-single-coin-type-differs-no-fingerprint", coin, [mk1("A", p, (), net)], net)
    coin = md1(W.format(f"84'/{other}'/0'"), net, [(0, f)])
    row(f"{net}-single-coin-type-differs", coin, [mk1("A", p, (), net)], net)
    row(f"{net}-single-purpose-differs", t, [mk1("A", f"49'/{c}'/0'", (), net)], net)
    # The standard path left out.
    std = md1("wpkh(@0/<0;1>/*)", net)
    row(f"{net}-single-standard-path", std, [mk1("A", p, (), net)], net)
    row(f"{net}-single-standard-path-other-account", std,
        [mk1("A", f"84'/{c}'/1'", (), net)], net)
    tr = md1(f"tr(@0/86'/{c}'/0'/<0;1>/*)", net, [(0, f)])
    row(f"{net}-taproot", tr, [mk1("A", f"86'/{c}'/0'", (), net)], net)
    # Too many, too few.
    row(f"{net}-single-two-cards", t,
        [mk1("A", p, (), net), mk1("A", f"84'/{c}'/1'", (), net)], net)

    for k, n in ((2, 3), (3, 5)):
        who = "ABCDE"[:n]
        q = f"48'/{c}'/0'/2'"
        fps = [(i, key(w, q, net)[0]) for i, w in enumerate(who)]
        for form, tmpl, paths in (
            ("shared", own_paths(k, [q] * n), [q] * n),
            ("own", None, [f"48'/{c}'/{i}'/2'" for i in range(n)]),
        ):
            tmpl = tmpl or own_paths(k, paths)
            for named in (True, False):
                m = md1(tmpl, net, fps if named else [])
                tag = f"{net}-{k}of{n}-{form}-path" + ("" if named else "-no-fingerprint")
                good = [mk1(w, paths[i], (), net) for i, w in enumerate(who)]
                row(tag, m, good, net)
                row(tag + "-reversed", m, good[::-1], net)
                bare = [mk1(w, paths[i], (), net, fp=False) for i, w in enumerate(who)]
                row(tag + "-bare-cards", m, bare, net)
                row(tag + "-one-missing", m, good[:-1], net)
                wrong = mk1(who[1], f"48'/{c}'/7'/2'", (), net)
                row(tag + "-one-path-differs", m, [good[0], wrong] + good[2:], net)
                row(tag + "-two-paths-differ", m,
                    [mk1(w, f"48'/{c}'/7'/2'", (), net) for w in who[:2]] + good[2:], net)
            u = md1(own_paths(k, paths, "multi"), net, fps)
            row(f"{net}-{k}of{n}-{form}-path-multi", u,
                [mk1(w, paths[i], (), net) for i, w in enumerate(who)], net)
            u = md1(own_paths(k, paths, "multi"), net)
            row(f"{net}-{k}of{n}-{form}-path-multi-no-fingerprint", u,
                [mk1(w, paths[i], (), net) for i, w in enumerate(who)], net)

    # Two seats of one signer.
    q = [f"48'/{c}'/{i}'/2'" for i in range(3)]
    fa, fb = key("A", q[0], net)[0], key("B", q[0], net)[0]
    m = md1(own_paths(2, [q[0], q[1], q[0]]), net, [(0, fa), (1, fa), (2, fb)])
    a0, a1, b0 = (mk1("A", q[0], (), net), mk1("A", q[1], (), net), mk1("B", q[0], (), net))
    row(f"{net}-two-seats", m, [a0, a1, b0], net)
    row(f"{net}-two-seats-one-path-differs", m, [a0, mk1("A", q[2], (), net), b0], net)
    row(f"{net}-two-seats-one-card", m, [a0, b0], net)
    m = md1(own_paths(2, [q[0], q[1], q[0]]), net)
    row(f"{net}-two-seats-no-fingerprint", m,
        [mk1("A", q[0], (), net), mk1("A", q[1], (), net), mk1("B", q[0], (), net)], net)
    m = md1(own_paths(2, [q[0], q[0], q[1]]), net, [(0, fa), (1, fa), (2, fb)])
    row(f"{net}-two-seats-same-origin", m,
        [mk1("A", q[0], (), net), mk1("B", q[1], (), net)], net)

    # Cards that cannot stand together.
    m = md1(own_paths(1, [q[0], q[0]]), net)
    row(f"{net}-same-key-twice", m,
        [mk1("A", q[0], (), net), mk1("A", q[0], (), net, fp=False)], net)
    row(f"{net}-same-origin-two-keys", m,
        [mk1("A", q[0], (), net), mk1("B", q[0], (), net, fingerprint=fa)], net)
    zero = "00000000"
    m = md1(W.format(p), net, [(0, zero)])
    row(f"{net}-zero-fingerprint", m, [mk1("A", p, (), net, fingerprint=zero)], net)
    row(f"{net}-zero-fingerprint-named-card", m, [mk1("A", p, (), net)], net)

    # Keyed md1 cards: md judges the key-less card of the same policy, and the wallet
    # it seats must be the keyed one.
    tmpl = own_paths(2, [f"48'/{c}'/0'/2'"] * 3)
    who, path = "ABC", f"48'/{c}'/0'/2'"
    ks = [(i, *key(w, path, net)) for i, w in enumerate(who)]
    bare = md1(tmpl, net, [(i, f) for i, f, _ in ks])
    full = md1(tmpl, net, [(i, f) for i, f, _ in ks], [(i, x) for i, _, x in ks])
    good = [mk1(w, path, (), net) for w in who]
    row(f"{net}-keyed", full, good, net, bare)
    # `mnemonic bundle --privacy-preserving`: the md1 names fingerprints, the cards
    # do not. md seats them into the policy without fingerprints: the same wallet.
    anon = md1(tmpl, net)
    row(f"{net}-keyed-bare-cards", full, [mk1(w, path, (), net, fp=False) for w in who],
        net, anon)
    row(f"{net}-keyed-bare-cards-path-differs", full,
        [mk1("A", f"48'/{c}'/1'/2'", (), net, fp=False)], net, anon)
    row(f"{net}-keyed-path-differs", full,
        good[:2] + [mk1("C", f"48'/{c}'/1'/2'", (), net)], net, bare)
    row(f"{net}-keyed-other-key", full,
        good[:2] + [mk1("D", path, (), net, fingerprint=ks[2][1])], net, bare)

# md's own fixtures that hold both kinds of card.
FIX = pathlib.Path(os.environ["MD_REPO"]) / "crates/md-cli/tests/fixtures"
for f in [FIX / "pathological/backup-strings.txt", *sorted((FIX / "seating").glob("v-*.txt"))]:
    lines = [l.strip() for l in f.read_text().splitlines()]
    m, k = ([l for l in lines if l.startswith(h)] for h in ("md1", "mk1"))
    if m and k and not f.name.startswith(("v-ap", "v-collide")):
        row("md-" + f.stem, m, [k])

OUT.write_text(json.dumps(
    {"made_by": "scripts/bundle-seating-table.py", "md": must([MD, "--version"]).strip(),
     "mk": must([MK, "--version"]).strip(), "rows": ROWS}, indent=1) + "\n")
if must([MD, "--version"]).strip() != WANT_MD:
    sys.exit(f"the verdicts must come from {WANT_MD}")
for r in ROWS:
    print("seats  " if r["seats"] else "refuses", r["name"], "|", r["md_says"][:110])
print(len(ROWS), "rows,", sum(r["seats"] for r in ROWS), "seat")
