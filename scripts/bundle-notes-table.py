#!/usr/bin/env python3
"""Make crates/me-cli/tests/vectors/bundle_notes.json: sets of an md1 card and
its mk1 cards that md seats, with every note and warning about the cards that md
prints. `tests/bundle_notes.rs` wants the same lines, once each, from `me bundle`
and `me sysw pack --expect descriptor,cosigner`.

    MD=<md 0.28.0> MK=<mk 0.24.0> scripts/bundle-notes-table.py [OUT]

It takes the signers and helpers of `bundle-seating-table.py`. An md1 with its
keys is judged without the mk1 cards, because md takes none with it; the lines for
cards that do not name its wallet are added here by the spec's rule V7. Published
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


def add(name, net, md, cards, keyed=False):
    rc, said = md_notes(md, [] if keyed else cards, net)
    if rc:
        sys.exit(f"{name}: md exit {rc}\n{said}")
    if keyed:
        said = with_ties(said, tie_of(md) if cards else None, cards)
    ROWS.append({"name": name, "md1": md, "mk1": [s for c in cards for s in c],
                 "md_says": said})


W = "wpkh(@0/{}/<0;1>/*)"
for net, c in (("mainnet", 0), ("signet", 1)):
    p, q = f"84'/{c}'/0'", f"48'/{c}'/0'/2'"
    fa = key("A", p, net)[0]
    for label, fps in (("fingerprint", [(0, fa)]), ("nameless", [])):
        t = md1(W.format(p), net, fps)
        tie = tie_of(md1(W.format(p), net, fps, [(0, key("A", p, net)[1])]))
        add(f"{net}-{label}-right-tie", net, t, [mk1("A", p, [tie], net)])
        add(f"{net}-{label}-untied", net, t, [mk1("A", p, (), net)])
        add(f"{net}-{label}-one-right-tie-of-two", net, t, [mk1("A", p, [tie, MADE_UP], net)])
    # The path that the md1 leaves out.
    bare = md1("wpkh(@0/<0;1>/*)", net)
    add(f"{net}-path-left-out-right-tie", net, bare, [mk1("A", p, [tie], net)])
    add(f"{net}-path-left-out-untied", net, bare, [mk1("A", p, (), net)])
    # A multisig with one card that names the wallet, one that names another, one untied.
    for fn in ("sortedmulti", "multi"):
        fps = [(i, key(w, q, net)[0]) for i, w in enumerate("ABC")]
        t = md1(own_paths(2, [q, q, q], fn), net, fps)
        full = md1(own_paths(2, [q, q, q], fn), net, fps,
                   [(i, key(w, q, net)[1]) for i, w in enumerate("ABC")])
        tie = tie_of(full)
        cards = [mk1("A", q, [tie], net), mk1("B", q, [MADE_UP], net), mk1("C", q, (), net)]
        add(f"{net}-{fn}-mixed-ties", net, t, cards)
        add(f"{net}-{fn}-mixed-ties-with-keys", net, full, cards, True)
        add(f"{net}-{fn}-none-tied", net, t, [mk1(w, q, (), net) for w in "ABC"])
        add(f"{net}-{fn}-all-tied", net, t, [mk1(w, q, [tie], net) for w in "ABC"])
    # Keys that no card can order: one wallet for `sortedmulti`; for `multi` the tie
    # tells which.
    two = [key(w, q, net) for w in "AB"]
    for fn in ("sortedmulti", "multi"):
        t = md1(multi(2, 2, fn), net, path=q)
        for order in ((0, 1), (1, 0)):
            keyed = md1(multi(2, 2, fn), net, [(i, two[j][0]) for i, j in enumerate(order)],
                        [(i, two[j][1]) for i, j in enumerate(order)], path=q)
            add(f"{net}-nameless-pair-{fn}-{order[0]}{order[1]}", net,
                t, [mk1("A", q, [tie_of(keyed)], net), mk1("B", q, (), net)])
    # Two slots without a path: the standard one is named for both.
    s = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))"
    t = md1(s, net)
    add(f"{net}-two-paths-left-out", net, t, [mk1(w, q, (), net) for w in "AB"])
    # An md1 with its keys.
    add(f"{net}-md1-with-keys", net, keyed,
        [mk1(w, q, [tie_of(keyed)], net) for w in "AB"], True)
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
        keyed = md1(s, net, fps, [(i, key(w, q, net)[1]) for i, w in enumerate(who)],
                    more=["--experimental"])
        cards = [mk1(w, q, [tie_of(keyed)], net) for w in who]
        add(f"{net}-no-key-{label}", net, t, cards)
        add(f"{net}-no-key-{label}-with-keys", net, keyed, cards, True)

# An md1 with its key and no path for it: md made such cards once and refuses to now.
add("mainnet-md1-with-a-key-without-a-path", "mainnet", [
    "md1p4ekxqsqyqpqqxqqks883w6pg652qqqqqqqjjn5z4jrwwujkrfcnsc75272n5ghtrt",
    "md1p4ekxqsxf2zcgefcpupmel75q5435j7seugaj5jr7qyur6vt76ess3hzcuglxrd2vh",
    "md1p4ekxqsfh2nd3mrsvhjph4dmspsrgteuvkdcdzmg60tuaqn2dsscchxyawn8p32",
], [], True)

if must([MD, "--version"]).strip() != WANT_MD:
    sys.exit(f"want {WANT_MD}")
OUT.write_text(json.dumps({"made_by": "scripts/bundle-notes-table.py",
                           "md": WANT_MD, "rows": ROWS}, indent=1) + "\n")
print(len(ROWS), "rows,", sum("warning:" in "".join(r["md_says"]) for r in ROWS), "with a warning")
