"""Integrate the pinned BenchCAD sprocket from its source polygons."""

import ast
from decimal import Decimal, localcontext
from hashlib import sha256
from pathlib import Path
import sys

CENTROID = (0.0, -17.345, 0.0)
SOURCE_SHA256 = "6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f"


def segments(vertices):
    return zip(vertices, vertices[1:] + vertices[:1])


def cross(a, b):
    return a[0] * b[1] - a[1] * b[0]


def area(vertices):
    return sum(cross(a, b) for a, b in segments(vertices)) / 2


def norm(x, z):
    return (x * x + z * z).sqrt()


def segment_radius(a, b):
    x, z = a
    dx, dz = b[0] - x, b[1] - z
    t = max(0, min(1, -(x * dx + z * dz) / (dx * dx + dz * dz)))
    return norm(x + t * dx, z + t * dz)


def integrate(source):
    """Return the two-chamfer prefix and final volume and area as Decimals."""
    assert sha256(source).hexdigest() == SOURCE_SHA256
    tree = ast.parse(source)
    profiles = [
        ast.literal_eval(call.args[0])
        for call in ast.walk(tree)
        if isinstance(call, ast.Call)
        and isinstance(call.func, ast.Attribute)
        and call.func.attr == "polyline"
    ]
    assert len(profiles) == 2 and profiles[0] == profiles[1]

    with localcontext(prec=55):
        stock = [tuple(Decimal(str(value)) for value in p) for p in profiles[0]]
        assert set(stock) == {(-x, -z) for x, z in stock}
        if area(stock) < 0:
            stock.reverse()

        edges = [(b[0] - a[0], b[1] - a[1]) for a, b in segments(stock)]
        lengths = [norm(*edge) for edge in edges]
        normals = [
            (-z / length, x / length)
            for (x, z), length in zip(edges, lengths, strict=True)
        ]

        def inset(distance):
            result = []
            for (x, z), incoming, outgoing in zip(
                stock, normals[-1:] + normals[:-1], normals, strict=True
            ):
                a, b = incoming
                c, d = outgoing
                determinant = cross(incoming, outgoing)
                result.append(
                    (x + distance * (d - b) / determinant,
                     z + distance * (a - c) / determinant)
                )
            return result

        h, w, radius, bore, total = map(
            Decimal, ("7.7", "1.155", "14.59", "5.2", "34.69")
        )
        pi = Decimal("3.1415926535897932384626433832795028841971693993751058")
        cap = inset(w)
        # Each inset edge is parallel to its stock edge. Positive directed
        # lengths at both ends keep the vertices in order through the bevel.
        # Positive signed supports keep each edge's polar angle increasing.
        # The stock winds once about the origin. Every corresponding point
        # moves by at most the largest vertex displacement through the bevel.
        assert sum(a[1] <= 0 < b[1] for a, b in segments(stock)) == 1
        for (a, b), (x, z) in zip(segments(cap), edges, strict=True):
            assert (b[0] - a[0]) * x + (b[1] - a[1]) * z > 0
            assert cross(a, b) > 0
        assert all(cross(a, b) > 0 for a, b in segments(stock))
        minimum_radius = min(segment_radius(a, b) for a, b in segments(stock))
        displacement = max(
            norm(a[0] - b[0], a[1] - b[1]) for a, b in zip(stock, cap, strict=True)
        )
        assert minimum_radius - displacement > radius > bore

        a0, am, a1 = area(stock), area(inset(w / 2)), area(cap)
        p0 = sum(lengths)
        p1 = sum(norm(b[0] - a[0], b[1] - a[1]) for a, b in segments(cap))
        ramp = w * (a0 + 4 * am + a1) / 6
        bevel_area = w * Decimal(2).sqrt() * (p0 + p1) / 2
        plate = (h - 2 * w) * a0 + 2 * ramp
        skin = (h - 2 * w) * p0 + 2 * a1 + 2 * bevel_area
        gap = total - 2 * h
        return {
            "single_chamfer": ((h - w) * a0 + ramp, (h - w) * p0 + a0 + a1 + bevel_area),
            "double_chamfer": (plate, skin),
            "whole": (
                2 * plate + pi * radius**2 * gap - pi * bore**2 * total,
                2 * skin - 2 * pi * radius**2 + 2 * pi * radius * gap
                - 2 * pi * bore**2 + 2 * pi * bore * total,
            ),
        }


if __name__ == "__main__":
    for prefix, (volume, surface_area) in integrate(Path(sys.argv[1]).read_bytes()).items():
        print(f"{prefix} {volume} {surface_area}")
