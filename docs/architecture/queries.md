# Queries

[Architecture](../ARCHITECTURE.md#operations)

## Mass properties

A **query** has a different shape: it takes `&Model`, makes no body and
records no provenance, because there is nothing for a later operation to
name. `ops::measure::mass_properties(&Model, Body, &Control) ->
Result<MassProperties, OpError>` is the first — volume, area, centroid
and the inertia tensor about the centroid at unit density, in the
physical convention, with `MassProperties::inertia_about(point)` for any
other point. Volume and moments use the same trimmed-face quadrature as
the checker's B2 row. Faces whose pcurves close within tolerance can leak
flux in proportion to their distance from the integration reference.
Each shell therefore integrates volume and first moments about its own
vertex-box centre and takes second moments about its local centroid when
it can locate one within the shell's reach.

A planar prism with two parallel caps uses axial fields through its
original caps when the sum of absolute projected side areas is negligible
at the cap area scale and its projected trim boundaries match to rounding.
The area check accounts for tall sides whose small tilt can carry substantial
flux. The trim check weights the shell-local rounding scale by the
components of each transverse projection. It also admits caps whose
original projected loops close and pair with opposite directions through
their shared side supports despite a tolerance gap at a sewn corner.
Other shells integrate the existing divergence fields over every face.
The body's effective shell and face orientations sign the integrals.
Compensated summation and parallel-axis transport carry signed first and
second moments to the combined centroid. A cavity subtracts material and
disjoint shells preserve their component measures. Area integrates the
surface area element over every face use, including the cavity boundary.
[ADR-0144](../adr/0144-measure-volume-and-moments-in-shell-local-frames.md#decision)

A body with no enclosed positive volume or a body kind other than `Solid`
returns `OpError::Degenerate`. Invalid input under the operation guard
returns `InvalidInput`. The caller's control meters the query and returns
`Interrupted` on cancellation or work exhaustion.

## Surface properties

`ops::measure::surface_properties(&Model, Body, &Control) ->
Result<SurfaceProperties, OpError>` is the same integral over the faces
alone: area, centroid and the inertia tensor about the centroid at unit
area density (`SurfaceProperties::inertia_about(point)` as above), for any
body, a sheet's faces included, with a face used by two shells counted once
per use. `face_surface_properties(&Model, Face, &Control)` is the one
face's, trimmed by its loops and independent of the use's orientation.
The body's area sums the face areas. Its centroid is their area-weighted
mean, and the face tensors sum once expressed about that centroid.
A body or face with no area is `InputReason::NotPositive`, naming it.

## Projection onto a plane

`ops::query::project_to_plane(&Model, &[Shape], &Frame) ->
Result<Vec<Projection>, OpError>` answers a consumer's sketch: each
vertex or edge named, in the order given, projected orthogonally onto the
plane in its frame's `(x, y)` — a vertex to a `Point2`, an edge to
`geom::project_to_plane` of its curve with the edge's range **carried
through the projected curve's own parameter** (data-model §Pcurves), so
`curve.point(range.lerp(s))` is the projected edge at
`edge.range().lerp(s)` and the piece covers the edge and no more. The
projection is the edge's own curve in its own direction; a `Reversed`
handle does not reverse it. It refuses, as `Degenerate` naming the
shape, a face, shell or body (`QueryReason::NotProjectable` — which edges a
view shows is the caller's to decide), a degenerate edge
(`QueryReason::DegenerateEdge`), and a curve seen edge-on
(`QueryReason::ProjectionCollapses`).

## Face frames

`ops::query::face_frame(&Model, Face) -> Result<Frame, OpError>` and
`ops::query::frame_at(&Model, Face, Point2) -> Result<Frame, OpError>`
answer the outward-oriented frame a facade needs at a face: `face_frame`
is a planar face's own surface frame, `Z` its outward normal — negated
together with `X` (`Y` kept, so the flip stays right-handed) when the
handle's use is `Reversed` — refused, naming the face, for a curved
surface (`QueryReason::NotPlanar`), since only a plane has one frame for its
whole domain. `frame_at` is any face's frame at a `(u, v)` its own domain
contains (`check::domain::FaceDomain`): `Z` is `Surface::normal` there
composed with the use as `face_frame`'s is. The origin is the surface
point, `X` follows the surface's `∂P/∂u` and `Y = Z × X`. On a reversed
plane this keeps `X` and flips `Y`, while `face_frame` keeps `Y` and flips
`X`. It refuses, naming the face, a `(u, v)` outside the
domain (`QueryReason::OutOfDomain`) and a singular one — a sphere's pole, a
cone's apex — where the surface has no normal (`QueryReason::Singular`).

## Ray hits

`ops::query::ray_fire(&Model, Body, &Ray, RayHits) -> Result<Vec<RayHit>,
OpError>` is the picking query (ADR-0053): where a half-line meets a body,
the first hit or every one. A `Ray` is an origin and a direction of any
length but zero; a `RayHit` is `shape` (the most specific entity the hit is
within the tolerance of: a vertex, else an edge, else the face, as
`Classification::On` names it, so a ray through an edge is one hit naming
the edge), `t` (the distance along the unit direction, never negative; an
origin on the boundary is a hit at `t = 0`), `uv`, `point`, the outward
`normal` composed with the face's use as `frame_at`'s is — of the
lowest-id face for an edge or a vertex — and `tangent` for a graze, which
is a hit and never a crossing. The faces are reached through
`arris_check::tree::FaceTree::entries`, nearest box first, and a line
meets every face kind, a NURBS one by `intersect_curve_surface`'s Bézier
arm; `First` stops at the first box that cannot beat the nearest hit.
Hits on a shared edge or vertex at one place merge into one. A ray lying
in a face is refused, naming it (`QueryReason::RayInFace`: the surface
reports the line `Coincident` and the line runs through the face's domain,
decided between its crossings of the face's edges), and a direction of no
length is `QueryReason::ZeroDirection`; a hit at a pole or an apex has no
normal and is `QueryReason::Singular`.

## Distance

`ops::query::distance(&Model, Operand, Operand, &Control) -> Result<Distance,
OpError>` is the minimum distance (ADR-0054). An `Operand` is a point or a
`Shape` (a vertex, an edge, a face or a solid body; a shell or a non-solid
body is `QueryReason::NotMeasurable`). The operands are point sets: a
point inside a solid, or an operand with a vertex inside one, is at
distance 0 with `contained` set. `Distance`
carries `distance`, a `Foot` on each operand (`point`, the most specific
entity it lies on, as a ray hit names it, and its `FootParam`: an edge's `t`
or a face's `(u, v)`), `unique` and `contained`. A point or vertex against an
entity is the critical feet of the point on the carrier (`Curve::feet`,
`Surface::feet`) that lie inside the entity's trim, and the same question
of the entity's boundary, face to edges and edge to end vertices; a
continuum adds a candidate only through its representative. A body is
walked through `FaceTree::nearest`, nearest box first, stopping at the first
box farther than the best distance. A body against an edge, a face or
another body is the same walk over pairs: each part of the second operand
(its faces, or the one entity) against the faces of the first within the
best distance plus the linear tolerance, each pair by the recursion below. A
pair no formula covers is held back and refuses (`Unsupported`, naming both
faces) only if its box distance is still within that bound when the walk
ends. A vertex of one operand that `classify_point` finds inside the other
solid gives `contained`; where no vertex does (a ball wholly inside), the
closest point of an operand at a positive distance is classified instead.
Two entities (an edge or a face each)
are the same recursion on boundaries: the stationary pairs of their
carriers (`extrema_curve_curve`, `extrema_curve_surface`,
`extrema_surface_surface`) that lie inside both trims, an edge's ends
against the other entity and the boundary of each against the other; two
faces add a contact test, one point of each section that lies inside both
trims (a loop or a touching point). Candidate evaluation lazily shares
successful trim domains by generational face ID for the lifetime of a
single distance call. Every entry uses the same model and parametric
tolerance. Bounding boxes for the walk and classification have their own
domain construction. Of several closest pairs within the
linear tolerance the lowest by (vertex, edge, face), entity id, parameter is
returned, and `unique` says whether it was alone. The control is polled once
per entity.

## Interference

`ops::query::interference(&Model, Body, Body, &Control) ->
Result<Interference, OpError>` says how two solids meet (ADR-0055): `Apart`
with `distance`'s answer (farther than the linear tolerance), `Touching`
with the contact's dimension (`Contact::Point`, `Curve` or `Face`) and a
point of it, or `Overlapping` with the shared volume and whether either
solid lies wholly inside the other. It asks `distance` first, so the verdict
agrees with it on every pose; at distance zero it builds the pave model and
the `Common` selection on a scratch clone of the model (a list of chunk
pointers, so the clone costs nothing against the common), measures the
result and drops the clone: the model is never written. An empty common is a
point or curve contact, a zero-thickness one a face contact; containment is
read from the selection's piece classification. For an empty common,
a bounded tangent ruling on a straight cylinder trim inside a planar
face also counts as a curve ([ADR-0147](../adr/0147-count-a-tangent-ruling-on-a-cylinder-trim.md)).
The refusals are
`distance`'s and `common`'s. `interference_many(&Model, &[Body], &Control) ->
Result<Vec<Clash>, OpError>` tests the body boxes pair by pair and returns a
`Clash` (`operands`, `verdict`) for every pair that is not apart, in
ascending pair order, the control polled per pair.

## Point classification

`ops::query::classify_points(&Model, Body, &[Point3], &Control) ->
Result<Vec<Option<Classification>>, OpError>` classifies a batch of points
against a solid with one `Classifier`, in order on one thread, so the answers
do not depend on the thread count. Each is what `classify_point` gives; `None`
is a point no ray decided, never a failure of the batch. A non-finite point
fails the call before any is classified, a body that is not a solid is refused
as `NotSolid`, and the meter ticks once per point. The classifier's `on` pass
tries only the faces whose boxes hold the point (`FaceTree::near`, in `FaceId`
order, so the first match is the same as `classify_linear`'s); a face's box
holds its edges and surface and its vertices, each grown by its tolerance.
The binding returns one byte per point (`0` outside, `1` inside, `2` on,
`3` undecided), and the corpus's probe stage runs through the same batch.

## Certified tight bounds

`ops::query::tight_bounds(&Model, EntityId, &Control) ->
Result<Option<Aabb>, OpError>` gives the tight box of a vertex, edge, face,
shell or body (ADR-0093). It joins the boxes of the closure's vertices
and edge ranges with each face's lifted trims and interior extrema. A
NURBS face whose control hull fits in the closure's boundary box requires
no subdivision when its pcurves stay inside its domain. Elsewhere the query
uses certified pcurve chords to decide when trim winding can classify a
stationary point or a patch. The meter counts closure entities, preparation
of knot pieces, period copies, and edge, trim and face splits. An entity
with an unbounded edge range or loop has no box (`None`); an edge or face
whose box the query cannot certify within the linear tolerance is
`QueryReason::BoundsUncertified`, naming it.

Python's `Model.bounds` uses this certificate with a separate per-face
budget for a closed biquadratic skin with four spans around the seam,
one open span along the loft and bounded isoparametric line trims.
It joins the certified box with the padded boundary boxes and adds the
face tolerance. If certification fails and the lifted chart leaves the
closed knot range, it bounds the whole support and padded boundary,
then applies the face tolerance (ADR-0130).

## Exact world-space trim images

`ops::query::world_trim_images(&Model, Body, &Control) -> Result<TrimEvidence,
OpError>` reports exact oriented regions for vertical cylinders with disc
caps and for single-shell rectangular plates with vertical through bores.
The supported signed cardinal encodings are defined in
[ADR-0152](../adr/0152-decode-cardinal-cylinder-trims.md) and
[ADR-0153](../adr/0153-certify-cardinal-plate-trims.md).
It visits every shell and face occurrence. Each boundary use carries its effective edge
direction, directed world interval and opposite occurrence, including both
uses of a seam. Arc sweeps are signed half turns about world +Z.

The result is complete or names the first entity and typed reason that
prevents certification. An unresolved handle or a caller interruption
returns an error. The query recomputes evidence from the stored coefficients
on each call. Callers establish body validity and coverage separately.

Python exposes the query as `Model.world_trim_images(body, *, cancel=None,
budget=None)`. The immutable `TrimEvidence` has `complete` and an ordered
tuple of `regions`. Uncertified evidence has an empty region tuple and
provides a model-bound `entity` and a typed string `reason`. The usual
handle and interruption exceptions apply. Region, loop and use records
preserve occurrence order, effective directions and opposite positions.
`TrimDisc` and `TrimWall` describe circular caps and cylindrical walls,
including inward bore walls. Horizontal rectangular faces use `TrimPlanar`.
Vertical rectangular faces use `TrimVerticalPlanar` with a support origin
and signed cardinal normal in world XY. `TrimLine` and `TrimArc` describe
directed intervals. Coordinates and radii cross
the binding as lossless binary64 floats, and sweeps are integers.
