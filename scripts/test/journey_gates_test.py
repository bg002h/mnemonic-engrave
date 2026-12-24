#!/usr/bin/env python3
"""Gates on the committed journey documents (design/journeys/).

Run: python3 scripts/test/journey_gates_test.py   (CI does not run it)
JOURNEYS=<dir> points the rows at another checkout's design/journeys.

Covers: the hashvault hash tiers commit to 32-byte preimages (F-467); the rcw
transcript is the one produced after the seal-record cap rose; a builder's own
prose may not state a number, id, address or exit code its transcript lacks.
It does NOT spend anything: the regtest spender beside the journeys does.
"""
import hashlib
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
J = os.environ.get("JOURNEYS") or os.path.join(HERE, "..", "..", "design", "journeys")
sys.path.insert(0, J)


def read(*parts):
    with open(os.path.join(J, *parts)) as f:
        return f.read()


class HashvaultPreimages(unittest.TestCase):
    def test_policy_commits_to_32_byte_preimages(self):
        digests = re.findall(r"sha256\(([0-9a-f]{64})\)",
                             read("inputs-hashvault", "wallet-policy-hashvault.txt"))
        self.assertEqual(len(digests), 3, digests)
        for n, digest in enumerate(digests):
            path = os.path.join(J, "inputs-hashvault", "preimages", f"preimage-{n}.hex")
            self.assertTrue(os.path.exists(path), f"no 32-byte preimage file {path}")
            preimage = bytes.fromhex(read("inputs-hashvault", "preimages", f"preimage-{n}.hex"))
            self.assertEqual(len(preimage), 32, f"preimage-{n} is {len(preimage)} bytes")
            self.assertEqual(hashlib.sha256(preimage).hexdigest(), digest, f"preimage-{n}")

    def test_transcript_shows_the_committed_policy(self):
        tx = read("transcript_hashvault.txt")
        for digest in re.findall(r"sha256\(([0-9a-f]{64})\)",
                                 read("inputs-hashvault", "wallet-policy-hashvault.txt")):
            self.assertIn(digest, tx)


class RcwSealRegenerated(unittest.TestCase):
    def test_transcript_states_the_current_seal_cap(self):
        tx = read("transcript_rcw.txt")
        self.assertIn("holds up to 1024 records", tx)
        self.assertNotIn("1..=24", tx)
        self.assertNotIn("TRANSCRIPT FAILED", tx)

    def test_transcript_matches_its_generator(self):
        stamp = re.search(r"^# transcript-generator-sha256: ([0-9a-f]{64})$",
                          read("transcript_rcw.txt"), re.M).group(1)
        with open(os.path.join(J, "transcript_rcw.sh"), "rb") as f:
            self.assertEqual(stamp, hashlib.sha256(f.read()).hexdigest())


def flat(name):
    """A journey file with tags, comments marks and line breaks folded away."""
    return re.sub(r"\s+", " ", re.sub(r"</?[a-z][a-z0-9]*>", "", read(name)))


class SpendingSentences(unittest.TestCase):
    """Who can spend, when, and what must be kept."""

    def test_rcw_specter_export_is_tried_with_a_wallet_name(self):
        tx = read("transcript_rcw.txt")
        self.assertIn("8 of 18", tx)
        self.assertNotIn("wallet_name", tx)

    def test_rcw_preimages_are_on_no_plate(self):
        for name in ("transcript_rcw.sh", "transcript_rcw.txt", "build_pdf_rcw.py"):
            text = flat(name)
            self.assertNotIn("preimages are engraved", text, name)
            self.assertIn("carries any of", text, name)

    def test_hashvault_tier_4_spend_can_be_taken(self):
        text = flat("build_pdf_hashvault.py")
        self.assertIn("anyone who sees it before it is mined can copy preimage C", text)
        self.assertIn("any other coin on an address already spent from can be taken", text)

    def test_each_pathological_tier_needs_one_master(self):
        for name in ("build_pdf_pathological.py", "build_pdf_tr_pathological.py"):
            text = flat(name)
            self.assertNotIn("Only tier 2 needs two", text, name)
            self.assertIn("from 2030-01-01", text, name)
            self.assertIn("if you still have the secret word", text, name)

    def test_pathological_tier_1_is_not_yet_unlocked(self):
        for name in ("build_pdf_pathological.py", "build_pdf_tr_pathological.py"):
            text = flat(name)
            self.assertNotIn("unlocked since", text, name)
            self.assertIn("not yet reached", text, name)

    def test_hashvault_says_no_preimage_plate_is_engraved(self):
        text = flat("build_pdf_hashvault.py")
        self.assertNotIn("engraved on a plate", text)
        self.assertNotIn("preimage plates want", text)
        self.assertIn("this journey engraves no preimage plate", text)
        self.assertIn("Whatever holds it is bearer access.", text)

    def test_theft_of_master_a_also_needs_the_secret_word(self):
        for name in ("build_pdf_pathological.py", "build_pdf_tr_pathological.py"):
            self.assertIn("given time; for master A the thief also needs the secret word",
                          flat(name), name)


TX = """=== 1. Things ===
$ me seal
records:  52
7 key cards -> 21 mk1 chunks
policy id: 10a77c7d006549036e447eb7cd3bed95
address bc1plj26gnryqwh4y722ul355fxdpu5gga0gqgr54724jnf8k269jsnqeu0mc7
[exit 8]
"""


class ProseGate(unittest.TestCase):
    def check(self, body):
        import prose_gate
        return prose_gate.disagreements(f"<html><style>p{{a:1}}</style><body>{body}</body></html>", TX)

    def test_true_claims_pass(self):
        self.assertEqual(self.check(
            "<p>52 records, seven key cards, 21 mk1 chunks, exit 8, "
            "<code>10a77c7d…</code>, bc1plj26gnryqwh4y722ul355fxdpu5gga0gqgr54724jnf8k269jsnqeu0mc7</p>"), [])

    def test_wrong_record_count_is_refused(self):
        self.assertTrue(self.check("<p>it holds up to 7 records</p>"))

    def test_wrong_spelled_count_is_refused(self):
        self.assertTrue(self.check("<p><b>six</b> key cards</p>"))

    def test_wrong_exit_code_is_refused(self):
        self.assertTrue(self.check("<p>refused (exit 2)</p>"))

    def test_mk1_card_count_is_refused(self):
        self.assertTrue(self.check("<p>nine mk1 cards</p>"))
        self.assertEqual(self.check("<p>seven mk1 cards, 7 mk1 cards</p>"), [])

    def test_separate_key_card_count_is_refused(self):
        self.assertTrue(self.check("<p>nine separate key cards</p>"))
        self.assertEqual(self.check("<p>seven separate key cards</p>"), [])

    def test_stale_id_is_refused(self):
        self.assertTrue(self.check("<p><code>68a1a888…</code> before and after</p>"))

    def test_stale_address_is_refused(self):
        self.assertTrue(self.check("<p>bc1pss9ushtmd9rrunc24mwszz8sz523kymzkewa7g7reg9r3qspr3aqkfwj98</p>"))

    def test_stale_range_is_refused(self):
        self.assertTrue(self.check("<p>the cap is <code>1..=24</code></p>"))

    def test_verbatim_blocks_are_not_judged(self):
        self.assertEqual(self.check("<pre>9 records, exit 3</pre>"), [])

    def test_a_declared_claim_from_another_source_passes(self):
        import prose_gate
        prose_gate.check("<p>9 records</p>", TX, elsewhere=("9 records",))
        with self.assertRaises(SystemExit):
            prose_gate.check("<p>9 records and 3 records</p>", TX, elsewhere=("9 records",))

    def test_every_builder_calls_the_gate(self):
        import glob
        builders = [os.path.basename(b) for b in glob.glob(os.path.join(J, "build_pdf*.py"))]
        self.assertGreaterEqual(len(builders), 8)
        missing = sorted(b for b in builders
                         if "prose_gate.check(" not in read(b))
        self.assertEqual(missing, [])


if __name__ == "__main__":
    unittest.main()
