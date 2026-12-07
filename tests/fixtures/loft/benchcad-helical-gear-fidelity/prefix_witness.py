"""Reproduce the two pinned CadQuery prefix witnesses and Arris controls."""

import argparse
import json
import runpy
from hashlib import sha256
from math import dist, ulp
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent.parent
STEMS = ("009003", "004294")
SAMPLES = (0.25, 0.5, 0.75)
SIDE_FRACTION = 0.37
AREA_EPSILONS = (1e-8, 1e-12)


def fixture(stem):
    return FIXTURES / f"benchcad-helical-gear-{stem}"


def read(path):
    return json.loads(path.read_text())


def save(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n")


def sections(stem):
    profiles = [
        step for step in read(fixture(stem) / "fixture.json")["steps"] if step["op"] == "profile"
    ]
    outlines = []
    for profile in profiles:
        plane = profile["plane"]
        assert plane["x"] == [1, 0, 0] and plane["y"] == [0, 0, 1]
        y = plane["origin"][1]
        outer = profile["outer"]
        points = [outer["start"], *(segment["line_to"] for segment in outer["segments"])]
        if points[0] == points[-1]:
            points.pop()
        outlines.append([(x, y, z) for x, z in points])
    assert len({len(points) for points in outlines}) == 1
    return outlines


def vertex_index(point, outline, tolerance):
    matches = [index for index, vertex in enumerate(outline) if dist(point, vertex) <= tolerance]
    assert len(matches) == 1, (point, matches)
    return matches[0]


def check_rail_edges(body, outlines, rails):
    from OCP.BRep import BRep_Tool
    from OCP.BRepAdaptor import BRepAdaptor_Curve

    seen = set()
    maximum_error = 0.0
    for edge in body.Edges():
        curve = BRepAdaptor_Curve(edge.wrapped)
        first, last = curve.FirstParameter(), curve.LastParameter()
        a, b = curve.Value(first).Coord(), curve.Value(last).Coord()
        tolerance = BRep_Tool.Tolerance_s(edge.wrapped)
        if abs(a[1] - b[1]) <= tolerance:
            continue
        if a[1] < b[1]:
            a, b, first, last = b, a, last, first
        start = vertex_index(a, outlines[0], tolerance)
        end = vertex_index(b, outlines[-1], tolerance)
        assert start not in seen and end == rails[start]["section_indices"][-1]
        seen.add(start)
        for v, sample in zip(SAMPLES, rails[start]["points"], strict=True):
            point = curve.Value(first + (last - first) * v).Coord()
            error = dist(point, sample)
            assert error <= tolerance
            maximum_error = max(maximum_error, error)
    assert len(seen) == len(rails)
    return maximum_error


def surface_rails(body, outlines):
    from OCP.BRep import BRep_Tool
    from OCP.BRepAdaptor import BRepAdaptor_Surface

    count = len(outlines[0])
    faces = body.Faces()
    sides = [face for face in faces if face.geomType() != "PLANE"]
    assert len(sides) == count and len(faces) == count + 2
    rails = {}
    interiors = {}
    section_error = 0.0
    interior_error = 0.0
    linear_tolerance = 0.0
    middle_parameters = []
    degrees = set()
    heights = [outline[0][1] for outline in outlines]
    middle = (heights[1] - heights[0]) / (heights[-1] - heights[0])
    for face in sides:
        surface = BRepAdaptor_Surface(face.wrapped)
        spline = surface.BSpline()
        # A nonrational polynomial patch in the observed parameter domain.
        assert not spline.IsURational() and not spline.IsVRational()
        assert spline.NbUKnots() == spline.NbVKnots() == 2
        assert spline.UDegree() <= 2 and spline.VDegree() == len(outlines) - 1
        degrees.add((spline.UDegree(), spline.VDegree()))
        u0, u1 = surface.FirstUParameter(), surface.LastUParameter()
        assert (surface.FirstVParameter(), surface.LastVParameter()) == (0.0, 1.0)
        tolerance = BRep_Tool.Tolerance_s(face.wrapped)
        linear_tolerance = max(linear_tolerance, tolerance)

        def point(u, v, surface=surface):
            return surface.Value(u, v).Coord()

        def middle_v(u):
            # Height decreases from first to last cap for these XZ fixtures.
            y = heights[1]
            lo, hi = 0.0, 1.0
            assert point(u, hi)[1] < y < point(u, lo)[1]
            for _ in range(53):
                mid = (lo + hi) / 2
                if point(u, mid)[1] > y:
                    lo = mid
                else:
                    hi = mid
            v = (lo + hi) / 2
            # Adjacent representable values bracket the same station on all sides.
            assert abs(v - middle) <= 8 * ulp(middle)
            middle_parameters.append(v)
            return v

        side_indices = []
        for u in (u0, u1):
            stations = (0.0, 1.0)
            if len(outlines) == 3:
                stations = (0.0, middle_v(u), 1.0)
            indices = []
            for v, outline in zip(stations, outlines, strict=True):
                value = point(u, v)
                index = vertex_index(value, outline, tolerance)
                section_error = max(section_error, dist(value, outline[index]))
                indices.append(index)
            samples = [point(u, v) for v in SAMPLES]
            start = indices[0]
            if start in rails:
                assert rails[start]["section_indices"] == indices
                assert all(
                    dist(a, b) <= tolerance
                    for a, b in zip(rails[start]["points"], samples, strict=True)
                )
            else:
                rails[start] = {"section_indices": indices, "points": samples}
            side_indices.append(indices)

        left, right = side_indices
        assert (right[0] - left[0]) % count == 1
        u_inside = u0 + (u1 - u0) * SIDE_FRACTION
        if len(outlines) == 3:
            center = point(u_inside, middle_v(u_inside))
            a, b = outlines[1][left[1]], outlines[1][right[1]]
            expected = tuple(
                (1 - SIDE_FRACTION) * x + SIDE_FRACTION * y for x, y in zip(a, b, strict=True)
            )
            error = dist(center, expected)
            assert error <= tolerance
            interior_error = max(interior_error, error)
        interiors[left[0]] = [point(u_inside, v) for v in SAMPLES]

    assert len(rails) == len(interiors) == count
    correspondences = []
    for section, outline in enumerate(outlines):
        order = [rails[i]["section_indices"][section] for i in range(count)]
        matches = [
            {"start": start, "winding": winding}
            for start in range(len(outline))
            for winding in (1, -1)
            if all(j == (start + winding * i) % count for i, j in enumerate(order))
        ]
        assert len(matches) == 1, (section, matches)
        correspondences.append(matches[0])
    return {
        "side_degrees": sorted(degrees),
        "correspondences": correspondences,
        "max_section_vertex_error": section_error,
        "max_rail_edge_error": check_rail_edges(body, outlines, rails),
        "side_linear_tolerance": linear_tolerance,
        "middle_v": middle if middle_parameters else None,
        "middle_v_range": [min(middle_parameters), max(middle_parameters)]
        if middle_parameters
        else None,
        "max_middle_section_interior_error": interior_error if middle_parameters else None,
        "rails": [rails[i] for i in range(count)],
        "interiors": [interiors[i] for i in range(count)],
    }


def adaptive_area(shape, eps):
    from OCP.BRepGProp import BRepGProp
    from OCP.GProp import GProp_GProps

    properties = GProp_GProps()
    estimated_error = BRepGProp.SurfaceProperties_s(shape.wrapped, properties, eps)
    return {"area": properties.Mass(), "estimated_error": estimated_error}


def extract(capture, worker):
    for stem in STEMS:
        prefix = fixture(stem) / "oracle.py"
        source = prefix.read_bytes()
        pinned = read(prefix.with_name("oracle-report.json"))
        assert sha256(source).hexdigest() == pinned["program_sha256"]
        shape = worker["_as_shape"](runpy.run_path(str(prefix))["result"])
        assert shape.isValid()
        assert worker["_measures"](shape) == pinned["measures"]
        step = worker["_step_text"](shape)
        assert worker["_step_sha256"](step) == pinned["step_sha256"]
        (capture / f"{stem}-cadquery.step").write_text(step)

        outlines = sections(stem)
        witness = surface_rails(shape, outlines)
        witness["adaptive_area"] = {str(eps): adaptive_area(shape, eps) for eps in AREA_EPSILONS}
        witness["pinned"] = pinned
        save(capture / f"{stem}-oracle.json", witness)


def rebuild(capture):
    import arris
    from arris.build import Sketch, Workplane

    for stem in STEMS:
        outlines = sections(stem)
        witness = read(capture / f"{stem}-oracle.json")
        correspondence = witness["correspondences"]
        cases = {"drawing_chord": (False, None), "matched_chord": (True, None)}
        if len(outlines) == 3:
            middle = [0.0, witness["middle_v"], 1.0]
            cases.update(
                {
                    "drawing_oracle_v": (False, middle),
                    "matched_oracle_v": (True, middle),
                    "matched_perturbed_v": (True, [0.0, 0.45, 1.0]),
                }
            )

        results = {}
        for case, (match, parameters) in cases.items():
            placed = []
            for outline, entry in zip(outlines, correspondence, strict=True):
                count = len(outline)
                start, winding = (entry["start"], entry["winding"]) if match else (0, 1)
                points = [outline[(start + winding * i) % count] for i in range(count)]
                placed.append(Workplane.XZ(-points[0][1]).polygon([(x, z) for x, _, z in points]))
            solid = Sketch.loft(
                placed, kind="smooth", section_parameters=parameters, model=arris.Model()
            )
            model, body = solid.model, solid.body
            report = model.check(body, "full")
            assert report.ok and not report.violations and not report.unchecked, (
                stem,
                case,
                report,
            )
            assert model.body_kind(body) == "solid" and report.euler.shells == 1
            mass = model.mass_properties(body)
            path = capture / f"{stem}-{case}"
            path.with_suffix(".step").write_text(model.write_step([body]))
            native = model.write_body(body)
            path.with_suffix(".body").write_bytes(native)
            results[case] = {
                "parameters": parameters,
                "volume": mass.volume,
                "area": mass.area,
                "centroid": mass.centroid,
                "bounds": model.bounds(body),
                "solids": 1,
                "faces": report.euler.faces,
                "full": {"violations": len(report.violations), "unchecked": len(report.unchecked)},
                "native_sha256": sha256(native).hexdigest(),
            }
        save(capture / f"{stem}-arris.json", results)


def differences(measured, reference):
    return {
        "volume": (measured["volume"] - reference["volume"])
        / max(measured["volume"], reference["volume"]),
        "area": (measured["area"] - reference["area"]) / max(measured["area"], reference["area"]),
        "centroid": dist(measured["centroid"], reference["centroid"]) / dist(*reference["bounds"]),
        "bounds": max(
            abs(x - y)
            for a, b in zip(measured["bounds"], reference["bounds"], strict=True)
            for x, y in zip(a, b, strict=True)
        ),
    }


def compare(capture, worker):
    import cadquery as cq
    from OCP.IFSelect import IFSelect_RetDone
    from OCP.STEPControl import STEPControl_Reader

    comparison = {}
    for stem in STEMS:
        witness = read(capture / f"{stem}-oracle.json")
        pinned = witness["pinned"]["measures"]
        values = read(capture / f"{stem}-arris.json")
        matched_case = "matched_oracle_v" if stem == "004294" else "matched_chord"
        reader = STEPControl_Reader()
        assert reader.ReadFile(str(capture / f"{stem}-{matched_case}.step")) == IFSelect_RetDone
        assert reader.TransferRoots() == 1
        imported = cq.Shape.cast(reader.OneShape())
        assert imported.isValid()
        actual = surface_rails(imported, sections(stem))
        assert actual["correspondences"] == witness["correspondences"]
        assert [x["section_indices"] for x in actual["rails"]] == [
            x["section_indices"] for x in witness["rails"]
        ]
        deviation = max(
            dist(p, q)
            for originals, rebuilt in (
                (
                    [row["points"] for row in witness["rails"]],
                    [row["points"] for row in actual["rails"]],
                ),
                (witness["interiors"], actual["interiors"]),
            )
            for native, imported_step in zip(originals, rebuilt, strict=True)
            for p, q in zip(native, imported_step, strict=True)
        )
        assert deviation <= min(witness["side_linear_tolerance"], actual["side_linear_tolerance"])
        default = worker["_measures"](imported)
        area_epsilon = AREA_EPSILONS[-1]
        adaptive = adaptive_area(imported, area_epsilon)
        reference = {**pinned, "area": witness["adaptive_area"][str(area_epsilon)]["area"]}
        differences_from_oracle = {
            case: differences(measures, reference) for case, measures in values.items()
        }
        for name, value in differences_from_oracle[matched_case].items():
            assert abs(value) <= (1e-6 if name == "bounds" else 1e-9), (stem, name, value)
        assert abs(differences_from_oracle["drawing_chord"]["volume"]) > 1e-9
        if stem == "004294":
            assert abs(differences_from_oracle["drawing_oracle_v"]["volume"]) > 1e-9
            assert abs(differences_from_oracle["matched_perturbed_v"]["volume"]) > 1e-9
            assert values["matched_chord"]["native_sha256"] == values[matched_case]["native_sha256"]
        assert (values[matched_case]["solids"], values[matched_case]["faces"]) == (
            pinned["solids"],
            pinned["faces"],
        )
        comparison[stem] = {
            "oracle_correspondences": witness["correspondences"],
            "cadquery_middle_v_range": witness["middle_v_range"],
            "cadquery_max_section_vertex_error": witness["max_section_vertex_error"],
            "cadquery_max_rail_edge_error": witness["max_rail_edge_error"],
            "cadquery_max_middle_section_interior_error": witness[
                "max_middle_section_interior_error"
            ],
            "cadquery_side_degrees": witness["side_degrees"],
            "arris_step_side_degrees": actual["side_degrees"],
            "max_step_sample_deviation": deviation,
            "first_oracle_rail": witness["rails"][0],
            "first_oracle_side_interior": witness["interiors"][0],
            "pinned_area": pinned["area"],
            "cadquery_adaptive_area": witness["adaptive_area"],
            "arris_step_default_area": default["area"],
            "arris_step_adaptive_area": adaptive,
            "arris": values,
            "arris_delta_from_pinned": {
                case: differences(measures, pinned) for case, measures in values.items()
            },
            "arris_delta_from_adaptive_area_reference": differences_from_oracle,
        }
    save(capture / "comparison.json", comparison)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=("extract", "rebuild", "compare"))
    parser.add_argument("capture", type=Path)
    parser.add_argument("--oracle-worker", type=Path)
    args = parser.parse_args()
    args.capture.mkdir(parents=True, exist_ok=True)
    if args.stage == "rebuild":
        rebuild(args.capture)
    else:
        if args.oracle_worker is None:
            parser.error("--oracle-worker is required with extract and compare")
        worker = runpy.run_path(str(args.oracle_worker))
        if args.stage == "extract":
            extract(args.capture, worker)
        else:
            compare(args.capture, worker)


if __name__ == "__main__":
    main()
