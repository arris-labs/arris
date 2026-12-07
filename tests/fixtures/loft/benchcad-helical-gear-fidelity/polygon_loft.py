"""Correspondence for the diagnostic replay of parallel polygon lofts."""

from __future__ import annotations

from collections.abc import Iterator, Sequence
from dataclasses import dataclass
from itertools import pairwise
from math import dist, fsum, hypot, isfinite, ulp
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from arris import Model
    from arris.build import Workplane

Point2 = tuple[float, float]
Point3 = tuple[float, float, float]
Section = tuple["Workplane", Sequence[Point2]]


@dataclass(frozen=True)
class WireOrder:
    start: int
    winding: int

    def indices(self, count: int) -> Iterator[int]:
        return ((self.start + i * self.winding) % count for i in range(count))


class LoftCorrespondenceError(ValueError):
    """The section data does not determine a correspondence in the replay domain."""

    def __init__(
        self,
        reason: str,
        section: int,
        candidates: tuple[WireOrder, ...] = (),
        score_gap: float | None = None,
    ):
        self.reason = reason
        self.section = section
        self.candidates = candidates
        self.score_gap = score_gap
        suffix = f" ({candidates})" if candidates else ""
        super().__init__(f"loft section {section}: {reason}{suffix}")


@dataclass(frozen=True)
class Alignment:
    orders: tuple[WireOrder, ...]
    score_gaps: tuple[float, ...]
    parameters: tuple[float, ...] | None


def _dot(a: Point3, b: Point3) -> float:
    return fsum(x * y for x, y in zip(a, b, strict=True))


def _points_in_first_frame(
    sections: Sequence[Section], model: Model
) -> list[list[Point3]]:
    if len(sections) not in (2, 3):
        raise LoftCorrespondenceError("expected_two_or_three_sections", len(sections))
    first, first_vertices = sections[0]
    count = len(first_vertices)
    rings = []
    stations = []
    for index, (plane, vertices) in enumerate(sections):
        if count < 3 or len(vertices) != count:
            raise LoftCorrespondenceError("expected_equal_polygon_edge_counts", index)
        coordinates = (*plane.origin, *(x for point in vertices for x in point))
        if not all(isfinite(x) for x in (*coordinates, *plane.x, *plane.y, *plane.z)):
            raise LoftCorrespondenceError("nonfinite_section", index)
        if any(ulp(x) > model.tolerance for x in coordinates):
            raise LoftCorrespondenceError("unresolved_section_coordinates", index)
        if dist(first.z, plane.z) > model.angular_tolerance:
            raise LoftCorrespondenceError("expected_parallel_directed_planes", index)

        previous = vertices[-1]
        directions = []
        for u, v in vertices:
            dx, dy = u - previous[0], v - previous[1]
            length = hypot(dx, dy)
            if not isfinite(length) or length <= model.tolerance:
                raise LoftCorrespondenceError("unresolved_polygon_edge", index)
            directions.append((dx / length, dy / length))
            previous = (u, v)
        for (ux, uy), (vx, vy) in zip(
            directions, directions[1:] + directions[:1], strict=True
        ):
            if abs(ux * vy - uy * vx) <= model.angular_tolerance:
                raise LoftCorrespondenceError("unresolved_polygon_corner", index)

        origin = tuple(a - b for a, b in zip(plane.origin, first.origin, strict=True))
        stations.append(_dot(origin, first.z))
        offset = tuple(_dot(origin, axis) for axis in (first.x, first.y, first.z))
        x_axis = tuple(_dot(plane.x, axis) for axis in (first.x, first.y, first.z))
        y_axis = tuple(_dot(plane.y, axis) for axis in (first.x, first.y, first.z))
        ring = [
            tuple(
                d + u * x + v * y
                for d, x, y in zip(offset, x_axis, y_axis, strict=True)
            )
            for u, v in vertices
        ]
        if not all(isfinite(x) for p in ring for x in p):
            raise LoftCorrespondenceError("nonfinite_section", index)
        if any(ulp(x) > model.tolerance for p in ring for x in p):
            raise LoftCorrespondenceError("unresolved_section_coordinates", index)
        if any(abs(w - stations[-1]) > model.tolerance for _, _, w in ring):
            raise LoftCorrespondenceError("expected_parallel_directed_planes", index)
        rings.append(ring)

    gaps = [b - a for a, b in pairwise(stations)]
    for index, gap in enumerate(gaps, start=1):
        if abs(gap) <= model.tolerance or (gap > 0) != (gaps[0] > 0):
            raise LoftCorrespondenceError("expected_separated_ordered_planes", index)
    return rings


def _center_laterally(ring: list[Point3]) -> list[Point3]:
    edges = list(zip(ring, ring[1:] + ring[:1], strict=True))
    lengths = [dist(a, b) for a, b in edges]
    perimeter = fsum(lengths)
    x, y = (
        fsum(
            (length / perimeter) * (a[axis] / 2 + b[axis] / 2)
            for (a, b), length in zip(edges, lengths, strict=True)
        )
        for axis in (0, 1)
    )
    return [(u - x, v - y, w) for u, v, w in ring]


def align_sections(sections: Sequence[Section], model: Model) -> Alignment:
    """Choose each section's order against the preceding aligned section.

    A score gap at most the model's linear tolerance is ambiguous. The
    three-section chord includes both endpoints of the concatenated wire.
    ``Sketch.loft`` validates and builds the resulting placed polygons.
    """
    rings = _points_in_first_frame(sections, model)
    count = len(rings[0])
    orders = [WireOrder(0, 1)]
    gaps = []
    chords = []
    for index, current in enumerate(rings[1:], start=1):
        previous = rings[index - 1]
        left, right = _center_laterally(previous), _center_laterally(current)
        distances = [[dist(a, b) for b in right] for a in left]
        scored = []
        for start in range(count):
            for winding in (1, -1):
                order = WireOrder(start, winding)
                score = fsum(
                    distances[i][j] / count for i, j in enumerate(order.indices(count))
                )
                scored.append((score, order))
        scored.sort(key=lambda candidate: candidate[0])
        best, order = scored[0]
        gap = scored[1][0] - best
        if not isfinite(best):
            raise LoftCorrespondenceError("nonfinite_pairing_score", index)
        if gap <= model.tolerance:
            tied = [
                candidate
                for score, candidate in scored
                if score - best <= model.tolerance
            ]
            tied.sort(key=lambda candidate: (candidate.start, -candidate.winding))
            raise LoftCorrespondenceError(
                "ambiguous_vertex_pairing",
                index,
                tuple(tied),
                gap,
            )
        orders.append(order)
        gaps.append(gap)
        rings[index] = [current[j] for j in order.indices(count)]
        if len(rings) == 3:
            lengths = [dist(a, b) for a, b in zip(previous, rings[index], strict=True)]
            chords.append(hypot(*lengths, lengths[0]))

    parameters = None
    if chords:
        total = fsum(chords)
        if not isfinite(total):
            raise LoftCorrespondenceError("nonfinite_section_chord", 1)
        parameters = (0.0, chords[0] / total, 1.0)
    return Alignment(tuple(orders), tuple(gaps), parameters)


def loft_polygons(sections: Sequence[Section], model: Model):
    """Pass the chosen order and stations to the regular Python loft API."""
    from arris.build import Sketch

    alignment = align_sections(sections, model)
    placed = [
        plane.polygon([vertices[index] for index in order.indices(len(vertices))])
        for (plane, vertices), order in zip(sections, alignment.orders, strict=True)
    ]
    solid = Sketch.loft(
        placed, kind="smooth", section_parameters=alignment.parameters, model=model
    )
    return solid, alignment
