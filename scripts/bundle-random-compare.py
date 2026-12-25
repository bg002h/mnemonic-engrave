#!/usr/bin/env python3
"""Compare `me bundle` and `me sysw pack --expect descriptor,cosigner` with md on
random sets of an md1 card and mk1 cards: the verdict, the cards warned about and
every note. Then sets of several md1 cards, which must always be refused.

    ME=<me> MD=<md 0.28.0-dev> MK=<mk 0.24.0-dev> scripts/bundle-random-compare.py
        [--sets N] [--several N] [--odd N] [--seed S] [--jobs J] [--save FILE]
        [--core "bitcoin-cli -regtest ..."]
    MD=... MK=... scripts/bundle-random-compare.py --table [OUT]

`--core` also asks Bitcoin Core for each first address that `me` prints: of the
policy's own text with the keys of the cards, or, where the cards fit in several
ways, of `md descriptor`'s text.

Exit 1 at a difference; `--save` keeps the first ones with their cards. `--table`
runs no `me`: it writes a small table with md's answers,
crates/me-cli/tests/vectors/bundle_random.json, for `tests/bundle_notes.rs`.

The sets: 1 to 15 keys; multi, sortedmulti, single-key and timelock forms; no, some
or all keys and fingerprints on the md1; its path left out; both networks; several
keys at one path; spend paths that need no key; cards whole, missing, swapped, doubled, too many, of another wallet
of the same shape and of another shape; cards that name the wallet, another of the same
keys' shape, several, a made-up one, and none.

What the answer must be:
- md seats the set: a backup, with md's lines.
- md does not, and no card is left over: incomplete if md seats the set once the
  empty slots have cards of signers made up for that; else refused.
- Else refused.
- An md1 with keys: md takes no mk1 card with it, so this script says whether each
  card is that of a slot. With all keys the lines are those of `md address MD1`, and
  one for each card that does not name the wallet (`with_ties`).
- Keys missing, and two cards that name no wallet in common: one line says so.
- A card of another wallet: refused, or a line that says what the card names or that
  none names a wallet, or every tied card names just the wallet that the keys make.

The cards of crates/me-cli/tests/vectors/bundle_own_words.json, which md refuses to mint
but reads, are run too: the warnings of both are equal but for the program's name.

It takes the helpers of `bundle-seating-table.py` (md, mk and mnemonic). The keys are
of published test words and of entropies of one repeated byte.

`--odd N` draws sets whose strings or paths are odd (`odd`): the md1 given twice or
split in another way, two cards with one chunk-set id, in order and mixed, a string
damaged, cut or left out, coin types that do not fit the network, other use-site
paths, and one wallet written with and without its keys.

Not covered: policies that md refuses, but for the cards of
crates/me-cli/tests/vectors/bundle_not_valid.json, which each run gives to both; bare sh()
and tr() with several leaves, hashes other than sha256, `key:` and descriptor records, strings in capitals or in
groups, and what a refusal or an "incomplete" says (only that it is one).
"""
import argparse, collections, itertools, json, os, pathlib, random, re, sys, threading
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
ARGV, sys.argv = sys.argv[1:], sys.argv[:1]
exec((HERE / "bundle-seating-table.py").read_text().split('W = "wpkh(')[0])

ME = os.environ.get("ME", "me")
CLAIM = ["sysw", "pack", "--no-now", "--out", "/dev/null", "--expect", "descriptor,cosigner"]
PLAIN = CLAIM[:5]
COIN = "--accept-coin-type-mismatch"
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
                bare=rng.choice([0] * 5 + [.3]), stamped=rng.choice([0] * 5 + [.3]),
                named=rng.choice(NAMED))


# What the cards of one set name: each card draws from the set's list.
NAMED = [["own"]] * 6 + [["none"]] * 3 + [["own", "none"]] * 3 + [["turned"]] + [
    ["other"], ["own", "other"], ["own", "none", "none", "made up"],
    ["own", "none", "own and other", "other"], ["none", "none", "none", "made up"]]


def by_md(d, md, cards, net):
    """md's answer; it is told to accept the coin types of a set drawn with odd ones."""
    if not d.get("coin"):
        return md_notes(md, cards, net)
    a = [MD, "address", *md, "--network", net, COIN]
    for c in cards:
        a += ["--from-mk1", *c]
    rc, _, err = run(a)
    return rc, [l for l in err.splitlines() if l and not l.startswith(NOT_OF_CARDS)]


_wallets = {}


def wallet(pol, slots=None):
    """The tie of the policy with the keys of `slots`."""
    slots, every = slots or pol["slots"], range(len(pol["slots"]))
    k = pol["net"], pol["text"], tuple(slots)
    if k not in _wallets:
        _wallets[k] = tie_of(cards_of(pol, slots, every, every))
    return _wallets[k]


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
    a += [COIN] if pol.get("coin") else []
    named = rng.choice(pol["named"])
    ties = [wallet(pol, others)] if named in ("own", "own and other") else []
    if named in ("other", "own and other"):
        # A wallet of the same shape with this key: one of the other signers is another.
        swap = list(others or pol["slots"])
        more = [i for i in every if swap[i] != slot]
        if more:
            i = rng.choice(more)
            who = [w for w in SIGNERS + STAND_INS[:1] if (w, swap[i][1]) not in swap]
            swap[i] = rng.choice(who), swap[i][1]
            ties.append(wallet(pol, swap))
        else:
            ties.append(wallet(dict(pol, text=f"wsh(pk(@0/{slot[1]}/<0;1>/*))"), swap))
    if named == "turned" and len(every) > 1:
        # The same keys in another order: another wallet for `multi` only.
        slots = list(others or pol["slots"])
        a_path = [i for i in every if slots[i][1] == slots[0][1]]
        turned = [slots[i] for i in a_path]
        rng.shuffle(turned)
        for i, s in zip(a_path, turned):
            slots[i] = s
        ties.append(wallet(pol, slots))
    if named == "made up":
        ties += [f"{rng.getrandbits(32):08x}" for _ in range(rng.choice([1, 1, 3]))]
    a += [x for t in ties for x in ("--tie", t)] or ["--untied"]
    if rng.random() < pol.get("stamped", 0):
        a += ["--chunk-set-id", f"{rng.getrandbits(20):05x}"]
    a += ["--privacy-preserving"] if rng.random() < pol.get("bare", 0) else ["--origin-fingerprint",
                                                              fingerprint or fp]
    return [l for l in must(a).split() if l.startswith("mk1")]


def draw(rng, change=None):
    """One md1 card with mk1 cards, or None where md refuses the policy. `change`
    alters the policy before a card is made."""
    net = rng.choice(["mainnet", "signet"])
    n = rng.choice([1, 1, 1, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
    pol = policy(rng, net, n)
    if change:
        change(pol)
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
            far = dict(pol, text=f"wsh(pk(@0/{s[1]}/<0;1>/*))", slots=[s], fps=[], keys=[])
            cards.append((None, key_card(rng, far, s)))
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


def stand_in(d, who, path, net, fingerprint):
    fp, xpub = key(who, path, net)
    a = [MK, "encode", "--xpub", xpub, "--origin-path", path, "--group-size", "0", "--untied",
         "--origin-fingerprint", fingerprint or fp, *([COIN] if d.get("coin") else [])]
    return [l for l in must(a).split() if l.startswith("mk1")]


def untied(card):
    """The same card without its ties, and with its own chunk-set id."""
    if not ties(card):
        return card
    got = json.loads(must([MK, "decode", *card, "--json"]))
    fp = got.get("origin_fingerprint")
    a = [MK, "encode", "--xpub", got["xpub"], "--origin-path", got["origin_path"], "--untied",
         "--group-size", "0", "--chunk-set-id", set_id(card), COIN]
    a += ["--origin-fingerprint", fp] if fp else ["--privacy-preserving"]
    return [l for l in must(a).split() if l.startswith("mk1")]


def completes(d, cards, have):
    """Does md seat the set once each slot without a card has a stand-in's? The stand-ins
    and the cards name no wallet there: a card still to come can name the right one. Where
    a card at hand is tied, a new one can also name one of several orders; so md may refuse
    then only because the orders are more than it compares."""
    tied = any(ties(card) for card in cards)
    cards = [untied(card) for card in cards]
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
        more = [stand_in(d, STAND_INS[i], want[i][0], net, want[i][1]) for i in empty]
        rc, said = by_md(d, d["md1"], cards + more, net)
        if rc == 0 or tied and any(" complete candidate assignments and " in l for l in said):
            return True
    return False


def origin(card):
    got = json.loads(must([MK, "decode", *card, "--json"]))
    return got.get("origin_fingerprint"), got["origin_path"].removeprefix("m/"), got["xpub"]


def apart(cards):
    """N1: the first two tied cards by their ids that name no wallet in common."""
    tied = sorted((c for c in cards if ties(c)), key=set_id)
    for a, b in itertools.combinations(tied, 2):
        if not set(ties(a)) & set(ties(b)):
            return [f"note: key cards {set_id(a)} and {set_id(b)} name different wallets"]
    return []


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
            return "incomplete", apart(cards)
        rc, said = by_md(d, d["md1"], [], keys_net)
        if rc:
            return f"md exit {rc}", said
        return "backup", stamps(cards) + with_ties(said, tie_of(d["md1"]), cards)
    if cards:
        rc, said = by_md(d, d["md1"], cards, net)
        if rc == 0:
            stamped = sorted(l for l in said if l.startswith(STAMP))
            return "backup", stamped + [l for l in said if l not in stamped]
        if " 0 card(s) left over" not in " ".join(said):
            return "refused", []
    return ("incomplete", apart(cards)) if completes(d, cards, have) else ("refused", [])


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
    own = {key(*s, d["net"])[1] for s in d["slots"]}
    foreign = [card for card in d["mk1"] if origin(card)[2] not in own]
    text = "\n".join(said)
    if want == "refused":
        rc, why = by_md(d, d["md1"], cards_once(d), net_of(d)) if d["mk1"] and not d["keys"] \
            else (0, [])
        seen.append("refused: " + next((name for mark, name in WHY if mark in "\n".join(why)),
                                       "an md1 with keys" if d["keys"] else "other"))
    if want == "backup" and d["mk1"]:
        untied_all = "so nothing shows that" in text
        seen.append("backup: " + ("the md1 holds the keys" if d["keys"] else
                                  "no card is tied" if untied_all else "a card names the wallet"))
        if not (d["keys"] or untied_all) and len(d["fps"]) < len(d["slots"]) > 1 \
                and by_md(d, d["md1"], [untied(c) for c in cards_once(d)], net_of(d))[0]:
            seen.append("backup: only the tie tells the order of the keys")
        for mark in ("names no wallet; its key", "names another wallet ("):
            if mark in text:
                seen.append(f"  a line: {mark}")
    if foreign:
        silent = want == "backup" and "warning: " not in "\n".join(
            l for l in said if not l.startswith(STAMP))
        seen.append(f"with a key of another wallet: {want}" + (
            "" if want != "backup" else ", all tied cards name the wallet made" if silent
            else ", with a warning"))
        if silent and not all(made_of(d) in t for t in ties_of(d["mk1"]) if t):
            bad.append(f"a foreign card, silent: {said}")
        if silent and not any(ties_of(d["mk1"])):
            bad.append(f"no card is tied, silent: {said}")
    if want == "incomplete" and said:
        seen.append("incomplete: two cards name different wallets")
    return seen, bad


# What md's refusal is about, by its text.
WHY = [
    ("and no key card names it", "no card names the wallet that the keys make"),
    ("orders in which they fit do the keys make", "no card names the wallet of an order"),
    ("By the wallet they name", "more cards than places"),
    ("complete candidate assignments and", "several orders, and no tie that decides"),
    ("more than 720", "more than 720 orders"),
    ("card(s) left over", "a card that fits no place"),
    ("declared origin is wrong", "one origin with two keys"),
    ("supply one card per", "one key on two cards"),
    ("holds a testnet key but card", "cards of both networks"),
    ("no --network seats this set", "cards of both networks"),
]


def cards_once(d):
    out = []
    for card in d["mk1"]:
        if card not in out:
            out.append(card)
    return out


def net_of(d):
    return {"x": "mainnet", "t": "signet"}[origin(d["mk1"][0])[2][0]]


def ties_of(cards):
    return [ties(card) for card in cards]


def made_of(d):
    """The tie of the wallet that `md` makes of the set, worked out from its descriptor."""
    if d["keys"]:
        return tie_of(d["md1"])
    a = [MD, "descriptor", *d["md1"], "--network", net_of(d), "--emit", "md1", COIN]
    for card in cards_once(d):
        a += ["--from-mk1", *card]
    return tie_of([l for l in must(a).split() if l.startswith("md1")])


ASKED, CORE = collections.Counter(), []


def ask_core(d, said):
    """Bitcoin Core's address for each `note: address N` line in `said`."""
    lines = [re.match(r"note: address (\d) \(chain 0, index \d\) is (\S+) ", l) for l in said]
    lines = [m for m in lines if m]
    if not lines:
        return []
    net, cards, bad = net_of(d), cards_once(d), []
    have = [origin(card) for card in cards]
    want = [(p, key(w, p, net)[0] if i in d["fps"] else None)
            for i, (w, p) in enumerate(d["slots"])]
    ok = [[fits(h, *w) for w in want] for h in have]
    ways = list(itertools.islice(
        matchings(ok, set(range(len(want))), frozenset(range(len(have)))), 2))
    text = d["text"]
    if len(ways) == 1:
        # By the policy's own text: neither md nor me had a hand in it.
        for card, slot in ways[0].items():
            text = re.sub(rf"@{slot}(/[0-9'/]*)?(?=/[<*])", have[card][2], text)
        text = text.replace("<0;1>", "0")
        ASKED["address by the policy's text"] += len(lines)
    else:
        a = [MD, "descriptor", *d["md1"], "--network", net]
        for card in cards:
            a += ["--from-mk1", *card]
        text = must(a).strip().split("#")[0].replace("<0;1>", "0")
        ASKED["address by md descriptor's text"] += len(lines)
    text = to_tpub(text)
    check = json.loads(must([*CORE, "getdescriptorinfo", text]))["checksum"]
    got = json.loads(must([*CORE, "deriveaddresses", f"{text}#{check}", "[0,1]"]))
    for m in lines:
        index, mine = int(m[1]), m[2]
        if spk(mine) != spk(got[index]):
            bad.append(f"address {index}: me {mine}, Core {got[index]}")
    return bad


B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def b58(text):
    n = 0
    for c in text:
        n = n * 58 + B58.index(c)
    return n.to_bytes(82 if len(text) > 60 else 25, "big")


def to_tpub(text):
    """Regtest Core reads tpub only: the same keys with that version."""
    import hashlib

    def one(m):
        raw = bytes.fromhex("043587cf") + b58(m[0])[4:78]
        raw += hashlib.sha256(hashlib.sha256(raw).digest()).digest()[:4]
        n, out = int.from_bytes(raw, "big"), ""
        while n:
            n, r = divmod(n, 58)
            out = B58[r] + out
        return out
    return re.sub(r"xpub[1-9A-HJ-NP-Za-km-z]{107}", one, text)


def spk(address):
    """What an address says apart from its network."""
    if address[:3] in ("bc1", "tb1", "bcr"):
        return address[address.index("1") + 1:-6]
    raw = b58(address)
    return {0: "pkh", 111: "pkh", 5: "sh", 196: "sh"}[raw[0]], raw[1:21]


def said_by_me(d):
    return answer(*me(["bundle"], d["md1"], cards_once(d)))[1]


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


def other_use(rng):
    use = rng.choice(["/*", "/<2;3>/*", "/<5;9>/*", "/<0;1;2>/*"])
    return lambda pol: pol.update(text=pol["text"].replace("/<0;1>/*", use))


def other_coin(pol):
    """Every path with the coin type of the other network."""
    a, b = ("/1'/", "/0'/") if pol["net"] == "signet" else ("/0'/", "/1'/")
    turn = lambda text: text.replace("48'" + a, "48'" + b)
    pol.update(text=turn(pol["text"]), coin=True,
               slots=[(w, turn(p)) for w, p in pol["slots"]])


def one_id(card, number):
    """The same card with this chunk-set id."""
    got = json.loads(must([MK, "decode", *card, "--json"]))
    a = [MK, "encode", "--xpub", got["xpub"], "--origin-path", got["origin_path"],
         "--group-size", "0", "--chunk-set-id", number]
    a += [x for t in got["wallet_ties"] for x in ("--tie", t)] or ["--untied"]
    fp = got.get("origin_fingerprint")
    a += ["--origin-fingerprint", fp] if fp else ["--privacy-preserving"]
    return [l for l in must(a).split() if l.startswith("mk1")]


ODD = ["md1 twice", "md1 split another way", "one id for two cards", "one id, mixed",
       "damaged", "cut", "left out", "coin type", "coin type", "use-site path",
       "use-site path", "with and without keys"]


def odd(rng):
    """A set with its strings as given, and (exit, verdict) for bundle and --expect;
    None stands for the answer of `wanted`."""
    how = rng.choice(ODD)
    d = draw(rng, {"coin type": other_coin, "use-site path": other_use(rng)}.get(how))
    if not d or any(d["mk1"].count(card) > 1 for card in d["mk1"]):
        return None
    md, mk, plain = list(d["md1"]), [list(c) for c in d["mk1"]], (None, None)
    d = dict(d, base=d["act"], act="odd: " + how, how=how)
    try:
        if how == "coin type":
            if "48'" not in d["text"] or d["base"] == "other network":
                return None
        elif how == "md1 twice":
            plain = (None if len(md) == 1 else 2, None)
            md = md * 2
        elif how == "md1 split another way":
            if len(md) > 1:
                return None
            new = md1(d["text"], d["net"], [(i, key(*d["slots"][i], d["net"])[0]) for i in d["fps"]],
                      [(i, key(*d["slots"][i], d["net"])[1]) for i in d["keys"]],
                      more=["--force-chunked"] + (["--experimental"] if no_key(d) else []))
            if new == md:
                return None
            md = md + new
        elif how.startswith("one id"):
            if len(mk) < 2:
                return None
            number = f"{rng.getrandbits(20):05x}"
            mk[:2] = [one_id(mk[0], number), one_id(mk[1], number)]
            if len(mk[0]) < 2 or len(mk[1]) < 2 or mk[0] == mk[1]:
                return None
            d["mk1"] = [list(c) for c in mk]
            plain = (2, None)
            if how == "one id, mixed":
                a, b = mk[:2]
                mk[:2] = [[a[0], b[0], *a[1:], *b[1:]]]
                plain = (2, 1)
        elif how in ("damaged", "cut", "left out"):
            cards = [md, *mk]
            card = rng.choice([c for c in cards if how != "left out" or len(c) > 1] or [None])
            if card is None:
                return None
            i = rng.randrange(len(card))
            at = rng.randrange(12, len(card[i]))
            if how == "left out":
                del card[i]
            elif how == "cut":
                card[i] = card[i][:-rng.randint(1, 9)]
            else:
                card[i] = card[i][:at] + ("q" if card[i][at] != "q" else "p") + card[i][at + 1:]
            md, plain = cards[0], (2, 1)
        elif how == "with and without keys":
            every = range(len(d["slots"]))
            new = cards_of(d, keys=[] if d["keys"] else every)
            md, plain = md + new, ("several", "several")
    except SystemExit:
        return None
    return dict(d, given=[*md, *[s for c in mk for s in c]], plain=plain)


def by_number(lines):
    """md writes `12345#1` and `12345#2` for two cards with one id, `me` the id alone. The
    lines of two such cards can stand in another order."""
    return sorted(re.sub(r"([0-9a-f]{5})#\d+", r"\1", l) for l in lines)


def compare_odd(d):
    want, said = wanted(d)
    # md also notes that two cards carry one id; `me` names both cards by it instead.
    said = [l for l in said if "coin type" not in l
            and "distinct pieces (chunks) carrying one stamped chunk-set id" not in l]
    seen, bad = [want if d["plain"][1] is None else str(d["plain"][1])], []
    for args, plain in ((["bundle"], d["plain"][0]), (CLAIM, d["plain"][1])):
        if args == CLAIM and not d["mk1"]:
            continue
        code, _, err = run([ME, *args], "\n".join(d["given"]) + "\n")
        got = answer(code, err)
        if d.get("coin") and want != "refused":
            # Only a key card shows the network, and --expect names a missing card first.
            # Refused until the holder says that the coin types are meant.
            if want == "backup" and d["mk1"] and (code != 8 or COIN not in err or got[0] == "backup"):
                bad.append(f"{args[0]}: exit {code} without {COIN}: {err}")
            code, _, err = run([ME, *args, COIN], "\n".join(d["given"]) + "\n")
            got = answer(code, err)
        got = got[0], [l for l in got[1] if "coin type" not in l]
        if isinstance(plain, int):
            fine = code == plain and "backup needs" not in err
        elif plain:
            # Cards of both networks are named first.
            fine = code == 8 and (got == (plain, []) or args != CLAIM
                                  and "me: network mismatch: " in err)
        elif args == CLAIM:
            fine = (code, got[1]) == (0 if want == "backup" else 8, said)
        else:
            fine = got == (want, said)
        if d["how"] == "one id for two cards" and code == 0 and want != "refused":
            fine = by_number(got[1]) == by_number(said)
        if not fine:
            bad.append(f"{args[0]}: want {plain or want} {said}, got exit {code} {err}")
    return seen, bad


def own_words():
    """(how many cards were run, what is not as written)."""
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
        if me_side != r["me_warns"] or code != 0:
            bad.append(f"{r['name']}: me is not as written: {code} {me_side}")
        count += 1
        if r["me_warns"] != [l.replace("warning: md ", "warning: me ") for l in r["md_warns"]]:
            bad.append(f"{r['name']}: me and md differ")
    # Policies that md refuses: `me` must refuse them too, with its own words.
    for r in json.loads(file.with_name("bundle_not_valid.json").read_text())["rows"]:
        cards = [r["mk1"][i:i + 2] for i in range(0, len(r["mk1"]), 2)]
        rc, _ = md_notes(r["md1"], cards, "mainnet")
        code, err = me(["bundle"], r["md1"], cards)
        if rc != r["md_exit"] or rc == 0:
            bad.append(f"{r['name']}: md is not as written: {rc}")
        want = (2, r["codec"]) if "codec" in r else \
            (8, f"md restores no wallet from it: {r['why']}.")
        if code != want[0] or want[1] not in err:
            bad.append(f"{r['name']}: me is not as written: {code} {err}")
    return count, bad


# ---- runs ----

def one(job):
    seed, i, how = job
    rng = random.Random(f"{seed}-{how}-{i}")
    tries = 0
    while True:
        d = {"several": several, "odd": odd, "one": draw}[how](rng)
        if d:
            return d, tries
        tries += 1


def table(out):
    if must([MD, "--version"]).strip() != WANT_MD:
        sys.exit(f"want {WANT_MD}")
    left = {"backup": 90, "incomplete": 30, "refused": 65, "several": 15}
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
                if not got or not left[got[1]] or acts[got[0]["act"], got[1]] > 29:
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
    ap.add_argument("--odd", type=int, default=1000)
    ap.add_argument("--seed", default="1")
    ap.add_argument("--jobs", type=int, default=20)
    ap.add_argument("--save", type=pathlib.Path)
    ap.add_argument("--core", default="")
    ap.add_argument("--table", nargs="?", type=pathlib.Path, const=HERE.parent /
                    "crates/me-cli/tests/vectors/bundle_random.json")
    a = ap.parse_args(ARGV)
    if a.table:
        return table(a.table)
    if must([MD, "--version"]).strip() != WANT_MD:
        sys.exit(f"want {WANT_MD}")
    CORE[:] = a.core.split()
    jobs = [(a.seed, i, "one") for i in range(a.sets)] \
        + [(a.seed, i, "several") for i in range(a.several)] \
        + [(a.seed, i, "odd") for i in range(a.odd)]

    def work(job):
        d, tries = one(job)
        seen, bad = {"several": compare_several, "odd": compare_odd, "one": compare}[job[2]](d)
        if CORE and job[2] == "one" and seen[0] == "backup" and not d["keys"] \
                and not no_key(d):
            bad = bad + ask_core(d, said_by_me(d))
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
    for what, n in sorted(ASKED.items()):
        print(f"{n:6} Bitcoin Core agrees or is a difference: {what}")
    count, changed = own_words()
    print(f"{count} cards that md does not mint\n" + "\n".join(changed))
    print("DIFFERENCES", len(wrong) + len(changed))
    if a.save:
        a.save.write_text(json.dumps(wrong[:40], indent=1) + "\n")
    sys.exit(bool(wrong or changed))


main()
