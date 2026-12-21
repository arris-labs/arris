"""Consume complete oriented plate regions from the native Python binding."""

from collections import defaultdict
from itertools import product
import json
import math
import os
from pathlib import Path
import runpy

import arris
from arris.build import Solid
import pytest


RAYS = ((1, 0), (0, 1), (-1, 0), (0, -1))
PLATE_BOUNDS = ((-10, 10), (-10, 10), (-1, 1))
RIGHT = 4.001
ADJACENT = math.nextafter(RIGHT, math.inf)


def cut_plate(centers):
    plate = Solid.box((-10, -10, -1), (10, 10, 1))
    return plate.cut(*(Solid.cylinder((x, 0, -2), (0, 0, 1), 1, 4) for x in centers))


def position(p):
    return p.shell, p.face, p.loop_index, p.coedge


def inspect(model, body):
    """Check all face and edge occurrences, then snapshot the lossless records."""
    report = model.check(body, "full")
    assert report.ok and not report.unchecked
    payload = model.write_body(body)
    evidence = model.world_trim_images(body)
    assert evidence.complete, (evidence.entity, evidence.reason)
    assert evidence.entity is evidence.reason is None
    assert model.write_body(body) == payload
    regions = evidence.regions
    assert isinstance(regions, tuple)
    assert tuple(r.face for r in regions) == tuple(model.faces(body))
    [shell] = model.shells(body)
    uses = {}
    for face_index, region in enumerate(regions):
        assert region.shell == shell and region.face.model == model
        assert isinstance(region.loops, tuple)
        for loop_index, loop in enumerate(region.loops):
            assert isinstance(loop.uses, tuple)
            reverse_order = body.reversed ^ shell.reversed ^ region.face.reversed
            stored_order = range(len(loop.uses))[::-1 if reverse_order else 1]
            for coedge, use in zip(stored_order, loop.uses):
                key = (0, face_index, loop_index, coedge)
                assert position(use.position) == key and use.edge.model == model
                uses[key] = use
    for use in uses.values():
        opposite = uses[position(use.opposite)]
        assert opposite.opposite == use.position and opposite.position != use.position
        assert use.edge == opposite.edge and use.edge.reversed != opposite.edge.reversed
        image, reverse = use.image, opposite.image
        assert image.start == reverse.end and image.end == reverse.start
        if isinstance(image, arris.TrimArc):
            assert isinstance(reverse, arris.TrimArc)
            assert (image.center, image.radius, image.sweep) == (
                reverse.center, reverse.radius, -reverse.sweep
            )
            assert image.end == RAYS[(RAYS.index(image.start) + 2 * image.sweep) % 4]
            # Every bore rim joins one cap occurrence and one wall occurrence.
            assert {
                type(regions[use.position.face].kind),
                type(regions[opposite.position.face].kind),
            } == {arris.TrimPlanar, arris.TrimWall}
        else:
            assert isinstance(image, arris.TrimLine) and isinstance(reverse, arris.TrimLine)

    snapshot = tuple(
        (r.shell.reversed, r.face.reversed, r.kind, tuple(
            (loop.role, tuple(
                (position(u.position), u.edge.reversed, u.image, position(u.opposite))
                for u in loop.uses
            ))
            for loop in r.loops
        ))
        for r in regions
    )
    return regions, snapshot


def sectors(start, sweep):
    """Expand a directed half- or full-turn interval into cardinal quarters."""
    assert abs(sweep) in (1, 2)
    first = RAYS.index(start) + 2 * min(0, sweep)
    return [(first + i) % 4 for i in range(2 * abs(sweep))]


def rectangle(loop, axis, sign, height):
    bounds = list(PLATE_BOUNDS)
    bounds[axis] = (height,)
    images = [u.image for u in loop.uses]
    assert len(images) == 4 and all(isinstance(i, arris.TrimLine) for i in images)
    assert {i.start for i in images} == set(product(*bounds))
    for image, next_image in zip(images, images[1:] + images[:1]):
        assert image.end == next_image.start
        assert sum(a != b for a, b in zip(image.start, image.end)) == 1
    j, k = (axis + 1) % 3, (axis + 2) % 3
    area_twice = sum(i.start[j] * i.end[k] - i.start[k] * i.end[j] for i in images)
    assert sign * area_twice > 0


def coverage(regions, split_center=None):
    """Recover the oriented box and every complete through bore from the records."""
    planes = []
    holes = []
    walls = defaultdict(list)
    for region in regions:
        kind = region.kind
        [outer] = [loop for loop in region.loops if loop.role == "outer"]
        inner = [loop for loop in region.loops if loop.role == "inner"]
        assert len(region.loops) == 1 + len(inner)
        if isinstance(kind, arris.TrimWall):
            assert not inner and kind.side == "inward" and kind.sweep < 0
            assert len(outer.uses) == 4
            arcs = [u.image for u in outer.uses if isinstance(u.image, arris.TrimArc)]
            assert sorted((a.center, a.radius, a.sweep) for a in arcs) == [
                ((*kind.axis, kind.low), kind.radius, kind.sweep),
                ((*kind.axis, kind.high), kind.radius, -kind.sweep),
            ]
            swept = sorted(sectors(kind.start, kind.sweep))
            assert all(sorted(sectors(a.start, a.sweep)) == swept for a in arcs)
            walls[(*kind.axis, kind.radius, kind.low, kind.high)].append(swept)
            continue

        if isinstance(kind, arris.TrimPlanar):
            axis, sign = 2, kind.normal_z
        else:
            assert isinstance(kind, arris.TrimVerticalPlanar) and not inner
            assert kind.normal_xy in RAYS
            axis = 0 if kind.normal_xy[0] else 1
            sign = kind.normal_xy[axis]
        height = kind.origin[axis]
        rectangle(outer, axis, sign, height)
        planes.append((axis, sign, height))
        for loop in inner:
            arcs = [u.image for u in loop.uses]
            assert arcs and all(isinstance(a, arris.TrimArc) for a in arcs)
            [center] = {a.center for a in arcs}
            [radius] = {a.radius for a in arcs}
            assert center[2] == height
            assert all(a.sweep * sign < 0 for a in arcs)
            assert sorted(q for a in arcs for q in sectors(a.start, a.sweep)) == list(range(4))
            for arc, next_arc in zip(arcs, arcs[1:] + arcs[:1]):
                assert arc.end == next_arc.start
            holes.append((center, radius))

    assert sorted(planes) == [
        (axis, sign, height)
        for axis, bounds in enumerate(PLATE_BOUNDS)
        for sign, height in zip((-1, 1), bounds)
    ]
    for (x, _, _, low, high), spans in walls.items():
        assert (low, high) == (-1, 1)
        assert sorted(q for span in spans for q in span) == list(range(4))
        expected_widths = [2, 2] if x == split_center else [4]
        assert sorted(map(len, spans)) == expected_widths
    assert sorted(holes) == sorted(
        ((x, y, z), radius)
        for x, y, radius, low, high in walls
        for z in (low, high)
    )
    return tuple(sorted(planes)), tuple(sorted(walls))


def test_plate_handles_controls_and_exact_centers():
    signatures = []
    local_centers = []
    for center in (RIGHT, ADJACENT):
        solid = cut_plate((center,))
        model, body = solid.model, solid.body
        payload = model.write_body(body)
        evidence = model.world_trim_images(body)
        imported = arris.Model()
        read = imported.read_body(payload).body
        with pytest.raises(arris.ForeignHandleError):
            imported.world_trim_images(body)
        with pytest.raises(arris.ForeignHandleError):
            imported.face_frame(evidence.regions[0].face)

        snapshots = []
        for owner, handle in ((model, body), (imported, read)):
            regions, snapshot = inspect(owner, handle)
            snapshots.append(snapshot)
            signature = coverage(regions)
            assert signature[1] == ((center, 0, 1, -1, 1),)
            exact_x = [r.kind.axis[0] for r in regions if isinstance(r.kind, arris.TrimWall)]
            exact_x += [
                u.image.center[0]
                for r in regions for loop in r.loops for u in loop.uses
                if isinstance(u.image, arris.TrimArc)
            ]
            assert len(exact_x) == 5 and all(x.hex() == center.hex() for x in exact_x)
            doc = json.loads(owner.write_body_json(handle))
            [local_x] = {
                row["value"]["Circle"]["frame"]["origin"][0]
                for row in doc["model"]["curve2s"] if "Circle" in row["value"]
            }
            local_centers.append(local_x)
        assert snapshots[0] == snapshots[1]
        signatures.append(signature)

        [vertical] = [
            r.kind for r in evidence.regions
            if isinstance(r.kind, arris.TrimVerticalPlanar) and r.kind.normal_xy == (1, 0)
        ]
        with pytest.raises(AttributeError):
            vertical.origin = (0, 0, 0)
        token = arris.Cancel()
        token.set()
        with pytest.raises(arris.Interrupted):
            model.world_trim_images(body, cancel=token)
        with pytest.raises(arris.Interrupted):
            model.world_trim_images(body, budget=0)
        token.reset()
        assert model.world_trim_images(body, cancel=token) == evidence
        assert model.write_body(body) == payload

    assert local_centers == [float.fromhex("0x1.c0083126e978ep+3")] * 4
    first, adjacent = signatures
    assert first != adjacent and adjacent != first


@pytest.mark.parametrize("bottom,height,shells", [(0, 2, 1), (-0.5, 1, 2)], ids=["blind", "cavity"])
def test_plate_unsupported_material_has_no_partial_evidence(bottom, height, shells):
    plate = Solid.box((-10, -10, -1), (10, 10, 1))
    through = Solid.cylinder((4, 0, -2), (0, 0, 1), 1, 4)
    extra = Solid.cylinder((-4, 0, bottom), (0, 0, 1), 1, height)
    solid = plate.cut(through, extra)
    model = arris.Model()
    body = model.read_body(solid.model.write_body(solid.body)).body
    report = model.check(body, "full")
    assert report.ok and not report.unchecked and len(model.shells(body)) == shells
    evidence = model.world_trim_images(body)
    assert not evidence.complete and evidence.regions == () and evidence.reason == "boundary"
    assert isinstance(evidence.entity, arris.Face) and evidence.entity.model == model


def test_pinned_gym_plate_programs():
    fixture_dir = os.environ.get("GYM_FIXTURES")
    if fixture_dir is None:
        pytest.skip("set GYM_FIXTURES to the archived Gym programs")
    root = Path(fixture_dir)
    paths = {
        path.parent.name: path
        for pattern in (
            "reconstruction/plate-*/program.py",
            "regression/arris-bore-cap-trim-center/program.py",
        )
        for path in root.glob(pattern)
    }
    expected = {
        "plate-4001": (-RIGHT, RIGHT),
        "plate-4002": (-4.002, 4.002),
        "plate-split-bore": (-RIGHT, RIGHT),
        "arris-bore-cap-trim-center": (RIGHT,),
        "reverse": (-RIGHT, RIGHT),
    }
    assert set(paths) == set(expected) - {"reverse"}
    solids = {name: runpy.run_path(str(path))["result"] for name, path in paths.items()}
    solids["reverse"] = cut_plate((RIGHT, -RIGHT))
    actual = {}
    for name, solid in solids.items():
        imported = arris.Model()
        read = imported.read_body(solid.model.write_body(solid.body)).body
        snapshots = []
        for model, body in ((solid.model, solid.body), (imported, read)):
            regions, snapshot = inspect(model, body)
            snapshots.append(snapshot)
            split_center = -RIGHT if name == "plate-split-bore" else None
            actual[name] = coverage(regions, split_center)
            assert actual[name][1] == tuple((x, 0, 1, -1, 1) for x in expected[name]), name
        assert snapshots[0] == snapshots[1], name

    baseline = actual["plate-4001"]
    for name, signature in actual.items():
        for left, right in ((baseline, signature), (signature, baseline)):
            assert (left == right) == (expected[name] == expected["plate-4001"]), name
