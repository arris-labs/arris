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
        (relation, origin, origin.reversed)
        for relation, origin in record.origins(output)
    ]


reversed_lookup_fails = pytest.mark.xfail(
    strict=True, raises=AssertionError, reason="lookup uses the handle's orientation"
)
lookup_views = [False, pytest.param(True, marks=reversed_lookup_fails)]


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


@pytest.mark.parametrize("reversed_view", lookup_views)
def test_box_copy_modified_lookup_matches_the_bulk_list(copied_box, reversed_view):
    model, source, _, record = copied_box
    bulk = dict(record.modified)
    entities = [
        handle for handle in body_entities(model, source) if handle.reversed == reversed_view
    ]
    assert [oriented(record.modified_from(handle)) for handle in entities] == [
        oriented(bulk[handle]) for handle in entities
    ]


@pytest.mark.parametrize("reversed_view", lookup_views)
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


@reversed_lookup_fails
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


@pytest.mark.parametrize("reversed_view", lookup_views)
def test_chamfer_generation_lookup_matches_the_bulk_list(chamfered_edge_records, reversed_view):
    record, views, generated = chamfered_edge_records
    assert oriented(record.generated_from(views[reversed_view])) == oriented(generated)


@pytest.mark.parametrize("reversed_view", lookup_views)
def test_chamfer_deleted_lookup_finds_the_consumed_edge(chamfered_edge_records, reversed_view):
    record, views, _ = chamfered_edge_records
    assert record.is_deleted(views[reversed_view])
