#!/usr/bin/env python3
"""Make crates/me-cli/tests/vectors/bundle_stub_warning.json: sets of md1 and
mk1 cards with the key cards that md warns about because their stub matches
neither the policy nor the composed wallet. `tests/bundle_stub_warning.rs` wants
`me bundle` and `me sysw pack --expect` to name the same cards.

    MD=<md 0.27.0> MD_REPO=<descriptor-mnemonic at that version> \\
        scripts/bundle-stub-warning-table.py [OUT]

It takes the signers and helpers of `bundle-seating-table.py`. md judges one
md1 at a time, so a row with two md1 cards is judged once for each, with the
cards of that wallet. Published test words only. Not covered: sets that md
refuses in part, and chunk-set ids that collide.
"""
import json, os, pathlib, re, sys

HERE = pathlib.Path(__file__).resolve().parent
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
exec((HERE / "bundle-seating-table.py").read_text().split('W = "wpkh(')[0])
# After the exec: the other script names its own output.
OUT = pathlib.Path(ARGS[0]) if ARGS else (
    HERE.parent / "crates/me-cli/tests/vectors/bundle_stub_warning.json")

WARNING = re.compile(r"warning: card ([0-9a-f]{5})'s stub matches neither")
MADE_UP = "deadbeef"


def stubbed(who, path, stubs, net, fp=True):
    """A key card with the stubs `stubs`, given in hex."""
    f, x = key(who, path, net)
    a = [MK, "encode", "--xpub", x, "--origin-path", path, "--group-size", "0"]
    for s in stubs:
        a += ["--policy-id-stub", s]
    a += ["--origin-fingerprint", f] if fp else ["--privacy-preserving"]
    return [l for l in must(a).split() if l.startswith("mk1")]


def add(name, net, wallets, extra=()):
    """`wallets`: (md1 strings, its key cards), one pair for each md1 card."""
    warns = []
    for md, cards in wallets:
        rc, _, err = run([MD, "address", *md, "--network", net, "--from-mk1",
                          *[s for c in cards for s in c]])
        if rc:
            sys.exit(f"{name}: md exit {rc}\n{err}")
        warns += WARNING.findall(err)
    cards = []
    for c in [c for _, cs in wallets for c in cs]:
        if c not in cards:
            cards.append(c)
    ROWS.append({"name": name,
                 "md1": [s for md, _ in wallets for s in md],
                 "mk1": [s for c in cards for s in c],
                 "md_warns": sorted({f"0x{w}" for w in warns})})


W = "wpkh(@0/{}/<0;1>/*)"
for net, c in (("mainnet", 0), ("signet", 1)):
    p, q = f"84'/{c}'/0'", f"48'/{c}'/0'/2'"
    fa = key("A", p, net)[0]
    for label, fps in (("fingerprint", [(0, fa)]), ("nameless", [])):
        t = md1(W.format(p), net, fps)
        add(f"{net}-{label}-right-stub", net, [(t, [mk1("A", p, t, net)])])
        add(f"{net}-{label}-made-up-stub", net,
            [(t, [stubbed("A", p, [MADE_UP], net)])])
        add(f"{net}-{label}-one-good-stub-of-two", net,
            [(t, [mk1("A", p, t + md1(f"wsh(pk(@0/{q}/<0;1>/*))", net), net)])])
        other = md1(f"wsh(pk(@0/{p}/<0;1>/*))", net)
        add(f"{net}-{label}-other-wallet-stub", net,
            [(t, [mk1("A", p, other, net)])])
    # The stub of the wallet with its keys: md finds it only with the same paths.
    t = md1(W.format(p), net, [(0, fa)])
    keyed = md1(W.format(p), net, [(0, fa)], [(0, key("A", p, net)[1])])
    add(f"{net}-wallet-id-stub", net, [(t, [mk1("A", p, keyed, net)])])
    bare = md1("wpkh(@0/<0;1>/*)", net)
    add(f"{net}-path-left-out-wallet-id-stub", net,
        [(bare, [mk1("A", p, keyed, net)])])
    add(f"{net}-path-left-out-made-up-stub", net,
        [(bare, [stubbed("A", p, [MADE_UP], net)])])
    # A multisig with one good, one made-up and one foreign stub.
    for fn in ("sortedmulti", "multi"):
        fps = [(i, key(w, q, net)[0]) for i, w in enumerate("ABC")]
        t = md1(own_paths(2, [q, q, q], fn), net, fps)
        other = md1(f"wsh(pk(@0/{q}/<0;1>/*))", net)
        add(f"{net}-{fn}-mixed-stubs", net,
            [(t, [mk1("A", q, t, net), stubbed("B", q, [MADE_UP], net),
                  mk1("C", q, other, net)])])
        add(f"{net}-{fn}-all-made-up", net,
            [(t, [stubbed(w, q, [MADE_UP], net) for w in "ABC"])])
    # Keys that no card can order: the composed id is the one md picks.
    t = md1(multi(2, 2), net, path=q)
    two = [key(w, q, net) for w in "AB"]
    for order in ((0, 1), (1, 0)):
        keyed = md1(multi(2, 2), net, [(i, two[j][0]) for i, j in enumerate(order)],
                    [(i, two[j][1]) for i, j in enumerate(order)], path=q)
        add(f"{net}-nameless-pair-wallet-id-{order[0]}{order[1]}", net,
            [(t, [mk1("A", q, keyed, net), stubbed("B", q, [MADE_UP], net)])])
    # Two md1 cards.
    one = md1(W.format(p), net, [(0, fa)])
    two = md1(f"wsh(pk(@0/{q}/<0;1>/*))", net, [(0, key("B", q, net)[0])])
    add(f"{net}-two-md1-right-stubs", net,
        [(one, [mk1("A", p, one, net)]), (two, [mk1("B", q, two, net)])])
    add(f"{net}-two-md1-one-card-names-neither", net,
        [(one, [mk1("A", p, one, net)]), (two, [stubbed("B", q, [MADE_UP], net)])])
    add(f"{net}-two-md1-both-cards-name-neither", net,
        [(one, [stubbed("A", p, [MADE_UP], net)]),
         (two, [stubbed("B", q, [MADE_UP], net)])])

if must([MD, "--version"]).strip() != WANT_MD:
    sys.exit(f"want {WANT_MD}")
OUT.write_text(json.dumps({"made_by": "scripts/bundle-stub-warning-table.py",
                           "md": WANT_MD, "rows": ROWS}, indent=1) + "\n")
print(len(ROWS), "rows,", sum(bool(r["md_warns"]) for r in ROWS), "with a warning")
