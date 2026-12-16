//! The boolean's result (ADR-0004): every face of both operands split
//! into pieces, each piece classified at a point inside it against the
//! other operand and kept or dropped by the selection table — a piece
//! lying on a coincident face of the other operand by the two normals —
//! the survivors grouped into shells by the edges they share and ordered
//! into lumps (ADR-0006), assembled through `Builder::assemble` with every
//! untouched entity kept by id, and the provenance written from the pieces
//! as they are made.

use std::collections::{BTreeMap, BTreeSet};

use arris_check::domain::FaceDomain;
use arris_check::{
    Classification, Classifier, ClassifyError, TouchingFacePairError, coincident_vertices,
    first_touching_face_pair_metered, lumps,
};
use arris_geom::{
    Curve, GeomError, GeomKind, MeetKind, Surface, SurfaceIntersection, curves_coincide,
};
use arris_math::{
    Aabb, DisjointSets, Frame, Interval, Meter, Point2, Point3, Precision, RELATIVE_ROUNDING,
    Tolerance, Vec3, is_negligible, real,
};
use arris_topo::builder::Builder;
use arris_topo::entity::BodyKind;
use arris_topo::{
    Body, Curve2Id, CurveId, EdgeId, EntityId, Face as FaceHandle, FaceId, Model, Origin,
    Provenance, Shape, ShellId, VertexId,
};

use super::pave::{
    BridgeRuling, CutContacts, bridge_rulings, narrow_tangent_cap, projected_origin_rounding,
    same_contact_point, tangent_plane_distance,
};
use super::pieces::{Alias, DirectionSource, EdgeOnFace, FacePiece, SplitFace, split_face};
use super::{EdgeImage, Interferences, Landing, VertexSource, meet_curves, pairs_reusing_section};
use crate::error::{BooleanReason, Fault, InputReason, OpError, Reason, SplitFault};
use crate::pass::pass;
use crate::rebuild::{
    self, ERef, Kept, NewSection, NewVertex, PieceUse, Plan, Policy, SubEdge, VRef, forward,
};

/// Which selection over the decomposition: one table, three
/// operations (`docs/ARCHITECTURE.md` §Operations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Op {
    /// Keep what is outside the other operand.
    Fuse,
    /// Keep what is inside the other operand.
    Common,
    /// Keep the target outside the tool and the tool inside the target,
    /// reversed.
    Cut,
}

/// What the selection table does with a piece (ADR-0050 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Selection {
    /// The piece is not in the result.
    Drop,
    /// The piece is kept in its operand's own orientation.
    Keep,
    /// The piece is kept with its orientation reversed: a tool's wall
    /// facing into the cavity.
    KeepReversed,
}

impl Selection {
    /// `Some(reversed)` for a kept piece, `None` for a dropped one.
    fn flip(self) -> Option<bool> {
        match self {
            Selection::Drop => None,
            Selection::Keep => Some(false),
            Selection::KeepReversed => Some(true),
        }
    }
}

impl Op {
    /// What happens to a piece of operand `side` given which operands it
    /// lies inside, `inside[j]` for operand `j` (`docs/ARCHITECTURE.md`
    /// §Operations, the selection table, ADR-0050 §4): operand 0 is a
    /// cut's target, every other a tool. A fuse keeps what is inside no
    /// other operand; a common what is inside every other; a cut keeps
    /// the target outside every tool, and a tool inside the target and
    /// outside every other tool, reversed. `inside[side]` is never read.
    fn select(self, side: usize, inside: &[bool]) -> Selection {
        let others = || {
            inside
                .iter()
                .enumerate()
                .filter(move |&(j, _)| j != side)
                .map(|(_, &i)| i)
        };
        match self {
            Op::Fuse if !others().any(|i| i) => Selection::Keep,
            Op::Common if others().all(|i| i) => Selection::Keep,
            Op::Cut if side == 0 && !others().any(|i| i) => Selection::Keep,
            Op::Cut if side > 0 && inside[0] && !others().skip(1).any(|i| i) => {
                Selection::KeepReversed
            }
            Op::Fuse | Op::Common | Op::Cut => Selection::Drop,
        }
    }

    /// The operation the coincident row reads between operands `side`
    /// and `other`: a cut's tools are taken away as their union, so two
    /// of them meet by the fuse's row.
    fn between(self, side: usize, other: usize) -> Op {
        match self {
            Op::Cut if side > 0 && other > 0 => Op::Fuse,
            op => op,
        }
    }

    /// Whether a piece of operand `side` kept from a coincident face of
    /// `other` lies inside `other`, as [`Op::select`] reads it: the
    /// table's coincident row keeps it when a fuse's normals agree
    /// (outside), a common's agree (inside) and a cut's oppose (outside)
    /// — two tools of a cut by the fuse's ([`Op::between`]).
    fn inside_when_kept_on(self, side: usize, other: usize, agree: bool) -> bool {
        match self.between(side, other) {
            Op::Fuse => !agree,
            Op::Common | Op::Cut => agree,
        }
    }

    /// Whether a point lies in the result, given which operands it lies
    /// inside: in any for a fuse, in every one for a common, in the
    /// target and in no tool for a cut.
    fn contains(self, inside: &[bool]) -> bool {
        match self {
            Op::Fuse => inside.iter().any(|&i| i),
            Op::Common => inside.iter().all(|&i| i),
            Op::Cut => inside.first() == Some(&true) && !inside.iter().skip(1).any(|&i| i),
        }
    }

    /// The coincident row for a piece of operand `side` lying on faces of
    /// several other operands at once (ADR-0050, landed with step 5),
    /// `flush` naming each with whether its effective normal agrees with
    /// the piece's, `inside` every other operand as classified: read on
    /// the face's two sides. Ahead of the piece — the side its normal
    /// points to — it lies outside its own operand and inside each flush
    /// operand whose normal opposes; behind it, the reverse; every other
    /// operand is the same on both sides. The result has a boundary there
    /// exactly when it holds one side and not the other, and holds it
    /// once, from the lowest of the flush operands: `Some(flip)` for that
    /// piece, reversed when the material is ahead of it, `None` for every
    /// other. With one flush operand it is the coincident row
    /// [`Op::select_on`] reads.
    fn select_flush(self, side: usize, inside: &[bool], flush: &[(usize, bool)]) -> Option<bool> {
        if flush.iter().any(|&(other, _)| other < side) {
            return None;
        }
        let (mut ahead, mut behind) = (inside.to_vec(), inside.to_vec());
        ahead[side] = false;
        behind[side] = true;
        for &(other, agree) in flush {
            ahead[other] = !agree;
            behind[other] = agree;
        }
        let held = self.contains(&ahead);
        (held != self.contains(&behind)).then_some(held)
    }

    /// Whether a piece of operand `side` lying on a coincident face of
    /// operand `other` survives, given whether the two effective normals
    /// agree: once, from the lower of the two, when they agree in `fuse`
    /// and `common` and when they oppose in `cut`; never from the higher
    /// (the selection table's coincident row). Two tools of a cut read
    /// the fuse's row ([`Op::between`]).
    fn select_on(self, side: usize, other: usize, agree: bool) -> bool {
        side < other
            && match self.between(side, other) {
                Op::Fuse | Op::Common => agree,
                Op::Cut => !agree,
            }
    }

    fn policy(self, side: usize) -> Policy {
        match (self, side) {
            (Op::Cut, 1..) => Policy::Regenerate,
            _ => Policy::Reuse,
        }
    }
}

/// A piece classified `On` something of the other operand its own face
/// is neither coincident nor tangent with — an edge, a vertex, a face of
/// a crossing pair — that the transversal rule cannot decide either,
/// or a tangent pair the curvature rule cannot decide, its two
/// curvatures equal: the pair the kernel has no recipe for, named.
fn unsupported(m: &Model, face: FaceId, on: Shape) -> OpError {
    let kind = |s: Shape| -> GeomKind {
        match s.id {
            EntityId::Face(f) => m
                .face(f)
                .ok()
                .and_then(|f| m.surface(f.surface()).ok())
                .map_or(GeomKind::Point, |s| GeomKind::Surface(s.kind())),
            EntityId::Edge(e) => m
                .edge(e)
                .ok()
                .and_then(|e| e.curve())
                .and_then(|(c, _)| m.curve(c).ok())
                .map_or(GeomKind::Point, |c| GeomKind::Curve(c.kind())),
            EntityId::Vertex(_) | EntityId::Shell(_) | EntityId::Body(_) => GeomKind::Point,
        }
    };
    let a = forward(face);
    OpError::Unsupported {
        a: (kind(a), a),
        b: (kind(on), on),
    }
}

/// A piece of `face` that `body`'s classifier could not classify. A ray
/// meets every surface the kernel has, a NURBS one included
/// (`arris_check::classify_point`); were it to reach a pair without a
/// form, the first NURBS face of `body` in the classifier's order is the
/// one it met on every direction it does not abandon, so that face is the
/// one the error is about: the pair is named as the unsupported one it
/// is, the NURBS cycle's (ADR-0026 §5), never an internal fault. Anything
/// else the classifier reports is one.
pub(super) fn classify_fault(m: &Model, face: FaceId, body: Body, e: ClassifyError) -> OpError {
    if let ClassifyError::Geometry(GeomError::Unsupported { .. }) = e {
        let nurbs = m.closure(body).ok().and_then(|c| {
            c.faces.into_iter().find(|&g| {
                m.face(g)
                    .and_then(|g| m.surface(g.surface()))
                    .is_ok_and(|s| matches!(s, Surface::Nurbs(_)))
            })
        });
        if let Some(g) = nurbs {
            return unsupported(m, face, forward(g));
        }
    }
    OpError::Internal(Fault::Classify(e))
}

/// A contact both of whose pieces survive: the two faces of the pair, as
/// their operands use them. Two lumps touching along it where the faces'
/// kept pieces lie in shells of different lumps, a lump touching itself —
/// the refusal `TangentContact` — where they do not (ADR-0088).
struct Slit {
    /// The two faces, for the refusal that names them.
    faces: [Shape; 2],
    /// The same two faces' ids.
    ids: [FaceId; 2],
}

/// Two kept pieces that may retain an isolated touch within one lump.
struct PointContact {
    pieces: [usize; 2],
    point: Point3,
}

/// The selected pieces grouped into shells, ready for assembly and the
/// isolated-contact check on the resulting face trims.
struct Selected {
    shells: Vec<Vec<usize>>,
    lump_of: Vec<usize>,
    plan: Plan,
    point_contacts: Vec<PointContact>,
}

/// The whole build, over the pave model.
struct Build<'m> {
    m: &'m Model,
    precision: Precision,
    i: &'m Interferences,
    op: Op,
    written_direction: Option<(FaceId, usize)>,
    bodies: Vec<Body>,
    /// Each operand's vertices, ascending.
    vertices: Vec<Vec<VertexId>>,
    /// Each operand's edges, in iteration order.
    edges: Vec<Vec<EdgeId>>,
    /// Each operand's faces with their uses, in iteration order.
    faces: Vec<Vec<FaceHandle>>,
    /// The source shell of each operand face.
    shell_of: Vec<BTreeMap<FaceId, ShellId>>,
    curve_ids: Vec<CurveId>,
    section_pcurves: Vec<[Curve2Id; 2]>,
    /// Per section edge, the pcurve of each of its shared uses, in the
    /// order of [`SectionEdge::shared`](super::SectionEdge::shared).
    shared_pcurves: Vec<Vec<Curve2Id>>,
    /// Per image, its pcurve on the face it lies in.
    image_pcurves: Vec<Curve2Id>,
    /// Per common block, the pcurve for each use of `b`'s piece, keyed
    /// by the use's own pcurve.
    block_pcurves: Vec<Vec<(Curve2Id, Curve2Id)>>,
    /// The vertex each section vertex is realised as.
    vref_of: Vec<VRef>,
    /// Operand vertices whose tolerance a section vertex raised.
    retolerated: BTreeMap<VertexId, f64>,
    /// Operand vertices merged into a section vertex that another
    /// operand vertex represents.
    merged_into: BTreeMap<VertexId, usize>,
    sub_edges: BTreeMap<EdgeId, Vec<SubEdge>>,
    touched: BTreeSet<EdgeId>,
    /// Every use of a piece of `b`'s edge that is a common block,
    /// rewritten to `a`'s piece.
    alias_uses: BTreeMap<(ERef, Curve2Id), Alias>,
    /// The representative of each common-block alias or bridge section.
    alias_of: BTreeMap<ERef, ERef>,
    /// Sections represented by an operand seam at an inherited contact.
    bridge_rulings: BTreeMap<usize, BridgeRuling>,
    /// Edge pieces whose tolerance an image or a common block raised.
    edge_tolerance: BTreeMap<ERef, f64>,
    kept: Vec<Kept>,
    /// Per operand face, whether it was untouched and which of `kept` are
    /// its pieces.
    face_pieces: BTreeMap<FaceId, (bool, Vec<usize>)>,
    /// The contacts both of whose pieces survive: where two result faces
    /// touch along a curve interior to both ([`Build::contacts`]), decided
    /// once the kept pieces are grouped into shells ([`Build::shells`]).
    slits: Vec<Slit>,
    /// Tangent rulings split into candidate edges in a binary cut, by
    /// edge reference and the corresponding contact's index.
    cut_contacts: &'m CutContacts,
    /// `true` once a piece lying on the other operand was dropped: what
    /// distinguishes a result with no thickness from one with no
    /// material.
    dropped_on: bool,
    /// Per operand, whether a piece of its boundary lies outside the
    /// others (not inside, not flush with agreeing normals): what tells an
    /// operand wholly inside the rest from one that is not.
    outside: Vec<bool>,
}

fn non_manifold(entities: impl IntoIterator<Item = Shape>) -> OpError {
    OpError::Degenerate {
        entities: entities
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        reason: Reason::Input(InputReason::NonManifold),
    }
}

impl<'m> Build<'m> {
    fn side_of_vertex(&self, v: VertexId) -> usize {
        self.vertices
            .iter()
            .position(|own| own.binary_search(&v).is_ok())
            .unwrap_or(self.vertices.len() - 1)
    }

    /// The vertex an operand vertex is realised as: itself, or the one
    /// standing for the section vertex it was merged into.
    fn vref_of_operand(&self, v: VertexId) -> VRef {
        match self.merged_into.get(&v) {
            Some(&k) => self.vref_of[k],
            None => VRef::Existing(v),
        }
    }

    /// Every section vertex as a vertex of the result: its own, or the
    /// operand vertex it coincides with — one of a `Reuse` operand where
    /// there is a choice — re-tolerated when the merge grew past the
    /// stored tolerance.
    fn realise_vertices(&mut self) -> Result<(), OpError> {
        for v in &self.i.vertices {
            if v.existing.is_empty() {
                self.vref_of.push(VRef::Section(self.vref_of.len()));
                continue;
            }
            let rep = v
                .existing
                .iter()
                .copied()
                .find(|&x| self.op.policy(self.side_of_vertex(x)) == Policy::Reuse)
                .or_else(|| v.existing.first().copied())
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a section vertex's existing operand vertices",
                }))?;
            let stored = self.m.vertex(rep)?.tolerance();
            if v.tolerance > stored {
                self.retolerated.insert(rep, v.tolerance);
            }
            let k = self.vref_of.len();
            for &x in &v.existing {
                if x != rep {
                    self.merged_into.insert(x, k);
                }
            }
            self.vref_of.push(VRef::Existing(rep));
        }
        Ok(())
    }

    /// Every operand edge cut at its paves, its ends the vertices they
    /// are realised as; an edge with a pave, a re-tolerated end or an end
    /// merged into another operand's vertex is touched.
    ///
    /// The pieces are made **in split order** (ADR-0009,
    /// `docs/DATA-MODEL.md` §Provenance): ascending along the edge's own
    /// curve from its range's start — the paves come ascending by `t`
    /// ([`Interferences::paves`]) and a closed edge's range is one
    /// interval across the seam — and `index` is that order, which
    /// [`rebuild::write_provenance`] lists the images in.
    fn sub_edges(&mut self) -> Result<(), OpError> {
        for side in 0..self.edges.len() {
            for &e in &self.edges[side] {
                let edge = *self.m.edge(e)?;
                let ends = [edge.start(), edge.end()].map(|v| self.vref_of_operand(v));
                let mut params = vec![edge.range().lo()];
                let mut vrefs = vec![ends[0]];
                let mut touched = ends
                    != [VRef::Existing(edge.start()), VRef::Existing(edge.end())]
                    || self.retolerated.contains_key(&edge.start())
                    || self.retolerated.contains_key(&edge.end());
                if let Some(paves) = self.i.paves.get(&e) {
                    for p in paves {
                        params.push(p.t);
                        vrefs.push(self.vref_of[p.vertex]);
                        touched = true;
                    }
                }
                params.push(edge.range().hi());
                vrefs.push(ends[1]);
                let mut subs = Vec::with_capacity(params.len() - 1);
                for k in 0..params.len() - 1 {
                    let (lo, hi) = (params[k], params[k + 1]);
                    let empty =
                        || OpError::Internal(Fault::Split(SplitFault::EmptySubEdge { edge: e }));
                    if hi.partial_cmp(&lo) != Some(core::cmp::Ordering::Greater) {
                        return Err(empty());
                    }
                    subs.push(SubEdge {
                        range: Interval::new(lo, hi).map_err(|_| empty())?,
                        start: vrefs[k],
                        end: vrefs[k + 1],
                    });
                }
                self.sub_edges.insert(e, subs);
                if touched {
                    self.touched.insert(e);
                }
            }
        }
        Ok(())
    }

    /// The common blocks as aliases: every use of `b`'s piece rewritten
    /// to `a`'s, `b`'s edge touched, `a`'s piece raised to the block's
    /// tolerance.
    fn aliases(&mut self) {
        for (k, b) in self.i.blocks.iter().enumerate() {
            let source = ERef::Sub {
                edge: b.b.0,
                index: b.b.1,
            };
            let target = ERef::Sub {
                edge: b.a.0,
                index: b.a.1,
            };
            let Some(sub) = self.sub_edges.get(&b.a.0).and_then(|subs| subs.get(b.a.1)) else {
                continue;
            };
            let (range, start, end) = (sub.range, sub.start, sub.end);
            self.alias_of.insert(source, target);
            self.touched.insert(b.b.0);
            for &(own, pcurve) in &self.block_pcurves[k] {
                self.alias_uses.insert(
                    (source, own),
                    Alias {
                        edge: target,
                        range,
                        reversed: b.reversed,
                        start,
                        end,
                        pcurve,
                    },
                );
            }
            let t = self.edge_tolerance.entry(target).or_insert(0.0);
            *t = t.max(b.tolerance);
        }
        for (&section, ruling) in &self.bridge_rulings {
            let image = &self.i.images[ruling.image];
            let seam = ERef::Sub {
                edge: image.edge,
                index: image.index,
            };
            self.alias_of.insert(ERef::Section(section), seam);
            let tolerance = self.edge_tolerance.entry(seam).or_insert(0.0);
            *tolerance = tolerance.max(ruling.tolerance);
        }
    }

    /// The images' and common blocks' tolerances applied: an edge piece
    /// raised above its edge's stored tolerance touches the edge, and an
    /// operand vertex at its end below it is re-tolerated, which touches
    /// every edge at that vertex (every vertex ≥ its edges).
    fn raise_tolerances(&mut self) -> Result<(), OpError> {
        for im in &self.i.images {
            let r = ERef::Sub {
                edge: im.edge,
                index: im.index,
            };
            let t = self.edge_tolerance.entry(r).or_insert(0.0);
            *t = t.max(im.tolerance);
        }
        let raised: Vec<(ERef, f64)> = self.edge_tolerance.iter().map(|(r, t)| (*r, *t)).collect();
        for (r, tolerance) in raised {
            let ERef::Sub { edge, index } = r else {
                continue;
            };
            let stored = self.m.edge(edge)?.tolerance();
            if tolerance <= stored {
                continue;
            }
            self.touched.insert(edge);
            let Some(sub) = self.sub_edges.get(&edge).and_then(|s| s.get(index)) else {
                continue;
            };
            for end in [sub.start, sub.end] {
                let VRef::Existing(v) = end else {
                    continue;
                };
                let stored = self.m.vertex(v)?.tolerance();
                let current = self.retolerated.get(&v).copied().unwrap_or(stored);
                if tolerance > current {
                    self.retolerated.insert(v, tolerance);
                }
            }
        }
        let mut touched = Vec::new();
        for (e, subs) in &self.sub_edges {
            let at_retolerated = subs.iter().any(|s| {
                [s.start, s.end]
                    .iter()
                    .any(|v| matches!(v, VRef::Existing(id) if self.retolerated.contains_key(id)))
            });
            if at_retolerated {
                touched.push(*e);
            }
        }
        self.touched.extend(touched);
        Ok(())
    }

    /// The section edges and the images as each face sees them.
    fn edges_by_face(&self) -> Result<BTreeMap<FaceId, Vec<EdgeOnFace>>, OpError> {
        let mut on: BTreeMap<FaceId, Vec<EdgeOnFace>> = BTreeMap::new();
        for (k, s) in self.i.sections.iter().enumerate() {
            let curve = &self.i.curves[s.curve];
            let pair = &self.i.pairs[curve.pair];
            let spline = matches!(curve.curve, Curve::Nurbs(_));
            for (side, face, other) in [(0, pair.a, pair.b), (1, pair.b, pair.a)] {
                let (edge, range, start, end) = if let Some(ruling) = self.bridge_rulings.get(&k) {
                    if side != ruling.section_side {
                        // The receiving wall already has the seam's image.
                        continue;
                    }
                    let image = &self.i.images[ruling.image];
                    let sub = &self.sub_edges[&image.edge][image.index];
                    (
                        ERef::Sub {
                            edge: image.edge,
                            index: image.index,
                        },
                        sub.range,
                        sub.start,
                        sub.end,
                    )
                } else {
                    (
                        ERef::Section(k),
                        s.range,
                        self.vref_of[s.start],
                        self.vref_of[s.end],
                    )
                };
                let direction_source = if self.written_direction == Some((face, k)) {
                    DirectionSource::Written
                } else if spline
                    && matches!(
                        self.m.surface(self.m.face(face)?.surface())?,
                        Surface::Cone { .. }
                    )
                    && matches!(
                        self.m.surface(self.m.face(other)?.surface())?,
                        Surface::Plane { .. }
                    )
                {
                    DirectionSource::ConePlaneConic
                } else {
                    DirectionSource::Spatial
                };
                on.entry(face).or_default().push(EdgeOnFace {
                    edge,
                    range,
                    start,
                    end,
                    pcurve: self.section_pcurves[k][side],
                    other,
                    ruling_support: spline.then_some(other),
                    direction_source,
                });
            }
            for (u, &pcurve) in s.shared.iter().zip(&self.shared_pcurves[k]) {
                let held = &self.i.pairs[u.pair];
                let other = if held.a == u.face { held.b } else { held.a };
                on.entry(u.face).or_default().push(EdgeOnFace {
                    edge: ERef::Section(k),
                    range: s.range,
                    start: self.vref_of[s.start],
                    end: self.vref_of[s.end],
                    pcurve,
                    other,
                    ruling_support: spline.then_some(other),
                    direction_source: DirectionSource::Spatial,
                });
            }
        }
        let face_of = |im: &EdgeImage| {
            let pair = &self.i.pairs[im.pair];
            if im.on == pair.operands[1] {
                (pair.b, pair.a)
            } else {
                (pair.a, pair.b)
            }
        };
        let imaged: BTreeSet<(FaceId, ERef)> = self
            .i
            .images
            .iter()
            .map(|im| {
                let r = ERef::Sub {
                    edge: im.edge,
                    index: im.index,
                };
                (face_of(im).0, r)
            })
            .collect();
        for (k, im) in self.i.images.iter().enumerate() {
            let (face, other) = face_of(im);
            let own = ERef::Sub {
                edge: im.edge,
                index: im.index,
            };
            // A piece that is a common block of another operand's piece
            // whose own image lies on this face too — two tools' edges
            // along one line of a third operand's face, flush with both —
            // is that piece there, held once (ADR-0050, landed with step 5).
            if self
                .alias_of
                .get(&own)
                .is_some_and(|&target| imaged.contains(&(face, target)))
            {
                continue;
            }
            let Some(sub) = self.sub_edges.get(&im.edge).and_then(|s| s.get(im.index)) else {
                continue;
            };
            on.entry(face).or_default().push(EdgeOnFace {
                edge: ERef::Sub {
                    edge: im.edge,
                    index: im.index,
                },
                range: sub.range,
                start: sub.start,
                end: sub.end,
                pcurve: self.image_pcurves[k],
                other,
                ruling_support: self.image_ruling_support(im, face, other)?,
                direction_source: DirectionSource::Spatial,
            });
        }
        Ok(on)
    }

    /// A fitted edge between a cylinder and a torus remains their
    /// intersection when imaged on a coincident cylinder. Read the
    /// other use in the source shell, since the model also indexes
    /// faces from earlier operations.
    fn image_ruling_support(
        &self,
        im: &EdgeImage,
        face: FaceId,
        other: FaceId,
    ) -> Result<Option<FaceId>, OpError> {
        let (
            Surface::Cylinder {
                frame: a,
                radius: ra,
            },
            Surface::Cylinder {
                frame: b,
                radius: rb,
            },
        ) = (
            self.m.surface(self.m.face(face)?.surface())?,
            self.m.surface(self.m.face(other)?.surface())?,
        )
        else {
            return Ok(None);
        };
        let Some((curve, _)) = self.m.edge(im.edge)?.curve() else {
            return Ok(None);
        };
        if !matches!(self.m.curve(curve)?, Curve::Nurbs(_))
            || !is_negligible(ra - rb, ra.max(*rb))
            || !is_negligible(a.z().cross(&b.z()).norm(), 1.0)
        {
            return Ok(None);
        }
        // Pairing uses entity tolerances. Transferring a direction needs
        // the same cylinder support to coordinate rounding.
        let offset = b.origin() - a.origin();
        for n in [a.x().into_inner(), a.y().into_inner()] {
            let rounding = RELATIVE_ROUNDING * (n.abs().dot(&offset.abs()) + ra.max(*rb))
                + projected_origin_rounding(n, a.origin(), b.origin());
            if !rounding.is_finite() || n.dot(&offset).abs() > rounding {
                return Ok(None);
            }
        }
        let pair = &self.i.pairs[im.pair];
        let side = if im.on == pair.operands[1] {
            pair.operands[0]
        } else {
            pair.operands[1]
        };
        let shells = &self.shell_of[side];
        let Some(shell) = shells.get(&other) else {
            return Ok(None);
        };
        for u in self.m.edge_uses(im.edge)? {
            if u.face != other
                && shells.get(&u.face) == Some(shell)
                && matches!(
                    self.m.surface(self.m.face(u.face)?.surface())?,
                    Surface::Torus { .. }
                )
            {
                return Ok(Some(u.face));
            }
        }
        Ok(None)
    }

    /// The face of another operand that `on` names, when face `f` of
    /// operand `side` makes a pair with it whose intersection `is`
    /// accepts.
    fn partner(
        &self,
        side: usize,
        f: FaceId,
        on: Shape,
        is: fn(&SurfaceIntersection) -> bool,
    ) -> Option<FaceHandle> {
        let EntityId::Face(g) = on.id else {
            return None;
        };
        let paired = self
            .i
            .pairs
            .iter()
            .any(|p| is(&p.intersection) && ((p.a == f && p.b == g) || (p.a == g && p.b == f)));
        if !paired {
            return None;
        }
        (0..self.faces.len())
            .filter(|&o| o != side)
            .find_map(|o| self.faces[o].iter().copied().find(|h| h.id == g))
    }

    /// The face of the other operand that `on` names, when face `f` of
    /// operand `side` is coincident with it.
    fn coincident_partner(&self, side: usize, f: FaceId, on: Shape) -> Option<FaceHandle> {
        self.partner(side, f, on, |i| *i == SurfaceIntersection::Coincident)
    }

    /// Isolated surface contact with the face or boundary reported by the
    /// classifier. A point on a pole or seam names its topology first.
    fn point_partner(&self, face: FaceId, on: Shape) -> bool {
        self.i.pairs.iter().any(|pair| {
            let other = if pair.a == face {
                pair.b
            } else if pair.b == face {
                pair.a
            } else {
                return false;
            };
            if !pair
                .intersection
                .points()
                .iter()
                .any(|p| p.kind == MeetKind::Touch)
            {
                return false;
            }
            let Ok(other_face) = self.m.face(other) else {
                return false;
            };
            let edges = other_face.loops().iter().flat_map(|l| l.coedges());
            match on.id {
                EntityId::Face(id) => id == other,
                EntityId::Edge(id) => edges.into_iter().any(|c| c.edge() == id),
                EntityId::Vertex(id) => edges.into_iter().any(|c| {
                    self.m
                        .edge(c.edge())
                        .is_ok_and(|e| e.start() == id || e.end() == id)
                }),
                EntityId::Shell(_) | EntityId::Body(_) => false,
            }
        })
    }

    /// A clear classifier verdict after an initial sample at a point
    /// contact. Every retry is on the same piece and is charged to the
    /// operation. A sample on an entity or an undecided ray has no side.
    fn retry_side(
        &self,
        face: FaceId,
        piece: &FacePiece,
        other: usize,
        classifier: &Classifier<'_>,
        meter: &mut Meter<'_>,
    ) -> Result<Option<bool>, OpError> {
        let range = |edge| match edge {
            ERef::Sub { edge, index } => Some(self.sub_edges.get(&edge)?.get(index)?.range),
            ERef::Section(k) => Some(self.i.sections.get(k)?.range),
        };
        for point in piece.retry_points(self.m, face, range)? {
            meter.tick()?;
            match classifier.classify(point) {
                Ok(Classification::Inside) => return Ok(Some(true)),
                Ok(Classification::Outside) => return Ok(Some(false)),
                Ok(Classification::On(_)) | Err(ClassifyError::Undecided { .. }) => {}
                Err(e) => return Err(classify_fault(self.m, face, self.bodies[other], e)),
            }
        }
        Ok(None)
    }

    /// The face of the other operand that `on` names, when face `f` of
    /// operand `side` is tangent to it.
    /// `on` may also be a seam of that face, which the face lies on both
    /// sides of: a cylinder lying on a plane by its seam. Or a vertex of
    /// that face lying on a curve the two touch along, within the
    /// vertex's tolerance: the end of a contact, where a cylinder's seam
    /// lying on a plane meets its rim ([`Self::touch_ending_at`]).
    fn tangent_partner(&self, side: usize, f: FaceId, on: Shape) -> Option<FaceHandle> {
        let touches = |i: &SurfaceIntersection| meet_curves(i, MeetKind::Touch).next().is_some();
        if let EntityId::Vertex(v) = on.id {
            return self.touch_ending_at(side, f, v);
        }
        let EntityId::Edge(e) = on.id else {
            return self.partner(side, f, on, touches);
        };
        (0..self.faces.len())
            .filter(|&o| o != side)
            .flat_map(|o| self.faces[o].iter().copied())
            .find(|h| {
                let uses = self.m.face(h.id).map_or(0, |g| {
                    g.loops()
                        .iter()
                        .flat_map(|l| l.coedges())
                        .filter(|c| c.edge() == e)
                        .count()
                });
                uses == 2
                    && self.i.pairs.iter().any(|p| {
                        touches(&p.intersection)
                            && ((p.a == f && p.b == h.id) || (p.a == h.id && p.b == f))
                    })
            })
    }

    /// The first face of an operand other than `side`, in operand and
    /// face order, that vertex `v` bounds and that face `f` touches along
    /// a curve passing within `v`'s tolerance of it. A point strictly
    /// inside a piece of `f` crosses no face of the other operand, which
    /// would have cut the piece there, so a piece whose interior point is
    /// such a vertex lies on one side of that operand beside it, as it
    /// does beside the rest of the contact.
    fn touch_ending_at(&self, side: usize, f: FaceId, v: VertexId) -> Option<FaceHandle> {
        let vertex = self.m.vertex(v).ok()?;
        let (point, tolerance) = (vertex.point(), vertex.tolerance());
        let bounds = |h: FaceId| {
            self.m.face(h).is_ok_and(|g| {
                g.loops().iter().flat_map(|l| l.coedges()).any(|c| {
                    self.m
                        .edge(c.edge())
                        .is_ok_and(|e| e.start() == v || e.end() == v)
                })
            })
        };
        let through = |h: FaceId| {
            self.i
                .pairs
                .iter()
                .filter(|p| (p.a == f && p.b == h) || (p.a == h && p.b == f))
                .flat_map(|p| meet_curves(&p.intersection, MeetKind::Touch))
                .any(|(_, c)| c.project(point).is_ok_and(|on| on.distance <= tolerance))
        };
        (0..self.faces.len())
            .filter(|&o| o != side)
            .flat_map(|o| self.faces[o].iter().copied())
            .find(|h| through(h.id) && bounds(h.id))
    }

    /// ADR-0148. At an interior point of a shared straight trim, both
    /// outward cylinder patches bend away from the plane. The plate
    /// locally lies outside on both sides of the ruling.
    fn exterior_at_split_ruling(
        &self,
        plate: FaceHandle,
        point: Point3,
        other: usize,
        on: Shape,
    ) -> Result<bool, OpError> {
        let EntityId::Edge(id) = on.id else {
            return Ok(false);
        };
        if self.op != Op::Common || self.bodies.len() != 2 {
            return Ok(false);
        }
        let Surface::Plane { frame: plane } = self.surface_of(plate)? else {
            return Ok(false);
        };
        let edge = self.m.edge(id)?;
        let Some((curve, range)) = edge.curve() else {
            return Ok(false);
        };
        let line = self.m.curve(curve)?;
        if !matches!(line, Curve::Line { .. }) {
            return Ok(false);
        }
        let Ok(hit) = line.project(point) else {
            return Ok(false);
        };
        if hit.t <= range.lo()
            || hit.t >= range.hi()
            || !same_contact_point(point, line.point(hit.t), hit.t.abs())
        {
            return Ok(false);
        }
        for v in [edge.start(), edge.end()] {
            let vertex = self.m.vertex(v)?;
            if (point - vertex.point()).norm() <= vertex.tolerance() {
                return Ok(false);
            }
        }
        let [a, b] = self.m.edge_uses(id)? else {
            return Ok(false);
        };
        if a.face == b.face {
            return Ok(false);
        }
        for usage in [a, b] {
            let Some(wall) = self.faces[other]
                .iter()
                .copied()
                .find(|f| f.id == usage.face)
            else {
                return Ok(false);
            };
            let surface = self.surface_of(wall)?;
            let Surface::Cylinder { frame, radius } = surface else {
                return Ok(false);
            };
            let Some(distance) = tangent_plane_distance(plane, frame, *radius) else {
                return Ok(false);
            };
            if wall.orientation.is_reversed()
                || distance * plate.orientation.sign() <= 0.0
                || self.contact_tangent(plate.id, wall.id, point).is_none()
            {
                return Ok(false);
            }
            let Some(coedge) = self
                .m
                .face(wall.id)?
                .loops()
                .get(usage.loop_index)
                .and_then(|l| l.coedges().get(usage.coedge_index))
            else {
                return Ok(false);
            };
            let pc = self.m.curve2(coedge.pcurve())?;
            if !matches!(pc, arris_geom::Curve2::Line { direction, .. } if direction.x == 0.0) {
                return Ok(false);
            }
            // Both maps are affine. Check the written trim against the
            // spatial edge and the plane's unique tangent ruling.
            for t in [range.lo(), range.hi()] {
                let p = line.point(t);
                let uv = pc.point(t);
                let axis = frame.origin() + frame.z().into_inner() * uv.y;
                let tangent = axis - plane.z().into_inner() * distance;
                let scale = frame.origin().coords.norm() + radius + t.abs();
                if !same_contact_point(p, surface.point(uv.x, uv.y), scale)
                    || !same_contact_point(p, tangent, scale)
                {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// An unsplit circular cap can sample the end of a tangent ruling on
    /// a cylinder's ordinary rim (ADR-0124). The tangent plane lies
    /// outside the outward cylinder, so keep the cap in a binary fuse.
    fn exterior_at_tangent_rim(
        &self,
        cap: FaceHandle,
        piece: &FacePiece,
        other: usize,
        on: Shape,
        meter: &mut Meter<'_>,
    ) -> Result<bool, OpError> {
        let EntityId::Edge(rim) = on.id else {
            return Ok(false);
        };
        if self.op != Op::Fuse || self.bodies.len() != 2 {
            return Ok(false);
        }
        let (Surface::Plane { frame: plane }, [ring]) =
            (self.surface_of(cap)?, self.m.face(cap.id)?.loops())
        else {
            return Ok(false);
        };
        let [coedge] = ring.coedges() else {
            return Ok(false);
        };
        let cap_rim = coedge.edge();
        let [piece_ring] = piece.loops.as_slice() else {
            return Ok(false);
        };
        if !piece_ring
            .iter()
            .all(|u| matches!(u.edge, ERef::Sub { edge, .. } if edge == cap_rim))
        {
            return Ok(false);
        }
        let Some((cap_curve, _)) = self.m.edge(cap_rim)?.curve() else {
            return Ok(false);
        };
        let Some((rim_curve, _)) = self.m.edge(rim)?.curve() else {
            return Ok(false);
        };
        let (
            Curve::Circle { .. },
            Curve::Circle {
                frame: rim_frame,
                radius: rim_radius,
            },
        ) = (self.m.curve(cap_curve)?, self.m.curve(rim_curve)?)
        else {
            return Ok(false);
        };

        let rim_uses = self.m.edge_uses(rim)?;
        for contact in &self.i.contacts {
            meter.tick()?;
            let Some(pair) = self.i.pairs.get(contact.pair) else {
                continue;
            };
            let wall = if pair.a == cap.id && pair.operands[1] == other {
                pair.b
            } else if pair.b == cap.id && pair.operands[0] == other {
                pair.a
            } else {
                continue;
            };
            let Some(wall) = self.faces[other].iter().copied().find(|f| f.id == wall) else {
                continue;
            };
            let Surface::Cylinder {
                frame: axis,
                radius,
            } = self.surface_of(wall)?
            else {
                continue;
            };
            let rim_offset = rim_frame.origin() - axis.origin();
            let on_axis = axis.origin() + axis.z().into_inner() * axis.z().dot(&rim_offset);
            if wall.orientation.is_reversed()
                || !tangent_plane_distance(plane, axis, *radius)
                    .is_some_and(|distance| distance * cap.orientation.sign() < 0.0)
                || !is_negligible(rim_frame.z().cross(&axis.z()).norm(), 1.0)
                || !is_negligible(rim_radius - radius, rim_radius.max(*radius))
                || !same_contact_point(rim_frame.origin(), on_axis, rim_offset.norm() + radius)
                || rim_uses.iter().filter(|u| u.face == wall.id).count() != 1
            {
                continue;
            }
            let Some(touch) = pair.intersection.curves().get(contact.curve) else {
                continue;
            };
            let Curve::Line { origin, .. } = &touch.curve else {
                continue;
            };
            let [lo, hi] = [contact.range.lo(), contact.range.hi()];
            let ends = [lo, hi].map(|t| touch.curve.point(t));
            let scale = origin.coords.norm() + lo.abs().max(hi.abs()) + radius;
            // The cap plane has just one tangent point on this circular
            // rim. Its tolerance band can reach much further along the
            // plane than the stored linear rim tolerance.
            for hit in &self.i.hits {
                meter.tick()?;
                if hit.face != cap.id
                    || hit.edge != rim
                    || !hit.tangent
                    || hit.landing != Landing::Interior
                {
                    continue;
                }
                for (end, far) in [(ends[0], ends[1]), (ends[1], ends[0])] {
                    if same_contact_point(hit.point, end, scale)
                        && self.tangent_cap_crossing(cap_rim, wall.id, far, scale, meter)?
                    {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// The other end of the ruling reaches a crossing of the two walls
    /// through a section vertex on the cap's rim.
    fn tangent_cap_crossing(
        &self,
        rim: EdgeId,
        wall: FaceId,
        end: Point3,
        scale: f64,
        meter: &mut Meter<'_>,
    ) -> Result<bool, OpError> {
        let rim_uses = self.m.edge_uses(rim)?;
        for hit in &self.i.hits {
            meter.tick()?;
            let Some(vertex) = hit.vertex else {
                continue;
            };
            if hit.edge != rim || hit.face != wall || !same_contact_point(hit.point, end, scale) {
                continue;
            }
            if !self
                .i
                .vertices
                .get(vertex)
                .is_some_and(|v| same_contact_point(v.point, end, scale))
            {
                continue;
            }
            for section in &self.i.sections {
                meter.tick()?;
                if section.start != vertex && section.end != vertex {
                    continue;
                }
                let Some(pair) = self
                    .i
                    .curves
                    .get(section.curve)
                    .and_then(|c| self.i.pairs.get(c.pair))
                else {
                    continue;
                };
                let crossing_wall = if pair.a == wall {
                    pair.b
                } else if pair.b == wall {
                    pair.a
                } else {
                    continue;
                };
                if rim_uses.iter().any(|u| u.face == crossing_wall)
                    && matches!(
                        self.m.surface(self.m.face(crossing_wall)?.surface())?,
                        Surface::Cylinder { .. }
                    )
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn surface_of(&self, h: FaceHandle) -> Result<&'m Surface, OpError> {
        let face = self.m.face(h.id)?;
        Ok(self.m.surface(face.surface())?)
    }

    /// The effective outward normal of face `h` at `point` — at its
    /// (u, v) `uv` when given, else at the surface's projection of it.
    fn outward_normal(
        &self,
        h: FaceHandle,
        uv: Option<Point2>,
        point: Point3,
    ) -> Result<Vec3, OpError> {
        let surface = self.surface_of(h)?;
        let uv = match uv {
            Some(uv) => uv,
            None => {
                surface
                    .project(point)
                    .map_err(|e| OpError::Internal(Fault::Geometry(e)))?
                    .uv
            }
        };
        let n = surface
            .normal(uv.x, uv.y)
            .ok_or(OpError::Internal(Fault::NoNormal { face: h.id }))?;
        let n = n.into_inner();
        Ok(if h.orientation.is_reversed() { -n } else { n })
    }

    /// `true` when the effective normals of `f` at its (u, v) `uv` and
    /// of `g` at the same point agree.
    fn normals_agree(
        &self,
        f: FaceHandle,
        uv: Point2,
        point: Point3,
        g: FaceHandle,
    ) -> Result<bool, OpError> {
        Ok(self
            .outward_normal(f, Some(uv), point)?
            .dot(&self.outward_normal(g, None, point)?)
            > 0.0)
    }

    /// Whether face `f`, tangent to face `g` of the other operand along a
    /// contact curve through `point` whose tangent there is `along`, lies
    /// inside the other operand beside the curve: the curvature rule
    /// (`docs/ARCHITECTURE.md` §Operations). With `n` the effective
    /// outward normal of `g` at the point, each surface leaves the shared
    /// tangent plane across the curve as `κ s² / 2` along `n`, `κ` its
    /// normal curvature across the curve signed against `n`; `g`'s body
    /// lies on the side of its surface away from `n`, so `f`'s piece is
    /// inside it exactly when `κ_f < κ_g`. The two surfaces agree along
    /// the curve to second order, so every direction across it decides
    /// the same: each surface is read along its own normal crossed with
    /// `along`, which lies in its tangent plane exactly. For a plane and a
    /// cylinder this is the plane outside the cylinder's surface and the
    /// cylinder on its axis's side of the plane. `None` where the two
    /// curvatures are equal — a touch of higher order the second forms
    /// cannot decide, compared exactly — or either is undefined.
    fn tangent_side(
        &self,
        f: FaceHandle,
        point: Point3,
        g: FaceHandle,
        along: Vec3,
    ) -> Result<Option<bool>, OpError> {
        let n = self.outward_normal(g, None, point)?;
        let tol = Tolerance::new(
            self.precision.default_tolerance,
            self.precision.angular_tolerance,
        );
        let signed = |h: FaceHandle| -> Result<Option<f64>, OpError> {
            let surface = self.surface_of(h)?;
            let uv = surface
                .project(point)
                .map_err(|e| OpError::Internal(Fault::Geometry(e)))?
                .uv;
            let Some(own) = surface.normal(uv.x, uv.y) else {
                return Ok(None);
            };
            let own = own.into_inner();
            let across = own.cross(&along);
            Ok(surface
                .normal_curvature(uv.x, uv.y, across, tol)
                .map(|k| if own.dot(&n) < 0.0 { -k } else { k }))
        };
        let (Some(kf), Some(kg)) = (signed(f)?, signed(g)?) else {
            return Ok(None);
        };
        Ok((kf != kg).then_some(kf < kg))
    }

    /// Whether a piece of face `f` of operand `side`, bounded by `loops`,
    /// lies inside the other operand, read where one of its section
    /// edges crosses the other operand's boundary: the *transversal
    /// rule* (`docs/ARCHITECTURE.md` §Operations). At the midpoint of a
    /// section edge of a crossing pair of `f` and `g`, the direction
    /// into the piece is the surface's normal crossed with the edge's
    /// tangent as the loop walks it — the loops run counter-clockwise
    /// about the surface's normal with the piece on their left — and the
    /// piece is inside exactly when that direction is against `g`'s
    /// effective outward normal. The piece crosses no face of the other
    /// operand inside itself, so every section edge on its boundary
    /// decides the same, and the one read is the one where the two
    /// surfaces are furthest from tangent. It asks nothing of the
    /// distance from the piece to the other operand, so a piece lying
    /// within the tolerance of it throughout — a sliver between a seam
    /// and two section curves beside the point where they cross — is
    /// decided like any other. `None` when the piece has no section edge
    /// of a crossing pair, or the surfaces are tangent within the
    /// angular tolerance along every one.
    fn transversal_side(
        &self,
        side: usize,
        against: usize,
        f: FaceHandle,
        loops: &[Vec<PieceUse>],
    ) -> Result<Option<bool>, OpError> {
        let surface = self.surface_of(f)?;
        let mut best: Option<(f64, bool)> = None;
        for u in loops.iter().flatten() {
            let ERef::Section(k) = u.edge else {
                continue;
            };
            let Some(s) = self.i.sections.get(k) else {
                continue;
            };
            let Some(curve) = self.i.curves.get(s.curve) else {
                continue;
            };
            let Some(pair) = self.i.pairs.get(curve.pair) else {
                continue;
            };
            let crossing = pair
                .intersection
                .curves()
                .get(curve.index)
                .is_some_and(|c| c.kind == MeetKind::Crossing);
            if !crossing {
                continue;
            }
            // On a face a shared use puts the edge on, the face across is
            // that use's pair's.
            let pair = s
                .shared
                .iter()
                .find(|u| u.face == f.id)
                .and_then(|u| self.i.pairs.get(u.pair))
                .unwrap_or(pair);
            let across = |pair: &super::FacePair| {
                if pair.operands == [side, against] && pair.a == f.id {
                    Some(pair.b)
                } else if pair.operands == [against, side] && pair.b == f.id {
                    Some(pair.a)
                } else {
                    None
                }
            };
            let g = across(pair).or_else(|| {
                pairs_reusing_section(&self.i.curves, k, s)
                    .find_map(|pair| across(self.i.pairs.get(pair)?))
            });
            let Some(g) = g.and_then(|id| self.faces[against].iter().copied().find(|h| h.id == id))
            else {
                continue;
            };
            let e = curve.curve.eval(s.range.midpoint());
            let along = if u.orientation.is_reversed() {
                -e.d1
            } else {
                e.d1
            };
            let uv = surface
                .project(e.point)
                .map_err(|e| OpError::Internal(Fault::Geometry(e)))?
                .uv;
            let own = surface
                .normal(uv.x, uv.y)
                .ok_or(OpError::Internal(Fault::NoNormal { face: f.id }))?
                .into_inner();
            let into = own.cross(&along);
            let length = into.norm();
            if !(length.is_finite() && length > 0.0) {
                continue;
            }
            let n = self.outward_normal(g, None, e.point)?;
            let cos = into.dot(&n) / length;
            if cos.abs() > self.precision.angular_tolerance
                && best.is_none_or(|(c, _)| cos.abs() > c)
            {
                best = Some((cos.abs(), cos < 0.0));
            }
        }
        Ok(best.map(|(_, inside)| inside))
    }

    /// The tangent at `point` of the curve face `f` touches face `g`
    /// along: the nearest of their pair's touching curves.
    fn contact_tangent(&self, f: FaceId, g: FaceId, point: Point3) -> Option<Vec3> {
        let pair = self
            .i
            .pairs
            .iter()
            .find(|p| (p.a == f && p.b == g) || (p.a == g && p.b == f))?;
        meet_curves(&pair.intersection, MeetKind::Touch)
            .filter_map(|(_, c)| {
                let on = c.project(point).ok()?;
                Some((on.distance, c.eval(on.t).d1))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, d)| d)
    }

    /// Every contact decided at its midpoint: the piece of each face
    /// through it lies inside or outside the other operand by the
    /// curvature rule, and the selection table says whether it survives.
    /// A contact both pieces survive is two result faces touching along
    /// a curve interior to both, returned for [`Build::slits`] to decide.
    /// Faces in different lumps are touching lumps (ADR-0088). Faces in
    /// the same lump form a slit, including a cavity touching its outer
    /// shell, and are refused by name (ADR-0004).
    fn contacts(&self) -> Result<Vec<Slit>, OpError> {
        let mut slits = Vec::new();
        let split: BTreeSet<_> = self.cut_contacts.values().copied().collect();
        for (index, c) in self.i.contacts.iter().enumerate() {
            if split.contains(&index) {
                continue;
            }
            let pair = self
                .i
                .pairs
                .get(c.pair)
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a contact's face pair",
                }))?;
            let find = |side: usize, id: FaceId| {
                self.faces[side]
                    .iter()
                    .copied()
                    .find(|h| h.id == id)
                    .ok_or(OpError::Internal(Fault::Invariant {
                        what: "a contact's face among its operand",
                    }))
            };
            let [oa, ob] = pair.operands;
            let (fa, fb) = (find(oa, pair.a)?, find(ob, pair.b)?);
            let touch = pair
                .intersection
                .curves()
                .get(c.curve)
                .filter(|m| m.kind == MeetKind::Touch)
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a contact's curve touches",
                }))?;
            let along = touch.curve.eval(c.range.midpoint()).d1;
            let (Some(inside_a), Some(inside_b)) = (
                self.tangent_side(fa, c.point, fb, along)?,
                self.tangent_side(fb, c.point, fa, along)?,
            ) else {
                return Err(unsupported(
                    self.m,
                    fa.id,
                    Shape::new(fb.id, fb.orientation),
                ));
            };
            // Every operand but the pair's two, read along the contact:
            // two tools touching inside a cut's target both survive
            // there. The contact may run out of a third operand — two
            // blind bores touching up through a plate's top. The pave
            // splits it where another operand's faces cross it. Within
            // each block a point on another operand's tolerance band
            // decides nothing, and both pieces surviving at any check
            // point is the slit.
            let operands = self.bodies.len();
            let mut slit = false;
            let mut decided = false;
            let classifiers = (0..operands)
                .filter(|&o| o != oa && o != ob)
                .map(|o| {
                    Classifier::of_body(self.m, self.bodies[o])
                        .map(|k| (o, k))
                        .map_err(|e| classify_fault(self.m, fa.id, self.bodies[o], e))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let checks = if classifiers.is_empty() {
                1
            } else {
                self.precision.check_samples.max(2)
            };
            'points: for k in 0..checks {
                let point = if checks == 1 {
                    c.point
                } else {
                    touch
                        .curve
                        .point(c.range.lerp((k as f64 + 0.5) / checks as f64))
                };
                let mut inside = vec![false; operands];
                for (other, classifier) in &classifiers {
                    if !Aabb::of_point(point).intersects(&self.i.bounds[*other]) {
                        continue;
                    }
                    match classifier
                        .classify(point)
                        .map_err(|e| classify_fault(self.m, fa.id, self.bodies[*other], e))?
                    {
                        Classification::Inside => inside[*other] = true,
                        Classification::Outside => {}
                        Classification::On(_) => continue 'points,
                    }
                }
                decided = true;
                let survives = |side: usize, other: usize, within: bool| {
                    let mut flags = inside.clone();
                    flags[other] = within;
                    self.op.select(side, &flags) != Selection::Drop
                };
                if survives(oa, ob, inside_a) && survives(ob, oa, inside_b) {
                    slit = true;
                    break;
                }
            }
            if !decided {
                return Err(unsupported(
                    self.m,
                    fa.id,
                    Shape::new(fb.id, fb.orientation),
                ));
            }
            if slit {
                slits.push(Slit {
                    faces: [
                        Shape::new(fa.id, fa.orientation),
                        Shape::new(fb.id, fb.orientation),
                    ],
                    ids: [fa.id, fb.id],
                });
            }
        }
        Ok(slits)
    }

    /// Every face of both operands split, each piece classified against
    /// the other operand and kept by the selection table.
    fn select(&mut self, meter: &mut Meter<'_>) -> Result<(), OpError> {
        let on = self.edges_by_face()?;
        // Every face split first — the step that runs in parallel —
        // then the pieces classified and selected in one order.
        let work: Vec<(usize, FaceHandle)> = (0..self.faces.len())
            .flat_map(|side| self.faces[side].iter().map(move |&f| (side, f)))
            .collect();
        let handles: Vec<FaceHandle> = work.iter().map(|&(_, f)| f).collect();
        let splits = self.split_faces(&handles, &on, meter)?;
        // One classifier per operand, its faces read once for every piece
        // of the other operand's faces.
        let m = self.m;
        let fault = |e| OpError::Internal(Fault::Classify(e));
        let bodies = self.bodies.clone();
        let classifiers = self
            .bodies
            .iter()
            .map(|&body| Classifier::of_body(m, body).map_err(fault))
            .collect::<Result<Vec<_>, _>>()?;
        let operands = self.bodies.len();
        for ((side, f), split) in work.into_iter().zip(splits) {
            let policy = self.op.policy(side);
            let mut pieces = Vec::new();
            for piece in split.pieces {
                meter.tick()?;
                // The piece against every other operand whose box holds its
                // interior point: one outside every box is outside every
                // operand, with no ray cast.
                let mut inside = vec![false; operands];
                let mut on: Vec<(usize, Shape)> = Vec::new();
                for other in (0..operands).filter(|&o| o != side) {
                    if !Aabb::of_point(piece.interior).intersects(&self.i.bounds[other]) {
                        continue;
                    }
                    let class = classifiers[other]
                        .classify(piece.interior)
                        .map_err(|e| classify_fault(m, f.id, bodies[other], e))?;
                    match class {
                        Classification::Inside => inside[other] = true,
                        Classification::Outside => {}
                        Classification::On(shape)
                            if self.point_partner(f.id, shape)
                                && self.coincident_partner(side, f.id, shape).is_none()
                                && self.tangent_partner(side, f.id, shape).is_none() =>
                        {
                            let clear = match self.transversal_side(side, other, f, &piece.loops)? {
                                Some(inside) => Some(inside),
                                None => self.retry_side(
                                    f.id,
                                    &piece,
                                    other,
                                    &classifiers[other],
                                    meter,
                                )?,
                            };
                            let Some(clear) = clear else {
                                return Err(unsupported(self.m, f.id, shape));
                            };
                            inside[other] = clear;
                        }
                        Classification::On(shape) => on.push((other, shape)),
                    }
                }
                let (flip, stands_for) = match on[..] {
                    [] => {
                        if (0..operands).any(|o| o != side && !inside[o]) {
                            self.outside[side] = true;
                        }
                        let Some(flip) = self.op.select(side, &inside).flip() else {
                            continue;
                        };
                        (flip, Vec::new())
                    }
                    [(other, shape)] => {
                        if let Some(g) = self.coincident_partner(side, f.id, shape) {
                            let agree = self.normals_agree(f, piece.uv, piece.interior, g)?;
                            if !self.op.inside_when_kept_on(side, other, agree) {
                                self.outside[side] = true;
                            }
                            if !self.op.select_on(side, other, agree) {
                                self.dropped_on = true;
                                continue;
                            }
                            // Kept from this operand once, as the table's
                            // coincident row says; whether the other
                            // operands leave it, they say as for a piece
                            // that is inside the coincident one exactly
                            // when the table would drop it.
                            inside[other] = self.op.inside_when_kept_on(side, other, agree);
                            let Some(flip) = self.op.select(side, &inside).flip() else {
                                continue;
                            };
                            (flip, vec![g.id])
                        } else if let Some(g) = self.tangent_partner(side, f.id, shape) {
                            // The interior point lies on the curve the
                            // two faces touch along; the piece lies to one
                            // side of the other operand everywhere else.
                            let tangent = match self.contact_tangent(f.id, g.id, piece.interior) {
                                Some(along) => self.tangent_side(f, piece.interior, g, along)?,
                                None => None,
                            };
                            let Some(tangent) = tangent else {
                                return Err(unsupported(self.m, f.id, shape));
                            };
                            inside[other] = tangent;
                            if !tangent {
                                self.outside[side] = true;
                            }
                            let Some(flip) = self.op.select(side, &inside).flip() else {
                                continue;
                            };
                            (flip, Vec::new())
                        } else {
                            // Within the tolerance of a face its own is
                            // transversal to, or of an edge or a vertex:
                            // read at a section edge the piece has instead.
                            let within =
                                match self.transversal_side(side, other, f, &piece.loops)? {
                                    Some(inside) => inside,
                                    None if self.exterior_at_split_ruling(
                                        f,
                                        piece.interior,
                                        other,
                                        shape,
                                    )? =>
                                    {
                                        false
                                    }
                                    None if self.exterior_at_tangent_rim(
                                        f, &piece, other, shape, meter,
                                    )? =>
                                    {
                                        false
                                    }
                                    None => return Err(unsupported(self.m, f.id, shape)),
                                };
                            inside[other] = within;
                            if !within {
                                self.outside[side] = true;
                            }
                            let Some(flip) = self.op.select(side, &inside).flip() else {
                                continue;
                            };
                            (flip, Vec::new())
                        }
                    }
                    // Flush with faces of two other operands or more at
                    // once — two pockets overlapping on a plate's top, a
                    // pocket repeated by value open on it: each must be a
                    // coincident face, and the face's two sides decide.
                    _ => {
                        let mut flush = Vec::with_capacity(on.len());
                        let mut partners = Vec::with_capacity(on.len());
                        for &(other, shape) in &on {
                            let Some(g) = self.coincident_partner(side, f.id, shape) else {
                                return Err(unsupported(self.m, f.id, shape));
                            };
                            let agree = self.normals_agree(f, piece.uv, piece.interior, g)?;
                            flush.push((other, agree));
                            partners.push(g.id);
                        }
                        let Some(flip) = self.op.select_flush(side, &inside, &flush) else {
                            self.dropped_on = true;
                            continue;
                        };
                        (flip, partners)
                    }
                };
                pieces.push(self.kept.len());
                self.kept.push(Kept {
                    side,
                    face: f,
                    whole: split.untouched && policy == Policy::Reuse,
                    orientation: if flip {
                        f.orientation.flipped()
                    } else {
                        f.orientation
                    },
                    loops: piece.loops,
                    seam_section: piece.seam_section,
                    uv: piece.uv,
                    stands_for,
                });
            }
            self.split_order(&mut pieces);
            self.face_pieces.insert(f.id, (split.untouched, pieces));
        }
        Ok(())
    }

    /// `pieces` — indices into `kept`, the surviving pieces of one face —
    /// put in **split order** (ADR-0009, `docs/DATA-MODEL.md`
    /// §Provenance), the order the record lists them in: ascending by
    /// boundary key, and for equal keys by the interior point in the
    /// face's own (u, v), `u` first, two coordinates within the model's
    /// parametric tolerance counting as equal. The order the walk found
    /// the pieces in decides nothing but a full tie of both.
    fn split_order(&self, pieces: &mut [usize]) {
        let keys: BTreeMap<usize, Vec<Shape>> = pieces
            .iter()
            .map(|&k| (k, self.boundary_key(&self.kept[k])))
            .collect();
        // The face's own tolerance in (u, v): rounding in an interior
        // point never orders two pieces a symmetric split makes alike.
        let tolerance = self.precision.parametric_tolerance;
        let uv = |a: Point2, b: Point2| {
            [(a.x, b.x), (a.y, b.y)]
                .into_iter()
                .find(|(x, y)| (x - y).abs() > tolerance)
                .map_or(core::cmp::Ordering::Equal, |(x, y)| x.total_cmp(&y))
        };
        pieces.sort_by(|&a, &b| {
            keys[&a]
                .cmp(&keys[&b])
                .then_with(|| uv(self.kept[a].uv, self.kept[b].uv))
        });
    }

    /// A piece's **boundary key**: the origins of its boundary edges as
    /// the record names them — an operand edge for a piece of one, and
    /// both faces of the pair for a section edge — sorted, without
    /// duplicates. Every one is an input of the operation, whose ids a
    /// rebuild of the same upstream recipe repeats, so the key reads no
    /// output id and no geometry, and two pieces bounded by different
    /// entities compare the same way in every variant of the recipe.
    fn boundary_key(&self, piece: &Kept) -> Vec<Shape> {
        let mut key: Vec<Shape> = Vec::new();
        for u in piece.loops.iter().flatten() {
            match u.edge {
                ERef::Sub { edge, .. } => key.push(forward(edge)),
                ERef::Section(k) => {
                    let pair = &self.i.pairs[self.i.curves[self.i.sections[k].curve].pair];
                    key.push(forward(pair.a));
                    key.push(forward(pair.b));
                }
            }
        }
        key.sort();
        key.dedup();
        key
    }

    /// [`split_face`] over every face of both operands, in `a`'s faces'
    /// iteration order then `b`'s in the result however it was computed:
    /// over `rayon` behind `parallel`, a plain iterator otherwise.
    /// Splitting a face reads the model, the paves and the section edges
    /// on that face and writes nothing, which is what makes it the
    /// boolean's second parallel step (ADR-0004,
    /// `docs/ARCHITECTURE.md` §Threading).
    fn split_faces(
        &self,
        work: &[FaceHandle],
        on: &BTreeMap<FaceId, Vec<EdgeOnFace>>,
        meter: &mut Meter<'_>,
    ) -> Result<Vec<SplitFace>, OpError> {
        let curves: Vec<&Curve> = self
            .i
            .sections
            .iter()
            .map(|s| &self.i.curves[s.curve].curve)
            .collect();
        pass(work, meter, |f, mt| {
            mt.tick()?;
            split_face(
                self.m,
                &self.precision,
                f.id,
                &self.sub_edges,
                &self.touched,
                on.get(&f.id).map_or(&[][..], Vec::as_slice),
                &curves,
                &self.alias_uses,
            )
        })
    }

    /// The surviving pieces grouped into shells by the edges they share:
    /// each shell its pieces' indices into `kept`, ascending, and the
    /// shells in the order of their first piece. No piece at all is the
    /// typed refusal of a result with no material.
    fn shells(&self, meter: &mut Meter<'_>) -> Result<Vec<Vec<usize>>, OpError> {
        let entities = || {
            self.bodies
                .iter()
                .map(|b| Shape::new(b.id, b.orientation))
                .collect::<Vec<_>>()
        };
        if self.kept.is_empty() {
            return Err(OpError::Degenerate {
                entities: entities(),
                reason: if self.dropped_on {
                    Reason::Input(InputReason::ZeroThickness)
                } else {
                    Reason::Boolean(BooleanReason::Empty)
                },
            });
        }
        let (shells, contact_edges) = self.shell_components(meter)?;
        if !contact_edges.is_empty() {
            self.check_shared_contacts(&shells, None)?;
        }
        // A manifold vertex has one fan of faces in its shell, so a
        // disconnected fan within the same shell is a pinch (ADR-0022).
        for shell in &shells {
            if let Some(v) = self.pinched(shell) {
                return Err(non_manifold(self.vertex_entities(v)));
            }
        }
        Ok(shells)
    }

    /// Each contact edge has two uses in any one shell. Once the lumps
    /// are known, shells sharing an edge or vertex must belong to distinct lumps.
    fn check_shared_contacts(
        &self,
        shells: &[Vec<usize>],
        lump_of: Option<&[usize]>,
    ) -> Result<(), OpError> {
        let mut edges = BTreeMap::<ERef, BTreeMap<usize, usize>>::new();
        for (shell, pieces) in shells.iter().enumerate() {
            for u in pieces
                .iter()
                .filter_map(|&k| self.kept.get(k))
                .flat_map(|piece| piece.loops.iter().flatten())
            {
                *edges.entry(u.edge).or_default().entry(shell).or_default() += 1;
            }
        }

        let mut vertices = BTreeMap::<VRef, BTreeSet<usize>>::new();
        for (edge, owners) in edges {
            let mut lumps = BTreeSet::new();
            for (shell, uses) in owners {
                if uses > 2
                    || lump_of
                        .and_then(|lumps| lumps.get(shell))
                        .is_some_and(|lump| !lumps.insert(lump))
                {
                    return Err(self
                        .cut_contact_error(edge)
                        .unwrap_or_else(|| non_manifold(self.edge_entities(edge))));
                }
                if lump_of.is_some() {
                    for v in self.edge_ends(edge).into_iter().flatten() {
                        vertices.entry(v).or_default().insert(shell);
                    }
                }
            }
        }

        let mut refused = BTreeSet::new();
        for (vertex, owners) in vertices {
            if owners.len() < 2 {
                continue;
            }
            let mut lumps = BTreeSet::new();
            for shell in owners {
                if lump_of
                    .and_then(|lumps| lumps.get(shell))
                    .is_some_and(|lump| !lumps.insert(lump))
                {
                    refused.extend(self.vertex_entities(vertex));
                    break;
                }
            }
        }
        if !refused.is_empty() {
            return Err(non_manifold(refused));
        }
        Ok(())
    }

    /// Connect face pieces across shared edges, pairing uses across material
    /// at contact edges (ADR-0090). Also return the edges that need copies.
    fn shell_components(
        &self,
        meter: &mut Meter<'_>,
    ) -> Result<(Vec<Vec<usize>>, Vec<ERef>), OpError> {
        let mut uses: BTreeMap<ERef, Vec<(usize, &PieceUse)>> = BTreeMap::new();
        for (k, piece) in self.kept.iter().enumerate() {
            for u in piece.loops.iter().flatten() {
                uses.entry(u.edge).or_default().push((k, u));
            }
        }
        let mut sets = DisjointSets::new(self.kept.len());
        let mut contacts = Vec::new();
        for (&edge, &index) in self.cut_contacts {
            meter.tick()?;
            if !uses.get(&edge).is_some_and(|u| u.len() == 4) {
                return Err(self.tangent_contact_error(index));
            }
        }
        for (edge, uses) in uses {
            match uses.as_slice() {
                [] | [_] => {}
                [(a, _), (b, _)] => {
                    sets.union(*a, *b);
                }
                _ => {
                    for [a, b] in self.radial_pairs(edge, &uses)? {
                        sets.union(a, b);
                    }
                    contacts.push(edge);
                }
            }
        }

        let mut shell_of_root = BTreeMap::new();
        let mut shells: Vec<Vec<usize>> = Vec::new();
        for k in 0..self.kept.len() {
            let root = sets.find(k);
            let shell = *shell_of_root.entry(root).or_insert(shells.len());
            if shell == shells.len() {
                shells.push(Vec::new());
            }
            if let Some(pieces) = shells.get_mut(shell) {
                pieces.push(k);
            }
        }
        Ok((shells, contacts))
    }

    /// The two faces bounding each material sector at an edge. Measure
    /// angles about the forward edge tangent, with the ray into each face
    /// given by its effective normal crossed with its oriented tangent.
    /// The outward normal points toward increasing angle for a forward
    /// use, so material in that order starts at a reversed use and ends
    /// at the next forward use.
    fn radial_pairs(
        &self,
        edge: ERef,
        uses: &[(usize, &PieceUse)],
    ) -> Result<Vec<[usize; 2]>, OpError> {
        let ambiguous = || {
            self.cut_contact_error(edge)
                .unwrap_or_else(|| OpError::Degenerate {
                    entities: self.edge_entities(edge),
                    reason: Reason::Input(InputReason::NonManifold),
                })
        };
        let (curve, range) = self.edge_curve(edge)?.ok_or_else(ambiguous)?;
        let t = range.midpoint();
        let mid = curve.eval(t);
        let frame = Frame::from_z(mid.point, mid.d1).map_err(|_| ambiguous())?;
        let tangent = frame.z().into_inner();
        let mut radial = Vec::with_capacity(uses.len());
        for &(k, u) in uses {
            let piece = self.kept.get(k).ok_or(OpError::Internal(Fault::Invariant {
                what: "a shared edge's kept face piece",
            }))?;
            let surface = self.surface_of(piece.face)?;
            let uv = self.m.curve2(u.pcurve)?.eval(t).point;
            let normal = surface.normal(uv.x, uv.y).ok_or_else(ambiguous)?;
            let outward = normal.into_inner() * piece.orientation.sign();
            let orientation = piece.orientation.compose(u.orientation);
            let into = outward.cross(&(tangent * orientation.sign()));
            let [x, y] = [into.dot(&frame.x()), into.dot(&frame.y())];
            if !(x.is_finite() && y.is_finite()) || (x == 0.0 && y == 0.0) {
                return Err(ambiguous());
            }
            radial.push((real::atan2(y, x), orientation.is_reversed(), k));
        }
        if let Some(&contact) = self.cut_contacts.get(&edge) {
            return self.cut_contact_pairs(contact, &radial);
        }
        radial.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut pairs = Vec::with_capacity(uses.len() / 2);
        for (&(a, reversed, from), &(b, next_reversed, to)) in
            radial.iter().zip(radial.iter().cycle().skip(1))
        {
            let gap = arris_math::wrap_angle(b - a);
            if gap <= self.precision.angular_tolerance || reversed == next_reversed {
                return Err(ambiguous());
            }
            if reversed {
                pairs.push([from, to]);
            }
        }
        Ok(pairs)
    }

    /// At a certified ruling the plane and tool wall bound a cusp on
    /// each tangent ray. Match the opposite coedges along each ray.
    fn cut_contact_pairs(
        &self,
        contact: usize,
        radial: &[(f64, bool, usize)],
    ) -> Result<Vec<[usize; 2]>, OpError> {
        let pair = &self.i.pairs[self.i.contacts[contact].pair];
        let refusal = || self.tangent_contact_error(contact);
        let mut pairs = Vec::with_capacity(2);
        for &(angle, reversed, plane) in radial {
            if self.kept[plane].face.id != pair.a {
                continue;
            }
            let mut partners = radial.iter().filter(|&&(other, rev, cylinder)| {
                let gap = (other - angle).abs();
                self.kept[cylinder].face.id == pair.b
                    && reversed != rev
                    && gap.min(std::f64::consts::TAU - gap) <= self.precision.angular_tolerance
            });
            let Some(&(_, _, cylinder)) = partners.next() else {
                return Err(refusal());
            };
            if partners.next().is_some() || pairs.iter().any(|p: &[usize; 2]| p[1] == cylinder) {
                return Err(refusal());
            }
            pairs.push([plane, cylinder]);
        }
        if pairs.len() != 2 {
            return Err(refusal());
        }
        Ok(pairs)
    }

    fn cut_contact_error(&self, edge: ERef) -> Option<OpError> {
        self.cut_contacts
            .get(&edge)
            .map(|&index| self.tangent_contact_error(index))
    }

    fn tangent_contact_error(&self, index: usize) -> OpError {
        let pair = &self.i.pairs[self.i.contacts[index].pair];
        let entities = [pair.a, pair.b]
            .into_iter()
            .zip(pair.operands)
            .filter_map(|(id, operand)| self.faces[operand].iter().find(|f| f.id == id))
            .map(|h| Shape::new(h.id, h.orientation))
            .collect();
        OpError::Degenerate {
            entities,
            reason: Reason::Boolean(BooleanReason::TangentContact),
        }
    }

    /// The 3D curve and range of an edge piece. A degenerate edge has no
    /// tangent to order its uses around.
    fn edge_curve(&self, edge: ERef) -> Result<Option<(&Curve, Interval)>, OpError> {
        let missing = || {
            OpError::Internal(Fault::Invariant {
                what: "a shared edge piece's curve and range",
            })
        };
        match edge {
            ERef::Sub { edge, index } => {
                let range = self
                    .sub_edges
                    .get(&edge)
                    .and_then(|s| s.get(index))
                    .ok_or_else(missing)?
                    .range;
                let Some((curve, _)) = self.m.edge(edge)?.curve() else {
                    return Ok(None);
                };
                Ok(Some((self.m.curve(curve)?, range)))
            }
            ERef::Section(k) => {
                let s = self.i.sections.get(k).ok_or_else(missing)?;
                let curve = self.i.curves.get(s.curve).ok_or_else(missing)?;
                Ok(Some((&curve.curve, s.range)))
            }
        }
    }

    /// The slits refused: a contact both of whose pieces survive is
    /// touching lumps (ADR-0088) where its two faces' kept pieces lie in
    /// shells of different lumps — `lump_of[k]` the lump of shell `k` of
    /// `shells` — and the slit no manifold lump can carry, `TangentContact`
    /// naming the pair, where they lie in one: a shell touching itself, a
    /// cavity touching the wall round it (a ball in a bore of its radius),
    /// or a face with pieces in a lump the other face's pieces are in,
    /// which the contact cannot be placed among from here. A face with no
    /// kept piece is refused likewise.
    fn slits(&self, shells: &[Vec<usize>], lump_of: &[usize]) -> Result<(), OpError> {
        let of = |face: FaceId| -> BTreeSet<usize> {
            self.face_pieces
                .get(&face)
                .into_iter()
                .flat_map(|(_, pieces)| pieces)
                .filter_map(|k| shells.iter().position(|s| s.binary_search(k).is_ok()))
                .filter_map(|shell| lump_of.get(shell).copied())
                .collect()
        };
        for slit in &self.slits {
            let [a, b] = slit.ids.map(of);
            if a.is_empty() || b.is_empty() || !a.is_disjoint(&b) {
                return Err(OpError::Degenerate {
                    entities: slit.faces.to_vec(),
                    reason: Reason::Boolean(BooleanReason::TangentContact),
                });
            }
        }
        Ok(())
    }

    /// Pairs of surviving pieces in the same lump with a point contact
    /// on their source surfaces. The final trims decide which contacts
    /// still exist.
    fn point_contacts(&self, shells: &[Vec<usize>], lump_of: &[usize]) -> Vec<PointContact> {
        let points = self.i.pairs.iter().flat_map(|pair| {
            pair.intersection
                .points()
                .iter()
                .filter(|p| p.kind == MeetKind::Touch)
                .map(move |p| ([pair.a, pair.b], p.point))
        });
        let mut points = points.peekable();
        if points.peek().is_none() {
            return Vec::new();
        }
        let mut lump = vec![0; self.kept.len()];
        for (shell, &id) in shells.iter().zip(lump_of) {
            for &k in shell {
                lump[k] = id;
            }
        }
        let mut contacts = Vec::new();
        for ([a, b], point) in points {
            let (Some((_, left)), Some((_, right))) =
                (self.face_pieces.get(&a), self.face_pieces.get(&b))
            else {
                continue;
            };
            for &a in left {
                for &b in right {
                    if lump[a] == lump[b] {
                        contacts.push(PointContact {
                            pieces: [a, b],
                            point,
                        });
                    }
                }
            }
        }
        contacts
    }

    /// The first vertex, in `VRef` order, whose kept face uses close into
    /// more than one fan: the corners there — a use arriving at the
    /// vertex and the next leaving it, in one loop of one piece — joined
    /// wherever two share an edge piece. A manifold vertex's corners are
    /// one fan, a disc round it; `None` when every vertex's are.
    fn pinched(&self, shell: &[usize]) -> Option<VRef> {
        let ends = |u: &PieceUse| {
            let [a, b] = self.edge_ends(u.edge)?;
            Some(if u.orientation.is_reversed() {
                [b, a]
            } else {
                [a, b]
            })
        };
        // Per vertex, its corners as the two edge pieces of each.
        let mut corners: BTreeMap<VRef, Vec<[ERef; 2]>> = BTreeMap::new();
        for piece in shell.iter().filter_map(|&k| self.kept.get(k)) {
            for l in &piece.loops {
                for (k, u) in l.iter().enumerate() {
                    let Some(next) = l.get((k + 1) % l.len()) else {
                        continue;
                    };
                    let Some([_, v]) = ends(u) else {
                        continue;
                    };
                    corners.entry(v).or_default().push([u.edge, next.edge]);
                }
            }
        }
        corners.into_iter().find_map(|(v, cs)| {
            let mut sets = DisjointSets::new(cs.len());
            let mut owner: BTreeMap<ERef, usize> = BTreeMap::new();
            for (k, c) in cs.iter().enumerate() {
                for e in c {
                    match owner.get(e) {
                        Some(&j) => {
                            sets.union(k, j);
                        }
                        None => {
                            owner.insert(*e, k);
                        }
                    }
                }
            }
            let fans = (0..cs.len()).filter(|&k| sets.find(k) == k).count();
            (fans > 1).then_some(v)
        })
    }

    /// The vertices at the two ends of an edge piece, `None` for a piece
    /// the decomposition does not hold.
    fn edge_ends(&self, e: ERef) -> Option<[VRef; 2]> {
        match e {
            ERef::Sub { edge, index } => {
                let s = self.sub_edges.get(&edge)?.get(index)?;
                Some([s.start, s.end])
            }
            ERef::Section(k) => {
                let s = self.i.sections.get(k)?;
                Some([*self.vref_of.get(s.start)?, *self.vref_of.get(s.end)?])
            }
        }
    }

    /// What an error names for an edge piece: the operand edge it is a
    /// piece of, or the two faces a section edge was cut along.
    fn edge_entities(&self, e: ERef) -> Vec<Shape> {
        match e {
            ERef::Sub { edge, .. } => vec![forward(edge)],
            ERef::Section(k) => self
                .i
                .sections
                .get(k)
                .and_then(|s| self.i.curves.get(s.curve))
                .and_then(|c| self.i.pairs.get(c.pair))
                .map_or_else(Vec::new, |p| vec![forward(p.a), forward(p.b)]),
        }
    }

    /// What an error names for a vertex: the operand vertex it is, or the
    /// edges and faces whose hits and crossings made a section vertex —
    /// both faces of the pair for a section crossing.
    fn vertex_entities(&self, v: VRef) -> Vec<Shape> {
        match v {
            VRef::Existing(id) => vec![forward(id)],
            VRef::Section(k) => {
                let Some(sv) = self.i.vertices.get(k) else {
                    return Vec::new();
                };
                let hits = sv
                    .hits
                    .iter()
                    .filter_map(|&h| self.i.hits.get(h))
                    .flat_map(|h| [forward(h.edge), forward(h.face)]);
                let crossings = sv
                    .crossings
                    .iter()
                    .filter_map(|&x| self.i.crossings.get(x))
                    .flat_map(|x| [forward(x.a), forward(x.b)]);
                let section_crossings = sv
                    .section_crossings
                    .iter()
                    .filter_map(|&x| self.i.section_crossings.get(x))
                    .filter_map(|x| self.i.pairs.get(x.pair))
                    .flat_map(|p| [forward(p.a), forward(p.b)]);
                let triple_points = sv
                    .triple_points
                    .iter()
                    .filter_map(|&x| self.i.triple_points.get(x))
                    .filter_map(|x| {
                        let p = self.i.pairs.get(x.pair)?;
                        Some([forward(p.a), forward(p.b), forward(x.face)])
                    })
                    .flatten();
                hits.chain(crossings)
                    .chain(section_crossings)
                    .chain(triple_points)
                    .collect()
            }
        }
    }
}

/// The result of a boolean over the pave model `i` under `op`.
pub(super) fn boolean(
    m: &mut Model,
    i: &Interferences,
    op: Op,
    meter: &mut Meter<'_>,
) -> Result<(Body, Provenance), OpError> {
    let mut made = boolean_each(m, i, &[op], meter)?;
    made.pop().ok_or(OpError::Internal(Fault::Invariant {
        what: "one result for one selection",
    }))
}

/// Assemble a one-tool cut with the certified tangent ruling splits.
pub(super) fn cut(
    m: &mut Model,
    i: &Interferences,
    contacts: &CutContacts,
    meter: &mut Meter<'_>,
) -> Result<(Body, Provenance), OpError> {
    let operands = Operands::read(m, i.operands.clone())?;
    m.transaction(|m| {
        one_result(m, i, Op::Cut, &operands, contacts, meter)
            .map(|(body, provenance, _)| (body, provenance))
    })
}

/// One result per selection of `ops` over the one decomposition `i`, in
/// order: each a body of its own, assembled from its own copy of the
/// section geometry, its own section vertices and edges and its own cap
/// pieces, so no two results share an entity the operation made. The
/// operands' untouched entities keep their ids in every result that holds
/// them, as in a lone boolean. The model is untouched when any of them
/// fails. `boolean` is the one-selection case, its ids and dump unchanged.
pub(super) fn boolean_each(
    m: &mut Model,
    i: &Interferences,
    ops: &[Op],
    meter: &mut Meter<'_>,
) -> Result<Vec<(Body, Provenance)>, OpError> {
    Ok(boolean_each_witnessed(m, i, ops, meter)?
        .into_iter()
        .map(|(body, p, _)| (body, p))
        .collect())
}

/// What the operands are before any result is built: read once and
/// shared by every selection of [`boolean_each_witnessed`].
struct Operands {
    bodies: Vec<Body>,
    /// Each operand's shells.
    shells: Vec<Vec<ShellId>>,
    /// Each operand's vertices, ascending.
    vertices: Vec<Vec<VertexId>>,
    /// Each operand's edges, in iteration order.
    edges: Vec<Vec<EdgeId>>,
    /// Each operand's faces with their uses, in iteration order.
    faces: Vec<Vec<FaceHandle>>,
    /// The shell of each operand face: what a result shell's provenance is
    /// written against.
    shell_of: Vec<BTreeMap<FaceId, ShellId>>,
}

impl Operands {
    fn read(m: &Model, bodies: Vec<Body>) -> Result<Self, OpError> {
        let closures = bodies
            .iter()
            .map(|&b| m.closure(b))
            .collect::<Result<Vec<_>, _>>()?;
        let mut edges: Vec<Vec<EdgeId>> = Vec::new();
        let mut faces: Vec<Vec<FaceHandle>> = Vec::new();
        for &body in &bodies {
            edges.push(m.edges(body)?.into_iter().map(|e| e.id).collect());
            faces.push(m.faces(body)?);
        }
        let mut shell_of: Vec<BTreeMap<FaceId, ShellId>> = vec![BTreeMap::new(); bodies.len()];
        for side in 0..bodies.len() {
            for shell in m.shells(bodies[side])? {
                let entity = m.shell(shell.id)?;
                for face in entity.faces() {
                    shell_of[side].entry(face.id).or_insert(shell.id);
                }
            }
        }
        Ok(Operands {
            vertices: closures.iter().map(|c| c.vertices.clone()).collect(),
            shells: closures.iter().map(|c| c.shells.clone()).collect(),
            bodies,
            edges,
            faces,
            shell_of,
        })
    }

    /// A contact copy's sources of the same kind in the operand, including
    /// a kept source whose identity needs no provenance record.
    fn contact_origins(&self, side: usize, copy: Shape, provenance: &Provenance) -> Vec<Shape> {
        let is_source = |shape: &Shape| match shape.id {
            EntityId::Edge(id) => self.edges[side].contains(&id),
            EntityId::Vertex(id) => self.vertices[side].contains(&id),
            _ => false,
        };
        provenance
            .origins(copy)
            .into_iter()
            .filter_map(|(_, origin)| match origin {
                Origin::Entity(shape) if shape.id.kind() == copy.id.kind() => Some(shape),
                _ => None,
            })
            .chain(std::iter::once(copy))
            .filter(is_source)
            .collect()
    }
}

/// The section geometry one result owns: the ids of the curves and
/// pcurves its copy of the pave model's sections, images and common
/// blocks stand on.
struct SectionGeometry {
    curve_ids: Vec<CurveId>,
    section_pcurves: Vec<[Curve2Id; 2]>,
    shared_pcurves: Vec<Vec<Curve2Id>>,
    image_pcurves: Vec<Curve2Id>,
    block_pcurves: Vec<Vec<(Curve2Id, Curve2Id)>>,
}

impl SectionGeometry {
    /// Adds the section geometry of `i` to `m`, once per selection.
    fn add(m: &mut Model, i: &Interferences, rulings: &BTreeMap<usize, BridgeRuling>) -> Self {
        let curve_ids = i
            .curves
            .iter()
            .map(|c| m.add_curve(c.curve.clone()))
            .collect();
        let section_pcurves = i
            .sections
            .iter()
            .enumerate()
            .map(|(k, s)| {
                [0, 1].map(|side| {
                    let pcurve = rulings
                        .get(&k)
                        .filter(|ruling| ruling.section_side == side)
                        .map_or(&s.pcurves[side], |ruling| &ruling.pcurve);
                    m.add_curve2(pcurve.clone())
                })
            })
            .collect();
        let shared_pcurves = i
            .sections
            .iter()
            .map(|s| {
                s.shared
                    .iter()
                    .map(|u| m.add_curve2(u.pcurve.clone()))
                    .collect()
            })
            .collect();
        let image_pcurves = i
            .images
            .iter()
            .map(|im| m.add_curve2(im.pcurve.clone()))
            .collect();
        let block_pcurves = i
            .blocks
            .iter()
            .map(|b| {
                b.pcurves
                    .iter()
                    .map(|(own, pc)| (*own, m.add_curve2(pc.clone())))
                    .collect()
            })
            .collect();
        SectionGeometry {
            curve_ids,
            section_pcurves,
            shared_pcurves,
            image_pcurves,
            block_pcurves,
        }
    }
}

impl<'m> Build<'m> {
    /// The build of `op` over `i` and `operands`, nothing realised yet.
    fn new(
        m: &'m Model,
        i: &'m Interferences,
        op: Op,
        operands: &Operands,
        geometry: SectionGeometry,
        cut_contacts: &'m CutContacts,
    ) -> Self {
        Build {
            m,
            precision: m.precision(),
            i,
            op,
            written_direction: None,
            bodies: operands.bodies.clone(),
            vertices: operands.vertices.clone(),
            edges: operands.edges.clone(),
            faces: operands.faces.clone(),
            shell_of: operands.shell_of.clone(),
            curve_ids: geometry.curve_ids,
            section_pcurves: geometry.section_pcurves,
            shared_pcurves: geometry.shared_pcurves,
            image_pcurves: geometry.image_pcurves,
            block_pcurves: geometry.block_pcurves,
            vref_of: Vec::new(),
            retolerated: BTreeMap::new(),
            merged_into: BTreeMap::new(),
            sub_edges: BTreeMap::new(),
            touched: BTreeSet::new(),
            alias_uses: BTreeMap::new(),
            alias_of: BTreeMap::new(),
            bridge_rulings: BTreeMap::new(),
            edge_tolerance: BTreeMap::new(),
            kept: Vec::new(),
            face_pieces: BTreeMap::new(),
            slits: Vec::new(),
            cut_contacts,
            dropped_on: false,
            outside: vec![false; operands.bodies.len()],
        }
    }

    /// Realise the decomposition and select the pieces to keep.
    fn select_pieces(&mut self, meter: &mut Meter<'_>) -> Result<(), OpError> {
        self.realise_vertices()?;
        self.sub_edges()?;
        self.aliases();
        self.raise_tolerances()?;
        self.slits = self.contacts()?;
        self.select(meter)
    }

    /// Order the shells of the selected pieces and plan their assembly.
    fn select_and_plan(&mut self, meter: &mut Meter<'_>) -> Result<Selected, OpError> {
        self.select_pieces(meter)?;
        let mut shells = self.shells(meter)?;
        let mut lump_of = vec![0; shells.len()];
        if shells.len() > 1 {
            (shells, lump_of) = self.lump_order(shells)?;
            self.check_shared_contacts(&shells, Some(&lump_of))?;
        }
        self.slits(&shells, &lump_of)?;
        let point_contacts = self.point_contacts(&shells, &lump_of);
        let plan = self.assembly(&shells)?;
        Ok(Selected {
            shells,
            lump_of,
            plan,
            point_contacts,
        })
    }
}

/// [`boolean_each`] with, per result, which operands have a piece of
/// their boundary outside the others (`outside[side]`): an operand with
/// none lies wholly inside the rest.
pub(super) fn boolean_each_witnessed(
    m: &mut Model,
    i: &Interferences,
    ops: &[Op],
    meter: &mut Meter<'_>,
) -> Result<Vec<(Body, Provenance, Vec<bool>)>, OpError> {
    let operands = Operands::read(m, i.operands.clone())?;
    let contacts = CutContacts::new();
    m.transaction(|m| {
        let mut results = Vec::with_capacity(ops.len());
        for &op in ops {
            results.push(one_result(m, i, op, &operands, &contacts, meter)?);
        }
        Ok(results)
    })
}

/// The result of `op` over `i`: its section geometry added to `m`, the
/// pieces selected and assembled, and the provenance written against the
/// operands.
fn one_result(
    m: &mut Model,
    i: &Interferences,
    op: Op,
    operands: &Operands,
    contacts: &CutContacts,
    meter: &mut Meter<'_>,
) -> Result<(Body, Provenance, Vec<bool>), OpError> {
    let precision = m.precision();
    let adjusted = if op == Op::Fuse {
        narrow_tangent_cap(m, i, meter)?
    } else {
        None
    };
    let i = adjusted.as_ref().map_or(i, |cap| &cap.interferences);
    let rulings = if op == Op::Fuse {
        bridge_rulings(m, i, &operands.shell_of, &operands.faces, meter)?
    } else {
        BTreeMap::new()
    };
    let geometry = SectionGeometry::add(m, i, &rulings);
    let mut b = Build::new(m, i, op, operands, geometry, contacts);
    b.bridge_rulings = rulings;
    b.written_direction = adjusted.as_ref().map(|cap| (cap.side, cap.ruling));
    let Selected {
        shells,
        lump_of,
        plan,
        point_contacts,
    } = b.select_and_plan(meter)?;
    let Build {
        outside,
        face_pieces,
        vref_of,
        merged_into,
        sub_edges,
        alias_of,
        bridge_rulings,
        kept,
        ..
    } = b;

    let (builder, slots) = Builder::assemble(m, precision.default_tolerance, plan.assembly)?;
    let built = builder.finish(m, BodyKind::Solid)?;

    // Copies follow the kept id (where present), in shell order.
    let mut out_vertex = BTreeMap::new();
    for &v in &plan.kept_vertices {
        out_vertex.insert(VRef::Existing(v), vec![v]);
    }
    for (&(v, _), &slot) in plan.new_vertices.iter().zip(&slots.vertices) {
        out_vertex.entry(v).or_default().push(built.vertices[&slot]);
    }
    let mut out_edge = BTreeMap::new();
    for &e in &plan.kept_edges {
        out_edge.insert(ERef::Sub { edge: e, index: 0 }, vec![e]);
    }
    for (&(e, _), &slot) in plan.new_edges.iter().zip(&slots.edges) {
        out_edge.entry(e).or_default().push(built.edges[&slot]);
    }
    // Face slots follow the assembly's shells; `plan.faces` is the kept
    // piece behind each.
    let out_faces: BTreeMap<usize, FaceId> = plan
        .faces
        .iter()
        .copied()
        .zip(slots.faces.iter().flatten().map(|&slot| built.faces[&slot]))
        .collect();
    // A loop with near-joined pcurves can gain or lose sampled area when
    // assembly rotates its coedges. Check the same stored loop as L4.
    for (index, piece) in kept.iter().enumerate() {
        let Some((pcurve, orientation)) = piece.seam_section else {
            continue;
        };
        let face = out_faces
            .get(&index)
            .copied()
            .ok_or(OpError::Internal(Fault::Invariant {
                what: "the selected seam strip's face",
            }))?;
        let face = m.face(face)?;
        let ring = face
            .loops()
            .iter()
            .find(|ring| {
                ring.coedges()
                    .iter()
                    .any(|u| u.pcurve() == pcurve && u.orientation() == orientation)
            })
            .ok_or(OpError::Internal(Fault::Invariant {
                what: "the selected seam strip's loop",
            }))?;
        if !arris_check::loop_clears_l4(m, face, ring)? {
            return Err(OpError::Internal(Fault::Split(SplitFault::NoInterior {
                face: piece.face.id,
            })));
        }
    }
    point_slits(m, &kept, &out_faces, point_contacts, meter)?;
    let vertex_id = |v| out_vertex.get(&v).map_or(&[][..], Vec::as_slice);
    let edge_id = |e| {
        let e = alias_of.get(&e).copied().unwrap_or(e);
        out_edge.get(&e).map_or(&[][..], Vec::as_slice)
    };

    let operand = |side: usize| rebuild::OperandWrite {
        body: operands.bodies[side],
        policy: op.policy(side),
        vertices: &operands.vertices[side],
        edges: &operands.edges[side],
        faces: &operands.faces[side],
        shells: &operands.shells[side],
        shell_of: &operands.shell_of[side],
    };
    let operand_writes: Vec<rebuild::OperandWrite<'_>> =
        (0..operands.bodies.len()).map(operand).collect();
    let mut p = rebuild::write_provenance(
        &operand_writes,
        built.body,
        &sub_edges,
        &merged_into,
        &vref_of,
        vertex_id,
        edge_id,
        &face_pieces,
        &out_faces,
        &kept,
        &shells,
        &built.shells,
    );
    generated_vertices(&mut p, i, &vref_of, &out_vertex);
    generated_sections(&mut p, i, edge_id, &bridge_rulings);
    inherited_contact(
        m, built.body, operands, &kept, &shells, &lump_of, &out_faces, &p, meter,
    )?;
    check_new_coincidences(m, built.body, operands, &p)?;
    crate::verify(m, built.body)?;
    Ok((built.body, p, outside))
}

/// Apply V4 to new vertex pairs. Some checker-valid operands already
/// contain unjoined vertices within tolerance, so an unchanged pair
/// from one input shell is allowed to survive.
fn check_new_coincidences(
    m: &Model,
    body: Body,
    operands: &Operands,
    p: &Provenance,
) -> Result<(), OpError> {
    let mut pairs: BTreeSet<_> = coincident_vertices(m, body)?.into_iter().collect();
    if pairs.is_empty() {
        return Ok(());
    }
    for &operand in &operands.bodies {
        for [u, v] in coincident_vertices(m, operand)? {
            let originals = [m.vertex(u)?.point(), m.vertex(v)?.point()];
            let images = |id| {
                p.modified_from(forward(id))
                    .iter()
                    .filter_map(|image| match image.id {
                        EntityId::Vertex(image) => Some(image),
                        _ => None,
                    })
                    .chain(std::iter::once(id))
            };
            for a in images(u) {
                for b in images(v) {
                    let pair = [a.min(b), a.max(b)];
                    if pairs.contains(&pair)
                        && [m.vertex(a)?.point(), m.vertex(b)?.point()] == originals
                    {
                        pairs.remove(&pair);
                    }
                }
            }
        }
    }
    if let Some(pair) = pairs.first() {
        let mut sources = Vec::new();
        for &vertex in pair {
            let from = sources.len();
            let output = forward(vertex);
            for side in 0..operands.bodies.len() {
                sources.extend(operands.contact_origins(side, output, p));
            }
            if sources.len() == from {
                sources.extend(p.origins(output).into_iter().filter_map(
                    |(_, origin)| match origin {
                        Origin::Entity(entity) => Some(entity),
                        Origin::Role(_) => None,
                    },
                ));
            }
        }
        if sources.is_empty() {
            sources.extend(operands.bodies.iter().copied().map(Shape::from));
        }
        return Err(non_manifold(sources));
    }
    Ok(())
}

/// Refuse an isolated contact that survives on both faces of one lump.
/// Read the output trims so a later operand can remove the contact.
fn point_slits(
    model: &Model,
    kept: &[Kept],
    out_faces: &BTreeMap<usize, FaceId>,
    contacts: Vec<PointContact>,
    meter: &mut Meter<'_>,
) -> Result<(), OpError> {
    let mut domains = BTreeMap::new();
    for PointContact { pieces, point } in contacts {
        meter.tick()?;
        let mut on = [None; 2];
        for (i, piece) in pieces.into_iter().enumerate() {
            let &face = out_faces
                .get(&piece)
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a touching piece's output face",
                }))?;
            let domain = match domains.entry(face) {
                std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
                std::collections::btree_map::Entry::Vacant(slot) => {
                    let tolerance = model.face(face)?.tolerance();
                    slot.insert(FaceDomain::of(model, face, tolerance)?)
                }
            };
            on[i] = domain.entity_at_contact(model, point)?;
        }
        if let [Some(a), Some(b)] = on
            && a != b
        {
            return Err(OpError::Degenerate {
                entities: pieces.map(|k| Shape::from(kept[k].face)).to_vec(),
                reason: Reason::Boolean(BooleanReason::TangentContact),
            });
        }
    }
    Ok(())
}

/// A contact may lie between two shells of one operand, whose faces
/// the pave does not compare. When their surviving pieces join into one
/// lump, test the built topology and face regions for contacts that
/// remain exposed.
#[allow(clippy::too_many_arguments)]
fn inherited_contact(
    m: &Model,
    body: Body,
    operands: &Operands,
    kept: &[Kept],
    shells: &[Vec<usize>],
    lump_of: &[usize],
    out_faces: &BTreeMap<usize, FaceId>,
    provenance: &Provenance,
    meter: &mut Meter<'_>,
) -> Result<(), OpError> {
    if operands.shells.iter().all(|shells| shells.len() < 2) {
        return Ok(());
    }
    let mut source = BTreeMap::new();
    let mut by_lump_and_operand = BTreeMap::<_, BTreeMap<ShellId, Vec<FaceId>>>::new();
    for (shell, &lump) in shells.iter().zip(lump_of) {
        for &k in shell {
            let piece = &kept[k];
            if operands.shells[piece.side].len() < 2 {
                continue;
            }
            let input_shell = operands.shell_of[piece.side]
                .get(&piece.face.id)
                .copied()
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a kept face's operand shell",
                }))?;
            let output = out_faces
                .get(&k)
                .copied()
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a kept face's output id",
                }))?;
            source.insert(output, piece.face);
            by_lump_and_operand
                .entry((lump, piece.side))
                .or_default()
                .entry(input_shell)
                .or_default()
                .push(output);
        }
    }
    let mut pairs = Vec::new();
    for (&(_, side), groups) in &by_lump_and_operand {
        if groups.len() < 2 {
            continue;
        }
        let boundaries: Vec<_> = groups
            .values()
            .map(|faces| Ok((faces, ContactBoundary::of(m, faces)?)))
            .collect::<Result<_, OpError>>()?;
        for (i, (faces, boundary)) in boundaries.iter().enumerate() {
            for (other_faces, other_boundary) in boundaries.iter().skip(i + 1) {
                if let Some(copies) = boundary.contact(m, other_boundary, meter)? {
                    let origins =
                        copies
                            .into_iter()
                            .zip([faces, other_faces])
                            .flat_map(|(copy, faces)| {
                                let mut origins = operands.contact_origins(side, copy, provenance);
                                if origins.is_empty() {
                                    origins.extend(
                                        faces
                                            .first()
                                            .and_then(|face| source.get(face))
                                            .copied()
                                            .map(Shape::from),
                                    );
                                }
                                origins
                            });
                    return Err(non_manifold(origins));
                }
                for &a in faces.iter() {
                    pairs.extend(other_faces.iter().map(|&b| [a, b]));
                }
            }
        }
    }
    if pairs.is_empty() {
        return Ok(());
    }
    let touch = first_touching_face_pair_metered(m, body, &pairs, meter).map_err(|e| match e {
        TouchingFacePairError::NotFound(e) => OpError::from(e),
        TouchingFacePairError::Interrupted(stop) => OpError::from(stop),
    })?;
    if let Some([a, b]) = touch {
        let input = |face| {
            source
                .get(&face)
                .copied()
                .map(Shape::from)
                .ok_or(OpError::Internal(Fault::Invariant {
                    what: "a touching output face's operand face",
                }))
        };
        return Err(OpError::Degenerate {
            entities: vec![input(a)?, input(b)?],
            reason: Reason::Boolean(BooleanReason::TangentContact),
        });
    }
    Ok(())
}

/// The boundary entities still reached by one input shell's pieces.
struct ContactBoundary {
    edges: BTreeSet<EdgeId>,
    vertices: BTreeSet<VertexId>,
}

impl ContactBoundary {
    fn of(m: &Model, faces: &[FaceId]) -> Result<Self, OpError> {
        let mut edges = BTreeSet::new();
        let mut vertices = BTreeSet::new();
        for &face in faces {
            for use_ in m.face(face)?.loops().iter().flat_map(|l| l.coedges()) {
                if edges.insert(use_.edge()) {
                    let edge = m.edge(use_.edge())?;
                    vertices.extend([edge.start(), edge.end()]);
                }
            }
        }
        Ok(Self { edges, vertices })
    }

    /// Two distinct edge pieces on one curve, or two distinct vertices
    /// at one point. Shared output ids are ordinary shell adjacency.
    fn contact(
        &self,
        m: &Model,
        other: &Self,
        meter: &mut Meter<'_>,
    ) -> Result<Option<[Shape; 2]>, OpError> {
        for &a in &self.edges {
            let edge_a = m.edge(a)?;
            let Some((id_a, range_a)) = edge_a.curve() else {
                continue;
            };
            let curve_a = m.curve(id_a)?;
            let bounds_a = curve_a.bounds(range_a);
            for &b in &other.edges {
                meter.tick()?;
                if a == b {
                    continue;
                }
                let edge_b = m.edge(b)?;
                let Some((id_b, range_b)) = edge_b.curve() else {
                    continue;
                };
                if id_a == id_b && range_a == range_b {
                    return Ok(Some([forward(a), forward(b)]));
                }
                let curve_b = m.curve(id_b)?;
                let tolerance = edge_a.tolerance().max(edge_b.tolerance());
                if let (Some(bounds_a), Some(bounds_b)) = (bounds_a, curve_b.bounds(range_b))
                    && !bounds_a.inflated(tolerance).intersects(&bounds_b)
                {
                    continue;
                }
                if (trim_enters(curve_a, range_a, curve_b, range_b, tolerance)
                    || trim_enters(curve_b, range_b, curve_a, range_a, tolerance))
                    && curves_coincide(
                        curve_a,
                        curve_b,
                        Tolerance::new(tolerance, m.precision().angular_tolerance),
                        meter,
                    )
                    .map_err(crate::error::fault_of)?
                {
                    return Ok(Some([forward(a), forward(b)]));
                }
            }
        }
        for &a in &self.vertices {
            let va = m.vertex(a)?;
            for &b in &other.vertices {
                meter.tick()?;
                if a != b && va.point() == m.vertex(b)?.point() {
                    return Ok(Some([forward(a), forward(b)]));
                }
            }
        }
        Ok(None)
    }
}

/// Overlapping trims have an interior sample or an end in the other's
/// interior. Exclude the tolerance band of the ends, where neighboring
/// pieces of one curve can meet at their common vertex.
fn trim_enters(a: &Curve, ra: Interval, b: &Curve, rb: Interval, tolerance: f64) -> bool {
    [ra.lo(), ra.midpoint(), ra.hi()].into_iter().any(|t| {
        let Ok(projected) = b.project(a.point(t)) else {
            return false;
        };
        let t = b.period().map_or(projected.t, |period| {
            arris_math::wrap_into(projected.t, rb.lo(), period)
        });
        let speed = b.eval(t).d1.norm();
        projected.distance <= tolerance
            && (t - rb.lo()) * speed > tolerance
            && (rb.hi() - t) * speed > tolerance
    })
}

/// Records what generated each section vertex the result made: the
/// edges and faces its hits, crossings, section crossings, triple
/// points or curve starts lie on.
fn generated_vertices(
    p: &mut Provenance,
    i: &Interferences,
    vref_of: &[VRef],
    out_vertex: &BTreeMap<VRef, Vec<VertexId>>,
) {
    for (k, v) in i.vertices.iter().enumerate() {
        let VRef::Section(_) = vref_of[k] else {
            continue;
        };
        let Some(ids) = out_vertex.get(&vref_of[k]) else {
            continue;
        };
        for &id in ids {
            match v.source {
                VertexSource::Hits | VertexSource::SectionCrossing | VertexSource::TriplePoint => {
                    for &h in &v.hits {
                        p.add_generated(forward(i.hits[h].edge), forward(id));
                        p.add_generated(forward(i.hits[h].face), forward(id));
                    }
                    for &x in &v.crossings {
                        p.add_generated(forward(i.crossings[x].a), forward(id));
                        p.add_generated(forward(i.crossings[x].b), forward(id));
                    }
                    for &x in &v.section_crossings {
                        let pair = &i.pairs[i.section_crossings[x].pair];
                        p.add_generated(forward(pair.a), forward(id));
                        p.add_generated(forward(pair.b), forward(id));
                    }
                    for &x in &v.triple_points {
                        let q = &i.triple_points[x];
                        let pair = &i.pairs[q.pair];
                        p.add_generated(forward(pair.a), forward(id));
                        p.add_generated(forward(pair.b), forward(id));
                        p.add_generated(forward(q.face), forward(id));
                    }
                }
                VertexSource::CurveStart { pair, .. } => {
                    p.add_generated(forward(i.pairs[pair].a), forward(id));
                    p.add_generated(forward(i.pairs[pair].b), forward(id));
                }
                // Always an operand's vertex, never a new one.
                VertexSource::Singular => {}
            }
        }
    }
}

/// Records the pair's faces and every shared face as sources of a
/// retained section, including the wall of an inherited seam that
/// represents it. The sections are in curve and block order, so each
/// pair's generated edges reach the record in split order (ADR-0009).
fn generated_sections<'a>(
    p: &mut Provenance,
    i: &Interferences,
    edge_id: impl Fn(ERef) -> &'a [EdgeId],
    bridge_rulings: &BTreeMap<usize, BridgeRuling>,
) {
    for (k, s) in i.sections.iter().enumerate() {
        let pair = &i.pairs[i.curves[s.curve].pair];
        for &id in edge_id(ERef::Section(k)) {
            p.add_generated(forward(pair.a), forward(id));
            p.add_generated(forward(pair.b), forward(id));
            for u in &s.shared {
                p.add_generated(forward(u.face), forward(id));
            }
            if let Some(ruling) = bridge_rulings.get(&k) {
                p.add_generated(forward(ruling.seam_wall), forward(id));
            }
        }
    }
}

impl Build<'_> {
    /// `shells` reordered lump by lump — each outer shell, then the voids
    /// whose innermost container it is (ADR-0006) — by assembling them once
    /// into a copy of the model and reading `arris_check::lumps` of that
    /// body: the order B1 proves, from the code that proves it. The copy
    /// is dropped; the model is only read (a rolled-back transaction on the
    /// real model would need `&mut` where `Build` lends `&'m` borrows of it
    /// to its other methods). Errors: the builder's refusal,
    /// and [`Fault::Lumps`] when the shells do not nest or the nesting is
    /// undecided. Also the lump of each shell of the reordered result.
    fn lump_order(
        &self,
        shells: Vec<Vec<usize>>,
    ) -> Result<(Vec<Vec<usize>>, Vec<usize>), OpError> {
        let plan = self.assembly(&shells)?;
        let mut scratch = self.m.clone();
        let built = Builder::assemble(&scratch, self.precision.default_tolerance, plan.assembly)?
            .0
            .finish(&mut scratch, BodyKind::Solid)?;
        let found = lumps(&scratch, built.body).map_err(|e| OpError::Internal(Fault::Lumps(e)))?;
        let index: BTreeMap<ShellId, usize> = built
            .shells
            .iter()
            .enumerate()
            .map(|(i, &s)| (s, i))
            .collect();
        let mut shells: Vec<Option<Vec<usize>>> = shells.into_iter().map(Some).collect();
        // `lumps` names every shell once, as an outer shell or a void of
        // one, so every shell is taken.
        let mut ordered = Vec::with_capacity(shells.len());
        let mut lump_of = Vec::with_capacity(shells.len());
        for (lump, found) in found.iter().enumerate() {
            for s in core::iter::once(&found.outer).chain(&found.voids) {
                let taken = index
                    .get(&s.id)
                    .and_then(|&i| shells.get_mut(i).and_then(Option::take));
                if let Some(pieces) = taken {
                    ordered.push(pieces);
                    lump_of.push(lump);
                }
            }
        }
        Ok((ordered, lump_of))
    }

    /// The assembly of the kept pieces: a vertex spec for every new
    /// vertex they reach, an edge spec for every new edge piece, a face
    /// spec per piece — `Keep` for a whole untouched face of a `Reuse`
    /// operand — shell by shell in `shells`' order, in a deterministic
    /// order. `rebuild::assembly` does the work; this is the boolean's
    /// `Build` handed to it as explicit pieces and a per-operand policy.
    fn assembly(&self, shells: &[Vec<usize>]) -> Result<Plan, OpError> {
        let policy: Vec<Policy> = (0..self.bodies.len())
            .map(|side| self.op.policy(side))
            .collect();
        let section_vertices: Vec<NewVertex> = self
            .i
            .vertices
            .iter()
            .map(|v| NewVertex {
                point: v.point,
                tolerance: v.tolerance,
            })
            .collect();
        let section_edges: Vec<NewSection> = self
            .i
            .sections
            .iter()
            .map(|s| NewSection {
                curve: self.curve_ids[s.curve],
                range: s.range,
                start: self.vref_of[s.start],
                end: self.vref_of[s.end],
                tolerance: s.tolerance,
            })
            .collect();
        rebuild::assembly(
            self.m,
            &policy,
            &self.vertices,
            &self.edges,
            &self.sub_edges,
            &self.touched,
            &self.retolerated,
            &self.edge_tolerance,
            &section_vertices,
            &section_edges,
            &self.kept,
            shells,
        )
    }
}

#[cfg(test)]
mod tests {
    static EMPTY_CONTACTS: super::CutContacts = super::CutContacts::new();

    use arris_debug::{corpus, fixtures, sample};
    use arris_geom::Curve;
    use arris_math::{Axis, Control, Frame, Meter, Point3, Vec3};
    use arris_topo::{Body, Model};

    use super::{Build, ERef, Interferences, Op, Operands, SectionGeometry, boolean_each};
    use crate::boolean::{common, cut, pave};
    use crate::error::{InputReason, OpError, Reason};
    use crate::measure::mass_properties;
    use crate::{primitive_box, primitive_cylinder};

    fn selected<'m>(m: &'m mut Model, i: &'m Interferences, op: Op) -> Build<'m> {
        let operands = Operands::read(m, i.operands.clone()).unwrap();
        let geometry = SectionGeometry::add(m, i, &Default::default());
        let mut build = Build::new(m, i, op, &operands, geometry, &EMPTY_CONTACTS);
        build
            .select_pieces(&mut Meter::new(&Control::NONE))
            .unwrap();
        build
    }

    fn names_contact(build: &Build<'_>, edge: ERef, error: OpError) {
        let entities = build.edge_entities(edge);
        assert!(!entities.is_empty());
        assert_eq!(
            error,
            OpError::Degenerate {
                entities,
                reason: Reason::Input(InputReason::NonManifold),
            }
        );
    }

    #[test]
    fn pairing_an_edge_between_two_boxes_finds_each_box_shell() {
        let dir = fixtures::corpus_root().join("boolean/edge-touching-fuse");
        let inputs = corpus::inputs(&dir, "default").unwrap();
        let (a, b) = inputs.operands().unwrap();
        let mut m = inputs.model;
        let i = pave::build(&m, &[a, b], &mut Meter::new(&Control::NONE)).unwrap();
        let build = selected(&mut m, &i, Op::Fuse);
        let (shells, contacts) = build
            .shell_components(&mut Meter::new(&Control::NONE))
            .unwrap();
        assert_eq!(shells.len(), 2);
        for (side, shell) in shells.iter().enumerate() {
            assert_eq!(shell.len(), 6);
            assert!(shell.iter().all(|&piece| build.kept[piece].side == side));
        }
        let [edge] = contacts[..] else {
            panic!("one contact edge: {contacts:?}");
        };
        assert_eq!(
            build.shells(&mut Meter::new(&Control::NONE)).unwrap(),
            shells
        );
        // The same shell partition is forbidden if both shells are
        // assigned to one lump (as with a touching outer and void).
        let error = build
            .check_shared_contacts(&shells, Some(&[0, 0]))
            .unwrap_err();
        names_contact(&build, edge, error);
    }

    #[test]
    fn shells_in_one_lump_cannot_share_a_point() {
        let mut m = Model::default();
        let corner = Point3::new(1.0, 1.0, 1.0);
        let (a, _) = primitive_box(&mut m, Point3::origin(), corner, &Control::NONE).unwrap();
        let (b, _) =
            primitive_box(&mut m, corner, Point3::new(2.0, 2.0, 2.0), &Control::NONE).unwrap();
        let i = pave::build(&m, &[a, b], &mut Meter::new(&Control::NONE)).unwrap();
        let build = selected(&mut m, &i, Op::Fuse);
        let (shells, contacts) = build
            .shell_components(&mut Meter::new(&Control::NONE))
            .unwrap();
        assert_eq!(shells.len(), 2);
        assert!(contacts.is_empty());
        let point = i.vertices.iter().position(|v| v.point == corner).unwrap();
        let entities = build.vertex_entities(build.vref_of[point]);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            build.check_shared_contacts(&shells, Some(&[0, 0])),
            Err(OpError::Degenerate {
                reason: Reason::Input(InputReason::NonManifold),
                entities,
            })
        );
    }

    #[test]
    fn pairing_the_edge_of_two_pockets_leaves_both_pairs_in_one_shell() {
        let dir = fixtures::corpus_root().join("boolean/pockets-touching-edge-cut-many");
        let inputs = corpus::inputs(&dir, "default").unwrap();
        let (plate, tools) = inputs.cut_operands().unwrap();
        let mut m = inputs.model;
        let bodies = core::iter::once(plate).chain(tools).collect::<Vec<_>>();
        let i = pave::build(&m, &bodies, &mut Meter::new(&Control::NONE)).unwrap();
        let build = selected(&mut m, &i, Op::Cut);
        let (shells, contacts) = build
            .shell_components(&mut Meter::new(&Control::NONE))
            .unwrap();
        assert_eq!(shells, vec![(0..build.kept.len()).collect::<Vec<_>>()]);
        let [edge] = contacts[..] else {
            panic!("one contact edge: {contacts:?}");
        };
        let uses: Vec<_> = build
            .kept
            .iter()
            .enumerate()
            .flat_map(|(k, piece)| piece.loops.iter().flatten().map(move |u| (k, u)))
            .filter(|(_, u)| u.edge == edge)
            .collect();
        let pairs = build.radial_pairs(edge, &uses).unwrap();
        assert_eq!(pairs.len(), 2);
        for [a, b] in pairs {
            let mut sides = [build.kept[a].side, build.kept[b].side];
            sides.sort();
            assert_eq!(sides, [1, 2]);
        }
        names_contact(
            &build,
            edge,
            build.shells(&mut Meter::new(&Control::NONE)).unwrap_err(),
        );
    }

    #[test]
    fn a_radial_tie_names_the_contact_edge() {
        let mut m = Model::default();
        let a = Frame::from_z(Point3::origin(), Vec3::z()).unwrap();
        let b = Frame::from_orthonormal(
            Point3::new(2.0, 0.0, 0.0),
            -Vec3::x(),
            -Vec3::y(),
            Vec3::z(),
        )
        .unwrap();
        let a = sample::cylinder_in(&mut m, a, 1.0, 5.0).unwrap();
        let b = sample::cylinder_in(&mut m, b, 1.0, 5.0).unwrap();
        let [a_seam, b_seam] = [a, b].map(|body| {
            let seam = m
                .edges(body)
                .unwrap()
                .into_iter()
                .find(|e| {
                    let (curve, _) = m.edge(e.id).unwrap().curve().unwrap();
                    matches!(m.curve(curve).unwrap(), Curve::Line { .. })
                })
                .unwrap();
            ERef::Sub {
                edge: seam.id,
                index: 0,
            }
        });
        let i = pave::build(&m, &[a, b], &mut Meter::new(&Control::NONE)).unwrap();
        let mut build = selected(&mut m, &i, Op::Fuse);
        // Present the four seam uses as one shared edge. The pave model
        // keeps these tangent cylinders' edge copies independent.
        for u in build
            .kept
            .iter_mut()
            .flat_map(|p| p.loops.iter_mut().flatten())
            .filter(|u| u.edge == b_seam)
        {
            u.edge = a_seam;
        }
        names_contact(
            &build,
            a_seam,
            build
                .shell_components(&mut Meter::new(&Control::NONE))
                .unwrap_err(),
        );
    }

    /// A target and a tool, built the same way in whatever model is given.
    type Scene = fn(&mut Model) -> (Body, Body);

    fn boxes(m: &mut Model) -> (Body, Body) {
        let n = &Control::NONE;
        let a = primitive_box(m, Point3::origin(), Point3::new(4.0, 4.0, 4.0), n).unwrap();
        let b = primitive_box(m, Point3::new(1.0, 1.0, 1.0), Point3::new(5.0, 5.0, 5.0), n);
        (a.0, b.unwrap().0)
    }

    fn plate_and_through_hole(m: &mut Model) -> (Body, Body) {
        let n = &Control::NONE;
        let plate = primitive_box(m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), n);
        let tool = primitive_cylinder(m, Axis::z_at(Point3::new(20.0, 15.0, -1.0)), 4.0, 12.0, n);
        (plate.unwrap().0, tool.unwrap().0)
    }

    fn plate_and_blind_pocket(m: &mut Model) -> (Body, Body) {
        let n = &Control::NONE;
        let plate = primitive_box(m, Point3::origin(), Point3::new(40.0, 30.0, 10.0), n);
        let tool = primitive_cylinder(m, Axis::z_at(Point3::new(20.0, 15.0, 4.0)), 4.0, 12.0, n);
        (plate.unwrap().0, tool.unwrap().0)
    }

    fn crossing_cylinders(m: &mut Model) -> (Body, Body) {
        let n = &Control::NONE;
        let a = primitive_cylinder(m, Axis::z_at(Point3::new(0.0, 0.0, -5.0)), 3.0, 10.0, n);
        let axis = Axis::new(Point3::new(-5.0, 0.0, 0.0), arris_math::Vec3::x());
        let b = primitive_cylinder(m, axis.unwrap(), 2.0, 10.0, n);
        (a.unwrap().0, b.unwrap().0)
    }

    /// `boolean_each` over `[Cut, Common]` is the cut and the common run
    /// apart: the same volume, area and counts, both checker-green, and
    /// the two results share no face, edge or vertex the operation made.
    #[test]
    fn a_cut_and_a_common_from_one_decomposition_are_the_two_run_apart() {
        let scenes: [(&str, Scene); 4] = [
            ("overlapping boxes", boxes),
            ("a plate and a through hole", plate_and_through_hole),
            ("a plate and a blind pocket", plate_and_blind_pocket),
            ("crossing cylinders", crossing_cylinders),
        ];
        for (name, scene) in scenes {
            let n = &Control::NONE;
            let mut m = Model::default();
            let (a, b) = scene(&mut m);
            let i = pave::build(&m, &[a, b], &mut Meter::new(n)).unwrap();
            let made =
                boolean_each(&mut m, &i, &[Op::Cut, Op::Common], &mut Meter::new(n)).unwrap();

            let mut apart = Model::default();
            let (a, b) = scene(&mut apart);
            let separate = [
                cut(&mut apart, a, b, n).unwrap().0,
                common(&mut apart, a, b, n).unwrap().0,
            ];
            for (k, ((body, _), alone)) in made.iter().zip(separate).enumerate() {
                let (got, want) = (
                    mass_properties(&m, *body, n).unwrap(),
                    mass_properties(&apart, alone, n).unwrap(),
                );
                assert!(
                    (got.volume - want.volume).abs() <= 1e-9 * want.volume.abs(),
                    "{name} [{k}]: volume {} vs {}",
                    got.volume,
                    want.volume
                );
                assert!(
                    (got.area - want.area).abs() <= 1e-9 * want.area,
                    "{name} [{k}]: area {} vs {}",
                    got.area,
                    want.area
                );
                assert_eq!(
                    m.faces(*body).unwrap().len(),
                    apart.faces(alone).unwrap().len(),
                    "{name} [{k}]: faces"
                );
                assert_eq!(
                    m.edges(*body).unwrap().len(),
                    apart.edges(alone).unwrap().len(),
                    "{name} [{k}]: edges"
                );
                assert!(
                    arris_check::check(&m, *body, arris_check::Level::Full).is_ok(),
                    "{name} [{k}]"
                );
            }
            // Self-contained: an edge both results hold is an operand's,
            // kept by id; everything the operation made is one result's.
            let (first, second) = (m.edges(made[0].0).unwrap(), m.edges(made[1].0).unwrap());
            let operand_edges: Vec<_> = [a, b]
                .iter()
                .flat_map(|&x| m.edges(x).unwrap())
                .map(|e| e.id)
                .collect();
            for e in first.iter().filter(|e| second.iter().any(|o| o.id == e.id)) {
                assert!(
                    operand_edges.contains(&e.id),
                    "{name}: a made edge {:?} is in both results",
                    e.id
                );
            }
        }
    }
}
