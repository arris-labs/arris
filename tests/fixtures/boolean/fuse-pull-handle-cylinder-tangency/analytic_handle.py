"""Measure the three BenchCAD pull-handle constructions from their dimensions."""

import ast
from dataclasses import dataclass
from math import isclose, pi
from types import SimpleNamespace


@dataclass(frozen=True)
class Primitive:
    plane: str
    kind: str
    dimensions: tuple[float, ...]
    offset: tuple[float, float, float]
    rotate: tuple[float, float, float]


def primitive(expr):
    shape = expr.func
    transform = shape.value
    plane = transform.func.value
    assert shape.attr in ("cylinder", "box") and not expr.keywords
    assert transform.func.attr == "transformed" and not transform.args
    assert plane.func.attr == "Workplane" and not plane.keywords
    vectors = {}
    for kw in transform.keywords:
        assert isinstance(kw.value, ast.Call) and kw.value.func.attr == "Vector"
        vectors[kw.arg] = tuple(map(ast.literal_eval, kw.value.args))
    return Primitive(
        ast.literal_eval(plane.args[0]),
        shape.attr,
        tuple(map(ast.literal_eval, expr.args)),
        **vectors,
    )


def construction(source):
    (assign,) = (
        node
        for node in ast.parse(source).body
        if isinstance(node, ast.Assign) and [t.id for t in node.targets] == ["result"]
    )
    expr = assign.value
    steps = []
    while expr.func.attr in ("union", "cut"):
        assert len(expr.args) == 1 and not expr.keywords
        steps.append((expr.func.attr, primitive(expr.args[0])))
        expr = expr.func.value
    return [("start", primitive(expr)), *reversed(steps)]


def world(point, plane):
    x, y, z = point
    if plane == "XY":
        return x, y, z
    if plane == "XZ":
        return x, -z, y
    assert plane == "YZ", plane
    return z, x, y


def close(a, b):
    # Covers the last-place rounding of the written dimensions.
    return isclose(a, b, rel_tol=1e-14)


def measure(source):
    steps = construction(source)
    (start, left), (join_right, right), (join_bar, bar), *features = steps
    assert (start, join_right, join_bar) == ("start", "union", "union")
    assert all(p.plane == left.plane for _, p in steps)
    h, r = left.dimensions
    length, bar_radius = bar.dimensions
    d = right.offset[0]
    assert all(p.kind == "cylinder" for p in (left, right, bar))
    assert right.dimensions == left.dimensions and bar_radius == r
    assert left.offset[:2] == (-d, 0) and right.offset[:2] == (d, 0)
    assert close(left.offset[2], h / 2) and close(right.offset[2], h / 2)
    assert bar.offset[:2] == (0, 0) and close(bar.offset[2], h)
    assert left.rotate == right.rotate == (0, 0, 0) and bar.rotate == (0, 90, 0)
    assert close(length, 2 * (d + r)) and d > r and h > r

    # At local transverse coordinate y, each overlap is a rectangle of
    # width 2 sqrt(r²-y²) and height sqrt(r²-y²), just below z=h.
    join_volume = 8 * r**3 / 3
    join_moment = join_volume * h - 3 * pi * r**4 / 8
    volume = pi * r**2 * (2 * h + length) - 2 * join_volume
    moment = pi * r**2 * (h**2 + length * h) - 2 * join_moment
    # Each join hides the upright's top disk and 4r² of each cylinder wall.
    area = 2 * pi * r * (2 * h + length) + 4 * pi * r**2 - 16 * r**2
    x_min, x_max, y_max, z_max = -length / 2, length / 2, r, h + r
    x_moment = 0.0

    # A prefix can have either foot installed while its blind bore is absent.
    assert len(features) <= 5
    feet = features[:4]
    for i, center in enumerate((-d, d)):
        pair = feet[2 * i : 2 * i + 2]
        if not pair:
            break
        union, foot = pair[0]
        sx, sy, thickness = foot.dimensions
        assert union == "union" and foot.kind == "box"
        assert foot.offset == (center, 0, thickness / 2) and foot.rotate == (0, 0, 0)
        assert r < min(sx, sy) / 2 and sx < 2 * d and thickness < h - r
        added = (sx * sy - pi * r**2) * thickness
        volume += added
        x_moment += added * center
        moment += added * thickness / 2
        area += (
            2 * sx * sy
            - 2 * pi * r**2
            + 2 * (sx + sy) * thickness
            - 2 * pi * r * thickness
        )
        x_min, x_max = min(x_min, center - sx / 2), max(x_max, center + sx / 2)
        y_max = max(y_max, sy / 2)
        if len(pair) == 2:
            cut, bore = pair[1]
            depth, bore_r = bore.dimensions
            assert cut == "cut" and bore.kind == "cylinder"
            assert bore.offset == foot.offset and bore.rotate == foot.rotate
            blind_end = (thickness + depth) / 2
            assert 0 < bore_r < r and thickness < blind_end < h - r
            removed = pi * bore_r**2 * blind_end
            volume -= removed
            x_moment -= removed * center
            moment -= removed * blind_end / 2
            # The bore end disk and the hole in the bottom account for equal areas.
            area += 2 * pi * bore_r * blind_end

    if len(features) == 5:
        union, grip = features[4]
        grip_length, grip_r = grip.dimensions
        assert (
            union == "union" and grip.kind == "cylinder" and grip.rotate == bar.rotate
        )
        assert grip.offset == bar.offset and grip_r > r and grip_length / 2 < d - r
        assert h - grip_r > max(
            p.dimensions[2] for op, p in features if op == "union" and p.kind == "box"
        )
        added = pi * (grip_r**2 - r**2) * grip_length
        volume += added
        moment += added * h
        area += 2 * pi * ((grip_r - r) * grip_length + grip_r**2 - r**2)
        y_max, z_max = max(y_max, grip_r), h + grip_r

    corners = [
        world((x_min, -y_max, 0), left.plane),
        world((x_max, y_max, z_max), left.plane),
    ]
    lo, hi = (
        tuple(fn(axis) for axis in zip(*corners, strict=True)) for fn in (min, max)
    )
    return SimpleNamespace(
        volume=volume,
        area=area,
        centroid=world((x_moment / volume, 0, moment / volume), left.plane),
        bounds=(lo, hi),
    )


def check_replay(root):
    """Compare native and pinned oracle measures to the source integrals."""
    import gzip
    import json
    from hashlib import sha256

    from arris_gym.fidelity._agreement import _judged, figures_agree
    from cq_corpus import _read_replay, load

    selected = set((root / "slice.txt").read_text().splitlines())
    native = json.loads((root / "pull-handle-native.json").read_text())
    candidate = json.loads(
        gzip.decompress((root / "out/fidelity.json.gz").read_bytes())
    )
    unclassified = {
        entry["name"]
        for entry in candidate["entries"]
        if entry["row"]["outcome"] == "unclassified"
    }
    programs, _, licence, revision = load("benchcad")
    programs = [p for p in programs if p.stem in selected]
    oracle = _read_replay(root / "oracle.jsonl.gz", programs, licence, revision)
    assert len(programs) == 176 and native.keys() == oracle.keys() == selected

    report = {}
    mismatches = set()
    for program in programs:
        name = program.stem
        retained = native[name]
        assert (
            retained["program_sha256"] == sha256(program.text.encode()).hexdigest()
        ), name
        assert (
            retained["full_ok"]
            and not retained["violations"]
            and not retained["unchecked"]
        ), name
        arris = SimpleNamespace(**retained["measures"])
        analytic = measure(program.text)
        pinned = oracle[name].measures
        assert figures_agree(arris, analytic), name
        if not figures_agree(pinned, analytic):
            mismatches.add(name)
        fields = ("volume", "area", "centroid", "bounds")
        report[name] = {
            "program_sha256": retained["program_sha256"],
            "analytic": vars(analytic),
            "native_deltas": dict(zip(fields, _judged(arris, analytic), strict=True)),
            "oracle_deltas": dict(zip(fields, _judged(pinned, analytic), strict=True)),
        }
    assert mismatches == unclassified, (
        mismatches - unclassified,
        unclassified - mismatches,
    )
    (root / "pull-handle-analytic.json").write_text(
        json.dumps(report, indent=2, sort_keys=True) + "\n"
    )
    print(f"{len(report)} native bodies agree with the source integrals")
    print(
        f"{len(mismatches)} pinned oracle rows miss those limits and have raw unclassified verdicts"
    )


if __name__ == "__main__":
    import sys
    from pathlib import Path

    check_replay(Path(sys.argv[1]))
