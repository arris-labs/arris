"""Exercise the installed loft hook and the audit's failure exits."""

import json
import subprocess
import sys
from contextlib import nullcontext
from math import isclose
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import arris
import arris_gym
from arris_gym import _helical_diagnostic as diagnostic
from arris_gym import cq
from arris_gym.fidelity import OracleReport, program_sha256
from arris_gym.sandbox import Dialect, Status, _body, _program
from replay_audit import audit, replay

BOX = 'import cadquery as cq\nresult = cq.Workplane("XY").box(1, 1, 1)\n'
FAILURES = {
    "build_refusal": ("build", "OpProfileError"),
    "build_timeout": ("build", "timeout"),
    "native_write": ("native_write", "OSError"),
    "native_read": ("native_read", "BodyMagicError"),
    "full_violation": ("full", "FullViolation"),
    "full_unchecked": ("full", "FullUnchecked"),
    "measure": ("measure", "ValueError"),
    "score": ("score", "ValueError"),
    "score_disagreement": ("score", "FidelityDisagreement"),
}


def stock_and_placement():
    # The translated XZ prism is separated from the stock by 3 length units.
    stock = cq.Workplane("XZ", origin=(8, -5, 2)).box(2, 2, 2)
    vertices = [(0, 0), (4, 0), (1, 3)]
    bottom = stock.workplane(offset=4).polyline(vertices).close()
    middle = bottom.workplane(offset=2).polyline(vertices[1:] + vertices[:1]).close()
    upper = middle.workplane(offset=2).polyline(vertices[::-1]).close()
    try:
        upper.loft()
    except cq.UnsupportedApi as error:
        assert str(error) == "Workplane.loft on more than two sections"
    else:
        raise AssertionError("an unselected polygon escaped the stock guard")

    with patch.object(diagnostic, "_active", True):
        solo = upper.loft(combine=False)
        combined = upper.loft()
        repeated = upper.loft(combine=False)
        assert not solo._carried and not solo._visible_wires()
        assert not combined._carried and not combined._visible_wires()
        assert len(upper._carried) + len(upper._visible_wires()) == 3
        assert solo._plane == combined._plane == upper._plane
        a, b, same = (node._solids()[0] for node in (solo, combined, repeated))
        expected_bounds = ((8, -13, 2), (12, -9, 5))
        for measured, expected in zip(
            a.model.bounds(a.body), expected_bounds, strict=True
        ):
            for x, y in zip(measured, expected, strict=True):
                assert isclose(x, y, rel_tol=0, abs_tol=a.model.tolerance * 3)
        assert isclose(a.measure().volume, 24)
        assert isclose(b.measure().volume, 32)
        assert len(a.model.shells(a.body)) == 1
        assert len(b.model.shells(b.body)) == 2
        assert a.measure() == same.measure()
        assert a.model.bounds(a.body) == same.model.bounds(same.body)


def failure_result(name, result):
    if name == "native_write":
        with patch.object(arris.Model, "write_body", side_effect=OSError("injected")):
            frame = _program.classify(BOX, Dialect.CQ)
        assert frame.body is None
        return result.model_copy(
            update={
                "status": frame.status,
                "message": frame.message,
                "body": None,
                "measures": None,
            }
        )
    data = result.body.data
    if name == "native_read":
        data = b""
    mutation = nullcontext()
    if name.startswith("full_"):
        report = SimpleNamespace(
            euler=None,
            ok=name == "full_unchecked",
            violations=("injected violation",) if name == "full_violation" else (),
            unchecked=("injected unchecked row",) if name == "full_unchecked" else (),
        )
        mutation = patch.object(arris.Model, "check", return_value=report)
    elif name == "measure":
        mutation = patch.object(_body, "_measures", side_effect=ValueError("injected"))
    with mutation:
        frame = _body.verdict(data)
    return result.model_copy(
        update={
            "status": frame.status,
            "message": frame.message,
            "measures": frame.measures,
            "violations": frame.violations,
            "body": result.body if frame.status is Status.CHECKER_FAIL else None,
        }
    )


def inject(name, out):
    source = {
        "build_timeout": "while True: pass\n",
        "build_refusal": BOX.replace("box(1,", "box(0,"),
    }.get(name, BOX)
    program = SimpleNamespace(stem=name, text=source)
    # A unit box has these exact measures. Double its reference volume to
    # exercise a genuine Gym score disagreement.
    volume = 2 if name == "score_disagreement" else 1
    oracle = OracleReport.model_validate(
        {
            "status": "ok",
            "message": "",
            "program_sha256": program_sha256(source),
            "step_sha256": "0" * 64,
            "versions": {"cadquery": "2.3.0", "ocp": "7.9.3.0", "python": "3.12.3"},
            "measures": {
                "volume": volume,
                "area": 6,
                "centroid": (0, 0, 0),
                "bounds": ((-0.5000001,) * 3, (0.5000001,) * 3),
                "faces": 6,
                "solids": 1,
            },
        }
    )
    if name.startswith("build_"):
        return replay(
            [program],
            {name: oracle},
            out,
            deadline=0.1 if name == "build_timeout" else 30,
        )
    with arris_gym.Sandbox() as sandbox:
        result = sandbox.run(BOX, dialect="cq")
    assert result.status is Status.OK, result.message
    mutation = nullcontext()
    if name == "score":
        mutation = patch(
            "arris_gym.fidelity.compare", side_effect=ValueError("injected")
        )
    elif name != "score_disagreement":
        result = failure_result(name, result)
    out.mkdir()
    with mutation:
        return int("failure" in audit(program, oracle, result, out))


def main(out):
    stock_and_placement()
    out.mkdir()
    for name, (stage, kind) in FAILURES.items():
        path = out / name
        process = subprocess.run(
            [sys.executable, "-E", "-s", __file__, str(path), name], check=False
        )
        assert process.returncode == 1, (name, process.returncode)
        row = json.loads((path / f"{name}.json").read_text())
        assert row["stem"] == name
        failure = row["failure"]
        assert (failure["stage"], failure["kind"]) == (stage, kind)
        if name == "full_unchecked":
            assert failure["unchecked"] == ["injected unchecked row"]
        if name == "full_violation":
            assert failure["violations"] == ["injected violation"]
    print(f"{len(FAILURES)} failures retained with their stage and type")


if __name__ == "__main__":
    path = Path(sys.argv[1])
    if len(sys.argv) > 2:
        sys.exit(inject(sys.argv[2], path))
    main(path)
