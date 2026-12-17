"""Measure the bounded pcurves and physical separations in the f0 chart."""

import json
import sys
from bisect import bisect_left
from collections import Counter
from pathlib import Path

from OCP.Geom import Geom_BSplineSurface
from OCP.collections import Array1_double, Array1_int, Array2_double, Array2_gp_Pnt
from OCP.gp import gp_Pnt, gp_Vec

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "regression" / "torsion-spring-interference"))
from arrangement_oracle import array, spline


def chart(data):
    u, v = data["degree"]
    ku, kv = map(Counter, data["knots"])
    nu, nv = ku.total() - u - 1, kv.total() - v - 1
    points = Array2_gp_Pnt(1, nu, 1, nv)
    weights = Array2_double(1, nu, 1, nv)
    for i, (p, w) in enumerate(zip(data["control_points"], data["weights"], strict=True)):
        row, col = divmod(i, nv)
        points.SetValue(row + 1, col + 1, gp_Pnt(*p))
        weights.SetValue(row + 1, col + 1, w)
    return Geom_BSplineSurface(
        points, weights, array(ku, Array1_double), array(kv, Array1_double),
        array(ku.values(), Array1_int), array(kv.values(), Array1_int), u, v,
    )


def measure(data):
    section, trim = (spline(data[key]) for key in ("section", "trim"))
    surface = chart(data["surface"])
    tolerance = max(data["face_tolerance"], data["trim_tolerance"])
    for key in ("section", "trim"):
        points = data[key]["control_points"]
        assert all(p[0] > q[0] for p, q in zip(points, points[1:]))
    (lo, split), (start, hi) = data["trim_ranges"]
    assert split == start
    divisions = 2**53

    def at(i):
        return lo + (hi - lo) * (i / divisions)

    witnesses = []
    for t in (0.06, 0.14):
        assert data["section_range"][0] < t < data["section_range"][1]
        p = section.Value(t)
        index = bisect_left(range(divisions), -p.X(), key=lambda i: -trim.Value(at(i)).X())
        assert 0 < index < divisions
        lower, upper = at(index - 1), at(index)
        q = trim.Value(upper)
        assert trim.Value(lower).X() >= p.X() >= q.X()
        point, du, dv = gp_Pnt(), gp_Vec(), gp_Vec()
        surface.D1(*q.Coord(), point, du, dv)
        witnesses.append(dict(
            section=t, trim_bracket=[lower, upper], delta_u=p.X() - q.X(),
            delta_v=p.Y() - q.Y(), v_band=tolerance / dv.Magnitude(),
            distance_mm=point.Distance(surface.Value(*p.Coord())),
        ))
    return witnesses


if __name__ == "__main__":
    print(json.dumps(measure(json.loads((HERE / "arrangement.json").read_text())), indent=2))
