"""Replay a measured arris-gym reduction with the candidate wheel installed."""

import argparse
import json
import sys
from pathlib import Path

import arris_gym
from arris_gym.fidelity import OracleReport, OracleStatus, program_sha256


def coordinates(measures):
    """The geometric measures shared by Arris and Open CASCADE."""
    lower, upper = measures.bounds
    return {
        "volume": (measures.volume,),
        "area": (measures.area,),
        "centroid": measures.centroid,
        "bounds": (*lower, *upper),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    fixture = parser.parse_args().fixture

    # Reuse the pinned checkout's fixture deadline and comparison tolerance.
    sys.path.insert(0, str(Path.cwd() / "tests"))
    import fixture_cases

    expected = json.loads((fixture / "expected.json").read_text(encoding="utf-8"))
    oracle = OracleReport.model_validate_json((fixture / "oracle.json").read_bytes())
    program = (fixture / "program.py").read_text(encoding="utf-8")
    if expected["status"] != "ok" or oracle.status is not OracleStatus.OK:
        sys.exit(f"{fixture}: replay requires a successful fixture and oracle")
    if program_sha256(program) != oracle.program_sha256:
        sys.exit(f"{fixture}: program does not match the pinned oracle")

    dialect = expected["dialect"]
    tolerance = float(expected.get("tolerance", fixture_cases.DEFAULT_TOLERANCE))
    wanted = coordinates(oracle.measures)
    repeats = 5
    failed = False
    with arris_gym.Sandbox() as sandbox:
        for index in range(repeats):
            # Distinct program text makes each run a fresh sandbox execution.
            result = sandbox.run(
                f"{program}\n# {index}\n", dialect=dialect, timeout=fixture_cases.FIXTURE_DEADLINE
            )
            label = f"{fixture.name} run {index + 1}/{repeats}"
            if (
                result.status.value != "ok"
                or result.dialect.value != dialect
                or result.violations
                or result.refusal is not None
                or result.measures is None
            ):
                print(f"{label}: {result.status.value}, {result.message}", file=sys.stderr)
                if result.violations:
                    print(*result.violations, sep="\n", file=sys.stderr)
                failed = True
                continue

            for name, actual in coordinates(result.measures).items():
                if not all(
                    fixture_cases.close(got, want, tolerance)
                    for got, want in zip(actual, wanted[name], strict=True)
                ):
                    print(f"{label}: {name} {actual}, expected {wanted[name]}", file=sys.stderr)
                    failed = True
        if sandbox.executions != repeats:
            sys.exit(f"{fixture}: expected {repeats} executions, got {sandbox.executions}")
    if failed:
        return 1
    print(f"{fixture.name}: {repeats} sandbox runs passed and matched the pinned oracle")
    return 0


if __name__ == "__main__":
    sys.exit(main())
