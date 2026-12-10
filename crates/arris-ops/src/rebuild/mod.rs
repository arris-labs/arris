//! The keep/regenerate assembly and its provenance writer (ADR-0004): a
//! surviving piece is assembled fresh unless it is a whole face
//! untouched under a `Reuse` operand, in which case it is kept by id;
//! every touched entity's provenance is written from the pieces as they
//! are made. `boolean::result` is the first producer of pieces; a blend
//! is the second, through [`rewrite`] — one operand, its faces kept by
//! id unless replaced, the blend faces added (ADR-0007).

use std::collections::{BTreeMap, BTreeSet};

use arris_geom::Curve2;
use arris_math::{Meter, Point2};
use arris_topo::builder::{
    Assembly, Builder, EdgeKey, EdgeSpec, FaceSpec, UseSpec, VertexKey, VertexSpec, effective_uses,
};
use arris_topo::entity::{BodyKind, Coedge, EdgeGeometry};
use arris_topo::{
    Body, Curve2Id, EdgeId, EntityId, Face as FaceHandle, FaceId, Model, Orientation, Provenance,
    Shape, ShellId, SurfaceId, VertexId,
};

use crate::error::{Fault, OpError};

mod piece;

pub(crate) use piece::{ERef, NewSection, NewVertex, PieceUse, SubEdge, VRef};

/// A `Forward` handle to `id`, as a [`Shape`].
pub(crate) fn forward(id: impl Into<EntityId>) -> Shape {
    Shape::new(id, Orientation::Forward)
}

/// What happens to an operand's entities that survive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Policy {
    /// An untouched entity keeps its id; a piece is `Modified` from its
    /// parent.
    Reuse,
    /// Every entity is `Deleted`; a surviving piece is a new entity
    /// `Generated` from its parent — the tool of a `cut`.
    Regenerate,
}

/// A surviving piece, before assembly.
pub(crate) struct Kept {
    /// Which operand it came from, an index into the operands.
    pub side: usize,
    /// The input face, with the operand's use of it.
    pub face: FaceHandle,
    /// The whole face, untouched and reusable by id.
    pub whole: bool,
    /// The result's use of it.
    pub orientation: Orientation,
    /// In the stored sense.
    pub loops: Vec<Vec<PieceUse>>,
    /// The section use that identifies a loop requiring L4 clearance.
    pub seam_section: Option<(Curve2Id, Orientation)>,
    /// A point strictly inside the piece in the face's own (u, v): the
    /// split order's tiebreak (ADR-0009).
    pub uv: Point2,
    /// The coincident faces of the other operands the piece lies on and
    /// stands in for, when it does.
    pub stands_for: Vec<FaceId>,
}

/// The assembly and the order its new slots were given in.
pub(crate) struct Plan {
    pub assembly: Assembly,
    /// The kept piece behind each face spec, shell by shell in order.
    pub faces: Vec<usize>,
    /// The vertex reference and its shell behind each `VertexSpec::New`, in order.
    pub new_vertices: Vec<(VRef, usize)>,
    /// The edge reference and its shell behind each `EdgeSpec::New`, in order.
    pub new_edges: Vec<(ERef, usize)>,
    /// Operand vertices kept by id.
    pub kept_vertices: BTreeSet<VertexId>,
    /// Operand edges kept by id.
    pub kept_edges: BTreeSet<EdgeId>,
}

/// The assembly of the kept `pieces`: a vertex spec for every new vertex
/// they reach, an edge spec for every new edge piece, a face spec per
/// piece — `Keep` for a whole untouched face of a `Reuse` operand —
/// shell by shell in `shells`' order, in a deterministic order.
#[allow(clippy::too_many_arguments)]
pub(crate) fn assembly(
    m: &Model,
    policy: &[Policy],
    vertices: &[Vec<VertexId>],
    edges: &[Vec<EdgeId>],
    sub_edges: &BTreeMap<EdgeId, Vec<SubEdge>>,
    touched: &BTreeSet<EdgeId>,
    retolerated: &BTreeMap<VertexId, f64>,
    edge_tolerance: &BTreeMap<ERef, f64>,
    section_vertices: &[NewVertex],
    section_edges: &[NewSection],
    pieces: &[Kept],
    shells: &[Vec<usize>],
) -> Result<Plan, OpError> {
    // The operand a vertex belongs to; the last one for none, as the
    // two-operand form had it.
    let side_of_vertex = |v: VertexId| {
        vertices
            .iter()
            .position(|own| own.binary_search(&v).is_ok())
            .unwrap_or(vertices.len() - 1)
    };
    let vertex_new = |v: VRef| match v {
        VRef::Section(_) => true,
        VRef::Existing(id) => {
            retolerated.contains_key(&id) || policy[side_of_vertex(id)] == Policy::Regenerate
        }
    };
    let edge_new =
        |e: EdgeId, side: usize| touched.contains(&e) || policy[side] == Policy::Regenerate;

    let mut used_edges: BTreeMap<ERef, BTreeSet<usize>> = BTreeMap::new();
    for (shell, indices) in shells.iter().enumerate() {
        for piece in indices.iter().filter_map(|&k| pieces.get(k)) {
            for u in piece.loops.iter().flatten() {
                used_edges.entry(u.edge).or_default().insert(shell);
            }
        }
    }
    let missing = |what| OpError::Internal(Fault::Invariant { what });
    let mut used_vertices: BTreeMap<VRef, BTreeSet<usize>> = BTreeMap::new();
    for (&e, owners) in &used_edges {
        let [start, end] = match e {
            ERef::Sub { edge, index } => {
                let s = sub_edges
                    .get(&edge)
                    .and_then(|subs| subs.get(index))
                    .ok_or_else(|| missing("a used edge piece"))?;
                [s.start, s.end]
            }
            ERef::Section(k) => {
                let s = section_edges
                    .get(k)
                    .ok_or_else(|| missing("a used section edge"))?;
                [s.start, s.end]
            }
        };
        for v in [start, end] {
            used_vertices.entry(v).or_default().extend(owners);
        }
    }

    let mut assembly = Assembly::default();
    let mut new_vertices = Vec::new();
    let mut kept_vertices = BTreeSet::new();
    let mut vkey = BTreeMap::new();
    // Preserve the original order of references. For each reference, the
    // first shell can keep the operand id and later shells get copies.
    let mut order: Vec<_> = used_vertices.into_iter().collect();
    order.sort_by_key(|(v, _)| match *v {
        VRef::Section(k) => (0, k, None),
        VRef::Existing(id) => (1, 0, Some(id)),
    });
    for (v, owners) in order {
        for (i, shell) in owners.into_iter().enumerate() {
            if i == 0
                && !vertex_new(v)
                && let VRef::Existing(id) = v
            {
                vkey.insert((v, shell), VertexKey::Kept(id));
                kept_vertices.insert(id);
                continue;
            }
            let (point, tolerance) = match v {
                VRef::Section(k) => {
                    let s = section_vertices
                        .get(k)
                        .ok_or_else(|| missing("a used section vertex"))?;
                    (s.point, s.tolerance)
                }
                VRef::Existing(id) => {
                    let stored = m.vertex(id)?;
                    (
                        stored.point(),
                        retolerated.get(&id).copied().unwrap_or(stored.tolerance()),
                    )
                }
            };
            assembly.vertices.push(VertexSpec::New { point, tolerance });
            vkey.insert((v, shell), VertexKey::New(new_vertices.len()));
            new_vertices.push((v, shell));
        }
    }

    let mut new_edges = Vec::new();
    let mut kept_edges = BTreeSet::new();
    let mut ekey = BTreeMap::new();
    let vertex_key = |v, shell| {
        vkey.get(&(v, shell))
            .copied()
            .ok_or_else(|| missing("a used edge's vertex in its shell"))
    };
    for (side, side_edges) in edges.iter().enumerate() {
        for &e in side_edges {
            let edge = *m.edge(e)?;
            let Some(subs) = sub_edges.get(&e) else {
                return Err(missing("the operand edge pieces"));
            };
            for (index, s) in subs.iter().enumerate() {
                let r = ERef::Sub { edge: e, index };
                let Some(owners) = used_edges.get(&r) else {
                    continue;
                };
                let geometry = match edge.geometry() {
                    EdgeGeometry::Curve { curve, .. } => EdgeGeometry::Curve {
                        curve,
                        range: s.range,
                    },
                    EdgeGeometry::Degenerate { .. } => EdgeGeometry::Degenerate { range: s.range },
                };
                // Images and common blocks can raise the edge's own tolerance.
                let tolerance = edge_tolerance
                    .get(&r)
                    .map_or(edge.tolerance(), |t| t.max(edge.tolerance()));
                for (i, &shell) in owners.iter().enumerate() {
                    let start = vertex_key(s.start, shell)?;
                    let end = vertex_key(s.end, shell)?;
                    if i == 0
                        && index == 0
                        && !edge_new(e, side)
                        && start == VertexKey::Kept(edge.start())
                        && end == VertexKey::Kept(edge.end())
                    {
                        ekey.insert((r, shell), EdgeKey::Kept(e));
                        kept_edges.insert(e);
                        continue;
                    }
                    assembly.edges.push(EdgeSpec::New {
                        geometry,
                        start,
                        end,
                        tolerance,
                    });
                    ekey.insert((r, shell), EdgeKey::New(new_edges.len()));
                    new_edges.push((r, shell));
                }
            }
        }
    }
    for (k, s) in section_edges.iter().enumerate() {
        let r = ERef::Section(k);
        for &shell in used_edges.get(&r).into_iter().flatten() {
            assembly.edges.push(EdgeSpec::New {
                geometry: EdgeGeometry::Curve {
                    curve: s.curve,
                    range: s.range,
                },
                start: vertex_key(s.start, shell)?,
                end: vertex_key(s.end, shell)?,
                tolerance: s.tolerance,
            });
            ekey.insert((r, shell), EdgeKey::New(new_edges.len()));
            new_edges.push((r, shell));
        }
    }

    let mut face_pieces = Vec::with_capacity(pieces.len());
    for (shell, indices) in shells.iter().enumerate() {
        let mut faces = Vec::with_capacity(indices.len());
        for &k in indices {
            let Some(piece) = pieces.get(k) else {
                continue;
            };
            face_pieces.push(k);
            let edge_key = |u: &PieceUse| {
                ekey.get(&(u.edge, shell))
                    .copied()
                    .ok_or_else(|| missing("a face use's edge in its shell"))
            };
            if piece.whole
                && piece
                    .loops
                    .iter()
                    .flatten()
                    .all(|u| matches!(edge_key(u), Ok(EdgeKey::Kept(_))))
            {
                faces.push(FaceSpec::Keep(FaceHandle::new(
                    piece.face.id,
                    piece.orientation,
                )));
                continue;
            }
            let entity = m.face(piece.face.id)?;
            let loops = piece
                .loops
                .iter()
                .map(|l| {
                    let uses = l
                        .iter()
                        .map(|u| Ok((edge_key(u)?, u.orientation, u.pcurve)))
                        .collect::<Result<Vec<_>, OpError>>()?;
                    Ok(effective_uses(piece.orientation, uses)
                        .into_iter()
                        .map(|(edge, orientation, pcurve)| UseSpec {
                            edge,
                            orientation,
                            pcurve,
                        })
                        .collect())
                })
                .collect::<Result<_, OpError>>()?;
            faces.push(FaceSpec::New {
                surface: entity.surface(),
                orientation: piece.orientation,
                loops,
                tolerance: entity.tolerance(),
            });
        }
        assembly.shells.push(faces);
    }
    Ok(Plan {
        assembly,
        faces: face_pieces,
        new_vertices,
        new_edges,
        kept_vertices,
        kept_edges,
    })
}

/// One operand's entities as the provenance writer needs them.
pub(crate) struct OperandWrite<'a> {
    /// The operand body.
    pub body: Body,
    /// Its policy.
    pub policy: Policy,
    /// Its vertices, ascending.
    pub vertices: &'a [VertexId],
    /// Its edges, in iteration order.
    pub edges: &'a [EdgeId],
    /// Its faces with their uses, in iteration order.
    pub faces: &'a [FaceHandle],
    /// Its shells, before the operation.
    pub shells: &'a [ShellId],
    /// The shell each of its faces belongs to.
    pub shell_of: &'a BTreeMap<FaceId, ShellId>,
}

/// The provenance of a keep/regenerate assembly: every operand entity
/// recorded deleted, modified into its images, or generated into them
/// by `operand.policy`, every result shell related to the operand
/// shells its pieces came from, and a piece standing for a coincident
/// face `Generated` from it. Callers with their own reasons for a new
/// vertex or edge — the boolean's section geometry — add those records
/// on top of the one this returns.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_provenance<'a>(
    operands: &[OperandWrite<'_>],
    built_body: Body,
    sub_edges: &BTreeMap<EdgeId, Vec<SubEdge>>,
    merged_into: &BTreeMap<VertexId, usize>,
    vref_of: &[VRef],
    vertex_id: impl Fn(VRef) -> &'a [VertexId],
    edge_id: impl Fn(ERef) -> &'a [EdgeId],
    face_pieces: &BTreeMap<FaceId, (bool, Vec<usize>)>,
    out_faces: &BTreeMap<usize, FaceId>,
    kept: &[Kept],
    shells: &[Vec<usize>],
    built_shells: &[ShellId],
) -> Provenance {
    let mut p = Provenance::new();
    for operand in operands {
        let policy = operand.policy;
        let body = operand.body;
        let record = |p: &mut Provenance, input: Shape, images: Vec<Shape>| match policy {
            Policy::Reuse => {
                if images.is_empty() {
                    p.add_deleted(input);
                } else if images != [input] {
                    for image in images {
                        p.add_modified(input, image);
                    }
                }
            }
            Policy::Regenerate => {
                p.add_deleted(input);
                for image in images {
                    p.add_generated(input, image);
                }
            }
        };
        for &v in operand.vertices {
            let image = match merged_into.get(&v) {
                Some(&k) => vertex_id(vref_of[k]),
                None => vertex_id(VRef::Existing(v)),
            };
            record(
                &mut p,
                forward(v),
                image.iter().copied().map(forward).collect(),
            );
        }
        // An edge's pieces are recorded in split order (ADR-0009): the
        // sub-edge index ascends along the edge's own curve from its
        // range's start, so `0..n` is that order and the record keeps it.
        for &e in operand.edges {
            let n = sub_edges.get(&e).map_or(0, Vec::len);
            let mut images: Vec<Shape> = Vec::new();
            for index in 0..n {
                for &id in edge_id(ERef::Sub { edge: e, index }) {
                    let image = forward(id);
                    if !images.contains(&image) {
                        images.push(image);
                    }
                }
            }
            record(&mut p, forward(e), images);
        }
        for f in operand.faces {
            let images: Vec<Shape> = face_pieces
                .get(&f.id)
                .map(|(_, pieces)| {
                    pieces
                        .iter()
                        .filter_map(|k| out_faces.get(k))
                        .map(|&id| forward(id))
                        .collect()
                })
                .unwrap_or_default();
            record(&mut p, forward(f.id), images);
        }
        if policy == Policy::Regenerate {
            for &s in operand.shells {
                p.add_deleted(forward(s));
            }
        }
        match policy {
            Policy::Reuse => p.add_modified(forward(body.id), forward(built_body.id)),
            Policy::Regenerate => p.add_deleted(forward(body.id)),
        }
    }
    // A result shell is `Modified` from every shell of a kept-by-id
    // operand a piece of it came from, and one made of a cut tool's
    // pieces alone is `Generated` from the tool's shell; a shell of a
    // kept-by-id operand no result shell came from is gone.
    let mut reached: BTreeSet<ShellId> = BTreeSet::new();
    for (pieces, &out) in shells.iter().zip(built_shells) {
        let mut from: Vec<BTreeSet<ShellId>> = vec![BTreeSet::new(); operands.len()];
        for piece in pieces.iter().filter_map(|&k| kept.get(k)) {
            if let Some(&s) = operands[piece.side].shell_of.get(&piece.face.id) {
                from[piece.side].insert(s);
            }
        }
        let reused: Vec<ShellId> = (0..operands.len())
            .filter(|&side| operands[side].policy == Policy::Reuse)
            .flat_map(|side| from[side].iter().copied())
            .collect();
        if reused.is_empty() {
            for s in from.iter().flatten() {
                p.add_generated(forward(*s), forward(out));
            }
        }
        for s in reused {
            p.add_modified(forward(s), forward(out));
            reached.insert(s);
        }
    }
    for side in (0..operands.len()).filter(|&side| operands[side].policy == Policy::Reuse) {
        for &s in operands[side]
            .shells
            .iter()
            .filter(|s| !reached.contains(s))
        {
            p.add_deleted(forward(s));
        }
    }
    // A piece kept once from a coincident pair stands for the other
    // operand's face too.
    for (k, piece) in kept.iter().enumerate() {
        if let Some(&id) = out_faces.get(&k) {
            for &g in &piece.stands_for {
                p.add_generated(forward(g), forward(id));
            }
        }
    }
    p
}

/// One use of an edge by a loop of a rewritten or added face, in the
/// *stored* sense — `Forward` walks along the edge's parameter — as a
/// face's loops are written counter-clockwise about its surface's normal
/// (`docs/DATA-MODEL.md` §Orientation); [`rewrite`] turns it into the
/// effective walk the builder takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StoredUse {
    /// The edge: kept by id, or one of the rewrite's own.
    pub edge: EdgeKey,
    /// Along or against its parameter.
    pub orientation: Orientation,
    /// The pcurve of this use on the face's surface.
    pub pcurve: Curve2Id,
}

impl StoredUse {
    /// A use of `edge`, along its parameter when `forward`, its pcurve
    /// added to `m` as a new curve.
    pub(crate) fn new(m: &mut Model, edge: EdgeKey, forward: bool, pcurve: &Curve2) -> Self {
        StoredUse {
            edge,
            orientation: along(forward),
            pcurve: m.add_curve2(pcurve.clone()),
        }
    }

    /// The use `c` of an operand, carried over to `edge` (kept or new)
    /// with its orientation and its pcurve.
    pub(crate) fn of(edge: EdgeKey, c: &Coedge) -> Self {
        StoredUse {
            edge,
            orientation: c.orientation(),
            pcurve: c.pcurve(),
        }
    }
}

/// `Forward` when `forward`, `Reversed` otherwise: a stored use's
/// orientation from a flag.
pub(crate) fn along(forward: bool) -> Orientation {
    if forward {
        Orientation::Forward
    } else {
        Orientation::Reversed
    }
}

/// A face a rewrite adds beside the operand's own.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AddedFace {
    /// The operand shell it joins, by index in the body's stored order.
    pub shell: usize,
    /// Its surface.
    pub surface: SurfaceId,
    /// `Forward` when the surface's normal is the outward one.
    pub orientation: Orientation,
    /// Its loops in stored order.
    pub loops: Vec<Vec<StoredUse>>,
    /// Its tolerance.
    pub tolerance: f64,
}

/// A rewrite of one operand (ADR-0007): its faces kept whole by id
/// unless replaced by new loops, its edges and vertices kept by id unless
/// a new edge is a piece of one or a face's new loops no longer reach
/// them, plus the faces the operation adds. What a blend hands
/// [`rewrite`], the second producer of an assembly after the boolean's
/// pieces.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Rewrite {
    /// The new vertices, addressed by `VertexKey::New`.
    pub vertices: Vec<VertexSpec>,
    /// The new edges, addressed by `EdgeKey::New`, each with the operand
    /// edge it is a piece of, when it is one — a corner edge shortened
    /// by a trim — and `None` for an edge the operation makes.
    pub edges: Vec<(EdgeSpec, Option<EdgeId>)>,
    /// Additional operand edges joined into a new edge, by its index.
    pub joined_edges: BTreeMap<EdgeId, usize>,
    /// The operand faces replaced by new loops in stored order. The shell's
    /// face use is preserved. Surface and tolerance can be replaced by
    /// [`Rewrite::surfaces`] and [`Rewrite::face_tolerances`].
    pub faces: BTreeMap<FaceId, Vec<Vec<StoredUse>>>,
    /// Tolerances that replace those of faces receiving new loops.
    pub face_tolerances: BTreeMap<FaceId, f64>,
    /// Additional operand faces joined into a replaced face, by its id.
    pub joined_faces: BTreeMap<FaceId, FaceId>,
    /// Operand faces consumed whole by the rewrite.
    pub omitted_faces: BTreeSet<FaceId>,
    /// The surface a replaced face moves to, where it is not its own — an
    /// offset's moved face. A face named here and not in
    /// [`Rewrite::faces`] is not replaced.
    pub surfaces: BTreeMap<FaceId, SurfaceId>,
    /// The operand vertex a new vertex stands for, by its index in
    /// [`Rewrite::vertices`] — a vertex an offset moves: the operand
    /// vertex is `Modified` into it rather than `Deleted`.
    pub vertex_parents: BTreeMap<usize, VertexId>,
    /// The faces added, each appended to its shell after the operand's
    /// own, in this order.
    pub added: Vec<AddedFace>,
    /// Extra pieces of replaced operand faces, by index in [`Rewrite::added`].
    pub added_face_parents: BTreeMap<usize, FaceId>,
}

impl Rewrite {
    /// Appends a new vertex and returns its index: the `VertexKey::New`
    /// that addresses it in [`Rewrite::vertices`].
    pub(crate) fn vertex(&mut self, spec: VertexSpec) -> usize {
        self.vertices.push(spec);
        self.vertices.len() - 1
    }

    /// Appends a new edge, a piece of `parent` where it is one, and
    /// returns its index: the `EdgeKey::New` that addresses it in
    /// [`Rewrite::edges`].
    pub(crate) fn edge(&mut self, spec: EdgeSpec, parent: Option<EdgeId>) -> usize {
        self.edges.push((spec, parent));
        self.edges.len() - 1
    }

    /// Appends an added face and returns its index in [`Rewrite::added`].
    pub(crate) fn face(&mut self, face: AddedFace) -> usize {
        self.added.push(face);
        self.added.len() - 1
    }
}

/// `loops`, written in the stored sense, as the effective walks a face
/// used with `orientation` hands the builder.
pub(crate) fn stored_to_spec(
    orientation: Orientation,
    loops: &[Vec<StoredUse>],
) -> Vec<Vec<UseSpec>> {
    loops
        .iter()
        .map(|l| {
            effective_uses(
                orientation,
                l.iter().map(|u| (u.edge, u.orientation, u.pcurve)),
            )
            .into_iter()
            .map(|(edge, orientation, pcurve)| UseSpec {
                edge,
                orientation,
                pcurve,
            })
            .collect()
        })
        .collect()
}

/// Each new edge's tolerance raised to the gap its pcurves leave from its
/// curve, measured at the checker's samples of its range. A tolerance a
/// piece carries from the edge it was cut from was measured at that edge's
/// samples; the checker samples the piece's range elsewhere and may find a
/// larger gap, which E4 holds the edge's tolerance to.
fn raise_to_measured_gaps(
    m: &Model,
    assembly: &mut Assembly,
    rewrite: &Rewrite,
    mut meter: Option<&mut Meter<'_>>,
) -> Result<(), OpError> {
    let precision = m.precision();
    let mut gaps: BTreeMap<usize, f64> = BTreeMap::new();
    for face in assembly.shells.iter().flatten() {
        let FaceSpec::New { surface, loops, .. } = face else {
            continue;
        };
        let surface = m.surface(*surface)?;
        for u in loops.iter().flatten() {
            let EdgeKey::New(i) = u.edge else {
                continue;
            };
            let Some(EdgeSpec::New {
                geometry: EdgeGeometry::Curve { curve, range },
                ..
            }) = assembly.edges.get(i)
            else {
                continue;
            };
            let (curve, pcurve) = (m.curve(*curve)?, m.curve2(u.pcurve)?);
            let gap = gaps.entry(i).or_insert(0.0);
            let samples = precision.check_samples;
            // Generate the same parameters as Interval::samples after each poll.
            for i in 0..samples.max(1) {
                if let Some(meter) = meter.as_deref_mut() {
                    meter.tick()?;
                }
                let t = if samples <= 1 {
                    range.midpoint()
                } else {
                    range.lerp(i as f64 / (samples - 1) as f64)
                };
                let uv = pcurve.point(t);
                *gap = gap.max((surface.point(uv.x, uv.y) - curve.point(t)).norm());
            }
        }
    }
    // A vertex is at least as tolerant as the edges it ends.
    let mut raised: Vec<(usize, f64)> = Vec::new();
    for (i, gap) in gaps {
        if let Some(EdgeSpec::New {
            tolerance,
            start,
            end,
            ..
        }) = assembly.edges.get_mut(i)
        {
            if meter.is_some() && gap > tolerance.max(precision.max_tolerance) {
                let entity = rewrite.edges.get(i).and_then(|(_, parent)| *parent);
                return Err(measured_growth_error(entity.map(forward), gap));
            }
            *tolerance = tolerance.max(gap);
            for end in [*start, *end] {
                if let VertexKey::New(k) = end {
                    raised.push((k, *tolerance));
                }
            }
        }
    }
    for (k, tol) in raised {
        if let Some(VertexSpec::New { tolerance, .. }) = assembly.vertices.get_mut(k) {
            if meter.is_some() && tol > tolerance.max(precision.max_tolerance) {
                let entity = rewrite.vertex_parents.get(&k).copied();
                return Err(measured_growth_error(entity.map(forward), tol));
            }
            *tolerance = tolerance.max(tol);
        }
    }
    Ok(())
}

fn measured_growth_error(parent: Option<Shape>, wanted: f64) -> OpError {
    match parent {
        Some(entity) => OpError::Tolerance { entity, wanted },
        None => OpError::Internal(Fault::Invariant {
            what: "the source of an entity retolerated above the growth cap",
        }),
    }
}

/// What [`rewrite`] built: the body, the ids behind the rewrite's new
/// vertices, edges and added faces, and the generic half
/// of the provenance — every operand entity kept, `Modified` into its
/// replacement or piece, or `Deleted`; every shell and the body
/// `Modified` one-to-one. The caller adds the records only it knows,
/// the `Generated` relations of the entities it made.
pub(crate) struct Rewritten {
    /// The body built.
    pub body: Body,
    /// The id of `Rewrite::vertices[i]`, at `i`.
    pub vertices: Vec<VertexId>,
    /// The id of `Rewrite::edges[i]`, at `i`.
    pub edges: Vec<EdgeId>,
    /// The id of `Rewrite::added[i]`, at `i`.
    pub added: Vec<FaceId>,
    /// The generic provenance, above.
    pub provenance: Provenance,
}

/// Assembles `body` with `rewrite` applied — every face kept by id
/// unless replaced, the added faces after each shell's own — finishes
/// it as a solid, and writes the generic provenance (ADR-0004's keep-by-
/// id rule, ADR-0007): an operand vertex, edge or face still in the
/// result is kept and unrecorded; an edge with pieces among the new
/// edges is `Modified` into them, a vertex into the new vertices that
/// name it their parent, a replaced face into its replacement;
/// anything else of the operand that is gone is `Deleted`; each shell is
/// `Modified` into the shell built from it and the body into the result.
/// The output is verified as every operation's is. Errors: the builder's
/// refusal as [`OpError::Internal`], an id that does not resolve.
pub(crate) fn rewrite(m: &mut Model, body: Body, rewrite: Rewrite) -> Result<Rewritten, OpError> {
    let out = rewrite_unverified(m, body, rewrite, None)?;
    crate::verify(m, out.body)?;
    Ok(out)
}

/// [`rewrite`] without the output guard, for an operation whose result may
/// be well-formed locally and wrong globally and that runs the checker
/// itself, at a level that includes the guard's, to refuse it by name.
/// With a meter, the draft has already checked its source floors and cap.
/// This meters face assembly and sampling and caps further tolerance growth.
pub(crate) fn rewrite_unverified(
    m: &mut Model,
    body: Body,
    mut rewrite: Rewrite,
    mut meter: Option<&mut Meter<'_>>,
) -> Result<Rewritten, OpError> {
    let precision = m.precision();
    let closure = m.closure(body)?;
    let shells = m.shells(body)?;
    let mut assembly = Assembly {
        vertices: std::mem::take(&mut rewrite.vertices),
        edges: rewrite.edges.iter().map(|(spec, _)| *spec).collect(),
        shells: Vec::with_capacity(shells.len()),
    };
    // Where each replaced and added face sits in the assembly's shells.
    let mut replaced_at: BTreeMap<FaceId, (usize, usize)> = BTreeMap::new();
    let mut added_at: Vec<(usize, usize)> = Vec::with_capacity(rewrite.added.len());
    for (s, shell) in shells.iter().enumerate() {
        let entity = m.shell(shell.id)?;
        let mut faces: Vec<FaceSpec> = Vec::with_capacity(entity.faces().len());
        for face_use in entity.faces() {
            if let Some(meter) = meter.as_deref_mut() {
                meter.tick()?;
            }
            let face = face_use.oriented_by(shell.orientation);
            if rewrite.omitted_faces.contains(&face.id) {
                continue;
            }
            match rewrite.faces.get(&face.id) {
                Some(loops) => {
                    let old = m.face(face.id)?;
                    replaced_at.insert(face.id, (s, faces.len()));
                    faces.push(FaceSpec::New {
                        surface: rewrite
                            .surfaces
                            .get(&face.id)
                            .copied()
                            .unwrap_or(old.surface()),
                        orientation: face.orientation,
                        loops: stored_to_spec(face.orientation, loops),
                        tolerance: rewrite
                            .face_tolerances
                            .get(&face.id)
                            .copied()
                            .unwrap_or(old.tolerance()),
                    });
                }
                None => faces.push(FaceSpec::Keep(face)),
            }
        }
        assembly.shells.push(faces);
    }
    for added in &rewrite.added {
        if let Some(meter) = meter.as_deref_mut() {
            meter.tick()?;
        }
        let Some(shell) = assembly.shells.get_mut(added.shell) else {
            return Err(OpError::Internal(Fault::Invariant {
                what: "the shell an added face joins",
            }));
        };
        added_at.push((added.shell, shell.len()));
        shell.push(FaceSpec::New {
            surface: added.surface,
            orientation: added.orientation,
            loops: stored_to_spec(added.orientation, &added.loops),
            tolerance: added.tolerance,
        });
    }

    raise_to_measured_gaps(m, &mut assembly, &rewrite, meter)?;
    let (builder, slots) = Builder::assemble(m, precision.default_tolerance, assembly)?;
    let built = builder.finish(m, BodyKind::Solid)?;
    let id_at = |(s, i): (usize, usize)| -> Result<FaceId, OpError> {
        slots
            .faces
            .get(s)
            .and_then(|shell| shell.get(i))
            .and_then(|slot| built.faces.get(slot))
            .copied()
            .ok_or(OpError::Internal(Fault::Invariant {
                what: "the slot of a face spec",
            }))
    };
    let vertices: Vec<VertexId> = slots
        .vertices
        .iter()
        .map(|slot| built.vertices[slot])
        .collect();
    let edges: Vec<EdgeId> = slots.edges.iter().map(|slot| built.edges[slot]).collect();
    let mut faces: BTreeMap<FaceId, FaceId> = BTreeMap::new();
    for (&old, &at) in &replaced_at {
        faces.insert(old, id_at(at)?);
    }
    let mut added: Vec<FaceId> = Vec::with_capacity(added_at.len());
    for &at in &added_at {
        added.push(id_at(at)?);
    }

    // The generic provenance: kept is unrecorded, a piece or a
    // replacement is `Modified`, the rest of what is gone is `Deleted`.
    let out = m.closure(built.body)?;
    let mut p = Provenance::new();
    let mut images_of: BTreeMap<VertexId, Vec<VertexId>> = BTreeMap::new();
    for (&k, &parent) in &rewrite.vertex_parents {
        let Some(&id) = vertices.get(k) else {
            return Err(OpError::Internal(Fault::Invariant {
                what: "the new vertex a parent names",
            }));
        };
        images_of.entry(parent).or_default().push(id);
    }
    for &v in &closure.vertices {
        if out.vertices.binary_search(&v).is_ok() {
            continue;
        }
        match images_of.get(&v) {
            Some(images) => {
                for &image in images {
                    p.add_modified(forward(v), forward(image));
                }
            }
            None => p.add_deleted(forward(v)),
        }
    }
    let mut pieces_of: BTreeMap<EdgeId, Vec<EdgeId>> = BTreeMap::new();
    for ((_, parent), &id) in rewrite.edges.iter().zip(&edges) {
        if let Some(parent) = parent {
            pieces_of.entry(*parent).or_default().push(id);
        }
    }
    for (&parent, &index) in &rewrite.joined_edges {
        let Some(&image) = edges.get(index) else {
            return Err(OpError::Internal(Fault::Invariant {
                what: "the image of a joined edge",
            }));
        };
        pieces_of.entry(parent).or_default().push(image);
    }
    for &e in &closure.edges {
        if out.edges.binary_search(&e).is_ok() {
            continue;
        }
        match pieces_of.get(&e) {
            Some(pieces) => {
                for &piece in pieces {
                    p.add_modified(forward(e), forward(piece));
                }
            }
            None => p.add_deleted(forward(e)),
        }
    }
    for &f in &closure.faces {
        if out.faces.binary_search(&f).is_ok() {
            continue;
        }
        match faces.get(rewrite.joined_faces.get(&f).unwrap_or(&f)) {
            Some(&new) => p.add_modified(forward(f), forward(new)),
            None => p.add_deleted(forward(f)),
        }
    }
    for (&index, &parent) in &rewrite.added_face_parents {
        let Some(&piece) = added.get(index).filter(|_| faces.contains_key(&parent)) else {
            return Err(OpError::Internal(Fault::Invariant {
                what: "an added piece of a replaced face",
            }));
        };
        p.add_modified(forward(parent), forward(piece));
    }
    for (old, &new) in shells.iter().zip(&built.shells) {
        p.add_modified(forward(old.id), forward(new));
    }
    p.add_modified(forward(body.id), forward(built.body.id));
    Ok(Rewritten {
        body: built.body,
        vertices,
        edges,
        added,
        provenance: p,
    })
}

#[cfg(test)]
mod tests {
    use arris_geom::Surface;
    use arris_math::{Frame, Interval, Point3, Precision};
    use arris_topo::entity::EdgeGeometry;

    use super::*;

    #[test]
    fn along_is_forward_for_true_and_reversed_for_false() {
        assert_eq!(along(true), Orientation::Forward);
        assert_eq!(along(false), Orientation::Reversed);
    }

    #[test]
    fn stored_use_new_adds_its_pcurve_and_keeps_the_flag() {
        let mut m = Model::new(Precision::DEFAULT).unwrap();
        let pcurve = Curve2::along_v(0.5);
        let u = StoredUse::new(&mut m, EdgeKey::New(3), false, &pcurve);
        assert_eq!(u.edge, EdgeKey::New(3));
        assert_eq!(u.orientation, Orientation::Reversed);
        assert_eq!(m.curve2(u.pcurve).unwrap(), &pcurve);
        let v = StoredUse::new(&mut m, EdgeKey::New(4), true, &pcurve);
        assert_eq!(v.orientation, Orientation::Forward);
        assert_ne!(u.pcurve, v.pcurve);
    }

    #[test]
    fn stored_use_of_carries_a_coedge_over() {
        let mut m = Model::default();
        let (body, _) = crate::primitive::primitive_box(
            &mut m,
            arris_math::Point3::origin(),
            arris_math::Point3::new(1.0, 2.0, 3.0),
            &arris_math::Control::NONE,
        )
        .unwrap();
        let edge = m.edges(body).unwrap()[0].id;
        let pcurve = m.add_curve2(Curve2::along_u(0.25));
        let c = Coedge::new(edge, Orientation::Reversed, pcurve);
        let u = StoredUse::of(EdgeKey::Kept(edge), &c);
        assert_eq!(
            u,
            StoredUse {
                edge: EdgeKey::Kept(edge),
                orientation: Orientation::Reversed,
                pcurve,
            }
        );
    }

    #[test]
    fn rewrite_indices_address_the_elements_they_return() {
        let mut m = Model::new(Precision::DEFAULT).unwrap();
        let mut rw = Rewrite::default();
        let spec = |x: f64| VertexSpec::New {
            point: Point3::new(x, 0.0, 0.0),
            tolerance: Precision::DEFAULT.tolerance().linear,
        };
        let (a, b) = (rw.vertex(spec(0.0)), rw.vertex(spec(1.0)));
        assert_eq!((a, b), (0, 1));
        assert_eq!(rw.vertices[b], spec(1.0));

        let edge = EdgeSpec::New {
            geometry: EdgeGeometry::Degenerate {
                range: Interval::new(0.0, 1.0).unwrap(),
            },
            start: VertexKey::New(a),
            end: VertexKey::New(b),
            tolerance: Precision::DEFAULT.tolerance().linear,
        };
        let i = rw.edge(edge, None);
        assert_eq!(i, 0);
        assert_eq!(rw.edges[i], (edge, None));
        let j = rw.edge(edge, None);
        assert_eq!(j, 1);
        assert_eq!(rw.edges[j], (edge, None));

        let surface = m.add_surface(Surface::Plane {
            frame: Frame::world(),
        });
        let face = AddedFace {
            shell: 0,
            surface,
            orientation: Orientation::Forward,
            loops: Vec::new(),
            tolerance: Precision::DEFAULT.tolerance().linear,
        };
        let k = rw.face(face.clone());
        assert_eq!(k, 0);
        assert_eq!(rw.added[k], face);
    }
}
