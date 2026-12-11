"""Integrate the original oracle and pinned native lofts in their own charts."""

import argparse
import hashlib
import json
from collections.abc import Callable
from itertools import product
from math import comb, fsum
from pathlib import Path
from typing import NamedTuple

import numpy as np
from numpy.polynomial.legendre import leggauss

from replay import BODY_DIGESTS, FIXTURE, oracle_program, write_json

# Translate the flux fields near the body to limit cancellation, then return
# first moments in the original coordinates.
ORIGIN = np.array([-0.35, -0.07, 0.0])
FIELDS = ("area", "volume", "moment_x", "moment_y", "moment_z")
GAUGES = ("radial", "axial_x", "axial_y", "axial_z")
REFINEMENTS = ((8, 1), (12, 1), (20, 1), (28, 1), (28, 2))
UV_ROUNDING = 32 * np.finfo(float).eps
FLUX_FACTORS = np.vstack((np.full(3, 0.75), 1 - np.eye(3) / 2))


class Patch(NamedTuple):
    evaluate: Callable[[float, float], tuple[np.ndarray, np.ndarray]]
    knots_u: tuple[float, ...]
    knots_v: tuple[float, ...]


def positive(orientation):
    assert orientation in ("Forward", "Reversed"), orientation
    return 1 if orientation == "Forward" else -1


def check_rectangular_trim(trims, u, v):
    """Check all four oriented line pcurves, including both seam uses."""
    corners = ((u[0], v[0]), (u[-1], v[0]), (u[-1], v[-1]), (u[0], v[-1]))
    sides = list(zip(corners, corners[1:] + corners[:1], strict=True))
    for evaluate, lo, hi, sign in trims:
        ends = np.array([evaluate(t) for t in ((lo, hi) if sign > 0 else (hi, lo))])
        [side] = [side for side in sides if np.allclose(ends, side, rtol=0, atol=UV_ROUNDING)]
        assert np.allclose(evaluate((lo + hi) / 2), ends.mean(axis=0), rtol=0, atol=UV_ROUNDING)
        sides.remove(side)
    assert not sides, sides


def cap_patch(rim, knots, axes, origin, sign):
    # The midpoint of the opposed rim points is interior. The fan Jacobian
    # must keep its sign on the whole trim at every quadrature refinement.
    start, stop = knots[0], knots[-1]
    seam, tangent = rim(start)
    np.testing.assert_allclose(seam, rim(stop)[0], rtol=0, atol=UV_ROUNDING)
    center = (seam + rim((start + stop) / 2)[0]) / 2
    normal = np.cross(*axes)
    winding = np.sign(np.cross((seam - center) @ axes, tangent @ axes) @ normal)
    assert winding

    def evaluate(t, r):
        point, tangent = rim(t)
        radial = (point - center) @ axes
        jacobian = np.cross(radial, tangent @ axes)
        assert winding * (jacobian @ normal) > 0
        # The second value is the outward oriented area vector.
        return origin + center @ axes + r * radial, sign * winding * r * jacobian

    return Patch(evaluate, knots, (0.0, 1.0))


def gauss_nodes(knots, order, divisions):
    nodes, weights = leggauss(order)
    for start, stop in zip(knots, knots[1:]):
        breaks = np.linspace(start, stop, divisions + 1)
        for lo, hi in zip(breaks, breaks[1:]):
            scale = (hi - lo) / 2
            yield from zip(lo + (1 + nodes) * scale, weights * scale, strict=True)


def flux(point, normal):
    """Four equivalent divergence fields on an exactly closed boundary."""
    offset = point - ORIGIN
    radial = (offset @ normal) / 3
    axial = offset * normal
    volume = np.r_[radial, axial]
    moments = volume[:, None] * (ORIGIN + offset * FLUX_FACTORS)
    return np.column_stack((np.full(4, np.linalg.norm(normal)), volume, moments))


def integrate(patches):
    history = []
    for order, divisions in REFINEMENTS:
        by_face = {}
        for role, (evaluate, knots_u, knots_v) in patches.items():
            terms = []
            for (u, wu), (v, wv) in product(
                gauss_nodes(knots_u, order, divisions), gauss_nodes(knots_v, order, divisions)
            ):
                terms.append((wu * wv * flux(*evaluate(u, v))).ravel())
            by_face[role] = np.array([fsum(column) for column in zip(*terms, strict=True)]).reshape(4, 5)
        total = sum(by_face.values())
        history.append(
            {
                "order": order,
                "divisions_per_span": divisions,
                "total": total.tolist(),
                "by_face_radial": {role: items[0].tolist() for role, items in by_face.items()},
            }
        )
    tail = np.array([row["total"] for row in history[-3:]])
    finest = tail[-1]
    # The last two refinements give an empirical error estimate. Add a
    # floating-point allowance scaled in each measure's units, including
    # those with near-zero results due to symmetry.
    length = 0.4  # Rounded up from the frozen box diagonal.
    scale = finest[0, 0] * np.array([1, length, length**2, length**2, length**2])
    error = np.max(np.abs(np.diff(tail, axis=0)), axis=0) + 32 * np.finfo(float).eps * scale
    return {
        "refinements": history,
        "roundoff_and_refinement_estimate": error.tolist(),
        "centroid": (finest[0, 2:] / finest[0, 1]).tolist(),
    }


def pack(volume, area, centroid):
    return [area, volume, *(volume * np.asarray(centroid))]


def oracle_patches(shape):
    from OCP.BRepAdaptor import BRepAdaptor_Curve2d, BRepAdaptor_Surface
    from OCP.BRepTools import BRepTools_WireExplorer
    from OCP.GeomAbs import GeomAbs_BSplineCurve, GeomAbs_Line
    from OCP.TopAbs import TopAbs_FORWARD, TopAbs_REVERSED
    from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Vec, gp_Vec2d

    faces = shape.Faces()
    assert sorted(face.geomType() for face in faces) == ["BSPLINE", "PLANE", "PLANE"]
    orientation = {TopAbs_FORWARD: 1, TopAbs_REVERSED: -1}
    patches = {}
    for cq_face in faces:
        face = cq_face.wrapped
        surface = BRepAdaptor_Surface(face)
        sign = orientation[face.Orientation()]
        [wire] = cq_face.Wires()
        explorer = BRepTools_WireExplorer(wire.wrapped, face)
        curves = []
        while explorer.More():
            edge = explorer.Current()
            curve = BRepAdaptor_Curve2d(edge, face)
            curves.append((curve, orientation[edge.Orientation()]))
            explorer.Next()

        if cq_face.geomType() == "BSPLINE":
            spline = surface.BSpline()
            u, v = tuple(spline.UKnots()), tuple(spline.VKnots())
            assert all(curve.GetType() == GeomAbs_Line for curve, _ in curves)
            check_rectangular_trim(
                [
                    (lambda t, c=c: c.Value(t).Coord(), c.FirstParameter(), c.LastParameter(), s)
                    for c, s in curves
                ],
                u,
                v,
            )

            def evaluate(u, v, surface=surface, sign=sign):
                p, du, dv = gp_Pnt(), gp_Vec(), gp_Vec()
                surface.D1(u, v, p, du, dv)
                return np.array(p.Coord()), sign * np.cross(du.Coord(), dv.Coord())

            patches["side"] = Patch(evaluate, u, v)
        else:
            [(curve, _)] = curves
            assert curve.GetType() == GeomAbs_BSplineCurve
            knots = tuple(curve.BSpline().Knots())
            assert (knots[0], knots[-1]) == (curve.FirstParameter(), curve.LastParameter())
            plane = surface.Plane().Position()
            axes = np.array([plane.XDirection().Coord(), plane.YDirection().Coord()])
            origin = np.array(plane.Location().Coord())

            def rim(t, curve=curve):
                p, d = gp_Pnt2d(), gp_Vec2d()
                curve.D1(t, p, d)
                return np.array(p.Coord()), np.array(d.Coord())

            role = "first_cap" if origin[0] < ORIGIN[0] else "last_cap"
            assert role not in patches
            patches[role] = cap_patch(rim, knots, axes, origin, sign)
    assert set(patches) == {"side", "first_cap", "last_cap"}
    return patches


def run_oracle(capture):
    from OCP.BRepGProp import BRepGProp
    from OCP.GProp import GProp_GProps

    namespace = {}
    exec(oracle_program(3), namespace)  # noqa: S102 - the local reduction
    shape = namespace["result"]

    def gprop(*options):
        volume, area = GProp_GProps(), GProp_GProps()
        v_error = BRepGProp.VolumeProperties_s(shape.wrapped, volume, *options)
        a_error = BRepGProp.SurfaceProperties_s(shape.wrapped, area, *options)
        return {
            "measures": pack(volume.Mass(), area.Mass(), volume.CentreOfMass().Coord()),
            "reported_relative_area_error": a_error,
            "reported_relative_volume_error": v_error,
        }

    default = gprop()
    frozen = json.loads((FIXTURE / "expected.json").read_text())["three-circle"]["measures"]
    np.testing.assert_allclose(
        default["measures"],
        pack(frozen["volume"], frozen["area"], frozen["centroid"]),
        rtol=1e-13,
        atol=1e-17,
    )
    write_json(
        capture / "oracle-measures.json",
        {
            "default": default,
            "adaptive": {str(eps): gprop(eps) for eps in (1e-8, 1e-11, 1e-13)},
            "independent": integrate(oracle_patches(shape)),
        },
    )


def bernstein(degree, t):
    return np.array([comb(degree, i) * t**i * (1 - t) ** (degree - i) for i in range(degree + 1)])


def span_basis(knots, degree):
    # This fixture has clamped Bézier pieces with degree-fold inner knots.
    # The adjacent pieces share their endpoint control row.
    breaks, multiplicity = np.unique(knots, return_counts=True)
    assert list(multiplicity) == [degree + 1, *([degree] * (len(breaks) - 2)), degree + 1]

    def at(t):
        span = np.clip(np.searchsorted(breaks, t, side="right") - 1, 0, len(breaks) - 2)
        lo, hi = breaks[span : span + 2]
        s = (t - lo) / (hi - lo)
        previous = bernstein(degree - 1, s)
        derivative = degree * (np.r_[0, previous] - np.r_[previous, 0]) / (hi - lo)
        return slice(span * degree, (span + 1) * degree + 1), bernstein(degree, s), derivative

    return tuple(breaks), at


def homogeneous(spline, dimensions):
    points = np.array(spline["control_points"]).reshape(*dimensions, -1)
    weights = np.array(spline["weights"]).reshape(*dimensions, 1)
    return np.concatenate([points * weights, weights], axis=-1)


def rational_point(point, *derivatives):
    position = point[:-1] / point[-1]
    return (position, *((d[:-1] - position * d[-1]) / point[-1] for d in derivatives))


def arris_patches(record):
    model = record["model"]

    def get(table, id):
        row = model[table][id["index"]]
        assert row["generation"] == id["generation"]
        return row["value"]

    body = get("bodies", record["body"]["id"])
    [shell] = body["shells"]
    patches = {}
    faces = get("shells", shell["id"])["faces"]
    for face in faces:
        entity = get("faces", face["id"])
        surface = get("surfaces", entity["surface"])
        sign = positive(record["body"]["orientation"]) * positive(shell["orientation"]) * positive(
            face["orientation"]
        )
        [loop] = entity["loops"]
        trims = []
        for use in loop["coedges"]:
            pcurve = get("curve2s", use["pcurve"])
            edge = get("edges", use["edge"])["geometry"]["Curve"]
            lo, hi = edge["range"]["lo"], edge["range"]["hi"]
            trims.append((pcurve, lo, hi, positive(use["orientation"])))

        if "Nurbs" in surface:
            spline = surface["Nurbs"]
            degree_u, degree_v = spline["degree"]
            u, basis_u = span_basis(spline["knots"][0], degree_u)
            v, basis_v = span_basis(spline["knots"][1], degree_v)
            lines = []
            for pcurve, lo, hi, direction in trims:
                line = pcurve["Line"]
                start, vector = np.array(line["origin"]), np.array(line["direction"])
                lines.append((lambda t, a=start, d=vector: a + t * d, lo, hi, direction))
            check_rectangular_trim(lines, u, v)
            net = homogeneous(spline, ((len(u) - 1) * degree_u + 1, (len(v) - 1) * degree_v + 1))

            def side(u, v, net=net, bu=basis_u, bv=basis_v, sign=sign):
                i, a, da = bu(u)
                j, b, db = bv(v)
                patch = net[i, j]
                rows, dv_rows = np.einsum("ijk,j->ik", patch, b), np.einsum("ijk,j->ik", patch, db)
                p, du, dv = rational_point(a @ rows, da @ rows, a @ dv_rows)
                return p, sign * np.cross(du, dv)

            patches["side"] = Patch(side, u, v)
        else:
            [(pcurve, lo, hi, _)] = trims
            spline = pcurve["Nurbs"]
            knots, basis = span_basis(spline["knots"], spline["degree"])
            assert (knots[0], knots[-1]) == (lo, hi)
            net = homogeneous(spline, (len(spline["control_points"]),))
            frame = surface["Plane"]["frame"]
            axes = np.array([frame["x"], frame["y"]])
            origin = np.array(frame["origin"])

            def rim(t, net=net, basis=basis):
                span, coefficients, derivative = basis(t)
                return rational_point(coefficients @ net[span], derivative @ net[span])

            role = "first_cap" if origin[0] < ORIGIN[0] else "last_cap"
            assert role not in patches
            patches[role] = cap_patch(rim, knots, axes, origin, sign)
    assert set(patches) == {"side", "first_cap", "last_cap"}
    return patches


def run_arris(capture):
    import arris

    workers = json.loads((capture / "workers.json").read_text())
    frozen = workers["frozen-prediction"]
    assert (frozen["status"], frozen["message"]) == ("unsupported_api", "Solid.makeLoft")
    output = {}
    for program in ("three-default", "three-explicit"):
        data = (capture / f"{program}.body").read_bytes()
        assert hashlib.sha256(data).hexdigest() == BODY_DIGESTS[program]
        model = arris.Model()
        body = model.read_body(data).body
        report = model.check(body, "full")
        assert report.ok and not report.unchecked, str(report)
        mass = model.mass_properties(body)
        measured = pack(mass.volume, mass.area, mass.centroid)
        worker = workers[program]["measures"]
        np.testing.assert_array_equal(measured, pack(worker["volume"], worker["area"], worker["centroid"]))
        output[program] = {
            "native": measured,
            "independent": integrate(arris_patches(json.loads(model.write_body_json(body)))),
        }
    write_json(capture / "arris-measures.json", output)


def summarize(capture):
    oracle = json.loads((capture / "oracle-measures.json").read_text())
    candidates = json.loads((capture / "arris-measures.json").read_text())
    frozen = json.loads((FIXTURE / "expected.json").read_text())["three-circle"]["measures"]
    diagonal = np.linalg.norm(np.ptp(frozen["bounds"], axis=0))

    def independent(body):
        items = body["independent"]
        return np.array(items["refinements"][-1]["total"]), np.array(
            items["roundoff_and_refinement_estimate"]
        )

    def gym_deltas(ours, theirs):
        relative = np.abs(ours[:2] - theirs[:2]) / np.maximum(np.abs(ours[:2]), np.abs(theirs[:2]))
        distance = np.linalg.norm(ours[2:] / ours[1] - theirs[2:] / theirs[1])
        return {"area": relative[0], "volume": relative[1], "centroid": distance / diagonal}

    def centroid_interval(measures, error):
        volume, moments = measures[:, 1, None], measures[:, 2:]
        volume_error, moment_error = error[:, 1, None], error[:, 2:]
        assert np.all(volume > volume_error)
        corners = np.array(
            [
                (moments + moment_sign * moment_error) / (volume + volume_sign * volume_error)
                for moment_sign, volume_sign in product((-1, 1), repeat=2)
            ]
        )
        return corners.min(axis=0), corners.max(axis=0)

    gprop = np.array(oracle["default"]["measures"])
    reference, reference_error = independent(oracle)
    output = {}
    for name, body in candidates.items():
        native = np.array(body["native"])
        own, own_error = independent(body)
        geometry, geometry_error = own - reference, own_error + reference_error
        own_lo, own_hi = centroid_interval(own, own_error)
        ref_lo, ref_hi = centroid_interval(reference, reference_error)
        centroid_lo = (own_lo - ref_hi).min(axis=0)
        centroid_hi = (own_hi - ref_lo).max(axis=0)
        nearest = np.maximum(0, np.maximum(centroid_lo, -centroid_hi))
        farthest = np.maximum(abs(centroid_lo), abs(centroid_hi))
        output[name] = {
            "candidate_native_minus_independent": (native - own[0]).tolist(),
            "oracle_independent_minus_default": (reference[0] - gprop).tolist(),
            "candidate_native_minus_oracle_default": (native - gprop).tolist(),
            "geometry_radial": geometry[0].tolist(),
            "geometry_interval_over_gauges": [
                (geometry - geometry_error).min(axis=0).tolist(),
                (geometry + geometry_error).max(axis=0).tolist(),
            ],
            "gym_deltas": gym_deltas(native, gprop),
            "independent_deltas": gym_deltas(own[0], reference[0]),
            "centroid_difference_interval": [centroid_lo.tolist(), centroid_hi.tolist()],
            "normalized_centroid_distance_interval": [
                np.linalg.norm(nearest) / diagonal,
                np.linalg.norm(farthest) / diagonal,
            ],
        }
    write_json(
        capture / "measure-budget.json",
        {
            "measure_order": FIELDS,
            "flux_order": GAUGES,
            "oracle_box_diagonal": diagonal,
            "adaptive_minus_oracle_independent": {
                eps: (np.array(report["measures"]) - reference[0]).tolist()
                for eps, report in oracle["adaptive"].items()
            },
            "comparisons": output,
        },
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", choices=["oracle", "candidate", "summary"])
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    {"oracle": run_oracle, "candidate": run_arris, "summary": summarize}[args.runner](args.capture)
