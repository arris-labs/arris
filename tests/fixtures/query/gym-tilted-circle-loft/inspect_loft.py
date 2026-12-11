"""Measure the stored sections, provenance and boxes of the replayed lofts."""

import argparse
import re
from pathlib import Path
from statistics import median
from time import perf_counter_ns

import numpy as np
from replay import CANDIDATES, RECIPE, candidate_program, oracle_program, write_json

SAMPLES = 2001
SAMPLE_FRACTIONS = np.linspace(0.0, 1.0, SAMPLES)
# Gym's geometry comparison uses the kernel's 1e-7 linear tolerance.
SECTION_LIMIT = 1e-7


def drawing_frame(section):
    origin, normal, radius = section
    z = np.asarray(normal) / np.linalg.norm(normal)
    x = np.array([-z[1], z[0], 0])
    return np.asarray(origin), x, np.cross(z, x), z, radius


def circle_errors(points, section):
    origin, x, y, z, radius = drawing_frame(section)
    offsets = points - origin
    u, v = offsets @ x, offsets @ y
    angles = np.unwrap(np.arctan2(v, u))
    return {
        "plane": float(np.max(np.abs(offsets @ z))),
        "radius": float(np.max(np.abs(np.hypot(u, v) - radius))),
        "seam": float(np.linalg.norm(offsets[0] - radius * x)),
        "turns": float((angles[-1] - angles[0]) / (2 * np.pi)),
        "winding_forward": bool(np.all(np.diff(angles) > 0)),
    }


def check_circles(evaluate, sections, parameters):
    reports = []
    for section, v in zip(sections, parameters, strict=True):
        report = circle_errors(np.array([evaluate(u, v) for u in SAMPLE_FRACTIONS]), section)
        assert max(report[key] for key in ("plane", "radius", "seam")) < SECTION_LIMIT, report
        assert report["winding_forward"] and abs(report["turns"] - 1) < SECTION_LIMIT, report
        reports.append(report)
    return reports


def section_parameter(poles, weights):
    origin, _, _, normal, _ = drawing_frame(RECIPE["sections"][1])
    d0, d1, d2 = ((poles - origin) @ normal) * weights
    roots = np.polynomial.polynomial.polyroots([d0, 2 * (d1 - d0), d0 - 2 * d1 + d2])
    [parameter] = [float(root.real) for root in roots if root.imag == 0 and 0 < root.real < 1]
    return parameter


def step_seam_parameter(step):
    # The locked STEP's skin (#40) starts with seam row #41, #42, #43.
    poles = []
    for entity in (41, 42, 43):
        pole = re.search(rf"#{entity} = CARTESIAN_POINT\('',\(([^)]*)\)", step)
        assert pole is not None, entity
        poles.append([float(value) for value in pole[1].split(",")])
    return section_parameter(np.array(poles), [1, 1, 1])


def original_oracle(capture):
    from OCP.Bnd import Bnd_Box
    from OCP.BRepAdaptor import BRepAdaptor_Surface
    from OCP.BRepBndLib import BRepBndLib

    reports = {}
    for count, name in [(2, "two-circle"), (3, "three-circle")]:
        namespace = {}
        exec(oracle_program(count), namespace)  # noqa: S102 - the local reduction
        shape = namespace["result"]
        (side,) = [f for f in shape.Faces() if f.geomType() == "BSPLINE"]
        caps = [f for f in shape.Faces() if f.geomType() == "PLANE"]
        rims = [e for e in shape.Edges() if e.IsClosed()]
        (seam,) = [e for e in shape.Edges() if not e.IsClosed()]
        entities = dict(
            zip(
                ("body", "side", "first cap", "last cap", "seam", "first rim", "last rim"),
                (shape, side, *caps, seam, *rims),
                strict=True,
            )
        )
        boxes = {}
        for role, entity in entities.items():
            box = Bnd_Box()
            BRepBndLib.AddOptimal_s(entity.wrapped, box, False, False)
            corners = box.Get()
            boxes[role] = [corners[:3], corners[3:]]

        spline = BRepAdaptor_Surface(side.wrapped).BSpline()
        u_min, u_max, v_min, v_max = spline.Bounds()
        assert (v_min, v_max) == (0, 1)

        def evaluate(u, v, spline=spline, u_min=u_min, u_max=u_max):
            return spline.Value(u_min + u * (u_max - u_min), v).Coord()

        parameters = [0.0, 1.0]
        if count == 3:
            poles = np.array([spline.Pole(1, i).Coord() for i in range(1, 4)])
            weights = [spline.Weight(1, i) for i in range(1, 4)]
            parameter = section_parameter(poles, weights)
            rounded = step_seam_parameter((capture / "three-circle-oracle.step").read_text())
            assert abs(rounded - RECIPE["section_parameters"][1]) < 1e-14
            assert abs(parameter - rounded) < 1e-11
            parameters.insert(1, parameter)
        sections = RECIPE["sections"][:count]
        reports[name] = {
            "bounds": boxes,
            "parameters": parameters,
            "sections": check_circles(evaluate, sections, parameters),
            "side_degree": [spline.UDegree(), spline.VDegree()],
            "seam_trace": [evaluate(0, v) for v in np.linspace(0, 1, 101)],
        }
        if count == 3:
            reports[name]["parameter_from_step"] = rounded
    write_json(capture / "oracle-geometry.json", reports)


def minimum_budget(model, entity):
    from arris import Interrupted

    lo, hi = 0, 1
    while True:
        try:
            model.tight_bounds(entity, budget=hi)
        except Interrupted:
            lo, hi = hi + 1, 2 * hi
        else:
            break
    while lo < hi:
        mid = (lo + hi) // 2
        try:
            model.tight_bounds(entity, budget=mid)
        except Interrupted:
            lo = mid + 1
        else:
            hi = mid
    return lo


def median_time(query, entity):
    samples = []
    for _ in range(25):
        start = perf_counter_ns()
        query(entity)
        samples.append(perf_counter_ns() - start)
    return median(samples)


def inspect_body(model, body, provenance, sections):
    import arris

    report = model.check(body, "full")
    assert report.ok and not report.unchecked, str(report)
    euler = report.euler
    assert (euler.vertices, euler.edges, euler.faces, euler.loops, euler.shells, euler.genus) == (
        2,
        3,
        3,
        3,
        1,
        0,
    )
    assert model.body_kind(body) == "solid"

    def generated(part, *fields):
        (entity,) = provenance.generated_from(arris.Role("loft", part, 0, *fields))
        return entity

    entities = {
        "body": generated("Body"),
        "side": generated("Side", 0, 0),
        "first cap": generated("StartCap"),
        "last cap": generated("EndCap"),
        "seam": generated("Rise", 0, 0),
        "first rim": generated("StartEdge", 0, 0),
        "last rim": generated("EndEdge", 0, 0),
    }
    assert entities["body"] == body
    boxes = {
        name: {
            "padded": model.bounds(entity),
            "tight": model.tight_bounds(entity),
            "tight_steps": minimum_budget(model, entity),
            "padded_ns_median": median_time(model.bounds, entity),
            "tight_ns_median": median_time(model.tight_bounds, entity),
        }
        for name, entity in entities.items()
    }
    for name, section in (("first", sections[0]), ("last", sections[-1])):
        origin, x, y, _, radius = drawing_frame(section)
        half_box = radius * np.hypot(x, y)
        exact = np.array([origin - half_box, origin + half_box])
        for kind, pads in (("rim", 1), ("cap", 2)):
            box = boxes[f"{name} {kind}"]
            padded = exact + np.array([[-1], [1]]) * pads * model.tolerance
            assert np.allclose(box["tight"], exact, rtol=0, atol=model.tolerance)
            assert np.allclose(box["padded"], padded, rtol=0, atol=model.tolerance / 2)
    for bound in ("padded", "tight"):
        outer = np.array([b[bound] for name, b in boxes.items() if name != "body"])
        assert np.allclose(
            boxes["body"][bound],
            [outer[:, 0].min(axis=0), outer[:, 1].max(axis=0)],
            rtol=0,
            atol=1e-14,
        )
    return {
        "boxes": boxes,
        "euler": str(euler),
        "unchecked": len(report.unchecked),
        "violations": len(report.violations),
        "generated": {
            str(role): [f"{type(entity).__name__} {entity.index}" for entity in entities]
            for role, entities in provenance.generated
        },
    }


def native_candidate(capture):
    import arris

    reports = {}
    for name, count, explicit in CANDIDATES:
        namespace = {}
        exec(candidate_program(count, explicit), namespace)  # noqa: S102 - the local reduction
        solid = namespace["result"]
        model, body, provenance = solid.model, solid.body, solid.provenance
        assert (capture / f"{name}.body").read_bytes() == model.write_body(body)
        with_record = model.write_body(body, provenance)
        (capture / f"{name}-with-provenance.body").write_bytes(with_record)
        (capture / f"{name}-native.json").write_text(model.write_body_json(body, provenance))
        sections = RECIPE["sections"][:count]
        live = inspect_body(model, body, provenance, sections)
        restored = arris.Model()
        imported = restored.read_body(with_record)
        read_back = inspect_body(restored, imported.body, imported.translated(), sections)
        assert live["generated"] == read_back["generated"]
        for entity, boxes in live["boxes"].items():
            for kind in ("padded", "tight", "tight_steps"):
                assert boxes[kind] == read_back["boxes"][entity][kind]

        (side,) = provenance.generated_from(arris.Role("loft", "Side", 0, 0, 0))

        def evaluate(u, v, model=model, side=side):
            return model.frame_at(side, u, v).origin

        parameters = [0.0, 1.0]
        if count == 3:
            a, mid, b = [np.asarray(evaluate(0, v)) for v in (0, 0.5, 1)]
            parameter = section_parameter(np.array([a, 2 * mid - 0.5 * (a + b), b]), [1, 1, 1])
            if explicit:
                assert abs(parameter - RECIPE["section_parameters"][1]) < 1e-14
            parameters.insert(1, parameter)

        reports[name] = {
            "live": live,
            "native": read_back,
            "parameters": parameters,
            "sections": check_circles(evaluate, sections, parameters),
            "seam_trace": [evaluate(0, v) for v in np.linspace(0, 1, 101)],
        }
    write_json(capture / "native-geometry.json", reports)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", choices=["oracle", "candidate"])
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    {"oracle": original_oracle, "candidate": native_candidate}[args.runner](args.capture)
