"""Measure the 3/72 rolling-ball contacts' clearance to the first bore."""

import argparse
import json
from math import atan, cos, pi, sin
from pathlib import Path

import numpy as np
from numpy.polynomial import Polynomial


def bisect(value, lo, hi):
    assert value(lo) > 0 > value(hi)
    for _ in range(55):
        mid = (lo + hi) / 2
        if value(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def replay(fixture):
    recipe = json.loads((fixture / "fixture.json").read_text())
    steps = {step["name"]: step for step in recipe["steps"]}
    stock, first, second = (steps[key] for key in ("target", "bore1", "bore2"))
    plane = steps["side"]["plane"]
    origin, axis = map(np.array, (stock["base"], stock["axis"]))
    cap, normal = map(np.array, (plane["origin"], plane["normal"]))
    bore_origin, bore_axis = map(np.array, (first["base"], first["axis"]))
    next_origin, next_axis = map(np.array, (second["base"], second["axis"]))
    # The saved stock cylinder's angular chart has these exact axes.
    x = np.array([-1, 0, 0])
    y = np.cross(axis, x)

    def radial(vector, direction):
        return vector - direction * np.dot(vector, direction)

    def contact(angle, radius, cap_contact):
        n = cos(angle) * x + sin(angle) * y
        centre = origin + (stock["radius"] - radius) * n
        centre += axis * ((np.dot(normal, cap - centre) + radius) / np.dot(normal, axis))
        return centre + radius * (-normal if cap_contact else n)

    def minimum(radius, cap_contact):
        # The contact has the form K + C cos(theta) + S sin(theta).
        p0, p1, p2 = (contact(a, radius, cap_contact) for a in (0, pi / 2, pi))
        k = (p0 + p2) / 2
        p = radial(k - bore_origin, bore_axis)
        c = radial((p0 - p2) / 2, bore_axis)
        s = radial(p1 - k, bore_axis)

        # Differentiate squared distance to the bore axis. Under the
        # half-angle substitution, cos = X/D, sin = Y/D. Multiplication
        # by D**2 gives a quartic with the same finite-angle roots.
        x_term = Polynomial([1, 0, -1])
        y_term = Polynomial([0, 2])
        denominator = Polynomial([1, 0, 1])
        derivative = (
            (np.dot(p, s) * x_term - np.dot(p, c) * y_term) * denominator
            + (np.dot(s, s) - np.dot(c, c)) * x_term * y_term
            + np.dot(c, s) * (x_term**2 - y_term**2)
        )
        angles = [pi, *[(2 * atan(root.real)) % (2 * pi) for root in derivative.roots()
                        if root.imag == 0]]
        candidates = [
            (np.linalg.norm(p + cos(angle) * c + sin(angle) * s) - first["radius"], angle)
            for angle in angles
        ]
        return min(candidates)

    for name in ("wall", "cap"):
        cap_contact = name == "cap"
        limit = bisect(lambda size: minimum(size, cap_contact)[0], 0.04, 0.05)
        print(f"{name} limit {limit:.12f}, angle {minimum(limit, cap_contact)[1]:.9f}")
        for radius in (0.025, 0.0409, 0.041, 0.05):
            gap, angle = minimum(radius, cap_contact)
            point = contact(angle, radius, cap_contact)
            other = np.linalg.norm(radial(point - next_origin, next_axis)) - second["radius"]
            print(f"{radius:.4f} angle {angle:.9f} bore 1 {gap:+.12f} bore 2 {other:+.9f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    replay(parser.parse_args().fixture)
