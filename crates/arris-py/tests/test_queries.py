import json
import math

import arris
import pytest
from arris.build import Sketch, Solid, Workplane
from conftest import CORPUS, matches_oracle


def plate(model, hi=(40, 30, 10)):
    return model.primitive_box((0, 0, 0), hi)[0]


def test_a_through_hole_is_the_oracles():
    model = arris.Model()
    tool, _ = model.primitive_cylinder((20, 15, -1), (0, 0, 1), 4, 12)
    body, _ = model.cut(plate(model), tool)
    matches_oracle(model, body, "boolean/through-hole")


def test_a_blind_hole_is_the_oracles():
    model = arris.Model()
    tool, _ = model.primitive_cylinder((20, 15, 4), (0, 0, 1), 4, 12)
    body, _ = model.cut(plate(model), tool)
    matches_oracle(model, body, "boolean/blind-hole")


def test_the_bolt_pattern_is_the_oracles():
    model = arris.Model()
    body = plate(model, (100, 100, 10))
    for i in range(8):
        angle = math.radians(45 * i)
        centre = (50 + 35 * math.cos(angle), 50 + 35 * math.sin(angle), -1)
        tool, _ = model.primitive_cylinder(centre, (0, 0, 1), 3, 12)
        body, _ = model.cut(body, tool)
    matches_oracle(model, body, "boolean/bolt-pattern-8")


def test_a_filleted_box_is_the_oracles():
    model = arris.Model()
    cube, record = model.primitive_box((0, 0, 0), (2, 2, 2))
    # The vertical edge at x = 2, y = 2 is the box's own `Edge(Z, Max, Max)`.
    edge = record.generated_from(arris.Role("box", "Edge", "Z", "Max", "Max"))
    edges = [e for e in edge if isinstance(e, arris.Edge)]
    body, _ = model.fillet(cube, edges, 0.2)
    matches_oracle(model, body, "blend/box-edge-fillet")


def test_an_extruded_profile_is_the_oracles():
    model = arris.Model()
    sketch = arris.Profile(
        arris.Loop.polygon([(0, 0), (40, 0), (40, 30), (0, 30)]),
        holes=[arris.Loop.circle((20, 15), 4)],
    )
    body, _ = model.extrude(sketch, (0, 0, 1), 10)
    matches_oracle(model, body, "sweep/extrude-plate-with-hole")


def frustum_profile():
    # The fixture's plane: x along x, y along z, so the normal is -y.
    return arris.Profile(
        arris.Loop.polygon([(1, -1), (4, -1), (2, 1), (1, 1)]),
        normal=(0, -1, 0),
        x_axis=(1, 0, 0),
    )


def test_a_revolved_profile_is_the_oracles():
    model = arris.Model()
    body, _ = model.revolve(frustum_profile(), (0, 0, 0), (0, 0, 1), 2 * math.pi)
    matches_oracle(model, body, "sweep/revolve-frustum")


def test_pappus_for_an_extrusion_and_a_revolution():
    model = arris.Model()
    sketch = arris.Profile(
        arris.Loop.polygon([(0, 0), (6, 0), (6, 4), (0, 4)]),
        holes=[arris.Loop.circle((3, 2), 1)],
    )
    area, _ = sketch.area_and_centroid(model)
    body, _ = model.extrude(sketch, (0, 0, 1), 5)
    assert model.mass_properties(body).volume == pytest.approx(area * 5, rel=1e-9)

    # A ring section 1 wide and 5 tall, its centroid 2.5 from the axis.
    ring = arris.Profile(
        arris.Loop.polygon([(2, 0), (3, 0), (3, 5), (2, 5)]),
        normal=(0, -1, 0),
        x_axis=(1, 0, 0),
    )
    area, (u, _) = ring.area_and_centroid(model)
    body, _ = model.revolve(ring, (0, 0, 0), (0, 0, 1), 2 * math.pi)
    assert model.mass_properties(body).volume == pytest.approx(2 * math.pi * u * area, rel=1e-9)
    # A half turn sweeps half the volume.
    half, _ = model.revolve(ring, (0, 0, 0), (0, 0, 1), math.pi)
    assert model.mass_properties(half).volume == pytest.approx(math.pi * u * area, rel=1e-9)


def test_the_inertia_is_about_the_centroid_and_moves_by_parallel_axes():
    model = arris.Model()
    body, _ = model.primitive_box((-1, -1, -1), (1, 1, 1))
    props = model.mass_properties(body)
    assert props.inertia[0][0] == pytest.approx(8 * 4 / 6, rel=1e-12)
    corner = props.inertia_about((1, 1, 1))
    assert corner[0][0] == pytest.approx(8 * 4 / 6 + 8 * 2, rel=1e-12)


def test_the_surface_properties_of_a_solid_are_its_boundary_s():
    model = arris.Model()
    body, _ = model.primitive_box((-1, -1, -1), (1, 1, 1))
    props = model.surface_properties(body)
    assert props.area == pytest.approx(24, rel=1e-12)
    assert props.centroid == pytest.approx((0, 0, 0), abs=1e-12)
    # Two faces normal to x: 4 * 2/3 each; four others: 4 * 4/3 each.
    assert props.inertia[0][0] == pytest.approx(80 / 3, rel=1e-12)
    corner = props.inertia_about((1, 1, 1))
    assert corner[0][0] == pytest.approx(80 / 3 + 24 * 2, rel=1e-12)
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().surface_properties(body)


def test_a_half_cylinders_wall_has_its_centroid_two_r_over_pi_off_the_axis():
    model = arris.Model()
    body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    # A plane through the axis splits the cylinder into two halves. Each
    # half's wall is two quarter walls, so the half's figure is their sum.
    above, below, _ = model.split(body, (0, 0, 0), (1, 0, 0))
    for half in (above, below):
        walls = [f for f in model.faces(half) if model.surface(f).kind == "cylinder"]
        parts = [model.surface_properties(f) for f in walls]
        area = sum(p.area for p in parts)
        assert area == pytest.approx(math.pi * 2 * 5, rel=1e-9)
        centroid = [sum(p.area * p.centroid[i] for p in parts) / area for i in range(3)]
        assert abs(centroid[0]) == pytest.approx(2 * 2 / math.pi, rel=1e-9)
        assert centroid[1] == pytest.approx(0, abs=1e-9)
        assert centroid[2] == pytest.approx(2.5, rel=1e-9)
        # A body's figure is the sum of its faces': the walls and the caps.
        faces_area = sum(model.surface_properties(f).area for f in model.faces(half))
        assert model.surface_properties(half).area == pytest.approx(faces_area, rel=1e-9)
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().surface_properties(walls[0])


def test_a_face_handle_that_went_stale_raises_as_surface_does():
    model = arris.Model()
    kept, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
    freed, _ = model.primitive_box((5, 5, 5), (6, 6, 6))
    face = model.faces(freed)[0]
    assert model.retain([kept]) > 0
    with pytest.raises(arris.StaleHandleError):
        model.surface(face)
    with pytest.raises(arris.StaleHandleError):
        model.surface_properties(face)


def test_the_measures_stop_for_a_budget_and_refuse_a_foreign_body():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
    with pytest.raises(arris.Interrupted):
        model.mass_properties(body, budget=0)
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().mass_properties(body)


def test_a_box_walks_as_six_faces_twelve_edges_eight_vertices():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (1, 2, 3))
    assert len(model.shells(body)) == 1
    faces, edges, vertices = model.faces(body), model.edges(body), model.vertices(body)
    assert (len(faces), len(edges), len(vertices)) == (6, 12, 8)
    for face in faces:
        assert len(model.edges_of(face)) == 4
    for edge in edges:
        start, end = model.vertices_of(edge)
        assert start != end
        assert len(model.faces_of(body, edge)) == 2
        assert {start, end} <= set(vertices)
    for vertex in vertices:
        assert len(model.edges_at(body, vertex)) == 3


def test_a_reversed_edge_swaps_its_ends():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
    for edge in model.edges(body):
        start, end = model.vertices_of(edge)
        assert model.vertices_of(edge) == (start, end)
    # An edge reached through a face use may be reversed; its ends follow.
    seen = {
        (e.index, e.reversed): model.vertices_of(e)
        for face in model.faces(body)
        for e in model.edges_of(face)
    }
    for (index, reversed_), (start, end) in seen.items():
        other = seen.get((index, not reversed_))
        if other is not None:
            assert other == (end, start)


def test_a_cylinders_seam_is_one_edge_of_its_wall():
    model = arris.Model()
    body, record = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    wall = record.generated_from(arris.Role("cylinder", "Wall"))[0]
    seam = record.generated_from(arris.Role("cylinder", "Seam"))[0]
    edges_of_wall = model.edges_of(wall)
    assert edges_of_wall.count(seam) == 1
    assert len(edges_of_wall) == 3
    assert model.faces_of(body, seam) == [wall]


def test_face_frames_point_outward():
    model = arris.Model()
    body, record = model.primitive_box((0, 0, 0), (1, 2, 3))
    for coord, axis in zip("XYZ", ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        for side, sign in (("Max", 1), ("Min", -1)):
            face = record.generated_from(arris.Role("box", "Face", coord, side))[0]
            frame = model.face_frame(face)
            assert frame.z == pytest.approx(tuple(sign * a for a in axis), abs=1e-12)
    cylinder, made = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 1, 2)
    wall = made.generated_from(arris.Role("cylinder", "Wall"))[0]
    with pytest.raises(arris.OpDegenerateError):
        model.face_frame(wall)
    frame = model.frame_at(wall, math.pi / 2, 1.0)
    assert frame.z == pytest.approx((0, 1, 0), abs=1e-12)
    assert frame.origin == pytest.approx((0, 1, 1), abs=1e-12)
    with pytest.raises(arris.OpDegenerateError):
        model.frame_at(wall, math.pi / 2, 50.0)


def test_the_checker_reports_at_both_levels_and_refuses_a_bad_level():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
    fast, full = model.check(body), model.check(body, "full")
    assert fast.ok and full.ok and bool(fast) and len(full) == 0
    assert fast.violations == [] and str(full) == ""
    assert full.euler.faces == 6 and full.euler.genus == 0
    with pytest.raises(ValueError):
        model.check(body, "paranoid")
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().check(body)


def test_a_ray_fired_at_a_box_names_its_faces_and_an_edge():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (4, 3, 2))
    hits = model.ray_fire(body, (2, 1.5, -1), (0, 0, 2), all=True)
    assert [h.t for h in hits] == pytest.approx([1.0, 3.0], abs=1e-12)
    assert all(isinstance(h.entity, arris.Face) and not h.tangent for h in hits)
    assert hits[0].normal == pytest.approx((0, 0, -1), abs=1e-12)
    assert hits[1].point == pytest.approx((2, 1.5, 2), abs=1e-12)
    assert model.ray_fire(body, (2, 1.5, -1), (0, 0, 2))[0].t == hits[0].t
    [edge] = model.ray_fire(body, (5, 4, 1), (-1, -1, 0))[:1]
    assert isinstance(edge.entity, arris.Edge)
    assert model.ray_fire(body, (9, 9, 9), (1, 0, 0)) == []


def test_a_ray_fire_refusal_names_the_entity():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (4, 3, 2))
    with pytest.raises(arris.OpDegenerateError):
        model.ray_fire(body, (2, 1.5, -1), (0, 0, 0))
    with pytest.raises(arris.OpDegenerateError):  # lies in the bottom face
        model.ray_fire(body, (-1, 1.5, 0), (1, 0, 0))


def test_a_point_snaps_to_the_nearest_face_edge_and_vertex_of_a_box():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (4, 3, 2))
    over = model.distance((1, 1, 5), body)
    assert over.distance == pytest.approx(3, abs=1e-12) and over.unique and not over.contained
    assert over.a.entity is None and over.a.param is None
    assert isinstance(over.b.entity, arris.Face)
    assert over.b.point == pytest.approx((1, 1, 2), abs=1e-12)
    assert over.b.param is not None and len(over.b.param) == 2
    beside = model.distance((2, 4, 3), body)
    assert beside.distance == pytest.approx(2**0.5, abs=1e-12)
    assert isinstance(beside.b.entity, arris.Edge) and isinstance(beside.b.param, float)
    past = model.distance(body, (5, 4, 3))
    assert past.distance == pytest.approx(3**0.5, abs=1e-12)
    assert isinstance(past.a.entity, arris.Vertex) and past.a.param is None
    assert past.a.point == pytest.approx((4, 3, 2), abs=1e-12)
    inside = model.distance((1, 1, 1), body)
    assert inside.contained and inside.distance == 0.0


def test_two_bodies_apart_touching_and_nested():
    model = arris.Model()
    a, _ = model.primitive_box((0, 0, 0), (4, 3, 2))
    apart, _ = model.primitive_box((10, 0, 0), (12, 3, 2))
    inner, _ = model.primitive_box((1, 1, 0.5), (2, 2, 1.5))
    found = model.distance(a, apart)
    assert found.distance == pytest.approx(6, abs=1e-12) and not found.contained
    assert found.a.point[0] == pytest.approx(4, abs=1e-12)
    assert found.b.point[0] == pytest.approx(10, abs=1e-12)
    assert not found.unique  # a whole face of each is as near
    swapped = model.distance(apart, a)
    assert swapped.distance == found.distance and swapped.a.point[0] == found.b.point[0]
    nested = model.distance(a, inner)
    assert nested.contained and nested.distance == 0.0
    face = model.faces(apart)[0]
    assert model.distance(a, face).distance >= 6 - 1e-12


def test_a_distance_refusal_and_a_foreign_handle():
    model = arris.Model()
    body, _ = model.primitive_box((0, 0, 0), (4, 3, 2))
    with pytest.raises(arris.OpDegenerateError):
        model.distance((float("nan"), 0, 0), body)
    with pytest.raises(arris.OpDegenerateError):
        model.distance((0, 0, 0), model.shells(body)[0])
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().distance((0, 0, 0), body)
    with pytest.raises(arris.Interrupted):
        model.distance((1, 1, 5), body, budget=0)


def test_interference_of_two_boxes_in_every_pose():
    model = arris.Model()
    a, _ = model.primitive_box((0, 0, 0), (10, 10, 10))
    poses = {
        "apart": (20, 0, 0),
        "face": (10, 0, 0),
        "curve": (10, 10, 0),
        "point": (10, 10, 10),
    }
    boxes = {k: model.primitive_box(o, (o[0] + 10, o[1] + 10, o[2] + 10))[0] for k, o in poses.items()}
    far = model.interference(a, boxes["apart"])
    assert far.kind == "apart" and far.distance.distance == pytest.approx(10, abs=1e-12)
    assert far.contact is far.at is far.volume is far.a_in_b is far.b_in_a is None
    for contact in ("face", "curve", "point"):
        for first, second in ((a, boxes[contact]), (boxes[contact], a)):
            touch = model.interference(first, second)
            assert touch.kind == "touching" and touch.contact == contact
            assert len(touch.at) == 3 and touch.distance is None and touch.volume is None
    crossing, _ = model.primitive_box((5, 5, 5), (15, 15, 15))
    over = model.interference(a, crossing)
    assert over.kind == "overlapping" and over.volume == pytest.approx(125, abs=1e-9)
    assert over.a_in_b is False and over.b_in_a is False and over.contact is None
    inner, _ = model.primitive_box((2, 2, 2), (4, 4, 4))
    nested = model.interference(a, inner)
    assert nested.volume == pytest.approx(8, abs=1e-9) and nested.b_in_a and not nested.a_in_b
    assert model.interference(a, a).a_in_b is True


def test_interference_many_lists_the_pairs_that_are_not_apart_in_order():
    model = arris.Model()
    cubes = [
        model.primitive_box((x, 0, 0), (x + 10, 10, 10))[0] for x in (0, 40, 5, 10)
    ]
    clashes = model.interference_many(cubes)
    assert [c.operands for c in clashes] == [(0, 2), (0, 3), (2, 3)]
    assert clashes[0].interference.kind == "overlapping"
    assert clashes[1].interference.kind == "touching" and clashes[1].interference.contact == "face"
    assert model.interference_many([]) == []


def test_interference_takes_a_budget_and_refuses_a_foreign_body():
    model, other = arris.Model(), arris.Model()
    a, _ = model.primitive_box((0, 0, 0), (2, 2, 2))
    b, _ = model.primitive_box((1, 1, 1), (3, 3, 3))
    foreign, _ = other.primitive_box((0, 0, 0), (2, 2, 2))
    with pytest.raises(arris.ForeignHandleError):
        model.interference(a, foreign)
    with pytest.raises(arris.Interrupted):
        model.interference(a, b, budget=0)


def test_classify_points_gives_the_codes_of_a_box_and_a_cylinder():
    model = arris.Model()
    box, _ = model.primitive_box((0, 0, 0), (2, 2, 2))
    points = [(1, 1, 1), (3, 1, 1), (2, 1, 1), (2, 2, 2)]
    assert list(model.classify_points(box, points)) == [1, 0, 2, 2]
    cylinder, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    codes = model.classify_points(cylinder, [(0, 0, 2.5), (2, 0, 2.5), (3, 0, 2.5), (0, 0, 0)])
    assert list(codes) == [1, 2, 0, 2]


def test_points_as_a_sequence_or_as_bytes_give_equal_codes():
    import struct

    model = arris.Model()
    box, _ = model.primitive_box((0, 0, 0), (2, 2, 2))
    points = [(1, 1, 1), (3, 1, 1), (2, 1, 1), (0.5, 0.5, -1)]
    flat = struct.pack(f"<{3 * len(points)}d", *(c for p in points for c in p))
    codes = model.classify_points(box, points)
    assert isinstance(codes, bytes) and list(codes) == [1, 0, 2, 0]
    assert model.classify_points(box, flat) == codes
    assert model.classify_points(box, bytearray(flat)) == codes
    assert model.classify_points(box, memoryview(flat)) == codes


def test_the_positions_of_a_body_are_all_on_it():
    model = arris.Model()
    cylinder, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 5)
    mesh = model.tessellate(cylinder, 0.1)
    codes = model.classify_points(cylinder, mesh.positions)
    assert len(codes) == mesh.n_positions
    assert set(codes) == {2}


def test_classify_points_takes_numpy_points_as_bytes():
    numpy = pytest.importorskip("numpy")
    model = arris.Model()
    box, _ = model.primitive_box((0, 0, 0), (2, 2, 2))
    points = numpy.array([[1, 1, 1], [3, 1, 1], [2, 1, 1]], dtype=float)
    codes = model.classify_points(box, points.astype("<f8").tobytes())
    assert numpy.frombuffer(codes, dtype="i1").tolist() == [1, 0, 2]


def test_classify_points_refuses_a_bad_length_a_nan_and_a_budget():
    model, other = arris.Model(), arris.Model()
    box, _ = model.primitive_box((0, 0, 0), (2, 2, 2))
    with pytest.raises(ValueError):
        model.classify_points(box, bytes(23))
    with pytest.raises(arris.OpDegenerateError):
        model.classify_points(box, [(float("nan"), 0, 0)])
    with pytest.raises(arris.Interrupted):
        model.classify_points(box, [(1, 1, 1)] * 3, budget=1)
    with pytest.raises(arris.ForeignHandleError):
        other.classify_points(box, [(1, 1, 1)])


def test_tight_bounds_of_a_shaft_collar():
    model = arris.Model()
    blank, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 2)
    bore, _ = model.primitive_cylinder((0, 0, -1), (0, 0, 1), 1, 4)
    ring, _ = model.cut(blank, bore)
    hole, _ = model.primitive_cylinder((0, -3, 1), (0, 1, 0), 0.5, 6)
    shaft_collar, _ = model.cut(ring, hole)
    lo, hi = model.tight_bounds(shaft_collar)
    # The fitted cross-hole edges extend about 3e-9 past the nominal y sides.
    assert lo == pytest.approx((-2, -2, 0), abs=1e-8, rel=0)
    assert hi == pytest.approx((2, 2, 2), abs=1e-8, rel=0)
    padded_lo, padded_hi = model.bounds(shaft_collar)
    pad = 2 * model.tolerance
    assert padded_lo == pytest.approx((-2 - pad, -2 - pad, -pad), abs=1e-8, rel=0)
    assert padded_hi == pytest.approx((2 + pad, 2 + pad, 2 + pad), abs=1e-8, rel=0)


def test_tight_bounds_of_a_spacer_ring():
    model = arris.Model()
    radius, half_slot = 21.19, 1.25
    blank, _ = model.primitive_cylinder((0, 0, 0), (0, -1, 0), radius, 1.51)
    rims = [edge for edge in model.edges(blank) if model.curve(edge).kind == "circle"]
    bevel, _ = model.chamfer(blank, rims, 0.4)
    slot, _ = model.primitive_box((11.608, -1.255, -half_slot), (24.718, 1.255, half_slot))
    spacer_ring, _ = model.cut(bevel, slot)
    lo, hi = model.tight_bounds(spacer_ring)
    assert lo == pytest.approx((-radius, -1.51, -radius), abs=1e-6, rel=0)
    assert hi == pytest.approx((math.sqrt(radius**2 - half_slot**2), 0, radius), abs=1e-6, rel=0)


def test_tight_bounds_of_a_clevis_pin():
    model = arris.Model()
    blank, _ = model.primitive_cylinder((0, -21.385, 0), (0, 1, 0), 5.94, 42.77)
    rims = [edge for edge in model.edges(blank) if model.curve(edge).kind == "circle"]
    bevel, _ = model.chamfer(blank, rims, 1.19)
    hole, _ = model.primitive_cylinder((0, 0, -7), (0, 0, 1), 1.19, 14)
    clevis_pin, _ = model.cut(bevel, hole)
    lo, hi = model.tight_bounds(clevis_pin)
    assert lo == pytest.approx((-5.94, -21.385, -5.94), abs=1e-6, rel=0)
    assert hi == pytest.approx((5.94, 21.385, 5.94), abs=1e-6, rel=0)


@pytest.fixture(params=["built", "native"])
def transverse_bore(request):
    profile = arris.Profile(arris.Loop.polygon([(0, 0), (6, 0), (6, 12), (0, 12)]))
    model = arris.Model()
    blank, _ = model.revolve(profile, (0, 0, 0), (0, 1, 0), math.tau)
    bore, _ = model.primitive_cylinder((0, 5, -8), (0, 0, 1), 2, 16)
    body, record = model.cut(blank, bore)
    if request.param == "native":
        data = model.write_body(body, record)
        model = arris.Model()
        body = model.read_body(data).body
    return model, body


def transverse_bore_extents(model, body):
    body_box = ((-6, 0, -6), (6, 12, 6))
    extents = {"body": (body, body_box, 2)}
    for face in model.faces(body):
        surface = model.surface(face)
        if surface.kind == "cylinder":
            if surface.axis == (0, 1, 0):
                extents["outer wall"] = (face, body_box, 2)
            elif surface.axis == (0, 0, 1):
                extents["bore wall"] = (face, ((-2, 3, -6), (2, 7, 6)), 2)
    rim_end = math.sqrt(32)
    for edge in model.edges(body):
        curve = model.curve(edge)
        if curve.kind == "nurbs":
            if curve.start[2] > 0:
                extents["positive rim"] = (edge, ((-2, 3, rim_end), (2, 7, 6)), 1)
            else:
                extents["negative rim"] = (edge, ((-2, 3, -6), (2, 7, -rim_end)), 1)
    return extents


def test_tight_bounds_of_a_transverse_bore(transverse_bore):
    model, body = transverse_bore
    report = model.check(body, "full")
    assert report.ok and not report.unchecked, str(report)
    line = report.euler
    assert (line.vertices, line.edges, line.faces, line.loops, line.shells, line.genus) == (
        4,
        6,
        4,
        6,
        1,
        1,
    )
    props = model.mass_properties(body)
    # Independent cylinder integrals at the pinned Gym fixture's limits.
    assert props.volume == pytest.approx(1208.4961250948534, rel=1e-6)
    assert props.area == pytest.approx(799.6028445265863, rel=1e-6)
    assert props.centroid == pytest.approx((0, 6.123022240757512, 0), abs=1e-6, rel=1e-6)
    extents = transverse_bore_extents(model, body)
    assert set(extents) == {"outer wall", "bore wall", "negative rim", "positive rim", "body"}
    for name, (entity, (want_lo, want_hi), _) in extents.items():
        lo, hi = model.tight_bounds(entity)
        assert lo == pytest.approx(want_lo, abs=model.tolerance, rel=0), name
        assert hi == pytest.approx(want_hi, abs=model.tolerance, rel=0), name
    with pytest.raises(arris.Interrupted):
        model.tight_bounds(extents["bore wall"][0], budget=64)


@pytest.mark.parametrize("name", ["outer wall", "bore wall", "positive rim", "negative rim", "body"])
def test_padded_bounds_of_a_transverse_bore(transverse_bore, name):
    model, body = transverse_bore
    entity, (want_lo, want_hi), padding = transverse_bore_extents(model, body)[name]
    # The stored vertex, edge and face tolerances all equal the model default.
    # A rim carries one pad and a face carries its boundary pad plus its own.
    pad = padding * model.tolerance
    lo, hi = model.bounds(entity)
    slack = model.tolerance * 0.5
    assert lo == pytest.approx(tuple(x - pad for x in want_lo), abs=slack, rel=0)
    assert hi == pytest.approx(tuple(x + pad for x in want_hi), abs=slack, rel=0)


def test_transverse_bore_padding_in_translated_cylinder_charts(transverse_bore):
    source, body = transverse_bore
    doc = json.loads(source.write_body_json(body))
    geometry = doc["model"]
    tol = source.tolerance
    # Keep the parameter ranges and 3D curves fixed. Move each cylinder's
    # pcurves by a whole turn in its angular coordinate.
    for face in geometry["faces"]:
        face = face["value"]
        surface = geometry["surfaces"][face["surface"]["index"]]["value"]
        cylinder = surface.get("Cylinder")
        if cylinder is None:
            continue
        shift = math.tau if cylinder["radius"] == 6 else -math.tau
        face["tolerance"] = 2 * tol
        trims = {
            coedge["pcurve"]["index"]
            for loop in face["loops"]
            for coedge in loop["coedges"]
        }
        for index in trims:
            trim = geometry["curve2s"][index]["value"]
            if "Nurbs" in trim:
                for control in trim["Nurbs"]["control_points"]:
                    control[0] += shift
            else:
                trim["Line"]["origin"][0] += shift
    for edge in geometry["edges"]:
        edge["value"]["tolerance"] = 3 * tol
    for vertex in geometry["vertices"]:
        vertex = vertex["value"]
        vertex["tolerance"] = (5 if vertex["point"][2] > 0 else 4) * tol

    model = arris.Model()
    body = model.read_body_json(json.dumps(doc)).body
    report = model.check(body, "full")
    assert report.ok and not report.unchecked, str(report)
    extents = transverse_bore_extents(model, body)
    for name in ("positive rim", "negative rim", "bore wall", "outer wall"):
        entity, (want_lo, want_hi), _ = extents[name]
        lo, hi = model.tight_bounds(entity)
        assert lo == pytest.approx(want_lo, abs=tol, rel=0), name
        assert hi == pytest.approx(want_hi, abs=tol, rel=0), name

    # The positive rim's vertex reaches its minimum Z and maximum X.
    # Both rims reach the bore wall's maximum X, with the larger vertex
    # ball controlling that side. The bore face adds its own two units.
    padding = {
        "positive rim": ((3, 3, 5), (5, 3, 3)),
        "negative rim": ((3, 3, 3), (4, 3, 4)),
        "bore wall": ((5, 5, 5), (7, 5, 5)),
    }
    for name, (min_pad, max_pad) in padding.items():
        entity, (want_lo, want_hi), _ = extents[name]
        lo, hi = model.bounds(entity)
        assert lo == pytest.approx(
            tuple(x - p * tol for x, p in zip(want_lo, min_pad)), abs=0.5 * tol, rel=0
        ), name
        assert hi == pytest.approx(
            tuple(x + p * tol for x, p in zip(want_hi, max_pad)), abs=0.5 * tol, rel=0
        ), name


def test_tight_bounds_checks_handle_ownership_and_accepts_controls():
    model = arris.Model()
    body = plate(model)
    with pytest.raises(arris.ForeignHandleError):
        arris.Model().tight_bounds(body)
    with pytest.raises(arris.Interrupted):
        model.tight_bounds(body, budget=0)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted):
        model.tight_bounds(body, cancel=token)


VENTURI = CORPUS / "query/gym-tilted-circle-loft"
VENTURI_BOUNDS_LIMIT = 1e-6  # Gym's six-side agreement limit.


@pytest.fixture(params=["built", "native"])
def venturi_loft(request):
    def build(mode):
        recipe = json.loads((VENTURI / "sections.json").read_text())
        sections = recipe["sections"][:2] if mode == "two-circle" else recipe["sections"]
        profiles = [
            Workplane.of(origin, normal, x_axis=(-normal[1], normal[0], 0)).circle(radius)
            for origin, normal, radius in sections
        ]
        parameters = recipe["section_parameters"] if mode == "three-explicit" else None
        model = arris.Model()
        solid = Sketch.loft(profiles, kind="smooth", model=model, section_parameters=parameters)
        if request.param == "native":
            data = model.write_body(solid.body, solid.provenance)
            model = arris.Model()
            imported = model.read_body(data)
            return model, imported.body, imported.translated()
        return model, solid.body, solid.provenance

    return build


def venturi_oracle_box(mode):
    oracle = json.loads((VENTURI / "expected.json").read_text())
    return tuple(value for corner in oracle[mode]["measures"]["bounds"] for value in corner)


@pytest.mark.parametrize("mode", ["two-circle", "three-default", "three-explicit"])
def test_tight_bounds_of_the_venturi_loft(venturi_loft, mode):
    model, body, provenance = venturi_loft(mode)
    report = model.check(body, "full")
    assert report.ok and not report.unchecked, str(report)
    euler = report.euler
    topology = (euler.vertices, euler.edges, euler.faces, euler.loops, euler.shells, euler.genus)
    assert topology == (2, 3, 3, 3, 1, 0)
    assert model.body_kind(body) == "solid"
    assert provenance.generated_from(arris.Role("loft", "Body", 0)) == [body]
    assert not provenance.modified and not provenance.deleted
    assert {
        role: [(type(entity), entity.index) for entity in entities]
        for role, entities in provenance.generated
    } == {
        arris.Role("loft", "Body", 0): [(arris.Body, 0)],
        arris.Role("loft", "Shell", 0): [(arris.Shell, 0)],
        arris.Role("loft", "StartCap", 0): [(arris.Face, 0)],
        arris.Role("loft", "EndCap", 0): [(arris.Face, 1)],
        arris.Role("loft", "Side", 0, 0, 0): [(arris.Face, 2)],
        arris.Role("loft", "StartEdge", 0, 0, 0): [(arris.Edge, 0)],
        arris.Role("loft", "EndEdge", 0, 0, 0): [(arris.Edge, 1)],
        arris.Role("loft", "Rise", 0, 0, 0): [(arris.Edge, 2)],
        arris.Role("loft", "StartVertex", 0, 0, 0): [(arris.Vertex, 0)],
        arris.Role("loft", "EndVertex", 0, 0, 0): [(arris.Vertex, 1)],
    }

    lo, hi = model.tight_bounds(body)
    goal = venturi_oracle_box("two-circle" if mode == "two-circle" else "three-circle")
    if mode == "three-default":
        # The default chord placement gives a different skin. The tight
        # box still agrees on the coordinates fixed by the end circles.
        assert lo[1] < goal[1] - VENTURI_BOUNDS_LIMIT
        assert hi[2] < goal[5] - VENTURI_BOUNDS_LIMIT
        assert (lo[0], *hi[:2]) == pytest.approx(
            (goal[0], *goal[3:5]), abs=2 * model.tolerance, rel=0
        )
    else:
        assert (*lo, *hi) == pytest.approx(goal, abs=VENTURI_BOUNDS_LIMIT, rel=0)


def test_padded_bounds_of_the_two_circle_venturi_loft(venturi_loft):
    model, body, _ = venturi_loft("two-circle")
    lo, hi = model.bounds(body)
    assert (*lo, *hi) == pytest.approx(
        venturi_oracle_box("two-circle"), abs=VENTURI_BOUNDS_LIMIT, rel=0
    )


def test_padded_bounds_of_the_explicit_venturi_loft(venturi_loft):
    model, body, _ = venturi_loft("three-explicit")
    lo, hi = model.bounds(body)
    assert (*lo, *hi) == pytest.approx(
        venturi_oracle_box("three-circle"), abs=VENTURI_BOUNDS_LIMIT, rel=0
    )


@pytest.mark.parametrize("mode", ["two-circle", "three-default", "three-explicit"])
def test_venturi_loft_pads_each_certified_entity(venturi_loft, mode):
    model, body, _ = venturi_loft(mode)
    tol = model.tolerance

    def inflated(box):
        lo, hi = box
        return tuple(x - tol for x in lo), tuple(x + tol for x in hi)

    def union(boxes):
        return (
            tuple(min(b[0][axis] for b in boxes) for axis in range(3)),
            tuple(max(b[1][axis] for b in boxes) for axis in range(3)),
        )

    def check_padding(got, expected):
        lo, hi = got
        want_lo, want_hi = expected
        # The old curve hull and the clipped certificate can round their
        # common extrema differently before the same padding is applied.
        assert all(a <= b + 4 * math.ulp(b) for a, b in zip(lo, want_lo))
        assert all(a >= b - 4 * math.ulp(b) for a, b in zip(hi, want_hi))
        assert (*lo, *hi) == pytest.approx((*want_lo, *want_hi), abs=0.5 * tol, rel=0)

    for edge in model.edges(body):
        check_padding(model.bounds(edge), inflated(model.tight_bounds(edge)))
    faces = model.faces(body)
    for face in faces:
        boundary = [model.bounds(edge) for edge in model.edges_of(face)]
        check_padding(model.bounds(face), inflated(union([model.tight_bounds(face), *boundary])))
    assert model.bounds(body) == union([model.bounds(face) for face in faces])


def test_tight_bounds_controls_on_the_venturi_skin(venturi_loft):
    model, _, provenance = venturi_loft("three-explicit")
    (side,) = provenance.generated_from(arris.Role("loft", "Side", 0, 0, 0))
    with pytest.raises(arris.Interrupted) as stopped:
        model.tight_bounds(side, budget=64)
    assert (stopped.value.by, stopped.value.steps) == ("budget", 64)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as stopped:
        model.tight_bounds(side, cancel=token)
    assert stopped.value.by == "poll"


def rounded_rim_fixture(slug):
    directory = "query/benchcad-rounded-rim-bounds"
    return json.loads((CORPUS / directory / "oracle.json").read_text())[slug][
        "closed_form"
    ]


@pytest.fixture(scope="module", params=["built", "native"])
def keyway_through_filleted_rim(request):
    model = arris.Model()
    cylinder = Workplane.XZ().circle(12).extrude(17.28, model=model)
    clearance = math.hypot(24, 17.28, 24)
    drill = Solid.cylinder((0, 0, 0), (0, -1, 0), 3.4, clearance, model=model)
    ring = cylinder.cut(drill)
    rims = [
        edge
        for edge in model.edges(ring.body)
        if model.curve(edge).kind == "circle" and model.curve(edge).start[1] == 0
    ]
    rounded = ring.fillet(rims, 0.8)
    pad = 2 * model.tolerance
    plane = Workplane(
        (0, -17.28 - pad - clearance, 3.4), (-1, 0, 0), (0, 0, 1), (0, 1, 0)
    )
    keyway = plane.rect(3.1, 1.86).extrude(17.28 + 2 * (pad + clearance), model=model)
    body = rounded.cut(keyway).body
    return rounded_rim_stage(model, body, request.param)


@pytest.fixture(scope="module", params=["built", "native"])
def slot_into_rounded_rim(request):
    model = arris.Model()
    plane = Workplane.YZ()
    cylinder = plane.circle(52.41).extrude(1.57, model=model)
    clearance = math.hypot(1.57, 2 * 52.41, 2 * 52.41)
    pad = 2 * model.tolerance
    drill = (
        plane.offset(-pad - clearance)
        .circle(41.925)
        .extrude(1.57 + 2 * (pad + clearance), model=model)
    )
    blank = cylinder.cut(drill)
    rims = [
        edge for edge in model.edges(blank.body) if model.curve(edge).kind == "circle"
    ]
    rounded = blank.fillet(rims, 0.42)
    slot_plane = Workplane((-1.285, 47.167, 0), plane.x, plane.y, plane.z)
    slot = slot_plane.rect(21.97, 2.5).extrude(2.57, model=model)
    return rounded_rim_stage(model, rounded.cut(slot).body, request.param)


def rounded_rim_stage(model, body, stage):
    if stage == "native":
        data = model.write_body(body)
        model = arris.Model()
        body = model.read_body(data).body
    return model, body


def keyway_extents(model, body):
    # The radius of the rounded bore grows monotonically from 3.4 at
    # Y = -0.8 to 4.2 at Y = 0. Restrict its circles to X = +/-1.55.
    half_width = 1.55
    bore_end = math.sqrt(3.4**2 - half_width**2)
    cap_end = math.sqrt(4.2**2 - half_width**2)
    faces = [(face, model.surface(face)) for face in model.faces(body)]
    [cap] = [face for face, s in faces if s.kind == "plane" and s.normal == (0, 1, 0)]
    boxes = {"retained cap": (cap, ((-11.2, 0, -11.2), (11.2, 0, 11.2)), 2)}
    for side, x, xmin, xmax in (
        ("negative", -half_width, -4.2, 0),
        ("positive", half_width, 0, 4.2),
    ):
        [wall] = [
            face
            for face, s in faces
            if s.kind == "plane" and abs(s.normal[0]) == 1 and s.origin[0] == x
        ]
        [edge] = [
            edge for edge in model.edges_of(wall) if model.curve(edge).kind == "nurbs"
        ]
        [fillet] = [
            face
            for face, s in faces
            if s.kind == "torus"
            and any(e.index == edge.index for e in model.edges_of(face))
        ]
        boxes[f"{side} keyway wall"] = (wall, ((x, -17.28, bore_end), (x, 0, 4.33)), 2)
        boxes[f"{side} inner fillet"] = (
            fillet,
            ((xmin, -0.8, -4.2), (xmax, 0, cap_end)),
            2,
        )
        boxes[f"{side} keyway rim"] = (edge, ((x, -0.8, bore_end), (x, 0, cap_end)), 1)
    return boxes


def slot_extents(model, body):
    radius, half_width, near, far, height = 52.41, 1.25, 0.42, 1.15, 1.57
    limit = math.sqrt(radius**2 - half_width**2)
    faces = [(face, model.surface(face)) for face in model.faces(body)]
    [wall] = [face for face, s in faces if s.kind == "cylinder" and s.radius == radius]
    boxes = {
        "outer cylinder": (wall, ((near, -radius, -radius), (far, limit, radius)), 2)
    }
    for side, centre, xlo, xhi in (
        ("near", near, 0, near),
        ("far", far, far, height),
    ):
        [fillet] = [
            face
            for face, s in faces
            if s.kind == "torus"
            and s.major_radius == pytest.approx(radius - near)
            and s.origin[0] == pytest.approx(centre)
        ]
        boxes[f"{side} outer fillet"] = (
            fillet,
            ((xlo, -radius, -radius), (xhi, limit, radius)),
            2,
        )
        [rim] = [
            edge
            for edge in model.edges_of(wall)
            if (curve := model.curve(edge)).kind == "circle"
            and curve.origin[0] == pytest.approx(centre)
        ]
        boxes[f"{side} outer rim"] = (
            rim,
            ((centre, -radius, -radius), (centre, limit, radius)),
            1,
        )
    for side, z in (("negative", -half_width), ("positive", half_width)):
        [edge] = [
            edge
            for edge in model.edges_of(wall)
            if (curve := model.curve(edge)).kind == "line"
            and curve.start[2] == pytest.approx(z)
        ]
        boxes[f"{side} full-radius slot edge"] = (
            edge,
            ((near, limit, z), (far, limit, z)),
            1,
        )
    return boxes


def test_tight_bounds_of_keyway_through_filleted_rim(keyway_through_filleted_rim):
    model, body = keyway_through_filleted_rim
    expected = rounded_rim_fixture("cq-keyway-through-filleted-rim-bounds")
    assert_rounded_rim_tight(model, body, expected, keyway_extents(model, body))


def test_tight_bounds_of_slot_into_rounded_rim(slot_into_rounded_rim):
    model, body = slot_into_rounded_rim
    expected = rounded_rim_fixture("cq-slot-into-rounded-rim-bounds")
    assert_rounded_rim_tight(model, body, expected, slot_extents(model, body))


def assert_rounded_rim_tight(model, body, expected, extents):
    report = model.check(body, "full")
    assert report.ok and not report.violations and not report.unchecked, str(report)
    assert (report.euler.shells, report.euler.genus) == (
        expected["shells"],
        expected["genus"],
    )
    props = model.mass_properties(body)
    assert props.volume == pytest.approx(expected["volume"], rel=1e-6, abs=0)
    assert props.area == pytest.approx(expected["area"], rel=1e-6, abs=0)
    for actual, want in zip(props.centroid, expected["centroid"], strict=True):
        assert abs(actual - want) <= 1e-6 * max(1, abs(want))
    for name, (entity, (want_lo, want_hi), _) in {
        **extents,
        "body": (body, expected["bounds"], 2),
    }.items():
        lo, hi = model.tight_bounds(entity)
        assert lo == pytest.approx(want_lo, abs=model.tolerance, rel=0), name
        assert hi == pytest.approx(want_hi, abs=model.tolerance, rel=0), name


def assert_rounded_rim_padding(model, selection):
    entity, (want_lo, want_hi), allowances = selection
    pad = allowances * model.tolerance
    lo, hi = model.bounds(entity)
    assert lo == pytest.approx(
        tuple(x - pad for x in want_lo), abs=0.5 * model.tolerance, rel=0
    )
    assert hi == pytest.approx(
        tuple(x + pad for x in want_hi), abs=0.5 * model.tolerance, rel=0
    )


@pytest.mark.parametrize(
    "name",
    [
        "retained cap",
        "positive keyway wall",
        "positive inner fillet",
        "negative keyway rim",
        "positive keyway rim",
        "negative keyway wall",
        "negative inner fillet",
        "body",
    ],
)
def test_padded_bounds_of_keyway_through_filleted_rim(
    keyway_through_filleted_rim, name
):
    model, body = keyway_through_filleted_rim
    expected = rounded_rim_fixture("cq-keyway-through-filleted-rim-bounds")
    selection = (
        (body, expected["bounds"], 2)
        if name == "body"
        else keyway_extents(model, body)[name]
    )
    assert_rounded_rim_padding(model, selection)


@pytest.mark.parametrize(
    "name",
    [
        "outer cylinder",
        "near outer fillet",
        "near outer rim",
        "far outer rim",
        "negative full-radius slot edge",
        "positive full-radius slot edge",
        "far outer fillet",
        "body",
    ],
)
def test_padded_bounds_of_slot_into_rounded_rim(slot_into_rounded_rim, name):
    model, body = slot_into_rounded_rim
    expected = rounded_rim_fixture("cq-slot-into-rounded-rim-bounds")
    selection = (
        (body, expected["bounds"], 2)
        if name == "body"
        else slot_extents(model, body)[name]
    )
    assert_rounded_rim_padding(model, selection)


def test_tight_bounds_controls_on_fitted_torus(keyway_through_filleted_rim):
    model, body = keyway_through_filleted_rim
    face, _, _ = keyway_extents(model, body)["negative inner fillet"]
    with pytest.raises(arris.Interrupted) as stopped:
        model.tight_bounds(face, budget=64)
    assert (stopped.value.by, stopped.value.steps) == ("budget", 64)
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as stopped:
        model.tight_bounds(face, cancel=token)
    assert stopped.value.by == "poll"
