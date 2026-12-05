"""Audit the candidate before serialization and after native read-back.

Run from the pinned Gym checkout with its disposable Full check in
sandbox/_program.py (see README.md). The wing replay directory holds the raw
and adjudicated fidelity tables. Re-run the unmodified programs and preserve
the exact twelve control refusals and the separate failed incidence.
"""

import csv
import gzip
import inspect
import json
import sys
from collections import Counter
from pathlib import Path

import arris
from arris_gym import Sandbox
from arris_gym.fidelity import compare, program_sha256
from arris_gym.sandbox._program import _deliver
from cq_corpus import _read_replay, load

BENCHCAD = "5919f578ab09ec283603a082fab07c7639ab56eb"


def fidelity(path):
    with gzip.open(path, "rt") as stream:
        table = json.load(stream)
    records = {entry["name"]: entry["row"] for entry in table["entries"]}
    assert len(records) == table["programs"]
    return records


def main():
    replay, fixture, oracle_path = map(Path, sys.argv[1:])
    assert 'full = solid.model.check(solid.body, "full")' in inspect.getsource(_deliver)
    assert "not full.ok or full.violations or full.unchecked" in inspect.getsource(
        _deliver
    )
    with (fixture / "cohort.tsv").open() as stream:
        manifest = {row["stem"]: row for row in csv.DictReader(stream, delimiter="\t")}
    controls = json.loads((fixture / "invalid-refusals.json").read_text())
    raw = fidelity(replay / "out/fidelity.json.gz")
    adjudicated = fidelity(replay / "adjudicated/fidelity.json.gz")
    verdicts = json.loads((replay / "verdicts-replay/wing-verdicts.json").read_text())
    assert raw.keys() == adjudicated.keys() == manifest.keys()
    assert len(manifest) == 171
    programs, _, licence, revision = load("benchcad")
    assert revision == BENCHCAD
    programs = [p for p in programs if p.stem in manifest]
    oracle = _read_replay(oracle_path, programs, licence, revision)
    assert oracle.keys() == manifest.keys()
    with Sandbox() as sandbox:
        builds = sandbox.run_many(
            (p.text for p in programs), dialect="cq", timeout=30, workers=4
        )

    records = {}
    counts = Counter()
    for program, result in zip(programs, builds, strict=True):
        stem = program.stem
        entry = manifest[stem]
        first, final = raw[stem], adjudicated[stem]
        assert (
            first["program_sha256"]
            == final["program_sha256"]
            == program_sha256(program.text)
            == result.program_sha256
            == oracle[stem].program_sha256
            == entry["program_sha256"]
        ), stem
        role = entry["historical_role"]
        candidate = compare(result, oracle[stem]).model_dump(mode="json")
        for key in (
            "status",
            "oracle_status",
            "outcome",
            "disagreement",
            "refusal",
            "deltas",
        ):
            assert candidate[key] == first[key], (stem, key)
            if key not in {"outcome", "disagreement"}:
                assert candidate[key] == final[key], (stem, key)
        record = {"role": role, "candidate": candidate}
        if role in {"target", "agreement"}:
            assert first["oracle_status"] == first["status"] == "ok", stem
            assert result.body and result.measures and result.measures.solids == 1, stem
            model = arris.Model()
            body = model.read_body(result.body.data).body
            full = model.check(body, "full")
            assert full.ok and not full.violations and not full.unchecked, stem
            record["body_sha256"] = result.body.sha256
            if final["outcome"] == "agree":
                assert first == final, stem
            else:
                assert role == "target" and stem in verdicts, stem
                assert first["outcome"] == "unclassified", stem
                assert final["disagreement"] == "occt_wrong", stem
                assert final["verdict"] == verdicts[stem], stem
        else:
            assert role in {"invalid_oracle_control", "missing_trim_edge"}, stem
            assert first["oracle_status"] == "invalid", stem
            assert first["status"] == "arris_refusal" and result.body is None, stem
            assert result.refusal is not None, stem
            refusal = result.refusal.model_dump(mode="json")
            assert refusal == controls[stem], stem
            record["refusal"] = refusal
            assert controls[stem]["kind"] == "OpDegenerateError", stem
            if role == "missing_trim_edge":
                assert controls[stem]["entities"] == ["+e38", "+e26"], stem
            assert first == final, stem
        records[stem] = record
        counts[role, final["disagreement"] or final["outcome"]] += 1
    assert len(records) == 171
    assert sum("body_sha256" in row for row in records.values()) == 158
    (replay / "native-audit.json").write_text(
        json.dumps(records, indent=2, sort_keys=True) + "\n"
    )
    for (role, outcome), count in sorted(counts.items()):
        print(f"{role}\t{outcome}\t{count}")


if __name__ == "__main__":
    main()
