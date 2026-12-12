"""Exact rational Bézier hulls for the saved plane/stripe face pair."""

import argparse
import bisect
from collections import Counter
from fractions import Fraction
import json
import math
from pathlib import Path
import re


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def scale(s, a):
    return tuple(s * x for x in a)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return tuple(a[j] * b[k] - a[k] * b[j] for j, k in ((1, 2), (2, 0), (0, 1)))


def subtract(a, b):
    return add(a, scale(-1, b))


def knot_insert(knots, poles, degree, knot):
    span = bisect.bisect_right(knots, knot) - 1
    first, last = span - degree, span - knots.count(knot)
    net = poles[:first + 1]
    for i in range(first + 1, last + 1):
        ratio = (knot - knots[i]) / (knots[i + degree] - knots[i])
        net.append(add(scale(1 - ratio, poles[i - 1]), scale(ratio, poles[i])))
    return net + poles[last:]


def bezier_spans(poles, knots, degree, extent=None):
    """Split each clamped B-spline at its exact, stored breakpoints."""
    breaks = sorted(set(knots))
    assert knots.count(breaks[0]) == knots.count(breaks[-1]) == degree + 1
    knots = list(knots)
    for knot in breaks[1:-1]:
        for _ in range(degree - knots.count(knot)):
            poles = knot_insert(knots, poles, degree, knot)
            bisect.insort_right(knots, knot)
    assert len(poles) == degree * (len(breaks) - 1) + 1
    spans = [(lo, hi, poles[i * degree:i * degree + degree + 1])
             for i, (lo, hi) in enumerate(zip(breaks, breaks[1:]))]
    if extent is not None:
        start, end = extent
        lo, hi, net = spans[0]
        if start < lo:
            _, net = cut_curve(net, (start - lo) / (hi - lo))
            spans[0] = start, hi, net
        lo, hi, net = spans[-1]
        if end > hi:
            net, _ = cut_curve(net, (end - lo) / (hi - lo))
            spans[-1] = lo, end, net
    return spans


def cut_curve(poles, t):
    """Split at t, also allowing extrapolation of an open end span."""
    levels = [poles]
    for _ in range(len(poles) - 1):
        levels.append([
            add(scale(1 - t, a), scale(t, b))
            for a, b in zip(levels[-1], levels[-1][1:])
        ])
    return [l[0] for l in levels], [l[-1] for l in reversed(levels)]


def half_patch(poles, axis):
    """Split the tensor patch at the midpoint in one chart direction."""
    curves = poles if axis == 1 else list(zip(*poles))
    halves = list(zip(*(cut_curve(row, Fraction(1, 2)) for row in curves)))
    return halves if axis == 1 else [list(zip(*half)) for half in halves]


def range_of(column):
    values = tuple(column)
    return min(values), max(values)


def bounds(poles):
    # With all weights positive, rational Bézier evaluation is a convex
    # combination of the dehomogenized coefficients in each column.
    assert all(pole[-1] > 0 for row in poles for pole in row)
    rational = [[x / pole[-1] for x in pole[:-1]] for row in poles for pole in row]
    return list(map(range_of, zip(*rational)))


def stored_float(text):
    """Recover the binary value from a round-trippable JSON decimal."""
    return Fraction(float(text))


def signed_side(uv, start, direction, orientation):
    u, v = subtract(uv, start)
    return orientation * (v * direction[0] - u * direction[1])


def line(edge):
    matched = re.fullmatch(
        r"Line \{ origin: (\[.*\]), direction: \[(\[.*\])\] \}", edge["pcurve"]
    )
    return tuple(json.loads(value, parse_float=stored_float) for value in matched.groups())


def plane_trim(edges, pad):
    """Restrict the proof to one convex loop with oriented line pcurves."""
    sides, segments = [], []
    for edge in edges:
        start, direction = line(edge)
        orientation = -1 if "Reversed" in edge["use"] else 1
        sides.append((start, direction, orientation))
        segment = [add(start, scale(t, direction)) for t in edge["range"]]
        segments.append(segment[::orientation])
    for (_, end), (start, _) in zip(segments, segments[1:] + segments[:1]):
        assert all(abs(gap) <= pad for gap in subtract(end, start))
    for side in sides:
        assert all(signed_side(point, *side) >= -pad for segment in segments for point in segment)
    return sides


def stripe_trim(stripe, edges):
    """Enclose the line endpoints and all positive-weight trim poles."""
    points = []
    for edge in edges:
        lo, hi = edge["range"]
        if edge["pcurve"].startswith("Line "):
            start, direction = line(edge)
            points.extend([add(start, scale(t, direction)) for t in (lo, hi)])
            continue
        matched = re.fullmatch(
            r"Nurbs\(NurbsCurve2 \{ spline: Spline \{ degree: (\d+), "
            r"knots: (\[.*?\]), points: (\[.*?\]), weights: (\[.*?\]), period: None \} \}\)",
            edge["pcurve"],
        )
        degree, knots, poles, weights = (
            json.loads(value, parse_float=stored_float) for value in matched.groups()
        )
        assert knots[degree] <= lo <= hi <= knots[len(poles)]
        assert len(poles) == len(weights) and min(weights) > 0
        points.extend(poles)
        if edge["id"] == "e151":
            # A rational evaluation of a real trim point beyond the end
            # knot distinguishes the overhang from the loose pole hull.
            parameter = Fraction(1, 2)
            bezier = bezier_spans([scale(w, (*p, 1)) for p, w in zip(poles, weights)],
                                  knots, degree)
            a, b, net = next(span for span in bezier if span[0] <= parameter <= span[1])
            left, _ = cut_curve(net, (parameter - a) / (b - a))
            _, wv, w = left[-1]
            e151_overhang = wv / w - stripe["knots"][1][-1]
            assert e151_overhang > 0
    extent = [range_of(axis) for axis in zip(*points)]
    return extent, e151_overhang


def prove(record, pad, depth_limit):
    plane, stripe = record['plane'], record['stripe']
    assert len(plane['trim']['loops']) == 1
    assert len(stripe['trim']['loops']) == 1
    plane_edges, stripe_edges = (t['trim']['loops'][0] for t in (plane, stripe))
    assert not {edge['id'] for edge in plane_edges}.intersection(edge['id'] for edge in stripe_edges)
    def vertices(edges):
        return {vertex["id"]: vertex for edge in edges for vertex in edge["vertices"]}

    pv, sv = vertices(plane_edges), vertices(stripe_edges)
    (shared_id,) = pv.keys() & sv.keys()
    vertex = pv[shared_id]
    assert vertex == sv[shared_id]
    radius = vertex['tolerance']
    tip = vertex['point']
    plane_sides = plane_trim(plane_edges, pad)
    extent, e151_overhang = stripe_trim(stripe, stripe_edges)
    normal = cross(plane['x'], plane['y'])
    dual = cross(plane['y'], normal), cross(normal, plane['x'])
    chart_scale = dot(normal, normal)

    def coefficients(pole, weight):
        delta = subtract(pole, plane['origin'])
        uv = tuple(dot(delta, axis) / chart_scale for axis in dual)
        sides = [signed_side(uv, *side) for side in plane_sides]
        return scale(weight, (dot(delta, normal), *sides, *subtract(pole, tip), 1))

    ku, kv = stripe['knots']
    du, dv = stripe['degrees']
    nv = len(kv) - dv - 1
    weights = range_of(stripe["weights"])
    assert weights[0] > 0
    net = [coefficients(p, w) for p, w in zip(stripe['poles'], stripe['weights'], strict=True)]
    rows = len(net) // nv
    by_v = [bezier_spans(net[i * nv:(i + 1) * nv], kv, dv, extent[1]) for i in range(rows)]
    patches = []
    for band in zip(*by_v):
        v0, v1, _ = band[0]
        # Pack each row as one point in a vector space for u knot insertion.
        packed = [tuple(value for pole in points for value in pole) for _, _, points in band]
        for u0, u1, points in bezier_spans(packed, ku, du, extent[0]):
            count = len(net[0])
            patch = [tuple(row[i:i + count] for i in range(0, len(row), count)) for row in points]
            patches.append((patch, (u0, u1), (v0, v1), 0))
    tally = Counter(spans=len(patches))
    worst = {
        "u_trim_bounds": extent[0],
        "v_trim_bounds": extent[1],
        "e151_v_overhang_at_half": e151_overhang,
        "v_end_extension": extent[1][1] - kv[-1],
        "stored_weights": weights,
        "span_weights": range_of(pole[-1] for patch, *_ in patches for row in patch for pole in row),
    }
    domain = []
    excluding_edges = Counter()
    while patches:
        patch, u, v, depth = patches.pop()
        tally['depth'] = max(depth, tally['depth'])
        h, *trim, x, y, z = bounds(patch)
        if depth == 0:
            low, high = worst.get("full_signed_range", h)
            worst["full_signed_range"] = min(low, h[0]), max(high, h[1])
        plane_margin = max(h[0], -h[1])
        if plane_margin > pad:
            tally['off_plane'] += 1
            worst["plane_separation_margin"] = min(
                worst.get("plane_separation_margin", plane_margin), plane_margin
            )
            continue
        if depth == 0:
            domain.append((u, v))
        outside, edge = min((hi, i) for i, (_, hi) in enumerate(trim))
        if outside < -pad:
            tally['outside_plane_trim'] += 1
            excluding_edges[plane_edges[edge]["id"]] += 1
            worst['plane_exterior_margin'] = max(worst.get('plane_exterior_margin', outside), outside)
            continue
        dist_sq = sum((max(abs(lo), abs(hi)) + pad) ** 2 for lo, hi in (x, y, z))
        if dist_sq < radius ** 2:
            tally['inside_shared_vertex'] += 1
            worst['shared_vertex_distance_sq'] = max(worst.get('shared_vertex_distance_sq', dist_sq), dist_sq)
            worst["shared_vertex_chart_cell"] = (*u, *v)
            continue
        if depth == depth_limit:
            raise ValueError(f'undecided cell at depth {depth}: {list(map(float, (*u, *v)))}')
        axis = depth % 2
        lo, hi = (u, v)[axis]
        mid = (lo + hi) / 2
        for cell, sub in zip(half_patch(patch, axis), [(lo, mid), (mid, hi)]):
            patches.append((cell, sub if axis == 0 else u, sub if axis == 1 else v, depth + 1))
    return tally, worst, domain, excluding_edges


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pair', type=Path)
    parser.add_argument('--pad', type=Fraction, default=Fraction('1e-9'))
    args = parser.parse_args()
    # Decode the round-trippable JSON decimals as the exact stored f64s.
    record = json.loads(args.pair.read_text(), parse_float=stored_float)
    tally, worst, domain, excluding_edges = prove(record, args.pad, 80)
    print(tally)
    for key, value in worst.items():
        print(key, float(value) if isinstance(value, Fraction) else list(map(float, value)))
    print("shared_vertex_distance", math.sqrt(float(worst["shared_vertex_distance_sq"])))
    print("excluding plane trim edges", dict(excluding_edges))
    print('initial candidate spans', [[[float(x) for x in axis] for axis in span] for span in domain])


if __name__ == '__main__':
    main()
