"""Reproduce cohort.tsv from Gym's pinned oracle rows and historical table."""

import gzip
import hashlib
import json
import re
import sys
from pathlib import Path

oracle_path, table_path = map(Path, sys.argv[1:])
oracle = gzip.decompress(oracle_path.read_bytes())
assert hashlib.sha256(oracle).hexdigest() == (
    "db298f073af368bc5a73f6856134cd0c8bcafa4bb3a9f6a7911de668fd49136b"
)
rows = {}
for line in oracle.splitlines():
    row = json.loads(line)
    if row["family"] == "wing_nut":
        rows[row["stem"]] = row["report"]
table = json.loads(gzip.decompress(table_path.read_bytes()))
digest = table.pop("digest")
canonical = json.dumps(table, sort_keys=True, separators=(",", ":"), ensure_ascii=True)
assert hashlib.sha256(canonical.encode("ascii")).hexdigest() == digest == (
    "e0ffad652b48c94541d96ef30e1606b15851991c4886598710561e087ccb0feb"
)
verdicts = json.loads((oracle_path.parent / "loft-replay/verdicts.json").read_text())
historical = {entry["name"]: entry["row"] for entry in table["entries"] if entry["name"] in rows}
assert rows.keys() == historical.keys()
corner = re.compile(
    r"degenerate result: the corner at the edge's end is one the blend's "
    r"closed forms do not cover \(\+e\d+, \+e\d+, \+v\d+\)"
)
print("stem\tprogram_sha256\thistorical_role")
for stem, report in sorted(rows.items()):
    old = historical[stem]
    program_hash = report["program_sha256"]
    assert old["program_sha256"] == program_hash and old["oracle_status"] == report["status"]
    refusal = old["refusal"]
    if report["status"] == "ok" and old["outcome"] == "agree":
        role = "agreement"
    elif report["status"] == "ok":
        assert refusal["kind"] == "OpDegenerateError" and corner.fullmatch(refusal["message"])
        role = "target"
    else:
        assert report["status"] == "invalid" and old["status"] == "arris_refusal"
        verdict = verdicts[stem]
        if stem == "wing_nut_016440_s20260505":
            assert verdict["disagreement"] == "arris_bug"
            assert verdict["evidence"]["path"].endswith("/cq-wing-fillet-missing-trim-edge")
            role = "missing_trim_edge"
        else:
            assert verdict["disagreement"] == "arris_refusal"
            assert verdict["evidence"]["path"].endswith("/cq-wing-nut-bore-fillet-corner")
            role = "invalid_oracle_control"
    print(f"{stem}\t{program_hash}\t{role}")
