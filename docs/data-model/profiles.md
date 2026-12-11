# Profiles and paths

[Data model](../DATA-MODEL.md#profiles)

## Profile loops and segments

A consumer's sketch is a value, not a shape: `geom::profile` holds it and
the sweeps of `arris-ops` read it (`docs/ARCHITECTURE.md` §Operations).

```rust
pub struct Profile { plane: Frame, outer: ProfileLoop, holes: Vec<ProfileLoop> }

pub enum ProfileLoop {
    Circle  { center: Point2, radius: f64 },
    Ellipse { center: Point2, major: Vec2, minor_radius: f64 },
    Path    { start: Point2, segments: Vec<ProfileSegment> },
}

pub enum ProfileSegment {
    LineTo(Point2),
    ArcTo     { to: Point2, via: Point2 },
    EllipseTo { to: Point2, center: Point2, major: Vec2, minor_radius: f64, ccw: bool },
}
```

The loops are drawn in the plane's own (u, v) — `origin + u·X + v·Y` — and
carry no orientation: the grammar is one-to-one with a recipe's `profile`
step (`tests/fixtures/README.md`), the consumer's sketch as it is drawn.
An arc is three points: `via` decides its centre, its radius and which way
round it goes. An elliptic arc (ADR-0014) is given its ellipse — `major`
runs from the centre to a major vertex, so its length is the major radius
and its direction the axis, and `minor_radius` the other — and its turn,
`ccw` counter-clockwise about the plane's normal, since with the centre
and axes given only the direction is left to state; a full ellipse is
the loop variant, never a segment.

## Validation, orientation and revolve contact

`Profile::edges(tol)` is the validation and the orientation in one, and
returns one `Vec<ProfileEdge>` per loop — index `0` the outer, the holes
from `1` — in walking order:

| Check | Error |
|---|---|
| a path loop has at least two segments | `TooFewSegments` |
| a path loop's last segment ends where the loop started, within `tol.linear` | `NotClosed { loop_index, gap }` |
| a segment is longer than `tol.linear` — its length for a line, the distance between its ends for an arc, so an arc back to its own start is refused rather than taken for a full circle | `ShortSegment { loop_index, segment }` |
| an arc's `via` is off its chord by more than `tol.linear` | `DegenerateArc` |
| an ellipse's `major` and `minor_radius` are finite and each above `tol.linear` | `DegenerateEllipse { loop_index, segment }` |
| an elliptic segment's start and `to` each lie within `tol.linear` of its ellipse | `OffEllipse { loop_index, segment, distance }` |
| a loop's mean width — twice its area over its perimeter: the width of a long thin rectangle, the radius of a disc — is above `tol.linear` | `ZeroArea { loop_index }` |
| a loop has no retained self-intersection candidate | `SelfIntersecting { loop_index, segments }` |
| no two loops meet | `Crossing { loops }` |
| every hole is inside the outer loop | `HoleOutside { hole }` |
| no hole is inside another | `NestedHoles { holes }` |

After checking the tolerance, the validator runs each loop's structural
checks, then each loop's area and self-intersection, then the checks
between loops. The profile errors name the loop or loops and, where
applicable, the segments by the indices the consumer wrote.
Each loop's polygon at `region2`'s
*minimum* segment counts supplies the initial area and self-intersection
checks, the inter-loop crossing check, and by default the orientation and
containment decisions. Its arcs are their chords.
Within one loop, a candidate between a line and a circular arc clears
when both line ends are inside the supporting disc by more than the
linear tolerance and the rounding allowance (ADR-0097). Consecutive
segments can also pass when the line is certified inside the disc beyond
their shared vertex's tolerance neighbourhood (ADR-0098). The first
remaining candidate reports `SelfIntersecting`. When a loop has a cleared
candidate, the curves' signed area determines orientation and must confirm
the mean width. For containment involving that loop, the polygons can
be refined until their deviations and the linear tolerance fit between
the boundaries. If the refinement cannot certify separation, validation
reports the first cleared candidate of the loop whose winding is queried,
or of the other loop if the first had none (ADR-0099). `GeomError` reaches
the caller as `ProfileError::Geometry` for an inconsistent tolerance or a
failure to place a curve on the profile's plane.

The outer loop comes back counter-clockwise about the plane's normal and
every hole clockwise, reversed from the consumer's order where needed. A
`ProfileEdge` is one segment's 3D `Curve` — a `Line`, a `Circle` whose
`Z` is `±` the plane's normal so the parameter runs from the segment's
start through its `via`, or an `Ellipse` whose `Z` is `±` the normal so
the parameter runs in the segment's turn and whose `X` is the major
axis — its `range`, its exact in-plane `Curve2` (by
`pcurve_on`, so same-parameter and checked), its two endpoints in (u, v),
the `(loop_index, segment)` indices *as the consumer wrote them*, and
`reversed`, which says whether orienting the loop turned it round. A
circle loop is one closed edge over `[0, 2π]` whose one vertex sits at
`center + radius · plane.x`, where the oracle's `gp_Circ` on the plane's
`Ax2` puts it; an ellipse loop's sits at `center + a·X`, the end of the
major axis, where `gp_Elips` puts it. An ellipse is normalised before it
becomes an edge: a `minor_radius` longer than `major` names the same
point set, and the edge's axes are swapped with the frame turned a
quarter turn so `a ≥ b`; radii that agree within `tol.linear` give a
`Circle` edge of their mean radius through the same ends, which deviates
from the ellipse by at most half their difference, so a near-circular
section is always a cylinder with every arm a cylinder has. An elliptic
arc's ends are the ellipse's nearest points to the consumer's, within
`tol.linear`, and a reversed walk turns its `ccw`.

`revolve` refuses a circular path arc tangent to the axis in its interior
with `SweepReason::ArcTouchesAxis { loop_index, segment }`, using the
sketch indices carried by the edge.

## Loft sections and parameters

A **loft section** is a placed `Profile` a loft passes through
(ADR-0065). `match_sections(&[Profile], closed, tol)` returns a
`MatchedSection` per profile: its loops as `MatchedLoop { nurbs, sources }`,
each loop one closed rational quadratic `LoopNurbs` with a double knot at
every vertex, on the knot vector shared by that loop in every section.
`sources` gives, per matched segment, the consumer's segment it came from,
so a split segment's pieces stay traceable.

A ruled loft keeps a ring at every section and builds a span between
consecutive rings. A smooth loft of three or more sections interpolates
each matched segment through the sections in one span. It keeps both
end rings when open and the first ring when closed.

A **loft section parameter** is the dimensionless `v` coordinate of a
loft section, common to every matched segment of every loop in the
smooth loft. An explicit list for an open smooth loft contains one
finite value per section, strictly increasing from exactly 0 to
exactly 1. The constructed surfaces carry that parameterization. The
topology and native format have no loft-specific parameter field
(ADR-0129).

## Profile measurements and sweep paths

`Profile::area_and_centroid(tol)` is the region's area and (u, v) centroid
by `integrate::region_integral` over those oriented edges, so the holes
subtract themselves.

`Path { start: Point3, segments: Vec<PathSegment> }` is the other half of
a sweep (ADR-0063): a G1 chain of `LineTo`, `ArcTo { via, to }`,
`Helix { axis, pitch, angle }` (from the current point; its radius is that
point's distance from the axis, the sign of `angle` its sense) and
`Nurbs`. `Path::frames(law, tol, meter)` validates it — `Gap` and
`Degenerate` per segment, `Corner { segment, at, angle }` at any joint or
inner C0 knot whose tangents differ by more than the angular tolerance,
and a path that ends within the linear tolerance of its start is closed
and G1 at the closing joint too — and returns a `FrameField`: a
right-handed `(tangent, normal, binormal)` at every arc length, on every
kind of segment. `FrameLaw::RotationMinimizing` (the default) is closed
form on a line, an arc and a helix and double reflection with step
doubling on a NURBS segment, its error under the angular tolerance;
`FrameLaw::FixedBinormal(d)` is `d` projected off the tangent, pointwise,
and refused as `BinormalAlongTangent` where it runs along it.
`FrameField::motion_at(s)` is the rigid motion from the first frame to the
frame at `s`, the profile's motion; `holonomy()` is a closed path's
return rotation about the tangent.
