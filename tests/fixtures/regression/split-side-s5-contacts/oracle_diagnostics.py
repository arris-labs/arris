"""Measure the in-memory Open CASCADE fillet and replay the recorded NX data."""

import json
from pathlib import Path

from OCP.BRepAdaptor import BRepAdaptor_Surface
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepClass import BRepClass_FaceClassifier
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepLProp import BRepLProp_SLProps
from OCP.BRepTools import BRepTools
from OCP.GeomAbs import GeomAbs_Cylinder, GeomAbs_Plane
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_IN
from OCP.TopExp import TopExp
from OCP.TopoDS import TopoDS
from OCP.collections import IndexedMap_TopoDS_Shape_TopTools_ShapeMapHasher
from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Vec

from oracle import occt_version
from oracle.fixture import load_fixture
from oracle.measure import measure
from oracle.recipe import build, probes

HERE = Path(__file__).resolve().parent
RADIUS = 0.05
TOLERANCE = 1e-7
GRID = 16


def entities(shape, kind, cast):
    found = IndexedMap_TopoDS_Shape_TopTools_ShapeMapHasher()
    TopExp.MapShapes_s(shape, kind, found)
    return [cast(found.FindKey(i)) for i in range(1, found.Extent() + 1)]


def checked(shape):
    analyzer = BRepCheck_Analyzer(shape)
    analyzer.SetExactMethod(True)
    return analyzer.IsValid()


def support_residual(support, centre):
    if support.GetType() == GeomAbs_Plane:
        distance = support.Plane().Distance(centre)
    else:
        assert support.GetType() == GeomAbs_Cylinder
        cylinder = support.Cylinder()
        axial = gp_Vec(cylinder.Location(), centre)
        radial = axial.Crossed(gp_Vec(cylinder.Axis().Direction())).Magnitude()
        distance = abs(radial - cylinder.Radius())
    return abs(distance - RADIUS)


def sample_stripe(stripe, supports):
    surface = BRepAdaptor_Surface(stripe)
    u0, u1, v0, v1 = BRepTools.UVBounds_s(stripe)
    classifier = BRepClass_FaceClassifier()
    distances = []
    for i in range(GRID):
        u = u0 + (u1 - u0) * (i + 0.5) / GRID
        for j in range(GRID):
            v = v0 + (v1 - v0) * (j + 0.5) / GRID
            classifier.Perform(stripe, gp_Pnt2d(u, v), TOLERANCE)
            if classifier.State() != TopAbs_IN:
                continue
            props = BRepLProp_SLProps(surface, u, v, 1, TOLERANCE)
            assert props.IsNormalDefined()
            normal = gp_Vec(props.Normal())
            candidates = []
            for sign in (-1, 1):
                centre = props.Value().Translated(normal.Multiplied(sign * RADIUS))
                candidates.append([support_residual(s, centre) for s in supports])
            distances.append(min(candidates, key=max))
    return {
        "surface": surface.GetType().name,
        "supports": [support.GetType().name for support in supports],
        "samples": len(distances),
        "max_residuals": [max(column) for column in zip(*distances)],
    }


def delta(operand, result, scale=1):
    return {
        "volume": (result["volume"] - operand["volume"]) / scale ** 3,
        "area": (result["area"] - operand["area"]) / scale ** 2,
        "centroid": [(b - a) / scale for a, b in zip(operand["centroid"], result["centroid"])],
    }


def inspect_occt():
    recipe = load_fixture(HERE)
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": "side"}
    side, steps = build(prefix)
    fillet = recipe["steps"][-1]
    assert fillet["radius"] == RADIUS
    selector = BRepBuilderAPI_MakeVertex(gp_Pnt(*fillet["edges"][0])).Vertex()
    (rim,) = (
        edge for edge in entities(side, TopAbs_EDGE, TopoDS.Edge)
        if BRepExtrema_DistShapeShape(edge, selector).Value() <= TOLERANCE
    )
    builder = BRepFilletAPI_MakeFillet(side)
    builder.Add(RADIUS, rim)
    contour = builder.Contour(rim)
    builder.Build()
    assert builder.IsDone()
    result = builder.Shape()
    stripes = []
    for i in range(1, builder.NbEdges(contour) + 1):
        edge = builder.Edge(contour, i)
        (stripe,) = builder.Generated(edge)
        supports = [
            BRepAdaptor_Surface(face)
            for face in entities(side, TopAbs_FACE, TopoDS.Face)
            if any(edge.IsSame(other) for other in entities(face, TopAbs_EDGE, TopoDS.Edge))
        ]
        assert len(supports) == 2
        stripes.append(sample_stripe(TopoDS.Face(stripe), supports))
    operand = measure(side, [], TOLERANCE)
    built = measure(result, probes(recipe), TOLERANCE)
    return {
        "version": occt_version(),
        "positive_exact_check": checked(side),
        "negative_exact_check": checked(steps["side.negative"]),
        "result_exact_check": checked(result),
        "operand": operand,
        "result": built,
        "delta": delta(operand, built),
        "stripes": stripes,
    }


def inspect_nx():
    capture = HERE / "nx-capture"
    job = json.loads((capture / "job.json").read_text())
    record = json.loads((capture / "nx.json").read_text())
    scale = job["radius"] / RADIUS
    operand = record["import"]
    built = record["result"]
    assert record["verdict"] == "builds"
    assert record["edges_found"] == [1]
    assert operand["solid"] and built["solid"]
    assert operand["accuracy"] == built["accuracy"] == 1.0

    def unscaled(body):
        return {
            "faces": body["faces"],
            "edges": body["edges"],
            "volume": body["volume"] / scale ** 3,
            "area": body["area"] / scale ** 2,
            "centroid": [i / scale for i in body["centroid"]],
        }

    residual = record["ball_residual"]
    assert residual["grid"] == GRID and residual["radius"] == job["radius"]
    return {
        **record["nx"],
        "edges_chained": record["edges_chained"],
        "operand": unscaled(operand),
        "result": unscaled(built),
        "delta": delta(operand, built, scale),
        "stripes": [
            {
                "surface": face["surface"],
                "samples": face["samples"],
                "split_plane_max": face["plane"]["max"] / scale,
                "other_support_max": face["other"]["max"] / scale,
            }
            for face in residual["faces"]
        ],
    }


if __name__ == "__main__":
    print(json.dumps({"occt": inspect_occt(), "nx": inspect_nx()}, indent=2))
