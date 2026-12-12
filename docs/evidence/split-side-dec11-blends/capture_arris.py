"""Write the Dec 11 reports from the exact direct replay captures."""

import argparse
import json
import math
from pathlib import Path

CASES = (
    ("3-72", "fillet", 0.025),
    ("0-96", "chamfer", 0.022),
    ("2-12", "fillet", None),
)


def report(directory):
    data = json.loads((directory / "arris.json").read_text())
    data["full"] = {
        file.stem: file.read_text().splitlines()
        for file in sorted(directory.glob("*.txt"))
        if file.stem in ("positive", "negative", "result")
    }
    return data


def chamfer_fold(capture, fixture):
    from OCP.BRepAdaptor import BRepAdaptor_Curve
    from oracle.fixture import load_fixture
    from oracle.recipe import _edge_at, build
    from oracle.step import read
    from replay_oracles import TOLERANCE, chord_errors

    recipe = load_fixture(fixture)
    split, blend = recipe["steps"][-2:]
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    side, _ = build(prefix)
    selector, = blend["edges"]
    occt = json.loads((fixture / "occt.json").read_text())["variants"]
    rim = BRepAdaptor_Curve(_edge_at(side, selector, TOLERANCE))
    evidence = {}
    for label, size, variant in (
        ("0-96", 0.05, None),
        ("0-96-above-fold-limit", 0.0231, None),
        ("0-96-below-fold-limit", 0.0228, "near_limit"),
        ("0-96-control", 0.022, "default"),
    ):
        directory = capture / "current" / label
        data = {"size": size, **report(directory)}
        evidence[label] = data
        result = data["blend"]
        if variant is None:
            assert result == {
                "error": "BlendTooLarge",
                "entities": ["e47", "f32"],
                "model_unchanged": True,
            }
            continue
        expected = occt[variant]
        assert expected["exact_check"]
        for key in ("area", "volume"):
            assert abs(result["change"][key] - expected["change"][key]) < TOLERANCE
        centroid_gap = math.dist(result["built"]["centroid"], expected["measures"]["centroid"])
        assert centroid_gap < TOLERANCE
        residuals = chord_errors(read(directory / "result.step"), rim, split["plane"], size)
        assert all(record["max"] < TOLERANCE for record in residuals.values())
        data["step_contact_residuals"] = residuals
    return evidence


def check_seam(capture, fixture):
    replay = report(capture / "current" / "2-12")
    saved = json.loads((fixture / "arris.json").read_text())["initial_983fbe84"]
    assert replay == saved
    measured = json.loads((fixture / "nx/initial-bore-residuals/summary.json").read_text())
    transferred = json.loads((fixture / "nx/default-measure/summary.json").read_text())
    step = transferred["step_read_back"]
    assert step["exact_check"]
    assert {p["label"]: p["class"] for p in step["measures"]["probes"]} == (
        replay["blend"]["built"]["probes"]
    )
    tolerance = 1e-7
    for key in ("volume", "area"):
        gap = abs(replay["blend"]["change"][key] - measured["change"][key])
        assert gap < tolerance, (key, gap)
        print(f"in-memory {key} change gap to NX {gap:.9e}")
    gap = math.dist(replay["blend"]["built"]["centroid"], measured["result"]["centroid"])
    assert gap < tolerance
    print(f"result centroid gap to NX {gap:.9e}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("fixtures", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--chamfer-fold", action="store_true")
    group.add_argument("--seam", action="store_true")
    args = parser.parse_args()
    if args.chamfer_fold:
        fixture = args.fixtures / "blend" / "split-side-dec11-chamfer-0-96"
        evidence = chamfer_fold(args.capture, fixture)
        (fixture / "arris-fold.json").write_text(json.dumps(evidence, indent=2) + "\n")
        raise SystemExit(0)
    if args.seam:
        fixture = args.fixtures / "blend" / "split-side-dec11-fillet-2-12"
        check_seam(args.capture, fixture)
        raise SystemExit(0)
    for chunk, operation, size in CASES:
        evidence = {
            "historical_af8a24ec": report(args.capture / "historical" / chunk),
            "initial_983fbe84": report(args.capture / "current" / chunk),
        }
        if size is not None:
            evidence["initial_983fbe84_control"] = {
                "size": size,
                **report(args.capture / "current" / f"{chunk}-control"),
            }
        slug = f"split-side-dec11-{operation}-{chunk}"
        path, = args.fixtures.glob(f"*/{slug}/arris.json")
        path.write_text(json.dumps(evidence, indent=2) + "\n")
