"""The rest of `arris.build.Solid`'s operations: each one is the raw binding
call plus provenance and tags."""

import math

import arris
import pytest
from arris.build import Solid

REL = 1e-9


def box(model=None):
    return Solid.box((0, 0, 0), (10, 8, 6), model=model)


def test_fillet_and_chamfer_match_the_raw_calls_and_keep_tags():
    model = arris.Model()
    block = box(model)
    block = block.tag("skin", block.faces())
    edges = list(block.edges().parallel((0, 0, 1)))
    rounded = block.fillet(edges, 1.5)
    raw = model.fillet(block.body, edges, 1.5)[0]
    assert rounded.measure().volume == pytest.approx(model.mass_properties(raw).volume, rel=REL)
    assert rounded.measure().volume == pytest.approx(480 - 4 * (1 - math.pi / 4) * 1.5**2 * 6, rel=REL)
    # Blend faces are made from edges, so only the six faces carry the tag.
    assert len(rounded.tagged("skin")) == 6 and len(rounded.faces()) == 10
    assert rounded.check("full")

    top = block.faces().extreme((0, 0, 1)).edges()
    cut = block.chamfer(top, 1)
    raw = model.chamfer(block.body, list(top), 1)[0]
    assert cut.measure().volume == pytest.approx(model.mass_properties(raw).volume, rel=REL)
    assert cut.measure().volume < 480
    assert len(cut.faces()) == 10


def test_shell_hollows_to_the_wall_thickness():
    block = box()
    cup = block.shell(block.faces().extreme((0, 0, 1)), 1)
    assert cup.measure().volume == pytest.approx(480 - 8 * 6 * 5, rel=REL)
    assert cup.check("full")
    top = block.faces().extreme((0, 0, 1))
    model = block.model
    raw = model.shell(block.body, list(top), 1, "outward")[0]
    out = block.shell(top, 1, "outward")
    assert out.measure().volume == pytest.approx(model.mass_properties(raw).volume, rel=REL)


def test_shell_opens_all_three_subdivisions_of_a_fused_box():
    model = arris.Model()
    left = Solid.box((-5, -4, -3), (5, 4, 3), model=model)
    right = Solid.box((3, -4, -3), (13, 4, 3), model=model)
    stock = left.fuse(right)
    top = stock.faces().extreme((0, 0, 1))
    assert len(top) == 3
    cup = stock.tag("rim", top).shell(top, 1)

    rim = {face for opening in top for face in cup.last.modified_from(opening)}
    assert len(rim) == 4
    assert cup.tagged("rim") == rim
    for opening in top:
        assert cup.last.modified_from(opening)

    reloaded = arris.Model()
    imported = reloaded.read_body(model.write_body(cup.body, cup.last))
    assert imported.foreign()  # includes the consumed opening faces
    for owner, body in ((model, cup.body), (reloaded, imported.body)):
        props = owner.mass_properties(body)
        assert props.volume == pytest.approx(384, rel=REL)
        assert props.area == pytest.approx(820, rel=REL)
        assert props.centroid == pytest.approx((4, 0, -0.625), rel=0, abs=owner.tolerance)
        assert len(owner.shells(body)) == 1
        assert len(owner.faces(body)) == 26
        report = owner.check(body, "full")
        assert report.ok and not report.unchecked
        assert report.euler is not None and report.euler.genus == 0


def test_moved_and_mirrored_place_the_solid():
    block = box()
    moved = block.moved((5, -2, 1), axis=(0, 0, 1), angle=math.pi / 2)
    assert moved.measure().volume == pytest.approx(480, rel=REL)
    assert moved.measure().centroid == pytest.approx((5 - 4, -2 + 5, 1 + 3), abs=1e-9)
    image = block.mirrored((0, 0, 0), (1, 0, 0))
    assert image.measure().centroid == pytest.approx((-5, 4, 3), abs=1e-9)
    assert image.measure().volume == pytest.approx(480, rel=REL)
    assert image.check("full")
    assert moved.last != block.last


def test_moved_replays_the_extreme_axis_regression():
    block = Solid.box((2, 3, 4), (4, 7, 10))
    moved = block.moved(axis=(0, 0, 1e300), angle=math.pi / 2)
    assert moved.last.modified_from(block.body) == [moved.body]
    reloaded = arris.Model()
    copy = reloaded.read_body(moved.model.write_body(moved.body, moved.last)).body
    for model, body in ((moved.model, moved.body), (reloaded, copy)):
        props = model.mass_properties(body)
        assert props.volume == pytest.approx(48, rel=REL)
        assert props.centroid == pytest.approx((-5, 3, 7), rel=0, abs=model.tolerance)
        report = model.check(body, "full")
        assert report.ok and not report.unchecked


def test_a_refusal_reaches_the_caller_as_the_bindings_exception():
    block = box()
    with pytest.raises(arris.OpError):
        block.fillet(block.edges().parallel((0, 0, 1)), 100)
    with pytest.raises(arris.OpError):
        block.shell(block.faces().extreme((0, 0, 1)), 50)


def test_queries_and_step_round_trip(tmp_path):
    block = box()
    assert block.mesh(0.1).n_triangles == 12
    text = block.to_step()
    assert text.startswith("ISO-10303-21")
    target = tmp_path / "block.step"
    block.export_step(target)
    assert target.read_text() == text
    back = arris.Model().read_step(text)
    assert back.solids[0].body is not None
