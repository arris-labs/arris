"""Compare the Dec 1 control's contact chords in 200 normal sections."""

import argparse
import json
from pathlib import Path

from OCP.BRep import BRep_Tool
from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.BRepFilletAPI import BRepFilletAPI_MakeChamfer
from OCP.Geom import Geom_Plane, Geom_TrimmedCurve
from OCP.GeomAPI import GeomAPI_IntCS
from OCP.GeomAbs import GeomAbs_BSplineSurface, GeomAbs_Cylinder, GeomAbs_Plane
from OCP.gp import gp_Dir, gp_Pln, gp_Pnt, gp_Trsf, gp_Vec

from occt_diagnostics import diag
from oracle.step import read

SAMPLES = 200
PROBE = 1e-7


def rim_of(shape, point, scale=1):
    vertex = diag.BRepBuilderAPI_MakeVertex(gp_Pnt(*(scale * x for x in point))).Vertex()
    rim, = (
        edge
        for edge in diag.entities(shape, diag.TopAbs_EDGE, diag.TopoDS.Edge)
        if diag.BRepExtrema_DistShapeShape(edge, vertex).Value() <= scale * PROBE
    )
    return rim


def scaled_chamfer(operand, selector, distance, scale):
    def transform(shape, factor):
        scaling = gp_Trsf()
        scaling.SetScale(gp_Pnt(), factor)
        return BRepBuilderAPI_Transform(shape, scaling, True).Shape()

    scaled = transform(operand, scale)
    builder = BRepFilletAPI_MakeChamfer(scaled)
    builder.Add(scale * distance, rim_of(scaled, selector, scale))
    builder.Build()
    if not builder.IsDone():
        raise ValueError(f"Open CASCADE did not build the {scale}× control")
    return transform(builder.Shape(), 1 / scale)


def contacts(shape, plane):
    origin = gp_Pnt(*plane["origin"])
    normal = gp_Dir(*plane["normal"])
    faces = diag.entities(shape, diag.TopAbs_FACE, diag.TopoDS.Face)
    stripe, = (
        face for face in faces if BRepAdaptor_Surface(face).GetType() == GeomAbs_BSplineSurface
    )
    edges = diag.entities(stripe, diag.TopAbs_EDGE, diag.TopoDS.Edge)
    supports = {"cap": [], "wall": []}
    for face in faces:
        surface = BRepAdaptor_Surface(face)
        kind = surface.GetType()
        if kind == GeomAbs_Cylinder:
            name = "wall"
        elif kind == GeomAbs_Plane and abs(
            gp_Vec(origin, surface.Plane().Location()).Dot(gp_Vec(normal))
        ) < PROBE:
            name = "cap"
        else:
            continue
        for candidate in diag.entities(face, diag.TopAbs_EDGE, diag.TopoDS.Edge):
            supports[name].extend(edge for edge in edges if edge.IsSame(candidate))
    result = {}
    for name, (edge,) in supports.items():
        curve = BRepAdaptor_Curve(edge)
        result[name] = Geom_TrimmedCurve(
            BRep_Tool.Curve_s(edge, 0.0, 0.0), curve.FirstParameter(), curve.LastParameter()
        )
    return result


def chord_errors(shape, rim, plane, distance):
    trim = contacts(shape, plane)
    errors = {name: [] for name in trim}
    start, stop = rim.FirstParameter(), rim.LastParameter()
    for index in range(SAMPLES):
        # Sample midpoints over the middle 95% of the original rim.
        parameter = start + (stop - start) * (0.025 + 0.95 * (index + 0.5) / SAMPLES)
        point, tangent = gp_Pnt(), gp_Vec()
        rim.D1(parameter, point, tangent)
        section = Geom_Plane(gp_Pln(point, gp_Dir(tangent)))
        for name, contact in trim.items():
            hits = GeomAPI_IntCS(contact, section)
            if not hits.IsDone() or not hits.NbPoints():
                raise ValueError(f"{name} contact misses the normal section at {parameter}")
            chord = min(point.Distance(hits.Point(hit)) for hit in range(1, hits.NbPoints() + 1))
            errors[name].append(abs(chord - distance))
    return {name: {"samples": len(error), "max": max(error)} for name, error in errors.items()}


def report(fixture, step_path):
    blend = fixture["steps"][-1]
    selector, = blend["edges"]
    distance = blend["distance"]
    plane = fixture["steps"][-2]["plane"]
    ordinary = {**fixture, "steps": [*fixture["steps"][:-1], dict(blend)]}
    ordinary["steps"][-1].pop("oracle_approximation")
    default, steps = diag.build(ordinary)
    operand = steps[blend["of"]]
    rim = BRepAdaptor_Curve(rim_of(operand, selector))
    refined, _ = diag.build(fixture)
    arris = read(step_path)
    arris_measures = diag.measure(arris, [], PROBE)
    values = {"Arris STEP": {"chords": chord_errors(arris, rim, plane, distance)}}
    for name, shape in (
        ("Open CASCADE", default),
        ("Open CASCADE refined", refined),
        ("Open CASCADE scaled x100", scaled_chamfer(operand, selector, distance, 100)),
    ):
        measures = diag.measure(shape, [], PROBE)
        inertia = measures["inertia"]
        scale = max(abs(value) for row in inertia for value in row)
        inertia_gap = max(
            abs(actual - expected)
            for actual_row, expected_row in zip(arris_measures["inertia"], inertia)
            for actual, expected in zip(actual_row, expected_row)
        )
        values[name] = {
            "exact_brep_check": diag.checked(shape),
            "chords": chord_errors(shape, rim, plane, distance),
            "relative_volume_gap_vs_arris_step": (
                abs(arris_measures["volume"] - measures["volume"]) / abs(measures["volume"])
            ),
            "tensor_normalized_inertia_gap_vs_arris_step": inertia_gap / scale,
        }
    return values


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("arris_step", type=Path)
    args = parser.parse_args()
    print(json.dumps(report(diag.load_fixture(args.fixture), args.arris_step), indent=2))
