"""Run the frozen single-solid C1 control from the pinned Gym checkout."""

import gzip
import json
from collections.abc import Iterable
from pathlib import Path

from arris_gym.fidelity._agreement import measure_deltas, within_tolerance
from arris_gym.fidelity._oracle import OracleMeasures
from arris_gym.sandbox import Sandbox, Status
from arris_gym.sandbox._target import step_sha256

STEM = "lobed_knob_000072_s20260505"
STEP_SHA = "11c70fff79a6ad6e5aaa7ba43754ffd7cc9d72a519601c6c9023aa0bb334d667"


def find_row(lines: Iterable[str]) -> dict:
    rows = (json.loads(line) for line in lines)
    return next(row for row in rows if row["stem"] == STEM)


def main() -> None:
    fixtures = Path("tests/fixtures/c1")
    with gzip.open(fixtures / "targets.jsonl.gz", "rt", encoding="utf-8") as targets:
        target = find_row(targets)
    with (fixtures / "oracle.jsonl").open(encoding="utf-8") as records:
        oracle = find_row(records)["report"]
    assert oracle["step_sha256"] == target["step_sha256"] == step_sha256(target["step"]) == STEP_SHA
    with Sandbox() as sandbox:
        result = sandbox.read_target(target["step"], timeout=600, memory=512 * 2**20)
    assert result.status is Status.OK, result
    assert result.measures is not None
    expected = OracleMeasures.model_validate(oracle["measures"])
    assert result.measures.solids == expected.solids == 1
    assert result.measures.shells == 1
    deltas = measure_deltas(result.measures, expected)
    assert within_tolerance(deltas), deltas
    print(
        json.dumps(
            {
                "stem": STEM,
                "step_sha256": STEP_SHA,
                "status": result.status.value,
                "measures": result.measures.model_dump(),
                "oracle": expected.model_dump(),
                "oracle_deltas": deltas.model_dump(),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
