"""Exact trim evidence through the binding, plus the opt-in pinned Gym replay."""

from collections import defaultdict
import math
import os
from pathlib import Path
import runpy

import arris
import pytest


RAYS = ((1, 0), (0, 1), (-1, 0), (0, -1))
EQUIVALENT = (
    "cylinder-reversed-axis",
    "cylinder-turned-seam",
    "cylinder-split",
    "arris-cylinder-angular-trim",
    "arris-cylinder-axial-subdivision",
)
DISTINCT = {
    "cylinder-shifted": ((1, -2, 2, 0, 3),),
    "cylinder-shorter": ((0, 0, 2, 0, 2),),
    "cylinder-next-radius": ((0, 0, math.nextafter(2.0, math.inf), 0, 3),),
    "cylinder-extra-material": ((0, 0, 2, 0, 3), (8, 0, 1, 0, 3)),
}
FACE_COUNTS = {
    "cylinder-extra-material": 6,
    "cylinder-split": 4,
    "arris-cylinder-angular-trim": 4,
    "arris-cylinder-axial-subdivision": 4,
}


def position(p):
    return p.shell, p.face, p.loop_index, p.coedge


def inspect(model, body):
    """Check coverage and reciprocity, returning exact geometry in stored order."""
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
    assert {r.shell for r in regions} == set(model.shells(body))
    uses = {}
    for region in regions:
        assert region.shell.model == region.face.model == model
        assert isinstance(region.loops, tuple) and len(region.loops) == 1
        [loop] = region.loops
        assert loop.role == "outer" and isinstance(loop.uses, tuple)
        for use in loop.uses:
            key = position(use.position)
            assert key not in uses
            uses[key] = use
    for use in uses.values():
        opposite = uses[position(use.opposite)]
        assert opposite.opposite == use.position and opposite.position != use.position
        assert use.edge == opposite.edge and use.edge.model == model
        assert use.edge.reversed != opposite.edge.reversed
        image, reverse = use.image, opposite.image
        assert image.start == reverse.end and image.end == reverse.start
        if isinstance(image, arris.TrimArc):
            assert isinstance(reverse, arris.TrimArc)
            assert (image.center, image.radius, image.sweep) == (
                reverse.center, reverse.radius, -reverse.sweep
            )
            assert image.start in RAYS and image.end in RAYS
            assert image.end == RAYS[(RAYS.index(image.start) + 2 * image.sweep) % 4]
        else:
            assert isinstance(image, arris.TrimLine) and isinstance(reverse, arris.TrimLine)
            assert image.start[:2] == image.end[:2] and image.start[2] != image.end[2]
    snapshot = (
        tuple((r.shell.reversed, r.face.reversed, r.kind) for r in regions),
        tuple(
            (key, use.edge.reversed, use.image, position(use.opposite))
            for key, use in sorted(uses.items())
        ),
    )
    return regions, uses, snapshot


def coverage(regions):
    """Tile the walls by exact cardinal quarter sectors and adjoining heights."""
    walls = defaultdict(lambda: defaultdict(list))
    discs = []
    for region in regions:
        kind = region.kind
        if isinstance(kind, arris.TrimDisc):
            discs.append((*kind.center, kind.radius, kind.normal_z))
            continue
        assert isinstance(kind, arris.TrimWall) and kind.side == "outward"
        assert abs(kind.sweep) in (1, 2)
        start = RAYS.index(kind.start)
        first = start + 2 * min(0, kind.sweep)
        for sector in range(first, first + 2 * abs(kind.sweep)):
            walls[(*kind.axis, kind.radius)][sector % 4].append((kind.low, kind.high))
    spans = []
    for support, sectors in walls.items():
        assert set(sectors) == set(range(4))
        merged = set()
        for intervals in sectors.values():
            intervals = sorted(intervals)
            low, high = intervals[0]
            assert low < high
            for next_low, next_high in intervals[1:]:
                assert high == next_low < next_high
                high = next_high
            merged.add((low, high))
        assert len(merged) == 1
        [interval] = merged
        spans.append((*support, *interval))
    assert sorted(discs) == sorted(
        cap
        for x, y, radius, low, high in spans
        for cap in ((x, y, low, radius, -1), (x, y, high, radius, 1))
    )
    return tuple(sorted(spans))


def test_trim_handles_controls_and_lossless_values():
    radius = math.nextafter(2.0, math.inf)
    model = arris.Model()
    body, _ = model.primitive_cylinder((0, -0.0, 0), (0, 0, 1), radius, 3)
    imported = arris.Model()
    read = imported.read_body(model.write_body(body)).body
    for owner, handle in ((model, body), (imported, read)):
        regions, uses, _ = inspect(owner, handle)
        assert all(r.kind.radius.hex() == radius.hex() for r in regions)
        assert all(
            u.image.radius.hex() == radius.hex()
            for u in uses.values() if isinstance(u.image, arris.TrimArc)
        )
        with pytest.raises(AttributeError):
            regions[0].kind.radius = 2.0
        with pytest.raises(AttributeError):
            regions[0].loops[0].uses = ()
    evidence = model.world_trim_images(body)
    payload = model.write_body(body)
    with pytest.raises(arris.ForeignHandleError):
        imported.world_trim_images(body)
    with pytest.raises(arris.ForeignHandleError):
        imported.face_frame(evidence.regions[0].face)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.world_trim_images(body, cancel=token)
    with pytest.raises(arris.Interrupted):
        model.world_trim_images(body, budget=0)
    token.reset()
    assert model.world_trim_images(body, cancel=token) == evidence
    assert model.write_body(body) == payload

    box, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
    refusal = model.world_trim_images(box)
    assert not refusal.complete and refusal.regions == () and refusal.reason == "boundary"
    assert isinstance(refusal.entity, arris.Face) and refusal.entity.model == model
    model.retain([box])
    with pytest.raises(arris.StaleHandleError):
        model.world_trim_images(body)


def test_pinned_gym_cylinder_programs():
    fixture_dir = os.environ.get("GYM_FIXTURES")
    if fixture_dir is None:
        pytest.skip("set GYM_FIXTURES to the archived Gym programs")
    root = Path(fixture_dir)
    paths = {
        path.parent.name: path
        for pattern in (
            "reconstruction/cylinder*/program.py",
            "regression/arris-cylinder-*/program.py",
        )
        for path in root.glob(pattern)
    }
    assert set(paths) == {"cylinder", *EQUIVALENT, *DISTINCT}
    actual = {}
    for name, path in paths.items():
        solid = runpy.run_path(str(path))["result"]
        imported = arris.Model()
        body = imported.read_body(solid.model.write_body(solid.body)).body
        snapshots = []
        expected = DISTINCT.get(name, ((0, 0, 2, 0, 3),))
        for model, handle in ((solid.model, solid.body), (imported, body)):
            regions, uses, snapshot = inspect(model, handle)
            snapshots.append(snapshot)
            assert len(regions) == FACE_COUNTS.get(name, 3), name
            assert len({r.shell for r in regions}) == len(expected), name
            actual[name] = coverage(regions)
            assert actual[name] == expected, name

            volumes = [math.pi * r**2 * (hi - lo) for _, _, r, lo, hi in expected]
            volume = sum(volumes)
            area = sum(2 * math.pi * r * (r + hi - lo) for _, _, r, lo, hi in expected)
            centers = [(x, y, (lo + hi) / 2) for x, y, _, lo, hi in expected]
            centroid = tuple(sum(c * v for c, v in zip(axis, volumes)) / volume
                             for axis in zip(*centers))
            props = model.mass_properties(handle)
            assert props.volume == pytest.approx(volume, rel=model.tolerance, abs=0)
            assert props.area == pytest.approx(area, rel=model.tolerance, abs=0)
            assert props.centroid == pytest.approx(centroid, abs=model.tolerance, rel=0)

            wall_kinds = [r.kind for r in regions if isinstance(r.kind, arris.TrimWall)]
            if name in ("cylinder-split", "arris-cylinder-angular-trim"):
                assert [abs(w.sweep) for w in wall_kinds] == [1, 1]
            elif name == "arris-cylinder-axial-subdivision":
                assert sorted((w.low, w.high) for w in wall_kinds) == [(0, 1), (1, 3)]
                join = [u for u in uses.values()
                        if isinstance(u.image, arris.TrimArc) and u.image.center[2] == 1]
                assert len(join) == 2 and join[0].opposite == join[1].position
        assert snapshots[0] == snapshots[1], name

    primitive = actual["cylinder"]
    for name in (*EQUIVALENT, *DISTINCT):
        for left, right in ((primitive, actual[name]), (actual[name], primitive)):
            assert (left == right) == (name in EQUIVALENT), name
