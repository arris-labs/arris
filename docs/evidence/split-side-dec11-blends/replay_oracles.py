"""Measure the Dec 11 recipes in Open CASCADE and prepare native NX cases."""

import argparse
import importlib.util
import json
from pathlib import Path
import sys

from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.BRepFilletAPI import BRepFilletAPI_MakeChamfer, BRepFilletAPI_MakeFillet
from OCP.GeomAbs import GeomAbs_BSplineSurface
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt, gp_Trsf

from oracle import occt_version
from oracle.fixture import load_fixture
from oracle.measure import measure
from oracle.recipe import _edge_at, build, probes
from oracle.step import read, write

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
TOLERANCE = 1e-7
SCALE = 100

# Use the same trimmed-grid and normal-section samplers as the earlier replays.
spec = importlib.util.spec_from_file_location(
    "ball", REPO / "tests/fixtures/blend/split-side-s5-contacts/oracle_diagnostics.py"
)
ball = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ball)
sys.path.insert(0, str(HERE.parent / "split-side-blend-residuals"))
from chord_residuals import chord_errors  # noqa: E402


def measure_body(shape, points, manifold=True):
    return {"exact_check": ball.checked(shape), "measures": measure(shape, points, TOLERANCE, manifold=manifold)}


def fillet_residuals(operand, builder, contour, size):
    # The shared sampler is otherwise fixed to the Dec 9 nominal radius.
    ball.RADIUS = size
    report = []
    faces = ball.entities(operand, TopAbs_FACE, TopoDS.Face)
    for index in range(1, builder.NbEdges(contour) + 1):
        edge = builder.Edge(contour, index)
        supports = [
            BRepAdaptor_Surface(face)
            for face in faces
            if any(edge.IsSame(other) for other in ball.entities(face, TopAbs_EDGE, TopoDS.Edge))
        ]
        for stripe in builder.Generated(edge):
            report.append(ball.sample_stripe(TopoDS.Face(stripe), supports))
    return report


def nx_job(directory, slug, operand, op, size, selector, source):
    case = directory / slug
    case.mkdir(parents=True, exist_ok=True)
    transform = gp_Trsf()
    transform.SetScale(gp_Pnt(), SCALE)
    write(BRepBuilderAPI_Transform(operand, transform, True).Shape(), case / "operand.step")
    job = {
        "schema": 1,
        "source": {"part": f"{source} Open CASCADE recipe, scaled x100"},
        "op": op,
        ("radius" if op == "fillet" else "distance"): size * SCALE,
        "probe": 0.0001,
        "edges": [[x * SCALE for x in selector]],
        "together": True,
        "chain": "tangent",
        "accuracy": 1.0,
        "export_tolerance": 0.0001,
    }
    if op == "fillet":
        job["ball_residual"] = 16
    (case / "job.json").write_text(json.dumps(job, indent=2) + "\n")


def replay(fixture, nx_directory):
    recipe = load_fixture(fixture)
    split, blend = recipe["steps"][-2:]
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    side, steps = build(prefix)
    points = probes(recipe)
    manifold = not recipe.get("analytic", {}).get("occt_odd_euler")
    positive = measure_body(steps[f"{split['name']}.positive"], points, manifold)
    negative = measure_body(steps[f"{split['name']}.negative"], points, manifold)
    selector, = blend["edges"]
    rim = _edge_at(side, selector, TOLERANCE)
    op = blend["op"]
    variants = {"default": recipe["params"], **recipe["variants"]}
    outcomes = {}
    for variant, params in variants.items():
        size = params["size"]
        if nx_directory:
            slug = f"{fixture.name}-{variant}"
            source = f"Dec 11 {slug} positive-side" if slug.startswith("split-side-dec11") else slug
            nx_job(nx_directory, slug, side, op, size, selector, source)
        builder = (BRepFilletAPI_MakeFillet if op == "fillet" else BRepFilletAPI_MakeChamfer)(side)
        builder.Add(size, rim)
        contour = builder.Contour(rim)
        outcome = {"size": size, "tangent_edges": builder.NbEdges(contour)}
        outcomes[variant] = outcome
        try:
            builder.Build()
            if not builder.IsDone():
                raise RuntimeError(f"Open CASCADE {op} did not finish")
        except Exception as error:
            outcome["build_failure"] = str(error)
            continue
        result = builder.Shape()
        outcome.update(measure_body(result, points, manifold))
        operand = positive if split.get("side", 1) > 0 else negative
        outcome["change"] = {
            key: outcome["measures"][key] - operand["measures"][key]
            for key in ("volume", "area")
        }
        try:
            outcome["local_residuals"] = (
                fillet_residuals(side, builder, contour, size)
                if op == "fillet"
                else chord_errors(result, BRepAdaptor_Curve(rim), split["plane"], size)
            )
        except (ValueError, RuntimeError) as error:
            outcome["residual_failure"] = str(error)
    return {
        "version": occt_version(),
        "probe_tolerance": TOLERANCE,
        "positive": positive,
        "negative": negative,
        "variants": outcomes,
    }


def replay_nx(fixture, case):
    recipe = load_fixture(fixture)
    split, blend = recipe["steps"][-2:]
    job = json.loads((case / "job.json").read_text())
    record = json.loads((case / "nx.json").read_text())
    size = job["radius" if blend["op"] == "fillet" else "distance"] / SCALE

    def unscaled(body):
        if body is None:
            return None
        return {
            "solid": body["solid"],
            "accuracy": body["accuracy"],
            "faces": body["faces"],
            "edges": body["edges"],
            "volume": body["volume"] / SCALE ** 3,
            "area": body["area"] / SCALE ** 2,
            "centroid": [x / SCALE for x in body["centroid"]],
        }

    output = {
        "source": record["nx"],
        "size": size,
        "scale": SCALE,
        "verdict": record["verdict"],
        "why": record["why"],
        "edges_found": record["edges_found"],
        "edges_chained": record.get("edges_chained"),
        "operand": unscaled(record["import"]),
        "result": unscaled(record["result"]),
    }
    if record["result"] is None:
        return output

    output["change"] = {
        "volume": (record["result"]["volume"] - record["import"]["volume"]) / SCALE ** 3,
        "area": (record["result"]["area"] - record["import"]["area"]) / SCALE ** 2,
    }
    if native := record.get("ball_residual"):
        residuals = []
        for face in native["faces"]:
            if "split_plane_max" in face:
                # The support-specific sampler reports in fixture units.
                plane, wall = face["split_plane_max"], face["wall_max"]
            else:
                plane = face["plane"]["max"] / SCALE
                wall = face["other"]["max"] / SCALE
            residuals.append({
                "samples": face["samples"],
                "split_plane_max": plane,
                "other_support_max": wall,
            })
        output["native_ball_residuals"] = residuals
    result_file = case / "result.step"
    if not result_file.exists():
        return output
    transform = gp_Trsf()
    transform.SetScale(gp_Pnt(), 1 / SCALE)
    result = BRepBuilderAPI_Transform(read(result_file), transform, True).Shape()
    output["step_read_back"] = measure_body(
        result, probes(recipe), not recipe.get("analytic", {}).get("occt_odd_euler")
    )

    # The NX STEP is useful for local chord diagnostics and when the native
    # ball sampler cannot identify the one cap common to the whole feature.
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    side, _ = build(prefix)
    selector, = blend["edges"]
    rim = _edge_at(side, selector, TOLERANCE)
    try:
        if blend["op"] == "chamfer":
            residuals = chord_errors(result, BRepAdaptor_Curve(rim), split["plane"], size)
        else:
            supports = [
                BRepAdaptor_Surface(face)
                for face in ball.entities(side, TopAbs_FACE, TopoDS.Face)
                if any(rim.IsSame(edge) for edge in ball.entities(face, TopAbs_EDGE, TopoDS.Edge))
            ]
            ball.RADIUS = size
            residuals = [
                ball.sample_stripe(face, supports)
                for face in ball.entities(result, TopAbs_FACE, TopoDS.Face)
                if BRepAdaptor_Surface(face).GetType() == GeomAbs_BSplineSurface
            ]
        output["step_local_residuals"] = residuals
    except (ValueError, RuntimeError) as error:
        output["step_residual_failure"] = str(error)
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("--nx-directory", type=Path)
    parser.add_argument("--nx-case", type=Path)
    args = parser.parse_args()
    evidence = (
        replay_nx(args.fixture, args.nx_case)
        if args.nx_case
        else replay(args.fixture, args.nx_directory)
    )
    print(json.dumps(evidence, indent=2))
