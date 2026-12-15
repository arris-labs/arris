"""Measure both split sides and the fillet in OCCT, and prepare the native NX job."""

import argparse
import gzip
import json
from pathlib import Path
import sys
from tempfile import NamedTemporaryFile

from OCP.BRepAdaptor import BRepAdaptor_Surface
from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.GeomAbs import GeomAbs_Cylinder, GeomAbs_Plane
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt, gp_Trsf

from oracle import occt_version
from oracle.fixture import load_fixture
from oracle.recipe import _edge_at, build, probes
from oracle.step import read

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "split-side-dec11-blends"))
from replay_oracles import (  # noqa: E402
    SCALE,
    TOLERANCE,
    ball,
    fillet_residuals,
    measure_body,
    nx_job,
)


def support(surface):
    kind = surface.GetType()
    if kind == GeomAbs_Plane:
        plane = surface.Plane()
        return {
            "type": "plane",
            "point": list(plane.Location().Coord()),
            "normal": list(plane.Axis().Direction().Coord()),
        }
    if kind == GeomAbs_Cylinder:
        cylinder = surface.Cylinder()
        return {
            "type": "cylinder",
            "point": list(cylinder.Location().Coord()),
            "axis": list(cylinder.Axis().Direction().Coord()),
            "radius": cylinder.Radius(),
        }
    raise ValueError(f"unhandled fillet support {kind}")


def contour_supports(side, builder, contour):
    faces = ball.entities(side, TopAbs_FACE, TopoDS.Face)
    runs = []
    for index in range(1, builder.NbEdges(contour) + 1):
        edge = builder.Edge(contour, index)
        surfaces = [
            support(BRepAdaptor_Surface(face))
            for face in faces
            if any(edge.IsSame(other) for other in ball.entities(face, TopAbs_EDGE, TopoDS.Edge))
        ]
        if len(surfaces) != 2:
            raise ValueError(f"found {len(surfaces)} supports for contour edge {index}")
        if surfaces not in runs and surfaces[::-1] not in runs:
            runs.append(surfaces)
    return runs


def replay(directory, nx_directory):
    recipe = load_fixture(directory)
    split, blend = recipe["steps"][-2:]
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    side, steps = build(prefix)
    points = probes(recipe)
    halves = {
        name: measure_body(steps[f"{split['name']}.{name}"], points)
        for name in ("positive", "negative")
    }
    side_name = "positive" if split["side"] > 0 else "negative"
    selector, = blend["edges"]
    size = recipe["params"]["size"]
    data = {
        "version": occt_version(),
        "probe_tolerance": TOLERANCE,
        "halves": halves,
        "side": side_name,
        "size": size,
    }
    rim = _edge_at(side, selector, TOLERANCE)
    builder = BRepFilletAPI_MakeFillet(side)
    builder.Add(size, rim)
    contour = builder.Contour(rim)
    data["tangent_edges"] = builder.NbEdges(contour)
    data["contour_supports"] = contour_supports(side, builder, contour)
    if nx_directory:
        nx_job(nx_directory, directory.name, side, "fillet", size, selector)
        job_file = nx_directory / directory.name / "job.json"
        job = json.loads(job_file.read_text())
        job["source"]["part"] = f"{directory.name} {side_name}-side Open CASCADE recipe, scaled x100"
        job["contour_supports"] = data["contour_supports"]
        job_file.write_text(json.dumps(job, indent=2) + "\n")
    try:
        builder.Build()
        if not builder.IsDone():
            raise RuntimeError("Open CASCADE fillet did not finish")
    except Exception as error:
        data["build_failure"] = str(error)
        return data
    data["result"] = measure_body(builder.Shape(), points)
    operand = halves[side_name]["measures"]
    data["change"] = {
        key: data["result"]["measures"][key] - operand[key] for key in ("volume", "area")
    }
    try:
        data["local_residuals"] = fillet_residuals(side, builder, contour, size)
    except (ValueError, RuntimeError) as error:
        data["residual_failure"] = str(error)
    return data


def nx_summary(directory, case):
    record = json.loads((case / "nx.json").read_text())
    report = {
        "source": record["nx"],
        "verdict": record["verdict"],
        "why": record["why"],
        "edges_found": record["edges_found"],
        "edges_chained": record.get("edges_chained"),
        "scale": SCALE,
    }
    if record["result"]:
        report["change"] = {
            key: (record["result"][key] - record["import"][key]) / SCALE ** exponent
            for key, exponent in (("volume", 3), ("area", 2))
        }
    if native := record.get("ball_residual"):
        report["native_ball_residuals"] = [
            {
                "samples": face["samples"],
                "support_pair": face["support_pair"],
                "max_residuals": [gap / SCALE for gap in face["max_residuals"]],
            }
            for face in native["faces"]
        ]
    result = case / "result.step"
    archived = case / "result.step.gz"
    if result.exists() or archived.exists():
        scale = gp_Trsf()
        scale.SetScale(gp_Pnt(), 1 / SCALE)
        if result.exists():
            shape = read(result)
        else:
            with NamedTemporaryFile(suffix=".step") as unpacked:
                unpacked.write(gzip.decompress(archived.read_bytes()))
                unpacked.flush()
                shape = read(Path(unpacked.name))
        transferred = BRepBuilderAPI_Transform(shape, scale, True).Shape()
        report["step_read_back"] = measure_body(transferred, probes(load_fixture(directory)))
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--nx-directory", type=Path)
    group.add_argument("--nx-case", type=Path)
    args = parser.parse_args()
    evidence = (
        nx_summary(args.fixture, args.nx_case)
        if args.nx_case
        else replay(args.fixture, args.nx_directory)
    )
    print(json.dumps(evidence, indent=2))
