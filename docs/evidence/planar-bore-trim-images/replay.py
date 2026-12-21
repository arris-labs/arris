"""Trace the pinned Gym planar-bore programs before or after query support."""

import argparse
from collections import Counter, defaultdict
from fractions import Fraction
import json
import math
from pathlib import Path
import runpy

import arris
from arris.build import Solid


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def orientation(shape):
    return 1 if shape["orientation"] == "Forward" else -1


def validate_projection(plane, curve, pcurve):
    basis = (plane["x"], plane["y"])
    if "Circle" in curve:
        spatial = curve["Circle"]
        local = pcurve["Circle"]
        frame = spatial["frame"]
        assert local["radius"] == spatial["radius"]
        for axis in ("x", "y"):
            assert [dot(frame[axis], v) for v in basis] == local["frame"][axis]
        origin, expected = frame["origin"], local["frame"]["origin"]
    else:
        spatial = curve["Line"]
        local = pcurve["Line"]
        assert [dot(spatial["direction"], v) for v in basis] == local["direction"]
        origin, expected = spatial["origin"], local["origin"]
    delta = [a - b for a, b in zip(origin, plane["origin"])]
    assert dot(delta, plane["z"]) == 0
    return [dot(delta, v) for v in basis] == expected


def validate_endpoint(curve, parameter, vertex):
    if "Circle" in curve:
        circle = curve["Circle"]
        assert parameter in (0, math.pi, math.tau)
        frame = circle["frame"]
        sign = -1 if parameter == math.pi else 1
        origin, direction, scale = frame["origin"], frame["x"], sign * circle["radius"]
    else:
        line = curve["Line"]
        origin, direction, scale = line["origin"], line["direction"], parameter
    actual = [
        Fraction(a) + Fraction(b) * Fraction(scale) for a, b in zip(origin, direction)
    ]
    assert actual == list(map(Fraction, vertex))


def validate_wall(cylinder, curve, pcurve, bounds):
    frame = cylinder["frame"]
    axis = frame["origin"]
    assert frame["x"] == [1, 0, 0] and frame["y"] == [0, 1, 0]
    assert frame["z"] == [0, 0, 1] and cylinder["radius"] == 1
    line = pcurve["Line"]
    u, v = line["origin"]
    lo, hi = bounds["lo"], bounds["hi"]
    if "Circle" in curve:
        circle = curve["Circle"]
        rim = circle["frame"]
        assert circle["radius"] == cylinder["radius"] and rim["origin"][:2] == axis[:2]
        assert (
            rim["x"] == frame["x"] and rim["y"] == frame["y"] and rim["z"] == frame["z"]
        )
        assert (lo, hi) in [(0, math.pi), (math.pi, math.tau), (0, math.tau)]
        assert u == (-math.tau if lo == math.pi else 0)
        assert v == rim["origin"][2] - axis[2] and v in (1, 3)
        assert line["direction"] == [1, 0]
    else:
        generator = curve["Line"]
        origin = generator["origin"]
        assert origin[1:] == axis[1:]
        assert generator["direction"] == [0, 0, 1] and (lo, hi) == (1, 3)
        dx = Fraction(origin[0]) - Fraction(axis[0])
        assert (dx == 1 and u in (0, math.tau)) or (
            dx == -1 and u in (-math.pi, math.pi)
        )
        assert v == 0 and line["direction"] == [0, 1]


def trace(doc, face_count, edge_count, circle_count):
    arena = doc["model"]

    def get(kind, ref):
        return arena[kind][ref["index"]]["value"]

    body = get("bodies", doc["body"]["id"])
    uses = defaultdict(list)
    normals = set()
    counts = Counter()
    rims = set()
    for shell in body["shells"]:
        for face in get("shells", shell["id"])["faces"]:
            f = get("faces", face["id"])
            surface = get("surfaces", f["surface"])
            counts["faces"] += 1
            sense = orientation(doc["body"]) * orientation(shell) * orientation(face)
            if "Plane" in surface:
                frame = surface["Plane"]["frame"]
                normals.add(tuple(sense * a for a in frame["z"]))
            for loop in f["loops"]:
                for coedge in loop["coedges"]:
                    edge = get("edges", coedge["edge"])
                    geom = edge["geometry"]["Curve"]
                    curve = get("curves", geom["curve"])
                    for bound, endpoint in (("lo", "start"), ("hi", "end")):
                        validate_endpoint(
                            curve,
                            geom["range"][bound],
                            get("vertices", edge[endpoint])["point"],
                        )
                    uses[coedge["edge"]["index"]].append(sense * orientation(coedge))
                    pcurve = get("curve2s", coedge["pcurve"])
                    if "Plane" in surface:
                        assert validate_projection(frame, curve, pcurve)
                        counts[next(iter(curve))] += 1
                        if "Circle" in curve:
                            world_x = curve["Circle"]["frame"]["origin"][0]
                            local_x = pcurve["Circle"]["frame"]["origin"][0]
                            rims.add((world_x, local_x))
                    else:
                        assert sense == -1
                        validate_wall(surface["Cylinder"], curve, pcurve, geom["range"])
    assert len(uses) == edge_count and all(
        sorted(pair) == [-1, 1] for pair in uses.values()
    )
    assert counts == {"faces": face_count, "Line": 24, "Circle": circle_count}
    assert normals == {(s, 0, 0) for s in (-1, 1)} | {(0, s, 0) for s in (-1, 1)} | {
        (0, 0, s) for s in (-1, 1)
    }

    return rims


def alter_right_cap(doc, candidate):
    arena = doc["model"]

    def get(kind, ref):
        return arena[kind][ref["index"]]["value"]

    for row in arena["faces"]:
        face = row["value"]
        surface = get("surfaces", face["surface"])
        if "Plane" not in surface:
            continue
        for loop in face["loops"]:
            for coedge in loop["coedges"]:
                pcurve = get("curve2s", coedge["pcurve"])
                if "Circle" not in pcurve:
                    continue
                center = pcurve["Circle"]["frame"]["origin"]
                if center[0] <= 10:
                    continue
                assert center[0].hex() == "0x1.c0083126e978ep+3"
                center[0] = math.nextafter(center[0], math.inf)
                edge = get("edges", coedge["edge"])
                curve = get("curves", edge["geometry"]["Curve"]["curve"])
                assert not validate_projection(surface["Plane"]["frame"], curve, pcurve)
                model = arris.Model()
                imported = model.read_body_json(json.dumps(doc))
                check_full(model, imported.body)
                if candidate:
                    evidence = model.world_trim_images(imported.body)
                    assert not evidence.complete and evidence.reason == "chart"
                    assert isinstance(evidence.entity, arris.Edge)
                print("one-ULP cap pcurve mismatch passes Full after JSON import"
                      + (" and returns chart evidence refusal" if candidate else ""))
                return
    raise AssertionError("right cap pcurve missing")


def check_full(model, body):
    verdict = model.check(body, "full")
    assert verdict.ok and not verdict.unchecked


def probe(name, solid, counts, exports, candidate):
    fresh = arris.Model()
    body = fresh.read_body(solid.model.write_body(solid.body)).body
    for phase, model, handle in (
        ("live", solid.model, solid.body),
        ("import", fresh, body),
    ):
        check_full(model, handle)
        evidence = model.world_trim_images(handle)
        if candidate:
            assert evidence.complete
            kinds = [region.kind for region in evidence.regions]
            assert len(kinds) == counts[0]
            assert sum(isinstance(kind, arris.TrimPlanar) for kind in kinds) == 2
            assert {
                kind.normal_xy for kind in kinds if isinstance(kind, arris.TrimVerticalPlanar)
            } == {(1, 0), (-1, 0), (0, 1), (0, -1)}
            assert all(kind.side == "inward" for kind in kinds if isinstance(kind, arris.TrimWall))
        else:
            assert not evidence.complete and evidence.reason == "boundary"
        doc = json.loads(model.write_body_json(handle))
        rims = trace(doc, *counts)
        if exports is not None:
            (exports / f"{name}-{phase}.json").write_text(json.dumps(doc) + "\n")
        if name in ("arris-bore-cap-trim-center", "adjacent"):
            world_x = (
                4.001
                if name == "arris-bore-cap-trim-center"
                else math.nextafter(4.001, math.inf)
            )
            assert rims == {(world_x, float.fromhex("0x1.c0083126e978ep+3"))}
        print(name, phase, *counts, "complete" if candidate else evidence.reason)
        if name == "plate-4001" and phase == "import":
            alter_right_cap(doc, candidate)


def main(root, exports, candidate):
    if exports is not None:
        exports.mkdir(parents=True, exist_ok=True)
    cases = (
        ("regression/arris-bore-cap-trim-center", (7, 15, 2)),
        ("reconstruction/plate-4001", (8, 18, 4)),
        ("reconstruction/plate-4002", (8, 18, 4)),
        ("reconstruction/plate-split-bore", (9, 21, 6)),
    )
    for name, counts in cases:
        result = runpy.run_path(str(root / name / "program.py"))["result"]
        probe(Path(name).name, result, counts, exports, candidate)
    for name, centers, counts in (
        ("adjacent", (math.nextafter(4.001, math.inf),), (7, 15, 2)),
        ("reverse", (4.001, -4.001), (8, 18, 4)),
    ):
        plate = Solid.box((-10, -10, -1), (10, 10, 1))
        tools = tuple(Solid.cylinder((x, 0, -2), (0, 0, 1), 1, 4) for x in centers)
        probe(name, plate.cut(*tools), counts, exports, candidate)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_root", type=Path)
    parser.add_argument("exports", type=Path, nargs="?")
    parser.add_argument("--candidate", action="store_true")
    args = parser.parse_args()
    main(args.fixture_root, args.exports, args.candidate)
