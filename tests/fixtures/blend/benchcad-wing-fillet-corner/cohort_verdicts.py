"""Work out and verify the wing cohort's independent Gym ADR-0006 verdicts.

Run with the locked Gym environment, the candidate wheel and mpmath.
Give the raw replay's fidelity.json.gz, the pinned oracle.jsonl.gz and
a directory for the independently derived measures and Gym verdicts.
"""

import csv
import gzip
import json
import sys
from pathlib import Path

import mpmath as mp
from arris_gym import Sandbox
from arris_gym.fidelity import (
    ClosedForm,
    DisagreementClass,
    Verdict,
    compare,
    program_sha256,
)
from arris_gym.fidelity._agreement import figures_agree
from cq_corpus import _read_replay, load
from wing_sections import shape_measures

BENCHCAD = "5919f578ab09ec283603a082fab07c7639ab56eb"
MEASURE_CONTROLS = {
    f"wing_nut_{number}_s20260505"
    for number in (
        "000262",
        "003015",
        "005355",
        "009277",
        "009942",
        "011499",
        "013769",
        "017102",
        "018291",
        "018968",
    )
}


def save(path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")


def main():
    raw_path, oracle_path, cohort_path, out = map(Path, sys.argv[1:])
    with cohort_path.open() as stream:
        manifest = {row["stem"]: row for row in csv.DictReader(stream, delimiter="\t")}
    with gzip.open(raw_path, "rt") as stream:
        raw = {entry["name"]: entry["row"] for entry in json.load(stream)["entries"]}
    assert raw.keys() == manifest.keys()
    for stem, row in raw.items():
        assert row["program_sha256"] == manifest[stem]["program_sha256"], stem

    # Keep the original ten measure gaps as independent geometry controls
    # even after a candidate agrees directly with the pinned oracle.
    unresolved = {
        stem
        for stem, row in raw.items()
        if row["oracle_status"] == "ok" and row["outcome"] != "agree"
    }
    assert unresolved <= MEASURE_CONTROLS, sorted(unresolved - MEASURE_CONTROLS)
    all_programs, _, licence, revision = load("benchcad")
    assert revision == BENCHCAD
    programs = [p for p in all_programs if p.stem in MEASURE_CONTROLS]
    assert {p.stem for p in programs} == MEASURE_CONTROLS
    frozen = _read_replay(oracle_path, programs, licence, revision)
    with Sandbox() as sandbox:
        builds = sandbox.run_many(
            (program.text for program in programs), dialect="cq", timeout=30, workers=4
        )

    records = {}
    verdicts = {}
    for program, result in zip(programs, builds, strict=True):
        stem = program.stem
        oracle = frozen[stem]
        assert (
            program_sha256(program.text)
            == result.program_sha256
            == oracle.program_sha256
            == manifest[stem]["program_sha256"]
        ), stem
        assert result.measures and oracle.measures, stem
        assert result.measures.solids == oracle.measures.solids == 1, stem

        samples = []
        for digits in (30, 55):
            with mp.workdps(digits):
                samples.append(shape_measures(program.text))
        assert samples[0] == samples[1], (stem, samples)
        figures, prefix = samples[1]
        evidence = ClosedForm(
            **figures,
            note="Independent planar contour and cone-branch section integrals at 30 and 55 decimal digits",
        )
        direct = compare(result, oracle).model_dump(mode="json")
        for key in (
            "status",
            "oracle_status",
            "outcome",
            "disagreement",
            "refusal",
            "deltas",
        ):
            assert direct[key] == raw[stem][key], (stem, key)
        assert figures_agree(result.measures, evidence), stem
        if stem in unresolved and not figures_agree(oracle.measures, evidence):
            verdict = Verdict(
                disagreement=DisagreementClass.OCCT_WRONG, evidence=evidence
            )
            assert (
                compare(result, oracle, verdict=verdict).disagreement
                == verdict.disagreement
            )
            verdicts[stem] = verdict.model_dump(mode="json")

        records[stem] = {
            "program_sha256": result.program_sha256,
            "construction": figures,
            "pre_fillet_volume": prefix[0],
            "pre_fillet_area": prefix[1],
            "arris_volume": result.measures.volume,
            "pinned_oracle_volume": oracle.measures.volume,
            "raw_deltas": direct["deltas"],
            "outcome": "occt_wrong" if stem in verdicts else direct["outcome"],
        }

    out.mkdir(parents=True, exist_ok=True)
    save(out / "section-measures.json", records)
    save(out / "wing-verdicts.json", verdicts)
    print(f"{len(MEASURE_CONTROLS)} section measures and {len(verdicts)} Gym verdicts")
    assert not unresolved - verdicts.keys(), sorted(unresolved - verdicts.keys())


if __name__ == "__main__":
    main()
