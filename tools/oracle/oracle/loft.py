"""Profiles lofted through placed sections: `BRepOffsetAPI_ThruSections`.

The `loft` op of the recipe grammar (`recipe.py` documents it) reaches
here with its sections already built as faces, each a profile where it
stands. Loop `k` of every section is lofted on its own (the outer wire,
then each hole's, in the order the face lists them), so the sections must
agree on their loop count; an open loft is then sewn with the first and
the last section's faces as its caps, a closed one repeats the first
section and has none.

`ruled` builds each span between consecutive sections straight; smooth
builds one B-spline surface through all of them. `CheckCompatibility` is
on: with it off `ThruSections` does not split a wire with fewer edges and
lofts the first edge of each (one face, no solid). The compatible-wires
pass it then runs re-starts a wire at the vertex nearest the previous
section's start and cuts the wire with fewer edges where the other's
vertices project onto it (ADR-0065), so fixtures place
their start points where that pass keeps them. The drawing-order oracle
builds exact Bézier sides directly for corresponding polygons.
"""

import math

from OCP.BRep import BRep_Builder
from OCP.BRepBuilderAPI import (
    BRepBuilderAPI_MakeFace,
    BRepBuilderAPI_MakeSolid,
    BRepBuilderAPI_Sewing,
)
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.Geom import Geom_BezierSurface
from OCP.ShapeFix import ShapeFix_Solid
from OCP.TopAbs import TopAbs_SHELL
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS, TopoDS_Compound, TopoDS_Shape
from OCP.collections import Array2_gp_Pnt
from OCP.gp import gp_Pnt

from . import OracleError
from .sweep import _wires


def _shell_of_loop(wires: list, ruled: bool) -> TopoDS_Shape | None:
    """One loop's lofted shell: the wires added in order, built; `None` where
    Open CASCADE reports it not done (two coincident sections)."""
    mk = BRepOffsetAPI_ThruSections(False, ruled, 1e-6)
    mk.CheckCompatibility(True)
    for wire in wires:
        mk.AddWire(TopoDS.Wire(wire))
    mk.Build()
    if not mk.IsDone():
        return None
    return mk.Shape()


def _nothing() -> TopoDS_Shape:
    """A loft with too few sections or unequal loop counts is one Open CASCADE
    cannot be asked for: the result is the empty compound, no solid, which
    is what a refusal fixture records, as is a loft it reports not done (`analytic.expect_error`)."""
    empty = TopoDS_Compound()
    BRep_Builder().MakeCompound(empty)
    return empty


def _sewn_solid(pieces: list[TopoDS_Shape]) -> TopoDS_Shape:
    sewing = BRepBuilderAPI_Sewing(1e-6)
    for piece in pieces:
        sewing.Add(piece)
    sewing.Perform()
    found = []
    explorer = TopExp_Explorer(sewing.SewedShape(), TopAbs_SHELL)
    while explorer.More():
        found.append(explorer.Current())
        explorer.Next()
    if len(found) != 1:
        raise OracleError(f"loft: the sewn pieces make {len(found)} shells, not one")
    solid = BRepBuilderAPI_MakeSolid(TopoDS.Shell(found[0])).Solid()
    fix = ShapeFix_Solid(solid)
    fix.Perform()
    return fix.Solid()


def _quadratic_middle(a: gp_Pnt, b: gp_Pnt, c: gp_Pnt, t: float) -> gp_Pnt:
    """The middle Bézier pole of a quadratic through b at parameter t."""
    return gp_Pnt(*[
        (y - (1 - t) ** 2 * x - t**2 * z) / (2 * t * (1 - t))
        for x, y, z in zip(a.Coord(), b.Coord(), c.Coord())
    ])


def drawn_polygon(
    sections: list[list[gp_Pnt]],
    caps: list[TopoDS_Shape],
    parameters: list[float] | None = None,
) -> TopoDS_Shape:
    """Sew caps and exact Bézier sides for two or three corresponding polygons.

    The vertices start at the drawing start without repeating it. The
    middle section uses the prescribed parameter or its fraction of
    the summed vertex chords.
    """
    count = len(sections[0]) if sections else 0
    if len(sections) not in (2, 3) or count < 3 or any(len(s) != count for s in sections):
        raise OracleError("loft: drawn_polygon needs two or three equal-edge polygons")
    if parameters is not None and (
        len(sections) != 3
        or len(parameters) != 3
        or parameters[0] != 0
        or not 0 < parameters[1] < 1
        or parameters[2] != 1
    ):
        raise OracleError("loft: drawn_polygon section_parameters need [0, t, 1] with 0 < t < 1")

    rails = list(zip(*sections))
    if len(sections) == 3:
        ab, bc = [
            math.fsum(p.Distance(q) for p, q in zip(a, b))
            for a, b in zip(sections, sections[1:])
        ]
        if ab == 0 or bc == 0:
            raise OracleError("loft: drawn_polygon has coincident consecutive sections")
        t = ab / (ab + bc) if parameters is None else parameters[1]
        rails = [(a, _quadratic_middle(a, b, c, t), c) for a, b, c in rails]

    faces = list(caps)
    for i, first in enumerate(rails):
        second = rails[(i + 1) % count]
        poles = Array2_gp_Pnt(1, 2, 1, len(sections))
        for j, (p, q) in enumerate(zip(first, second), start=1):
            poles.SetValue(1, j, p)
            poles.SetValue(2, j, q)
        face = BRepBuilderAPI_MakeFace(Geom_BezierSurface(poles), 1e-7)
        if not face.IsDone():
            raise OracleError(f"loft: drawn_polygon side {i} did not build")
        faces.append(face.Face())
    solid = _sewn_solid(faces)
    if not BRepCheck_Analyzer(solid).IsValid():
        raise OracleError("loft: drawn_polygon sewing did not make a valid solid")
    return solid


def through(sections: list[TopoDS_Shape], kind: str, closed: bool) -> TopoDS_Shape:
    """`sections`, faces, lofted to a solid. `kind` is `"ruled"` or
    `"smooth"`; `closed` repeats the first section and caps nothing."""
    if kind not in ("ruled", "smooth"):
        raise OracleError(f"loft kind must be \"ruled\" or \"smooth\", not {kind!r}")
    if len(sections) < (3 if closed else 2):
        return _nothing()
    loops = []
    for face in sections:
        outer, holes = _wires(face)
        loops.append([outer] + holes)
    if any(len(l) != len(loops[0]) for l in loops):
        return _nothing()
    ruled = kind == "ruled"
    count = len(loops[0])
    shells = []
    for k in range(count):
        wires = [l[k] for l in loops]
        if closed:
            wires.append(wires[0])
        shell = _shell_of_loop(wires, ruled)
        if shell is None:
            return _nothing()
        shells.append(shell)
    if closed:
        if count != 1:
            raise OracleError("loft: a closed loft with a holed section is not a fixture the oracle builds")
        solid = BRepBuilderAPI_MakeSolid(TopoDS.Shell(shells[0])).Solid()
    else:
        return _sewn_solid([*shells, sections[0], sections[-1]])
    fix = ShapeFix_Solid(solid)
    fix.Perform()
    return fix.Solid()
