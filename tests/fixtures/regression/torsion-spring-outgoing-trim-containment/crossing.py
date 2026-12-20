"""Independently bracket a crossing of bounded polynomial chart curves."""

import json
import sys
from bisect import bisect_left
from pathlib import Path

from OCP.gp import gp_Pnt, gp_Vec

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "boolean" / "torsion-spring-common-containment"))
from crossing import chart, spline


def measure(data):
    section, trim = (spline(data[key]) for key in ("section", "trim"))
    surface = chart(data["surface"])
    tolerance = max(data["face_tolerance"], data["trim_tolerance"])
    controls = [data[key]["control_points"] for key in ("section", "trim")]

    def differences(points, axis):
        return [q[axis] - p[axis] for p, q in zip(points, points[1:])]

    def monotone(deltas):
        return all(d > 0 for d in deltas) or all(d < 0 for d in deltas)

    assert all(w == 1 for key in ("section", "trim") for w in data[key]["weights"])
    axis = next(i for i in range(2) if all(monotone(differences(p, i)) for p in controls))
    transverse = 1 - axis
    slope = max(abs(y / x) for x, y in zip(
        differences(controls[1], axis), differences(controls[1], transverse), strict=True
    ))
    sign = 1 if differences(controls[1], axis)[0] > 0 else -1
    lo, hi = data["trim_range"]
    start, stop = data["section_range"]
    divisions = 2**53

    def at(i):
        return lo + (hi - lo) * (i / divisions)

    def axial(t):
        return sign * trim.Value(t).Coord()[axis]

    witnesses = {}
    segments = min(data["check_samples"], 23) - 1
    for step in range(1, segments):
        t = start + (stop - start) * (step / segments)
        p = section.Value(t)
        target = sign * p.Coord()[axis]
        if not axial(lo) < target < axial(hi):
            continue
        index = bisect_left(range(divisions + 1), target, key=lambda i: axial(at(i)))
        lower, upper = at(index - 1), at(index)
        assert axial(lower) <= target <= axial(upper)
        q = trim.Value(upper)
        delta = [a - b for a, b in zip(p.Coord(), q.Coord(), strict=True)]
        point, du, dv = gp_Pnt(), gp_Vec(), gp_Vec()
        surface.D1(*q.Coord(), point, du, dv)
        bands = [tolerance / v.Magnitude() for v in (du, dv)]
        distance = point.Distance(surface.Value(*p.Coord()))
        margin = abs(delta[transverse]) - bands[transverse] - slope * abs(delta[axis])
        if abs(delta[axis]) <= bands[axis] and margin > 0 and distance > tolerance:
            witnesses.setdefault(delta[transverse] > 0, dict(
                section=t, trim_bracket=[lower, upper], axial_residual=delta[axis],
                transverse_difference=delta[transverse], axial_band=bands[axis],
                transverse_band=bands[transverse], margin=margin, distance_mm=distance,
            ))
        if len(witnesses) == 2:
            return dict(axis=axis, slope=slope, tolerance_mm=tolerance,
                        negative=witnesses[False], positive=witnesses[True])
    raise ValueError(f"No opposite OCCT witnesses: {witnesses}")


if __name__ == "__main__":
    captures = sorted(HERE.glob("[0-9]" * 6 + ".json"))
    assert len(captures) == 8
    print(json.dumps({path.stem: measure(json.loads(path.read_text())) for path in captures}, indent=2))
