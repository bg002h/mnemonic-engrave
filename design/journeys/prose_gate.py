"""The journey builders' own sentences, checked against the transcript.

Every <pre> block in a journey PDF is real program output; the sentences around
it are typed by hand, and a regeneration changes the output without changing
them. This gate reads the sentences and refuses one that states, and the
transcript lacks:

  a count   "7 records", "six key cards", "21 mk1 chunks" (records, plates,
            plate images, chunks, key cards, mk1 cards, seeds, fingerprints)
  an id     8 or more hex digits
  a string  bc1..., md1..., mk1..., ms1...
  a range   "1..=24"
  an exit   "exit 2"

LIMIT: it asks whether the transcript states the value anywhere, not whether it
states it about the same thing. A wrong number that the transcript happens to
print for something else passes. Other hand-typed claims are not read at all.
"""
import html as htmllib
import re
import sys

_UNITS_WORDS = ("two three four five six seven eight nine ten eleven twelve thirteen "
                "fourteen fifteen sixteen seventeen eighteen nineteen").split()
_WORDS = {w: i for i, w in enumerate(_UNITS_WORDS, start=2)}
_WORDS["twenty"] = 20
for _i, _w in enumerate(["one"] + _UNITS_WORDS[:8], start=1):
    _WORDS[f"twenty-{_w}"] = 20 + _i

_NUMBER = r"\d+|" + "|".join(sorted(_WORDS, key=len, reverse=True))
_UNIT = r"plate image|record|plate|chunk|key card|mk1 card|seed|fingerprint"
_COUNT = re.compile(
    rf"(?<![\w.'/@-])({_NUMBER})[ -](?:(md1|mk1|ms1)[ -])?(?:(?:public|template|keyed|engraved|separate) )?({_UNIT})s?\b",
    re.I)
_HEX = re.compile(r"(?<![0-9A-Za-z_])(?=[0-9a-f]*[a-f])(?=[0-9a-f]*[0-9])[0-9a-f]{8,}(?![0-9A-Za-z_])")
_STRING = re.compile(r"\b(?:bc1|md1|mk1|ms1)[a-z0-9]{8,}")
_RANGE = re.compile(r"\b\d+\.\.=\d+")
_EXIT = re.compile(r"\bexit(?: code| status)?[ =]+(\d+)\b", re.I)


def prose_of(html):
    """What a reader sees outside the verbatim blocks, as one line."""
    s = re.sub(r"(?s)<(pre|style|script|head)\b.*?</\1>", " . ", html)
    s = re.sub(r"(?s)<!--.*?-->", " ", s)
    s = re.sub(r"<[^>]*>", " ", s)
    return re.sub(r"\s+", " ", htmllib.unescape(s))


def _states_count(transcript, n, qualifier, unit):
    if unit == "mk1 card":  # a key card by its other name
        unit = "key card"
    words = [w for w, v in _WORDS.items() if v == n]
    num = rf"(?<![\w.-])(?:{'|'.join([str(n)] + words)})(?![\w.])"
    if qualifier and unit != "key card":
        return re.search(rf"{num}[ -](?:\w+ )?{qualifier}\b", transcript, re.I) is not None
    return re.search(
        rf"{num}[ -](?:[\w-]+[ -]){{0,2}}?{unit}|{unit}s?(?: images?)?\s*[:=]\s*{num}",
        transcript, re.I) is not None


def disagreements(html, transcript):
    """Each claim in the prose that the transcript does not state, once."""
    prose = prose_of(html)
    found = []
    for m in _COUNT.finditer(prose):
        word, qualifier, unit = m.group(1).lower(), m.group(2), m.group(3).lower()
        n = int(word) if word.isdigit() else _WORDS[word]
        if not _states_count(transcript, n, qualifier, unit):
            found.append(f"count {m.group(0)!r}")
    for kind, pattern in (("id", _HEX), ("string", _STRING), ("range", _RANGE)):
        found += [f"{kind} {m.group(0)!r}" for m in pattern.finditer(prose)
                  if m.group(0) not in transcript]
    for m in _EXIT.finditer(prose):
        n = m.group(1)
        if not re.search(rf"exit {n}\b|\((?:exit )?{n}\)", transcript):
            found.append(f"exit code {m.group(0)!r}")
    return list(dict.fromkeys(found))


def check(html, transcript, elsewhere=()):
    """Stop the build when the prose and the transcript disagree.

    `elsewhere` lists the claims (exact matched text) that a builder states from
    another source than its transcript. Name the source beside each one."""
    found = [f for f in disagreements(html, transcript)
             if not any(f.endswith(repr(e)) for e in elsewhere)]
    if found:
        print("REFUSED: the builder's prose does not match the transcript. It states:", file=sys.stderr)
        for line in found:
            print(f"  {line}", file=sys.stderr)
        print("Correct the sentence in the builder, or print the value in the transcript script.",
              file=sys.stderr)
        sys.exit(1)
