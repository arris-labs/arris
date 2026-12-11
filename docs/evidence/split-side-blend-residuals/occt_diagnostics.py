"""Measure the exact split bodies and prepared blend sizes before STEP.

Run with tools/oracle/.venv/bin/python from the repository root.
"""

import argparse
import importlib.util
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
PREVIOUS = REPO / "tests/fixtures/blend/split-side-fillet-full/occt_diagnostics.py"
spec = importlib.util.spec_from_file_location("split_fillet_diagnostics", PREVIOUS)
diag = importlib.util.module_from_spec(spec)
spec.loader.exec_module(diag)

from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform  # noqa: E402
from OCP.BRepFilletAPI import BRepFilletAPI_MakeChamfer  # noqa: E402
from OCP.gp import gp_Trsf  # noqa: E402
from oracle.step import write  # noqa: E402


def measure(dir_path, amounts, label, nx_cases):
    recipe = diag.load_fixture(dir_path)
    blend = recipe["steps"][-1]
    split = recipe["steps"][-2]
    plane = split["plane"]
    op = blend["op"]
    key = "radius" if op == "fillet" else "distance"
    point = blend["edges"][0]
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    operand, built = diag.build(prefix)
    sides = {side: built[f"{split['name']}.{side}"] for side in ("positive", "negative")}
    selected = "positive" if split.get("side", 1) > 0 else "negative"
    report = {
        "Open CASCADE": diag.occt_version(),
        "sides": {
            name: {"exact_check": diag.checked(shape), "measures": diag.measure(shape, [], 1e-7)}
            for name, shape in sides.items()
        },
        "selected_side": selected,
        "verdicts": {},
    }
    selector = diag.BRepBuilderAPI_MakeVertex(diag.gp_Pnt(*point)).Vertex()
    matches = [
        edge for edge in diag.entities(operand, diag.TopAbs_EDGE, diag.TopoDS.Edge)
        if diag.BRepExtrema_DistShapeShape(edge, selector).Value() <= 1e-7
    ]
    rim, = matches
    if op == "fillet":
        by_name = {step["name"]: step for step in recipe["steps"]}
        # Dec 8 selects the drilled wall. Dec 9 selects the outer wall.
        radius = by_name["bore1" if selected == "positive" else "target"]["radius"]
        cylinder = next(
            surface.Cylinder()
            for face in diag.entities(operand, diag.TopAbs_FACE, diag.TopoDS.Face)
            if (surface := diag.BRepAdaptor_Surface(face)).GetType() == diag.GeomAbs_Cylinder
            and abs(surface.Cylinder().Radius() - radius) < 1e-7
        )
    before = report["sides"][selected]["measures"]
    if nx_cases:
        transform = gp_Trsf()
        transform.SetScale(diag.gp_Pnt(0., 0., 0.), 100.)
        scaled = BRepBuilderAPI_Transform(operand, transform, True).Shape()
    for amount in amounts:
        if nx_cases:
            slug = f"arris-split-residual-{label}-{str(amount).replace('.', 'p')}-x100"
            case = nx_cases / slug
            case.mkdir(parents=True)
            write(scaled, case / "operand.step")
            job = {
                "schema": 1,
                "source": {"part": f"Arris {label} split-side recipe built in Open CASCADE, scaled x100"},
                "op": op,
                key: amount * 100,
                "probe": 0.0001,
                "edges": [[x * 100 for x in point]],
                "together": True,
                "chain": "tangent",
                "accuracy": 1.0,
                "export_tolerance": 0.0001,
            }
            (case / "job.json").write_text(json.dumps(job, indent=2) + "\n")
        if op == "fillet":
            builder = diag.BRepFilletAPI_MakeFillet(operand)
        else:
            builder = BRepFilletAPI_MakeChamfer(operand)
        builder.Add(amount, rim)
        outcome = {"tangent_edges": builder.NbEdges(builder.Contour(rim))}
        report["verdicts"][str(amount)] = outcome
        builder.Build()
        outcome["done"] = builder.IsDone()
        if builder.IsDone():
            shape = builder.Shape()
            outcome["exact_check"] = diag.checked(shape)
            outcome["measures"] = diag.measure(shape, [], 1e-7)
            outcome["changes"] = {
                key: outcome["measures"][key] - before[key] for key in ("volume", "area")
            }
            if op == "fillet":
                outcome["ball_residuals"] = list(diag.residuals(shape, cylinder, plane, amount))
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("sizes", type=float, nargs="+")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--nx-cases", type=Path)
    parser.add_argument("--label")
    args = parser.parse_args()
    if args.nx_cases and not args.label:
        parser.error("--nx-cases needs --label")
    report = measure(args.fixture, args.sizes, args.label, args.nx_cases)
    encoded = json.dumps(report, indent=2) + "\n"
    if args.out:
        args.out.write_text(encoded)
    else:
        sys.stdout.write(encoded)
