#!/usr/bin/env python3
"""Put the rows of a generator into signed_shared_v1.json, the one file of
transactions that the tests of `me` and of the device (seedhammer mt/) read.

Takes the output of gen-tx-signed-rule.py, gen-tx-signed-core.py,
gen-tx-signed-kinds.py or gen-tx-signed-mix.py, or `mt`'s own
bare_multisig_signed_v1.json. `<from>` names the source in the file; rows that are
there under that name are replaced. `<keep>` takes the first so many rows. The rows
are written in one form:

  from, name   the source, and the row's name in it
  valid        a block that holds the transaction is valid to Bitcoin Core
  inputs       for each input its kind and form, `core` (it is finished, to Core)
               and `says`: `signed`, `unsigned`, or `unknown` for a bare multisig's
               signatures, which do not show how many are needed
  txid         where the generator took it from the node
  hex

After a change copy the file unchanged to seedhammer mt/testdata/.

Usage: scripts/tx-signed-shared.py <shared.json> <from> <rows.json> [<keep>]
"""

import json
import os
import sys

BARE = {"signed": "signed", "not_signed": "unsigned", "cannot_tell": "unknown"}
HEAD = {
    "source": "mnemonic-engrave scripts/tx-signed-shared.py",
    "core": "whether Bitcoin Core calls the input finished",
    "says": "what the input says without the script it spends",
    "from": {},
}


def in_one_form(source, row):
    if "script_sig_alone" in row:
        # Every other input of such a row is a finished one.
        inputs = [{"kind": "bare_or_like_it", "form": row["name"], "core": True, "says": "signed"}]
        n = row.get("input", 0)
        inputs = [*inputs * n, {**inputs[0], "core": row["signed"], "says": BARE[row["script_sig_alone"]]}]
        row = {**row, "valid": row["signed"], "inputs": inputs}
    elif "unsigned_inputs" in row:
        kinds = row.get("inputs") or [row["name"]] * (1 + max([0, *row["unsigned_inputs"]]))
        inputs = []
        for n, kind in enumerate(kinds):
            kind, _, form = kind.partition(":")
            core = n not in row["unsigned_inputs"]
            says = "unsigned" if not core else "unknown" if kind.startswith("bare_") else "signed"
            inputs.append({"kind": kind, "form": form, "core": core, "says": says})
        row = {**row, "valid": not row["unsigned_inputs"], "inputs": inputs}
    keys = ("name", "valid", "inputs", "txid", "hex")
    return {"from": source, **{k: row[k] for k in keys if k in row}}


def main(shared, source, given, keep=None):
    head, rows = HEAD, []
    if os.path.exists(shared):
        with open(shared) as f:
            head = json.load(f)
        rows = head.pop("vectors")
    with open(given) as f:
        doc = json.load(f)
    new = doc.pop("vectors")[: int(keep) if keep else None]
    about = {k: doc[k] for k in ("source", "node", "seed") if k in doc}
    head["from"][source] = {**about, "rows": len(new)}
    rows = [r for r in rows if r["from"] != source] + [in_one_form(source, r) for r in new]
    names = [(r["from"], r["name"]) for r in rows]
    assert len(names) == len(set(names)), "two rows of one name"
    with open(shared, "w") as f:
        f.write("{" + json.dumps(head, indent=1)[1:-2] + ',\n "vectors": [\n')
        f.write(",\n".join("  " + json.dumps(r) for r in rows) + "\n ]\n}\n")
    print(f"{len(rows)} rows, {len(new)} of them {source}")


if __name__ == "__main__":
    if len(sys.argv) not in (4, 5):
        sys.exit(__doc__)
    main(*sys.argv[1:])
