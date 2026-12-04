import json

import arris
import pytest
from conftest import matches_oracle


def test_a_role_reads_as_kind_part_and_fields():
    top = arris.Role("box", "Face", "Z", "Max")
    assert (top.kind, top.part, top.fields) == ("box", "Face", ("Z", "Max"))
    assert str(top) == "box:Face(Z, Max)"
    side = arris.Role("extrude", "Side", 0, 3)
    assert side.fields == (0, 3)
    assert arris.Role("cylinder", "Wall").fields == ()


def test_roles_are_values():
    a = arris.Role("box", "Face", "Z", "Max")
    assert a == arris.Role("box", "Face", "Z", "Max")
    assert a != arris.Role("box", "Face", "Z", "Min")
    assert len({a, arris.Role("box", "Face", "Z", "Max")}) == 1


def test_a_consumer_role_carries_its_namespace_and_key():
    role = arris.Role.consumer(7, 42)
    assert (role.namespace, role.key) == (7, 42)
    assert (role.kind, role.part, role.fields) == ("consumer", "Key", (7, 42))
    assert role == arris.Role("consumer", "Key", 7, 42)
    assert str(role) == "consumer:7/42"
    assert arris.Role("box", "Body").namespace is None


def test_a_split_cap_role_names_its_side():
    cap = arris.Role("split", "Cap", "Negative")
    assert (cap.kind, cap.part, cap.fields) == ("split", "Cap", ("Negative",))
    assert str(cap) == "split:Cap(Negative)"
    assert cap != arris.Role("split", "Cap", "Positive")


@pytest.mark.parametrize(
    "request_",
    [
        ("sphere", "Wall"),
        ("box", "Wall"),
        ("box", "Face", "Z"),
        ("box", "Face", "W", "Max"),
        ("box", "Face", "Z", "Up"),
        ("box", "Body", "Z"),
        ("extrude", "Side", 0),
        ("consumer", "Key", 2**40, 1),
        ("split", "Cap", "Max"),
        ("split", "Cap"),
    ],
)
def test_a_request_that_is_no_role_is_a_value_error(request_):
    with pytest.raises(ValueError):
        arris.Role(*request_)


def body_entities(model, body):
    return [
        body,
        *model.shells(body),
        *model.faces(body),
        *model.edges(body),
        *model.vertices(body),
    ]


def oriented(handles):
    return [(handle, handle.reversed) for handle in handles]


def oriented_origins(record, output):
    return [
        (relation, origin, getattr(origin, "reversed", None))
        for relation, origin in record.origins(output)
    ]


@pytest.fixture(params=["unit-scale", "placed-scale", "placed-translation"])
def copied_box(request):
    model = arris.Model()
    if request.param == "unit-scale":
        source, _ = model.primitive_box((0, 0, 0), (1, 1, 1))
        result, record = model.scale_body(source, 2)
        measures = (8, 24, (1, 1, 1))
    else:
        centred, _ = model.primitive_box((-1, -2, -3), (1, 2, 3))
        source, _ = model.transform(centred, (5, -3, 2))
        if request.param == "placed-scale":
            result, record = model.scale_body(source, 2)
            matches_oracle(model, result, "transform/scale-placed-box")
            measures = (384, 352, (10, -6, 4))
        else:
            result, record = model.transform(source, (1, 0, 0))
            measures = (48, 88, (6, -3, 2))

    volume, area, centroid = measures
    props = model.mass_properties(result)
    assert props.volume == pytest.approx(volume)
    assert props.area == pytest.approx(area)
    assert props.centroid == pytest.approx(centroid)
    report = model.check(result, "full")
    assert report.ok and not report.unchecked, report
    return model, source, result, record


def test_a_box_copy_records_one_image_for_every_entity(copied_box):
    model, source, result, record = copied_box
    sources = body_entities(model, source)
    outputs = body_entities(model, result)
    bulk = dict(record.modified)
    assert len(record.modified) == len(bulk) == len(sources) == len(outputs) == 28
    assert set(bulk) == set(sources)
    assert not record.generated and not record.deleted
    for key, images in record.modified:
        [image] = images
        assert type(image) is type(key)
        assert not key.reversed and not image.reversed
        assert oriented_origins(record, image) == [("modified", key, key.reversed)]
    assert {images[0] for images in bulk.values()} == set(outputs)


@pytest.mark.parametrize("reversed_view", [False, True])
def test_box_copy_modified_lookup_matches_the_bulk_list(copied_box, reversed_view):
    model, source, _, record = copied_box
    bulk = dict(record.modified)
    entities = [
        handle for handle in body_entities(model, source) if handle.reversed == reversed_view
    ]
    assert [oriented(record.modified_from(handle)) for handle in entities] == [
        oriented(bulk[handle]) for handle in entities
    ]


@pytest.mark.parametrize("reversed_view", [False, True])
def test_box_copy_inverse_lookup_matches_the_bulk_record(copied_box, reversed_view):
    model, _, result, record = copied_box
    keys = {image: key for key, images in record.modified for image in images}
    entities = [
        handle for handle in body_entities(model, result) if handle.reversed == reversed_view
    ]
    assert [oriented_origins(record, handle) for handle in entities] == [
        [("modified", keys[handle], keys[handle].reversed)] for handle in entities
    ]


@pytest.fixture
def blind_hole_records():
    model = arris.Model()
    plate, plate_record = model.primitive_box((0, 0, 0), (40, 30, 10))
    tool, tool_record = model.primitive_cylinder((20, 15, 4), (0, 0, 1), 4, 12)
    result, record = model.cut(plate, tool)
    matches_oracle(model, result, "boolean/blind-hole")
    [wall_origin] = tool_record.generated_from(arris.Role("cylinder", "Wall"))
    [cap_origin] = plate_record.generated_from(arris.Role("box", "Face", "Z", "Max"))
    [wall_key] = [
        image for image in dict(record.generated)[wall_origin] if isinstance(image, arris.Face)
    ]
    [cap_key] = dict(record.modified)[cap_origin]
    [wall] = [face for face in model.faces(result) if face == wall_key]
    [cap] = [face for face in model.faces(result) if face == cap_key]
    assert wall.reversed and not wall_key.reversed
    assert not cap.reversed and not cap_key.reversed
    return record, wall, wall_origin, cap, cap_origin


def test_blind_hole_wall_lookup_recovers_its_generated_origin(blind_hole_records):
    record, wall, wall_origin, _, _ = blind_hole_records
    assert oriented_origins(record, wall) == [
        ("generated", wall_origin, wall_origin.reversed)
    ]


def test_blind_hole_cap_lookup_recovers_its_modified_origin(blind_hole_records):
    record, _, _, cap, cap_origin = blind_hole_records
    assert oriented_origins(record, cap) == [
        ("modified", cap_origin, cap_origin.reversed)
    ]


@pytest.fixture
def chamfered_edge_records():
    model = arris.Model()
    cube, box_record = model.primitive_box((0, 0, 0), (2, 2, 2))
    [edge] = box_record.generated_from(arris.Role("box", "Edge", "Z", "Max", "Max"))
    views = {
        use.reversed: use
        for face in model.faces(cube)
        for use in model.edges_of(face)
        if use == edge
    }
    assert set(views) == {False, True}
    result, record = model.chamfer(cube, [edge], 0.2)
    matches_oracle(model, result, "blend/box-edge-chamfer")
    generated = dict(record.generated)[edge]
    assert sum(isinstance(image, arris.Face) for image in generated) == 1
    assert set(generated) <= set(body_entities(model, result))
    [deleted] = [entry for entry in record.deleted if entry == edge]
    assert not deleted.reversed
    return record, views, generated


@pytest.mark.parametrize("reversed_view", [False, True])
def test_chamfer_generation_lookup_matches_the_bulk_list(chamfered_edge_records, reversed_view):
    record, views, generated = chamfered_edge_records
    assert oriented(record.generated_from(views[reversed_view])) == oriented(generated)


@pytest.mark.parametrize("reversed_view", [False, True])
def test_chamfer_deleted_lookup_finds_the_consumed_edge(chamfered_edge_records, reversed_view):
    record, views, _ = chamfered_edge_records
    assert record.is_deleted(views[reversed_view])


def test_lookups_check_handle_ownership_and_leave_unrecorded_entities_empty():
    model = arris.Model()
    body, record = model.primitive_box((0, 0, 0), (1, 1, 1))
    other, _ = model.primitive_box((2, 0, 0), (3, 1, 1))
    unrecorded = model.edges(other)[0]
    foreign_model = arris.Model()
    foreign_body, _ = foreign_model.primitive_box((0, 0, 0), (1, 1, 1))
    foreign = foreign_model.edges(foreign_body)[0]
    original = model.edges(body)[0]
    assert (foreign.index, foreign.generation) == (original.index, original.generation)
    assert record.generated_from(unrecorded) == []
    assert record.modified_from(unrecorded) == []
    assert record.origins(unrecorded) == []
    assert not record.is_deleted(unrecorded)
    for lookup in (record.generated_from, record.modified_from, record.origins, record.is_deleted):
        with pytest.raises(arris.ForeignHandleError):
            lookup(foreign)


def test_lookups_accept_role_keys():
    model = arris.Model()
    _, record = model.primitive_box((0, 0, 0), (1, 1, 1))
    top = arris.Role("box", "Face", "Z", "Max")
    [face] = record.generated_from(top)
    assert oriented([face]) == oriented(dict(record.generated)[top])
    assert record.origins(face) == [("generated", top)]
    assert record.modified_from(top) == []
    assert record.generated_from(arris.Role.consumer(7, 42)) == []


@pytest.mark.parametrize("mixed", [False, True], ids=["reversed-only", "mixed"])
def test_native_record_lookups_use_both_orientations(mixed):
    source = arris.Model()
    body, primitive = source.primitive_box((0, 0, 0), (1, 1, 1))
    text = json.loads(source.write_body_json(body, primitive))
    records = text["provenance"]
    # Keep the primitive role records so they identify the imported edges.
    edges = sorted(
        (outputs[0] for _, outputs in records["generated"] if "Edge" in outputs[0]["id"]),
        key=lambda edge: edge["id"]["Edge"]["index"],
    )
    origin, shared, last, deleted, first = edges[:5]
    reverse_origin = {**origin, "orientation": "Reversed"}
    reverse_shared = {**shared, "orientation": "Reversed"}
    reverse_last = {**last, "orientation": "Reversed"}
    # Shared appears in both lists and with both orientations. The forward
    # list also puts a higher id first to distinguish split order from id order.
    backward = [{"Entity": reverse_origin}, [shared, reverse_shared, reverse_last]]
    pairs = [[{"Entity": origin}, [first, shared]], backward] if mixed else [backward]
    records["generated"] = pairs + records["generated"]
    records["modified"] = pairs
    records["deleted"] = [{**deleted, "orientation": "Reversed"}]

    model = arris.Model()
    imported = model.read_body_json(json.dumps(text))
    assert not imported.foreign()
    record = imported.translated()
    imported_edges = sorted(model.edges(imported.body), key=lambda edge: edge.index)
    origin, shared, last, deleted, first = imported_edges[:5]
    views = {
        (edge, edge.reversed): edge
        for face in model.faces(imported.body)
        for edge in model.edges_of(face)
    }

    reversed_outputs = [(shared, False), (shared, True), (last, True)]
    forward_outputs = [(first, False), (shared, False)]
    expected_bulk = [(True, reversed_outputs)]
    expected = reversed_outputs
    if mixed:
        expected_bulk.insert(0, (False, forward_outputs))
        expected = forward_outputs + reversed_outputs[1:]
    for bulk, lookup in (
        (record.generated, record.generated_from),
        (record.modified, record.modified_from),
    ):
        assert [
            (key.reversed, oriented(outputs)) for key, outputs in bulk if key == origin
        ] == expected_bulk
        assert oriented(lookup(views[origin, False])) == expected
        assert oriented(lookup(views[origin, True])) == expected
    assert oriented(record.deleted) == [(deleted, True)]
    assert record.is_deleted(views[deleted, False])
    assert record.is_deleted(views[deleted, True])

    [role] = [
        key for key, outputs in record.generated if isinstance(key, arris.Role) and shared in outputs
    ]
    expected_origins = [
        (relation, origin, reversed_view)
        for reversed_view, _ in expected_bulk
        for relation in ("generated", "modified")
    ] + [("generated", role, None)]
    assert oriented_origins(record, views[shared, False]) == expected_origins
    assert oriented_origins(record, views[shared, True]) == expected_origins
