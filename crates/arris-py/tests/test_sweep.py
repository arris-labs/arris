import json
import math

import arris
import pytest
from arris.build import Sketch, Workplane

from conftest import CORPUS, matches_oracle


def disc(radius=1.0):
    return arris.Profile(arris.Loop.circle((0, 0), radius))


def test_a_straight_pipe_is_a_cylinder():
    model = arris.Model()
    spine = arris.Path((0, 0, 0), [arris.PathSegment.line((0, 0, 10))])
    body, record = model.sweep(disc(), spine)
    assert model.mass_properties(body).volume == pytest.approx(10 * math.pi, abs=1e-9)
    assert record.generated_from(arris.Role("sweep", "Side", 0, 0, 0))
    assert record.generated_from(arris.Role("sweep", "StartCap", 0))
    assert record.generated_from(arris.Role("sweep", "EndCap", 0))


def test_a_bent_pipe_is_pappus_volume():
    # A quarter turn of radius 5 in the xz plane, the circle in the xy plane
    # at the start: the pipe of Pappus, area * path length of the centroid.
    r = 5.0
    c = math.sqrt(0.5)
    spine = arris.Path(
        (r, 0, 0),
        [arris.PathSegment.arc(to=(0, 0, r), via=(r * c, 0, r * c))],
    )
    profile = arris.Profile(
        arris.Loop.circle((0, 0), 1), origin=(r, 0, 0), normal=(0, 0, 1), x_axis=(1, 0, 0)
    )
    model = arris.Model()
    body, record = model.sweep(profile, spine, arris.FrameLaw.rotation_minimizing())
    assert model.mass_properties(body).volume == pytest.approx(
        math.pi * (math.pi / 2 * r), rel=1e-6
    )
    assert record.generated_from(arris.Role("sweep", "Side", 0, 0, 0))


def test_a_spring_under_a_fixed_binormal():
    # A wire of radius 0.2 wound twice about z at radius 2, pitch 3.
    profile = arris.Profile(
        arris.Loop.circle((0, 0), 0.2),
        origin=(2, 0, 0),
        normal=(0, 1, 0),
        x_axis=(1, 0, 0),
    )
    coil = arris.Path(
        (2, 0, 0),
        [arris.PathSegment.helix((0, 0, 0), (0, 0, 1), pitch=3.0, angle=4 * math.pi)],
    )
    model = arris.Model()
    body, _ = model.sweep(profile, coil, arris.FrameLaw.fixed_binormal((0, 0, 1)))
    # The profile lies in the axial plane, so its centroid's travel across
    # that plane is the turns' arc at radius 2 (Pappus), not the helix.
    assert model.mass_properties(body).volume == pytest.approx(
        math.pi * 0.2**2 * (2 * 2 * math.pi * 2), rel=1e-6
    )


def test_a_gap_is_a_path_error_naming_the_segment():
    spine = arris.Path(
        (0, 0, 0),
        [
            arris.PathSegment.line((0, 0, 5)),
            arris.PathSegment.nurbs(1, [0, 0, 1, 1], [(1, 0, 5), (1, 0, 9)]),
        ],
    )
    with pytest.raises(arris.OpPathError) as raised:
        arris.Model().sweep(disc(), spine)
    assert "segment 1" in raised.value.detail


def test_a_corner_is_refused():
    spine = arris.Path(
        (0, 0, 0),
        [arris.PathSegment.line((0, 0, 5)), arris.PathSegment.line((5, 0, 5))],
    )
    with pytest.raises(arris.OpPathError):
        arris.Model().sweep(disc(), spine)


def test_a_nurbs_span_is_a_fitted_pipe():
    spine = arris.Path(
        (0, 0, 0),
        [
            arris.PathSegment.nurbs(
                2, [0, 0, 0, 1, 1, 1], [(0, 0, 0), (0, 0, 5), (3, 0, 8)]
            )
        ],
    )
    model = arris.Model()
    body, _ = model.sweep(disc(0.5), spine)
    assert model.body_kind(body) == "solid"
    assert model.mass_properties(body).volume > 0


def test_a_binormal_along_the_tangent_is_refused():
    spine = arris.Path((0, 0, 0), [arris.PathSegment.line((0, 0, 10))])
    with pytest.raises(arris.OpPathError):
        arris.Model().sweep(disc(), spine, arris.FrameLaw.fixed_binormal((0, 0, 1)))


def test_a_malformed_curve_or_direction_is_refused_at_construction():
    with pytest.raises(ValueError):
        arris.PathSegment.nurbs(3, [0, 1], [(0, 0, 0)])
    with pytest.raises(arris.OpDegenerateError):
        arris.FrameLaw.fixed_binormal((0, 0, 0))
    with pytest.raises(arris.OpDegenerateError):
        arris.PathSegment.helix((0, 0, 0), (0, 0, 0), 1.0, 1.0)


def test_values_compare_and_read_back():
    a = arris.PathSegment.line((1, 2, 3))
    assert a == arris.PathSegment.line((1, 2, 3))
    assert a != arris.PathSegment.line((1, 2, 4))
    spine = arris.Path((0, 0, 0), [a])
    assert spine.start == (0.0, 0.0, 0.0)
    assert spine.segments == [a]
    assert arris.FrameLaw.rotation_minimizing() == arris.FrameLaw.rotation_minimizing()


def test_a_budget_stops_the_sweep():
    spine = arris.Path((0, 0, 0), [arris.PathSegment.line((0, 0, 10))])
    model = arris.Model()
    with pytest.raises(arris.Interrupted):
        model.sweep(disc(), spine, budget=0)


def square(z, half):
    corners = [(half, half), (-half, half), (-half, -half), (half, -half)]
    return arris.Profile(arris.Loop.polygon(corners), origin=(0, 0, z), normal=(0, 0, 1))


def test_a_ruled_loft_is_the_frustum():
    model = arris.Model()
    body, _ = model.loft([square(0, 2), square(3, 1)])
    assert model.mass_properties(body).volume == pytest.approx(28, abs=1e-9)


def test_a_smooth_loft_through_three_sections_builds_a_body():
    model = arris.Model()
    body, _ = model.loft([square(0, 2), square(3, 1), square(6, 2)], kind="smooth")
    assert model.mass_properties(body).volume > 0


def test_a_loft_refusal_is_named():
    model = arris.Model()
    with pytest.raises(arris.OpLoftError):
        model.loft([square(0, 2)])
    with pytest.raises(arris.OpLoftError):
        model.loft([square(0, 2), square(3, 1)], closed=True)
    with pytest.raises(ValueError):
        model.loft([square(0, 2), square(3, 1)], kind="cubic")


@pytest.mark.parametrize("entry_point", ["model", "sketch"])
@pytest.mark.parametrize(
    ("fixture", "chord_volume"),
    [
        ("loft/gym-three-rectangles", 56.6497601440),
        ("loft/gym-three-tooth-outlines", 137.1106266943),
    ],
)
def test_explicit_loft_parameters_reproduce_the_gym_reduction(entry_point, fixture, chord_volume):
    # These recipes retain the XY coordinates and drawing order of the pinned Gym programs.
    recipe = json.loads((CORPUS / fixture / "fixture.json").read_text())
    *profiles, loft = recipe["steps"]
    sections = []
    for profile in profiles:
        outer = profile["outer"]
        points = [outer["start"], *(segment["line_to"] for segment in outer["segments"][:-1])]
        sections.append(Workplane.XY(profile["plane"]["origin"][2]).polygon(points))

    def make(model, **kwargs):
        if entry_point == "sketch":
            return Sketch.loft(sections, kind="smooth", model=model, **kwargs).body
        body, _ = model.loft([s.profile() for s in sections], kind="smooth", **kwargs)
        return body

    model = arris.Model()
    body = make(model, section_parameters=tuple(loft["section_parameters"]))
    matches_oracle(model, body, fixture)
    restored = arris.Model()
    imported = restored.read_body(model.write_body(body))
    matches_oracle(restored, imported.body, fixture)

    implicit, explicit_none = arris.Model(), arris.Model()
    chord = make(implicit)
    make(explicit_none, section_parameters=None)
    assert implicit.to_native() == explicit_none.to_native()
    assert implicit.mass_properties(chord).volume == pytest.approx(chord_volume, rel=1e-9, abs=0)


@pytest.mark.parametrize("entry_point", ["model", "sketch"])
def test_explicit_loft_parameters_report_mode_and_parameter_errors(entry_point):
    model = arris.Model()
    sections = [Workplane.XY(z).rect(4, 4) for z in (0, 2, 6)]

    def make(kind, closed, parameters):
        if entry_point == "sketch":
            return Sketch.loft(sections, kind, closed, model=model, section_parameters=parameters)
        return model.loft([s.profile() for s in sections], kind, closed, section_parameters=parameters)

    for kind, closed in [("ruled", False), ("smooth", True)]:
        with pytest.raises(ValueError, match="section_parameters requires an open smooth loft"):
            make(kind, closed, [0, 0.4, 1])

    with pytest.raises(arris.OpLoftError) as raised:
        make("smooth", False, [0, 0, 1])
    assert raised.value.detail == "section parameters 0 and 1 are not strictly increasing: 0, 0"


def test_an_interrupted_explicit_loft_rolls_back():
    model = arris.Model()
    model.loft([square(0, 2), square(3, 1)])
    before = model.to_native()
    sections = [square(0, 2), square(2, 1), square(6, 2)]
    token = arris.Cancel()
    token.set()
    with pytest.raises(arris.Interrupted) as stopped:
        model.loft(sections, kind="smooth", section_parameters=[0, 0.4, 1], cancel=token)
    assert stopped.value.by == "poll"
    assert model.to_native() == before

    with pytest.raises(arris.Interrupted) as stopped:
        model.loft(sections, kind="smooth", section_parameters=[0, 0.4, 1], budget=15)
    assert (stopped.value.by, stopped.value.steps) == ("budget", 15)
    assert model.to_native() == before
