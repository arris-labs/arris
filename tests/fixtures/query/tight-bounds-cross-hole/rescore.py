"""Replay the historical BenchCAD cross-hole slice from the pinned Gym checkout."""

import argparse
import gzip
import hashlib
import json
import subprocess
import sys
from collections import Counter
from math import isfinite
from pathlib import Path

import arris
import cq_corpus
from arris_gym import Sandbox
from arris_gym.fidelity import (
    BOUNDS_ABS,
    DisagreementClass,
    FidelityTable,
    OracleStatus,
    RegressionFixture,
    compare,
)
from arris_gym.sandbox import Status
from arris_gym.sandbox._body import _measures

GYM = "fe5a8446823e3e9d144b012dd5b1fc7a4d59708e"
ARCHIVE = "1d577e97620336a122099bce4d01f66d7b4abe82"
BENCHCAD = "5919f578ab09ec283603a082fab07c7639ab56eb"
FIDELITY_SHA = "1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620"
ORACLE_SHA = "dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d"
SLICE_SHA = "8fa4a057923e6b3ee9967258b03188e213a803aa792efc527aff223df82cdd5a"
EVIDENCE = "tests/fixtures/regression/cq-cross-hole-bounds"
FAMILIES = {"clevis_pin": 126, "shaft_collar": 72}
SIDES = ("min_x", "min_y", "min_z", "max_x", "max_y", "max_z")
DEADLINE = 30


class ReplayFailure(ValueError):
    """A replay result could not be accepted for the named stage."""

    def __init__(self, stage, kind, message, *, violations=()):
        super().__init__(message)
        self.stage = stage
        self.kind = kind
        self.violations = violations


def require_pins(fidelity_path, oracle_path):
    gym = Path(cq_corpus.__file__).resolve().parents[1]
    revision = subprocess.check_output(
        ["git", "-C", gym, "rev-parse", "HEAD"], text=True
    ).strip()
    if revision != GYM:
        raise ValueError(f"expected Gym {GYM}, got {revision}")
    for path, digest in ((fidelity_path, FIDELITY_SHA), (oracle_path, ORACLE_SHA)):
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if actual != digest:
            raise ValueError(f"{path}: expected SHA-256 {digest}, got {actual}")


def load_slice(fidelity_path, oracle_path):
    require_pins(fidelity_path, oracle_path)
    with gzip.open(fidelity_path, "rt", encoding="utf-8") as stream:
        table = FidelityTable.from_json(stream.read())
    archived = {}
    for entry in table.entries:
        row = entry.row
        verdict = row.verdict
        if (
            row.disagreement is DisagreementClass.ARRIS_BUG
            and verdict is not None
            and isinstance(verdict.evidence, RegressionFixture)
            and verdict.evidence.path == EVIDENCE
        ):
            archived[entry.name] = entry
    slice_bytes = "".join(f"{stem}\n" for stem in sorted(archived)).encode("utf-8")
    if hashlib.sha256(slice_bytes).hexdigest() != SLICE_SHA:
        raise ValueError("the historical slice does not match the pinned SHA-256")

    programs, source, licence, revision = cq_corpus.load("benchcad")
    if (source, licence, revision) != (
        f"BenchCAD/BenchCAD@{BENCHCAD}/code_gen",
        "CC-BY-4.0",
        BENCHCAD,
    ):
        raise ValueError(
            f"unexpected BenchCAD source, licence or revision: {source}, {licence}, {revision}"
        )
    selected = [program for program in programs if program.stem in archived]
    if (
        len(selected) != len(archived)
        or {program.stem for program in selected} != archived.keys()
    ):
        raise ValueError(
            "the corpus does not contain every historical stem exactly once"
        )
    if Counter(program.family for program in selected) != FAMILIES:
        raise ValueError(
            "the cross-hole family counts do not match the historical slice"
        )

    oracle = cq_corpus._read_replay(oracle_path, selected, licence, revision)
    for program in selected:
        stem = program.stem
        entry, report = archived[stem], oracle[stem]
        if (
            entry.source != source
            or entry.licence != licence
            or entry.row.program_sha256 != report.program_sha256
            or entry.row.oracle_versions != report.versions
            or entry.row.status is not Status.OK
            or entry.row.oracle_status is not OracleStatus.OK
            or report.status is not OracleStatus.OK
        ):
            raise ValueError(
                f"{stem}: archived fidelity metadata disagrees with the pinned replay"
            )
    return selected, archived, oracle, slice_bytes


def bounds_deltas(bounds, reference):
    """Return each candidate side minus the corresponding frozen oracle side."""
    lo, hi = bounds
    if (
        len(lo) != 3
        or len(hi) != 3
        or any(
            not (isfinite(low) and isfinite(high) and low <= high)
            for low, high in zip(lo, hi, strict=True)
        )
    ):
        raise ValueError(f"invalid bounds: {bounds}")
    return {
        side: value - oracle_value
        for side, value, oracle_value in zip(
            SIDES, (*lo, *hi), (*reference[0], *reference[1]), strict=True
        )
    }


def tight_box(model, body):
    """Measure the tight box on a body that has passed the native Full check."""
    try:
        box = model.tight_bounds(body)
    except arris.ArrisError as error:
        raise ReplayFailure("tight_bounds", type(error).__name__, str(error)) from error
    if box is None:
        raise ReplayFailure(
            "tight_bounds", "NoBounds", "the tight query returned no bounds"
        )
    return box


def audit_native(result, oracle, native_path):
    if result.status is Status.CHECKER_FAIL:
        raise ReplayFailure(
            "full", result.status.value, result.message, violations=result.violations
        )
    if result.status is not Status.OK:
        kind = (
            result.refusal.kind if result.refusal is not None else result.status.value
        )
        raise ReplayFailure("build", kind, result.message)
    if result.program_sha256 != oracle.program_sha256:
        raise ReplayFailure(
            "build", "SourceMismatch", "the worker returned a different source hash"
        )

    native_path.write_bytes(result.body.data)
    model = arris.Model()
    body = model.read_body(result.body.data).body
    full = model.check(body, "full")
    if not full.ok or full.violations or full.unchecked or full.euler is None:
        details = [str(row) for row in (*full.violations, *full.unchecked)]
        if full.euler is None:
            details.append("missing Euler line")
        raise ReplayFailure("full", "FullCheck", ", ".join(details))

    measures = _measures(model, body, full)
    if measures != result.measures:
        raise ReplayFailure(
            "ordinary", "MeasureMismatch", "Gym's worker and native read-back disagree"
        )
    tight = tight_box(model, body)
    ordinary_deltas = bounds_deltas(measures.bounds, oracle.measures.bounds)
    tight_deltas = bounds_deltas(tight, oracle.measures.bounds)
    deltas_over_limit = {
        side: delta for side, delta in tight_deltas.items() if abs(delta) > BOUNDS_ABS
    }
    if deltas_over_limit:
        raise ReplayFailure("tight_bounds", "BoundsLimit", str(deltas_over_limit))

    rescored = result.model_copy(
        update={"measures": measures.model_copy(update={"bounds": tight})}
    )
    return {
        "native_sha256": result.body.sha256,
        "full": {
            "ok": full.ok,
            "violations": len(full.violations),
            "unchecked": len(full.unchecked),
        },
        "measures": measures.model_dump(mode="json"),
        "tight_bounds": tight,
        "ordinary_signed_bounds_deltas": ordinary_deltas,
        "tight_signed_bounds_deltas": tight_deltas,
        "ordinary": compare(result, oracle).model_dump(mode="json"),
        "tight": compare(rescored, oracle).model_dump(mode="json"),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fidelity", type=Path, required=True)
    parser.add_argument("--oracle", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument(
        "--stem", action="append", help="run a smoke replay for this historical stem"
    )
    args = parser.parse_args()
    programs, archived, oracle, slice_bytes = load_slice(args.fidelity, args.oracle)
    if args.stem:
        if unknown := set(args.stem) - archived.keys():
            parser.error(f"not in the historical slice: {', '.join(sorted(unknown))}")
        programs = [program for program in programs if program.stem in args.stem]

    native_dir = args.out / "native"
    native_dir.mkdir(parents=True)
    (args.out / "slice.txt").write_bytes(slice_bytes)
    with Sandbox() as sandbox:
        builds = sandbox.run_many(
            (program.text for program in programs),
            dialect="cq",
            timeout=DEADLINE,
            workers=4,
        )

    records = {}
    failures = {}
    for program, result in zip(programs, builds, strict=True):
        stem = program.stem
        entry, report = archived[stem], oracle[stem]
        record = {
            "family": program.family,
            "archived": entry.model_dump(mode="json"),
            "oracle": report.model_dump(mode="json", exclude={"step", "seconds"}),
        }
        try:
            record.update(audit_native(result, report, native_dir / f"{stem}.arris"))
        except ReplayFailure as error:
            failures[stem] = {
                "stage": error.stage,
                "kind": error.kind,
                "message": str(error),
            }
            if error.violations:
                failures[stem]["violations"] = error.violations
        except (arris.ArrisError, ValueError) as error:
            failures[stem] = {
                "stage": "native",
                "kind": type(error).__name__,
                "message": str(error),
            }
        records[stem] = record

    output = {
        "provenance": {
            "gym_revision": GYM,
            "benchcad_revision": BENCHCAD,
            "archive_revision": ARCHIVE,
            "fidelity_sha256": FIDELITY_SHA,
            "oracle_sha256": ORACLE_SHA,
            "slice_sha256": SLICE_SHA,
            "deadline_seconds": DEADLINE,
        },
        "rows": records,
        "failures": failures,
    }
    (args.out / "measurements.json").write_text(
        json.dumps(output, indent=2, sort_keys=True, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    for stem, failure in failures.items():
        print(
            f"{stem}: {failure['stage']} ({failure['kind']}): {failure['message']}",
            file=sys.stderr,
        )
        for violation in failure.get("violations", ()):
            print(f"  {violation}", file=sys.stderr)
    print(
        f"{len(records) - len(failures)}/{len(records)} Full native pairs within the tight limit"
    )
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
