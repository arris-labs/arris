# Changelog

What changed for a consumer of the `arris` crates, newest first. Pre-1.0,
a minor version breaks the API and a patch does not; every break is listed
under **Breaking** with its one-line fix. A change lands under
`Unreleased` in the commit that makes it, and a release turns that section
into its version (ADR-0027).

## Unreleased

## 0.15.0 — 2026-12-22

- Rust and Python callers can query exact world-space trim images for
  supported rectangular plates with vertical through bores. Evidence
  includes the exterior faces, cap holes and inward walls, with exact
  rim centers and directed intervals for split rims.

- Python callers can use `Model.world_trim_images` to compare supported
  vertical cylinder walls and caps using exact coordinates and directed
  boundary intervals that retain both uses of each seam.

- Rust callers can query exact world-space trim images for supported
  vertical cylinders, including split walls, disc caps and both uses of
  a seam. Bodies outside the supported encoding return an uncertified
  result naming the entity and reason.

- Common and interference report `Unsupported` with the original NURBS
  face and trim when a witnessed crossing of the outgoing trim blocks
  the clockwise arrangement walk.

- Distance and solid interference queries reuse face trims during candidate
  evaluation, reducing separation time for solids with complex boundaries.

- Curve–curve intersections return the first curve’s point at its reported
  parameter in either operand order.

- Tessellation can mesh planar faces whose coarse circular chords cross
  even though the trims are disjoint. Extra samples stay on the shared
  edges, including when faces are meshed separately.

- Booleans and interference now return `Unsupported` naming the face
  and edge when a section crosses a split NURBS trim in a closed
  two-curve loop. Previously common could produce a self-intersecting
  face and interference could report its overlap volume.

- A fillet whose straight contact crosses an elliptical bore rim twice
  between samples can now return `BlendTooLarge` naming both edges.
  Previously the result could intersect itself and fail native import.
- Interference reports curve contact when a split cylindrical wall
  touches the interior of a planar face along a straight trim and the
  common is empty. When the planar face sample lands on the shared
  tangent edge of two outward cylinder faces, common can now report
  an empty result where it previously refused the operation.
- Full validation accepts a walked split rim fillet when the spline
  supports' overlapping extensions fall outside the trims and the
  retained section follows the shared arc. The result also passes after
  native read-back.
- Full validation accepts a rounded-box split fillet when the cylinder
  and spline stripes meet within their shared arc's tolerance, including
  after native read-back.
- Mass properties of a compound preserve its components' volume and
  volume-weighted centroid, including after native read-back. Planar
  prisms with axial trim gaps measure volume and moments from their caps.
- Interference checks release coefficient storage as Bernstein cells
  are visited. A fitted section that crosses a NURBS trim between
  shared paves can return `Unsupported` naming the face and trim
  when the crossings lack paves for the subdivision, including when
  the two edges close a self-intersecting cycle. A coincident NURBS
  edge whose image cannot meet the fit margin on a cylinder returns
  `Unsupported` naming the edge and cylinder.
- Full validation can decide an oblique split-side fillet on a rounded
  box when the plane–stripe trace stops at an unresolved turn and the
  remaining trimmed contact fits within a shared vertex's tolerance.
  The check also runs after native read-back.
- `chamfer` reports `BlendTooLarge` with the rim edge and cylindrical wall
  when the equal-chord contact of an oblique rim folds back on itself.
- `fillet` reports `BlendTooLarge` with the rim edge and split cap
  when the rolling-ball contact on the cap crosses into a neighboring bore.
- `fillet` reports `BlendTooLarge` when the rolling-ball contact of an
  oblique split rim crosses the far trim of its cylindrical wall. The
  error names the overreaching rim edge and the wall.
- Fillets across the seam of an obliquely split cylinder pass Full
  validation when both stripes meet only along their shared arc, including
  after native read-back.
- Python's `Model.bounds` reports tighter tolerance-padded extents for
  smooth lofts of three tilted circles, including after native read-back.
- Use Rust's `ops::unify_same_domain` or Python's
  `Model.unify_same_domain` to remove a divider between circular
  cylindrical faces and join their cap arcs, with provenance for the
  merged faces and edges. A square cap's joined arc and chord can be
  chamfered together.
- Boxes with an axis-aligned planar face whose shorter side just exceeds
  the model's chart clearance pass validation, including after native
  read-back.

### Breaking

- Handle `TrimRegionKind::VerticalPlanar` in exhaustive Rust matches.
  It carries a world support origin and an oriented horizontal normal
  for a vertical planar region.

- Handle `arris_debug::differential::Outcome::KnownOracleDisagreement`
  in exhaustive matches. It carries the label of a probe held to an
  independently proven classification where the pinned oracle disagrees.

## 0.14.0 — 2026-12-08

- `chamfer` reports `BlendTooLarge` when a split cap's rim chamfer
  reaches through the far rim of its cylindrical wall. The error names
  the blended edge and the wall.
- `interference` and `common` handle extruded profiles whose
  plane–cylinder joins cross along the same axial edge.
- `interference` and `common` handle an extruded rectangle whose
  corner follows the join of two cylindrical walls. A through-cut
  can leave two solid regions touching along that edge.
- `interference`, `common` and `cut` handle an overlapping polygonal
  extrusion whose tangent corner lies on the cylinder's seam.
- `cut` can make a through keyway that ends at the cylindrical wall of
  a chamfered bore, retaining one far wall through the tangent ruling.
- Python's `Model.bounds` gives tighter tolerance-padded extents for parts
  with cuts through rounded rims, including after native read-back.
- Python's `Model.bounds` gives tighter tolerance-padded extents for
  cylindrical parts with transverse bores, including after native read-back.
- Mass and surface properties account for small endpoint gaps between
  fitted face trims, including junctions across a periodic seam.
- `fillet` can round a wing-nut root split at its tangency to a tapered
  hub. One cylindrical face spans the two selected edges and meets the
  cone beyond the wing walls.
- `fillet` can round a concave wing root when its contact crosses a
  circular partition on the hub cap between the wing walls.
- A fillet or chamfer whose trim point misses its corner edge reports
  `BlendTooLarge` and names the blended edge and the corner edge.
- `fuse` can join an overlapping box and upright that share the box's
  bottom rear edge and meet again on its top face.
- `fuse` can join a cylinder to a tangent pair with flush caps when its
  wall crosses both cylinders along their contact ruling.
- Python's `Model.bounds` reports tighter, tolerance-padded extents for
  smooth lofts with straight rulings, including quadratic rails, and for
  lofts with rotated polygonal caps or tilted conical sides.
- Place the sections of an open smooth loft at explicit parameters with
  `ops::loft_with_section_parameters` in Rust or the `section_parameters`
  keyword on Python's `Model.loft` and `Sketch.loft`.
- An inward shell can open the adjacent coplanar faces of a subdivided wall
  while retaining the surrounding wall subdivisions.
- An inward shell on convex planar stock can retain the selected cap
  and return a nested cavity when the cavity closes below the opening.
- Python provenance lookups accept handles from body enumeration,
  including reversed edges and vertices after a copy, consumed edges
  after a chamfer, and reversed result faces after a cut.
- `fillet` can round a closed cone–cylinder junction when both incident
  faces are exact NURBS surfaces and the part is rotated and translated.
- Python's `Model.transform` and `Solid.moved` accept any finite, nonzero
  rotation axis, including directions whose squared lengths overflow or
  underflow.
- `fuse` can add a cylindrical boss that touches the end of a bar and
  crosses its cap near a corner, including when the bar already has a
  fused boss and the new contact lies away from the cylinder's seam.
- `cut` can replace a circular through-bore with a square through-hole
  when the square walls touch the bore and its seam lies near a contact.
- `fuse` can join overlapping cylinders when one cylinder's end cap is
  tangent to the other's wall and the contact ends on its circular rim.

### Breaking

- Set `section_parameters: None` in Rust constructors of
  `arris_debug::fixtures::Step::Loft` to retain the chord default.
- Add a `LoftError::SectionParameters(LoftParameterError)` arm to
  exhaustive matches on `LoftError` to handle invalid section parameter
  lists.

## 0.13.0 — 2026-12-02

- `chamfer` can bevel adjacent straight cap edges whose contact lines meet
  at a shallow angle, including the nearly straight joints on a sprocket.
- `cut_many` can cut overlapping cylindrical pockets whose walls meet
  along the stock's end face.
- Rust and Python callers can copy a solid with `ops::scale_body` or
  `Model.scale_body` using one positive, finite factor about the world
  origin. The copy keeps its analytic supports, trims and shell order
  and records a one-to-one provenance map.
  Scaling returns a typed error if the copy exceeds the model's precision
  or tolerance cap.

### Breaking

- `InputReason` adds `UnrepresentableScale`. Handle it in exhaustive
  matches on operation input errors.
- The workspace's `arris_debug::fixtures` module adds `Step::ScaleBody`
  and `ExpectError::UnrepresentableScale`. Handle the new variants in
  exhaustive matches on fixture steps and expected errors.

## 0.12.2 — 2026-12-01

- `fuse` can join a tangent cylindrical boss that extends beyond the bar
  cap when the boss crosses the side close to the bar end.
- `fuse` can join a bar and a cylindrical boss that touches its end and
  crosses the adjacent side close to the corner.
- `fuse` can join a bar and a tangent cylindrical boss with coplanar
  caps when the boss rim crosses the bar's side within tolerance of
  the corner. This also works on a bar that already has a fused boss.
  If the seam and end trim leave a cap sliver with no usable interior
  sample and its boundary is too narrow or fails to meet within
  tolerance, `fuse` returns `Unsupported` and names the cap and rim.
- `cut_many` can cut a three-hole pattern through a chamfered, filleted
  beam. A single bore can also cross the rounded end when the drill's
  seam is tangent to the fillet or runs just inboard or outboard of the
  beam's end plane. The cut handles a stock face with a larger positional
  tolerance than the drill seam it meets.
- When two solids meet only at a point on the rims of coplanar caps,
  `fuse` preserves separate lumps, `cut` preserves the target, and
  `common` reports an empty result. This works when the contact is at
  or near the midpoint of an unsplit rim edge.
- Full validation and mass-property calculations are faster on lofts
  with many NURBS faces, including after loading a body from the native
  format.
- A transverse cylindrical cut can open channels across the filleted
  end of a shaft collar when the drill seam lies in the plane of the cap,
  including when the drill reaches the adjoining cylindrical walls.
  This also works on a collar bored before filleting and when the
  same drill is applied again with its seam turned.

## 0.12.1 — 2026-11-28

- `fuse` can join two transverse cylinders when their wall intersection
  touches a circular rim and the solids overlap below the cap. A later cut
  or plane split can trim the exposed cylinder and preserve the tangent
  boundary below the rim.
- A through-cut can separate a prism into touching pieces when the tool's
  straight corner spans the target wall. Each piece gets its own contact
  edge and vertices. If material reconnects around that edge, `cut`
  reports `NonManifold` and names the tool edge. Multi-tool cuts also
  handle corners shared by several tool intersections.
- `fuse` can join a plate and an overlapping prism whose circular walls
  meet along a line in the plane of the cap and both curve into the plate.
  The result keeps the part of the contact line that extends beyond the cap.
- A circular through-cut can separate a plate into touching pieces when
  its straight sides are tangent to the bore. The cut preserves this result
  when both operands move together, and gives each piece its own contact
  edges and vertices. A bore that leaves one piece touching itself reports
  `TangentContact`.
- Booleans and point classification can find a face's trim even when its
  stored parameter range lies several periods from the projected point.
  This fixes a failed quadrilateral through-cut of a prism with a major-arc wall.
- Sketch operations accept notches where a line crosses a sampled chord
  and the actual arc stays clear away from any shared endpoint. The curves
  determine loop orientation in these cases. Holes must clear every other
  loop, and a crossing or touch that fails validation reports the two
  segment indices from the sketch.
- Fused plates with circular rims tangent to a cylinder can pass the full
  checker, mesh without gaps, and round-trip through analytic STEP.
  Adding or removing the contact can change rim samples on a retained face.
- `fuse` can join an overlapping slanted prism and box when an edge formed
  by a prism profile vertex lies on the box's outer wall.

## 0.12.0 — 2026-11-22

- Query an entity’s world-axis-aligned tight box with Rust’s
  `ops::query::tight_bounds` or Python’s `Model.tight_bounds`. Both
  support cancellation and a work budget. `BoundsUncertified` names an
  edge or face whose box cannot be certified at the model's linear
  tolerance.

- `revolve` builds the outer sheet of a horn or spindle torus from a
  circular arc clear of the axis or meeting it at an endpoint. A face
  reaching the axis closes at a torus pole that tessellates and round-trips
  through STEP. A partial turn of a tangent circle builds a capped horn
  torus. A full turn returns `NonManifold` at the pinch. Moving a torus
  face with a pole via `offset_faces` returns `SurfaceCollapses`.

- Solids that meet along a shared edge can fuse into touching lumps.
  Each lump keeps its own copy of the contact edge and endpoints, and
  provenance records every copy. A shared edge within one lump still
  returns `NonManifold`. Later booleans can cut one lump or join them by
  covering the whole contact. A join that leaves part of the contact
  exposed names the two operand edges in the refusal.
- Fusing solids that share a point can return two touching lumps, each
  with its own copy of the contact vertex. This includes boxes meeting
  at a corner and a box touching a cone frustum at its rim. Cutting two
  crossing cylinders of the same radius keeps separate copies of the
  crossing vertices on each lump.

- A ball touching a cylinder's end disc or a torus touching a box at a
  point can fuse as two lumps of one solid. Cutting in either order keeps
  the target, and the common returns `Empty`. Cutting a spherical cavity
  that touches its outer wall at a point returns `TangentContact`.
  A later fuse can join point-touching lumps by covering the contact.
  If a join leaves the contact exposed, `TangentContact` names both
  source faces.
- A plate and cylinder that touch along a ruling cut to their targets
  in either order. Their common returns `Empty`. `interference` reports
  a curve for that pair and a point for the ball–disc and torus–box pairs.

- Solids touching from the outside along a curve can fuse to one solid
  with two lumps. Each lump keeps its own edges and vertices. A fuse that
  joins the lumps while leaving their contact exposed returns `TangentContact`.

- Booleans of operands tangent to each other now build where they returned a
  body the checker refuses, or failed with `OpInternalError`: a cylinder
  tangent inside a wider one, a bar with a boss tangent to each end, a plate
  whose arc is tangent inside a cylinder, a column tangent to a bore along
  four lines, a cylinder whose end disc is tangent to another's side, and a
  tangent ruling a hair off the seams of its cylinders. Each matches its closed
  form and passes the checker at `full`.
- `arris_mesh::cdt` accepts a polygon point given twice, so a face whose loop
  passes one vertex twice (a crescent) meshes. The checker accepts Open
  CASCADE's crescent written as an outer bound and a hole that meet at a
  vertex.

- `fillet` and `chamfer` of two rims of one flat face refuse with
  `BlendTooLarge`, naming both edges and the face, where together they use the
  face up: a ring's top 4 wide chamfered 2.5 on both rims. It used to return a
  body the checker refuses, and a boolean on it failed with `OpInternalError`.
- Booleans that put several pieces of one flat face on a plane no longer refuse
  as `TangentContact`: a chained fuse of cylinders or boxes standing on a shared
  end plane, a third slot cut across a cylinder, and a bore cut over a bore of its
  width (as two tools of one `cut_many`) now build to their closed forms. A curve
  that one face would hold twice is reported as `OpInternalError`, a fault of the
  kernel, and `TangentContact` is again said only of two faces that touch along a
  curve or at an isolated point.
- `fuse`, `cut`, `common`, their n-ary forms and `interference` accept a body
  and a body derived from it (its split side, or the sides fused back) as
  operands. The later operand's untouched entities come back with new ids,
  recorded as `Modified` from the ones it was given.

- `query::classify_points` classifies a batch of points against a solid in one
  call: each point gets the answer `classify_point` gives it, in the order given,
  with a `None` where no ray decided the point, so one grazing point never fails
  the batch. A budget counts points. A non-finite point fails the whole call
  (`OpDegenerateError` in Python) before any point is classified, and a body
  that is not a solid (a sheet, a wire, a general body) is refused as `NotSolid`.
- Python's `Model.classify_points(body, points)` returns one byte per point: `0`
  outside, `1` inside, `2` on the boundary, `3` undecided. `points` is a sequence
  of `(x, y, z)`, or the bytes of little-endian `f64` triples (`bytes`,
  `bytearray` or `memoryview`), so a numpy array goes in as
  `a.astype("<f8").tobytes()` and the codes read back with
  `numpy.frombuffer(out, dtype="i1")`.

### Breaking

- Rust matches on `QueryReason` need a `BoundsUncertified` arm for a
  tight box that cannot be certified at the model's linear tolerance.

- Replace `SweepReason::SpindleTorus` matches with `ArcTouchesAxis { loop_index,
  segment }` for arcs that touch the axis in their interior, and
  `ProfileCrossesAxis` for arcs that would sweep the inner sheet. In Python,
  catch `arris.ArcTouchesAxis` to read the two zero-based indices.

- `arris_check::Violation` adds `CoincidentVertices { a, b }` (V4). Handle
  it in exhaustive matches. The boolean result checker reports distinct
  vertices of one shell that lie within the larger vertex tolerance,
  allowing the separate ends of a short edge. The variants after it, from
  `EdgeRange` on, move one place in the enum's order.

## 0.11.1 — 2026-11-16

- The Python package `arris` is now on PyPI. 0.11.0's wheels never published, so
  this release carries the same code as 0.11.0 and is the first on PyPI.

## 0.11.0 — 2026-11-14

- `measure::face_surface_properties` gives one face's area, centroid and
  inertia tensor by the quadrature `surface_properties` takes a body's by, so
  a body's figure is the sum of its faces'. In Python,
  `Model.surface_properties` takes a `Face` as well as a `Body`.
- A NURBS curve with knot spans too narrow to resolve (a domain of 1e-71,
  say) is no longer reported `Coincident` with a line or another analytic
  curve it leaves across those spans: the verdict now looks at every knot
  of the domain, not only at the spans wide enough to extract.
- `transform` and `mirror` of a body read from a file grow its vertices' and
  edges' tolerances by the rounding of the moved coordinates, so a part
  moved far from where its file put it no longer fails the checker.
- A fillet or chamfer along a long, nearly tangent run far from the origin
  that ended in an internal error (a surface fit out of spans) now builds.

### Breaking

- Python's `Model.surface_properties` names its first parameter `entity`, not
  `body`, since it takes a `Body` or a `Face`: pass it positionally, or
  rename a `body=` keyword to `entity=`.

## 0.10.0 — 2026-11-04

- A fillet or chamfer of both edges at a cusp (a crescent's two top arcs,
  whose walls are tangent along the edge between them; an arc and a straight
  edge; concave arcs, a pocket's floor) now builds, where it was refused as
  `TangentChain`: the two blends run on into the cusp and meet along their
  own intersection, which cuts the edge between the walls; no face is added.
  Still refused: two straight edges, edges of opposite convexity, a
  curved shared face or walls that are not square
  (`TangentChain`), and a size past the gap between the edges
  (`BlendTooLarge`). A few poses of such a fillet are still `Unsupported`.
- A fillet or chamfer along a curve that crosses a seam of a curved face at a
  slant (a pin off a ball's axis) now builds, where it was refused as
  `VertexBlend`. A crossing so shallow that the seam lies beyond the
  blended edge's ends is refused as `BlendTooLarge`.
- A concave fillet or chamfer whose end face a fuse left in flush pieces (the
  inner edge of an L or a step made by fusing two boxes, a hinge leaf's
  knuckle joins) now builds, where it was refused as `VertexBlend`. Flush
  pieces on a curved surface are still refused.
- A boolean, split or multi-tool cut where a face meets a curved wall at a
  shallow angle (a plane a hair inside a cylinder, crossing at about two
  degrees) and a hole's rim passes through the section no longer fails with
  an internal `Split` fault; it builds.
- A fillet or a chamfer of a straight edge where two cylinders with parallel
  axes meet along a ruling now builds, where it was refused as unsupported.
  A corner with another blend on the same pair is still refused as
  `VertexBlend`; cylinders whose axes cross or are skew stay unsupported.
- A fillet whose rolling ball makes a horn or spindle torus (a ball as large
  as the rounded wall, or larger) now builds where it was refused as
  `BlendTooLarge`; the result is an operand of every operation, written to
  and read from STEP. A ball whose centre circle reaches the axis is still
  refused as `BlendTooLarge`, naming the face.
- The checker refuses a torus face whose boundary crosses the torus's axis
  between samples, or whose loops enclose it, where it tested sample points
  only. `Curve2::v_extent` and `torus_v_reaches_axis` give the same tests.
- `Surface::offset` of a torus no longer refuses a tube grown to or past the
  major radius, and `offset_faces` moves a fillet's horn or spindle torus
  face while it stays off the torus's axis; a face the move would carry onto
  the axis is refused as `SurfaceCollapses`, naming it.
- The STEP reader takes a horn or a spindle torus (major radius above zero,
  at most the minor radius) where it refused it as
  `SelfIntersectingTorus`; that refusal now names a torus of major radius
  zero or less only.
- A convex edge ending at an overhang tip can now be filleted or chamfered:
  the lip over a pillar rounds or bevels up to the pillar wall. The concave
  edge at the same tip is still refused as `TangentChain`.
- A fillet that ends where two faces run tangent only within a file's
  tolerance now builds where it was refused as `TangentChain`: a stripe
  that narrows to nothing short of its vertex stops there and the edge
  runs on to the vertex, and two stripes meet across a corner edge that
  leans a few degrees but that the file writes as tangent. The battery
  edges of a NURBS torus and a slot chain on parts read from STEP are
  built. A fillet may now give a new vertex up to the tolerance of the
  operand vertex it lies inside, past `max_tolerance`.
- The mesh of a face leaves out edge samples that lie inside an end
  vertex's tolerance, so a healed part with loose vertices closes where
  two faces' samples over the same contact disagreed; a vertex at the
  default tolerance skips nothing.
- A fillet that is too wide for its face and would run off the face's
  edge, or into a hole, now builds where it was refused as
  `BlendTooLarge`, as Open CASCADE builds it: the lip of a slab filleted
  above a cross hole rounds over the hole's rim, and the root of a boss
  standing near a plate's edge (a concave fillet) rounds over that edge.
  Between the two places the fillet meets the edge it becomes one fitted
  face rolling on the edge, and the rest of the fillet is cut back to it.
  An edge that is an ellipse, or a fillet on a walked stripe, is still
  refused `BlendTooLarge`, naming both edges.
- A fillet along a top edge whose wall turns into a slanted cylinder now
  builds where it was refused as `VertexBlend`: a rounded block under a
  tilted top, or a pocket under a tilted floor, filleted round the
  whole top edge. Where the corner's line leans out of square, the
  straight run and the round run meet on one ball just off the vertex.
  A leaning line that is not straight, or a vertex where four edges
  meet, is still refused `VertexBlend`.
- A fillet round a pocket or a block under a slanted face, and a fillet
  chain of skew junctions on a part read from a file, now pass the
  checker at `Full`; before, it left face pairs undecided or refused them.

### Breaking

- `arris_check::FaceFault` has a new variant, `OffTorusBand { loop_index,
  coedge }`: a torus face is held to the part of the torus off its axis, and
  a pcurve that reaches the axis is reported by name. Add an arm to a
  `match` on `FaceFault`; Python sees the same text.
- `arris_topo::builder::BuildError` nests its refusals by kind: `Slot`
  (`SlotError`), `Euler` (`EulerError`) and `Closure` (`ClosureError`),
  beside `NotFound` and `Invariant`. Every message is unchanged. Match
  `BuildError::Closure(ClosureError::EdgeUses { .. })` where you matched
  `BuildError::EdgeUses { .. }`; Python sees the same text.
- `arris_ops::Fault::Builder` and `Rejection::Builder` hold a
  `Box<BuildError>` (the nesting made the error larger): match
  `Fault::Builder(b)` and read `*b`.
- `arris_geom::GeomError::Degenerate { reason }` holds a
  `Box<DegenerateReason>` instead of a `String` (`GeomError::degenerate_reason()`
  reads it through the box), grouped by family
  (`Frame`, `Roots`, `Spline`, `Net`, `Skin`, `Offset`, `Pcurve`,
  `Exact`). Every message is unchanged: call `reason.to_string()` for the
  old text, or match the variant; Python's `GeomDegenerateError.reason`
  is the same text.

## 0.9.1 — 2026-10-23

- Python: `pip install arris` now finds prebuilt wheels for macOS (Apple
  silicon and Intel, 11.0 and up), Windows x86_64 and Linux on ARM
  (aarch64), beside Linux x86_64, so no Rust toolchain is needed on any of
  them. Every platform builds the same bodies, with the same ids, as Linux
  x86_64.

- Python: `arris.build`, a modelling layer over the binding for scripts.
  Solids are immutable values with chained operations (`cut`, `fuse`,
  `common`, `fillet`, `chamfer`, `shell`, `moved`, `mirrored`, `hole`,
  `pocket`, `boss`), each carrying its provenance. Faces and edges are
  picked as a `Selection`, by what made them, their tag, kind, direction or
  place, never by position, and `one()` insists on a single member. Draw on
  a `Workplane` (the standard planes, a planar face, placements in a ring or
  grid) and extrude, revolve, sweep or loft the sketch. A tag put on faces
  follows them through every later operation, for boundary conditions in
  simulation.

- Python: `Model.point(vertex)`, `Model.curve(edge)` and
  `Model.surface(face)` say where an entity is and what its geometry is: a
  vertex's coordinates; an edge's kind, its two ends in the direction it was
  reached, and a line's direction or a circle's or an ellipse's centre,
  normal and radii (`CurveInfo`); a face's kind and frame, a plane's normal
  out of the face, and the axis and radii of a cylinder, cone, sphere or
  torus (`SurfaceInfo`). `Model.bounds(entity)` is the box a body, shell,
  face, edge or vertex lies in, tight on analytic geometry and a containing
  box on NURBS. A script can now pick a face or an edge by its geometry
  without tessellating the body. `Model.tolerance` and
  `Model.angular_tolerance` say when the model holds two points the same
  and two directions parallel.

- Rust: `Violation` and `Unchecked` are no longer `#[non_exhaustive]`, so a
  `match` over the checker's findings can name every variant and the
  compiler says when a new one appears. A match that had a `_` arm for
  them keeps compiling; one without it will stop compiling when a
  variant is added.

## 0.9.0 — 2026-10-22

- `fillet` now rolls on a free-form face, and on two analytic faces whose
  edge no closed form holds (cylinders on skew axes, a cylinder off a
  sphere's centre, a B-spline edge between a plane and a cylinder), and on
  an edge between two free-form faces (a twisted ruled loft's slanted edge,
  a swept thread's crest): the blend is a NURBS surface within your
  tolerance of the ball's exact path, its contacts on both faces. A closed
  edge, or an open one whose ends meet a plane, cylinder or cone, blends;
  a tangent chain runs on through such an edge into its neighbours (a
  slot whose round end is free-form, cylinders crossing in a loop of two
  edges). A radius past the free-form face's curvature is refused as too
  large; a free-form face across an end of the blend, a blend that meets
  another blend at a sharp vertex, a chain that turns tangent along a curve across the vertex (a
  flat running into a torus), and an edge whose faces are tangent at an
  end only within the edge's tolerance are still refused by name. Where
  the faces are tangent at an end exactly (two cylinders of one radius
  whose axes meet, at the top of their crossing), the blend narrows to a
  point at that vertex, which it keeps.
- `chamfer` takes the same edges: each contact is the point of its face in
  the edge's normal plane at distance `d` from the edge's point, and the
  chamfer is the ruled surface between the two contact curves, within your
  tolerance. A closed edge, an open one whose ends meet a plane, cylinder
  or cone, and a tangent chain through a table chamfer all build, as the
  fillet's do; the refusals are the fillet's. A plane against a cylinder
  along a ruling (a half disc's chord edge), which had a fillet and no
  chamfer, now chamfers the same way.
- `fillet` and `chamfer` of an imported part whose stored (u, v) curves
  stand off their edges within the edges' tolerance, as exporters write
  them, now end against those edges and cut them cleanly. Before, an end
  meeting such an edge at a grazing angle was refused as too large, or its
  result failed the checker. An end whose face across runs on from the
  blended edge's face within the vertex's tolerance, curving away from the
  ball (a slot wall drawn a hair off tangent to its round end), is refused
  as a tangent chain. It was refused as unsupported.
- A fillet or chamfer whose contact would run through a small hole near
  the edge (a drill that comes out within the radius of a rim) is now
  refused as too large instead of returning a body whose face loops cross.
- `intersect_surfaces` of a NURBS surface with an analytic one, and so
  booleans and the checker, now also take the poses where the other
  surface crosses itself on an edge of the NURBS surface, or touches an
  edge without crossing into it: the first is traced from that point, the
  second comes back as a point, or as the edge's own stretch that lies
  within your tolerance of the other surface. Before, both were refused
  as degenerate. The checker at `Full` now decides a free-form fillet
  against the analytic faces beside it, but where a chain turns convex
  from a straight stripe into a free-form one; two free-form faces
  against each other are left undecided too. A touch that dips into the surface
  there, and a crossing at a corner of it, are still refused by name. It
  also takes a NURBS surface whose collapsed edge (a pole) and one of its
  lines both lie on the other surface, returning the line and the pole as
  a point, and a crossing a hair past the NURBS surface's edge, within your
  tolerance, as the point on the edge it stands for.
- A boolean that leaves two separate pieces on one B-spline wall (a slab
  cut through a free-form cylinder) now returns them; it failed with an
  internal error, the checker reading the pieces as overlapping. `check`
  also decides a loop's validity on coarse polygons first: a check of an
  imported part's box cut took 0.68 s and now 0.04 s, its answers
  unchanged. Two NURBS faces that share an edge and whose section the
  intersector refuses are still listed unchecked.
- `mass_properties`, `surface_properties` and the checker's volume row
  integrate a NURBS face at every one of its knots up to 4096 a direction
  (256 before): a face with more spans, such as a blend along a long curved
  edge, was off by about one part in 10⁵. A NURBS face with fewer spans
  than its degree is integrated over at least its degree's count of
  panels, and a boundary that crosses a knot line exactly where the
  integration samples it is split there: a face of one span round a whole
  turn was off by about one part in 10⁷.
- `cut`, `fuse`, `common`, their multi-tool forms, `split` and `section`
  now take a body with NURBS faces against analytic ones, which covers most
  imported B-spline parts: the box cuts and drills of the real parts that
  were refused as unsupported now run. Two NURBS faces against each other
  — a spline sweep cut by another, a smooth loft fused with a sweep, the
  common of two lofts, a free-form fillet cut by a sweep — give a body that
  passes the checker and matches Open CASCADE's measures. A NURBS face
  flush with another face is still refused by name.
- `intersect_surfaces` now meets a NURBS surface with a plane, a cylinder,
  an elliptic cylinder, a cone, a sphere or a torus, in either order: the
  section comes back as fitted curves (closed loops periodic), ending
  where they reach an edge of the surface's domain, with a line of the
  surface that lies on the other one returned exact and a pole the other
  surface touches returned as a point. A NURBS surface flush with another
  over an area is still refused as unsupported.
- `intersect_surfaces` and `trace_section` now meet two NURBS surfaces: the
  section is walked between seeds found by interval isolation, in both
  surfaces' parameters at once, and comes back as fitted curves (loops
  periodic) with a line of either surface that lies on the other returned
  exact and a pole the other surface touches returned as a point. Where
  the surfaces touch at isolated points the section runs through them: two
  equal cylinders on crossing axes, written as B-splines, meet in their two
  ellipses. A section the walk cannot account for in full (a tube circle,
  crowded turning points, the same cylinders tilted off their axes' plane)
  is refused by name, never returned partial.
  `SectionBranch::uv_on` and `uv2` give a branch's parameters on either
  surface, and `fit_branch_pcurve` fits its pcurve on one. A NURBS surface
  flush with another over an area is still refused as unsupported, and
  about one pair in twenty of cones and spheres in general poses is
  refused as crowded.
- `intersect_curve_surface` now meets a circle or an ellipse with a NURBS
  surface, as it already did a line: crossings, touches within the
  tolerance, a pole, and `Coincident` for a conic lying on the surface.
  A NURBS curve against a NURBS surface meets in the same way: crossings,
  touches within the tolerance, and `Coincident` for a curve on the
  surface.
- `intersect_curves` now meets two NURBS curves where the distance between
  them is stationary and within the tolerance: crossings, touches (a
  hit marked `tangent`), and `Coincident` for curves that overlap, in
  either order. `curves_coincide` answers for every pair of NURBS curves,
  one curve over two sets of knots included. A touch of two curves in a
  general pose can be missed.
- `NurbsSurface::offset_fitted` gives the offset of a NURBS surface over a
  parameter box you name, as a B-spline within your tolerance of the true
  offset, reaching past the surface's edge where the box does. A distance
  past the surface's curvature on that side is refused as
  `GeomError::OffsetFolds`, and a pole inside the box as `Degenerate`.
- `fit_skin` builds a NURBS surface through a family of NURBS sections
  that share a degree and a knot vector (the arcs of a rolling ball, the
  profiles of a loft), within your tolerance of each section at the same
  parameter; a section that collapses to a point gives the surface a pole
  there.
- `sweep` carries a profile along a path of lines, arcs, helix arcs and
  NURBS curves (`Path`, `PathSegment`; Python `arris.sweep`), under a
  rotation-minimising frame or a fixed binormal (`FrameLaw`), for pipes,
  springs, threads and spline handles. The profile need not touch the path
  or stand normal to it. A pipe of lines and arcs is all-analytic and
  works in every boolean and blend a revolve or extrude does; a span with
  no closed form is a NURBS face. A closed path sweeps a body with no
  caps. A corner in the path, a profile lying along the path, a fold
  where the profile reaches past the path's radius of curvature, and a
  closed path whose frame does not close are refused by name; two NURBS
  faces of a sweep against each other (a blend on a rail of a thread, say)
  are still refused as unsupported.
- `loft` builds a solid through two or more placed profiles, ruled between
  consecutive sections (`LoftKind::Ruled`), open with two caps or closed
  with none (`closed`). Loop `k` of every section goes with loop `k` of the
  others from each loop's start point, and a section with fewer segments
  is cut by arc length where the others have vertices, so a circle lofts to
  a square. A face between two coplanar lines is a plane, and between two
  coaxial circles at the same angles a cylinder or a cone, so a frustum
  works in every boolean and blend a primitive does; any other face is a
  degree-one NURBS between the matched segments, and a hole in every
  section bores through. Fewer than two sections
  (three when closed), unequal loop counts, an invalid section and a
  section equal to the one before it are refused by name. Against Open
  CASCADE's `ThruSections` a circle against a square differs by the
  pairing: it pairs by arc length, the loft by the segments' parameters,
  and the volume differs by about a thousandth. `LoftKind::Smooth` lofts
  three or more sections through one surface: per matched segment the
  polynomial through every section (degree one less than their count),
  spaced by the chord between them, a closed loft returning to its first
  section without caps; two sections loft as they do ruled. It takes at
  most nine sections (the first counted twice when closed) and refuses
  more by name. Open CASCADE's smooth `ThruSections` builds the same
  surface: a ring of equal circles agrees to a few parts in 10⁹, and a
  circle to a rounded rectangle differs by the pairing, about 10⁻⁴.
- `extrude` builds in any direction off the profile's plane: an arc sweeps an
  `EllipticCylinder`, its section perpendicular to the direction an ellipse.
  A direction whose normal component times the length is
  under the linear tolerance is refused as `InputReason::ZeroThickness`.
- A body built on `wasm32` is now byte-identical to the same body built
  natively: sines, arctangents and the other transcendentals run one pure
  Rust `libm` on every target, so a profile of three-point arcs no longer
  gets a last-bit different sweep (and different ids and measures) in the
  browser. `arris_math::real` holds the functions, for a consumer that
  wants its own inputs computed the same way.

### Breaking

- `arris_geom::GeomError` gains `OffsetFolds { kind, at, distance,
  radius }` (in Python, `GeomOffsetFoldsError`): add the arm to an
  exhaustive `match`.
- `arris_topo::provenance::Role` has a new variant, `Sweep(PathPart)`,
  for the entities of a sweep along a path: the span of the path each
  came from and its `SweepPart`. A `match` on it adds an arm (Python: the
  role's `kind` is `"sweep"`, its first field the span).
- `arris_topo::provenance::Role` has a new variant, `Loft(PathPart)`, for
  the entities of a loft: the span between sections `k` and `k + 1` each
  came from and its `SweepPart`. A `match` on it adds an arm (Python: the
  role's `kind` is `"loft"`, its first field the span).
- `arris_ops::OpError` gains `Loft(LoftError)`, sections that cannot be
  matched into a loft (in Python, `OpLoftError` with `detail`): add the
  arm to an exhaustive `match`.
- `arris_ops::OpError` gains `Path(PathError)`, a sweep's path that is
  not a G1 chain of usable segments (in Python, `OpPathError` with
  `detail`): add the arm to an exhaustive `match`.
- `arris_ops::SweepReason` gains `ProfileAlongPath`, `SweepFolds { span,
  at }` and `FrameDoesNotClose { angle }`, the refusals of a sweep along
  a path, and loses `DirectionNotNormal`: add or remove the arms in an
  exhaustive `match`. Python reads a refusal's reason as text, so it needs
  no change.
- `arris_geom::SectionFault` gains `UnvisitedSeed`, the section of two
  NURBS surfaces refused where its walk does not reach every point that
  decides its shape: add the arm to an exhaustive `match`. Python reads
  `GeomDegenerateSectionError.fault` as text, so it needs no change.

## 0.8.0 — 2026-10-13

- A STEP file whose face has a hole beside a curved outer boundary on a
  periodic surface (a sphere cut by a tilted cylinder, say) now reads back
  as the body it was written from; the reader could place the hole a whole
  turn away from its outer loop, and the solid was refused as failing the
  checker.
- A STEP part whose edges or vertices lie a little off its faces now
  reads, where it was refused as `Refusal::Gap`: the reader grows each
  such entity's tolerance to the gap it measured, up to 5e-4 of the
  part's size, and names every one it grew in `ReadBody::healing`
  (`Healing::grown`: the entity, its file `#id`, the gap). Nothing is
  healed silently and no geometry moves. A gap past that is still
  `Refusal::Gap`, and `ReadOptions { heal: Heal::Off, .. }` reads as
  before. A healed body passes the checker and loads back from body
  bytes, though its tolerances can be above the model's `max_tolerance`,
  which now bounds only what an operation may grow. Python:
  `read_step(text, heal=True)` and `StepSolid.healing`, whose `grown` is
  a list of `(entity, file_id, gap)`.
- The STEP reader also turns back a face whose bounds are written walking
  its edges the way its neighbours do — as every Open CASCADE–based
  exporter writes a face reversed on a left-handed surface, a fillet's
  torus among them — and names it in `Healing::turned`, where the solid
  was refused as `Refusal::Topology`. A face that disagrees with its
  neighbours on some edges and not all, or one of two faces each against
  the other, is still refused. Python: `StepSolid.healing.turned`.
- A STEP part whose edge lies a little off one of its faces now reads with
  that edge's tolerance covering where its two faces actually meet, which
  can be slightly more than its distance from either face. Before, the
  checker could find such faces meeting outside the edge. The checker
  (`arris_check::check` at `Level::Full`) also no longer reports a B-spline
  edge that only bends within its tolerance as crossing itself, or a loop
  whose curves meet at a corner only to that corner's tolerance as
  crossing itself.
- `arris_io::step::read` reads `SHELL_BASED_SURFACE_MODEL` and
  `FACE_BASED_SURFACE_MODEL` — the surface bodies CATIA exports as `Fill`,
  `Extract` and `Split` — as sheet bodies (`BodyKind::Sheet`) that pass the
  checker, in the same list as the solids and at the same placements,
  construction surfaces included. An open shell whose faces disagree on
  orientation is still refused as `Refusal::Topology`. Python: a sheet read
  comes back as a `StepSolid.body`, and `Model.body_kind(body)` says
  `"solid"` or `"sheet"`.
- `arris_ops::measure::surface_properties(&model, body, &control)` gives
  the area, centroid and inertia tensor (about the centroid, unit area
  density) of the faces of any body: a solid's boundary or a sheet's
  faces, which `mass_properties` still refuses. Python:
  `Model.surface_properties(body)` returns a `SurfaceProperties`.
- `arris_io::step::write_with(&model, &bodies, &WriteOptions { length_unit })`
  and `write_products_with` write a STEP file that declares your unit —
  metres, inches, any `LengthUnit` — as its `LENGTH_UNIT`, converting no
  coordinate: a file read back with `ReadOptions` of the same unit returns
  every coordinate bit-identical. `write` and `write_products` still write
  millimetres. Python: `Model.write_step(bodies, length_unit="m")`.
- `transform` and `mirror` take a sheet body and return a sheet (a mirror
  turns its fronts as it turns its faces). `fuse`, `cut`, `common`, their
  multi-tool forms, `split`, `fillet`, `chamfer`, `shell` and
  `offset_faces` refuse a sheet or any other non-solid operand as
  `InputReason::NotSolid` naming it, where some failed with an internal
  error before.
- `arris_io::step::write` and `write_products` write sheet bodies — a
  `planar_face`, a section, a surface model read from a file — as
  `SHELL_BASED_SURFACE_MODEL`s that Open CASCADE and `read` give back as the
  same sheet, beside solids in one file. A wire or general body is still
  `StepError::Unsupported`.
- `arris_ops::planar_face(&mut model, &profile, &control)` makes a sketch
  a one-face sheet body: the profile's loops, holes included, on its
  plane, its front along the plane's normal, every entity named by the part
  of the sketch it came from. Python: `Model.planar_face(profile)`.

### Breaking

- `arris_io::step::ReadBody::body` is a `Solid` or, for a surface model, a
  `Sheet`; a caller that wants solids only filters on
  `Model::body(id)?.kind() == BodyKind::Solid`. A surface model is no
  longer a `Refusal::Unsupported`, and that refusal's name no longer ends
  `in a CONSTRUCTIVE_GEOMETRY_REPRESENTATION`.
- `arris_io::step::write` accepts a `Sheet`: a caller that matched on
  `StepError::Unsupported { what: Unsupported::Kind(BodyKind::Sheet) }`
  no longer sees it; only a wire or general body is refused.
- `arris_topo::provenance::Role` has a new variant, `PlanarFace(SweepPart)`,
  for `planar_face`'s entities; a `match` on it adds an arm (Python: the
  role's `kind` is `"planar_face"`).
- `arris_io::step::ReadOptions` has a field `heal` and `ReadBody` a field
  `healing`: a struct literal of `ReadOptions` adds `..Default::default()`.
- `arris_check::ToleranceBound::AboveMaximum` is gone: the checker no
  longer reports a tolerance above `Precision::max_tolerance`. A `match`
  on `ToleranceBound` drops that arm.
- `arris_io::body::BodyError::Precision` has no `max` field (Python:
  `BodyPrecisionError.max`): body bytes are refused only for a tolerance
  below the model's `min_tolerance`.

## 0.7.0 — 2026-10-11

- `arris_ops::section(&mut model, body, &plane, &control)` cuts a solid by
  a plane and returns what the plane cuts out of it, without changing the
  solid: a sheet body of planar faces on the plane, one per connected
  region with its holes as inner loops, facing the plane frame's `z`, with
  the section's area and centroid and a record naming, for each section
  edge, the faces of the solid it lies on. It is the positive cap of
  `split` at the same plane, less any region where a face of the solid
  lies on the plane (the section is the plane's points with material on
  both sides). A plane that misses the solid or only touches it answers
  `None`; the refusals are `split`'s. Python: `Model.section(body, origin,
  normal, x=None)` returns a `Section` (`sheet`, `area`, `centroid`,
  `provenance`) or `None`.
- `arris_topo::builder::Builder::assemble_sheet` assembles open shells —
  faces whose boundary edges have a face on one side only — and
  `Builder::finish` stores them as a `BodyKind::Sheet` body, which it
  refused before. `Wire` and `General` bodies are still `BuildError::Kind`.
- `arris_ops::query::distance(&model, a, b, &control)` returns the minimum
  distance between two of a point, a vertex, an edge, a face and a solid.
  The answer has the distance, the closest point on each operand with the
  vertex, edge or face it lies on and its parameter, whether that pair is
  the only one (`unique` is false for a point on a cylinder's axis against
  its wall, or two facing edges) and whether one operand is inside the
  other's solid (a point or a vertex of it is), which is distance 0. It is
  exact to the entities' tolerances, not sampled, and a solid far from the
  other is measured by its nearest faces only. A shell, or a body that is
  not a solid, is `QueryReason::NotMeasurable`. Two faces of a kind the
  kernel has no formula for (a cone against a cone off their common axis,
  a NURBS surface's interior against a curve) are `Unsupported` naming
  both, and only when they could hold the answer. `arris_math::Aabb::distance`
  and `arris_check::tree::FaceTree::nearest` give the gap between two
  boxes and the faces of a body by ascending box distance.
- Python: `Model.distance(a, b)` returns the minimum distance between two
  of a point `(x, y, z)`, a `Vertex`, an `Edge`, a `Face` and a `Body`, as a
  `Distance` with `distance`, `unique`, `contained` and a `Foot` for each
  operand (`point`, the `entity` it lies on, and its `param`: a `float` on an
  edge, `(u, v)` on a face). A shell or a body that is not a solid raises
  `OpDegenerateError`, and a pair of surfaces with no formula that no nearer
  pair rules out raises `OpUnsupportedError`; `cancel` and `budget` stop it
  as they do the other long calls.
- `arris_ops::query::interference(&model, a, b, &control)` says how two
  solids meet: `Apart` with their distance (farther than the model's linear
  tolerance), `Touching` with the contact's dimension (a point, a curve or
  a face) and a point of it, or `Overlapping` with the volume they share and
  whether either lies wholly inside the other. The volume is what `common`
  returns, measured without writing the model, and the verdict agrees with
  `distance` on every pose. A solid against itself is inside itself.
  `interference_many(&model, &bodies, &control)` screens an assembly and
  returns a `Clash` for every pair that is not apart, in ascending pair
  order; pairs with disjoint boxes cost a box test. A NURBS face meeting
  the other solid is `Unsupported` (not even an apart pair with a NURBS face
  answers while `distance` refuses it); a tangent contact `common` cannot
  read, such as a ball resting on a plane, is refused too.
- Python: `Model.interference(a, b)` returns an `Interference` with `kind`
  (`"apart"`, `"touching"` or `"overlapping"`) and, by kind, `distance` (a
  `Distance`), `contact` (`"point"`, `"curve"` or `"face"`) and `at`, or
  `volume`, `a_in_b` and `b_in_a`; the rest are `None`.
  `Model.interference_many(bodies)` returns a list of `Clash` with
  `operands` and `interference`. Both take `cancel` and `budget`.
- `arris_geom::extrema_curve_surface(&curve, &surface, tol, &mut meter)`
  returns every stationary pair of the distance between a curve and a
  plane, cylinder, elliptic cylinder, cone, sphere or torus, with
  `nearest()`: each pair has the curve's parameter, the surface's `(u, v)`,
  both points and the distance, and a curve meeting the surface has its
  meetings at distance 0. A family of pairs at one distance (a line along a
  cylinder, a circle coaxial with a cone) is one continuum entry. A NURBS
  surface is `GeomError::Unsupported`. `Surface::feet(p, tol, &mut meter)`
  returns every foot of a point on a surface, and answers a point on the
  axis of a cylinder, a cone or a torus, or at a sphere's centre, with a
  continuum where `Surface::project` refuses it as ambiguous; on a NURBS
  surface it returns every critical foot, not the nearest alone.
- `arris_geom::extrema_surface_surface(&a, &b, tol, &mut meter)` returns
  every stationary pair of the distance between two surfaces, away from
  where they meet (that is `intersect_surfaces`'): a sphere, cylinder or
  torus against anything but a NURBS surface, a NURBS surface against a
  plane or a sphere, two planes, a plane against an elliptic cylinder or a
  cone, two coaxial cones, and two elliptic cylinders with parallel axes. A
  family at one distance (parallel planes, a pin in a hole, a ball on a
  pipe's axis) is one continuum entry. A cone against a cone off a common
  axis, a cone against an elliptic cylinder, and an elliptic cylinder
  against one not parallel to it are `GeomError::Unsupported`.
- `arris_geom::extrema_curve_curve(&a, &b, tol, &mut meter)` returns every
  stationary pair of the distance between two curves (lines, circles,
  ellipses, NURBS), with `nearest()` for the closest. Each pair has both
  parameters, both points and the distance. Where a whole family of pairs
  sits at one distance (parallel lines, coaxial circles, a line along a
  circle's axis), the answer is one continuum entry with one pair on it,
  not an error. `Curve::feet(p, tol, &mut meter)` returns every foot of a
  point on a curve, nearest and farthest alike, and answers a point on a
  circle's axis with a continuum where `Curve::project` refuses it as
  ambiguous.
- `arris_geom::intersect_curve_surface` answers a line against a NURBS
  surface: the crossings on the surface to rounding, one `tangent` hit
  where the line grazes it within the linear tolerance, a hit at a pole
  the line goes through, one hit for a crossing on a knot line or a seam,
  and `Coincident` for a line along a ruling. A circle, an ellipse or a
  NURBS curve against a NURBS surface is still `GeomError::Unsupported`.
  So `arris_check::classify` and the checker's shell nesting now decide
  points and voids in bodies with NURBS faces, where they used to refuse,
  and a boolean whose operand has NURBS faces no longer refuses unless a
  NURBS face meets a face of the other operand: a cavity cut into a body
  read from a file of B-splines, or a box cut and drills through NIST
  FTC-07 and FTC-10, now build.
- `arris_ops::query::ray_fire(&model, body, &Ray { origin, direction },
  RayHits::First | RayHits::All)` fires a ray at a body and returns its
  hits by ascending distance. Each says what it landed on — the face, or
  the edge or vertex when it lands within that entity's tolerance, so a
  ray through an edge is one hit — with the distance along the ray, the
  face's `(u, v)`, the point, the outward normal (of the lowest-numbered
  face for an edge or a vertex) and whether the ray only grazes. It works
  on every face kind, NURBS included. A ray lying in a face is refused as
  `QueryReason::RayInFace`, naming the face, and a zero direction as
  `QueryReason::ZeroDirection`.
- Python: `Model.ray_fire(body, origin, direction, all=False)` returns a
  list of `RayHit` (`entity`, `t`, `uv`, `point`, `normal`, `tangent`): the
  first hit, or every hit with `all=True`. The refusals are
  `OpDegenerateError`, naming the entity.
- `arris_check::tree::FaceTree::entries` is `along` with the distance each
  face's box is entered at.

### Breaking

- `arris_ops::QueryReason` gains `RayInFace`, `ZeroDirection` and
  `NotMeasurable`: add the arms to an exhaustive `match`.

## 0.6.0 — 2026-10-08

- `arris_mesh::tessellate_faces(model, body, faces, request, control)`
  meshes a subset of a body's faces. Each edge's polyline and each face's
  triangles come out exactly as in the whole body's mesh, position for
  position, so faces meshed at different times meet. The mesh holds the
  subset's faces and the edges and vertices they use, in the body's order;
  a face the body does not have is `MeshError::NotInBody`. In Python,
  `MeshNotInBodyError` carries it.
- `TriMesh::weld(parts)` joins meshes of different faces of one body into
  the mesh of their union: the samples of an edge in two parts become one
  index run, and the result's triangles and edge polylines are those of
  the one-call mesh, position for position, closed when the faces close.
  The parts must be made at one chord; an edge meshed differently in two
  parts is `MeshError::WeldMismatch`, and nothing is snapped. Corner
  blocks are carried when every part has one. In Python,
  `MeshWeldMismatchError` carries it.
- Python: `Model.tessellate_faces(body, faces, chord)` and
  `arris.weld(meshes)` mesh a subset of a body's faces and join such
  meshes; `weld` raises `ValueError` for no meshes or for meshes of
  different models.
- A meshed edge's samples now depend only on the edge and the chord: a
  cone face's edges are sampled for the radii they reach, and a NURBS
  face's for its surface's whole domain, not for how far the face's region
  extends. Trimming a face no longer changes the polyline of an edge a
  boolean keeps beside an untouched face, and a cone's narrow circle gets
  fewer points. `arris_geom::Surface::chord_steps_along` is the step rule.
- `arris_ops::split(model, body, plane, control)` cuts a solid by a plane
  and keeps both sides: `Split { positive, negative, provenance }`, the
  positive body on the side the plane frame's `z` points to, either side
  possibly several solids (a U-bracket split across both arms). The sides
  come from one decomposition and are self-contained, each with its own cut
  face, section edges and vertices; every entity the plane does not touch
  keeps its id on its side. The plane may pass through the body's own faces,
  edges, vertices, seams, a cone's apex or a sphere's poles. The cut faces
  are generated from `Role::Split(SplitPart::Cap(side))`, so a consumer can
  name "the cut face of the lid". A plane that misses the body, or only
  touches it, is refused as `SplitReason::NoCrossing`; a plane tangent to a
  hole's wall with crossing elsewhere is `BooleanReason::TangentContact`.
  The frame's `x` fixes the cut faces' (u, v), so a sketch plane gives
  caps in the sketch's parameters.
- Python: `Model.split(body, origin, normal, x=None)` returns the positive
  and negative bodies and the provenance, with `cancel` and `budget`;
  `NoCrossing` raises `OpDegenerateError`, and `Role` has the split variant.
- `arris_topo::Model::discard(body, keep)` frees the entities of `body`
  that no body of `keep` reaches, and `arris_topo::audit_many` audits one
  record against several inputs and outputs.
- A cylinder lying on a face by its seam — a cylinder along x on a plate,
  whose seam faces down — is cut from, fused with and intersected with the
  plate as one touching off its seam is, where it was an internal fault,
  and so is a box face tangent to a through hole's wall at the hole's seam.
  Two holes touching
  along one's seam are refused as `TangentContact`, as they are touching
  off it, where they were `InputReason::NonManifold`.
- `arris_ops::cut_many(model, target, tools, control)` and
  `arris_ops::fuse_many(model, bodies, control)` cut or fuse any number of
  bodies in one call: a plate with a pattern of holes or bosses is one
  boolean over one decomposition, the same solid the chain of two-operand
  booleans gives, with one provenance record naming each tool (its entities
  deleted, its surviving walls generated from it) and every entity no tool
  touched keeping its id. `cut` and `fuse` are their one-tool case. The
  tools may overlap one another — a slot of overlapping holes, crossing
  pockets, a counterbore as two coaxial cylinders, bores through one point
  — and where the sections of three bodies cross off every edge the result
  has one vertex there, generated from the three faces. Tools may lie flush
  with one another and with the target — stacked pockets, pockets
  overlapping or side by side on a top face, a tool repeated by value — as
  their chain of booleans builds them. Two tools touching along a line
  inside the target are refused as `BooleanReason::TangentContact`, and two
  touching along an edge so that the result would pinch there as
  `InputReason::NonManifold`. An empty
  `tools`, fewer than two `bodies` and a body named twice are refused as
  `BooleanReason::NoTools` and `RepeatedOperand`.
- Python: `Model.cut_many(target, tools)` and `Model.fuse_many(bodies)` run
  the multi-tool booleans with `cancel` and `budget`; their refusals raise
  `OpDegenerateError` with the reason's text.
- `arris_ops::boolean::interferences_many(model, operands, control)` is the
  boolean's decomposition over any number of operands in one build: every
  face pair of two different operands whose boxes overlap, the section
  vertices shared among all of them, with each pair and edge image naming
  the operands it belongs to. With two operands it is `interferences`.
- `arris_math` gains the periodic-parameter toolkit beside `wrap_angle`:
  `wrap_into` (into `[lo, lo + period)`), `wrap_signed`, `wrap_offset`,
  `shift_nearest`, `shift_nearest_uv` and `shift_into_range`, each taking
  the period from the caller, so a period that is not a turn is wrapped
  correctly.
- `arris_geom::Surface::offset(distance)` returns the surface moved along
  its own normal as a surface of the same kind (a plane's parallel plane,
  a coaxial cylinder or cone, a concentric sphere, a torus of the same
  major radius), and `None` for an elliptic cylinder, a NURBS surface, a
  non-finite distance and a radius driven to or through zero.
- `arris_ops::offset_faces(model, body, faces, distance, control)` moves
  chosen faces of a solid along their outward normals by a signed distance
  (positive adds material), the press-pull of a CAD: a pushed top face makes
  the body taller, a pushed hole wall narrows the hole, and every face
  moving is the body's offset. A moved plane, cylinder, cone, sphere or
  torus stays its own kind, its neighbours are extended or trimmed to meet
  it at a sharp edge, and a face tangent to a moved one (a fillet and the
  face beyond it) moves with it. The result is checked at the full level in
  every build, provenance names every moved face, and it is an operand of
  fillet, chamfer and every boolean. `Model.offset_faces` is the same call
  in Python. It refuses, naming the face or edge and leaving the model
  untouched: no faces, a face twice or of another body, a NURBS or
  elliptic-cylinder face, a radius driven through zero, an edge or face that
  would vanish or turn inside out, a vertex that would split, a moved face
  that no longer meets a fixed neighbour, and a result that runs into
  itself. The round join at an outward convex edge is not offered.
- `arris_ops::shell(model, body, openings, thickness, side, control)`
  hollows a solid to a wall of constant thickness: `ShellSide::Inward`
  grows the cavity inside the body, `ShellSide::Outward` grows a skin
  outside it, and the faces listed as `openings` are left open (a box open
  on top, a tube, a cup), or none for a closed void, a body of two shells.
  Two openings that share an edge become one rim, and a wall that is a
  plane, cylinder, cone, sphere or torus stays its own kind, with a filleted
  edge's blend and the face beyond it dragged along. The result is checked
  at the full level in every build, provenance names the inner copy of each
  face after the face it came from, and it is an operand of fillet, chamfer,
  `offset_faces` and every boolean. `Model.shell(body, openings, thickness,
  side="inward")` is the same call in Python. It refuses, naming the
  entity and leaving the model untouched: every face an opening, an opening
  listed twice or of another body, an opening tangent to a wall, every
  refusal of `offset_faces` for the walls (a NURBS or elliptic-cylinder
  face, a radius driven through zero, a face that would vanish, a vertex
  that would split) and a thickness that runs the skin into the outer
  faces. The round join at a concave edge of an inward shell is not offered.

### Breaking

- `arris_mesh::MeshError` gains `NotInBody { face, body }` and
  `WeldMismatch { edge }`: add the arms to an exhaustive `match`.
- A lower crate no longer re-exports the crates beneath it:
  `arris_topo::{arris_geom, arris_math}`, `arris_check::arris_topo`,
  `arris_io::{arris_check, arris_mesh}` and `arris_ops::arris_check` are
  gone. Depend on each crate directly, or use the facade's
  `arris::{math, geom, topo, …}`.
- `arris_ops::Reason` is grouped by the operation that raises it, and each
  group is its own enum, so a match names the operation first:
  `Reason::Input(InputReason)`, `Reason::Sweep(SweepReason)`,
  `Reason::Boolean(BooleanReason)`, `Reason::Blend(BlendReason)` and
  `Reason::Query(QueryReason)`. Messages are unchanged, and the new
  `Reason::name()` returns the leaf's name as it was spelt before (so a
  refusal count keyed on `BlendTooLarge` still reads `BlendTooLarge`).
  The old and the new:

  | Was | Is |
  |---|---|
  | `NonFinite`, `NotPositive`, `ZeroThickness`, `NonManifold`, `NotSolid` | `Reason::Input(InputReason::…)`, the same names |
  | `ProfileCrossesAxis`, `AxisNotInProfilePlane`, `AngleAboveTurn`, `SpindleTorus`, `EllipticRevolve`, `DirectionNotNormal` | `Reason::Sweep(SweepReason::…)`, the same names |
  | `Empty`, `TangentContact`, `BesideSingularity` | `Reason::Boolean(BooleanReason::…)`, the same names |
  | `NoEdges`, `RepeatedEdge`, `EdgeNotInBody`, `TangentChain`, `VertexBlend` | `Reason::Blend(BlendReason::…)`, the same names |
  | `BlendTooLarge` | `Reason::Blend(BlendReason::TooLarge)` |
  | `NotProjectable`, `DegenerateEdge`, `ProjectionCollapses`, `NotPlanar`, `OutOfDomain`, `Singular` | `Reason::Query(QueryReason::…)`, the same names |
- `arris_ops::Reason` gains the group `Reason::Offset(OffsetReason)` —
  `NoFaces`, `RepeatedFace`, `FaceNotInBody`, `Vanishes`, `VertexSplits`,
  `NoExactOffset`, `SurfaceCollapses`, `Gap`, `SelfIntersects` —
  the refusals of `offset_faces`. An exhaustive `match` on `Reason` adds
  its arm.
- `arris_ops::Reason` gains the group `Reason::Shell(ShellReason)` —
  `NoWalls`, `RepeatedOpening`, `OpeningNotInBody`, `OpeningDragged` —
  the refusals of `shell` that are not its walls' offset's. An exhaustive
  `match` on `Reason` adds its arm.
- The boolean decomposition is indexed by operand, not by `a` and `b`:
  `arris_ops::boolean::Interferences { a, b, .. }` becomes
  `Interferences { operands: Vec<Body>, .. }`, `FacePair` gains
  `operands: [usize; 2]` (the two operands its faces belong to, indices into
  `Interferences::operands`), and `EdgeImage::side: usize` becomes
  `operand: usize` with `on: usize`, the operand whose face the edge is
  placed on. Fix: read `interferences.operands[0]` and `[1]` for `a` and `b`,
  `pair.operands` for a pair's sides, and `image.operand == 0` for
  `image.side == 0`. `interferences(model, a, b, control)` keeps its
  signature.
- `arris_ops::BooleanReason` gains `NoTools` and `RepeatedOperand`, the
  refusals of `cut_many` and `fuse_many`. An exhaustive `match` on
  `BooleanReason` adds its arms.
- `arris_ops::boolean::Interferences` gains `bounds: Vec<Aabb>`, each
  operand's box. Fix: a struct literal names it; a reader of the fields is
  unaffected.
- The boolean decomposition records its triple points: `Interferences`
  gains `triple_points: Vec<TriplePoint>` (where a section curve of two
  operands' faces crosses a face of a third), `SectionVertex` gains
  `triple_points: Vec<usize>`, and `VertexSource` gains `TriplePoint`.
  Fix: a struct literal names the new fields; an exhaustive `match` on
  `VertexSource` adds its arm.
- A section edge two pairs of the boolean decomposition share is held
  once: `arris_ops::boolean::SectionEdge` gains `shared:
  Vec<SharedSection>` (the other pairs' blocks that are this edge, each on
  its own face with the edge's pcurve there), and `SharedSection` is added.
  Fix: a struct literal names the new field.
- `arris_ops::Reason` gains the group `Reason::Split(SplitReason)` —
  `NoCrossing`, a split whose plane misses the body or only touches it.
  An exhaustive `match` on `Reason` adds its arm.
- `arris_topo::Role` gains `Role::Split(SplitPart)`, with
  `SplitPart::Cap(PlaneSide)` and `PlaneSide { Positive, Negative }`: what
  a split's cap faces and the section edges and vertices on them are
  generated from. An exhaustive `match` on `Role` adds its arm.

## 0.5.0 — 2026-10-05

- `NurbsSurface::project` finds the nearest point on a free-form surface
  that is thin, collapsed to a pole or ruled: from a patch beside a corner
  the search crossed into a worse basin and returned a local minimum that
  was not the nearest, and a pole found a rounding's width off its row was
  reported with its parameters at the end of the knots. The search now
  descends inside its patch first, and a point on a pole's axis is
  reported on the pole.

- A boolean whose result holds a sliver of a lump far from the origin is no
  longer refused as "the shells do not nest: void is inside no shell": a
  pipe cut from an elliptic prism it grazes, posed 86 from the origin, left
  a lens of 3e-13 whose enclosed volume, integrated about the origin, lost
  its sign to the gaps between fitted edges. The checker now integrates a
  shell's volume about the centre of its own vertices, as `mass_properties`
  already did, and the lens is a lump of its own.

- The STEP reader reads an edge that ends at the seam of a closed B-spline
  curve: a rational degree-14 circle whose first and last poles are one
  point, with the edge running from a vertex on it to that point, was
  refused as "the edge's end is not past its start" because the end vertex
  projects onto the curve's start; the edge now ends at the domain's end.
  Open CASCADE's STEP of a revolve cut by a cylinder, of a prism cut from a
  common and of a hexagon revolved about its edge read back as the same
  solid.

- The intersection of two cones of one radius and half-angle on parallel
  axes no longer returns two isolated touch points that lie on neither the
  other cone nor the section: a ruling parallel to a generator of the other
  cone has its double root at infinity, and the quotient of two roundings
  that stood for it landed inside the region. The two branches are returned
  alone.

- A closed NURBS curve whose first knot span is vanishingly narrow no
  longer reports a plane crossing that is not on the plane: a clamped cubic
  whose second knot was 3.6e-304 jumped from its first control point to its
  second inside that span, and a crossing in it came back at a parameter
  of 9e-16, 0.3 off the surface. `intersect_curve_surface` now solves each
  side of the join of a closed curve alone and finds it at 1e-304.

- A boolean no longer misses where a closed section curve's edge crosses
  the other operand when the edge was cut at the curve's seam: the edge's
  bounding box covered only the part of its range inside the curve's
  domain, so a face it crossed was skipped and the result's hole loop
  crossed its outer loop (the checker's loop-intersection row). A fused
  hexagon-with-a-hole revolve, cut and fused again, was refused as an
  invalid body; `Curve::bounds` of a periodic NURBS now wraps a range that
  runs past its domain.

- A curve that passes a cone's apex or a sphere's pole closer than a 256th
  of its length but farther than the tolerance now has a pcurve on the
  surface: the section of a cone and a cylinder that passed the apex at
  0.0136 failed in the fit ("the normal equations are singular") because
  the angle's swing there was narrower than the sampling that unwraps it.

- `fillet` and `chamfer` build two blends meeting at a corner whose third
  edge stays sharp when the two edges' dihedrals differ (two fillets of a
  slanted prism's vertical and cap edges) or, for chamfers, make unequal
  angles with the third edge. The blends meet along their usual curve, the
  wider one is trimmed by the other's far face, and the third edge ends at
  that trim, as Open CASCADE builds it. A tangent edge between a rounding
  and its ball (a cylinder and a sphere of one radius) is now refused as
  `TangentChain` rather than as an unsupported pair. Refusals you will
  meet: a miter of one convex and one concave blend, and one with a
  plane–cylinder ruling blend, are still `VertexBlend`; a trim that runs
  off its face is `BlendTooLarge`.

- `fillet` and `chamfer` run to a corner where the face across is split by
  another sharp edge, or is met twice: a facet's foot on a chamfered boss,
  a rise under a roof of several planes, a box standing on another's top
  edge. The end is one arc on each face across, with a vertex where it
  crosses the edge between them, or, where the face is met twice, the
  face's one arc with its loop split in two, as Open CASCADE builds it.
  Refusals you will meet: a blend wide enough to run past the edge between
  the faces is `BlendTooLarge`; a fan with an edge of the other
  convexity, and a fillet along the crease where two equal rounds cross,
  are still refused.

- `fillet` and `chamfer` blend an edge that ends at a cusp with both walls on
  one side of the face they share: a crescent's tip, a crescent-shaped pocket,
  the sliver between a line and an arc tangent to it. The stripe runs to the
  cusp and is cut by the next wall, with exact surfaces, as Open CASCADE cuts
  it. Refusals you will meet: an overhang tip, a cusp whose two edges are of
  opposite senses and whose walls lie on either side of the face (Open CASCADE
  caps it with fitted surfaces), a cusp whose next edge is blended too, and a
  wide blend whose cut ends a hair from the cusp's node, stay refused
  (`TangentChain`, or `Unsupported` for the last).

- `fillet` and `chamfer` blend a rim split into arcs: where a hole's or a
  boss's circle is written as two, three or more edges (a file that splits
  its closed edges, or a part cut in halves), naming one arc blends the whole
  ring, one blend face per arc, whether the cylinder's seam is at one of the
  splits or not. The same holds for a cone, a sphere or a torus against a
  coaxial plane, cylinder or cone. Refusals you will meet: a vertex of two
  edges that are not one circle between the same two faces stays
  `VertexBlend`.

- `fillet` and `chamfer` run on through a vertex of four edges where both of
  the blended edge's faces turn tangentially (a chamfered stadium's foot, a
  pin's rim split in half by its cylinder and cone, a wall turning round a
  rounded corner): the blend follows the chain and the two tangent edges are
  cut at the junction. Faces a file writes as tangent to a few `1e-10` now read
  as tangent for a blend within its tolerance, so such walls build and a
  tangent cap reports `TangentChain` rather than another refusal.

- `fillet` and `chamfer` blend an edge that runs into a step: where the
  blended edge meets a corner whose other two edges differ in convexity (a
  low block against a taller one, a rib meeting a shoulder, leaning either
  way), the blend lengthens the corner edge of its own convexity past the
  vertex and ends on the face across, which may be a plane, a cylinder or a
  cone, and likewise at an open arc's ends. The blend's surface stays exact.
  Refusals you will meet: a stretch that would leave its face, or a ball
  that finds no place on either face, is `BlendTooLarge`, as is a ring's
  contact at the axis (a horn or spindle torus).

- `fillet` and `chamfer` blend an edge that ends on a face the blend does not
  meet square: an open arc ending on a plane parallel to its axis and off it,
  or on a cylinder across (a rib's foot against a round or conical boss, a
  twin boss's foot), and a straight edge along a ruling ending on a
  cylinder or a cone. The blend's surface stays exact and its end curve is
  fitted within the edge's tolerance. Refusals you will meet: a chamfer's
  cone ending on a plane parallel to its axis, two crossing cylinders and a
  torus against a cylinder off its axis are `Unsupported` naming the pair;
  a blend that runs out of its face onto the next is `BlendTooLarge`, so
  several parts that cleared the end now meet that.

- `fillet` and `chamfer` follow an outline: naming one edge of a chain of
  lines and arcs that meet tangentially (a slot's rim, a stadium, a D-shaped
  notch) blends the whole chain, open or closed, one blend face per edge,
  and a plane against a cylinder blends along an open arc as well as a
  closed circle, so a hole's rim split in two half circles blends. The
  result matches Open CASCADE's on the committed outlines. Refusals you
  will meet: an edge that is itself a tangent dihedral, and a chain turning
  from convex to concave, are `TangentChain`; a chain reaching a pair no
  blend takes (a torus off its axis, a NURBS face) is `Unsupported` naming
  the pair; a blend that runs out of its face is `BlendTooLarge`.

- `fillet` and `chamfer` blend the circles of a turned part: a cone against a
  plane, a cylinder or another cone (a frustum's rim, a conical boss's base,
  a shoulder between a cone and a cylinder), and a sphere or a torus against
  a coaxial plane, cylinder or cone (a dome on a cylinder, a toroidal bead
  on a disc), open arc or closed circle, in a chain with the lines and arcs
  beside them. A convex blend that ends at a concave corner (a rib's root
  on its plate) now builds. Refusals you will meet: a ball whose contact
  would pass a cone's apex, or whose centre circle is no ring torus, is
  `BlendTooLarge`; a plane meeting a cone obliquely or through its apex,
  two cylinders, and a torus against a cylinder off its axis are
  `Unsupported` naming the pair.

- A Python package, `arris`, over the same kernel: `pip install arris` and,
  in a script, build a body from primitives, sketches (lines, arcs and
  elliptic arcs, with holes) and their extrusions and revolutions; cut, fuse
  and intersect, fillet and chamfer, transform and mirror; read volume,
  area, centroid and inertia and the checker's report; walk a body's
  faces, edges and vertices; tessellate to little-endian mesh bytes (with
  `to_numpy()` when numpy is installed); and write and read STEP (every
  solid of a file its own result or a named refusal, with the product
  structure), STL, OBJ, body bytes and the native format. Every operation
  returns the body and its provenance, takes `cancel=` and `budget=` and
  stops on Ctrl-C leaving the model as it was, and every error is a typed
  exception that names the entities it concerns. A handle carries its model:
  one from another model raises `ForeignHandleError`. Not in the package: a
  PNG renderer, a way to write an assembly, and the kernel's per-corner
  normals.

## 0.4.0 — 2026-10-02

- `step::read` returns the file's product structure beside the flattened
  bodies: `Read::products`, a `ProductTree` of occurrences — each a
  product's name, its placement in its parent (or the refusal of it), the
  indices of the solids it holds in `Read::solids`, and its children.
  Open CASCADE's XCAF assemblies read to their names, nesting and
  placements. A colour a file paints a solid or a face with — plain RGB,
  or one of the eight named colours — comes with the occurrence
  (`Occurrence::colour`) or in `ProductTree::faces`; anything else is
  skipped, never a reason to lose a body.
- `step::write_products` writes an assembly: a `ProductTree` of occurrences over
  a slice of bodies, each product once however many times it is placed
  (occurrences sharing a `Some(product)`), each placement with its
  transformation, names as product names and colours as styled items,
  from the bodies in their products' own frames. Open CASCADE's XCAF
  reader reads it to the same names, placements and colours. It stops
  under a `Control`, and refuses a tree it cannot write with
  `StepError::Tree`.
- `arris_ops::mirror` reflects a body in a plane (`arris_math::Reflection`):
  the image is a new solid with its material inside, checker-clean, and
  every vertex, edge, face, shell and the body is recorded as modified
  from the one it mirrors. It stops under a `Control` like every operation.
  Two refusals to expect: a ball united with a copy of itself turned half
  a turn about its axis (so a body fused with its own mirror in a plane
  through its centre) is refused as a kernel bug where Open CASCADE
  returns the ball, and the STEP reader refuses the torus face of Open
  CASCADE's mirrored ring, whose surface frame is left-handed.
- A consumer that builds topology itself — through the builder's Euler
  operators or `Builder::assemble` — finishes it into a solid with
  `arris_ops::build`, giving each vertex, edge, face, shell and the body
  a key of its own (`BuildKeys`). Every entity of the result is recorded
  as generated from `Role::Consumer` of its key, so provenance chains
  through later operations end at the consumer's own names. Keys need
  not be unique.
- `build` checks the body fully in every build profile, release
  included, and refuses: `OpError::Unkeyed` naming a slot with no key,
  and `OpError::Rejected` for topology the builder refuses, a slot kept
  from another body, or a body the checker rejects (faces that cross, a
  body inside out) with the checker's report. The model is left as it
  was.
- `Provenance::rerooted` renames every role of a record — a primitive's,
  a sweep's, a file's — through a function the consumer gives, so those
  chains can end at the consumer's own keys too, with no change to the
  operations that made them.
- One body and its provenance can leave a model as bytes and enter
  another, in another process or under a later release:
  `arris_io::body::{write, read}`, with `to_json`/`from_json` beside them
  for diffs. A body is written through a fresh model under the writer's
  precision, so the bytes do not depend on the holes in the model it came
  from, and both encodings are deterministic byte for byte.
- A body read from bytes keeps its record. Origins that name entities
  outside the body — a boolean's operands — come back as
  `Imported::foreign`, `Imported::translated` puts the whole record in the
  reader's ids in one pass, and `arris_topo::IdMap::inverse` translates
  the reader's own operands back.
- Every earlier version of body bytes reads and is migrated. A newer
  version (`BodyError::Version`), a tolerance the reading model's
  precision cannot hold (`Precision`, never rescaled), bytes that are not
  body bytes (`Magic`), a truncated or malformed stream (`Decode`) and a
  body the checker rejects (`Rejected`) are typed refusals that leave the
  reader's model as it was. The whole-model native format still refuses
  another version.
- `Provenance` and `IdMap` now have a JSON form, their relations and maps
  written as ordered pairs; the `postcard` encoding is unchanged.
- A running operation can be stopped, on native and on wasm. Every
  operation on a model, and every long query beside one, takes a
  `Control`: a poll the consumer answers from its own flag, buffer or
  clock, and optionally a budget of steps. When either says stop, the call
  returns `Interrupted` in its own error type — with the cause and the
  steps taken — and the model is as it was, ids included. A budget is
  deterministic: the same input and budget stop at the same step on every
  platform and with `parallel` on or off, so an evaluation can be capped
  reproducibly. `Control::NONE` runs to the end. A section of a torus
  against a very thin elliptic cylinder, which takes minutes, now stops
  within milliseconds of the poll turning true. Reading a STEP file stops
  as a whole: the solids already read are dropped. Writers and
  constant-work queries take no `Control`, and the checker runs to the
  end once the work is done.
- The checker no longer rejects a valid face whose hole runs close to the
  rim of a circular boundary: it reported "hole loop lies outside every
  outer loop" for a boolean's correct output, a debug build's guard
  panicked on it, and `build` refused it. Loops are now compared as finely
  as a face's domain is, so a cut, common or fuse of a tilted cylinder or
  disc by a slab or pin, which tripped it, returns its body.

### Breaking

- `arris_io::step::StepError` gains `Tree(TreeError)` and
  `Interrupted(Interrupted)`: a `match` over it needs the two arms.
- `arris_io::step::Read` gains the field `products`: a struct pattern
  needs `products: _` or `..`.
- `arris_topo::builder::GeometryRemap` gains two provided methods,
  `pcurve` and `face` (with the new `FaceRemap`), which `Assembly::of_body`
  calls: an implementation of your own compiles as it is, its defaults
  being the identity.
- `arris_topo::provenance::Role` gains `Consumer(ConsumerKey)`, a
  consumer's own key: a `match` over `Role` needs a `Consumer(_)` arm.
- `arris_ops::OpError` gains `Unkeyed { slot }` and `Rejected(Rejection)`,
  the refusals of the new `arris_ops::build`: a `match` over `OpError`
  needs both arms.
- `arris_geom`'s `intersect_surfaces`, `intersect_curve_surface`,
  `intersect_curves`, `curves_coincide`, `trace_quadrics`, `trace_torus`,
  `pcurve_on`, `pcurve_ending_on`, `fit_curve`, `fit_curve2` and
  `fit_curve_periodic` take a trailing `&mut arris_math::Meter`, the
  counter a caller can stop them through: pass `&mut Meter::default()` to
  run to the end. `GeomError` and `FitError` gain `Interrupted(Interrupted)`:
  a `match` over either needs an arm.
- `arris_ops`'s `cut`, `fuse`, `common`, `interferences`, `extrude`,
  `revolve`, `fillet`, `chamfer`, `transform`, `build`, `primitive_box`,
  `primitive_cylinder` and `measure::mass_properties` take a trailing
  `&arris_ops::Control` (also `arris_math::Control`), the poll and budget
  of steps a caller stops them through: pass `&Control::NONE` to run to
  the end. `OpError` gains `Interrupted(Interrupted)`: a `match` over it
  needs an arm.
- `arris_mesh`'s `tessellate` and `tessellate_with` take a trailing
  `&Control` (`&Control::NONE` runs to the end): a poll or a budget of
  steps stops the mesh, and `MeshError` gains `Interrupted(Interrupted)`.
  `cdt::triangulate_metered` is `cdt::triangulate` under a `Meter`, and
  `CdtError` gains `Interrupted(Interrupted)`: a `match` over any of the
  three needs an arm.
- `arris_io`'s `step::read`, `body::read` and `body::from_json` take a
  trailing `&Control` (`&Control::NONE` runs to the end). A stop is
  `ReadError::Interrupted` or `BodyError::Interrupted`, and the model is
  as it was: `step::read` is one transaction, so an interrupt drops the
  solids already read rather than returning a partial `Read`. Both error
  enums gain the variant: a `match` over either needs an arm.
- `arris` re-exports `Control`, `Stop` and `Interrupted` at its root; its
  documentation shows an operation stopped by a poll over an `AtomicBool`
  and by a budget of steps.

## 0.3.0 — 2026-09-26

- STEP files from other systems are read: `arris_io::step::read` returns,
  for every solid in the file, a body that passes the checker, or a typed
  refusal naming why it was not read. The refusals a real part is most
  likely to hit are fillets between faces outside the blend table, surface
  models (shells that bound no solid), gaps too wide to close without
  sewing, and booleans on B-spline faces.
- A body read from a file carries its provenance: its entities name the
  file entities they stand for, as `Role::File`.
- A point projects onto a B-spline surface, and a curve on one gets its
  pcurve. A closed B-spline surface wraps a parameter past its closed
  direction instead of extrapolating, and reports that closure as its
  period.
- Mass properties are integrated about the body rather than the origin,
  which makes a body far from the origin measure more accurately. The last
  bits of rounding move.

### Breaking

- `arris_topo::provenance::Role` gains `File(FileEntity)`: a `match` over
  `Role` needs a `File(_)` arm.
- `arris_geom::AmbiguousLocus` gains `MedialAxis`: a `match` over it needs
  a `MedialAxis` arm.
- `arris_geom::integrate::inner_step(s)` becomes `surface_grid(s)`, and
  `region_integral(pieces, step, f)` becomes `region_integral(pieces,
  &grid, f)`.

## 0.2.0 — 2026-09-24

- A boolean takes a cone, sphere, torus or elliptic-cylinder face as an
  operand, in any pose. Every pair of analytic surfaces meets: conic
  sections exactly, the rest traced and fitted to a B-spline within the
  faces' tolerance.
- A cut through a cone's apex or a sphere's pole works.
- Faces that touch or overlap within their tolerance are decided the same
  way every time, and the one case that can't be (a pinch) is refused by
  name.
- A boolean with a B-spline face in either operand is still refused, as
  `OpError::Unsupported` naming the face.

### Breaking

- `arris_geom::SurfaceIntersection` loses `Transversal`, `Tangent` and
  `Points` for `Meets { curves, points }` (with `MeetCurve`, `MeetPoint`
  and `MeetKind`): a `match` reads the curves and points of the one
  variant.
- `arris_geom::intersect_surfaces` takes a `within: &Aabb` region: pass the
  box the answer is wanted in.
- New variants in public enums, each needing an arm in an exhaustive
  `match`: `SectionFault`, `BranchEnd`, `GeomError::ThroughSingularity`,
  `VertexSource::Singular`, `Reason::BesideSingularity`,
  `BuildError::Geometry`.
- `MAX_FIT_SPANS` is 4096 (was 1024).

## 0.1.1 — 2026-09-18

- Two boolean fixes: operands that touch away from any vertex, and a piece
  lying within the other operand's tolerance, are now decided correctly.

## 0.1.0 — 2026-09-17

The first release.

- Box and cylinder primitives, rigid transforms, and extrude and revolve of
  a profile of lines, arcs and elliptic arcs.
- Cut, fuse and common over planar and cylindrical faces, with multi-shell
  results.
- Constant-radius fillet and chamfer on plane–plane and plane–cylinder
  edges.
- Cone, sphere and torus faces, checked and measured.
- Tessellation to a chord tolerance, mass properties, plane projection and
  face frames.
- STEP AP214, STL, OBJ and the native format.
- Every operation returns provenance, and every refusal is a typed error.
