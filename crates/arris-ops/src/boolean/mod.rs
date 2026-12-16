//! The boolean decomposition (ADR-0004): the pave model as a value.
//!
//! `fuse`, `common` and `cut` are three selections over one
//! decomposition of their two operands, and [`interferences`] is that
//! decomposition made visible — every face pair whose boxes overlap with
//! what its surfaces have in common, every point where an edge of one
//! operand pierces a face of the other, those points merged into section
//! vertices, the paves they put on every edge and every section curve,
//! and the section edges with a pcurve on each face. A boolean that goes
//! wrong is debugged here, at the pave, before any result exists (the
//! `inspect` skill).

mod dump;
mod faces;
mod pave;
pub(crate) mod pieces;
mod result;
mod section;
mod shared;
mod split;

use core::fmt;
use std::collections::BTreeMap;

use arris_geom::{Curve, Curve2, MeetKind, SurfaceIntersection};
use arris_math::{Aabb, Control, Interval, Meter, Point2, Point3};
use arris_topo::{Body, Curve2Id, EdgeId, FaceId, Model, Provenance, Shape, VertexId};

use crate::error::{BooleanReason, OpError, Reason};

pub use section::{Section, section};
pub use split::{Split, split};

/// The curves of `intersection` that meet as `kind`, each with its
/// index among the `Meets` curves: what a section curve's or a contact's
/// index names.
pub(super) fn meet_curves(
    intersection: &SurfaceIntersection,
    kind: MeetKind,
) -> impl Iterator<Item = (usize, &Curve)> {
    intersection
        .curves()
        .iter()
        .enumerate()
        .filter(move |(_, c)| c.kind == kind)
        .map(|(i, c)| (i, &c.curve))
}

/// One face pair whose bounding boxes overlap, with what their surfaces
/// have in common: the pair a boolean has to decide.
#[derive(Debug, Clone, PartialEq)]
pub struct FacePair {
    /// The face of the pair's first operand, `operands[0]`.
    pub a: FaceId,
    /// The face of the second, `operands[1]`.
    pub b: FaceId,
    /// The operands the two faces belong to, indices into
    /// [`Interferences::operands`], the lower first: a pair is always of
    /// two different operands.
    pub operands: [usize; 2],
    /// Their surfaces' intersection. The crossing curves of a `Meets`
    /// pair are the section curves; a `Coincident` pair is decided by the
    /// arrangement of the two faces on one surface — its
    /// [`Interferences::crossings`], [`Interferences::images`] and
    /// [`Interferences::blocks`] — and the touching curves of a `Meets`
    /// by its [`Interferences::contacts`] — the blocks of the tangent
    /// curve interior to both faces — and the curvature rule at each;
    /// neither contributes a section edge. A `Meets` holding both kinds
    /// is read as both, its crossing curves sections and its touching
    /// curves contacts. Crossing points mark the ends of traced section
    /// branches (ADR-0018). Isolated touches guide piece classification
    /// and are checked against the surviving trims (ADR-0089).
    pub intersection: SurfaceIntersection,
}

/// What a hit landed on within the face it pierced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landing {
    /// Strictly inside the face's region in (u, v).
    Interior,
    /// On the face's boundary: within the tolerance of this edge or
    /// vertex of the face, the most specific one — an edge of one
    /// operand crossing an edge of the other, or passing through its
    /// vertex.
    Boundary(Shape),
}

/// One point where an edge of one operand meets a face of the other:
/// the edge's curve against the face's surface, kept when the parameter
/// is in the edge's range and the (u, v) is on the face — or, beside a
/// touch that landed on no vertex, the edge's curve against a section
/// curve of that face and a face of the edge's own (ADR-0016): the same
/// kind of hit, found where the surface alone places it only to a square
/// root of rounding.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeFaceHit {
    /// The edge.
    pub edge: EdgeId,
    /// The face.
    pub face: FaceId,
    /// The edge's parameter, in its range.
    pub t: f64,
    /// The face's (u, v), in the translate of the domain its loops are
    /// written in.
    pub uv: Point2,
    /// The edge's point at `t`.
    pub point: Point3,
    /// `true` when the edge touches the surface here without crossing
    /// it. A touch pierces nothing: it makes no section vertex of its
    /// own; it paves a touching curve of the pair, whose blocks
    /// between touches are the pair's [`Interferences::contacts`]. A
    /// touch that lands on a section vertex the hits and crossings made —
    /// a ruling or a rim circle through the crossing of two ellipses,
    /// where the walls are tangent to each other — passes through that
    /// vertex, so it joins it and paves the edge there. A touch that
    /// lands on none is a verdict on depth alone, the edge within the
    /// tolerance of the surface, and may stand for two crossings far
    /// apart along it: those are found through the section curves and
    /// listed as hits of their own beside it (ADR-0016).
    pub tangent: bool,
    /// Where on the face.
    pub landing: Landing,
    /// The end vertex of the edge the hit lies within the tolerance of,
    /// when it does: a vertex of this operand on a face of the other.
    pub at_vertex: Option<VertexId>,
    /// The section vertex the hit was merged into; `None` for a touch
    /// that landed on none.
    pub vertex: Option<usize>,
}

/// Where a section vertex came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexSource {
    /// Hits or edge–edge crossings merged: at least one of either. A
    /// section crossing may have joined it too.
    Hits,
    /// Two section curves of one crossing pair crossing each other, or
    /// a traced section's branches ending at its singular point, where
    /// no edge of either operand pierces: at least one section crossing,
    /// and no hit but touches landing on it.
    SectionCrossing,
    /// A closed section curve of the pair no hit paves, interior to both
    /// faces: its own point at the start of its domain — parameter zero
    /// for a conic.
    CurveStart {
        /// The pair, an index into [`Interferences::pairs`].
        pair: usize,
        /// Which of the pair's curves.
        curve: usize,
    },
    /// A singular vertex of an operand face — a cone's apex, a sphere's
    /// pole — that a section curve runs through where no edge pierces
    /// (ADR-0021): the seam that ends there only touches the other
    /// surface, or the face has none. No crossing hit, the operand's
    /// vertex in `existing`. Where a seam does pierce, the vertex is that
    /// hit's and its source [`VertexSource::Hits`]; either way the face's
    /// degenerate edge is paved for every section edge that ends there.
    Singular,
    /// A section curve of one pair crossing a face of a third operand
    /// where no edge of any operand pierces (ADR-0050 §5): two
    /// overlapping holes' circles on a plate's top. At least one triple
    /// point, and no hit or section crossing.
    TriplePoint,
}

/// A point of the section, made once and shared: a pave on the edge
/// that pierced (every hit merged into it) and on every section curve it
/// lies on, so the pieces of the two operands meet exactly (ADR-0004).
#[derive(Debug, Clone, PartialEq)]
pub struct SectionVertex {
    /// The point: the first operand vertex it coincides with, else its
    /// first candidate on an operand edge — a hit's, a touch's or a
    /// crossing's, the edge being cut there exactly — else its first
    /// candidate's, in the order of making.
    pub point: Point3,
    /// The largest tolerance of the entities whose hits it merges, plus
    /// the spread of the merged points about `point`
    /// (`docs/DATA-MODEL.md` §Tolerances).
    pub tolerance: f64,
    /// The hits merged into it, ascending indices into
    /// [`Interferences::hits`].
    pub hits: Vec<usize>,
    /// The edge–edge crossings merged into it, ascending indices into
    /// [`Interferences::crossings`].
    pub crossings: Vec<usize>,
    /// The section crossings merged into it, ascending indices into
    /// [`Interferences::section_crossings`].
    pub section_crossings: Vec<usize>,
    /// The triple points merged into it, ascending indices into
    /// [`Interferences::triple_points`].
    pub triple_points: Vec<usize>,
    /// The operand vertices it coincides with — a hit at an edge's end,
    /// or one landing on a vertex of the face — ascending. Usually none.
    pub existing: Vec<VertexId>,
    /// Where it came from.
    pub source: VertexSource,
}

/// A section vertex at a parameter of a curve: on an operand's edge, or
/// on a section curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pave {
    /// The curve's parameter; a periodic one in `[lo, lo + period)` of
    /// its domain — `[0, 2π)` for a conic.
    pub t: f64,
    /// The section vertex, an index into [`Interferences::vertices`].
    pub vertex: usize,
}

/// One curve two faces cross along, with the paves that cut it into
/// blocks and the blocks that survived as section edges.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionCurve {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// Which of the pair's crossing curves: an index into its `Meets`
    /// curves.
    pub index: usize,
    /// The curve, as `intersect_surfaces` gave it.
    pub curve: Curve,
    /// The paves, ascending by `t`.
    pub paves: Vec<Pave>,
    /// The section edges on it, indices into [`Interferences::sections`].
    /// An edge owned by an earlier curve can appear here when the block
    /// reuses both of that edge's face incidences. The edge's range and
    /// pcurves stay in its owning curve's parameter (ADR-0118).
    pub edges: Vec<usize>,
}

/// The crossing pairs that reuse both of a section edge's chart uses.
fn pairs_reusing_section<'a>(
    curves: &'a [SectionCurve],
    edge: usize,
    section: &SectionEdge,
) -> impl Iterator<Item = usize> + 'a {
    // Both faces of another pair can be present only when the edge
    // already gained a shared pcurve.
    let curves = if section.shared.is_empty() {
        &[]
    } else {
        curves
    };
    let owner = section.curve;
    curves
        .iter()
        .enumerate()
        .filter(move |(k, c)| *k != owner && c.edges.contains(&edge))
        .map(|(_, c)| c.pair)
}

/// One point where two section curves of one pair cross
/// each other on both faces: the two curves intersected, kept when the
/// point is inside each face or on its boundary. Two surfaces meet in
/// two curves that cross where they are tangent to each other — the two
/// ellipses of equal cylinders with crossing axes, at `±R` along the
/// axes' common perpendicular — and no edge of either operand marks the
/// point, so the crossing is a section vertex of its own: it paves both
/// curves, and the pieces of both faces meet at it (ADR-0004). A traced
/// pair's fitted branches meet only at its singular points, where they
/// end exactly (ADR-0018): its crossings are those points on both faces,
/// the first branch ending at one against each other end there — against
/// its own other end when one branch leaves the point and comes back —
/// and no two fitted curves are intersected.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionCrossing {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// Which two of the pair's crossing curves, indices into its `Meets`
    /// curves, the lower first; one curve twice for a traced branch whose
    /// two ends are the singular point.
    pub curves: [usize; 2],
    /// The parameter on each of the two curves, a periodic one in
    /// `[lo, lo + period)` of its domain; at a singular point, the end of
    /// each branch there.
    pub t: [f64; 2],
    /// The point, on the first curve; a singular point as the tracer
    /// gave it.
    pub point: Point3,
    /// `true` when the curves touch here without crossing. A touch makes
    /// no vertex and no pave.
    pub tangent: bool,
    /// The section vertex it was merged into; `None` for a touch.
    pub vertex: Option<usize>,
}

/// Where a section curve of a pair of faces of two operands crosses a
/// face of a third operand, on all three faces (ADR-0050 §5). Three
/// surfaces meet in points, and where three faces of three operands meet
/// at one off every operand edge — two overlapping holes' circles on a
/// plate's top, three bores' walls at the point their axes share —
/// nothing else marks it: the point paves the three section curves
/// through it, those of each two of the three faces, so the pieces of all
/// three meet there. Found once, as the curve of the pair of the two
/// lower operands against the face of the highest; a point on an edge of
/// one of the faces is merged with that edge's hit, as any two section
/// vertices within each other's tolerance are.
#[derive(Debug, Clone, PartialEq)]
pub struct TriplePoint {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// Which of the pair's crossing curves, an index into its `Meets`
    /// curves.
    pub curve: usize,
    /// The face of the third operand.
    pub face: FaceId,
    /// The curve's parameter, a periodic one in `[lo, lo + period)` of
    /// its domain.
    pub t: f64,
    /// The point, on the curve.
    pub point: Point3,
    /// The section vertex it was merged into.
    pub vertex: Option<usize>,
}

/// A block of a section curve interior to both faces: what becomes an
/// edge of the result, with its pcurve on each face already fitted.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionEdge {
    /// The curve, an index into [`Interferences::curves`].
    pub curve: usize,
    /// The parameter range on it, between two consecutive paves; on a
    /// periodic curve with one pave, one whole turn from it.
    pub range: Interval,
    /// The section vertex at `range.lo()`.
    pub start: usize,
    /// The section vertex at `range.hi()`.
    pub end: usize,
    /// The larger of the two faces' tolerances, raised to the largest
    /// deviation of either pcurve's image from the curve.
    pub tolerance: f64,
    /// The pcurves on the pair's faces, `a` then `b`, same-parameter
    /// with `range`, each in the translate of the domain that face's
    /// loops are written in, and each ending within half of L2's band of
    /// its vertices' own (u, v) on that face — moved there where the
    /// vertex merged points further apart (`docs/ARCHITECTURE.md`
    /// §Operations).
    pub pcurves: [Curve2; 2],
    /// The blocks of other pairs' section curves that are this edge: each
    /// on a face of its own pair this edge's pair does not hold, with the
    /// edge's pcurve there (ADR-0050, landed with step 5).
    pub shared: Vec<SharedSection>,
}

/// A block of a section curve that is a section edge an earlier pair
/// made: the two pairs hold one face in common, the block runs between
/// the edge's two section vertices, and every point the model checks it
/// at lies within the tolerance of the edge — two tools' walls cut from
/// one face along one curve, a tool repeated by value. The result holds
/// the one edge, on the shared face once and on this pair's other face
/// with this pcurve, so the two sections never lie on one face side by
/// side, which no arrangement orders (ADR-0050, landed with step 5).
#[derive(Debug, Clone, PartialEq)]
pub struct SharedSection {
    /// The pair whose block it is, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// The pair's face the edge is not otherwise on.
    pub face: FaceId,
    /// The edge's pcurve on `face`, same-parameter with the edge's own
    /// curve and range, in the translate of the domain the face's loops
    /// are written in.
    pub pcurve: Curve2,
}

/// A block of a pair's touching curve interior to both faces: where the
/// two faces touch along a curve. The curve is paved by every hit of
/// either face's edges on the other face that lies on it — the touches,
/// which are where the curve leaves one face inside the other — and a
/// block between consecutive paves whose midpoint is inside both faces
/// is a contact; on a closed curve the last block wraps round to the
/// first pave, and a closed curve with none is one block of a whole
/// period. A third operand's boundary can add paves for selection.
/// The public decomposition records the contact separately from its
/// crossing sections. In a one-tool cut an exact bounded ruling can
/// also split the two contacted walls. The boolean applies the curvature
/// rule at the midpoint to decide whether each face piece there would
/// survive. If both survive, their contact can lie between two lumps
/// (ADR-0088). A contact that stays in one lump gives
/// [`crate::BooleanReason::TangentContact`] (ADR-0004).
#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// Which of the pair's touching curves: an index into its `Meets`
    /// curves.
    pub curve: usize,
    /// The parameter range on it, between two consecutive paves.
    pub range: Interval,
    /// The curve's point at the range's midpoint.
    pub point: Point3,
    /// That point's (u, v) on the pair's faces, `a` then `b`, each in
    /// the translate of the domain that face's loops are written in.
    pub uv: [Point2; 2],
}

/// One point where an edge of one face of a `Coincident` pair crosses an
/// edge of the other face on their shared surface: the two curves
/// intersected, kept when both parameters are in range. Such a point is
/// usually also an edge-on-face hit of a neighbouring face and merges
/// into the same section vertex; the pass exists so that a pair whose
/// neighbours are coincident too still gets its vertex.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeEdgeHit {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// The edge of `a`'s face.
    pub a: EdgeId,
    /// Its parameter, in its range.
    pub ta: f64,
    /// The edge of `b`'s face.
    pub b: EdgeId,
    /// Its parameter, in its range.
    pub tb: f64,
    /// The point, on `a`'s edge.
    pub point: Point3,
    /// `true` when the curves touch here without crossing and neither
    /// runs inside the other's face beside the touch. Such a touch makes
    /// no vertex and no pave; one where an edge runs inside the other
    /// face — a rim tangent inside a bar's end edge — is a vertex of
    /// both, recorded as a crossing, and so is a touch of two faces on
    /// opposite sides of one plane, the solids touching at that point.
    pub tangent: bool,
    /// The section vertex it was merged into; `None` for a touch.
    pub vertex: Option<usize>,
}

/// A piece of an edge of one face of a `Coincident` pair lying strictly
/// inside the other face: what splits that face where the two overlap,
/// with its pcurve there (ADR-0004). The same for an edge lying in a face
/// of the other operand that no face of its own is coincident with — a
/// seam on the ruling two parallel walls cross along, which is that
/// block of the section curve — under the pair of the first face that
/// uses it. A straight edge whose two planar trims leave the other plane
/// on the same side contributes no interior image (ADR-0095). The piece
/// is the edge's own — the result uses one edge for both faces — and the
/// pcurve is what the other face's loop uses it with.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeImage {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// The operand the edge belongs to, an index into
    /// [`Interferences::operands`]: one of the pair's two.
    pub operand: usize,
    /// The operand whose face of the pair the edge is placed on: the
    /// pair's other one.
    pub on: usize,
    /// The edge.
    pub edge: EdgeId,
    /// Which piece of the edge between consecutive paves, ascending along
    /// its parameter; `0` is the whole edge when it has none.
    pub index: usize,
    /// The piece's parameter range on the edge's curve.
    pub range: Interval,
    /// The pcurve on the other face, same-parameter with the edge's
    /// curve, in the translate of the domain that face's loops are
    /// written in.
    pub pcurve: Curve2,
    /// The edge's tolerance raised to the receiving face's tolerance and
    /// the pcurve's residual.
    pub tolerance: f64,
}

/// A piece of an edge of `b`'s face that is a piece of an edge of `a`'s
/// face: the same curve within the tolerances, between the same section
/// vertices, on the boundary of both faces. Coincident face pairs and
/// intersecting planar trims with overlapping material can share a block.
/// The result holds it once, as `a`'s piece, and every use of `b`'s piece by
/// a face of `b` is rewritten to `a`'s with a pcurve fitted to `a`'s
/// curve (Open CASCADE's common block, on this representation).
#[derive(Debug, Clone, PartialEq)]
pub struct CommonBlock {
    /// The pair, an index into [`Interferences::pairs`].
    pub pair: usize,
    /// `a`'s edge and the index of its piece.
    pub a: (EdgeId, usize),
    /// `b`'s edge and the index of its piece.
    pub b: (EdgeId, usize),
    /// `true` when `b`'s piece runs against `a`'s parameter.
    pub reversed: bool,
    /// The pcurve of `a`'s piece for every use of `b`'s piece by a face of
    /// `b`, keyed by that use's own pcurve id (a seam's two uses have
    /// two), same-parameter with `a`'s curve and placed in the translate
    /// the use is written in.
    pub pcurves: Vec<(Curve2Id, Curve2)>,
    /// The larger of the two edges' tolerances raised to the pcurves'
    /// residuals.
    pub tolerance: f64,
}

/// The pave model of two bodies (ADR-0004): what [`interferences`]
/// returns. Every list is in a deterministic order — pairs in the
/// operands' face iteration order, hits by `(edge id, t)`, vertices in
/// the order they were first hit — so two runs give the same value and
/// the same `Display`.
#[derive(Debug, Clone, PartialEq)]
pub struct Interferences {
    /// The operands, in the caller's order: [`FacePair::operands`] and
    /// [`EdgeImage::operand`] index into this.
    pub operands: Vec<Body>,
    /// Each operand's box: the union of its faces' boxes, each grown by
    /// the face's tolerance. A point outside an operand's box is outside
    /// the operand, which is what a boolean's classification asks first.
    pub bounds: Vec<Aabb>,
    /// Every face pair of two operands whose boxes overlap and whose
    /// faces' boxes overlap, the lower operand's faces outer, operand
    /// pairs in ascending order.
    pub pairs: Vec<FacePair>,
    /// Every edge-on-face hit: an operand's edges against the faces of
    /// every other, ascending by `(edge id, t)`.
    pub hits: Vec<EdgeFaceHit>,
    /// Every crossing of two section curves of one crossing pair on
    /// both faces, ascending by `(pair, curves, t on the first)`.
    pub section_crossings: Vec<SectionCrossing>,
    /// Every crossing of a section curve of two operands' faces with a
    /// face of a third, on all three faces, ascending by `(pair, curve,
    /// face, t)`.
    pub triple_points: Vec<TriplePoint>,
    /// The section vertices.
    pub vertices: Vec<SectionVertex>,
    /// The paves on every operand edge that has one, ascending by `t`,
    /// one per section vertex — but on a degenerate edge, which has no
    /// curve and is paved in its pcurve's parameter, one for every `u` a
    /// section edge arrives at its vertex with, so a circle through a
    /// pole paves it twice with the one vertex (ADR-0021).
    pub paves: BTreeMap<EdgeId, Vec<Pave>>,
    /// The section curves of every crossing pair, in pair order.
    pub curves: Vec<SectionCurve>,
    /// The section edges, in curve order and then along each curve —
    /// the split order a pair's section edges reach the record in
    /// (ADR-0009, `docs/DATA-MODEL.md` §Provenance).
    pub sections: Vec<SectionEdge>,
    /// The contacts of every pair with a touching curve, in pair order
    /// and then along each curve.
    pub contacts: Vec<Contact>,
    /// Edges of one operand lying in the surface of a face of the other
    /// within their tolerances, subject to a certified separation of
    /// a cylinder seam from a plane crossing (ADR-0112). Where the
    /// face is one of a `Coincident` pair the edge's pieces appear below
    /// as images or common blocks.
    pub coincident: Vec<(EdgeId, FaceId)>,
    /// Every edge–edge crossing of a `Coincident` pair, ascending by
    /// `(a's edge, ta, b's edge, tb)`.
    pub crossings: Vec<EdgeEdgeHit>,
    /// The pieces of each `Coincident` pair's edges that lie inside the
    /// other face, in pair order, `a`'s edges first; then the pieces of
    /// edges that split the interior of a face of the other operand
    /// without a `Coincident` pair, in the order of `coincident`, followed
    /// by any remaining images from section blocks along operand edges.
    pub images: Vec<EdgeImage>,
    /// The pieces of `b`'s edges that are pieces of `a`'s, in pair order.
    pub blocks: Vec<CommonBlock>,
}

/// The pave model of `a` and `b`: the decomposition every boolean of the
/// two is a selection over, computed and returned without building
/// anything (a query: `&Model`, no body, no provenance).
///
/// Guarantees (ADR-0004): every face pair whose boxes overlap has been
/// intersected; every edge of each operand has been intersected with
/// every face of the other whose box it reaches, and a hit is kept
/// exactly when its parameter is in the edge's range and its (u, v) is
/// on the face. Hits within tolerance of one another share a section
/// vertex whose tolerance follows the growth rule. A certified gap
/// between a cylinder seam and a plane crossing preserves their distinct
/// incidences (ADR-0112). Two
/// section curves of one crossing pair that cross each other at a
/// point on both faces make a section vertex there too, merged with any
/// hit at the point by the same rule; a section
/// vertex paves every edge that hit it and every section curve it lies
/// on; a section curve's blocks between consecutive paves are kept when
/// their midpoint is inside both faces. A certified short cap block at
/// a tangent end uses the winding of its straight trims to decide a
/// midpoint in the boundary band (ADR-0116). Each kept block carries a
/// pcurve on each face that is same-parameter with the curve within the
/// edge's tolerance, translated into the copy of the domain the face's
/// loops are written in. A touching curve is paved by the touches —
/// the hits of either face's edges on the other face lying on it — and
/// every block between consecutive paves whose midpoint is inside both
/// faces, the last wrapping round on a closed curve, is a [`Contact`],
/// with no section edge and no pave on any operand edge. For a `Coincident` pair, the two faces' edges
/// have been intersected with one another and every crossing is a
/// section vertex; every edge of either face is paved by every section
/// vertex on it; and each piece of each edge between consecutive paves
/// is an image on the other face when it lies inside it, with a pcurve
/// there, or a common block when it lies along the other face's
/// boundary, with the piece of the other face's edge it coincides with —
/// a piece along the boundary that matches no piece there is
/// [`crate::Fault::CommonBlock`], a kernel bug. The result is
/// deterministic: the same value on every platform.
///
/// Errors: [`OpError::InvalidInput`] when an operand fails the checker
/// (debug builds, and release with `paranoid`); [`OpError::NotFound`]
/// when one does not resolve; [`OpError::Unsupported`] naming the face
/// pair, or the edge and the face, the intersector has no arm for — a
/// NURBS operand, and nothing else: no guard stands before it;
/// [`OpError::Tolerance`] when a section vertex would
/// need a tolerance above the model's maximum; [`OpError::Internal`]
/// for a geometry query that failed on validated input or a section
/// edge crossing a seam without a pave; [`OpError::Interrupted`] when
/// `control` stops the build, with nothing to undo — the model is only
/// read.
///
/// ```
/// use arris_ops::boolean::interferences;
/// use arris_ops::{primitive_box, primitive_cylinder};
/// use arris_topo::Model;
/// use arris_math::{Axis, Control, Point3};
///
/// let mut m = Model::default();
/// let (plate, _) = primitive_box(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), &arris_ops::Control::NONE)?;
/// let axis = Axis::z_at(Point3::new(20.0, 15.0, -1.0));
/// let (hole, _) = primitive_cylinder(&mut m, axis, 4.0, 12.0, &arris_ops::Control::NONE)?;
/// let i = interferences(&m, plate, hole, &Control::NONE)?;
/// // The hole's seam pierces the top and the bottom: two section
/// // circles, each paved once, at the seam's hits.
/// assert_eq!(i.hits.len(), 2);
/// assert_eq!(i.sections.len(), 2);
/// assert!(i.curves.iter().all(|c| c.paves.len() == 1));
/// # Ok::<(), arris_ops::OpError>(())
/// ```
pub fn interferences(
    m: &Model,
    a: Body,
    b: Body,
    control: &Control<'_>,
) -> Result<Interferences, OpError> {
    interferences_many(m, &[a, b], control)
}

/// The pave model of any number of operands: [`interferences`]'s
/// decomposition over every pair of them, one build — every face pair of
/// two different operands whose boxes overlap intersected once, every
/// section vertex made once and shared, whichever operands' entities it
/// lies on (ADR-0050 §1). [`FacePair::operands`] and
/// [`EdgeImage::operand`] index into `operands`, in the caller's order,
/// and the pairs are in ascending operand pairs, `(0, 1)`, `(0, 2)`, …,
/// `(1, 2)`, … With two operands the value is [`interferences`]'s.
///
/// Errors: as [`interferences`], for every operand.
///
/// ```
/// use arris_ops::boolean::interferences_many;
/// use arris_ops::primitive_box;
/// use arris_topo::Model;
/// use arris_math::{Control, Point3};
///
/// let mut m = Model::default();
/// let none = arris_ops::Control::NONE;
/// let (a, _) = primitive_box(&mut m, Point3::origin(), Point3::new(4.0, 4.0, 4.0), &none)?;
/// let (b, _) = primitive_box(&mut m, Point3::new(1.0, 1.0, 1.0), Point3::new(5.0, 5.0, 5.0), &none)?;
/// let (c, _) = primitive_box(&mut m, Point3::new(20.0, 0.0, 0.0), Point3::new(24.0, 4.0, 4.0), &none)?;
/// let i = interferences_many(&m, &[a, b, c], &Control::NONE)?;
/// // `c` is far from both: every pair is of `a` and `b`.
/// assert!(i.pairs.iter().all(|p| p.operands == [0, 1]));
/// # Ok::<(), arris_ops::OpError>(())
/// ```
pub fn interferences_many(
    m: &Model,
    operands: &[Body],
    control: &Control<'_>,
) -> Result<Interferences, OpError> {
    for &body in operands {
        crate::verify_input(m, body)?;
    }
    pave::build(m, operands, &mut Meter::new(control))
}

/// `target` minus `tool`: the boolean difference of two solids whose
/// faces lie on planes and cylinders (`docs/ARCHITECTURE.md`
/// §Operations, ADR-0004).
///
/// Guarantees. The result is a `Solid` that passes the checker; the
/// decomposition is [`interferences`]'s, and the selection is the
/// table's: a piece of the target is kept when it is outside the tool, a
/// piece of the tool when it is inside the target, reversed. Every face
/// is split in its own (u, v) through its pcurves and the section
/// edges', each piece classified by `arris_check::classify_point` at a
/// point strictly inside it. Every entity of the target the operation
/// did not touch keeps its id — a face whose loops changed at all, even
/// only by a split edge, is a new face `Modified` from the old, and so
/// is a re-tolerated vertex and everything at it; a split edge is
/// `Modified` into its surviving pieces; whatever has no piece left is
/// `Deleted`. Every entity of the tool is `Deleted`, and a piece of it
/// that survives is `Generated` from the tool entity it is a piece of —
/// the hole's wall from the tool's wall (`docs/DATA-MODEL.md`
/// §Provenance). A section vertex is `Generated` from the edge and the
/// face of every hit it merges, a section edge from both faces of its
/// pair; the result's body is `Modified` from the target's. The result
/// may be several shells — a tool that splits its target, a cavity the
/// tool leaves inside it — each an outer shell or a void, stored lump by
/// lump (ADR-0006): a result shell is `Modified` from the target's shells
/// it holds pieces of, and a cavity made of the tool's pieces alone is
/// `Generated` from the tool's shell.
/// Tolerances follow the growth rule: a section vertex's is the largest
/// of what it merges plus their spread, a section edge's the larger of
/// its faces' raised to the pcurves' residual, a piece keeps its
/// parent's. The result is deterministic: the same ids on every run and
/// every platform.
///
/// The operands may share entities by id, as a body and one split from it
/// and fused back do: the tool is then decomposed as its copy, so an
/// entity of it the result keeps is `Modified` from the tool's own, and a
/// shared entity the result keeps by id is the target's, untouched
/// (`docs/DATA-MODEL.md` §Provenance). [`fuse`], [`common`], their n-ary
/// forms and the `interference` query read shared operands so;
/// [`interferences`] and [`interferences_many`] decompose the operands as
/// given, and two that share a face fault there (`docs/BACKLOG.md`).
///
/// A face of the target coincident with a face of the tool is the
/// flush case, a named one: the two faces' edges split each other on
/// their shared surface, and a piece of the target's face lying on the
/// tool's is kept exactly when the two effective normals oppose — the
/// tool touching from outside — and dropped when they agree, while the
/// tool's piece is always dropped; a piece of the tool's edge that is
/// a piece of the target's is one edge of the result, the target's
/// (`docs/ARCHITECTURE.md` §Operations, the selection table). A face
/// of the target tangent to a face of the tool along a curve — a plane
/// and a cylinder, or two parallel cylinders, touching along a ruling, a
/// sphere and a cylinder along a circle — is the other named case. A
/// piece whose interior point lies on such a curve is classified by
/// the curvature rule. It lies inside the other operand exactly when
/// its surface's normal curvature across
/// the curve, signed against the other face's outward
/// normal, is below the other surface's. A tool touching from outside
/// along such a curve or at an isolated point, such as a ball at an
/// end disc, leaves the target whole.
/// An outward circular tool wall exactly tangent to a plane of the
/// target can split both walls along a ruling bounded by crossing
/// sections. The cut builds when the ruling's two material sectors
/// belong to separate lumps and reports `TangentContact` when they
/// belong to one lump.
/// When separate result lumps meet at a shared edge or vertex, each
/// shell gets its own copy of that topology (ADR-0090).
///
/// Errors, the model untouched on each: [`OpError::InvalidInput`] and
/// [`OpError::NotFound`] as every operation; [`OpError::Unsupported`]
/// naming the pair for a surface pair or an edge–face pair with no
/// closed form, and for a piece lying on an edge or a vertex of the
/// other operand, or on a face of it that its own face is neither
/// coincident nor tangent with, when no side is established;
/// [`OpError::Degenerate`] with
/// [`crate::BooleanReason::Empty`] when nothing survives (the target inside the
/// tool), [`crate::InputReason::ZeroThickness`] when nothing survives and
/// what was dropped lay on the other operand (two solids touching along
/// a face), [`crate::InputReason::NonManifold`] naming the source entities
/// when a shared edge or vertex, including copies inherited from an
/// operand, would leave one lump touching itself, or a shell would gain
/// coincident vertices, [`crate::BooleanReason::TangentContact`] when two faces of
/// one lump retain a curve contact or an isolated
/// contact away from shared topology (a cavity tangent to a wall), or
/// a section edge is tangent to a loop edge at a vertex (ADR-0088,
/// ADR-0089);
/// [`OpError::Tolerance`] when a section vertex or edge would exceed the
/// model's maximum; [`OpError::Internal`] for a kernel bug the operation
/// caught — an arrangement that is not a subdivision, a point that
/// could not be classified, the builder refusing the assembly;
/// [`OpError::Interrupted`] when `control`'s poll answers `true` or its
/// budget of steps is spent: the model is as it was, ids included. The
/// same operands and budget stop at the same step on every platform and
/// with `parallel` on or off (ADR-0030).
///
/// ```
/// use arris_ops::{cut, primitive_box, primitive_cylinder};
/// use arris_ops::measure::mass_properties;
/// use arris_topo::Model;
/// use arris_math::{Axis, Control, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let (plate, _) = primitive_box(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), &arris_ops::Control::NONE)?;
/// let axis = Axis::z_at(Point3::new(20.0, 15.0, -1.0));
/// let (hole, _) = primitive_cylinder(&mut m, axis, 4.0, 12.0, &arris_ops::Control::NONE)?;
/// let (plate_with_hole, provenance) = cut(&mut m, plate, hole, &Control::NONE)?;
/// assert_eq!(m.faces(plate_with_hole)?.len(), 7);
/// let volume = mass_properties(&m, plate_with_hole, &arris_ops::Control::NONE)?.volume;
/// assert!((volume - (12000.0 - PI * 16.0 * 10.0)).abs() < 1e-9 * 12000.0);
/// // The four side faces are kept: not a word about them in the record.
/// assert_eq!(provenance.outputs().len(), 10);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cut(
    m: &mut Model,
    target: Body,
    tool: Body,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    cut_many(m, target, &[tool], control)
}

/// `target` minus every one of `tools`, in one decomposition: the
/// boolean difference of a solid and several, whose faces lie on planes
/// and cylinders (ADR-0050).
///
/// Guarantees. For transverse and flush intersections the result has
/// the volume, area and counts of a chain of two-operand cuts,
/// but made by one General Fuse (ADR-0004) over the target and every
/// tool, so every section vertex is made once and shared, every face is
/// split once by every section on it, and each piece is classified
/// against every other operand whose box holds a point of it and kept by
/// the selection table: a piece of the target outside every tool, a piece
/// of a tool inside the target and outside every other tool, reversed.
/// The exact tangent-ruling subdivision described by [`cut`] applies
/// to a one-tool cut. With several tools, tangent contact uses the
/// surviving-face rule.
/// Every entity of the target no tool touched keeps its id. The
/// provenance is one record naming each tool: the result's body is
/// `Modified` from the target's; every entity of every tool is `Deleted`
/// and a piece of it that survives is `Generated` from the tool entity it
/// is a piece of; a section edge is `Generated` from both faces of its
/// pair, a triple point from its three. The ids are a function of the order of `tools` (split order,
/// ADR-0009); the geometry is not. A tool that misses the target is
/// `Deleted` whole and changes nothing else. `cut(m, t, tool)` is
/// `cut_many(m, t, &[tool])`.
///
/// The tools may overlap one another as they may the target: a tool's
/// section with another tool is a section of the one decomposition, a
/// piece of a tool inside another tool is dropped as the chain drops it,
/// and where the sections of three operands' faces cross off every edge
/// — two overlapping holes' circles on a plate's top — the triple point
/// is one vertex all three sections end at, `Generated` from the three
/// faces. Two tools' faces coincident with each other inside the target
/// are kept once, from the earlier tool. A piece lying on faces of two
/// other operands at once — two tools flush with each other on the
/// target's face, tools tangent to each other — is
/// [`OpError::Unsupported`], naming the piece's face and one of them.
///
/// Errors, the model untouched on each: as [`cut`]'s, and
/// [`crate::BooleanReason::NoTools`] for an empty `tools`,
/// [`crate::BooleanReason::RepeatedOperand`] for a body twice among the
/// target and the tools, naming it.
///
/// ```
/// use arris_ops::{cut_many, primitive_box, primitive_cylinder};
/// use arris_ops::measure::mass_properties;
/// use arris_topo::Model;
/// use arris_math::{Axis, Control, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let none = Control::NONE;
/// let (plate, _) = primitive_box(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), &none)?;
/// let mut holes = Vec::new();
/// for x in [10.0, 20.0, 30.0] {
///     let axis = Axis::z_at(Point3::new(x, 15.0, -1.0));
///     holes.push(primitive_cylinder(&mut m, axis, 3.0, 12.0, &none)?.0);
/// }
/// let (plate_with_holes, provenance) = cut_many(&mut m, plate, &holes, &none)?;
/// assert_eq!(m.faces(plate_with_holes)?.len(), 6 + 3);
/// let volume = mass_properties(&m, plate_with_holes, &none)?.volume;
/// assert!((volume - (12000.0 - 3.0 * PI * 9.0 * 10.0)).abs() < 1e-9 * 12000.0);
/// // Every tool is in the record: its entities deleted, its wall generated.
/// assert!(holes.iter().all(|h| provenance.is_deleted(arris_topo::Shape::new(h.id, arris_topo::Orientation::Forward))));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cut_many(
    m: &mut Model,
    target: Body,
    tools: &[Body],
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    if tools.is_empty() {
        return Err(refusal(target, BooleanReason::NoTools));
    }
    let operands: Vec<Body> = core::iter::once(target)
        .chain(tools.iter().copied())
        .collect();
    many(m, &operands, result::Op::Cut, control)
}

/// `a` ∪ `b` ∪ …: the boolean union of any number of solids in one
/// decomposition (ADR-0050).
///
/// Guarantees. [`fuse`]'s, over every operand at once: the solid the
/// chain of two-operand fuses gives, made by one General Fuse, a piece of
/// each operand kept when it is outside every other, in the operand's
/// own orientation; entities reused from every operand, whatever the
/// operation did not touch keeping its id; the result's body `Modified`
/// from every operand's and each result shell from the operand shells its
/// pieces came from, operands that do not meet being lumps of one solid.
/// `fuse(m, a, b)` is `fuse_many(m, &[a, b])`. The ids are a function of
/// the order of `bodies`; the geometry is not.
///
/// The operands may overlap one another in any way [`cut_many`]'s tools
/// may, three of them meeting at triple points; a piece lying on faces of
/// two other operands at once is [`OpError::Unsupported`], as there.
///
/// Errors, the model untouched on each: as [`fuse`]'s, and
/// [`crate::BooleanReason::NoTools`] for fewer than two bodies,
/// [`crate::BooleanReason::RepeatedOperand`] for a body twice.
///
/// ```
/// use arris_ops::{fuse_many, primitive_box, primitive_cylinder};
/// use arris_ops::measure::mass_properties;
/// use arris_topo::Model;
/// use arris_math::{Axis, Control, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let none = Control::NONE;
/// let (plate, _) = primitive_box(&mut m, Point3::origin(), Point3::new(60.0, 30.0, 10.0), &none)?;
/// let mut bodies = vec![plate];
/// for x in [15.0, 45.0] {
///     let axis = Axis::z_at(Point3::new(x, 15.0, 5.0));
///     bodies.push(primitive_cylinder(&mut m, axis, 4.0, 15.0, &none)?.0);
/// }
/// let (plate_with_bosses, _) = fuse_many(&mut m, &bodies, &none)?;
/// assert_eq!(m.faces(plate_with_bosses)?.len(), 6 + 2 * 2);
/// let volume = mass_properties(&m, plate_with_bosses, &none)?.volume;
/// assert!((volume - (18000.0 + 2.0 * PI * 16.0 * 10.0)).abs() < 1e-9 * 18000.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn fuse_many(
    m: &mut Model,
    bodies: &[Body],
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    if bodies.len() < 2 {
        return Err(match bodies.first() {
            Some(&body) => refusal(body, BooleanReason::NoTools),
            None => OpError::Degenerate {
                entities: Vec::new(),
                reason: Reason::Boolean(BooleanReason::NoTools),
            },
        });
    }
    many(m, bodies, result::Op::Fuse, control)
}

/// The refusal of a boolean over `operands` that names a body twice, and
/// otherwise the boolean itself.
fn many(
    m: &mut Model,
    operands: &[Body],
    op: result::Op,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    for (k, body) in operands.iter().enumerate() {
        if operands[..k].iter().any(|b| b.id == body.id) {
            return Err(refusal(*body, BooleanReason::RepeatedOperand));
        }
    }
    for &body in operands {
        crate::verify_solid(m, body)?;
    }
    m.transaction(|m| {
        let apart = shared::apart(m, operands, control)?;
        let mut meter = Meter::new(control);
        let made = if op == result::Op::Cut && apart.operands.len() == 2 {
            pave::build_cut(m, &apart.operands, &mut meter)
                .and_then(|(i, contacts)| result::cut(m, &i, &contacts, &mut meter))
        } else {
            pave::build(m, &apart.operands, &mut meter)
                .and_then(|i| result::boolean(m, &i, op, &mut meter))
        }
        .and_then(|(body, made)| Ok((body, apart.restore(m, body, made)?)));
        let (body, made) = made.map_err(|e| apart.error(e))?;
        apart.discard(m, body, operands)?;
        Ok((body, made))
    })
}

/// `body` named by a boolean's refusal.
fn refusal(body: Body, reason: BooleanReason) -> OpError {
    OpError::Degenerate {
        entities: vec![Shape::new(body.id, body.orientation)],
        reason: Reason::Boolean(reason),
    }
}

/// `a` ∪ `b`: the boolean union of two solids whose faces lie on planes
/// and cylinders (`docs/ARCHITECTURE.md` §Operations, ADR-0004).
///
/// Guarantees. The result is a `Solid` that passes the checker; the
/// decomposition is [`interferences`]'s, and the selection is the
/// table's: a piece of either operand is kept when it is outside the
/// other, in the operand's own orientation. Every face is split in its
/// own (u, v) through its pcurves and the section edges', each piece
/// classified by `arris_check::classify_point` at a point strictly
/// inside it. Entities are reused from both operands: whatever the
/// operation did not touch keeps its id — a face whose loops changed at
/// all, even only by a split edge, is a new face `Modified` from the
/// old, and so is a re-tolerated vertex and everything at it; a split
/// edge is `Modified` into its surviving pieces; whatever has no piece
/// left is `Deleted`. A section vertex is `Generated` from the edge and
/// the face of every hit it merges, a section edge from both faces of
/// its pair; the result's body is `Modified` from both operands', and
/// each result shell from the operand shells its pieces came from — two
/// disjoint operands are two lumps of one solid (ADR-0006,
/// `docs/DATA-MODEL.md` §Provenance). A supported tangent contact along a
/// curve or at an isolated point between separate lumps preserves both.
/// Each shell gets its own copy of any shared edge or vertex at the
/// contact (ADR-0088, ADR-0089, ADR-0090). Such a contact within one lump,
/// including contact through copies inherited from an operand, gives
/// [`crate::InputReason::NonManifold`]. A curve contact interior to both
/// faces, or an isolated touch away from shared topology in one lump,
/// gives [`crate::BooleanReason::TangentContact`].
/// A join that covers the contact can build. Tolerances follow
/// the growth rule, as [`cut`]. Two faces on one surface are the flush
/// case: a piece of `a`'s face lying on `b`'s is kept, once and in `a`'s
/// orientation, exactly when the two effective normals agree, and
/// `Modified` from `a`'s face and `Generated` from `b`'s; when they
/// oppose — the operands touching along the face — both pieces vanish;
/// an edge piece the two operands share is one edge of the result,
/// `a`'s. The result is deterministic: the same ids on every run and
/// every platform.
///
/// Errors, the model untouched on each: as [`cut`]'s.
///
/// ```
/// use arris_ops::{fuse, primitive_box, primitive_cylinder};
/// use arris_ops::measure::mass_properties;
/// use arris_topo::Model;
/// use arris_math::{Axis, Control, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let (plate, _) = primitive_box(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), &arris_ops::Control::NONE)?;
/// let axis = Axis::z_at(Point3::new(20.0, 15.0, 5.0));
/// let (boss, _) = primitive_cylinder(&mut m, axis, 4.0, 15.0, &arris_ops::Control::NONE)?;
/// let (plate_with_boss, provenance) = fuse(&mut m, plate, boss, &Control::NONE)?;
/// // The boss's wall crosses the top face; its bottom cap is swallowed.
/// assert_eq!(m.faces(plate_with_boss)?.len(), 8);
/// let volume = mass_properties(&m, plate_with_boss, &arris_ops::Control::NONE)?.volume;
/// assert!((volume - (12000.0 + PI * 16.0 * 10.0)).abs() < 1e-9 * 12000.0);
/// // The plate's four sides and bottom and the boss's top cap are kept:
/// // not a word about them in the record.
/// assert_eq!(provenance.outputs().len(), 7);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn fuse(
    m: &mut Model,
    a: Body,
    b: Body,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    fuse_many(m, &[a, b], control)
}

/// `a` ∩ `b`: the boolean intersection of two solids whose faces lie on
/// planes and cylinders (`docs/ARCHITECTURE.md` §Operations,
/// ADR-0004).
///
/// Guarantees. As [`fuse`], with the other selection: a piece of either
/// operand is kept when it is inside the other, in the operand's own
/// orientation, and a piece of `a`'s face lying on a coincident face of
/// `b` is kept once, from `a`, when the normals agree. Entities are
/// reused from both operands and the provenance is written the same
/// way; the result's body is `Modified` from both operands', and each
/// result shell from the operand shells its pieces came from.
///
/// Errors, the model untouched on each: as [`cut`]'s, with
/// [`crate::BooleanReason::Empty`] where two operands share no material,
/// including solids that meet only at an isolated touch, and
/// [`crate::InputReason::ZeroThickness`]
/// where they share only a face.
///
/// ```
/// use arris_ops::{common, primitive_box};
/// use arris_ops::measure::mass_properties;
/// use arris_topo::Model;
/// use arris_math::{Control, Point3};
///
/// let mut m = Model::default();
/// let (a, _) = primitive_box(&mut m, Point3::new(-1.0, -1.0, -1.0), Point3::new(1.0, 1.0, 1.0), &arris_ops::Control::NONE)?;
/// let (b, _) = primitive_box(&mut m, Point3::origin(), Point3::new(2.0, 2.0, 2.0), &arris_ops::Control::NONE)?;
/// let (unit_cube, _) = common(&mut m, a, b, &Control::NONE)?;
/// assert_eq!(m.faces(unit_cube)?.len(), 6);
/// assert!((mass_properties(&m, unit_cube, &arris_ops::Control::NONE)?.volume - 1.0).abs() < 1e-12);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn common(
    m: &mut Model,
    a: Body,
    b: Body,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    crate::verify_solid(m, a)?;
    crate::verify_solid(m, b)?;
    m.transaction(|m| {
        let apart = shared::apart(m, &[a, b], control)?;
        let mut meter = Meter::new(control);
        let made = pave::build(m, &apart.operands, &mut meter)
            .and_then(|i| result::boolean(m, &i, result::Op::Common, &mut meter))
            .and_then(|(body, made)| Ok((body, apart.restore(m, body, made)?)));
        let (body, made) = made.map_err(|e| apart.error(e))?;
        apart.discard(m, body, &[a, b])?;
        Ok((body, made))
    })
}

/// What [`common_probe`] found: the pave model, and the common built from
/// it.
pub(crate) struct Probe {
    /// A tangent block on a cylinder trim, outside the interior contacts.
    pub(crate) boundary_ruling: bool,
    /// The decomposition the common was selected over.
    pub(crate) interferences: Interferences,
    /// The common and, per operand, whether it lies wholly inside the other
    /// (`[a in b, b in a]`), or why there is none: `Empty` and
    /// `ZeroThickness` are the touching cases.
    pub(crate) common: Result<(Body, [bool; 2]), OpError>,
}

/// `a` ∩ `b` on `m` for the interference query (ADR-0055): [`common`]'s
/// build, with the pave model kept and each operand's containment read
/// from the selection (no piece of its boundary outside the other). The
/// caller passes a scratch copy of the model; the result body is left in
/// it. An error of the decomposition is returned as `Err`; a
/// `Degenerate` refusal of the selection is in [`Probe::common`], beside the model it was built on.
pub(crate) fn common_probe(
    m: &mut Model,
    a: Body,
    b: Body,
    control: &Control<'_>,
) -> Result<Probe, OpError> {
    crate::verify_solid(m, a)?;
    crate::verify_solid(m, b)?;
    // The caller's model is a scratch copy and the record is not kept, so
    // the copy `apart` appends needs no transaction, no restore and no
    // discard (the probe's pave model names it, and the scratch model is
    // dropped with it); an error still names the caller's entities.
    let apart = shared::apart(m, &[a, b], control)?;
    let mut meter = Meter::new(control);
    let (i, boundary_ruling) =
        pave::build_probe(m, &apart.operands, &mut meter).map_err(|e| apart.error(e))?;
    let common = match result::boolean_each_witnessed(m, &i, &[result::Op::Common], &mut meter)
        .map_err(|e| apart.error(e))
    {
        Ok(mut made) => {
            let (body, _, outside) =
                made.pop()
                    .ok_or(OpError::Internal(crate::Fault::Invariant {
                        what: "one result for one selection",
                    }))?;
            Ok((body, [!outside[0], !outside[1]]))
        }
        Err(e @ OpError::Degenerate { .. }) => Err(e),
        Err(e) => return Err(e),
    };
    Ok(Probe {
        boundary_ruling,
        interferences: i,
        common,
    })
}
