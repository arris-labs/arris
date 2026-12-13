"""Measure equal-u witnesses for the captured fitted pcurves with OCCT."""

import json
import sys
from bisect import bisect_left
from collections import Counter
from pathlib import Path

from OCP.Geom2d import Geom2d_BSplineCurve
from OCP.collections import Array1_double, Array1_gp_Pnt2d, Array1_int
from OCP.gp import gp_Pnt2d


def array(values, cls):
    result = cls(1, len(values))
    for index, value in enumerate(values, 1):
        result.SetValue(index, value)
    return result


def spline(data):
    knots, counts = zip(*Counter(data["knots"]).items(), strict=True)
    return Geom2d_BSplineCurve(
        array([gp_Pnt2d(*p) for p in data["control_points"]], Array1_gp_Pnt2d),
        array(data["weights"], Array1_double),
        array(knots, Array1_double),
        array(counts, Array1_int),
        data["degree"],
    )


def measure(data):
    section, trim = (spline(data[name]) for name in ("section", "trim"))
    lo, hi = data["trim_range"]
    for parameter in (0.05, 0.14, 0.22):
        p = section.Value(parameter)
        # Both captured u-coordinate control polygons strictly decrease.
        divisions = 2**53

        def at(index):
            return trim.Value(lo + (hi - lo) * (index / divisions))

        index = bisect_left(range(divisions), -p.X(), key=lambda i: -at(i).X())
        q = at(index)
        print(f"{parameter:.2f} {p.X() - q.X():+.3g} {p.Y() - q.Y():+.12g}")


if __name__ == "__main__":
    measure(json.loads(Path(sys.argv[1]).read_text()))
