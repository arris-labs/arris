"""Check polygon loft correspondence against the pinned prefixes and controls."""

import argparse
import json
import resource
import runpy
import subprocess
import sys
from collections import Counter
from dataclasses import asdict
from hashlib import sha256
from importlib.metadata import version
from math import cos, dist, sin, ulp
from pathlib import Path
from time import perf_counter

from polygon_loft import LoftCorrespondenceError, WireOrder, loft_polygons
from prefix_witness import (
    AREA_EPSILONS,
    FIXTURES,
    SAMPLES,
    STEMS,
    adaptive_area,
    differences,
    read,
    save,
    sections,
    vertex_index,
)

sys.path.insert(0, str(FIXTURES.parent))
from benchcad_loft_probe import provenance_summary

DEADLINE = 30
MEMORY = 512 * 1024 * 1024
WORKERS = 5
GEOMETRY_LIMITS = {"volume": 1e-9, "area": 1e-9, "centroid": 1e-9, "bounds": 1e-6}
ORACLE_CONTROLS = Path(__file__).with_name("oracle-controls.json")
PREFIX_COMPARISON = Path(__file__).with_name("prefix-comparison.json")
LINEAR_TOLERANCE = 1e-7  # The release wheel's model tolerance, asserted in check().


def reindex(vertices, start, winding):
    return [
        vertices[index] for index in WireOrder(start, winding).indices(len(vertices))
    ]


def control_inputs():
    first = [(0, 0), (5, 0), (6, 2), (4, 5), (0, 3)]
    middle = [(0.8, -1), (7, 0), (7, 2), (3.4, 4.4), (-0.5, 2.1)]
    last = [(0.1, 0), (4, 0), (4.5, 1.8), (3, 3.8), (0, 2.3)]

    def positioned(rings, pose=False):
        # A proper rigid rotation whose normal is oblique to all three world
        # axes, followed by a translation. The columns form a right-handed frame.
        x = (1 / 3, 2 / 3, -2 / 3) if pose else (1, 0, 0)
        z = (2 / 3, 1 / 3, 2 / 3) if pose else (0, 0, 1)
        origin = (13, -17, 7) if pose else (0, 0, 0)
        return [
            (tuple(a + h * n for a, n in zip(origin, z, strict=True)), x, z, vertices)
            for h, vertices in zip((0, 3, 9), rings, strict=True)
        ]

    yield "asymmetric", positioned((first, middle, last))
    shifted = (first, reindex(middle, 2, 1), reindex(last, 1, 1))
    yield "shifted", positioned(shifted)
    reversed_middle = (first, reindex(middle, 2, -1), reindex(last, 1, 1))
    yield "reversed", positioned(reversed_middle)
    yield "posed", positioned(reversed_middle, pose=True)
    yield (
        "shifted_anchor",
        positioned(tuple(reindex(ring, 1, 1) for ring in (first, middle, last))),
    )

    square = [(-3, -3), (3, -3), (3, 3), (-3, 3)]
    diamond = [(0, -4), (4, 0), (0, 4), (-4, 0)]
    for name, angle in (
        ("symmetric", 0),
        ("near_tie", LINEAR_TOLERANCE / 64),
        ("resolved_tie", LINEAR_TOLERANCE * 8),
    ):
        rotated = [
            (x * cos(angle) - y * sin(angle), x * sin(angle) + y * cos(angle))
            for x, y in diamond
        ]
        yield (
            name,
            [
                ((0, 0, 0), (1, 0, 0), (0, 0, 1), square),
                ((0, 0, 10), (1, 0, 0), (0, 0, 1), rotated),
            ],
        )


def oracle_shape(inputs):
    import cadquery as cq

    frames = [cq.Plane(origin=origin, xDir=x, normal=z) for origin, x, z, _ in inputs]
    outlines = [
        [frame.toWorldCoords(uv).toTuple() for uv in vertices]
        for frame, (_, _, _, vertices) in zip(frames, inputs, strict=True)
    ]
    wires = [
        cq.Workplane(frame).polyline(vertices).close().val()
        for frame, (_, _, _, vertices) in zip(frames, inputs, strict=True)
    ]
    return cq.Solid.makeLoft(wires), outlines


def rail_samples(shape, outlines, normal):
    from OCP.BRep import BRep_Tool
    from OCP.BRepAdaptor import BRepAdaptor_Curve

    def height(point):
        return sum(x * z for x, z in zip(point, normal, strict=True))

    rails = {}
    for edge in shape.Edges():
        curve = BRepAdaptor_Curve(edge.wrapped)
        tolerance = BRep_Tool.Tolerance_s(edge.wrapped)
        first, last = curve.FirstParameter(), curve.LastParameter()
        p, q = (curve.Value(t).Coord() for t in (first, last))
        if abs(height(p) - height(q)) <= tolerance:
            continue
        if height(p) > height(q):
            first, last, p, q = last, first, q, p

        def at(v, curve=curve, first=first, last=last):
            return curve.Value(first + v * (last - first)).Coord()

        start = vertex_index(p, outlines[0], tolerance)
        finish = vertex_index(q, outlines[-1], tolerance)
        assert start not in rails
        row = {"indices": [start, finish], "samples": [at(v) for v in SAMPLES]}
        if len(outlines) == 3:
            lo, hi = 0.0, 1.0
            wanted = height(outlines[1][0])
            for _ in range(53):
                middle = (lo + hi) / 2
                if height(at(middle)) < wanted:
                    lo = middle
                else:
                    hi = middle
            v = (lo + hi) / 2
            row["indices"].insert(1, vertex_index(at(v), outlines[1], tolerance))
            row["middle_parameter"] = v
        rails[start] = row
    assert len(rails) == len(outlines[0])
    return [rails[i] for i in range(len(rails))]


def oracle(capture, worker_path):
    worker = runpy.run_path(str(worker_path))
    records = {}
    for name, inputs in control_inputs():
        shape, outlines = oracle_shape(inputs)
        assert shape.isValid() and len(shape.Solids()) == 1, name
        (capture / f"{name}-oracle.step").write_text(worker["_step_text"](shape))
        records[name] = {
            "measures": {
                **worker["_measures"](shape),
                "area": adaptive_area(shape, AREA_EPSILONS[-1])["area"],
            },
            "rails": rail_samples(shape, outlines, inputs[0][2]),
        }
    save(capture / ORACLE_CONTROLS.name, records)


def full(model, body):
    report = model.check(body, "full")
    assert report.ok and not report.violations and not report.unchecked, report
    assert model.body_kind(body) == "solid" and report.euler.shells == 1
    return {
        "solids": 1,
        "faces": report.euler.faces,
        "shells": report.euler.shells,
        "genus": report.euler.genus,
        "full": {
            "violations": len(report.violations),
            "unchecked": len(report.unchecked),
        },
    }


def measure(model, body, *, tight):
    mass = model.mass_properties(body)
    face_kinds = Counter(model.surface(face).kind for face in model.faces(body))
    return {
        "volume": mass.volume,
        "area": mass.area,
        "centroid": mass.centroid,
        "bounds": model.tight_bounds(body) if tight else model.bounds(body),
        "face_kinds": sorted(face_kinds.items()),
    }


def audited_provenance(model, body, provenance):
    expected = {
        body,
        *model.shells(body),
        *model.faces(body),
        *model.edges(body),
        *model.vertices(body),
    }
    outputs = []
    for role, entities in provenance.generated:
        assert role.kind == "loft" and len(entities) == 1
        assert provenance.generated_from(role) == entities
        assert provenance.origins(entities[0]) == [("generated", role)]
        outputs.extend(entities)
    assert set(outputs) == expected and len(outputs) == len(expected)
    assert not provenance.modified and not provenance.deleted
    return provenance_summary(provenance)


def audit_body(solid, path, *, tight=False, full_before=True):
    import arris

    model, body, provenance = solid.model, solid.body, solid.last
    before = full(model, body) if full_before else None
    original_provenance = audited_provenance(model, body, provenance)
    native = model.write_body(body)
    with_provenance = model.write_body(body, provenance)
    loaded_model = arris.Model()
    loaded = loaded_model.read_body(with_provenance)
    after = full(loaded_model, loaded.body)
    if before is not None:
        assert before == after, (before, after)
    assert (
        audited_provenance(loaded_model, loaded.body, loaded.translated())
        == original_provenance
    )
    assert loaded_model.write_body(loaded.body, loaded.translated()) == with_provenance
    path.with_suffix(".body").write_bytes(with_provenance)
    path.with_suffix(".step").write_text(model.write_step([body]))
    return {
        "pre_read": before,
        "read_back": {**after, **measure(loaded_model, loaded.body, tight=tight)},
        "native_sha256": sha256(native).hexdigest(),
        "native_with_provenance_sha256": sha256(with_provenance).hexdigest(),
        "provenance": original_provenance,
    }


def check_measures(measured, reference):
    deltas = differences(measured, reference)
    assert all(abs(deltas[name]) <= limit for name, limit in GEOMETRY_LIMITS.items()), (
        deltas
    )
    assert (measured["solids"], measured["faces"]) == (
        reference["solids"],
        reference["faces"],
    )
    return deltas


def prefix(capture, stem, full_before):
    resource.setrlimit(resource.RLIMIT_AS, (MEMORY, MEMORY))
    import arris
    from arris.build import Workplane

    start = perf_counter()
    inputs = [
        (Workplane.XZ(-p[0][1]), [(x, z) for x, _, z in p]) for p in sections(stem)
    ]
    solid, alignment = loft_polygons(inputs, arris.Model())
    result = audit_body(solid, capture / stem, full_before=full_before)
    result["seconds"] = perf_counter() - start
    print(json.dumps({"alignment": asdict(alignment), **result}))


def check_prefixes(capture):
    from arris_gym.fidelity import OracleReport, compare
    from arris_gym.sandbox import (
        BodyRef,
        Dialect,
        ExecResult,
        Measures,
        Status,
        Versions,
    )

    witnesses = read(PREFIX_COMPARISON)
    versions = Versions(
        **{
            name.replace("-", "_"): version(name)
            for name in ("arris", "numpy", "arris-gym")
        }
    )
    output = {}
    diagnostics = {}
    for stem in STEMS:
        witness = witnesses[stem]
        oracle_report = read(
            FIXTURES / f"benchcad-helical-gear-{stem}" / "oracle-report.json"
        )
        oracle = OracleReport.model_validate(oracle_report)
        pinned = oracle_report["measures"]
        reference = {
            **pinned,
            "area": witness["cadquery_adaptive_area"][str(AREA_EPSILONS[-1])]["area"],
        }
        matched_case = "matched_oracle_v" if stem == "004294" else "matched_chord"
        command = [
            sys.executable,
            "-E",
            "-s",
            __file__,
            "prefix",
            str(capture),
            "--stem",
            stem,
        ]
        diagnostic = subprocess.run(
            [*command, "--full-before"], text=True, capture_output=True, check=False
        )
        assert diagnostic.returncode == 0, (stem, diagnostic.stderr)
        baseline = json.loads(diagnostic.stdout)
        diagnostics[stem] = baseline
        workers = []
        for _ in range(WORKERS):
            child = subprocess.run(
                command,
                text=True,
                capture_output=True,
                timeout=DEADLINE,
                check=False,
            )
            assert child.returncode == 0, (stem, child.stderr)
            result = json.loads(child.stdout)
            assert result["seconds"] < DEADLINE
            assert all(
                result[key] == baseline[key]
                for key in result
                if key not in {"seconds", "pre_read"}
            )
            assert result["alignment"]["orders"] == witness["oracle_correspondences"]
            assert (
                result["alignment"]["parameters"]
                == witness["arris"][matched_case]["parameters"]
            )
            assert (
                result["native_sha256"]
                == witness["arris"][matched_case]["native_sha256"]
            )
            result["geometry_deltas"] = check_measures(result["read_back"], reference)
            measured = {k: v for k, v in result["read_back"].items() if k != "full"}
            judged = compare(
                ExecResult(
                    status=Status.OK,
                    message="",
                    refusal=None,
                    body=BodyRef.of((capture / f"{stem}.body").read_bytes()),
                    measures=Measures.model_validate(measured),
                    violations=(),
                    program_sha256=oracle.program_sha256,
                    dialect=Dialect.ARRIS,
                    versions=versions,
                    seconds=result["seconds"],
                ),
                oracle,
            )
            result["frozen_deltas"] = judged.deltas.model_dump()
            assert [
                name
                for name, limit in GEOMETRY_LIMITS.items()
                if result["frozen_deltas"][name] > limit
            ] == ["area"]
            assert judged.outcome.value == "unclassified"
            result["frozen_verdict"] = judged.outcome.value
            workers.append(result)
        assert all(
            {k: v for k, v in row.items() if k != "seconds"}
            == {k: v for k, v in workers[0].items() if k != "seconds"}
            for row in workers
        )
        output[stem] = workers
    save(capture / "prefix-workers.json", output)
    save(capture / "prefix-full.json", diagnostics)


def check_controls(capture):
    import arris
    from arris.build import Sketch, Workplane

    expected = read(ORACLE_CONTROLS)
    output = {}
    for name, inputs in control_inputs():
        model = arris.Model()
        assert model.tolerance == LINEAR_TOLERANCE
        placed = [
            (Workplane.of(origin, z, x), vertices) for origin, x, z, vertices in inputs
        ]
        reference = expected[name]
        try:
            solid, alignment = loft_polygons(placed, model)
        except LoftCorrespondenceError as error:
            assert (
                name in {"symmetric", "near_tie"}
                and error.reason == "ambiguous_vertex_pairing"
            )
            assert error.section == 1
            assert error.candidates == (WireOrder(0, 1), WireOrder(3, 1))
            assert error.score_gap <= model.tolerance
            # Use the oracle's chosen pairing directly to check that this
            # rejected ambiguous input still has valid loft geometry.
            indices = [row["indices"][1] for row in reference["rails"]]
            first, second = placed
            sketches = [
                first[0].polygon(first[1]),
                second[0].polygon([second[1][i] for i in indices]),
            ]
            solid = Sketch.loft(sketches, kind="smooth", model=model)
            record = {
                "refusal": error.reason,
                "score_gap": error.score_gap,
                "candidates": [asdict(c) for c in error.candidates],
            }
        else:
            assert name not in {"symmetric", "near_tie"}
            for column, order in enumerate(alignment.orders):
                assert list(order.indices(len(reference["rails"]))) == [
                    row["indices"][column] for row in reference["rails"]
                ], name
            if alignment.parameters is not None:
                middle = alignment.parameters[1]
                assert all(
                    abs(middle - row["middle_parameter"]) <= 8 * ulp(middle)
                    for row in reference["rails"]
                ), (name, middle, reference["rails"])
            record = {"alignment": asdict(alignment)}
        result = audit_body(solid, capture / name, tight=True)
        result["geometry_deltas"] = check_measures(
            result["read_back"], reference["measures"]
        )
        output[name] = {**record, **result}
    save(capture / "control-results.json", output)


def compare_rails(capture):
    import cadquery as cq
    from OCP.IFSelect import IFSelect_RetDone
    from OCP.STEPControl import STEPControl_Reader

    expected = read(ORACLE_CONTROLS)
    output = {}
    for name, inputs in control_inputs():
        _, outlines = oracle_shape(inputs)
        reader = STEPControl_Reader()
        assert reader.ReadFile(str(capture / f"{name}.step")) == IFSelect_RetDone
        assert reader.TransferRoots() == 1
        shape = cq.Shape.cast(reader.OneShape())
        assert shape.isValid() and len(shape.Solids()) == 1
        actual = rail_samples(shape, outlines, inputs[0][2])
        max_deviation = 0.0
        for a, b in zip(actual, expected[name]["rails"], strict=True):
            assert a["indices"] == b["indices"], (name, a, b)
            max_deviation = max(
                max_deviation,
                *(dist(p, q) for p, q in zip(a["samples"], b["samples"], strict=True)),
            )
        assert max_deviation <= LINEAR_TOLERANCE, (name, max_deviation)
        output[name] = max_deviation
    save(capture / "control-rail-deviations.json", output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=("oracle", "check", "prefix", "compare"))
    parser.add_argument("capture", type=Path)
    parser.add_argument("--oracle-worker", type=Path)
    parser.add_argument("--stem", choices=STEMS)
    parser.add_argument("--full-before", action="store_true")
    args = parser.parse_args()
    args.capture.mkdir(parents=True, exist_ok=True)
    if args.stage == "check":
        check_controls(args.capture)
        check_prefixes(args.capture)
    elif args.stage == "compare":
        compare_rails(args.capture)
    elif args.stage == "prefix":
        if args.stem is None:
            parser.error("--stem is required with prefix")
        prefix(args.capture, args.stem, args.full_before)
    elif args.oracle_worker is None:
        parser.error("--oracle-worker is required with oracle")
    else:
        oracle(args.capture, args.oracle_worker)


if __name__ == "__main__":
    main()
