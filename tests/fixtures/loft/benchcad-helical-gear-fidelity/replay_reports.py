"""Reconcile the pinned corpus run or bundle its operation-stage traces."""

import argparse
import gzip
import json
from collections import Counter, defaultdict
from pathlib import Path

from replay_audit import DEADLINE, cohort, digest, read_rows, save

# The suffixes identify the full chain, the last included body operation
# ordinal, or the number of repeated first face queries.
TRACE_SUFFIXES = {
    "000683": ("full", "1", "2", "faces-1", "faces-2"),
    "004294": ("full", "1"),
    "004966": ("full", "faces-1"),
    "009738": ("full", "faces-1"),
    "011780": ("full", "2", "3"),
    "016598": ("full", "3", "4"),
    "017362": ("full", "1", "2"),
}


def indexed(entries, key, value):
    rows = {}
    for entry in entries:
        name = entry[key]
        assert name not in rows, f"duplicate row: {name}"
        rows[name] = entry[value]
    return rows


def fidelity(path):
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        return indexed(json.load(stream)["entries"], "name", "row")


def reconcile(capture, output):
    frozen = capture / "frozen"
    hashes, stems = cohort(frozen)
    assert (capture / "stems.txt").read_bytes() == stems
    runner = fidelity(capture / "out/fidelity.json.gz")
    audits = json.loads((capture / "audit/audit.json").read_text())
    oracle = indexed(read_rows(capture / "out/oracle.jsonl.gz"), "stem", "report")
    assert runner.keys() == audits.keys() == oracle.keys() == hashes.keys()
    frozen_oracle = indexed(
        (row for row in read_rows(frozen / "oracle.jsonl.gz") if row["stem"] in hashes),
        "stem",
        "report",
    )
    assert oracle == frozen_oracle
    prior = fidelity(frozen / "fidelity.json.gz")
    assert Counter((prior[stem]["status"], prior[stem]["outcome"]) for stem in hashes) == {
        ("unsupported_api", "disagree"): len(hashes)
    }

    rows = []
    statuses = Counter()
    failures = defaultdict(list)
    for stem, source_sha in sorted(hashes.items()):
        audit = audits[stem]
        result = runner[stem]
        assert audit["stem"] == stem
        for row in (audit, result, oracle[stem], prior[stem]):
            assert row["program_sha256"] == source_sha, stem
        assert audit["oracle_measures"] == oracle[stem]["measures"], stem
        assert audit["fidelity"] == result and audit["status"] == result["status"], stem
        assert audit["deadline_margin_seconds"] == DEADLINE - audit["seconds"], stem
        status = audit["status"]
        statuses[(status, result["outcome"])] += 1
        if status == "timeout":
            assert result["deltas"] is None, stem
            assert not {"measures", "full", "body_sha256"} & audit.keys(), stem
        if status == "ok":
            assert audit["full"] == {"ok": True, "unchecked": 0, "violations": 0}
            assert audit["deadline_margin_seconds"] >= 0, stem
        if "body_sha256" in audit:
            body = capture / "audit" / f"{stem}.body"
            assert digest(body.read_bytes()) == audit["body_sha256"], stem
        if detail := audit.get("failure"):
            key = (detail["stage"], detail["kind"])
            failures[key].append(audit["deadline_margin_seconds"])
        row = {k: v for k, v in audit.items() if k not in {"versions", "fidelity"}}
        row["fidelity"] = {k: result[k] for k in ("outcome", "disagreement", "deltas")}
        row["corpus_replay"] = {
            k: result[k] for k in ("status", "outcome", "deltas", "refusal")
        }
        rows.append(json.dumps(row, sort_keys=True))
    output.write_text("\n".join(rows) + "\n")
    print("statuses", sorted(statuses.items()))
    for key, margins in sorted(failures.items()):
        print(key, len(margins), "deadline margin range", min(margins), max(margins))


def bundle(frozen, traces, output):
    hashes, _ = cohort(frozen)
    frozen_oracle = indexed(
        (row for row in read_rows(frozen / "oracle.jsonl.gz") if row["stem"] in hashes),
        "stem",
        "report",
    )
    evidence = {}
    for number, suffixes in TRACE_SUFFIXES.items():
        stem = f"helical_gear_{number}_s20260505"
        for suffix in suffixes:
            base = f"{stem}-{suffix}-{DEADLINE}"
            trace = json.loads((traces / f"{base}.json").read_text())
            oracle = json.loads((traces / f"{base}.oracle.json").read_text())
            source = (traces / f"{base}.py").read_bytes()
            assert trace["stem"] == stem and trace["timeout"] == DEADLINE, base
            assert digest(source) == trace["result"]["program_sha256"], base
            assert digest(source) == oracle["program_sha256"], base
            assert oracle["status"] == "ok", base
            step = (traces / f"{base}.oracle.step").read_bytes()
            # The frozen Gym digest starts at the STEP data section.
            assert digest(step[step.index(b"DATA;") :]) == oracle["step_sha256"], base
            if suffix == "full":
                assert oracle == frozen_oracle[stem], base
                assert oracle["program_sha256"] == hashes[stem], base
            if trace["body_sha256"] is not None:
                native = (traces / f"{base}.body").read_bytes()
                assert digest(native) == trace["body_sha256"], base
            evidence[base] = {"trace": trace, "oracle": oracle}
    selectors = [
        evidence[f"helical_gear_000683_s20260505-faces-{count}-{DEADLINE}"]["oracle"]
        for count in (1, 2)
    ]
    assert selectors[0]["measures"] == selectors[1]["measures"]
    assert selectors[0]["step_sha256"] == selectors[1]["step_sha256"]
    save(output, evidence)
    print(f"bundled {len(evidence)} traces")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)
    reconcile_parser = subparsers.add_parser("reconcile")
    reconcile_parser.add_argument("capture", type=Path)
    reconcile_parser.add_argument("output", type=Path)
    bundle_parser = subparsers.add_parser("bundle")
    bundle_parser.add_argument("frozen", type=Path)
    bundle_parser.add_argument("traces", type=Path)
    bundle_parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.command == "reconcile":
        reconcile(args.capture, args.output)
    else:
        bundle(args.frozen, args.traces, args.output)


if __name__ == "__main__":
    main()
