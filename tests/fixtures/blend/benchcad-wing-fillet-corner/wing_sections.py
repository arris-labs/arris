"""Independent section measures for the paired wings on a conical hub.

Work in the (x, z) section of one wing, with half-width in y. Four tangent
circles round its contour. Subtract the hub overlap and add the cone and
bore sections. At the lower round the cut extends past the wing walls into
a cone crescent, where the fillet cylinder is still inside the conical hub.
The resulting body reflects in both the x and y planes.
"""

import re

import mpmath as mp


def add(a, b):
    return (a[0] + b[0], a[1] + b[1])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1])


def scale(a, s):
    return (a[0] * s, a[1] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1]


def det(a, b):
    return a[0] * b[1] - a[1] * b[0]


def norm(a):
    return mp.sqrt(dot(a, a))


def unit(a):
    return scale(a, 1 / norm(a))


def left(a):
    return (-a[1], a[0])


def ang(a):
    return mp.atan2(a[1], a[0])


def turn(a, b):
    return (b - a) % (2 * mp.pi)


def circumcenter(a, b, c):
    p, q = sub(b, a), sub(c, a)
    center = scale(
        sub(scale(left(p), dot(q, q)), scale(left(q), dot(p, p))), 1 / (2 * det(p, q))
    )
    return add(a, center)


class Line:
    def __init__(self, a, b):
        self.a, self.b = a, b

    def tangent(self, p):
        return unit(sub(self.b, self.a))

    def point(self, t):
        return add(self.a, scale(sub(self.b, self.a), t))

    def deriv(self, t):
        return sub(self.b, self.a)

    def span(self):
        return (mp.mpf(0), mp.mpf(1))

    def length(self):
        return norm(sub(self.b, self.a))

    def trimmed(self, a, b):
        return Line(a, b)

    def nearest(self, p):
        d = self.tangent(p)
        return add(self.a, scale(d, dot(d, sub(p, self.a))))

    def extrema(self):
        return [self.a, self.b]


class Arc:
    def __init__(self, a, b, center, sense):
        self.a, self.b, self.center, self.sense = a, b, center, sense
        self.radius = norm(sub(a, center))
        self.lo = ang(sub(a, center))
        to = ang(sub(b, center))
        self.hi = self.lo + sense * turn(sense * self.lo, sense * to)

    def tangent(self, p):
        return scale(left(unit(sub(p, self.center))), self.sense)

    def point(self, t):
        return add(self.center, scale((mp.cos(t), mp.sin(t)), self.radius))

    def deriv(self, t):
        return scale((-mp.sin(t), mp.cos(t)), self.radius)

    def span(self):
        return (self.lo, self.hi)

    def length(self):
        return self.radius * abs(self.hi - self.lo)

    def trimmed(self, a, b):
        return Arc(a, b, self.center, self.sense)

    def nearest(self, p):
        return add(self.center, scale(unit(sub(p, self.center)), self.radius))

    def extrema(self):
        lo, hi = sorted(self.span())
        quarter = mp.pi / 2
        first = int(mp.floor(lo / quarter)) + 1
        stop = int(mp.ceil(hi / quarter))
        return [self.a, self.b, *(self.point(k * quarter) for k in range(first, stop))]


def fillet(before, after, radius):
    j = before.b
    d, e = before.tangent(j), after.tangent(j)
    sense = mp.sign(det(d, e))
    if isinstance(before, Line) and isinstance(after, Line):
        a, b = (
            add(j, scale(left(d), sense * radius)),
            add(j, scale(left(e), sense * radius)),
        )
        center = add(a, scale(d, det(sub(b, a), e) / det(d, e)))
    else:
        line, arc = (before, after) if isinstance(before, Line) else (after, before)
        v = line.tangent(j)
        q = add(j, scale(left(v), sense * radius))
        distance = arc.radius - sense * arc.sense * radius
        furthest = dot(v, sub(arc.center, q))
        nearest = add(q, scale(v, furthest))
        reach = mp.sqrt(distance**2 - norm(sub(nearest, arc.center)) ** 2)
        center = min(
            [add(nearest, scale(v, reach)), add(nearest, scale(v, -reach))],
            key=lambda x: norm(sub(j, x)),
        )
    return Arc(before.nearest(center), after.nearest(center), center, sense)


def section_measures(outline):
    # Green's theorem, with (x,z) traversed counterclockwise.
    area = mp.fsum(
        mp.quad(lambda t, e=e: e.point(t)[0] * e.deriv(t)[1], e.span()) for e in outline
    )
    z_moment = -mp.fsum(
        mp.quad(lambda t, e=e: e.point(t)[1] ** 2 * e.deriv(t)[0] / 2, e.span())
        for e in outline
    )
    return area, z_moment


def shape_measures(text):
    """Return measures of the finished shape plus the pre-fillet volume and area."""

    def parameter(pattern):
        found = re.search(pattern, text)
        assert found, pattern
        return mp.mpf(found[1])

    base_radius, top_radius, bore_radius = [
        mp.mpf(x) for x in re.findall(r"\.circle\(([\d.]+)\)", text)
    ]
    height = parameter(r"\.workplane\(offset=([\d.]+)")
    half_width = parameter(r"\.extrude\(([\d.]+), both=True")
    fillet_radius = parameter(r"\.fillet\(([\d.]+)")
    lower_root, tip, upper_root = [
        (abs(mp.mpf(x)), mp.mpf(z))
        for x, z in re.findall(r"\.lineTo\(([-\d.]+), ([-\d.]+)\)", text)[0:3]
    ]
    vx, vz, tx, tz = map(
        mp.mpf,
        re.search(
            r"\.threePointArc\(\(([-\d.]+), ([-\d.]+)\), \(([-\d.]+), ([-\d.]+)\)\)",
            text,
        ).groups(),
    )
    via, end = (abs(vx), vz), (abs(tx), tz)
    origin = (mp.mpf(0), mp.mpf(0))
    cap = (mp.mpf(0), height)
    c = circumcenter(tip, via, end)
    a, b, z = [ang(sub(p, c)) for p in (tip, via, end)]
    assert turn(a, b) < turn(a, z)
    old = [
        Line(origin, lower_root),
        Line(lower_root, tip),
        Arc(tip, end, c, mp.mpf(1)),
        Line(end, upper_root),
        Line(upper_root, cap),
        Line(cap, origin),
    ]
    rounds = {j: fillet(old[j - 1], old[j], fillet_radius) for j in [1, 2, 3, 4]}
    new = []
    for i, edge in enumerate(old):
        start = rounds[i].b if i in rounds else edge.a
        end = rounds[i + 1].a if i + 1 in rounds else edge.b
        if i in rounds:
            new.append(rounds[i])
        new.append(edge.trimmed(start, end))
    old_section_area, old_section_moment = section_measures(old)
    new_section_area, new_section_moment = section_measures(new)
    taper = (base_radius - top_radius) / height

    def hub_radius(z):
        return base_radius - taper * z

    def circle_integral(y, rad):
        return (y * mp.sqrt(rad**2 - y**2) + rad**2 * mp.asin(y / rad)) / 2

    def wing_hub_overlap(z):
        return 2 * circle_integral(half_width, hub_radius(z))

    assert 0 < half_width < min(top_radius, bore_radius) and base_radius > max(
        top_radius, bore_radius
    )
    assert bore_radius < upper_root[0] and tip[1] > height
    # The wings cover complementary halves of the cone strip for z in [0,H].
    cone_volume = mp.quad(lambda z: mp.pi * hub_radius(z) ** 2, [0, height])
    cone_moment = mp.quad(lambda z: z * mp.pi * hub_radius(z) ** 2, [0, height])
    last_full_bore = min(height, (base_radius - bore_radius) / taper)
    bore_strip = 4 * circle_integral(half_width, bore_radius)

    # Where the taper drops below the bore radius, the bore clears the hub
    # outside the wing strips and leaves a pair of opposed wing segments.
    def partial_bore(z):
        return mp.pi * hub_radius(z) ** 2 + bore_strip - 2 * wing_hub_overlap(z)

    bore_volume = mp.pi * bore_radius * bore_radius * last_full_bore + mp.quad(
        partial_bore, [last_full_bore, height]
    )
    bore_moment = mp.pi * bore_radius * bore_radius * last_full_bore**2 / 2 + mp.quad(
        lambda z: z * partial_bore(z), [last_full_bore, height]
    )
    old_volume = (
        cone_volume
        - bore_volume
        + 4 * half_width * old_section_area
        - 2 * mp.quad(wing_hub_overlap, [0, height])
    )
    old_moment = (
        cone_moment
        - bore_moment
        + 4 * half_width * old_section_moment
        - 2 * mp.quad(lambda z: z * wing_hub_overlap(z), [0, height])
    )
    exposed_cone = mp.quad(
        lambda z: (
            ((2 * mp.pi) - 4 * mp.asin(half_width / hub_radius(z)))
            * hub_radius(z)
            * mp.sqrt(1 + taper * taper)
        ),
        [0, last_full_bore],
    )

    def cap_area(rad, x):
        if rad < bore_radius:
            return 4 * half_width * x - bore_strip
        return (
            mp.pi * (rad * rad - bore_radius * bore_radius)
            - 4 * circle_integral(half_width, rad)
            + 4 * half_width * x
        )

    wall_overlap = mp.quad(
        lambda z: mp.sqrt(hub_radius(z) ** 2 - half_width * half_width),
        [0, last_full_bore],
    ) + mp.sqrt(bore_radius * bore_radius - half_width * half_width) * (
        height - last_full_bore
    )
    bore_wall = (2 * mp.pi) * bore_radius * last_full_bore + 4 * bore_radius * mp.asin(
        half_width / bore_radius
    ) * (height - last_full_bore)
    old_area = (
        exposed_cone
        + cap_area(base_radius, base_radius)
        + cap_area(top_radius, upper_root[0])
        + 4 * (old_section_area - wall_overlap)
        + 4 * half_width * sum(e.length() for e in old[1:4])
        + bore_wall
    )
    assert rounds[4].b[0] > bore_radius
    # Past each wing wall, the bottom fillet cuts an additional cone crescent.
    lower = rounds[1]
    cylinder_center = lower.center[0]
    end = lower.hi - lower.lo

    def section(t):
        h = fillet_radius * (1 - mp.cos(t))
        x = cylinder_center + fillet_radius * mp.sin(t)
        return h, x, hub_radius(h)

    def limit(t):
        _, x, rad = section(t)
        return rad**2 - x * x - half_width * half_width

    assert 0 < end < mp.pi / 2 and cylinder_center > bore_radius
    assert limit(0) > 0 and limit(end) < 0
    stop = mp.findroot(limit, (0, end), solver="bisect", maxsteps=180, verify=False)

    def crescent(t):
        _, x, rad = section(t)
        yy = mp.sqrt(rad**2 - x * x)
        return 2 * (
            circle_integral(yy, rad)
            - circle_integral(half_width, rad)
            - x * (yy - half_width)
        )

    def height_derivative(t):
        return fillet_radius * mp.sin(t)

    volume = (
        old_volume
        + 4 * half_width * (new_section_area - old_section_area)
        - 2 * mp.quad(lambda t: crescent(t) * height_derivative(t), [0, stop])
    )
    moment = (
        old_moment
        + 4 * half_width * (new_section_moment - old_section_moment)
        - 2
        * mp.quad(
            lambda t: section(t)[0] * crescent(t) * height_derivative(t), [0, stop]
        )
    )

    def surface_correction(t):
        _, x, rad = section(t)
        yy = mp.sqrt(rad**2 - x * x)
        xwall = mp.sqrt(rad**2 - half_width * half_width)
        # Count only the exposed wall between the fillet and the cone.
        strip = 2 * (xwall - x)
        cone = (
            2
            * rad
            * mp.sqrt(1 + taper * taper)
            * (mp.acos(x / rad) - mp.asin(half_width / rad))
        )
        cylinder = 2 * fillet_radius * (yy - half_width)
        return (strip - cone) * height_derivative(t) + cylinder

    perimeter_change = sum(e.length() for e in new) - sum(e.length() for e in old)
    area = (
        old_area
        + 4 * (new_section_area - old_section_area)
        + 4 * half_width * perimeter_change
        + 2 * (mp.quad(surface_correction, [0, stop]) - crescent(0))
    )
    extrema = [p for edge in new for p in edge.extrema()]
    xmax = max(base_radius, max(p[0] for p in extrema))
    zmax = max(p[1] for p in extrema)

    bounds = [
        [-float(xmax), -float(base_radius), 0.0],
        [float(xmax), float(base_radius), float(zmax)],
    ]
    return {
        "area": float(area),
        "volume": float(volume),
        "centroid": [0.0, 0.0, float(moment / volume)],
        "bounds": bounds,
    }, [float(old_volume), float(old_area)]
