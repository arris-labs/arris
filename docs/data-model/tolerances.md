# Tolerance propagation

[Data model](../DATA-MODEL.md#tolerances)

## Boolean edge images, growth and uniform scale

- **Boolean edge images.** Placing a block on another face gives its
  edge a tolerance of at least the receiving face's tolerance. The
  edge also covers its source tolerance and the measured pcurve
  residual. The same maximum is a floor for its endpoint vertices
  (ADR-0113).
- **Growth.** With the uniform scale exception below, an operation never
  emits an entity with a tolerance smaller than that of the input entity
  it was `Modified` from, and it raises a
  tolerance only for a reason it can name: an intersection whose curves
  agree only to `t`, a vertex merged from two points `t` apart — the
  section vertices of a boolean being the connected components of its
  candidate points, two the same when their balls meet, so a vertex's
  spread is the component's and not an accident of the order its points
  were found in (`docs/ARCHITECTURE.md` §Operations) — and a section
  edge whose pcurve is moved to end on such a vertex's own (u, v) on a
  face, where its members lie further apart than the face's tolerance
  and no exact curve meets them all, by the move; and a copy — a
  `transform` or a `mirror` — every vertex and edge above
  `default_tolerance` by `RELATIVE_ROUNDING` of the larger of the body's
  coordinates before and after it, since
  evaluating the moved geometry again rounds every gap at the new scale,
  and a tolerance measured to its gap, as a read one is, would fall short
  of it by a few ulps once the body is moved away from the origin. The
  record of why lives in the operation's tests, not in the entity. A fitted section
  curve is *not* such a reason (ADR-0018, ADR-0022): it lies within
  `SECTION_FIT_FRACTION` of the faces' tolerance of the exact section at
  its own parameter — and so of both surfaces, and of any other fit of
  the same section within twice that — and each pcurve fitted to it
  within that tolerance, so its edge's tube holds the true section and
  the edge carries its faces' tolerance as an edge on a closed-form curve
  does.
- **Uniform scale.** `scale_body` scales each copied tolerance, adds
  image rounding and floors the result at `min_tolerance`. Each edge
  first meets the largest incident face tolerance, then adds the largest
  allowance among its fitted pcurves. Each vertex meets the largest
  incident edge tolerance. A factor of one copies every tolerance as
  stored. The output cap applies to all copied tolerances. When a face's
  proportional tolerance is below the floor or at most the rounding
  allowance, the operation checks its pairs with other analytic faces
  within and across shells. An overlap of coincident interiors at the
  image tolerances that the S5/B1 witness did not find on the source
  pair gives `UnrepresentableScale` with both source faces (ADR-0119).

## STEP read tolerance and healing

- **Read from a file**, tolerances are measured, never taken from the
  file's global uncertainty (ADR-0025 §4). The STEP reader rebuilds every
  pcurve, fitting one at the gap where an edge curve lies off its face's
  surface — the fit's tolerance a search step that may pass the cap, the
  gap its pcurve leaves what the cap judges — and where two pcurves of a loop end apart in (u, v) past L2's
  band it ends them on one point (`pcurve_ending_on`) — the seam's end
  where one is a seam, else the vertex's own (u, v), as a boolean ends a
  section edge. What the file leaves implicit and Arris's face needs is
  rebuilt: an edge running through a pole or an apex is split there, two
  loops each wrapping a period of the surface are joined by a seam along
  an isocurve (an edge split where the seam must meet it), and one such
  loop is joined to the singular point on its face's side, as a
  `VERTEX_LOOP` is. Each edge then carries the largest distance of its
  pcurves' images from its curve — sampled at the checker's samples and
  at the `PCURVE_SAMPLES` a fit is held to, each peak past the default
  climbed to its top between them, since a fitted pcurve strays furthest
  between samples and a finer look, the mesh's, finds it there (and a
  closed edge its curve's own gap), and, where its two faces cross at an
  angle whose `1 / sin θ` is at most `SECTION_GROWTH_LIMIT`, its distance
  from the line their tangent planes meet in — the tube holds where the
  faces meet, `d / sin θ` from a curve `d` off one of them (ADR-0059);
  each vertex the largest distance from its
  point to the curves' ends and the pcurves' images there and the span of
  a degenerate edge's image, each face the default; every value is
  floored at `default_tolerance` and raised to keep the ordering. A gap
  past `READ_GAP_FRACTION` of the part's size, or past `max_tolerance`,
  is past the read cap. With `Heal::Off` it is refused (`Refusal::Gap`).
  Healing, the default, grows the entity's tolerance to it up to
  `HEAL_GAP_FRACTION` of the part's size, which `max_tolerance` does not
  bound, and names every vertex and edge past the read cap in the
  body's `ReadBody::healing` record; past that ceiling it is refused
  (ADR-0058). Healing never moves geometry, and provenance is unchanged
  by it. Its other half turns back the walk of a face that disagrees
  with every neighbour on its shared edges, named in
  `ReadBody::healing.turned` (ADR-0058 §4).

## Precision fields

- **`Precision`** is the model-wide configuration set at `Model::new`:
  `default_tolerance` (what primitives get), `min_tolerance` (the floor no
  entity goes below), `max_tolerance` (an operation that would exceed it
  returns `OpError::Tolerance`, except a new vertex inside an operand
  vertex's tolerance, which may take up to that vertex's: ADR-0076; a body may hold more, which a healed read
  does, ADR-0060), `angular_tolerance` (radians, for
  parallel/tangent decisions), `parametric_tolerance` (how far a pcurve
  may deviate in (u, v) at unit parametric speed; the checker scales it by
  the surface's parametric derivative, so on a cylinder of radius `r` the
  bound in `u` is it over `r`), and `check_samples` (how many parameters the checker samples
  along an edge). Default values are chosen for a model whose features are
  of order 1–1000 units.

## Straight edges, coincident trim touch and tangent rulings

- **Straight edge on a receiving plane.** Entity tolerances supply the
  edge–face coincidence verdict. The angles into the two incident trims
  must have the same sign and each clear `Precision::angular_tolerance`
  to establish a same-side departure (ADR-0095). A circular cylinder can
  supply one of those directions along a straight axial pcurve. At both
  ends, the spatial edge and the pcurve's surface image must lie in the
  plane to coordinate rounding or on the side that trim enters (ADR-0102).
  A convex, inward planar corner can still supply a wall-spanning image
  when its block lies in all three planes to coordinate rounding and
  reaches a crossing of each incident face at both ends of the wall
  (ADR-0103, architecture §Operations).
- **Exterior trim touch on coincident faces.** In the receiving polygon's
  boundary band, an exterior edge–edge hit supplies the outside verdict
  when its parameter on the source edge is in the block's closed range,
  including an equivalent period translate. The test uses the same face
  pair and the recorded hit parameter (ADR-0109, ADR-0110).
- **Tangent ruling of a one-tool cut.** A bounded plane–cylinder contact
  can divide both face arrangements when the tangency holds to coordinate
  rounding and the ruling's ends meet existing section vertices on the
  receiving wall's boundary. The angular tolerance checks the pairing of
  the four kept uses into two material sectors. If the pairs reconnect
  in one lump or cannot be resolved, the cut refuses with
  `TangentContact` naming the two faces (ADR-0101).

## Cylinder ruling section contacts

- **Torus section at a cylinder ruling.** The ruling lies in the plane
  of the torus's extremal circle to coordinate rounding. The pave must
  lie within the larger incident face tolerance of a resolved
  intersection along the ruling. The support derivatives determine
  the order at that node (ADR-0107). A fitted image uses this
  rule when its source edge also bounds the torus in the source shell
  and the cylinder supports agree to coordinate rounding. A common
  block replacing one boundary piece must preserve the written ruling
  to rounding (ADR-0108).
- **Transverse cylinder section at a cylinder ruling.** The ruling's
  distance to the opposite cylinder's axis agrees with its radius to
  coordinate rounding. The positional test uses the larger incident
  face tolerance along the ruling, from the written pave to the closest
  point to that axis. A resolved support derivative gives the bend
  used to order the section at that node (ADR-0111).

## Circular cap blocks beside tangent ends

- **Circular cap block beside a tangent end.** Exact winding at the short
  arc's midpoint between the near side crossing and the tangent pave
  certifies that the block belongs to the cap arrangement. At the tangent
  pave, the contact ruling ends on the straight end trim and the circle
  touches that trim to coordinate rounding. A tangent pave on the seam
  uses the seam's written chart points. With a distinct seam pave, the
  long blocks connect the far crossing to the seam and the seam to the
  tangent pave, where the short and long blocks meet to coordinate
  rounding at one interior point in the written cylinder chart. The cap
  has one loop of straight trims and any circular trims that clear the
  cap wedge. The diagonal of the rectangle spanned by the corner, near
  crossing and tangent point bounds the wedge's reach. A circular trim
  must clear that bound by its edge tolerance and rounding (ADR-0116,
  ADR-0123).
  The restored block's tolerance covers both incident face tolerances
  and the pcurve residuals sampled over its own range. Its endpoints
  inherit this floor. A floor above the model ceiling returns
  `OpError::Tolerance` naming the face that exceeds it.
  When an upper bound on the cap wedge's mean width fits within L4's
  chart clearance, the fuse gives the short straight end trim a
  cylinder pcurve interpolating between the arc's chart endpoints. The
  end trim joins the long circular cap block at the tangent pave. The edge
  and vertex tolerances cover the normal retreat and the interpolation
  residual along the tangent. Only the cap endpoint of the neighboring
  ruling moves to the corner. Its planar pcurve continues to the corner
  over one displacement and its tolerance covers the local residual. A
  separate seam keeps its ordinary section paves (ADR-0116, ADR-0123).

## Cylinder seam and plane contacts

- **Plane crossing beside a cylinder seam.** A straight axial seam with
  two pcurves on the same ruling can lie in a crossing plane's
  tolerance band. When their separation exceeds the coordinate rounding
  bound, the seam and the section have distinct incidences. Nearby hit
  and trim decisions use the certified support geometry and the resulting
  entities carry their ordinary tolerances. A retained strip between the
  seam and an axial section must clear L4 in the assembled face's stored
  loop order. A strip at or below the clearance returns
  `OpError::Internal(Fault::Split(SplitFault::NoInterior { face }))`,
  with `face` naming the operand cylinder wall. The boolean rolls back
  its changes (ADR-0112).
- **Inward bore seam beside a tangent plane.** For an inward-facing
  circular cylinder, the plane's parallelism to the axis and its distance
  at the radius must hold to coordinate rounding, with the axis on the
  plane's material side. The two written pcurves must agree with the
  axial seam's spatial ruling to rounding. When both ends of that straight
  seam lie on the plane's material side beyond projected rounding and the
  allowance for line evaluation, the pave builder suppresses seam–plane
  coincidence before it produces endpoint hits or an edge image. The cap
  sections meet at the rim touches.
  A seam lying in the plane to coordinate rounding follows the ordinary
  hit rules (ADR-0122).

## Circular rims bounding tangent rulings

- **A circular rim at the end of a tangent ruling.** In a binary fuse,
  an unsplit circular cap can classify on the other cylinder's rim.
  The outward cylinder's axis must be parallel to the cap plane at
  the radius to coordinate rounding. The rim must be concentric
  with that cylinder. To rounding, the tangent hit inside the cap
  must be one end of the bounded ruling, and the other end must have
  an existing crossing section vertex on the cap's rim. The trim
  band can give the same rim verdict even when the sample is offset
  from the tangent hit along the cap plane. It supplies the witness
  edge, while the geometric certificate supplies the exterior
  verdict (ADR-0124).
