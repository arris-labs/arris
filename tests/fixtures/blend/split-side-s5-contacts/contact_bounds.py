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


def bezier_spans(poles, knots, degree):
    """Split each clamped B-spline at its exact, stored breakpoints."""
    breaks = sorted(set(knots))
    assert knots.count(breaks[0]) == knots.count(breaks[-1]) == degree + 1
    knots = list(knots)
    for knot in breaks[1:-1]:
        for _ in range(degree - knots.count(knot)):
            poles = knot_insert(knots, poles, degree, knot)
            bisect.insort_right(knots, knot)
    assert len(poles) == degree * (len(breaks) - 1) + 1
    return [(lo, hi, poles[i * degree:i * degree + degree + 1])
            for i, (lo, hi) in enumerate(zip(breaks, breaks[1:]))]


def half_curve(poles):
    levels = [poles]
    for _ in range(len(poles) - 1):
        levels.append([
            scale(Fraction(1, 2), add(a, b))
            for a, b in zip(levels[-1], levels[-1][1:])
        ])
    return [l[0] for l in levels], [l[-1] for l in reversed(levels)]


def half_patch(poles, axis):
    """Split the tensor patch at the midpoint in one chart direction."""
    curves = poles if axis == 1 else list(zip(*poles))
    halves = list(zip(*(half_curve(row) for row in curves)))
    return halves if axis == 1 else [list(zip(*half)) for half in halves]


def range_of(column):
    return min(column), max(column)


def bounds(poles):
    # With all weights positive, rational Bézier evaluation is a convex
    # combination of the dehomogenized coefficients in each column.
    rational = [[x / pole[-1] for x in pole[:-1]] for row in poles for pole in row]
    return list(map(range_of, zip(*rational)))


def stored_float(text):
    """Recover the binary value from a round-trippable JSON decimal."""
    return Fraction(float(text))


def signed_side(uv, start, direction, orientation):
    u, v = subtract(uv, start)
    return orientation * (v * direction[0] - u * direction[1])


def plane_trim(edges, pad):
    """Restrict the proof to one convex loop with oriented line pcurves."""
    sides, segments = [], []
    for edge in edges:
        matched = re.fullmatch(
            r"Line \{ origin: (\[.*\]), direction: \[(\[.*\])\] \}", edge["pcurve"]
        )
        start, direction = (json.loads(value, parse_float=stored_float) for value in matched.groups())
        orientation = -1 if "Reversed" in edge["use"] else 1
        sides.append((start, direction, orientation))
        segment = [add(start, scale(t, direction)) for t in edge["range"]]
        segments.append(segment[::orientation])
    for (_, end), (start, _) in zip(segments, segments[1:] + segments[:1]):
        assert all(abs(gap) <= pad for gap in subtract(end, start))
    for side in sides:
        assert all(signed_side(point, *side) >= -pad for segment in segments for point in segment)
    return sides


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

    def coefficients(pole, weight):
        delta = subtract(pole, plane['origin'])
        uv = dot(delta, plane['x']), dot(delta, plane['y'])
        sides = [signed_side(uv, *side) for side in plane_sides]
        return scale(weight, (dot(delta, plane['normal']), *sides, *subtract(pole, tip), 1))

    ku, kv = stripe['knots']
    du, dv = stripe['degrees']
    nv = len(kv) - dv - 1
    weights = range_of(stripe["weights"])
    assert weights[0] > 0
    net = [coefficients(p, w) for p, w in zip(stripe['poles'], stripe['weights'], strict=True)]
    rows = len(net) // nv
    by_v = [bezier_spans(net[i * nv:(i + 1) * nv], kv, dv) for i in range(rows)]
    patches = []
    for band in zip(*by_v):
        v0, v1, _ = band[0]
        # Pack each row as one point in a vector space for u knot insertion.
        packed = [tuple(value for pole in points for value in pole) for _, _, points in band]
        for u0, u1, points in bezier_spans(packed, ku, du):
            count = len(net[0])
            patch = [tuple(row[i:i + count] for i in range(0, len(row), count)) for row in points]
            patches.append((patch, (u0, u1), (v0, v1), 0))
    tally = Counter(spans=len(patches))
    worst = {"weights": weights}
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
