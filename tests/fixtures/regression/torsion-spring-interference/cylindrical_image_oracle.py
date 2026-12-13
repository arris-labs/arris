#!/usr/bin/env python3
"""Measure the 000709 spline witness on its receiving cylinder with OCCT."""

import json
from pathlib import Path

import OCP
from OCP.Geom import Geom_BSplineCurve, Geom_CylindricalSurface
from OCP.GeomAPI import GeomAPI_ProjectPointOnSurf
from OCP.collections import Array1_double, Array1_gp_Pnt, Array1_int
from OCP.gp import gp_Ax3, gp_Dir, gp_Pnt

fixture = json.loads(Path(__file__).with_name("cylindrical-image.json").read_text())
controls = Array1_gp_Pnt(1, len(fixture["curve_control_points"]))
weights = Array1_double(1, len(fixture["curve_weights"]))
for index, (point, weight) in enumerate(
    zip(fixture["curve_control_points"], fixture["curve_weights"], strict=True), 1
):
    controls.SetValue(index, gp_Pnt(*point))
    weights.SetValue(index, weight)
expanded = fixture["curve_knots"]
unique = list(dict.fromkeys(expanded))
knots = Array1_double(1, len(unique))
mults = Array1_int(1, len(unique))
for index, knot in enumerate(unique, 1):
    knots.SetValue(index, knot)
    mults.SetValue(index, expanded.count(knot))
edge = Geom_BSplineCurve(controls, weights, knots, mults, fixture["curve_degree"])
frame = gp_Ax3(
    gp_Pnt(*fixture["cylinder_origin"]),
    gp_Dir(*fixture["cylinder_z"]),
    gp_Dir(*fixture["cylinder_x"]),
)
cylinder = Geom_CylindricalSurface(frame, fixture["cylinder_radius"])
point = edge.Value(fixture["witness_t"])
projection = GeomAPI_ProjectPointOnSurf(point, cylinder)
if not projection.IsDone():
    raise ValueError("OCCT failed to project the witness")
print(json.dumps({
    "ocp_version": OCP.__version__,
    "parameter": fixture["witness_t"],
    "point_mm": point.Coord(),
    "nearest_distance_mm": projection.LowerDistance(),
}, indent=2))
