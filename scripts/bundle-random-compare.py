#!/usr/bin/env python3
"""Compare `me bundle` and `me sysw pack --expect descriptor,cosigner` with md on
random sets of an md1 card and mk1 cards: the verdict, the cards warned about and
every note. Then sets of several md1 cards, which must always be refused.

    ME=<me> MD=<md 0.27.0> scripts/bundle-random-compare.py [--sets N]
        [--several N] [--seed S] [--jobs J] [--save FILE]
    MD=<md 0.27.0> scripts/bundle-random-compare.py --table [OUT]

Exit 1 at a difference; `--save` keeps the first ones with their cards. `--table`
runs no `me`: it writes a small table with md's answers,
crates/me-cli/tests/vectors/bundle_random.json, for `tests/bundle_notes.rs`.

The sets: 1 to 15 keys; multi, sortedmulti, single-key and timelock forms; no, some
or all keys and fingerprints on the md1; its path left out; both networks; several
keys at one path; spend paths that need no key; cards whole, missing, swapped, doubled, too many, of another wallet
of the same shape and of another shape; stubs of the shape, of the wallet, of another
wallet and made up.

What the answer must be:
- md seats the set: a backup, with md's lines.
- md does not, and no card is left over: incomplete if md seats the set once the
  empty slots have cards of signers made up for that; else refused.
- Else refused.
- An md1 with keys: md takes no mk1 card with it, so this script says whether each
  card is that of a slot. With all keys the lines are those of `md address MD1`.

Explained differences: the cards of crates/me-cli/tests/vectors/bundle_own_words.json.
md refuses to mint them but reads them, and there `me` says on purpose what md does
not. Each run checks both sides and lists them; a changed line of either is a
difference.

It takes the helpers of `bundle-seating-table.py` (md, mk and mnemonic). The keys are
of published test words and of entropies of one repeated byte. Not covered: chunk-set
ids that collide, and coin types that do not fit the key.
"""
import argparse, collections, itertools, json, os, pathlib, random, sys
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
ARGV, sys.argv = sys.argv[1:], sys.argv[:1]
exec((HERE / "bundle-seating-table.py").read_text().split('W = "wpkh(')[0])

ME = os.environ.get("ME", "me")
CLAIM = ["sysw", "pack", "--no-now", "--out", "/dev/null", "--expect", "descriptor,cosigner"]
PLAIN = CLAIM[:5]
STAMP = "warning: this key card's stamped chunk-set id "
SIGNERS = list("ABCDEFGHIJ")
STAND_INS = [f"stand-in {i}" for i in range(15)]


def words(entropy):
    out = json.loads(must([MN, "convert", "--from", "entropy=-", "--to", "phrase", "--json"],
                          entropy))
    return next(x["value"] for x in out["to"] if x["node"] == "phrase")


for i, who in enumerate(SIGNERS[5:]):
    WORDS[who] = words(f"{i + 3:02x}" * 16)
for i, who in enumerate(STAND_INS):
    WORDS[who] = words(f"{i + 64:02x}" * 16)


# ---- sets ----

def shape(rng, n):
    """(template with {0}, {1}, ... for the keys, the path md fills in or None)."""
    lock = rng.choice(["older(144)", "older(1008)", "after(1000000)", "after(1900000000)"])
    if rng.random() < .06:
        # md mints it with --experimental only.
        lock = rng.choice([lock, f"and_v(v:sha256({'5a' * 32}),{lock})", f"sha256({'5a' * 32})"])
        every = ",".join("{%d}" % i for i in range(n))
        return f"wsh(or_i(multi({rng.randint(1, n)},{every}),{lock}))", None
    if n == 1:
        return rng.choice([
            ("wpkh({0})", "84'/{c}'/0'"), ("pkh({0})", "44'/{c}'/0'"),
            ("sh(wpkh({0}))", "49'/{c}'/0'"), ("tr({0})", "86'/{c}'/0'"),
            ("wsh(pk({0}))", None), (f"wsh(and_v(v:pk({{0}}),{lock}))", None)])
    fn = rng.choice(["multi", "sortedmulti"])
    some = lambda a, b, f=fn: "{}({},{})".format(
        f, rng.randint(1, b - a), ",".join("{%d}" % i for i in range(a, b)))
    pick = rng.random()
    if pick < .5:
        return f"wsh({some(0, n)})", "48'/{c}'/0'/2'"
    if pick < .6:
        return f"sh(wsh({some(0, n)}))", "48'/{c}'/0'/1'"
    if pick < .7:
        return f"tr({{0}},{some(1, n, fn + '_a')})", None
    if pick < .8:
        return f"wsh(or_d({some(0, n - 1, 'multi')},and_v(v:pkh({{{n - 1}}}),{lock})))", None
    if pick < .9 or n < 4:
        return f"wsh(and_v(v:{some(0, n, 'multi')},{lock}))", None
    m = rng.randint(1, n - 1)
    return f"wsh(or_i(and_v(v:{some(0, m, 'multi')},{lock}),{some(m, n, 'multi')}))", None


def policy(rng, net, n):
    c = 1 if net == "signet" else 0
    form, standard = shape(rng, n)
    left_out = standard is not None and rng.random() < .25 and n <= len(SIGNERS)
    accounts = rng.choice([1, 2, 3, 6])
    while accounts * len(SIGNERS) < n:
        accounts += 1
    pool = [(w, f"48'/{c}'/{a}'/2'") for a in range(accounts) for w in SIGNERS]
    if left_out:
        pool = [(w, standard.format(c=c)) for w in SIGNERS]
    slots = rng.sample(pool, n)
    known = rng.choice(["all", "all", "some", "none"])
    fps = [i for i in range(n) if known == "all" or (known == "some" and rng.random() < .6)]
    if n > 1 and 0 in fps and rng.random() < .02:
        slots[-1], fps = slots[0], sorted({*fps, n - 1})
    has = rng.choice(["none"] * 6 + ["all", "some"])
    keys = {"none": [], "all": list(range(n))}.get(has) \
        or (rng.sample(range(n), rng.randint(1, n - 1)) if has == "some" and n > 1 else [])
    if left_out and keys and len(keys) < n:
        keys = []
    use = "" if left_out else "/{}"
    text = form.format(*[f"@{i}{use.format(p)}/<0;1>/*" for i, (_, p) in enumerate(slots)])
    # The share of cards without a fingerprint, and with a chunk-set id of its own.
    return dict(net=net, text=text, slots=slots, fps=fps, keys=sorted(keys),
                bare=rng.choice([0] * 5 + [.3]), stamped=rng.choice([0] * 5 + [.3]))


def no_key(pol):
    return pol["text"].startswith("wsh(or_i(multi(")


def cards_of(pol, slots=None, fps=None, keys=None):
    """The md1 strings of a policy, with changes."""
    slots = slots or pol["slots"]
    fps, keys = pol["fps"] if fps is None else fps, pol["keys"] if keys is None else keys
    return md1(pol["text"], pol["net"], [(i, key(*slots[i], pol["net"])[0]) for i in fps],
               [(i, key(*slots[i], pol["net"])[1]) for i in keys],
               more=["--experimental"] if no_key(pol) else [])


def key_card(rng, pol, slot, others=None, fingerprint=None):
    """An mk1 card of the key at `slot` = (signer, path)."""
    net, every = pol["net"], range(len(pol["slots"]))
    fp, xpub = key(*slot, net)
    a = [MK, "encode", "--xpub", xpub, "--origin-path", slot[1], "--group-size", "0"]
    stub = rng.choice(["shape"] * 6 + ["wallet", "wallet", "other", "made up", "both"])
    if stub in ("shape", "both"):
        a += [x for s in cards_of(pol, keys=[]) for x in ("--from-md1", s)]
    if stub in ("wallet", "both"):
        a += [x for s in cards_of(pol, others, every, every) for x in ("--from-md1", s)]
    if stub == "other":
        a += [x for s in md1(f"wsh(pk(@0/{slot[1]}/<0;1>/*))", net) for x in ("--from-md1", s)]
    if stub == "made up":
        a += ["--policy-id-stub", f"{rng.getrandbits(32):08x}"]
    if rng.random() < pol.get("stamped", 0):
        a += ["--chunk-set-id", f"{rng.getrandbits(20):05x}"]
    a += ["--privacy-preserving"] if rng.random() < pol.get("bare", 0) else ["--origin-fingerprint",
                                                              fingerprint or fp]
    return [l for l in must(a).split() if l.startswith("mk1")]


def draw(rng):
    """One md1 card with mk1 cards, or None where md refuses the policy."""
    net = rng.choice(["mainnet", "signet"])
    n = rng.choice([1, 1, 1, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
    pol = policy(rng, net, n)
    slots, c = pol["slots"], 1 if net == "signet" else 0
    try:
        md = cards_of(pol)
        other = [(rng.choice([s for s in SIGNERS if s != w]), p) for w, p in slots]
        cards = [(s, key_card(rng, pol, s)) for s in slots]
        rng.shuffle(cards)
        act = rng.choice(["whole"] * 5 + ["missing"] * 4 + [
            "none", "wrong path", "wrong path", "wrong fingerprint", "wrong signer",
            "wrong signer", "same card twice", "two cards of a key", "too many",
            "other wallet, same shape", "other wallet, same shape", "one of the same shape",
            "one of the same shape", "one of another shape", "other network"])
        at = lambda a: f"48'/{c}'/{a}'/2'"
        new = lambda: (rng.choice(SIGNERS), at(rng.randint(0, 7)))
        if act == "missing":
            cards = cards[rng.randint(1, n):]
        elif act == "none":
            cards = []
        elif act == "wrong path":
            (who, _), _ = cards.pop()
            cards.append((None, key_card(rng, pol, (who, at(rng.randint(0, 7))))))
        elif act == "wrong fingerprint":
            slot, _ = cards.pop()
            fp = key(rng.choice(SIGNERS), slot[1], net)[0]
            cards.append((slot, key_card(rng, pol, slot, fingerprint=fp)))
        elif act == "wrong signer":
            (_, path), _ = cards.pop()
            cards.append((None, key_card(rng, pol, (rng.choice(SIGNERS), path))))
        elif act == "same card twice":
            cards.append(cards[0])
        elif act == "two cards of a key":
            cards.append((cards[0][0], key_card(rng, pol, cards[0][0])))
        elif act == "too many":
            cards.append((None, key_card(rng, pol, new())))
        elif act == "other wallet, same shape":
            cards = [(None, key_card(rng, pol, s, other)) for s in other]
        elif act == "one of the same shape":
            i = rng.randrange(n)
            cards = [x for x in cards if x[0] != slots[i]] if rng.random() < .8 else cards
            cards.append((None, key_card(rng, pol, other[i], other)))
        elif act == "one of another shape":
            cards.pop()
            s = new()
            o = md1(f"wsh(pk(@0/{s[1]}/<0;1>/*))", net)
            cards.append((None, mk1(*s, o, net)))
        elif act == "other network":
            cards.pop()
            far = dict(pol, net="mainnet" if c else "signet", text="wpkh(@0/<0;1>/*)", fps=[],
                       slots=[("A", f"84'/{1 - c}'/0'")], keys=[])
            cards.append((None, key_card(rng, far, far["slots"][0])))
    except SystemExit:
        return None
    rng.shuffle(cards)
    return dict(pol, act=act, md1=md, mk1=[x for _, x in cards])


# ---- what the answer must be ----

def stamps(cards):
    """mk's chunk-set-id warnings: md prints the same for the cards it takes."""
    said = [run([MK, "decode", *card])[2].splitlines() for card in cards]
    return sorted(l for lines in said for l in lines if l.startswith(STAMP))


def fits(have, slot_path, slot_fp):
    return have[1] == slot_path and (slot_fp is None or have[0] == slot_fp)


def matchings(ok, slots, cards):
    """Ways to give every card a slot of its own: {card: slot}."""
    if not cards:
        yield {}
        return
    first = min(cards, key=lambda c: sum(ok[c][s] for s in slots))
    for s in slots:
        if ok[first][s]:
            for rest in matchings(ok, slots - {s}, cards - {first}):
                yield {first: s, **rest}


def completes(d, cards, have):
    """Does md seat the set once each slot without a card has a stand-in's?"""
    n, net = len(d["slots"]), d["net"]
    want = [(p, key(w, p, net)[0] if i in d["fps"] else None)
            for i, (w, p) in enumerate(d["slots"])]
    ok = [[fits(h, *w) for w in want] for h in have]
    # A card sits where its own fingerprint stands: a stand-in there would be a second
    # key of one signer at one path, and md refuses those.
    for row in ok:
        named = [w[1] is not None and x for w, x in zip(want, row)]
        row[:] = named if any(named) else row
    empties = set()
    for way in itertools.islice(matchings(ok, set(range(n)), frozenset(range(len(have)))), 400):
        empties.add(frozenset(range(n)) - set(way.values()))
        if len(empties) == 12:
            break
    for empty in empties:
        more = [mk1(STAND_INS[i], want[i][0], d["md1"], net, True, want[i][1]) for i in empty]
        if md_notes(d["md1"], cards + more, net)[0] == 0:
            return True
    return False


def origin(card):
    got = json.loads(must([MK, "decode", *card, "--json"]))
    return got.get("origin_fingerprint"), got["origin_path"].removeprefix("m/"), got["xpub"]


def set_id(card):
    """The chunk-set id on the card, as md writes it: the four letters after `mk1qp`."""
    n = 0
    for letter in card[0][5:9]:
        n = n << 5 | "qpzry9x8gf2tvdw0s3jn54khce6mua7l".index(letter)
    return f"{n:05x}"


def wanted(d):
    """(verdict, md's lines) for a set of one md1 card."""
    cards = []
    for card in d["mk1"]:
        if card not in cards:
            cards.append(card)
    slots, have = d["slots"], [origin(card) for card in cards]
    # An md1 without a path is one card for both networks: the key cards tell which.
    net = {"x": "mainnet", "t": "signet"}[have[0][2][0]] if have else d["net"]
    keys_net, d = d["net"], dict(d, net=net)
    if d["keys"]:
        xpubs = [key(*s, keys_net)[1] for s in slots]
        ok = []
        for fp, path, xpub in have:
            row = []
            for i, (who, p) in enumerate(slots):
                named = key(who, p, keys_net)[0] if i in d["fps"] else None
                if i in d["keys"]:
                    row.append(path == p and xpub == xpubs[i] and fp in (named, None)
                               or path == p and xpub == xpubs[i] and named is None)
                else:
                    row.append(fits((fp, path), p, named)
                               and xpub not in [xpubs[k] for k in d["keys"]])
            ok.append(row)
        pairs = list(itertools.combinations(have, 2))
        clash = any(a[2] == b[2] or a[0] and a[:2] == b[:2] for a, b in pairs) \
            or len({h[2][0] for h in have}) > 1
        way = next(matchings(ok, set(range(len(slots))), frozenset(range(len(have)))), None)
        if clash or way is None:
            return "refused", []
        if len(d["keys"]) < len(slots):
            return "incomplete", []
        rc, said = md_notes(d["md1"], [], keys_net)
        return ("backup", stamps(cards) + said) if rc == 0 else (f"md exit {rc}", said)
    if cards:
        rc, said = md_notes(d["md1"], cards, net)
        if rc == 0:
            stamped = sorted(l for l in said if l.startswith(STAMP))
            return "backup", stamped + [l for l in said if l not in stamped]
        if " 0 card(s) left over" not in " ".join(said):
            return "refused", []
    return ("incomplete" if completes(d, cards, have) else "refused"), []


# ---- what me says ----

def answer(code, err):
    """`me` writes the chunk-set-id warning (STAMP) for every run, without `me: ` and
    in the order of the input: it is compared for a backup only, by its text."""
    said = [l[4:].replace(" 0x", " ") for l in err.splitlines()
            if l.startswith(("me: note: ", "me: warning: "))]
    if code == 0 and ("me: backup needs " in err or "sealing: " in err):
        return "backup", sorted(l for l in err.splitlines() if l.startswith(STAMP)) + said
    if code == 0 and "the wallet cannot be restored from these plates alone" in err:
        return "incomplete", said
    if code == 8 and " md1 cards, so these are cards of " in err:
        return "several", said
    if code == 8 and ("do not restore a wallet together" in err or "network mismatch: " in err):
        return "refused", said
    return f"exit {code}", said


def me(args, md, mk):
    lines = [*md, *[s for card in mk for s in card]]
    code, _, err = run([ME, *args], "\n".join(lines) + "\n")
    return code, err


def compare(d):
    """(what was seen, the difference or None)."""
    want, said = wanted(d)
    twice = any(d["mk1"].count(card) > 1 for card in d["mk1"])
    code, err = me(["bundle"], d["md1"], d["mk1"])
    bad = []
    # `me bundle` refuses the strings of a card given twice: exit 2.
    if twice:
        if code != 2:
            bad.append(f"bundle: exit {code} for a card given twice")
    elif answer(code, err) != (want, said):
        bad.append(f"bundle: want {want} {said}, got exit {code} {err}")
    if d["mk1"]:
        code, err = me(CLAIM, d["md1"], d["mk1"])
        got = answer(code, err)
        if (code, got[1]) != (0 if want == "backup" else 8, said):
            bad.append(f"--expect: want {want} {said}, got exit {code} {err}")
    seen = [want]
    if want == "backup" and len(d["keys"]) < len(d["slots"]):
        own = {key(*s, d["net"])[1] for s in d["slots"]}
        if own - {origin(card)[2] for card in d["mk1"]}:
            seen.append("a key of the wallet has no card, and md seats the set")
        for card in d["mk1"]:
            line = [l for l in said if set_id(card) in l and not l.startswith(STAMP)]
            if origin(card)[2] in own:
                continue
            if len(line) == 1 and "WALLET-CONFIRMED" in line[0]:
                seen.append("  with a card whose stub names just the wallet of these cards")
            elif len(line) == 1 and ("SHAPE-CONFIRMED" in line[0] or "neither" in line[0]):
                seen.append("  with a card that a note or a warning says can be another's")
            else:
                bad.append(f"a key is missing, and of card {set_id(card)}: {line}")
    if any("matches neither" in l for l in said):
        seen.append("cards warned about")
    return seen, bad


def several(rng):
    """2 to 4 different md1 cards with the cards of each."""
    sets, count = [], rng.randint(2, 4)
    while len(sets) < count:
        d = draw(rng)
        if d and rng.random() < .3 and sets:
            # One wallet written twice, or two wallets of one shape.
            o = sets[-1]
            slots = o["slots"] if rng.random() < .5 else [
                (rng.choice(SIGNERS), p) for _, p in o["slots"]]
            try:
                d = dict(o, slots=slots, md1=cards_of(o, slots, rng.choice([[], None])))
                d["mk1"] = [key_card(rng, d, s) for s in slots]
            except SystemExit:
                continue
        if d and all(d["md1"] != o["md1"] for o in sets):
            sets.append(d)
    md, mk = [d["md1"] for d in sets], []
    for card in [card for d in sets for card in d["mk1"]]:
        if card not in mk:
            mk.append(card)
    if rng.random() < .3:
        mk = mk[:rng.randint(0, len(mk))]
    rng.shuffle(mk)
    return dict(act=f"{count} md1 cards", md1=[s for x in md for s in x], mk1=mk, n=count)


def compare_several(d):
    bad, line = [], f"there are {d['n']} md1 cards, so "
    code, err = me(["bundle"], d["md1"], d["mk1"])
    if answer(code, err) != ("several", []) or line not in err:
        # Cards of both networks are named first.
        if not (code == 8 and "me: network mismatch: " in err):
            bad.append(f"bundle: exit {code} {err}")
    if d["mk1"]:
        code, err = me(CLAIM, d["md1"], d["mk1"])
        if answer(code, err) != ("several", []) or line not in err:
            bad.append(f"--expect: exit {code} {err}")
    code, err = me(PLAIN, d["md1"], d["mk1"])
    if code or err.count(f"warning: {line}") != 1 or "do not restore" in err:
        bad.append(f"plain pack: exit {code} {err}")
    return ["several"], bad


def explained():
    """(how many cards differ as explained, what is not as written)."""
    file = HERE.parent / "crates/me-cli/tests/vectors/bundle_own_words.json"
    count, bad = 0, []
    for r in json.loads(file.read_text())["rows"]:
        cards = [r["mk1"][i:i + 2] for i in range(0, len(r["mk1"]), 2)]
        rc, said = md_notes(r["md1"], cards, "mainnet")
        code, err = me(["bundle"], r["md1"], cards)
        md_side = (rc, [l for l in said if l.startswith("warning: ")])
        me_side = [l for l in answer(code, err)[1] if l.startswith("warning: ")]
        if md_side != (r["md_exit"], r["md_warns"]):
            bad.append(f"{r['name']}: md is not as written: {md_side}")
        if me_side != (r["me_warns"] or []) or code != (2 if r["me_warns"] is None else 0):
            bad.append(f"{r['name']}: me is not as written: {code} {me_side}")
        if r["me_warns"] is not None and r["me_warns"] != r["md_warns"]:
            count += 1
            print(f"explained: {r['name']}: md {rc} {r['md_warns']}\n    me {r['me_warns']}")
    return count, bad


# ---- runs ----

def one(job):
    seed, i, how = job
    rng = random.Random(f"{seed}-{how}-{i}")
    tries = 0
    while True:
        d = several(rng) if how == "several" else draw(rng)
        if d:
            return d, tries
        tries += 1


def table(out):
    if must([MD, "--version"]).strip() != WANT_MD:
        sys.exit(f"want {WANT_MD}")
    left = {"backup": 45, "incomplete": 20, "refused": 30, "several": 15}
    acts = collections.Counter()

    def judged(i):
        how = "several" if i % 8 == 0 else "one"
        d, _ = one(("table", i, how))
        # A card given twice has two answers, and long cards make a long file.
        if any(d["mk1"].count(card) > 1 for card in d["mk1"]) or len(d["md1"]) > 8 \
                or d["act"] == "other network":
            return None
        if how == "several":
            return None if len({origin(c)[2][0] for c in d["mk1"]}) > 1 else (d, "several", [])
        return (d, *wanted(d))

    with ThreadPoolExecutor(20) as pool:
        start = 0
        while any(left.values()):
            for got in pool.map(judged, range(start, start + 80)):
                if not got or not left[got[1]] or acts[got[0]["act"], got[1]] > 11:
                    continue
                d, verdict, said = got
                left[verdict] -= 1
                acts[d["act"], verdict] += 1
                ROWS.append({"name": f"{len(ROWS)}, {d['act']}", "verdict": verdict,
                             "md1": d["md1"], "mk1": [s for card in d["mk1"] for s in card],
                             "md_says": said})
            start += 80
    out.write_text(json.dumps({"made_by": "scripts/bundle-random-compare.py --table",
                               "md": WANT_MD, "rows": ROWS}, indent=1) + "\n")
    print(len(ROWS), "rows:", dict(collections.Counter(r["verdict"] for r in ROWS)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sets", type=int, default=5000)
    ap.add_argument("--several", type=int, default=300)
    ap.add_argument("--seed", default="1")
    ap.add_argument("--jobs", type=int, default=20)
    ap.add_argument("--save", type=pathlib.Path)
    ap.add_argument("--table", nargs="?", type=pathlib.Path, const=HERE.parent /
                    "crates/me-cli/tests/vectors/bundle_random.json")
    a = ap.parse_args(ARGV)
    if a.table:
        return table(a.table)
    if must([MD, "--version"]).strip() != WANT_MD:
        sys.exit(f"want {WANT_MD}")
    jobs = [(a.seed, i, "one") for i in range(a.sets)] \
        + [(a.seed, i, "several") for i in range(a.several)]

    def work(job):
        d, tries = one(job)
        seen, bad = (compare_several if job[2] == "several" else compare)(d)
        return d, tries, seen, bad

    count, features, wrong, redrawn = (collections.Counter(), collections.Counter(), [], 0)
    with ThreadPoolExecutor(a.jobs) as pool:
        for d, tries, seen, bad in pool.map(work, jobs):
            redrawn += tries
            count[d["act"], seen[0]] += 1
            features.update(set(seen))
            if "slots" in d:
                n = len(d["slots"])
                features[f"{n:2} keys"] += 1
                features[d["net"]] += 1
                features["md1 with " + ("no" if not d["keys"] else "all" if len(d["keys"]) == n
                                        else "some") + " keys"] += 1
                features["fingerprints: " + ("none" if not d["fps"] else "all"
                                             if len(d["fps"]) == n else "some")] += 1
                features["path left out"] += "/48'" not in d["text"]
                features["a spend path without a key"] += no_key(d)
                features["timelock"] += "older" in d["text"] or "after" in d["text"]
                features["keys at one path"] += len({p for _, p in d["slots"]}) < n
            if bad:
                wrong.append(dict(d, bad=bad))
    for (act, verdict), n in sorted(count.items()):
        print(f"{n:6} {act}: {verdict}")
    print()
    for what, n in sorted(features.items()):
        print(f"{n:6} {what}")
    print(f"\n{len(jobs)} sets, {redrawn} drawn again (md or mk refuses to make the cards)")
    count, changed = explained()
    print(f"{count} explained differences\n" + "\n".join(changed))
    print("DIFFERENCES", len(wrong) + len(changed))
    if a.save:
        a.save.write_text(json.dumps(wrong[:40], indent=1) + "\n")
    sys.exit(bool(wrong or changed))


main()
