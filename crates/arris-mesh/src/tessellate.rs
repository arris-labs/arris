//! A body to a [`TriMesh`]: edges discretised once, faces triangulated in
//! their own (u, v) through the same-parameter pcurves (ADR-0003,
//! `docs/ARCHITECTURE.md` §Tessellation).

use arris_math::real;
use std::collections::{BTreeMap, BTreeSet};

use arris_check::domain::FaceDomain;
use arris_geom::region2::{MAX_SEGMENTS_PER_PIECE, Polygon2};
use arris_geom::{Curve, Curve2, Surface};
use arris_math::{Control, Interval, Meter, Point2, Point3, UnitVec3, Vec3, wrap_signed};
use arris_topo::entity::{Coedge, EdgeGeometry, Loop};
use arris_topo::{
    Body, Edge, EdgeId, Face, FaceId, Model, NotFound, Orientation, Vertex, VertexId,
};

use crate::cdt::{self, CdtError, VertexRef};
use crate::circle_samples;
use crate::corners::{CornerFace, Corners};
use crate::{MeshError, TriMesh};

mod trim_samples;

/// A cap on a face's interior lattice, total points in both directions:
/// an allocation and a CDT input this size is already enormous, and a
/// face that would need more — a torus whose minor radius is orders of
/// magnitude below its major one, at a fine chord — is
/// [`MeshError::GridTooLarge`] instead of attempted.
pub const MAX_INTERIOR_POINTS: usize = 1 << 20;

/// What a caller asks [`tessellate_with`] for: the chord tolerance, and
/// whether the mesh carries the render buffer beside the watertight one
/// (ADR-0012).
///
/// ```
/// use arris_mesh::MeshRequest;
///
/// let plain = MeshRequest::new(1e-3);
/// assert!(!plain.corners);
/// assert!(MeshRequest::new(1e-3).with_corners().corners);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshRequest {
    /// How far a triangle may lie from the surface it stands on: the
    /// consumer's request, a number like a render's resolution, not a
    /// model tolerance. Finite and positive.
    pub chord: f64,
    /// Whether to build [`crate::Corners`]: face-local vertices with
    /// per-corner outward normals and the surface's own (u, v), beside
    /// the watertight buffer and changing nothing in it.
    pub corners: bool,
}

impl MeshRequest {
    /// A request for the watertight buffer alone, at `chord`.
    pub const fn new(chord: f64) -> Self {
        MeshRequest {
            chord,
            corners: false,
        }
    }

    /// The same request, with the corner block.
    pub const fn with_corners(mut self) -> Self {
        self.corners = true;
        self
    }
}

/// Parameters of one edge over its range and their mesh indices, the
/// first and last being the end vertices'.
struct EdgeSamples<I = u32> {
    params: Vec<f64>,
    indices: Vec<I>,
}

/// The triangle mesh of `body` at `chord`: every position within `chord`
/// of the geometry, as ADR-0003 and `docs/ARCHITECTURE.md`
/// §Tessellation guarantee.
///
/// Every topo vertex of the body is one mesh vertex. Every edge starts
/// with `n` uniform segments over its range, `n` being the
/// largest of its curve's [`arris_geom::Curve::chord_segments`]
/// at `chord` and, per coedge, the count that keeps each step's `u`- and
/// `v`-travel under its surface's
/// [`arris_geom::Surface::chord_steps_along`] the pcurve's own (u, v)
/// box, so a triangle standing on the edge is within `chord` of the
/// surface (ADR-0052). An inner circular trim on a planar face can add
/// samples to the outer edge at a shared tangent vertex (ADR-0096). A
/// crossing between chords of disjoint planar trims can add samples to
/// their circular edges (ADR-0151).
/// The final samples are one run of positions, its [`crate::EdgeRange`] the
/// polyline from its start vertex to its end vertex along its curve's
/// parameter; a degenerate edge's range is one index. Every face's loops
/// are the *same* parameters through each coedge's pcurve, triangulated
/// by [`cdt::triangulate`] and mapped back to the shared indices, so the
/// mesh of a solid is closed by construction; a seam's run is used twice
/// with opposite directions, triangles that collapse onto one index are
/// dropped, and the triangles of a face used `Reversed` are turned so
/// every triangle is counter-clockwise seen from outside. A face whose
/// surface curves in both directions — a sphere, a torus, a NURBS
/// surface — also carries interior points on a uniform (u, v) lattice at
/// its `chord_steps`, those the loops wind around, so a triangle in the
/// middle of the face is within `chord` of the surface as one standing
/// on an edge is; a plane and a cylinder are ruled and take none, a cone
/// whose region spans radii more than [`RING_RATIO`] apart takes rings
/// of constant `v` between them (ADR-0052), and on a cylinder or a cone
/// the ruled direction is flattened before the triangulation so no
/// triangle travels more than one chord step in the curved one, however
/// oblique to the ruling the face's region runs (ADR-0005). Ranges are in the body's iteration order (`Model::faces`,
/// `Model::edges`). The output is the same on every platform for the
/// same body and chord.
///
/// The chord is the consumer's request, a number like the render's
/// resolution, not a model tolerance; it must be finite and positive.
/// In debug builds the body passes `arris_check` at `Level::Fast` first.
///
/// Errors: [`MeshError::Chord`]; [`MeshError::InvalidInput`] (debug
/// builds); [`MeshError::NotFound`] for the body or anything it refers
/// to; [`MeshError::Face`] when a face's loops are not the simple nested
/// polygons a valid face has; [`MeshError::GridTooLarge`] when a face's
/// interior lattice at `chord` would need more than
/// [`MAX_INTERIOR_POINTS`] points; [`MeshError::NonFinitePosition`] when
/// the geometry evaluates to a non-finite point; [`MeshError::Interrupted`]
/// when `control`'s poll or budget stops it (a step is an edge, a face, an
/// interior point — a lattice or a ring point — or a CDT insertion;
/// ADR-0030). The model is only read,
/// so an interrupt leaves nothing to undo.
///
/// ```
/// use arris_debug::sample;
/// use arris_mesh::tessellate;
/// use arris_topo::Model;
/// use arris_math::Control;
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let cylinder = sample::cylinder(&mut m, 4.0, 12.0).unwrap();
/// let mesh = tessellate(&m, cylinder, 1e-3, &Control::NONE).unwrap();
/// assert!(mesh.is_closed());
/// assert_eq!(mesh.faces().len(), 3);
/// assert_eq!(mesh.edges().len(), 3);
/// let volume = mesh.signed_volume().unwrap();
/// let exact = PI * 16.0 * 12.0;
/// // An inscribed prism at sagitta δ on radius r: within 4δ / (3r).
/// assert!(volume > 0.0 && exact - volume <= exact * 4.0 * 1e-3 / (3.0 * 4.0));
/// ```
pub fn tessellate(
    m: &Model,
    body: Body,
    chord: f64,
    control: &Control<'_>,
) -> Result<TriMesh, MeshError> {
    tessellate_with(m, body, &MeshRequest::new(chord), control)
}

/// [`tessellate`] of `request.chord`, with the render buffer beside the
/// watertight one when `request.corners` asks for it (ADR-0012).
///
/// Everything [`tessellate`] guarantees holds unchanged, position for
/// position and triangle for triangle: the corner block is an addition,
/// never a different mesh. Asked for, [`TriMesh::corners`] is `Some` and
/// carries one *face-local vertex* per face per triangulation input
/// point — a loop sample or an interior lattice point — with
///
/// - the shared position index it stands on, so the watertight mesh is
///   one lookup away;
/// - the **outward** unit normal there: the surface's own, flipped where
///   the face is used `Reversed`, never averaged with a neighbouring
///   face's, so a sharp edge stays sharp;
/// - the surface's **own** (u, v), never normalised, so a seam's two
///   copies differ by exactly one period and a consumer that wants
///   `[0, 1]` divides by [`crate::CornerFace::uv_box`].
///
/// Where the parametrisation is singular, the normal is the limit
/// approached from inside the face's own (u, v) box (ADR-0012). At a
/// sphere's pole every corner of the fan takes `±Z`. At a cone's apex or
/// a torus pole each corner takes the limit at its own `u` (ADR-0092).
///
/// Errors: [`tessellate`]'s (`control` stops it the same way), and [`MeshError::Corners`] if the block
/// could not be built — a face no point of which has a normal.
///
/// ```
/// use arris_debug::sample;
/// use arris_mesh::{MeshRequest, tessellate};
/// use arris_topo::Model;
/// use arris_math::{Control, Point3};
///
/// let mut m = Model::default();
/// let ball = sample::sphere(&mut m, Point3::origin(), 3.0).unwrap();
/// let request = MeshRequest::new(1e-2).with_corners();
/// let mesh = arris_mesh::tessellate_with(&m, ball, &request, &Control::NONE).unwrap();
///
/// // The watertight buffer is the one `tessellate` gives.
/// let plain = tessellate(&m, ball, 1e-2, &Control::NONE).unwrap();
/// assert_eq!(mesh.positions(), plain.positions());
/// assert_eq!(mesh.triangles(), plain.triangles());
/// assert!(plain.corners().is_none());
///
/// let corners = mesh.corners().unwrap();
/// assert_eq!(corners.triangles().len(), mesh.triangles().len());
/// // Every corner normal is the outward radial direction of the ball.
/// for (&position, normal) in corners.positions().iter().zip(corners.normals()) {
///     let p = mesh.positions()[position as usize];
///     let radial = p.map(|c| c / 3.0);
///     assert!((0..3).all(|i| (radial[i] - normal[i]).abs() < 1e-9));
/// }
/// ```
pub fn tessellate_with(
    m: &Model,
    body: Body,
    request: &MeshRequest,
    control: &Control<'_>,
) -> Result<TriMesh, MeshError> {
    tessellate_under(m, body, None, request, control, true)
}

/// The triangle mesh of `faces` alone, a subset of `body`'s faces: the
/// same positions, indices' order and triangles [`tessellate_with`] gives
/// those faces, so faces meshed at different times meet bit for bit.
///
/// Sampling reads all coedges and tangent circular trims in the body
/// that can affect a selected edge (ADR-0052, ADR-0096 and ADR-0151). An edge
/// shared by a face in the subset and one outside it is sampled the
/// same either way. [`TriMesh::faces`] holds the subset in the body's iteration order,
/// duplicates collapsed, and [`TriMesh::edges`] every edge the subset's
/// loops use in the body's order. The positions are the vertices of those
/// edges, the edges' samples and the faces' interior points: nothing
/// else. The mesh is not a closed surface unless the subset is.
///
/// Errors: those of [`tessellate_with`], and [`MeshError::NotInBody`]
/// naming the first of `faces` the body does not have. The corner block,
/// asked for, covers the subset's faces.
///
/// ```
/// use arris_debug::sample;
/// use arris_math::Control;
/// use arris_mesh::{MeshRequest, tessellate_faces, tessellate};
/// use arris_topo::Model;
///
/// let mut m = Model::default();
/// let cylinder = sample::cylinder(&mut m, 4.0, 12.0).unwrap();
/// let faces = m.faces(cylinder).unwrap();
/// let ids: Vec<_> = faces.iter().map(|f| f.id).collect();
/// let request = MeshRequest::new(1e-3);
/// let whole = tessellate(&m, cylinder, 1e-3, &Control::NONE).unwrap();
///
/// // The wall alone, then the caps: each edge is the same polyline in
/// // both and in the whole.
/// let a = tessellate_faces(&m, cylinder, &ids[..1], &request, &Control::NONE).unwrap();
/// let b = tessellate_faces(&m, cylinder, &ids[1..], &request, &Control::NONE).unwrap();
/// assert_eq!(a.faces().len() + b.faces().len(), whole.faces().len());
/// let polyline = |mesh: &arris_mesh::TriMesh, edge| -> Vec<[f64; 3]> {
///     let indices = mesh.edge_polyline(edge).unwrap();
///     indices.iter().map(|&k| mesh.positions()[k as usize]).collect()
/// };
/// for range in a.edges().iter().chain(b.edges()) {
///     assert_eq!(polyline(&whole, range.edge), polyline(if a.edges().contains(range) { &a } else { &b }, range.edge));
/// }
/// ```
pub fn tessellate_faces(
    m: &Model,
    body: Body,
    faces: &[FaceId],
    request: &MeshRequest,
    control: &Control<'_>,
) -> Result<TriMesh, MeshError> {
    tessellate_under(m, body, Some(faces), request, control, true)
}

/// [`tessellate_with`], with a cone face's rings ([`cone_rings`]) switched
/// by `with_rings`: always on in the kernel, off in this module's tests that
/// show what they buy.
fn tessellate_under(
    m: &Model,
    body: Body,
    subset: Option<&[FaceId]>,
    request: &MeshRequest,
    control: &Control<'_>,
    with_rings: bool,
) -> Result<TriMesh, MeshError> {
    let chord = request.chord;
    if !(chord.is_finite() && chord > 0.0) {
        return Err(MeshError::Chord(chord));
    }
    // A handle that does not resolve is `NotFound` in every build; the
    // debug check below would otherwise report it as an M1 violation.
    m.body(body.id)?;
    #[cfg(debug_assertions)]
    {
        let report = arris_check::check(m, body, arris_check::Level::Fast);
        if !report.is_ok() {
            return Err(MeshError::InvalidInput {
                body,
                report: Box::new(report),
            });
        }
    }
    let mut t = Tessellation::select(m, body, subset, request, control, with_rings)?;
    let (sampling, domains) = t.edge_sampling()?;
    let (mut mesh, samples) = t.edge_samples(sampling)?;
    let (works, mut block) = t.face_works(&mut mesh, &samples, &domains)?;

    // Pass four: each face's CDT and the mapping of its triangle corners
    // back to the shared indices — the compute-heavy, purely local step,
    // over `rayon` behind `parallel`, sequential otherwise; either way
    // the results are collected in face order before they reach `mesh`,
    // so the mesh is identical with the feature on or off.
    for (w, triangles) in works.iter().zip(triangulate_faces(&works, &mut t.meter)?) {
        mesh.push_face(w.face, triangles.shared)?;
        if let Some(block) = block.as_mut() {
            block.triangles.extend(triangles.local);
        }
    }
    match block {
        Some(block) => mesh.with_corners(block.finish()?),
        None => Ok(mesh),
    }
}

/// A (u, v) box and the steps that fit a face's chord bound inside it.
type UvDomain = ([Interval; 2], [f64; 2]);

struct EdgeSampling {
    counts: BTreeMap<EdgeId, usize>,
    refined: BTreeMap<EdgeId, Vec<f64>>,
}

/// One tessellation under way: the model and request, the cancellation
/// meter, and what the body and the face subset select — the faces of
/// the whole body, the subset among them, the edges and vertices the
/// subset's loops use. The phases are its methods, called in order by
/// [`tessellate_under`].
struct Tessellation<'a> {
    m: &'a Model,
    request: &'a MeshRequest,
    chord: f64,
    with_rings: bool,
    meter: Meter<'a>,
    all_faces: Vec<Face>,
    wanted: Option<BTreeSet<FaceId>>,
    used: BTreeSet<EdgeId>,
    edges: Vec<Edge>,
    vertices: Vec<Vertex>,
}

impl<'a> Tessellation<'a> {
    /// The faces, edges and vertices `subset` of `body` selects (all of
    /// them for `None`). Errors: [`MeshError::NotInBody`] for a face the
    /// body does not have.
    fn select(
        m: &'a Model,
        body: Body,
        subset: Option<&[FaceId]>,
        request: &'a MeshRequest,
        control: &Control<'a>,
        with_rings: bool,
    ) -> Result<Self, MeshError> {
        let meter = Meter::new(control);
        let all_faces = m.faces(body)?;
        let wanted: Option<BTreeSet<FaceId>> = match subset {
            None => None,
            Some(ids) => {
                let known: BTreeSet<FaceId> = all_faces.iter().map(|f| f.id).collect();
                if let Some(&face) = ids.iter().find(|id| !known.contains(id)) {
                    return Err(MeshError::NotInBody { face, body });
                }
                Some(ids.iter().copied().collect())
            }
        };
        // The edges the subset's loops use, and so the vertices they end at;
        // the whole body's for the whole body.
        let mut used: BTreeSet<EdgeId> = BTreeSet::new();
        for f in all_faces
            .iter()
            .filter(|f| wanted.as_ref().is_none_or(|w| w.contains(&f.id)))
        {
            for coedge in m.face(f.id)?.loops().iter().flat_map(|l| l.coedges()) {
                used.insert(coedge.edge());
            }
        }
        let edges: Vec<_> = m
            .edges(body)?
            .into_iter()
            .filter(|e| wanted.is_none() || used.contains(&e.id))
            .collect();
        let vertices: Vec<_> = if wanted.is_none() {
            m.vertices(body)?
        } else {
            let mut ends: BTreeSet<VertexId> = BTreeSet::new();
            for e in &edges {
                let edge = m.edge(e.id)?;
                ends.insert(edge.start());
                ends.insert(edge.end());
            }
            m.vertices(body)?
                .into_iter()
                .filter(|v| ends.contains(&v.id))
                .collect()
        };
        Ok(Tessellation {
            m,
            request,
            chord: request.chord,
            with_rings,
            meter,
            all_faces,
            wanted,
            used,
            edges,
            vertices,
        })
    }

    /// Whether `face` is one of the faces being meshed.
    fn is_mine(&self, face: FaceId) -> bool {
        self.wanted.as_ref().is_none_or(|w| w.contains(&face))
    }

    /// Pass one: what each face asks of the edges it uses, so a step along
    /// an edge never travels farther in (u, v) than the surface allows,
    /// and the (u, v) box and step each face's interior grid stands on.
    /// Every face of the body is read for the edges the subset uses and
    /// the planar rings they depend on (ADR-0052, ADR-0096 and ADR-0151). Returns
    /// the edge sampling and the domains of the faces meshed, in their
    /// order.
    fn edge_sampling(&mut self) -> Result<(EdgeSampling, Vec<UvDomain>), MeshError> {
        let (m, chord) = (self.m, self.chord);
        let mut required: BTreeMap<EdgeId, usize> = BTreeMap::new();
        let mut domains: Vec<UvDomain> = Vec::new();
        let mut contacts = Vec::new();
        // The existing face step is charged below when reading the
        // domains. Contact discovery charges pairs and refinement samples.
        for f in &self.all_faces {
            let face = m.face(f.id)?;
            if let Surface::Plane { frame } = m.surface(face.surface())? {
                circle_samples::collect(m, face, frame, &mut contacts, &mut self.meter)?;
            }
        }
        let mut needed = self.used.clone();
        let planar = trim_samples::closure(m, &self.all_faces, &mut needed, &mut self.meter)?;
        circle_samples::keep_sources(&mut contacts, &mut needed);
        for f in &self.all_faces {
            self.meter.tick()?;
            let face = m.face(f.id)?;
            let surface = m.surface(face.surface())?;
            // The face's whole (u, v) box and its steps: the interior grid's,
            // and the fallback of a coedge whose own box is not an interval.
            // Read once, and only for a face of the subset or a coedge that
            // needs it.
            let mut whole: Option<UvDomain> = None;
            if self.is_mine(f.id) {
                domains.push(whole_domain(m, f.id, surface, self.chord, &mut whole)?);
            }
            for coedge in face.loops().iter().flat_map(|l| l.coedges()) {
                if !needed.contains(&coedge.edge()) {
                    continue;
                }
                let n = self.coedge_count(f.id, surface, coedge, &mut whole)?;
                let entry = required.entry(coedge.edge()).or_default();
                *entry = (*entry).max(n);
            }
        }
        let refined = trim_samples::refine(
            m,
            &planar,
            &contacts,
            |edge| edge_parameters(m, edge, chord, &required),
            |face| {
                self.wanted
                    .as_ref()
                    .is_none_or(|wanted| wanted.contains(&face))
            },
            &mut self.meter,
        )?;
        Ok((
            EdgeSampling {
                counts: required,
                refined,
            },
            domains,
        ))
    }

    /// The segments `coedge` of `face` asks of its edge: the most any
    /// direction of its pcurve needs to stay within a step of `surface`.
    fn coedge_count(
        &self,
        face: FaceId,
        surface: &Surface,
        coedge: &Coedge,
        whole: &mut Option<UvDomain>,
    ) -> Result<usize, MeshError> {
        let (m, chord) = (self.m, self.chord);
        let edge = m.edge(coedge.edge())?;
        let range = edge.range();
        let pcurve = m.curve2(coedge.pcurve())?;
        let speed = pcurve.speed_bounds(range);
        let steps = match edge.geometry() {
            EdgeGeometry::Curve { .. } => {
                let mut band = [(f64::INFINITY, f64::NEG_INFINITY); 2];
                for i in 0..=OWN_BOX_SAMPLES {
                    let p = pcurve.point(range.lerp(i as f64 / OWN_BOX_SAMPLES as f64));
                    for (b, c) in band.iter_mut().zip([p.x, p.y]) {
                        *b = (b.0.min(c), b.1.max(c));
                    }
                }
                match (
                    Interval::new(band[0].0, band[0].1),
                    Interval::new(band[1].0, band[1].1),
                ) {
                    (Ok(u), Ok(v)) => surface.chord_steps_along(chord, [u, v]),
                    _ => whole_domain(m, face, surface, chord, whole)?.1,
                }
            }
            // A degenerate edge's range is one index: its count
            // never reaches a neighbour (ADR-0052 §1).
            EdgeGeometry::Degenerate { .. } => whole_domain(m, face, surface, chord, whole)?.1,
        };
        let mut n = 0usize;
        for dir in 0..2 {
            let travel = range.length() * speed[dir];
            if travel <= 0.0 {
                continue;
            }
            let count = (travel / steps[dir]).ceil();
            n = n.max(if count.is_finite() {
                count as usize
            } else {
                MAX_SEGMENTS_PER_PIECE
            });
        }
        Ok(n)
    }

    /// Pass two: every vertex a position, every edge a run of samples.
    /// Returns the mesh so far and each edge's samples.
    fn edge_samples(
        &mut self,
        mut sampling: EdgeSampling,
    ) -> Result<(TriMesh, BTreeMap<EdgeId, EdgeSamples>), MeshError> {
        let (m, chord) = (self.m, self.chord);
        let mut mesh = TriMesh::new();
        let mut vertex_index: BTreeMap<VertexId, u32> = BTreeMap::new();
        for v in &self.vertices {
            let p = m.vertex(v.id)?.point();
            let index = mesh.push_position([p.x, p.y, p.z])?;
            vertex_index.insert(v.id, index);
        }
        let mut samples: BTreeMap<EdgeId, EdgeSamples> = BTreeMap::new();
        for e in &self.edges {
            self.meter.tick()?;
            let edge = m.edge(e.id)?;
            let start = *vertex_index
                .get(&edge.start())
                .ok_or(NotFound::new(edge.start()))?;
            let end = *vertex_index
                .get(&edge.end())
                .ok_or(NotFound::new(edge.end()))?;
            let curve = match edge.geometry() {
                EdgeGeometry::Curve { curve, .. } => Some(m.curve(curve)?),
                EdgeGeometry::Degenerate { .. } => None,
            };
            let range = edge.range();
            let params = match sampling.refined.remove(&e.id) {
                Some(params) => params,
                None => {
                    let n = sampling.counts.get(&e.id).copied().unwrap_or(0);
                    uniform_parameters(curve, range, chord, n)
                }
            };
            let (params, indices) = match curve {
                Some(c) => {
                    let ends = end_balls(m, e.id)?;
                    let mut kept = vec![range.lerp(0.0)];
                    let mut indices = Vec::with_capacity(params.len());
                    indices.push(start);
                    for &t in params.iter().skip(1).take(params.len().saturating_sub(2)) {
                        let p = c.point(t);
                        if inside_end(&ends, p) {
                            continue;
                        }
                        kept.push(t);
                        indices.push(mesh.push_position([p.x, p.y, p.z])?);
                    }
                    kept.push(range.lerp(1.0));
                    indices.push(end);
                    (kept, indices)
                }
                None => {
                    let indices = vec![start; params.len()];
                    (params, indices)
                }
            };
            if curve.is_some() {
                mesh.push_edge(e.id, &indices)?;
            } else {
                mesh.push_edge(e.id, &[start])?;
            }
            samples.insert(e.id, EdgeSamples { params, indices });
        }
        Ok((mesh, samples))
    }

    /// Pass three: every face's loops through its pcurves at the edges'
    /// parameters, mapped back to the shared indices, positions pushed —
    /// all sequential, since the shared position buffer's indices depend
    /// on push order. What is left, [`triangulate_face`]'s CDT, touches
    /// only its own face's data and runs in parallel behind `parallel`.
    /// `domains` are [`Self::edge_sampling`]'s, in the order of the faces
    /// meshed.
    fn face_works(
        &mut self,
        mesh: &mut TriMesh,
        samples: &BTreeMap<EdgeId, EdgeSamples>,
        domains: &[UvDomain],
    ) -> Result<(Vec<FaceWork>, Option<CornerBlock>), MeshError> {
        let faces: Vec<Face> = self
            .all_faces
            .iter()
            .filter(|f| self.is_mine(f.id))
            .cloned()
            .collect();
        let mut works: Vec<FaceWork> = Vec::with_capacity(faces.len());
        let mut block = self.request.corners.then(CornerBlock::default);
        for (k, f) in faces.iter().enumerate() {
            self.meter.tick()?;
            let domain = domains.get(k).copied().ok_or(NotFound::new(f.id))?;
            works.push(self.face_work(f, domain, mesh, samples, block.as_mut())?);
        }
        Ok((works, block))
    }

    /// One face's CDT input, pushing its interior positions into `mesh`
    /// and its face-local vertices into `block`.
    fn face_work(
        &mut self,
        f: &Face,
        (bounds, steps): UvDomain,
        mesh: &mut TriMesh,
        samples: &BTreeMap<EdgeId, EdgeSamples>,
        block: Option<&mut CornerBlock>,
    ) -> Result<FaceWork, MeshError> {
        let m = self.m;
        let face = m.face(f.id)?;
        let mut polygons: Vec<Polygon2> = Vec::with_capacity(face.loops().len());
        let mut rings: Vec<Vec<u32>> = Vec::with_capacity(face.loops().len());
        let mut first: BTreeMap<u32, Point2> = BTreeMap::new();
        for l in face.loops() {
            let (polygon, indices) = loop_ring(m, l, samples, &mut first)?;
            polygons.push(polygon);
            rings.push(indices);
        }
        // The interior points the surface's curvature asks for, each a
        // position of its own on the surface.
        let surface = m.surface(face.surface())?;
        let mut interior = interior_grid(f.id, &polygons, bounds, steps)?;
        let mut collapsed = false;
        let mut torus_poles = BTreeSet::new();
        for c in face.loops().iter().flat_map(|l| l.coedges()) {
            if !m.edge(c.edge())?.is_degenerate() {
                continue;
            }
            collapsed = true;
            if block.is_some()
                && let Surface::Torus {
                    major_radius,
                    minor_radius,
                    ..
                } = surface
                && major_radius <= minor_radius
                && let Curve2::Line { origin, direction } = m.curve2(c.pcurve())?
                && direction.y == 0.0
                && (wrap_signed(origin.y, core::f64::consts::TAU).abs()
                    - real::acos(-major_radius / minor_radius))
                .abs()
                    <= m.precision().angular_tolerance
            {
                let s = samples.get(&c.edge()).ok_or(NotFound::new(c.edge()))?;
                torus_poles.extend(s.indices.first().copied());
            }
        }
        // A cone reaching its apex takes no rings: see [`cone_rings`].
        if self.with_rings && !collapsed {
            let rings = cone_rings(f.id, surface, &polygons, bounds, self.chord, interior.len())?;
            interior.extend(rings);
        }
        let mut interior_indices: Vec<u32> = Vec::with_capacity(interior.len());
        for uv in &interior {
            self.meter.tick()?;
            let p = surface.point(uv.x, uv.y);
            interior_indices.push(mesh.push_position([p.x, p.y, p.z])?);
        }
        // The triangulation is taken in a (u, v) scaled to the
        // surface's own lengths, and flattened along a ruled direction,
        // so Delaunay's criterion measures what the chord bound is made
        // of: the indices it returns are the same either way.
        let scale = uv_scale(surface, bounds, steps);
        let scaled: Vec<Polygon2> = polygons
            .iter()
            .map(|p| Polygon2::from_points(p.points().iter().map(|q| scaled_point(*q, scale))))
            .collect();
        let scaled_interior: Vec<Point2> =
            interior.iter().map(|p| scaled_point(*p, scale)).collect();
        let reversed = f.orientation == Orientation::Reversed;
        // The face-local vertices this face contributes to the corner
        // block: its loop samples in ring order, then its interior
        // points, each with the (u, v) the CDT was given unscaled and
        // the outward normal there (ADR-0012).
        let corners = match block {
            Some(block) => Some(block.push_face(
                f.id,
                surface,
                bounds,
                reversed,
                &torus_poles,
                &polygons,
                &rings,
                &interior,
                &interior_indices,
            )?),
            None => None,
        };
        Ok(FaceWork {
            face: f.id,
            reversed,
            polygons: scaled,
            interior: scaled_interior,
            rings,
            interior_indices,
            corners,
        })
    }
}

/// The uniform parameters a contact can read after skipping samples
/// represented by an end vertex.
fn edge_parameters(
    m: &Model,
    id: EdgeId,
    chord: f64,
    counts: &BTreeMap<EdgeId, usize>,
) -> Result<Vec<f64>, MeshError> {
    let edge = m.edge(id)?;
    let range = edge.range();
    let curve = edge.curve().map(|(id, _)| m.curve(id)).transpose()?;
    let n = counts.get(&id).copied().unwrap_or(0);
    let mut params = uniform_parameters(curve, range, chord, n);
    if let Some(curve) = curve {
        let ends = end_balls(m, id)?;
        // The vertex already stands for samples within its tolerance.
        params
            .retain(|&t| t == range.lo() || t == range.hi() || !inside_end(&ends, curve.point(t)));
    }
    Ok(params)
}

fn uniform_parameters(
    curve: Option<&Curve>,
    range: Interval,
    chord: f64,
    minimum: usize,
) -> Vec<f64> {
    let n = curve
        .map_or(1, |c| c.chord_segments(range, chord))
        .max(minimum)
        .clamp(1, MAX_SEGMENTS_PER_PIECE);
    (0..=n).map(|i| range.lerp(i as f64 / n as f64)).collect()
}

fn end_balls(m: &Model, id: EdgeId) -> Result<[(Point3, f64); 2], NotFound> {
    let edge = m.edge(id)?;
    let (a, b) = (m.vertex(edge.start())?, m.vertex(edge.end())?);
    Ok([(a.point(), a.tolerance()), (b.point(), b.tolerance())])
}

fn inside_end(ends: &[(Point3, f64); 2], point: Point3) -> bool {
    ends.iter().any(|(end, tol)| (point - end).norm() <= *tol)
}

/// `face`'s whole (u, v) box and its steps, read once into `whole`. The
/// box holds the loops' true boundary, read at the requested chord; the
/// whole plane for a face with no loop.
fn whole_domain(
    m: &Model,
    face: FaceId,
    surface: &Surface,
    chord: f64,
    whole: &mut Option<UvDomain>,
) -> Result<UvDomain, MeshError> {
    if let Some(w) = *whole {
        return Ok(w);
    }
    let bounds = FaceDomain::of(m, face, chord)?
        .uv_box()
        .unwrap_or([Interval::REAL; 2]);
    let w = (bounds, surface.chord_steps(chord, bounds));
    *whole = Some(w);
    Ok(w)
}

/// One loop of a face as a polygon in (u, v) and the shared mesh index of
/// each of its points: the loop's pcurves at the edges' sample parameters,
/// the junction of two coedges once. A face's loops through one vertex
/// twice — a crescent pinched where its two arcs touch, or a hole meeting
/// its outer loop there — come back to the (u, v) the face first gave
/// that vertex, bit for bit, where the two pcurves place it within the
/// parametric tolerance, so the triangulation sees one point there; a
/// seam vertex, used a period apart, stays two. `first` holds the (u, v)
/// of every shared index the face's earlier loops gave.
fn loop_ring(
    m: &Model,
    l: &Loop,
    samples: &BTreeMap<EdgeId, EdgeSamples>,
    first: &mut BTreeMap<u32, Point2>,
) -> Result<(Polygon2, Vec<u32>), MeshError> {
    let ring = sampled_ring(m, l, samples, first, |_, _, _| ())?;
    let (points, indices): (Vec<_>, Vec<_>) = ring
        .into_iter()
        .map(|(point, index, ())| (point, index))
        .unzip();
    let polygon = Polygon2::from_points(points);
    if polygon.points().len() != indices.len() {
        return Err(MeshError::Internal(
            "a loop's ring and its index ring differ in length",
        ));
    }
    Ok((polygon, indices))
}

/// Walk the samples in CDT ring order. Each retained point carries its
/// index and, when requested, the outgoing coedge interval.
fn sampled_ring<I: Copy + Ord, T>(
    m: &Model,
    l: &Loop,
    samples: &BTreeMap<EdgeId, EdgeSamples<I>>,
    first: &mut BTreeMap<I, Point2>,
    mut outgoing: impl FnMut(&Coedge, f64, f64) -> T,
) -> Result<Vec<(Point2, I, T)>, MeshError> {
    let parametric = m.precision().parametric_tolerance;
    let mut ring: Vec<(Point2, I, T)> = Vec::new();
    for coedge in l.coedges() {
        let s = samples
            .get(&coedge.edge())
            .ok_or(NotFound::new(coedge.edge()))?;
        let pcurve = m.curve2(coedge.pcurve())?;
        let pairs = s.params.windows(2).zip(s.indices.windows(2));
        let reversed = coedge.orientation() == Orientation::Reversed;
        let mut push = |(parameters, indices): (&[f64], &[I])| {
            let [a, b] = parameters else { return };
            let [ia, ib] = indices else { return };
            let (lo, hi, index) = if reversed {
                (*b, *a, *ib)
            } else {
                (*a, *b, *ia)
            };
            let mut uv = pcurve.point(lo);
            if let Some(&earlier) = first.get(&index)
                && (earlier - uv).norm() <= parametric
            {
                uv = earlier;
            }
            let interval = outgoing(coedge, lo, hi);
            if let Some(last) = ring.last_mut()
                && last.0 == uv
            {
                last.2 = interval;
                return;
            }
            first.entry(index).or_insert(uv);
            ring.push((uv, index, interval));
        };
        if reversed {
            pairs.rev().for_each(&mut push);
        } else {
            pairs.for_each(&mut push);
        }
    }
    if ring.len() > 1
        && let (Some(first), Some(last)) = (ring.first(), ring.last())
        && first.0 == last.0
    {
        ring.pop();
    }
    Ok(ring)
}

/// The corner block under construction: the three vertex arrays, the
/// triangles over them and one [`CornerFace`] per face, all in face
/// iteration order (ADR-0012).
#[derive(Default)]
struct CornerBlock {
    positions: Vec<u32>,
    normals: Vec<[f64; 3]>,
    uvs: Vec<[f64; 2]>,
    triangles: Vec<[u32; 3]>,
    faces: Vec<CornerFace>,
}

impl CornerBlock {
    /// Appends one face's face-local vertices — its loop samples ring by
    /// ring, then its interior points — and returns where they start and
    /// how the CDT's input points map onto them.
    #[allow(clippy::too_many_arguments)]
    fn push_face(
        &mut self,
        face: FaceId,
        surface: &Surface,
        bounds: [Interval; 2],
        reversed: bool,
        torus_poles: &BTreeSet<u32>,
        polygons: &[Polygon2],
        rings: &[Vec<u32>],
        interior: &[Point2],
        interior_indices: &[u32],
    ) -> Result<CornerWork, MeshError> {
        let base = self.uvs.len();
        let mut ring_starts = Vec::with_capacity(polygons.len());
        let mut uvs: Vec<[f64; 2]> = Vec::new();
        for (polygon, ring) in polygons.iter().zip(rings) {
            ring_starts.push(uvs.len());
            for (uv, &index) in polygon.points().iter().zip(ring) {
                uvs.push([uv.x, uv.y]);
                self.positions.push(index);
            }
        }
        let interior_start = uvs.len();
        for (uv, &index) in interior.iter().zip(interior_indices) {
            uvs.push([uv.x, uv.y]);
            self.positions.push(index);
        }
        let mut normals: Vec<Option<[f64; 3]>> = uvs
            .iter()
            .zip(&self.positions[base..])
            .map(|(&[u, v], index)| {
                corner_normal(
                    surface,
                    Point2::new(u, v),
                    bounds,
                    reversed,
                    torus_poles.contains(index),
                )
            })
            .collect();
        fill_missing_normals(face, &uvs, &mut normals)?;
        let normals: Vec<[f64; 3]> =
            normals
                .into_iter()
                .collect::<Option<_>>()
                .ok_or(MeshError::Internal(
                    "a face-local vertex is left without a normal",
                ))?;
        let mut uv_box = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
        for uv in &uvs {
            for dir in 0..2 {
                uv_box[dir][0] = uv_box[dir][0].min(uv[dir]);
                uv_box[dir][1] = uv_box[dir][1].max(uv[dir]);
            }
        }
        let uv_box = uv_box.map(|[lo, hi]| Interval::new(lo, hi));
        let [u, v] = uv_box;
        let uv_box = match (u, v) {
            (Ok(u), Ok(v)) => [u, v],
            _ => {
                return Err(MeshError::Corners(format!(
                    "{face}: a face-local vertex has a non-finite (u, v)"
                )));
            }
        };
        self.normals.extend(normals);
        self.uvs.extend(uvs);
        self.faces.push(CornerFace {
            face,
            vertices: base..self.uvs.len(),
            uv_box,
        });
        Ok(CornerWork {
            base,
            ring_starts,
            interior_start,
        })
    }

    /// The finished, validated block.
    fn finish(self) -> Result<Corners, MeshError> {
        Corners::from_parts(
            self.positions,
            self.normals,
            self.uvs,
            self.triangles,
            self.faces,
        )
    }
}

/// The outward unit normal of `surface` at `uv` for a face used forward
/// or `reversed`, with ADR-0012's rule where the parametrisation is
/// singular: the limit of the normal approached along the parameter the
/// surface still moves in, from inside the face's own `bounds`. `None`
/// where even that limit vanishes.
fn corner_normal(
    surface: &Surface,
    uv: Point2,
    bounds: [Interval; 2],
    reversed: bool,
    torus_pole: bool,
) -> Option<[f64; 3]> {
    let n = if torus_pole
        && let Surface::Torus {
            frame,
            major_radius,
            minor_radius,
        } = surface
    {
        // The shared pole index identifies the collapse even when the
        // pcurve's endpoint rounds onto the lemon sheet. On the outer
        // sheet du × dv is a positive multiple of cos(v) radial + sin(v) Z.
        // At its root cos(v) = -R/r, including the horn's double root
        // where the first-order cross product vanishes.
        let cos_v = -major_radius / minor_radius;
        let sin_v = ((1.0 + cos_v) * (1.0 - cos_v))
            .sqrt()
            .copysign(real::sin(uv.y));
        let (sin_u, cos_u) = real::sin_cos(uv.x);
        let radial = cos_u * frame.x().into_inner() + sin_u * frame.y().into_inner();
        cos_v * radial + sin_v * frame.z().into_inner()
    } else {
        match surface.normal(uv.x, uv.y) {
            Some(n) => n.into_inner(),
            None => singular_normal(surface, uv, bounds)?,
        }
    };
    let n = if reversed { -n } else { n };
    Some([n.x, n.y, n.z])
}

/// The limit of `∂P/∂u × ∂P/∂v` at a singular `uv`, to first order.
///
/// Where `∂P/∂u` vanishes — a sphere's pole, a cone's apex — the
/// parameter the surface still moves in is `v`, and
/// `∂P/∂u(u, v + ε) ≈ ε ∂²P/∂u∂v`, so the cross product tends to
/// `ε (∂²P/∂u∂v × ∂P/∂v)`; symmetrically where `∂P/∂v` vanishes. The
/// sign of `ε` is which side of the singular parameter the face's own
/// domain lies on, so the limit is taken from inside the face.
///
/// Whichever of the two candidates is longer is the live one — the other
/// is a cross product with a vector that vanished — so no threshold and
/// no match on the surface kind is needed, and neither is a division.
/// A sphere's pole comes out `±Z` for every `u`, a cone's apex as the
/// cone's own normal at the corner's `u`.
fn singular_normal(surface: &Surface, uv: Point2, bounds: [Interval; 2]) -> Option<Vec3> {
    let e = surface.eval(uv.x, uv.y);
    // Which way the face's domain lies from `t`; outward-unbounded, or
    // exactly at the middle, takes the forward side.
    let inward = |b: Interval, t: f64| -> f64 {
        let mid = b.midpoint();
        if !mid.is_finite() || mid >= t {
            1.0
        } else {
            -1.0
        }
    };
    let along_v = e.duv.cross(&e.dv) * inward(bounds[1], uv.y);
    let along_u = e.du.cross(&e.duv) * inward(bounds[0], uv.x);
    let limit = if along_v.norm() >= along_u.norm() {
        along_v
    } else {
        along_u
    };
    UnitVec3::try_new(limit, 0.0).map(UnitVec3::into_inner)
}

/// ADR-0012's fallback: a corner that even [`singular_normal`] leaves
/// without one — a NURBS whose two derivatives stay parallel to second
/// order — takes the normal of the nearest face-local vertex of the same
/// face that has one, by (u, v) distance and then by index, so the
/// result is deterministic and the block never carries an absent normal.
fn fill_missing_normals(
    face: FaceId,
    uvs: &[[f64; 2]],
    normals: &mut [Option<[f64; 3]>],
) -> Result<(), MeshError> {
    if normals.iter().all(Option::is_some) {
        return Ok(());
    }
    let known: Vec<([f64; 2], [f64; 3])> = uvs
        .iter()
        .zip(normals.iter())
        .filter_map(|(uv, n)| n.map(|n| (*uv, n)))
        .collect();
    if known.is_empty() {
        return Err(MeshError::Corners(format!(
            "{face}: no face-local vertex of the face has a surface normal"
        )));
    }
    for (uv, normal) in uvs.iter().zip(normals.iter_mut()) {
        if normal.is_some() {
            continue;
        }
        let mut best: Option<(f64, [f64; 3])> = None;
        for (at, n) in &known {
            let d = real::powi(at[0] - uv[0], 2) + real::powi(at[1] - uv[1], 2);
            if best.is_none_or(|(so_far, _)| d < so_far) {
                best = Some((d, *n));
            }
        }
        *normal = best.map(|(_, n)| n);
    }
    Ok(())
}

/// One face's inputs to its CDT, gathered while the shared position
/// buffer is still being pushed to in face order (`tessellate`'s pass
/// three) so that [`triangulate_faces`] can run each face independently.
struct FaceWork {
    face: FaceId,
    reversed: bool,
    /// Loop polygons and interior points, in the scaled (u, v) [`uv_scale`]
    /// defines.
    polygons: Vec<Polygon2>,
    interior: Vec<Point2>,
    /// Loop `i`, vertex `j`'s mesh index, indexed the same as `polygons`.
    rings: Vec<Vec<u32>>,
    /// Interior point `i`'s mesh index, indexed the same as `interior`.
    interior_indices: Vec<u32>,
    /// Where this face's face-local vertices sit in the corner block,
    /// `None` when none was asked for.
    corners: Option<CornerWork>,
}

/// How one face's CDT input points map onto its face-local vertices in
/// the corner block: the block is laid out ring by ring and then the
/// interior points, exactly as [`CornerBlock::push_face`] appended them.
struct CornerWork {
    /// The block index of this face's first face-local vertex.
    base: usize,
    /// Where each loop ring starts, relative to `base`.
    ring_starts: Vec<usize>,
    /// Where the interior points start, relative to `base`.
    interior_start: usize,
}

/// One face's triangles in both index spaces, the same triangles in the
/// same order: `local` is empty when no corner block was asked for.
struct FaceTriangles {
    shared: Vec<[u32; 3]>,
    local: Vec<[u32; 3]>,
}

/// One face's CDT and the triangle corners mapped back to the shared
/// mesh indices — and, where the face carries a [`CornerWork`], to its
/// face-local ones as well — oriented by `reversed`, collapsed triangles
/// dropped. The two lists are the same triangles in the same order.
fn triangulate_face(w: &FaceWork, meter: &mut Meter<'_>) -> Result<FaceTriangles, MeshError> {
    let triangulation = cdt::triangulate_metered(&w.polygons, &w.interior, meter).map_err(
        |source| match source {
            CdtError::Interrupted(stop) => MeshError::Interrupted(stop),
            source => MeshError::Face {
                face: w.face,
                source,
            },
        },
    )?;
    let index_of =
        |v: usize| -> Result<(u32, u32), MeshError> {
            match triangulation.vertex_ref(v) {
                Some(VertexRef::Polygon { polygon, vertex }) => {
                    let shared = w
                        .rings
                        .get(polygon)
                        .and_then(|r| r.get(vertex))
                        .copied()
                        .ok_or(MeshError::Internal("a triangle corner names no loop point"))?;
                    let local =
                        match &w.corners {
                            Some(c) => {
                                c.base
                                    + c.ring_starts.get(polygon).copied().ok_or(
                                        MeshError::Internal("a triangle corner names no loop ring"),
                                    )?
                                    + vertex
                            }
                            None => 0,
                        };
                    Ok((shared, local as u32))
                }
                Some(VertexRef::Interior(i)) => {
                    let shared = w
                        .interior_indices
                        .get(i)
                        .copied()
                        .ok_or(MeshError::Internal(
                            "a triangle corner names no interior point",
                        ))?;
                    let local = match &w.corners {
                        Some(c) => c.base + c.interior_start + i,
                        None => 0,
                    };
                    Ok((shared, local as u32))
                }
                None => Err(MeshError::Internal(
                    "a triangle corner is not an input point",
                )),
            }
        };
    let n = triangulation.triangles().len();
    let mut shared = Vec::with_capacity(n);
    let mut local = Vec::with_capacity(if w.corners.is_some() { n } else { 0 });
    for &[a, b, c] in triangulation.triangles() {
        let (ia, la) = index_of(a)?;
        let (ib, lb) = index_of(b)?;
        let (ic, lc) = index_of(c)?;
        if ia == ib || ib == ic || ic == ia {
            continue;
        }
        let wind = |[a, b, c]: [u32; 3]| if w.reversed { [a, c, b] } else { [a, b, c] };
        shared.push(wind([ia, ib, ic]));
        if w.corners.is_some() {
            local.push(wind([la, lb, lc]));
        }
    }
    Ok(FaceTriangles { shared, local })
}

/// [`triangulate_face`] over every face, in face order in the result
/// regardless of how it was computed: over `rayon` behind `parallel`,
/// a plain loop otherwise. Each face gets a [`Meter::split`] of `meter`
/// and the faces' steps are charged to it in face order, so the first
/// face whose running total crosses the budget stops the call with the
/// same count in both builds (ADR-0030 §4); every thread polls.
fn triangulate_faces(
    works: &[FaceWork],
    meter: &mut Meter<'_>,
) -> Result<Vec<FaceTriangles>, MeshError> {
    /// One face's outcome and steps into `meter`, in face order.
    fn settle(
        meter: &mut Meter<'_>,
        result: Result<FaceTriangles, MeshError>,
        steps: u64,
    ) -> Result<FaceTriangles, MeshError> {
        match result {
            Err(MeshError::Interrupted(stop)) => Err(meter.charge_stop(stop).into()),
            other => {
                meter.charge(steps)?;
                other
            }
        }
    }
    let mut out = Vec::with_capacity(works.len());
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        // Every result first, then the first error in face order: a
        // `Result` collected straight from `rayon` is whichever error a
        // thread met first.
        let base = meter.split();
        let all: Vec<(Result<FaceTriangles, MeshError>, u64)> = works
            .par_iter()
            .map(|w| {
                let mut own = base;
                let result = triangulate_face(w, &mut own);
                (result, own.steps())
            })
            .collect();
        for (result, steps) in all {
            out.push(settle(meter, result, steps)?);
        }
    }
    #[cfg(not(feature = "parallel"))]
    for w in works {
        let mut own = meter.split();
        let result = triangulate_face(w, &mut own);
        out.push(settle(meter, result, own.steps())?);
    }
    Ok(out)
}

/// How much longer the surface is along `u` than along `v` over the
/// region, as the two mean speeds `|∂P/∂u|` and `|∂P/∂v|` sampled over
/// its box.
///
/// A Delaunay triangulation in the raw parameters would call a torus's
/// `u`, along which the surface runs `R + r cos v` units per radian, and
/// its `v`, along which it runs `r`, the same length, and stretch
/// triangles across whichever is short — past the deviation the chord
/// steps promise, since the bound holds for a triangle a step wide, not
/// for one that spans the region. Scaling the domain by these speeds
/// makes it roughly isometric to the surface, which is the shape
/// Delaunay's empty-circle criterion is good at (ADR-0003; Open
/// CASCADE's `BRepMesh` scales its domain the same way). A direction the
/// surface is ruled along is then [`flattened`], since the criterion has
/// nothing to weigh there (ADR-0005).
fn uv_scale(surface: &Surface, bounds: [Interval; 2], steps: [f64; 2]) -> [f64; 2] {
    let mut sums = [0.0f64; 2];
    let mut count = 0.0;
    for i in 0..=SPEED_SAMPLES {
        let u = bounds[0].lerp(i as f64 / SPEED_SAMPLES as f64);
        for j in 0..=SPEED_SAMPLES {
            let e = surface.eval(u, bounds[1].lerp(j as f64 / SPEED_SAMPLES as f64));
            sums[0] += e.du.norm();
            sums[1] += e.dv.norm();
            count += 1.0;
        }
    }
    let mut scale = [sums[0] / count, sums[1] / count];
    let largest = scale[0].max(scale[1]);
    if !(largest.is_finite() && largest > 0.0) {
        return [1.0; 2];
    }
    for s in &mut scale {
        // A direction the surface does not move along at all — no face
        // has one over its whole region — would collapse the domain.
        *s = if s.is_finite() && *s > 0.0 {
            *s / largest
        } else {
            1.0
        };
    }
    flattened(scale, bounds, steps)
}

/// `scale` with a ruled direction flattened: on a surface curved along
/// one parameter and ruled along the other — a cylinder, a cone — the
/// ruled direction is scaled so the region's whole extent along it is
/// [`RULED_RIBBON`] of one chord step in the curved one.
///
/// A step along the ruling costs no deviation, so it must not compete in
/// the empty-circle criterion: in an isometric domain it does, and a
/// region whose boundary chains run oblique to the ruling — the wall of
/// a hole cut at an angle, whose two ends are ellipse sections — is
/// triangulated by joining each boundary point to the one *nearest* on
/// the other chain, which is offset along the ruling by the shear and so
/// travels a large part of a turn in the curved parameter, far past the
/// step the chord bound stands on. Flattening the region to a ribbon
/// leaves the curved parameter alone to decide, which is the mesh a
/// ruled face wants — one quad per step of its boundary — and costs no
/// interior points at all.
///
/// The bound: a Delaunay triangle's circumcircle holds no vertex, and a
/// circle that covers a ribbon of thickness `e` over a span `w` of the
/// curved parameter holds every boundary sample in that span, so
/// `w` is under the boundary's own step `d`; a circle of radius `r`
/// centred in the ribbon covers `2√(r² − e²)`, so `r² < d²/4 + e²` and
/// the triangle, which the circle contains, travels under `√(d² + 4e²)`
/// — within a few hundredths of `d` at `e = d / 8`.
///
/// A plane is ruled both ways and takes no chord step at all, so nothing
/// is flattened there and any triangulation of it is exact; a sphere, a
/// torus and a NURBS surface curve both ways and keep the isometric
/// domain their interior lattice is sized in.
fn flattened(scale: [f64; 2], bounds: [Interval; 2], steps: [f64; 2]) -> [f64; 2] {
    let mut out = scale;
    for curved in 0..2 {
        let ruled = 1 - curved;
        if !steps[curved].is_finite() || steps[ruled].is_finite() {
            continue;
        }
        let extent = bounds[ruled].length() * scale[ruled];
        let ribbon = RULED_RIBBON * steps[curved] * scale[curved];
        if extent.is_finite() && extent > ribbon && ribbon > 0.0 {
            out[ruled] = scale[ruled] * ribbon / extent;
        }
    }
    out
}

/// How many samples per direction [`uv_scale`] takes of the speeds: a
/// mean over the region, not a bound, so a coarse grid is enough.
const SPEED_SAMPLES: usize = 4;

/// How thick [`flattened`] leaves a ruled region, as a share of one
/// chord step in the curved direction: `1 / 8`, which by the bound in
/// [`flattened`] keeps a triangle's travel in the curved parameter under
/// `√(1 + 4 / 64)` of the boundary's own step — three hundredths over,
/// against the square in the deviation, so the inscribed-prism bound
/// holds as it does for a face whose boundary runs along the ruling.
const RULED_RIBBON: f64 = 0.125;

/// A (u, v) point in the scaled domain [`uv_scale`] defines.
fn scaled_point(p: Point2, scale: [f64; 2]) -> Point2 {
    Point2::new(p.x * scale[0], p.y * scale[1])
}

/// The interior points of a face's domain: a uniform (u, v) lattice at
/// most `steps` apart, strictly inside `bounds`, keeping the points the
/// loops wind around that lie on no loop segment.
///
/// A direction the surface is flat or ruled along has an infinite step
/// and so no interior line, which leaves the grid empty on a plane, a
/// cylinder and a cone: there the loops' own samples already bound the
/// chord (ADR-0003), with a cone's [`cone_rings`] beside them. A sphere,
/// a torus and a NURBS surface curve in both directions and get a lattice
/// sized by
/// [`arris_geom::Surface::chord_steps`], never by a
/// per-triangle error estimate.
fn interior_grid(
    face: FaceId,
    polygons: &[Polygon2],
    bounds: [Interval; 2],
    steps: [f64; 2],
) -> Result<Vec<Point2>, MeshError> {
    let mut counts = [1usize; 2];
    for dir in 0..2 {
        let length = bounds[dir].length();
        if !(length.is_finite() && length > 0.0 && steps[dir] > 0.0) {
            return Ok(Vec::new());
        }
        let wanted = (length / steps[dir]).ceil();
        if !wanted.is_finite() {
            return Ok(Vec::new());
        }
        counts[dir] = (wanted as usize).max(1);
    }
    // Capped by the lattice's total, not per direction: two directions
    // each under the old per-direction cap could still multiply into an
    // allocation and a CDT input no chord tolerance should ask for.
    let points_wanted = counts[0].saturating_mul(counts[1]);
    if points_wanted > MAX_INTERIOR_POINTS {
        return Err(MeshError::GridTooLarge {
            face,
            points: points_wanted,
        });
    }
    let mut points = Vec::new();
    for i in 1..counts[0] {
        let u = bounds[0].lerp(i as f64 / counts[0] as f64);
        for j in 1..counts[1] {
            let p = Point2::new(u, bounds[1].lerp(j as f64 / counts[1] as f64));
            let winding: i32 = polygons.iter().map(|q| q.winding_number(p)).sum();
            if winding != 0 && !polygons.iter().any(|q| q.contains(p)) {
                points.push(p);
            }
        }
    }
    Ok(points)
}

/// How many samples of a pcurve reads its (u, v)
/// extent from.
const OWN_BOX_SAMPLES: usize = 64;

/// The largest ratio between the radii of two consecutive rings of a cone
/// face, and the ratio a face's region must span before it takes any
/// (ADR-0052).
///
/// Two chains of constant `v`, each sampled at its own radius's `u`
/// step, need no point between them at any ratio: a Delaunay triangle
/// standing on one meets the other within half that one's step of its
/// base's middle, and a segment between samples of radii `ρ₁`, `ρ₂`
/// offset by `(h₁ + h₂) / 2` deviates by exactly the chord. A chain
/// running oblique to the ruling breaks that structure: a narrow chain
/// sampled at its own, coarser step leaves room between its samples for
/// a circumcircle whose triangle cuts across a wider chain's bulge, and
/// that measured 1.49 chords on a drilled frustum of ratio 22. Rings at a
/// ratio of 3 left 1.02 chords over a thousand random split and drilled
/// frusta — the ribbon's `√(1 + 4/64)` (ADR-0005) on the offset — and at
/// 2 none over two thousand.
pub const RING_RATIO: f64 = 2.0;

/// The ring points of a cone face: lines of constant `v` at the radii
/// `ρ_max / RING_RATIO^i` strictly above the region's smaller radius,
/// each sampled uniformly across the face's `u` box at the step its own
/// radius asks for ([`arris_geom::Surface::chord_steps`] over that one
/// line), keeping the points the loops wind around that lie on no loop
/// segment; a ring that would take fewer than two steps across the box
/// ends the run, since it has no sample strictly inside the box. Steiner
/// points like the lattice's: face-local, so the edges
/// and every neighbouring face are untouched.
///
/// A face reaching its apex is not passed here. Its degenerate edge is
/// a row of (u, v) samples that all map to one position, and in the
/// flattened ribbon (ADR-0005) a ring sparser than that row is no wall:
/// a sample beyond it meets the row on both sides of a ring point, the
/// apex's fan stops being one cycle and the mesh is open — 113 of 144
/// drilled cones did. Such a face needs none: its narrow end is the
/// apex, every segment from which is a ruling and so on the surface
/// (ADR-0052).
///
/// Every other surface kind takes none. The total with the lattice's
/// `already` points is held to [`MAX_INTERIOR_POINTS`].
fn cone_rings(
    face: FaceId,
    surface: &Surface,
    polygons: &[Polygon2],
    bounds: [Interval; 2],
    chord: f64,
    already: usize,
) -> Result<Vec<Point2>, MeshError> {
    let &Surface::Cone {
        radius, half_angle, ..
    } = surface
    else {
        return Ok(Vec::new());
    };
    let [u, v] = bounds;
    if !(u.is_bounded() && v.is_bounded()) {
        return Ok(Vec::new());
    }
    let sa = real::sin(half_angle);
    // The signed radius at each `v` end; a valid face lies on one nappe,
    // so its middle's sign is the region's.
    let (a, b) = (radius + v.lo() * sa, radius + v.hi() * sa);
    let sign = if a + b >= 0.0 { 1.0 } else { -1.0 };
    let (a, b) = ((a * sign).max(0.0), (b * sign).max(0.0));
    let (narrow, wide) = (a.min(b), a.max(b));
    let mut points = Vec::new();
    let mut rho = wide / RING_RATIO;
    while rho > narrow {
        let at = (sign * rho - radius) / sa;
        let Ok(line) = Interval::new(at, at) else {
            break;
        };
        let wanted = (u.length() / surface.chord_steps(chord, [u, line])[0]).ceil();
        if !(wanted.is_finite() && wanted >= 2.0) {
            break;
        }
        let n = wanted as usize;
        let total = already.saturating_add(points.len()).saturating_add(n - 1);
        if total > MAX_INTERIOR_POINTS {
            return Err(MeshError::GridTooLarge {
                face,
                points: total,
            });
        }
        for i in 1..n {
            let p = Point2::new(u.lerp(i as f64 / n as f64), at);
            let winding: i32 = polygons.iter().map(|q| q.winding_number(p)).sum();
            if winding != 0 && !polygons.iter().any(|q| q.contains(p)) {
                points.push(p);
            }
        }
        rho /= RING_RATIO;
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::Frame;

    fn cylinder(radius: f64) -> Surface {
        Surface::Cylinder {
            frame: Frame::world(),
            radius,
        }
    }

    /// A cylinder's ruled `v` is scaled so the region's height is an
    /// eighth of a chord step in `u`; a region already thinner than that
    /// is left alone, and a plane, which has no chord step at all, keeps
    /// its isometric scale whatever its region.
    #[test]
    fn a_ruled_direction_is_flattened_to_a_ribbon() {
        let chord = 1e-3;
        let radius = 3.0;
        let surface = cylinder(radius);
        let bounds = [
            Interval::new(0.0, core::f64::consts::TAU).unwrap(),
            Interval::new(0.0, 15.0).unwrap(),
        ];
        let steps = surface.chord_steps(chord, bounds);
        assert!(steps[0].is_finite() && !steps[1].is_finite());
        let scale = uv_scale(&surface, bounds, steps);
        let height = bounds[1].length() * scale[1];
        assert!(
            (height - RULED_RIBBON * steps[0] * scale[0]).abs() <= 1e-15,
            "the region is a ribbon an eighth of a step thick"
        );
        // A sliver shorter than the ribbon keeps the isometric scale.
        let short = [bounds[0], Interval::new(0.0, 1e-6).unwrap()];
        assert_eq!(
            uv_scale(&surface, short, surface.chord_steps(chord, short))[1],
            uv_scale(&surface, short, [f64::INFINITY; 2])[1]
        );
        // A plane is ruled both ways and is never flattened.
        let plane = Surface::Plane {
            frame: Frame::world(),
        };
        assert_eq!(
            uv_scale(&plane, bounds, plane.chord_steps(chord, bounds)),
            [1.0; 2]
        );
    }

    /// A frustum tube about `z`: radius `r0` at `z = 0` to `r1` at
    /// `z = h`, its bore a thin cylinder, so its cone face spans the
    /// ratio `r1 / r0` between two circles.
    fn frustum(m: &mut Model, r0: f64, r1: f64, h: f64) -> Body {
        use arris_geom::profile::{Profile, ProfileLoop, ProfileSegment};
        use arris_math::{Axis, Point3, Vec3};
        let plane = Frame::new(Point3::origin(), -Vec3::y(), Vec3::x()).unwrap();
        let p = Point2::new;
        let bore = 0.05;
        let profile = Profile {
            plane,
            outer: ProfileLoop::Path {
                start: p(bore, 0.0),
                segments: vec![
                    ProfileSegment::LineTo(p(r0, 0.0)),
                    ProfileSegment::LineTo(p(r1, h)),
                    ProfileSegment::LineTo(p(bore, h)),
                    ProfileSegment::LineTo(p(bore, 0.0)),
                ],
            },
            holes: Vec::new(),
        };
        let axis = Axis::z_at(Point3::origin());
        arris_debug::unmetered::revolve(m, &profile, axis, core::f64::consts::TAU)
            .unwrap()
            .0
    }

    /// How far the mesh's triangles on `body`'s cone faces leave the
    /// cone, as a share of `chord`: each triangle probed on a barycentric
    /// grid, since a segment between samples of two radii is farthest
    /// from the cone at `1 / (1 + √(ρ₂/ρ₁))` of the way, not at its
    /// middle.
    fn cone_excess(m: &Model, mesh: &TriMesh, chord: f64) -> f64 {
        let mut worst: f64 = 0.0;
        for range in mesh.faces() {
            let surface = m.surface(m.face(range.face).unwrap().surface()).unwrap();
            if !matches!(surface, Surface::Cone { .. }) {
                continue;
            }
            for i in range.triangles.clone() {
                let t = mesh.triangle_positions(i).unwrap();
                let corner = |k: usize| Vec3::new(t[k][0], t[k][1], t[k][2]);
                let n = 12;
                for a in 0..=n {
                    for b in 0..=(n - a) {
                        let (x, y) = (a as f64 / n as f64, b as f64 / n as f64);
                        let q = corner(0) * (1.0 - x - y) + corner(1) * x + corner(2) * y;
                        let distance = surface.project(q.into()).unwrap().distance;
                        worst = worst.max(distance / chord);
                    }
                }
            }
        }
        worst
    }

    /// A frustum of ratio 22 drilled across its wall at a slight tilt,
    /// found by a random sweep: with every edge sampled at its own
    /// radius's step and no rings, the narrow circle's coarse samples
    /// leave room for a triangle that cuts across the hole's rim at half
    /// a chord again; the rings bring it back within the chord.
    #[test]
    fn rings_remove_the_excess_of_edges_sampled_at_their_own_radius() {
        use arris_math::{Axis, Point3};
        let chord = 8.9e-4;
        let mut m = Model::default();
        let solid = frustum(&mut m, 0.15, 3.3, 2.0);
        let tilt = 0.058;
        let axis = Axis::new(
            Point3::new(-50.0, -0.02, 1.32 - 50.0 * tilt),
            Vec3::new(1.0, 0.0, tilt),
        )
        .unwrap();
        let length = 100.0 * (1.0 + tilt * tilt).sqrt();
        let (tool, _) =
            arris_debug::unmetered::primitive_cylinder(&mut m, axis, 0.3, length).unwrap();
        let (body, _) = arris_debug::unmetered::cut(&mut m, solid, tool).unwrap();
        let excess = |rings: bool| {
            let mesh = tessellate_under(
                &m,
                body,
                None,
                &MeshRequest::new(chord),
                &Control::NONE,
                rings,
            )
            .unwrap();
            assert!(mesh.is_closed());
            cone_excess(&m, &mesh, chord)
        };
        let bare = excess(false);
        assert!(
            bare > 1.2,
            "without rings the drilled frustum is {bare} chords off"
        );
        let ringed = excess(true);
        assert!(ringed <= 1.0, "with rings it is {ringed} chords off");
    }

    /// Rings stand between the region's radii at most [`RING_RATIO`]
    /// apart, and none where the region spans no more than the ratio.
    #[test]
    fn rings_step_down_from_the_wide_radius_at_the_ratio() {
        let (radius, half_angle) = (1.0, 0.6f64);
        let cone = Surface::Cone {
            frame: Frame::world(),
            radius,
            half_angle,
        };
        let v_at = |rho: f64| (rho - radius) / real::sin(half_angle);
        let u = Interval::new(0.0, 5.0).unwrap();
        let rings = |narrow: f64, wide: f64| -> Vec<f64> {
            let v = Interval::new(v_at(narrow), v_at(wide)).unwrap();
            let corners = [
                (u.lo(), v.lo()),
                (u.hi(), v.lo()),
                (u.hi(), v.hi()),
                (u.lo(), v.hi()),
            ];
            let square = Polygon2::from_points(corners.map(|(x, y)| Point2::new(x, y)));
            let points = cone_rings(FaceId::new(0, 0), &cone, &[square], [u, v], 1e-3, 0).unwrap();
            let mut radii: Vec<f64> = points
                .iter()
                .map(|p| radius + p.y * real::sin(half_angle))
                .collect();
            radii.dedup();
            radii
        };
        assert!(rings(1.0, 2.0).is_empty(), "a ratio of 2 takes no ring");
        let radii = rings(0.1, 10.0);
        let mut chain = vec![10.0];
        chain.extend(radii.iter());
        chain.push(0.1);
        assert_eq!(radii.len(), 6, "{radii:?}");
        for pair in chain.windows(2) {
            assert!(pair[0] / pair[1] <= RING_RATIO * (1.0 + 1e-12), "{chain:?}");
        }
    }
}
