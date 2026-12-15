"""Bound the cylinder residual in exact rational arithmetic on the captured net."""

from fractions import Fraction as Q
from itertools import product
from math import comb, inf, nextafter


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[i - 2] * b[i - 1] - a[i - 1] * b[i - 2] for i in range(3)]


def patch_spans(knots, degree, extent):
    last = len(knots) - degree - 2
    for i in range(degree, last + 1):
        if knots[i] < knots[i + 1]:
            yield (i, extent[0] if i == degree else knots[i],
                   extent[1] if i == last else knots[i + 1])


def bezier_line(poles, knots, span, degree):
    """The homogeneous de Boor blossom at p-j left and j right endpoints."""
    index, lo, hi = span
    start = index - degree
    result = []
    for j in range(degree + 1):
        work = poles[start:index + 1]
        for level in range(1, degree + 1):
            parameter = lo if level <= degree - j else hi
            for i in range(degree, level - 1, -1):
                k = start + i
                t = (parameter - knots[k]) / (knots[k + degree - level + 1] - knots[k])
                work[i] = [(1 - t) * a + t * b for a, b in zip(work[i - 1], work[i])]
        result.append(work[-1])
    return result


def residual_coefficients(net, degree, radius):
    """Coefficients of (X² + Y² - r²W²)/W², a rational Bernstein patch."""
    p, q = degree
    coord = list(product(range(p + 1), range(q + 1)))
    sums = {(i, j): [Q(0), Q(0)] for i, j in product(range(2 * p + 1), range(2 * q + 1))}
    for (i, j), (k, l) in product(coord, repeat=2):
        x, y, _, w = net[i][j]
        xx, yy, _, ww = net[k][l]
        # For a coefficient of fixed i+k, j+l, the common denominator
        # cancels from the numerator/weight ratio.
        factor = comb(p, i) * comb(p, k) * comb(q, j) * comb(q, l)
        num, den = sums[i + k, j + l]
        sums[i + k, j + l] = (num + factor * (x * xx + y * yy - radius**2 * w * ww),
                              den + factor * w * ww)
    for num, den in sums.values():
        assert den > 0
        yield num / den


def interval(values):
    values = list(values)
    return min(values), max(values)


def outward(bounds):
    return [nextafter(float(x), side) for x, side in zip(bounds, [-inf, inf])]


def trim_bounds(trim):
    points = []
    for coedge in trim:
        if "line" in coedge:
            origin, direction, ends = [list(map(Q, row)) for row in coedge["line"]]
            points.extend([a + t * d for a, d in zip(origin, direction)] for t in ends)
        else:
            points.extend(list(map(Q, pole)) for pole in coedge["poles"])
    return [interval(axis) for axis in zip(*points)]


def enclose(data, seam):
    degree = data["degree"]
    knots = [list(map(Q, axis)) for axis in data["knots"]]
    origin = list(map(Q, data["origin"]))
    x, y, z = [list(map(Q, axis)) for axis in data["axes"]]
    duals = [cross(y, z), cross(z, x), cross(x, y)]
    determinant = dot(duals[-1], z)
    assert determinant > 0
    poles = []
    for point, weight in zip(data["poles"], map(Q, data["weights"])):
        delta = [Q(p) - o for p, o in zip(point, origin)]
        poles.append([weight * dot(axis, delta) / determinant for axis in duals] + [weight])
    columns = data["counts"][1]
    poles = [poles[i:i + columns] for i in range(0, len(poles), columns)]
    cylinder, spline = map(trim_bounds, data["trims"])
    extents = [interval([axis[d], axis[-d - 1], *trim])
               for axis, d, trim in zip(knots, degree, spline)]
    spans = [list(patch_spans(axis, d, extent)) for axis, d, extent in zip(knots, degree, extents)]
    axial, radial, possible = [], [], []
    height = Q(seam["uv_ends"][0][1])
    radius = Q(data["radius"])
    for u, v in product(*spans):
        net = [bezier_line(row, knots[1], v, degree[1]) for row in poles]
        net = list(zip(*(bezier_line(list(col), knots[0], u, degree[0]) for col in zip(*net))))
        assert all(w > 0 for row in net for _, _, _, w in row)
        h = interval(z / w - height for row in net for _, _, z, w in row)
        r = interval(residual_coefficients(net, degree, radius))
        axial.append(h)
        radial.append(r)
        reaches_trim = all(span[2] >= trim[0] and span[1] <= trim[1]
                           for span, trim in zip((u, v), spline))
        if r[0] <= 0 <= r[1] and reaches_trim:
            slab = max(h[0], cylinder[1][0] - height), min(h[1], cylinder[1][1] - height)
            if slab[0] <= slab[1]:
                possible.append(slab)
    assert possible, "the shared rim must occur in the enclosure"
    height_overlap = interval(x for slab in possible for x in slab)
    tolerance = Q(seam["tolerance"])
    assert max(map(abs, height_overlap)) < tolerance
    return {
        "patches": len(axial),
        "spline_trim_hull": list(map(outward, spline)),
        "full_extended_spline_axial_offset": outward(interval(x for span in axial for x in span)),
        "full_extended_spline_squared_radial_residual": outward(interval(x for span in radial for x in span)),
        "possible_contact_axial_offset_after_both_trims": outward(height_overlap),
        "shared_arc_tolerance": float(tolerance),
    }
