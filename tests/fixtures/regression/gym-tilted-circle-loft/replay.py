"""Reproduce the two- and three-circle Venturi loft reports."""

import argparse
import json
from pathlib import Path

FIXTURE = Path(__file__).resolve().parent
RECIPE = json.loads((FIXTURE / "sections.json").read_text())
CANDIDATES = (("two-circle", 2, False), ("three-default", 3, False), ("three-explicit", 3, True))
BODY_DIGESTS = {
    "two-circle": "aab4f38f13935451dac75d6731a4afd8649c1df89127da23d4aee27d5daa79d8",
    "three-default": "a34bb5641960dda0d8eee5127eb61487f202a94ce485372f46d90d0493f6ca69",
    "three-explicit": "8311e3ed7fbb5359f61fd14ad79ee374e3d08241d488847d1b9b45c7dc5100d8",
}


def candidate_program(count, explicit=False):
    sections = RECIPE["sections"][:count]
    parameters = tuple(RECIPE["section_parameters"]) if explicit else None
    return f"""from arris import Model
from arris.build import Sketch, Workplane

sections = {sections!r}
profiles = [
    Workplane.of(origin, normal, x_axis=(-normal[1], normal[0], 0)).circle(radius)
    for origin, normal, radius in sections
]
result = Sketch.loft(profiles, kind="smooth", model=Model(), section_parameters={parameters!r})
"""


def oracle_program(count):
    sections = RECIPE["sections"][:count]
    return f"""import cadquery as cq

sections = {sections!r}
wires = [
    cq.Workplane(cq.Plane(origin=origin, normal=normal)).circle(radius).val()
    for origin, normal, radius in sections
]
result = cq.Solid.makeLoft(wires)
"""


def write_json(path, obj):
    path.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")


def replay_oracle(capture):
    from worker import run_program

    reports = {}
    for count, name in [(2, "two-circle"), (3, "three-circle")]:
        program = oracle_program(count)
        (capture / f"{name}-oracle.py").write_text(program)
        report = run_program(program)
        assert report["status"] == "ok", report
        step = report.pop("step_text")
        (capture / f"{name}-oracle.step").write_text(step)
        data = step[step.index("DATA;") :]
        (capture / f"{name}-oracle-step-data").write_bytes(data.encode("ascii"))
        reports[name] = report
    write_json(capture / "oracle.json", reports)


def replay_workers(capture):
    from arris_gym import run

    oracle = json.loads((FIXTURE / "expected.json").read_text())
    rows = {}
    for name, count, explicit in CANDIDATES:
        program = candidate_program(count, explicit)
        (capture / f"{name}.py").write_text(program)
        result = run(program, dialect="arris", timeout=5.0)
        assert result.status.value == "ok" and result.body is not None, result
        assert result.body.sha256 == BODY_DIGESTS[name], (name, result.body.sha256)
        assert result.measures is not None
        assert (result.measures.solids, result.measures.shells, result.measures.genus) == (1, 1, 0)
        (capture / f"{name}.body").write_bytes(result.body.data)
        rows[name] = result.model_dump(mode="json", exclude={"body"})
        rows[name]["body_sha256"] = result.body.sha256
        oracle_name = "two-circle" if count == 2 else "three-circle"
        assert result.measures.bounds is not None
        gap = max(
            abs(actual - expected)
            for corner, reference in zip(
                result.measures.bounds, oracle[oracle_name]["measures"]["bounds"], strict=True
            )
            for actual, expected in zip(corner, reference, strict=True)
        )
        rows[name]["max_padded_bounds_gap"] = gap
        if count == 2 or explicit:
            assert gap <= 1e-6, (name, gap)
    result = run((FIXTURE / "frozen-prediction.py").read_text(), dialect="cq", timeout=5.0)
    assert result.status.value == "unsupported_api" and result.message == "Solid.makeLoft"
    rows["frozen-prediction"] = result.model_dump(mode="json", exclude={"body"})
    write_json(capture / "workers.json", rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", choices=["oracle", "workers"])
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    args.capture.mkdir(parents=True, exist_ok=True)
    {"oracle": replay_oracle, "workers": replay_workers}[args.runner](args.capture)
