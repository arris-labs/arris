import math
import os
import signal
import sys
import threading
import time

import arris
import pytest


def box(model, lo=(0, 0, 0), hi=(10, 10, 10), **kw):
    return model.primitive_box(lo, hi, **kw)


def hole(model, x, y, **kw):
    return model.primitive_cylinder((x, y, -1), (0, 0, 1), 3, 12, **kw)


def faces(shapes):
    return [s for s in shapes if isinstance(s, arris.Face)]


def test_a_box_names_every_entity_by_its_role():
    model = arris.Model()
    body, record = box(model)
    assert isinstance(body, arris.Body) and isinstance(record, arris.Provenance)
    for coord in "XYZ":
        for side in ("Min", "Max"):
            made = record.generated_from(arris.Role("box", "Face", coord, side))
            assert len(faces(made)) == 1
    assert len(record.generated_from(arris.Role("box", "Body"))) == 1
    assert not record.deleted and not record.modified


def test_a_cylinder_has_a_wall_and_two_caps():
    model = arris.Model()
    _, record = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    for part in ("Wall", "BottomCap", "TopCap"):
        assert len(faces(record.generated_from(arris.Role("cylinder", part)))) == 1


def test_a_bolt_pattern_has_eight_walls_under_one_origin():
    model = arris.Model()
    body, whole = box(model, (0, 0, 0), (100, 100, 10))
    for i in range(8):
        a = i * math.pi / 4
        tool, made = hole(model, 50 + 35 * math.cos(a), 50 + 35 * math.sin(a))
        body, cut = model.cut(body, tool)
        whole = whole.then(made).then(cut)
    walls = faces(whole.generated_from(arris.Role("cylinder", "Wall")))
    assert len(set(walls)) == 8
    assert all(model.contains(w) for w in walls)
    for wall in walls:
        assert [origin for _, origin in whole.origins(wall)] == [
            arris.Role("cylinder", "Wall")
        ]


def test_the_booleans_return_new_bodies_and_leave_their_operands():
    model = arris.Model()
    a, _ = box(model)
    b, _ = box(model, (5, 5, 5), (15, 15, 15))
    results = [op(a, b) for op in (model.fuse, model.cut, model.common)]
    bodies = {a, b} | {body for body, _ in results}
    assert len(bodies) == 5
    assert all(model.contains(body) for body in bodies)


def test_transform_and_mirror_return_a_body_and_its_record():
    model = arris.Model()
    a, _ = box(model)
    moved, record = model.transform(a, (1, 2, 3), axis=(0, 0, 1), angle=math.pi / 2)
    mirrored, mirror_record = model.mirror(a, (0, 0, 0), (1, 0, 0))
    assert len({a, moved, mirrored}) == 3
    assert record and mirror_record


@pytest.mark.parametrize(
    "magnitude",
    [
        pytest.param(1.0, id="unit"),
        pytest.param(1e300, id="overflow"),
        pytest.param(1e-160, id="subnormal"),
        pytest.param(1e-162, id="underflow"),
        pytest.param(sys.float_info.max, id="largest-finite"),
        pytest.param(math.ulp(0.0), id="smallest-subnormal"),
    ],
)
def test_transform_axis_magnitude(magnitude):
    model = arris.Model()
    source, _ = box(model, (2, 3, 4), (4, 7, 10))
    result, record = model.transform(source, axis=(0, 0, magnitude), angle=math.pi / 2)

    # Closed forms for the reference box after (x, y, z) -> (-y, x, z).
    reloaded = arris.Model()
    copy = reloaded.read_body(model.write_body(result, record)).body
    for owner, body in ((model, result), (reloaded, copy)):
        props = owner.mass_properties(body)
        assert props.volume == pytest.approx(48, rel=1e-9)
        assert props.area == pytest.approx(88, rel=1e-9)
        assert props.centroid == pytest.approx((-5, 3, 7), rel=0, abs=owner.tolerance)
        bounds = owner.tight_bounds(body)
        assert bounds is not None
        assert bounds[0] == pytest.approx((-7, 2, 4), rel=0, abs=owner.tolerance)
        assert bounds[1] == pytest.approx((-3, 4, 10), rel=0, abs=owner.tolerance)
        report = owner.check(body, "full")
        assert report.ok and not report.unchecked
        assert report.euler is not None and report.euler.genus == 0
        assert len(owner.shells(body)) == 1
        surfaces = [owner.surface(face).kind for face in owner.faces(body)]
        assert surfaces == ["plane"] * 6

    assert not record.generated and not record.deleted
    originals = {
        source,
        *model.shells(source),
        *model.faces(source),
        *model.edges(source),
        *model.vertices(source),
    }
    images = {
        result,
        *model.shells(result),
        *model.faces(result),
        *model.edges(result),
        *model.vertices(result),
    }
    modified = record.modified
    assert len(modified) == len(originals) == len(images)
    assert {origin for origin, _ in modified} == originals
    for origin, [image] in modified:
        assert type(origin) is type(image)
    assert {image for _, [image] in modified} == images


@pytest.mark.parametrize("scale", [1e300, 1e-160, 1e-162])
def test_transform_preserves_a_signed_oblique_direction_when_rescaled(scale):
    model = arris.Model()
    source, _ = box(model, (2, 3, 4), (4, 7, 10))
    axis = (-3, 2, -1)
    translation = (11, -7, 2)
    angle = math.pi / 3
    reference, _ = model.transform(source, translation, axis=axis, angle=angle)
    expected_points = [model.point(vertex) for vertex in model.vertices(reference)]
    result, record = model.transform(
        source, translation, axis=tuple(c * scale for c in axis), angle=angle
    )
    reloaded = arris.Model()
    copy = reloaded.read_body(model.write_body(result, record)).body
    for owner, body in ((model, result), (reloaded, copy)):
        report = owner.check(body, "full")
        assert report.ok and not report.unchecked
        points = [owner.point(vertex) for vertex in owner.vertices(body)]
        for actual, expected in zip(points, expected_points, strict=True):
            assert actual == pytest.approx(expected, rel=0, abs=owner.tolerance)


@pytest.mark.parametrize(
    ("inputs", "reason"),
    [
        ({"axis": (-0.0, 0.0, -0.0)}, "rotation axis must be positive, not 0"),
        ({"axis": (1.0, math.nan, 0.0)}, "rotation axis is not finite"),
        ({"axis": (0.0, 1.0, -math.inf)}, "rotation axis is not finite"),
        ({"angle": math.nan}, "angle is not finite"),
        ({"angle": math.inf}, "angle is not finite"),
        ({"translation": (math.nan, 0.0, 0.0)}, "translation is not finite"),
        ({"translation": (0.0, math.inf, 0.0)}, "translation is not finite"),
        (
            {"translation": (math.inf, 0.0, 0.0), "axis": (0.0, 0.0, 0.0), "angle": math.nan},
            "translation is not finite",
        ),
        ({"axis": (0.0, 0.0, 0.0), "angle": math.nan}, "rotation axis must be positive, not 0"),
    ],
)
def test_transform_refuses_invalid_inputs_without_appending(inputs, reason):
    model = arris.Model()
    source, _ = box(model)
    before = model.to_native()
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.transform(source, **inputs)
    assert raised.value.reason == reason
    assert model.to_native() == before


def test_transform_honours_cancel_and_zero_budget_with_an_extreme_axis():
    model = arris.Model()
    source, _ = box(model)
    before = model.to_native()
    axis = (0, 0, math.ulp(0.0))
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as raised:
        model.transform(source, axis=axis, angle=math.pi / 2, cancel=token)
    assert raised.value.by == "poll"
    assert model.to_native() == before
    with pytest.raises(arris.Interrupted) as raised:
        model.transform(source, axis=axis, angle=math.pi / 2, budget=0)
    assert (raised.value.by, raised.value.steps) == ("budget", 0)
    assert model.to_native() == before


def test_scale_body_copies_world_placement_and_preserves_the_source():
    model = arris.Model()
    body, record = box(model, (4, -5, -1), (6, -1, 5))
    before = model.write_body(body, record)

    image, provenance = model.scale_body(body, 2)
    assert image != body
    assert provenance.modified_from(body) == [image]
    for face in model.faces(body):
        [mapped] = provenance.modified_from(face)
        assert mapped in model.faces(image)
    assert not provenance.generated and not provenance.deleted
    bounds = model.tight_bounds(image)
    assert bounds is not None
    assert bounds[0] == pytest.approx((8, -10, -2))
    assert bounds[1] == pytest.approx((12, -2, 10))
    props = model.mass_properties(image)
    assert props.centroid == pytest.approx((10, -6, 4))
    assert props.area == pytest.approx(352)
    assert props.volume == pytest.approx(384)
    assert model.check(image, "full").ok

    assert model.write_body(body, record) == before
    again, provenance = model.scale_body(body, 1)
    assert again not in (body, image)
    assert provenance.modified_from(body) == [again]
    assert model.mass_properties(again).volume == pytest.approx(48)


@pytest.mark.parametrize("factor", [0.0, -1.0, math.nan, math.inf])
def test_scale_body_refuses_invalid_factors(factor):
    model = arris.Model()
    source, _ = box(model)
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.scale_body(source, factor)
    assert source in raised.value.entities


def test_scale_body_refuses_foreign_handles_and_non_solids():
    model, other = arris.Model(), arris.Model()
    source, _ = box(model)
    local, _ = box(other)
    assert source.index == local.index
    with pytest.raises(arris.ForeignHandleError):
        other.scale_body(source, 2)
    section = model.section(source, (0, 0, 5), (0, 0, 1))
    assert section is not None
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.scale_body(section.sheet, 2)
    assert section.sheet in raised.value.entities


def test_scale_body_reports_overflow_and_the_tolerance_cap():
    model = arris.Model()
    source, _ = box(model)
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.scale_body(source, 1e308)
    assert raised.value.reason == "UnrepresentableScale"
    assert raised.value.entities
    assert all(model.contains(entity) for entity in raised.value.entities)
    with pytest.raises(arris.OpToleranceError) as raised:
        model.scale_body(source, 1e9)
    assert model.contains(raised.value.entity)


def test_scale_body_honours_cancel_and_budget_and_can_retry():
    model = arris.Model()
    source, record = box(model)
    before = model.write_body(source, record)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as raised:
        model.scale_body(source, 2, cancel=token)
    assert raised.value.by == "poll"
    with pytest.raises(arris.Interrupted) as raised:
        model.scale_body(source, 2, budget=3)
    assert (raised.value.by, raised.value.steps) == ("budget", 3)
    assert model.write_body(source, record) == before
    token.reset()
    image, _ = model.scale_body(source, 2, cancel=token)
    assert image.index == source.index + 1
    assert model.mass_properties(image).volume == pytest.approx(8000)


def test_unify_same_domain_maps_both_walls_and_rim_fragments():
    model = arris.Model()
    stock, _ = model.primitive_cylinder((0, 0, -2), (0, 0, 1), 5, 4)
    tool, _ = model.primitive_box((-11, -6, -3), (1, 6, 3))
    split, source_record = model.cut(stock, tool)
    before = model.write_body(split, source_record)
    walls = [face for face in model.faces(split) if model.surface(face).kind == "cylinder"]
    first, second = walls
    [divider] = set(model.edges_of(first)) & set(model.edges_of(second))
    arcs = [edge for edge in model.edges(split) if model.curve(edge).kind == "circle"]

    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as stopped:
        model.unify_same_domain(split, cancel=token)
    assert stopped.value.by == "poll"
    with pytest.raises(arris.Interrupted) as stopped:
        model.unify_same_domain(split, budget=1)
    assert (stopped.value.by, stopped.value.steps) == ("budget", 1)

    token.reset()
    cleaned, record = model.unify_same_domain(split, cancel=token)
    assert cleaned.index == split.index + 1
    assert record.modified_from(split) == [cleaned]
    [wall] = record.modified_from(first)
    assert record.modified_from(second) == [wall]
    assert wall in model.faces(cleaned)
    assert len(model.faces(cleaned)) == 4
    assert len(arcs) == 4
    rim_images = [record.modified_from(arc) for arc in arcs]
    rims = [edge for edge in model.edges(cleaned) if model.curve(edge).kind == "circle"]
    assert len(rims) == 2
    assert all(rim_images.count([rim]) == 2 for rim in rims)
    assert record.is_deleted(divider)
    assert model.write_body(split, source_record) == before

    again, empty = model.unify_same_domain(cleaned)
    assert again == cleaned
    assert not empty.generated and not empty.modified and not empty.deleted
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().unify_same_domain(split)


def test_joined_rim_chamfer_padded_bounds_follow_the_cone_trim():
    model = arris.Model()
    stock, _ = model.primitive_cylinder((0, 0, -2), (0, 0, 1), 5, 4)
    tool, _ = model.primitive_box((-11, -6, -3), (1, 6, 3))
    split, _ = model.cut(stock, tool)
    cleaned, _ = model.unify_same_domain(split)
    [cap] = [
        face
        for face in model.faces(cleaned)
        if model.tight_bounds(face)[0][2] == 2
    ]
    rim = model.edges_of(cap)
    assert len(rim) == 2
    chamfered, _ = model.chamfer(cleaned, rim, 0.25)
    assert len(model.faces(chamfered)) == 6

    # Cycle the pinned Gym oracle axes (X, Y, Z) to (Z, X, Y).
    lo, hi = model.bounds(chamfered)
    assert lo == pytest.approx((1, -24**0.5, -2), rel=1e-6, abs=1e-6)
    assert hi == pytest.approx((5, 24**0.5, 2), rel=1e-6, abs=1e-6)


def test_fillet_and_chamfer_take_edges_found_through_provenance():
    model = arris.Model()
    a, record = box(model)
    edge = record.generated_from(arris.Role("box", "Edge", "Z", "Min", "Min"))
    edges = [e for e in edge if isinstance(e, arris.Edge)]
    assert len(edges) == 1
    for op, size in ((model.fillet, 1.0), (model.chamfer, 1.0)):
        body, made = op(a, edges, size)
        assert body != a and made


def test_a_foreign_handle_is_refused_before_the_kernel():
    one, other = arris.Model(), arris.Model()
    a, _ = box(one)
    b, _ = box(other)
    for call in (
        lambda: other.cut(a, b),
        lambda: other.fuse(b, a),
        lambda: other.transform(a),
        lambda: other.mirror(a, (0, 0, 0), (1, 0, 0)),
    ):
        with pytest.raises(arris.ForeignHandleError):
            call()
    # The same slot in each model: the kernel alone could not tell them apart.
    assert (a.index, a.generation) == (b.index, b.generation)


def test_a_freed_body_is_stale():
    model = arris.Model()
    kept, _ = box(model)
    freed, _ = box(model, (20, 20, 20), (30, 30, 30))
    assert model.retain([kept]) > 0
    assert model.contains(kept) and not model.contains(freed)
    with pytest.raises(arris.StaleHandleError):
        model.cut(kept, freed)


def test_a_boolean_that_selects_nothing_names_why():
    model = arris.Model()
    a, _ = box(model)
    far, _ = box(model, (50, 50, 50), (60, 60, 60))
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.common(a, far)
    assert isinstance(raised.value, arris.OpError)
    assert "no material" in raised.value.reason
    assert set(raised.value.entities) == {a, far}


@pytest.mark.parametrize(
    "call",
    [
        lambda m: m.primitive_box((0, 0, 0), (0, 1, 1)),
        lambda m: m.primitive_box((0, 0, 0), (math.nan, 1, 1)),
        lambda m: m.primitive_cylinder((0, 0, 0), (0, 0, 0), 1, 1),
        lambda m: m.primitive_cylinder((0, 0, 0), (0, 0, 1), -1, 1),
        lambda m: m.primitive_cylinder((math.inf, 0, 0), (0, 0, 1), 1, 1),
    ],
)
def test_a_bad_argument_is_a_typed_error(call):
    with pytest.raises(arris.OpDegenerateError):
        call(arris.Model())


def test_a_set_token_stops_the_call_and_leaves_the_model_as_it_was():
    token = arris.Cancel()
    token.set()
    stopped, plain = arris.Model(), arris.Model()
    for model in (stopped, plain):
        a, _ = box(model)
        tool, _ = hole(model, 5, 5)
        if model is stopped:
            with pytest.raises(InterruptedError) as raised:
                model.cut(a, tool, cancel=token)
            assert isinstance(raised.value, arris.Interrupted)
            assert isinstance(raised.value, arris.ArrisError)
            assert raised.value.by == "poll"
    # Ids are not consumed by the stopped call.
    after_stopped, _ = box(stopped, (40, 40, 40), (50, 50, 50))
    after_plain, _ = box(plain, (40, 40, 40), (50, 50, 50))
    assert after_stopped.index == after_plain.index
    token.reset()
    assert not token.is_set()
    a, _ = box(stopped, (60, 60, 60), (70, 70, 70))
    tool, _ = hole(stopped, 65, 65)
    stopped.cut(a, tool, cancel=token)


def test_a_token_set_from_another_thread_stops_a_running_loop():
    model = arris.Model()
    a, _ = box(model, (0, 0, 0), (100, 100, 10))
    tool, _ = hole(model, 50, 50)
    token = arris.Cancel()
    threading.Timer(0.05, token.set).start()
    before = model.retain([a, tool])
    deadline = time.monotonic() + 30
    with pytest.raises(arris.Interrupted):
        while time.monotonic() < deadline:
            model.cut(a, tool, cancel=token)
    assert before == 0 and model.contains(a) and model.contains(tool)
    token.reset()
    model.cut(a, tool, cancel=token)


def test_a_budget_stops_at_the_same_step_twice():
    def stop_at(budget):
        model = arris.Model()
        a, _ = box(model)
        tool, _ = hole(model, 5, 5)
        with pytest.raises(arris.Interrupted) as raised:
            model.cut(a, tool, budget=budget)
        return raised.value.by, raised.value.steps, (a.index, tool.index)

    assert stop_at(3) == stop_at(3) == ("budget", 3, (0, 1))
    assert stop_at(0)[1] == 0
    model = arris.Model()
    a, _ = box(model)
    tool, _ = hole(model, 5, 5)
    model.cut(a, tool, budget=10_000)


@pytest.mark.skipif(os.name != "posix", reason="needs SIGINT")
def test_ctrl_c_is_a_keyboard_interrupt_and_the_model_stays_usable():
    model = arris.Model()
    a, _ = box(model, (0, 0, 0), (100, 100, 10))
    tool, _ = hole(model, 50, 50)
    threading.Timer(0.05, lambda: os.kill(os.getpid(), signal.SIGINT)).start()
    deadline = time.monotonic() + 30
    with pytest.raises(KeyboardInterrupt):
        while time.monotonic() < deadline:
            model.cut(a, tool)
    assert model.contains(a) and model.contains(tool)
    model.cut(a, tool)


def top_of(record):
    return faces(record.generated_from(arris.Role("box", "Face", "Z", "Max")))


def test_offset_faces_moves_a_face_and_records_it():
    model = arris.Model()
    a, record = box(model)
    taller, made = model.offset_faces(a, top_of(record), 2.0)
    assert taller != a and made
    assert abs(model.mass_properties(taller).volume - 1200) < 1e-6
    shorter, _ = model.offset_faces(a, top_of(record), -2.0)
    assert abs(model.mass_properties(shorter).volume - 800) < 1e-6
    assert model.check(taller, "full").ok


def refused(model, *args):
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.offset_faces(*args)
    return raised.value


def test_offset_faces_refuses_its_inputs_by_name():
    model = arris.Model()
    a, record = box(model)
    other, other_record = box(model, (20, 0, 0), (30, 10, 10))
    top = top_of(record)
    assert "no faces" in refused(model, a, [], 1.0).reason
    assert "twice" in refused(model, a, top + top, 1.0).reason
    assert "not a face of the body" in refused(model, a, top_of(other_record), 1.0).reason
    for bad in (0.0, math.nan, math.inf):
        refused(model, a, top, bad)


def test_offset_faces_refuses_a_move_that_changes_topology():
    model = arris.Model()
    a, record = box(model)
    # Pulled through the opposite face: the walls would turn inside out.
    error = refused(model, a, top_of(record), -12.0)
    assert "vanish" in error.reason
    assert all(isinstance(e, (arris.Face, arris.Edge)) for e in error.entities)


def test_offset_faces_refuses_a_result_that_runs_into_itself():
    model = arris.Model()
    block, _ = box(model, (0, 0, 0), (40, 30, 10))
    pocket, _ = box(model, (10, 10, 5), (30, 20, 11))
    cut, _ = model.cut(block, pocket)
    floor = [
        f
        for f in model.faces(cut)
        if abs(model.face_frame(f).origin[2] - 5) < 1e-9
        and abs(model.face_frame(f).z[2] - 1) < 1e-9
    ]
    assert len(floor) == 1
    # Shallower is fine; pulled below the block's bottom the walls cross it.
    model.offset_faces(cut, floor, 2.0)
    error = refused(model, cut, floor, -6.0)
    assert "run into each other" in error.reason
    assert all(isinstance(e, arris.Face) for e in error.entities) and error.entities
    assert model.contains(cut)
    assert model.check(cut, "full").ok


def test_offset_faces_takes_handles_of_its_own_model_only():
    one, other = arris.Model(), arris.Model()
    a, record = box(one)
    b, _ = box(other)
    with pytest.raises(arris.ForeignHandleError):
        other.offset_faces(b, top_of(record), 1.0)


def test_offset_faces_honours_cancel_and_budget():
    model = arris.Model()
    a, record = box(model)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.offset_faces(a, top_of(record), 1.0, cancel=token)
    with pytest.raises(arris.Interrupted):
        model.offset_faces(a, top_of(record), 1.0, budget=0)
    assert model.contains(a)
    token.reset()
    model.offset_faces(a, top_of(record), 1.0, cancel=token, budget=10_000)


def face_on(model, body, normal, at):
    """The planar faces of `body` whose normal is `normal` and whose plane
    passes through `at` along it."""
    axis = max(range(3), key=lambda i: abs(normal[i]))
    found = []
    for f in model.faces(body):
        try:
            frame = model.face_frame(f)
        except arris.OpDegenerateError:
            continue  # not a plane
        if all(abs(frame.z[i] - normal[i]) < 1e-9 for i in range(3)) and abs(frame.origin[axis] - at) < 1e-9:
            found.append(f)
    return found


def shell_refused(model, *args, **kw):
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.shell(*args, **kw)
    return raised.value


def test_shell_hollows_a_box_on_either_side():
    model = arris.Model()
    a, record = box(model)
    cup, made = model.shell(a, top_of(record), 1.0)
    assert abs(model.mass_properties(cup).volume - (1000 - 8 * 8 * 9)) < 1e-6
    assert model.check(cup, "full").ok
    # Each inner wall is generated from the outer wall it copies.
    bottom = faces(record.generated_from(arris.Role("box", "Face", "Z", "Min")))
    assert len(faces(made.generated_from(bottom[0]))) == 1
    grown, _ = model.shell(a, top_of(record), 1.0, "outward")
    assert abs(model.mass_properties(grown).volume - (12 * 12 * 11 - 1000)) < 1e-6
    void, _ = model.shell(a, [], 1.0)
    assert len(model.shells(void)) == 2
    assert abs(model.mass_properties(void).volume - (1000 - 512)) < 1e-6


def test_shell_keeps_the_cap_above_a_sealed_chamfered_cavity():
    model = arris.Model()
    stock, record = box(model, (-5, -4, -3), (5, 4, 3))
    [top] = top_of(record)
    edges = [edge for edge in model.edges(stock) if top in model.faces_of(stock, edge)]
    assert len(edges) == 4
    chamfered, _ = model.chamfer(stock, edges, 3.9)
    [cap] = face_on(model, chamfered, (0, 0, 1), 3)
    sealed, made = model.shell(chamfered, [cap], 1)

    assert made.modified_from(cap) == [cap]
    assert not made.is_deleted(cap)
    [void] = made.generated_from(chamfered)
    assert isinstance(void, arris.Shell)
    assert void in model.shells(sealed)
    walls = set(model.faces(chamfered)) - {cap}
    inner = set(model.faces(sealed)) - set(model.faces(chamfered))
    for wall in walls:
        [face] = faces(made.generated_from(wall))
        assert face in inner
        assert ("generated", wall) in made.origins(face)

    reloaded = arris.Model()
    imported = reloaded.read_body(model.write_body(sealed, made))
    assert imported.foreign()  # the result's provenance names the source body
    for owner, body in ((model, sealed), (reloaded, imported.body)):
        props = owner.mass_properties(body)
        assert props.volume == pytest.approx(198.39425099390857, rel=1e-9)
        assert props.area == pytest.approx(403.6391022698653, rel=1e-9)
        assert props.centroid == pytest.approx(
            (0, 0, -1.1328399961517155), rel=0, abs=owner.tolerance
        )
        assert len(owner.shells(body)) == 2
        assert len(owner.faces(body)) == 19
        report = owner.check(body, "full")
        assert report.ok and not report.unchecked
        assert report.euler is not None and report.euler.genus == 0
        assert len(face_on(owner, body, (0, 0, 1), 3)) == 1


def test_shell_refuses_its_openings_by_name():
    model = arris.Model()
    a, record = box(model)
    other, other_record = box(model, (20, 0, 0), (30, 10, 10))
    top = top_of(record)
    assert "twice" in shell_refused(model, a, top + top, 1.0).reason
    assert "not a face of the body" in shell_refused(model, a, top_of(other_record), 1.0).reason
    every = faces(model.faces(a))
    assert shell_refused(model, a, every, 1.0).reason
    for bad in (0.0, -1.0, math.nan, math.inf):
        shell_refused(model, a, top, bad)
    with pytest.raises(ValueError):
        model.shell(a, top, 1.0, "sideways")
    assert model.contains(a)


def test_shell_refuses_an_opening_a_wall_would_drag():
    model = arris.Model()
    a, record = box(model)
    made = record.generated_from(arris.Role("box", "Edge", "Z", "Min", "Min"))
    edge = [e for e in made if isinstance(e, arris.Edge)]
    rounded, _ = model.fillet(a, edge, 2.0)
    # The side at x = 0 is tangent to the blend, which is a wall.
    side = face_on(model, rounded, (-1, 0, 0), 0)
    assert len(side) == 1
    error = shell_refused(model, rounded, side, 1.0)
    assert "drag" in error.reason
    assert error.entities == side
    assert model.contains(rounded)


def test_shell_refuses_what_the_walls_offset_refuses():
    model = arris.Model()
    a, record = box(model)
    # Past half the cube: the inner walls turn inside out.
    assert "vanish" in shell_refused(model, a, top_of(record), 6.0).reason
    pin, pin_record = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 1, 10)
    cap = faces(pin_record.generated_from(arris.Role("cylinder", "TopCap")))
    assert "through zero" in shell_refused(model, pin, cap, 2.0).reason
    # A pocket floor 2 thick hollowed by 1.5 from both sides.
    block, _ = box(model, (0, 0, 0), (20, 20, 10))
    pocket, _ = box(model, (6, 6, 2), (14, 14, 11))
    cut, _ = model.cut(block, pocket)
    rim = face_on(model, cut, (0, 0, 1), 10)
    assert len(rim) == 1
    assert "run into each other" in shell_refused(model, cut, rim, 1.5).reason
    assert model.check(cut, "full").ok


def test_shell_takes_handles_of_its_own_model_only():
    one, other = arris.Model(), arris.Model()
    a, record = box(one)
    b, _ = box(other)
    with pytest.raises(arris.ForeignHandleError):
        other.shell(b, top_of(record), 1.0)


def test_shell_honours_cancel_and_budget():
    model = arris.Model()
    a, record = box(model)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.shell(a, top_of(record), 1.0, cancel=token)
    with pytest.raises(arris.Interrupted):
        model.shell(a, top_of(record), 1.0, budget=0)
    assert model.contains(a)
    token.reset()
    model.shell(a, top_of(record), 1.0, cancel=token, budget=10_000)


def test_cut_many_is_the_chain_of_cuts_in_one_call_with_every_tool_recorded():
    model = arris.Model()
    plate, _ = box(model, (0, 0, 0), (40, 30, 10))
    tools = [hole(model, x, 15)[0] for x in (10, 20, 30)]
    holed, record = model.cut_many(plate, tools)
    chained = plate
    for tool in tools:
        chained, _ = model.cut(chained, tool)
    one, other = model.mass_properties(holed), model.mass_properties(chained)
    assert abs(one.volume - other.volume) < 1e-9 * other.volume
    assert len(model.faces(holed)) == len(model.faces(chained)) == 9
    assert all(record.is_deleted(tool) for tool in tools)


def test_fuse_many_unites_every_body():
    model = arris.Model()
    bodies = [box(model, (0, 0, 0), (60, 30, 10))[0]]
    bodies += [
        model.primitive_cylinder((x, 15, 5), (0, 0, 1), 4, 15)[0] for x in (15, 45)
    ]
    fused, _ = model.fuse_many(bodies)
    volume = 18000 + 2 * math.pi * 16 * 10
    assert abs(model.mass_properties(fused).volume - volume) < 1e-9 * volume


def test_a_multi_tool_boolean_without_tools_or_with_a_repeat_names_why():
    model = arris.Model()
    a, _ = box(model)
    tool, _ = hole(model, 5, 5)
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.cut_many(a, [])
    assert "NoTools" in raised.value.reason or "tool" in raised.value.reason
    with pytest.raises(arris.OpDegenerateError):
        model.fuse_many([a])
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.cut_many(a, [tool, tool])
    assert tool in raised.value.entities
    with pytest.raises(arris.OpDegenerateError):
        model.fuse_many([a, tool, a])


def test_a_multi_tool_boolean_honours_cancel_and_budget():
    model = arris.Model()
    a, _ = box(model, (0, 0, 0), (100, 100, 10))
    tools = [hole(model, 20 * i, 50)[0] for i in range(1, 5)]
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.cut_many(a, tools, cancel=token)
    with pytest.raises(arris.Interrupted) as raised:
        model.cut_many(a, tools, budget=0)
    assert raised.value.by == "budget"
    other = arris.Model()
    b, _ = box(other)
    with pytest.raises(arris.ForeignHandleError):
        other.cut_many(b, tools)
    with pytest.raises(arris.ForeignHandleError):
        other.fuse_many([b, tools[0]])


def test_split_cuts_a_body_into_the_solids_either_side_of_the_plane():
    model = arris.Model()
    block, _ = box(model)
    above, below, record = model.split(block, (0, 0, 4), (0, 0, 1))
    assert abs(model.mass_properties(above).volume - 600) < 1e-9
    assert abs(model.mass_properties(below).volume - 400) < 1e-9
    assert len(model.faces(above)) == len(model.faces(below)) == 6
    for side, body in (("Positive", above), ("Negative", below)):
        caps = faces(record.generated_from(arris.Role("split", "Cap", side)))
        assert len(caps) == 1 and caps[0] in model.faces(body)
    assert model.check(above).ok and model.check(below).ok
    flipped, _, _ = model.split(block, (0, 0, 4), (0, 0, -1))
    assert abs(model.mass_properties(flipped).volume - 400) < 1e-9


def test_split_takes_the_caps_parameterisation_from_x():
    model = arris.Model()
    block, _ = box(model)
    one, _, _ = model.split(block, (0, 0, 4), (0, 0, 1))
    other, _, _ = model.split(block, (0, 0, 4), (0, 0, 1), (0, 1, 0))
    assert abs(model.mass_properties(one).volume - model.mass_properties(other).volume) < 1e-9


def test_split_refuses_a_plane_that_does_not_cross_and_one_with_no_direction():
    model = arris.Model()
    block, _ = box(model)
    for origin in ((0, 0, 20), (0, 0, 10)):
        with pytest.raises(arris.OpDegenerateError) as raised:
            model.split(block, origin, (0, 0, 1))
        assert "does not cross" in str(raised.value) and block in raised.value.entities
    with pytest.raises(arris.OpDegenerateError):
        model.split(block, (0, 0, 4), (0, 0, 0))
    with pytest.raises(arris.OpDegenerateError):
        model.split(block, (0, 0, 4), (0, 0, math.nan))
    with pytest.raises(arris.OpDegenerateError):
        model.split(block, (0, 0, 4), (0, 0, 1), (0, 0, 1))
    cylinder, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.split(cylinder, (2, 0, 0), (1, 0, 0))
    assert "does not cross" in str(raised.value)


def test_split_names_a_plane_tangent_to_a_wall_where_it_crosses_elsewhere():
    model = arris.Model()
    plate, _ = box(model, (0, 0, 0), (20, 20, 5))
    drill, _ = model.primitive_cylinder((10, 10, -1), (0, 0, 1), 3, 7)
    holed, _ = model.cut(plate, drill)
    [wall] = [face for face in model.faces(holed) if model.surface(face).kind == "cylinder"]
    with pytest.raises(arris.OpDegenerateError) as raised:
        model.split(holed, (13, 0, 0), (1, 0, 0))
    error = raised.value
    assert "tangent contact" in error.reason
    assert len(error.entities) == 2 and wall in error.entities
    [plane] = [entity for entity in error.entities if entity != wall]
    # The other source face is the split plane, removed by rollback.
    assert isinstance(plane, arris.Face) and not model.contains(plane)
    assert model.contains(holed)


def test_split_honours_cancel_and_budget_and_foreign_handles():
    model = arris.Model()
    block, _ = box(model)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.split(block, (0, 0, 4), (0, 0, 1), cancel=token)
    with pytest.raises(arris.Interrupted) as raised:
        model.split(block, (0, 0, 4), (0, 0, 1), budget=0)
    assert raised.value.by == "budget"
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().split(block, (0, 0, 4), (0, 0, 1))


def test_section_cuts_a_sheet_out_of_a_body_without_changing_it():
    model = arris.Model()
    block, _ = box(model, (0, 0, 0), (10, 6, 4))
    before = len(model.faces(block))
    cut = model.section(block, (0, 0, 1.5), (0, 0, 1))
    assert isinstance(cut, arris.Section)
    assert abs(cut.area - 60) < 1e-9
    assert all(abs(c - h) < 1e-9 for c, h in zip(cut.centroid, (5, 3, 1.5)))
    assert len(model.faces(cut.sheet)) == 1 and model.check(cut.sheet).ok
    assert cut.provenance.generated_from(block)
    assert len(model.faces(block)) == before and model.check(block).ok


def test_section_of_a_tube_is_one_face_with_a_hole():
    model = arris.Model()
    post, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 3, 5)
    bore, _ = model.primitive_cylinder((0, 0, -1), (0, 0, 1), 1, 7)
    tube, _ = model.cut(post, bore)
    cut = model.section(tube, (0, 0, 1.5), (1, 0, 1))
    assert cut is not None and len(model.faces(cut.sheet)) == 1
    flat = model.section(tube, (0, 0, 2), (0, 0, 1), (0, 1, 0))
    assert abs(flat.area - 8 * math.pi) < 1e-9


def test_section_is_none_when_the_plane_misses_or_only_touches():
    model = arris.Model()
    block, _ = box(model)
    assert model.section(block, (0, 0, 20), (0, 0, 1)) is None
    assert model.section(block, (0, 0, 10), (0, 0, 1)) is None


def test_section_refuses_bad_planes_and_non_solids():
    model = arris.Model()
    block, _ = box(model)
    with pytest.raises(arris.OpDegenerateError):
        model.section(block, (0, 0, 4), (0, 0, 0))
    with pytest.raises(arris.OpDegenerateError):
        model.section(block, (0, 0, math.nan), (0, 0, 1))
    with pytest.raises(arris.OpDegenerateError):
        model.section(block, (0, 0, 4), (0, 0, 1), (0, 0, 1))
    sheet = model.section(block, (0, 0, 4), (0, 0, 1)).sheet
    with pytest.raises(arris.OpDegenerateError):
        model.section(sheet, (0, 0, 4), (0, 0, 1))


def test_section_honours_cancel_and_budget_and_foreign_handles():
    model = arris.Model()
    block, _ = box(model)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.section(block, (0, 0, 4), (0, 0, 1), cancel=token)
    with pytest.raises(arris.Interrupted) as raised:
        model.section(block, (0, 0, 4), (0, 0, 1), budget=0)
    assert raised.value.by == "budget"
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().section(block, (0, 0, 4), (0, 0, 1))
