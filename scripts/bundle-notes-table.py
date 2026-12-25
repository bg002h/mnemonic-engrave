#!/usr/bin/env python3
"""Make crates/me-cli/tests/vectors/bundle_notes.json: sets of an md1 card and
its mk1 cards that md seats, with every note and warning about the cards that md
prints. `tests/bundle_notes.rs` wants the same lines, once each, from `me bundle`
and `me sysw pack --expect descriptor,cosigner`.

    MD=<md 0.27.0> MD_REPO=<descriptor-mnemonic at that version> \\
        scripts/bundle-notes-table.py [OUT]

It takes the signers and helpers of `bundle-seating-table.py`. An md1 with its
keys is judged without the mk1 cards, because md takes none with it. Published
test words only. Not covered: chunk-set ids that collide.
"""
import json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
exec((HERE / "bundle-seating-table.py").read_text().split('W = "wpkh(')[0])
# After the exec: the other script names its own output.
OUT = pathlib.Path(ARGS[0]) if ARGS else (
    HERE.parent / "crates/me-cli/tests/vectors/bundle_notes.json")

MADE_UP = "deadbeef"


def stubbed(who, path, stubs, net, fp=True):
    """A key card with the stubs `stubs`, given in hex."""
    f, x = key(who, path, net)
    a = [MK, "encode", "--xpub", x, "--origin-path", path, "--group-size", "0"]
    for s in stubs:
        a += ["--policy-id-stub", s]
    a += ["--origin-fingerprint", f] if fp else ["--privacy-preserving"]
    return [l for l in must(a).split() if l.startswith("mk1")]


def add(name, net, md, cards, keyed=False):
    rc, said = md_notes(md, [] if keyed else cards, net)
    if rc:
        sys.exit(f"{name}: md exit {rc}\n{said}")
    ROWS.append({"name": name, "md1": md, "mk1": [s for c in cards for s in c],
                 "md_says": said})


W = "wpkh(@0/{}/<0;1>/*)"
for net, c in (("mainnet", 0), ("signet", 1)):
    p, q = f"84'/{c}'/0'", f"48'/{c}'/0'/2'"
    fa = key("A", p, net)[0]
    for label, fps in (("fingerprint", [(0, fa)]), ("nameless", [])):
        t = md1(W.format(p), net, fps)
        add(f"{net}-{label}-right-stub", net, t, [mk1("A", p, t, net)])
        add(f"{net}-{label}-made-up-stub", net,
            t, [stubbed("A", p, [MADE_UP], net)])
        add(f"{net}-{label}-one-good-stub-of-two", net,
            t, [mk1("A", p, t + md1(f"wsh(pk(@0/{q}/<0;1>/*))", net), net)])
        other = md1(f"wsh(pk(@0/{p}/<0;1>/*))", net)
        add(f"{net}-{label}-other-wallet-stub", net,
            t, [mk1("A", p, other, net)])
    # The stub of the wallet with its keys: md finds it only with the same paths.
    t = md1(W.format(p), net, [(0, fa)])
    keyed = md1(W.format(p), net, [(0, fa)], [(0, key("A", p, net)[1])])
    add(f"{net}-wallet-id-stub", net, t, [mk1("A", p, keyed, net)])
    bare = md1("wpkh(@0/<0;1>/*)", net)
    add(f"{net}-path-left-out-wallet-id-stub", net,
        bare, [mk1("A", p, keyed, net)])
    add(f"{net}-path-left-out-made-up-stub", net,
        bare, [stubbed("A", p, [MADE_UP], net)])
    # A multisig with one good, one made-up and one foreign stub.
    for fn in ("sortedmulti", "multi"):
        fps = [(i, key(w, q, net)[0]) for i, w in enumerate("ABC")]
        t = md1(own_paths(2, [q, q, q], fn), net, fps)
        other = md1(f"wsh(pk(@0/{q}/<0;1>/*))", net)
        add(f"{net}-{fn}-mixed-stubs", net,
            t, [mk1("A", q, t, net), stubbed("B", q, [MADE_UP], net),
                  mk1("C", q, other, net)])
        add(f"{net}-{fn}-all-made-up", net,
            t, [stubbed(w, q, [MADE_UP], net) for w in "ABC"])
    # Keys that no card can order: the composed id is the one md picks.
    t = md1(multi(2, 2), net, path=q)
    two = [key(w, q, net) for w in "AB"]
    for order in ((0, 1), (1, 0)):
        keyed = md1(multi(2, 2), net, [(i, two[j][0]) for i, j in enumerate(order)],
                    [(i, two[j][1]) for i, j in enumerate(order)], path=q)
        add(f"{net}-nameless-pair-wallet-id-{order[0]}{order[1]}", net,
            t, [mk1("A", q, keyed, net), stubbed("B", q, [MADE_UP], net)])
    # Two slots without a path: the standard one is named for both.
    s = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))"
    t = md1(s, net)
    add(f"{net}-two-paths-left-out", net, t, [mk1(w, q, t, net) for w in "AB"])
    # An md1 with its keys.
    add(f"{net}-md1-with-keys", net, keyed, [mk1(w, q, keyed, net) for w in "AB"], True)
    # A spend path that needs no key: what opens it is named.
    a, b = f"@0/{q}/<0;1>/*", f"@1/{q}/<0;1>/*"
    h = "ab" * 32
    for label, s in (
            ("nothing", f"wsh(or_i(pk({a}),1))"),
            ("older", f"wsh(or_i(pk({a}),older(144)))"),
            ("older-time", f"wsh(or_i(pk({a}),older(4194448)))"),
            ("after-height", f"wsh(or_i(multi(2,{a},{b}),after(1000000)))"),
            ("after-time", f"wsh(or_i(pk({a}),after(1900000000)))"),
            ("hash", f"wsh(or_i(pk({a}),sha256({h})))"),
            ("hash-and-lock", f"wsh(or_i(pk({a}),and_v(v:sha256({h}),older(1008))))"),
            ("two-locks", f"tr({a},{{older(144),after(1000000)}})"),
            ("taproot", f"tr({a},{{pk({b}),older(144)}})")):
        who = "AB" if "@1" in s else "A"
        fps = [(i, key(w, q, net)[0]) for i, w in enumerate(who)]
        t = md1(s, net, fps, more=["--experimental"])
        cards = [mk1(w, q, t, net) for w in who]
        add(f"{net}-no-key-{label}", net, t, cards)
        keyed = md1(s, net, fps, [(i, key(w, q, net)[1]) for i, w in enumerate(who)],
                    more=["--experimental"])
        add(f"{net}-no-key-{label}-with-keys", net, keyed, cards, True)

# An md1 with its key and no path for it: md made such cards once and refuses to now.
add("mainnet-md1-with-a-key-without-a-path", "mainnet", [
    "md1pjk50sgqyqpqqxqqks883w6pg25zz22ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5rfrttp0fch4hy",
    "md1pjk50sgyeugaj5jr7qyur6vt76esnw4xmrk8qe0yr02mhqrqxshncevms69k357he6px5mlngh0snkz2t7p",
], [], True)

if must([MD, "--version"]).strip() != WANT_MD:
    sys.exit(f"want {WANT_MD}")
OUT.write_text(json.dumps({"made_by": "scripts/bundle-notes-table.py",
                           "md": WANT_MD, "rows": ROWS}, indent=1) + "\n")
print(len(ROWS), "rows,", sum("warning:" in "".join(r["md_says"]) for r in ROWS), "with a warning")
