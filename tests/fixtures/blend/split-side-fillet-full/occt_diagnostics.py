"""Measure both sides and the fillet verdicts in the pinned Open CASCADE."""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "tools" / "oracle"))

from oracle import occt_version, require_ocp  # noqa: E402

require_ocp()

from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface  # noqa: E402
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex  # noqa: E402
from OCP.BRepCheck import BRepCheck_Analyzer  # noqa: E402
from OCP.BRepClass import BRepClass_FaceClassifier  # noqa: E402
from OCP.BRepExtrema import BRepExtrema_DistShapeShape  # noqa: E402
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet  # noqa: E402
from OCP.BRepLProp import BRepLProp_SLProps  # noqa: E402
from OCP.BRepTools import BRepTools  # noqa: E402
from OCP.GeomAbs import GeomAbs_BSplineSurface, GeomAbs_Cylinder  # noqa: E402
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_IN  # noqa: E402
from OCP.TopExp import TopExp  # noqa: E402
from OCP.TopoDS import TopoDS  # noqa: E402
from OCP.collections import IndexedMap_TopoDS_Shape_TopTools_ShapeMapHasher  # noqa: E402
from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Vec  # noqa: E402

from oracle.fixture import load_fixture  # noqa: E402
from oracle.measure import measure  # noqa: E402
from oracle.recipe import build  # noqa: E402


def entities(shape, kind, cast):
    found = IndexedMap_TopoDS_Shape_TopTools_ShapeMapHasher()
    TopExp.MapShapes_s(shape, kind, found)
    return [cast(found.FindKey(i)) for i in range(1, found.Extent() + 1)]


def checked(shape):
    analyzer = BRepCheck_Analyzer(shape)
    analyzer.SetExactMethod(True)
    return analyzer.IsValid()


def residuals(shape, cylinder, plane, radius):
    """Compare each stripe's ball centre against the original two supports."""
    axis_origin = cylinder.Location()
    axis = gp_Vec(cylinder.Axis().Direction())
    plane_origin = gp_Pnt(*plane["origin"])
    plane_normal = gp_Vec(*plane["normal"])
    grid = 16
    for face in entities(shape, TopAbs_FACE, TopoDS.Face):
        surface = BRepAdaptor_Surface(face)
        if surface.GetType() != GeomAbs_BSplineSurface:
            continue
        u_min, u_max, v_min, v_max = BRepTools.UVBounds_s(face)
        distances = []
        for i in range(grid):
            u = u_min + (u_max - u_min) * (i + 0.5) / grid
            for j in range(grid):
                v = v_min + (v_max - v_min) * (j + 0.5) / grid
                sample = gp_Pnt2d(u, v)
                if BRepClass_FaceClassifier(face, sample, 1e-7).State() != TopAbs_IN:
                    continue
                props = BRepLProp_SLProps(surface, u, v, 1, 1e-7)
                if not props.IsNormalDefined():
                    continue
                candidates = []
                normal = gp_Vec(props.Normal())
                for sign in (-1, 1):
                    centre = props.Value().Translated(normal.Multiplied(sign * radius))
                    cap = abs(gp_Vec(plane_origin, centre).Dot(plane_normal))
                    wall = abs(gp_Vec(axis_origin, centre).Crossed(axis).Magnitude() - cylinder.Radius())
                    candidates.append((abs(cap - radius), abs(wall - radius)))
                distances.append(min(candidates, key=max))
        yield {
            "samples": len(distances),
            "split_plane_max": max(cap for cap, _ in distances),
            "wall_max": max(wall for _, wall in distances),
        }


def inspect(directory, extra_radii=()):
    recipe = load_fixture(directory)
    fillet = recipe["steps"][-1]
    split = recipe["steps"][-2]
    prefix = {**recipe, "steps": recipe["steps"][:-1], "result": split["name"]}
    side, steps = build(prefix)
    cylinder = next(
        surface.Cylinder()
        for face in entities(side, TopAbs_FACE, TopoDS.Face)
        if (surface := BRepAdaptor_Surface(face)).GetType() == GeomAbs_Cylinder
    )
    selector = BRepBuilderAPI_MakeVertex(gp_Pnt(*fillet["edges"][0])).Vertex()
    matches = [
        edge for edge in entities(side, TopAbs_EDGE, TopoDS.Edge)
        if BRepExtrema_DistShapeShape(edge, selector).Value() <= 1e-7
    ]
    (rim,) = matches
    curve = BRepAdaptor_Curve(rim)
    outcome = {
        "positive_exact_check": checked(side),
        "negative_exact_check": checked(steps[f"{split['name']}.negative"]),
        "operand": measure(side, [], 1e-7),
        "rim": {
            "orientation": rim.Orientation().name,
            "range": [curve.FirstParameter(), curve.LastParameter()],
        },
        "results": {},
    }
    for radius in (fillet["radius"], *extra_radii):
        builder = BRepFilletAPI_MakeFillet(side)
        builder.Add(radius, rim)
        contour = builder.Contour(rim)
        count = builder.NbEdges(contour)
        builder.Build()
        result = {"done": builder.IsDone(), "contour_edges": count}
        if builder.IsDone():
            shape = builder.Shape()
            result["exact_check"] = checked(shape)
            result["measures"] = measure(shape, [], 1e-7)
            result["ball_residuals"] = list(residuals(shape, cylinder, split["plane"], radius))
        outcome["results"][str(radius)] = result
    return outcome


if __name__ == "__main__":
    print(json.dumps({
        "occt": occt_version(),
        "dec10": inspect(HERE, extra_radii=(0.05,)),
        "dec07": inspect(HERE.parents[1] / "regression" / "split-cap-fillet-seam-undecided"),
    }, indent=2))
