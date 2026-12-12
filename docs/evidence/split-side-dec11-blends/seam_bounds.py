"""Bound the stored Dec 11 stripes against their shared, retained circle arc."""

import json
import math
import sys
from fractions import Fraction as Q
from pathlib import Path


def difference(a, b):
    return [x - y for x, y in zip(a, b)]


def l1(a, b):
    return sum(map(abs, difference(a, b)))


def cross(a, b):
    return [a[j] * b[k] - a[k] * b[j] for j, k in [(1, 2), (2, 0), (0, 1)]]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def blossom(poles, knots, span, args):
    degree = len(args)
    row = list(poles[span - degree : span + 1])
    for step, t in enumerate(args, 1):
        for j in range(degree, step - 1, -1):
            i = span - degree + j
            alpha = (t - knots[i]) / (knots[i + degree - step + 1] - knots[i])
            row[j] = [(1 - alpha) * x + alpha * y for x, y in zip(row[j - 1], row[j])]
    return row[-1]


def cells(stripe, choose_breaks):
    p, q = stripe["degree"]
    ku, kv = [list(map(Q, knots)) for knots in stripe["knots"]]
    assert p == 2 and ku == [0, 0, 0, Q(1, 2), Q(1, 2), 1, 1, 1]
    nu, nv = len(ku) - p - 1, len(kv) - q - 1
    assert kv[: q + 1] == [kv[q]] * (q + 1)
    assert kv[nv:] == [kv[nv]] * (q + 1)
    trim_u, trim_v = zip(*(point for trim in stripe["trim_hulls"] for point in trim))
    assert 0 <= min(trim_u) <= max(trim_u) <= 1
    lo, hi = min(kv[q], Q(min(trim_v))), max(kv[nv], Q(max(trim_v)))
    cuts = choose_breaks(kv[q], kv[nv])
    points = stripe["points"]
    weights = list(map(Q, stripe["weights"]))
    net = [[w * Q(x) for x in point] + [w] for point, w in zip(points, weights)]
    rows = [net[i * nv : (i + 1) * nv] for i in range(nu)]
    for s in range(q, nv):
        left = lo if s == q else kv[s]
        right = hi if s == nv - 1 else kv[s + 1]
        if left == right:
            continue
        breaks = [left, *(cut for cut in cuts if left < cut < right), right]
        for l, r in zip(breaks, breaks[1:]):
            columns = []
            for j in range(q + 1):
                args = [l] * (q - j) + [r] * j
                h = [blossom(row, kv, s, args) for row in rows]
                w = [col[-1] for col in h]
                assert min(w) > 0
                columns.append(([[x / v for x in col[:-1]] for col, v in zip(h, w)], w))
            yield sum(l >= cut for cut in cuts), columns


def ideal_arc(edge):
    """Five controls of the two rational quadratics on the retained arc."""
    start, end = edge["extent"]
    a = [start + i * (end - start) / 4 for i in range(5)]
    w = math.cos((end - start) / 4)
    weights = [1, w, 1, w, 1]
    poles = [
        [Q(o + edge["radius"] * (x * math.cos(t) + y * math.sin(t)) / weight)
         for o, x, y in zip(edge["origin"], edge["x"], edge["y"])]
        for t, weight in zip(a, weights)
    ]
    return poles, list(map(Q, weights))


def distance_bound(columns, ideal):
    """At fixed u each column is a rational curve. The v blend is convex."""
    ref, ref_weights = ideal
    first = columns[0][0][0]
    if l1(first, ref[0]) > l1(first, ref[-1]):
        ref, ref_weights = ref[::-1], ref_weights[::-1]
    diameter = max(l1(p, q) for p in ref for q in ref)
    bounds = []
    for poles, weights in columns:
        relative = [a / b for a, b in zip(weights, ref_weights)]
        pole_gap = max(l1(a, b) for a, b in zip(poles, ref))
        bounds.append(pole_gap + diameter * max(abs(w - 1) for w in relative) / min(relative))
    return max(bounds)


def main(path):
    data = json.loads(path.read_text())
    edge = data["edge"]
    a, b = data["stripes"]
    origin = list(map(Q, edge["origin"]))
    normal = cross(list(map(Q, edge["x"])), list(map(Q, edge["y"])))
    band = Q(1, 200_000_000)
    left = list(cells(a, lambda lo, hi: [hi - band]))
    right = list(cells(b, lambda lo, hi: [lo + band, Q(7)]))
    left_far, left_seam = [[c for g, cs in left if g == i for c in cs] for i in range(2)]
    right_seam, right_mid, right_far = [
        [c for g, cs in right if g == i for c in cs] for i in range(3)
    ]

    def signed(columns):
        values = [dot(difference(p, origin), normal) for poles, _ in columns for p in poles]
        return min(values), max(values)

    left_z = min(p[2] for poles, _ in left_far + left_seam for p in poles)
    right_z = max(p[2] for poles, _ in right_far for p in poles)
    gaps = [
        signed(right_seam + right_mid)[0] - signed(left_far)[1],
        signed(right_mid)[0] - signed(left_seam)[1],
        left_z - right_z,
    ]
    # The differences use exact binary input values and rational extraction,
    # including the ends widened to the pcurve hull. Retain slack for the
    # stored-unit axes and floating evaluation of the circle and patches.
    rounding = Q(1, 10**10)
    assert min(gaps) > rounding
    ideal = ideal_arc(edge)
    arc_gap = max(distance_bound(columns, ideal) for columns in [left_seam, right_seam])
    assert arc_gap + rounding < Q(edge["tolerance"])
    print("historical trace:", data["historical_trace"])
    print("f66 beyond seam band separation: %.9e" % float(gaps[0]))
    print("f67 middle separation: %.9e" % float(gaps[1]))
    print("f67 far end z separation: %.9e" % float(gaps[2]))
    print("shared arc band distance bound with allowance: %.9e" % float(arc_gap + rounding))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
