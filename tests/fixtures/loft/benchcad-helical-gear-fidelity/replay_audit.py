"""Install and run the pinned BenchCAD helical loft diagnostic in a disposable Gym."""

import argparse
import gzip
import hashlib
import json
import subprocess
import sys
from math import isfinite
from pathlib import Path

GYM = "fe5a8446823e3e9d144b012dd5b1fc7a4d59708e"
BENCHCAD = "5919f578ab09ec283603a082fab07c7639ab56eb"
PINS = {
    "programs.jsonl.gz": "1bcf5adc66d46ce012f3461e179b48ce4cb3ae5946e8c6512b0cb9537d71c64c",
    "oracle.jsonl.gz": "dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d",
    "fidelity.json.gz": "1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620",
}
STEMS_SHA = "00415e3129a8850b2307d462426665df1a8926dd31631e71ebfd62c31f6fc7af"
DEADLINE = 30
MEMORY = 512 * 2**20
HERE = Path(__file__).resolve().parent


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_rows(path):
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        return [json.loads(line) for line in stream]


def cohort(frozen):
    for name, expected in PINS.items():
        actual = digest((frozen / name).read_bytes())
        if actual != expected:
            raise ValueError(f"{name}: expected SHA-256 {expected}, got {actual}")
    hashes = {}
    for row in read_rows(frozen / "programs.jsonl.gz"):
        census = row["census"]
        stem = census["stem"]
        if not stem.startswith("helical_gear_") or not census.get(
            "deferred_polygon_loft"
        ):
            continue
        calls = dict(census["calls"])
        if calls.get("Workplane.polyline") == 3 and calls.get("Workplane.loft") == 1:
            if row["revision"] != BENCHCAD or stem in hashes:
                raise ValueError(f"{stem}: invalid program census row")
            hashes[stem] = row["program_sha256"]
    stems = "".join(f"{stem}\n" for stem in sorted(hashes)).encode()
    if (
        len(hashes) != 93
        or len(set(hashes.values())) != 93
        or digest(stems) != STEMS_SHA
    ):
        raise ValueError("the census does not produce the 93 pinned stems")
    return hashes, stems


def require_gym(gym):
    revision = subprocess.check_output(
        ["git", "-C", gym, "rev-parse", "HEAD"], text=True
    ).strip()
    if revision != GYM:
        raise ValueError(f"expected disposable Gym {GYM}, got {revision}")
    return gym / "src/arris_gym"


MODULES = (
    ("polygon_loft.py", "_helical_polygon.py"),
    ("gym_diagnostic.py", "_helical_diagnostic.py"),
)
PATCH = HERE / "gym-diagnostic.patch"


def has_patch(gym):
    return (
        subprocess.run(
            ["git", "-C", gym, "apply", "--check", "--reverse", PATCH],
            capture_output=True,
            check=False,
        ).returncode
        == 0
    )


def install(gym, hashes):
    package = require_gym(gym)
    if not has_patch(gym):
        subprocess.run(["git", "-C", gym, "apply", PATCH], check=True)

    for name, module in MODULES:
        (package / module).write_bytes((HERE / name).read_bytes())
    (package / "_helical_sources.py").write_text(
        f"SOURCES = frozenset({sorted(hashes.values())!r})\n", encoding="utf-8"
    )


def benchcad(gym, frozen, hashes, parquet=None):
    sys.path.insert(0, str(gym / "tools"))
    import cq_corpus

    if parquet is None:
        programs, _, licence, revision = cq_corpus.load("benchcad")
    else:
        from arris_gym.census import benchcad as source

        programs = source.read_parquet(sorted(parquet.glob("*.parquet")))
        licence, revision = source.LICENCE, source.REVISION

    from arris_gym.fidelity import OracleStatus

    selected = sorted((p for p in programs if p.stem in hashes), key=lambda p: p.stem)
    if revision != BENCHCAD or [p.stem for p in selected] != sorted(hashes):
        raise ValueError("the corpus does not contain every pinned stem exactly once")
    oracle = cq_corpus._read_replay(
        frozen / "oracle.jsonl.gz", selected, licence, revision
    )
    for program in selected:
        report = oracle[program.stem]
        if (
            report.status is not OracleStatus.OK
            or report.program_sha256 != hashes[program.stem]
        ):
            raise ValueError(f"{program.stem}: frozen oracle and census disagree")
    return selected, oracle


def save(path, data):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(
        json.dumps(data, indent=2, sort_keys=True, allow_nan=False) + "\n"
    )
    temporary.replace(path)


def audit(program, oracle, result, out, *, deadline=DEADLINE):
    from arris_gym._helical_diagnostic import StageError, call, decode
    from arris_gym.fidelity import FidelityOutcome, compare
    from arris_gym.sandbox import Status
    from arris_gym.sandbox._run import BODY_WORKER

    record = {
        "stem": program.stem,
        "program_sha256": result.program_sha256,
        "versions": result.versions.model_dump(mode="json"),
        "status": result.status.value,
        "oracle_measures": oracle.measures.model_dump(mode="json"),
        "seconds": result.seconds,
        "deadline_margin_seconds": deadline - result.seconds,
    }
    failure = None
    try:
        if result.program_sha256 != oracle.program_sha256:
            raise StageError("build", "SourceMismatch", "worker ran another program")
        if result.body is not None:
            record["body_sha256"] = result.body.sha256
            call(
                "capture", (out / f"{program.stem}.body").write_bytes, result.body.data
            )
        if result.status is not Status.OK:
            failure = decode(result.message)
            if failure is None:
                stage = (
                    "body_worker"
                    if result.message.startswith(f"the {BODY_WORKER} ")
                    else "build"
                )
                failure = {
                    "stage": stage,
                    "kind": result.refusal.kind
                    if result.refusal
                    else result.status.value,
                    "message": result.message,
                }
            if result.refusal:
                failure["refusal"] = result.refusal.model_dump(mode="json")
            if result.violations:
                failure["violations"] = result.violations
        else:
            record["full"] = {"ok": True, "violations": 0, "unchecked": 0}
            if result.seconds > deadline:
                raise StageError(
                    "deadline", "DeadlineExceeded", "workers exceeded the deadline"
                )
            measures = result.measures.model_dump(mode="json")
            numeric = (
                measures["volume"],
                measures["area"],
                *measures["centroid"],
                *measures["bounds"][0],
                *measures["bounds"][1],
            )
            if not all(isfinite(x) for x in numeric):
                raise StageError(
                    "measure", "NonfiniteMeasures", "nonfinite worker measure"
                )
            record["measures"] = measures
            record["signed_bounds_deltas"] = [
                [
                    actual - reference
                    for actual, reference in zip(side, frozen, strict=True)
                ]
                for side, frozen in zip(
                    measures["bounds"], oracle.measures.bounds, strict=True
                )
            ]
        row = call("score", compare, result, oracle)
        record["fidelity"] = row.model_dump(mode="json")
        if failure is None and row.outcome is not FidelityOutcome.AGREE:
            raise StageError(
                "score",
                "FidelityDisagreement",
                "Gym's frozen comparison did not agree",
                outcome=row.outcome.value,
            )
    except StageError as error:
        if failure is None:
            failure = error.detail
    if failure:
        record["failure"] = failure
    save(out / f"{program.stem}.json", record)
    return record


def replay(programs, oracle, out, *, deadline=DEADLINE):
    from arris_gym import Sandbox

    out.mkdir(parents=True, exist_ok=False)
    records = {}
    with Sandbox() as sandbox:
        for program in programs:
            result = sandbox.run(
                program.text, dialect="cq", timeout=deadline, memory=MEMORY
            )
            record = audit(
                program, oracle[program.stem], result, out, deadline=deadline
            )
            records[program.stem] = record
            detail = record.get("failure", {})
            print(
                program.stem,
                record["status"],
                f"{result.seconds:.3f}s",
                detail.get("stage", ""),
                detail.get("kind", ""),
                flush=True,
            )
    save(out / "audit.json", records)
    return int(any("failure" in record for record in records.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("install", "audit"))
    parser.add_argument("frozen", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument(
        "--parquet", type=Path, help="directory of cached pinned code_gen shards"
    )
    parser.add_argument(
        "--stem", action="append", help="limit the audit to these stems"
    )
    parser.add_argument(
        "--timeout", type=float, default=DEADLINE, help="diagnostic deadline in seconds"
    )
    args = parser.parse_args()
    gym = Path.cwd()
    package = require_gym(gym)
    hashes, stems = cohort(args.frozen)
    if args.command == "install":
        # Verify the frozen oracle rows before enabling the adapter.
        benchcad(gym, args.frozen, hashes, args.parquet)
        install(gym, hashes)
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / "stems.txt").write_bytes(stems)
        return 0
    import arris_gym
    from arris_gym._helical_sources import SOURCES

    if (
        Path(arris_gym.__file__).parent != package
        or SOURCES != frozenset(hashes.values())
        or not has_patch(gym)
        or any(
            (HERE / name).read_bytes() != (package / module).read_bytes()
            for name, module in MODULES
        )
    ):
        raise ValueError("the interpreter must use the installed diagnostic Gym tree")
    programs, oracle = benchcad(gym, args.frozen, hashes, args.parquet)
    if args.stem:
        if unknown := set(args.stem) - hashes.keys():
            parser.error(f"not pinned replay stems: {', '.join(sorted(unknown))}")
        programs = [p for p in programs if p.stem in args.stem]
    return replay(programs, oracle, args.out, deadline=args.timeout)


if __name__ == "__main__":
    sys.exit(main())
