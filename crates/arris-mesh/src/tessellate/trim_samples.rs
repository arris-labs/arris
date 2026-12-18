//! Shared edge refinement for proper crossings of planar trim chords.

use arris_geom::{CurveIntersection, GeomError, intersect_curves};
use arris_math::predicates::{Sign, orient2d};
use arris_math::{Frame, Tolerance, shift_into_range};

use super::*;
use arris_topo::Curve2Id;

use crate::cdt::SegmentRef;
use crate::circle_samples::CircleContact;

// This permits 256-fold local subdivision while bounding repeated ring scans.
const MAX_ROUNDS: usize = 8;

pub(super) struct PlanarFace<'a> {
    id: FaceId,
    loops: &'a [Loop],
    edges: BTreeSet<EdgeId>,
}

/// Close over planar rings that can request samples and all edges they
/// read. Circular contacts are between edges of these same rings.
pub(super) fn closure<'a>(
    m: &'a Model,
    faces: &[Face],
    needed: &mut BTreeSet<EdgeId>,
    meter: &mut Meter<'_>,
) -> Result<Vec<PlanarFace<'a>>, MeshError> {
    let mut planar = Vec::new();
    let mut incident = BTreeMap::<_, Vec<usize>>::new();
    for f in faces {
        meter.tick()?;
        let face = m.face(f.id)?;
        if !matches!(m.surface(face.surface())?, Surface::Plane { .. }) {
            continue;
        }
        let mut edges = BTreeSet::new();
        let mut circular = false;
        for c in face.loops().iter().flat_map(|l| l.coedges()) {
            meter.tick()?;
            edges.insert(c.edge());
            circular |= matches!(m.curve2(c.pcurve())?, Curve2::Circle { .. });
        }
        if circular {
            for &edge in &edges {
                meter.tick()?;
                incident.entry(edge).or_default().push(planar.len());
            }
            planar.push(PlanarFace {
                id: f.id,
                loops: face.loops(),
                edges,
            });
        }
    }
    let mut queue = Vec::new();
    for &edge in needed.iter() {
        meter.tick()?;
        queue.push(edge);
    }
    let mut visited = BTreeSet::new();
    while let Some(edge) = queue.pop() {
        for &face in incident.get(&edge).into_iter().flatten() {
            meter.tick()?;
            if visited.insert(face)
                && let Some(face) = planar.get(face)
            {
                for &edge in &face.edges {
                    meter.tick()?;
                    if needed.insert(edge) {
                        queue.push(edge);
                    }
                }
            }
        }
    }
    Ok(planar
        .into_iter()
        .enumerate()
        .filter_map(|(i, face)| visited.contains(&i).then_some(face))
        .collect())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SampleIndex {
    Vertex(VertexId),
    Interior(EdgeId, usize),
}

fn ring_samples(
    m: &Model,
    edges: &BTreeSet<EdgeId>,
    mut parameters: impl FnMut(EdgeId) -> Result<Vec<f64>, MeshError>,
    meter: &mut Meter<'_>,
) -> Result<BTreeMap<EdgeId, EdgeSamples<SampleIndex>>, MeshError> {
    let mut samples = BTreeMap::new();
    for &id in edges {
        let edge = m.edge(id)?;
        let params = parameters(id)?;
        let mut indices = Vec::with_capacity(params.len());
        for i in 0..params.len() {
            meter.tick()?;
            let index = if i == 0 || edge.is_degenerate() {
                SampleIndex::Vertex(edge.start())
            } else if i + 1 == params.len() {
                SampleIndex::Vertex(edge.end())
            } else {
                SampleIndex::Interior(id, i)
            };
            indices.push(index);
        }
        samples.insert(id, EdgeSamples { params, indices });
    }
    Ok(samples)
}

#[derive(Clone, Copy)]
struct Trim {
    edge: EdgeId,
    pcurve: Curve2Id,
    circular: bool,
    lo: f64,
    hi: f64,
}

struct Segment {
    id: SegmentRef,
    trim: Trim,
    a: Point2,
    b: Point2,
}

impl Segment {
    fn min_x(&self) -> f64 {
        self.a.x.min(self.b.x)
    }

    fn max_x(&self) -> f64 {
        self.a.x.max(self.b.x)
    }

    fn crosses(&self, other: &Self) -> bool {
        let opposite = |a, b| {
            matches!(
                (a, b),
                (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
            )
        };
        self.a.y.max(self.b.y) >= other.a.y.min(other.b.y)
            && other.a.y.max(other.b.y) >= self.a.y.min(self.b.y)
            && opposite(
                orient2d(self.a, self.b, other.a),
                orient2d(self.a, self.b, other.b),
            )
            && opposite(
                orient2d(other.a, other.b, self.a),
                orient2d(other.a, other.b, self.b),
            )
    }
}

fn segments(
    m: &Model,
    face: &PlanarFace<'_>,
    samples: &BTreeMap<EdgeId, EdgeSamples<SampleIndex>>,
) -> Result<Vec<Segment>, MeshError> {
    let mut first = BTreeMap::new();
    let mut segments = Vec::new();
    for (polygon, l) in face.loops.iter().enumerate() {
        let ring = sampled_ring(m, l, samples, &mut first, |c, a, b| {
            Ok::<_, NotFound>(Trim {
                edge: c.edge(),
                pcurve: c.pcurve(),
                circular: matches!(m.curve2(c.pcurve())?, Curve2::Circle { .. }),
                lo: a.min(b),
                hi: a.max(b),
            })
        })?;
        for (segment, ((a, _, trim), (b, _, _))) in
            ring.iter().zip(ring.iter().cycle().skip(1)).enumerate()
        {
            segments.push(Segment {
                id: SegmentRef { polygon, segment },
                trim: *trim.as_ref().map_err(Clone::clone)?,
                a: *a,
                b: *b,
            });
        }
    }
    segments.sort_by(|a, b| a.min_x().total_cmp(&b.min_x()).then(a.id.cmp(&b.id)));
    Ok(segments)
}

// Lift the planar chart into XY without changing either trim parameter.
// The circle's normal follows its chart handedness, so reversed charts
// produce the same parameter interval in the 3D support solver.
fn support(pcurve: &Curve2) -> Option<Curve> {
    let point = |p: Point2| Point3::new(p.x, p.y, 0.0);
    let lift = |v: arris_math::Vec2| Vec3::new(v.x, v.y, 0.0);
    match *pcurve {
        Curve2::Line { origin, direction } => Some(Curve::Line {
            origin: point(origin),
            direction: UnitVec3::new_unchecked(lift(direction.into_inner())),
        }),
        Curve2::Circle { frame, radius } => {
            let x = lift(frame.x().into_inner());
            let y = lift(frame.y().into_inner());
            let frame = Frame::from_orthonormal(point(frame.origin()), x, y, x.cross(&y)).ok()?;
            Some(Curve::Circle { frame, radius })
        }
        Curve2::Ellipse { .. } | Curve2::Nurbs(_) => None,
    }
}

fn disjoint(m: &Model, a: Trim, b: Trim, meter: &mut Meter<'_>) -> Result<bool, MeshError> {
    let Some((ca, cb)) = support(m.curve2(a.pcurve)?).zip(support(m.curve2(b.pcurve)?)) else {
        return Ok(false);
    };
    let precision = m.precision();
    let parametric = precision.parametric_tolerance;
    let (Ok(ra), Ok(rb)) = (
        Interval::new(a.lo - parametric, a.hi + parametric),
        Interval::new(b.lo - parametric, b.hi + parametric),
    ) else {
        return Ok(false);
    };
    let tolerance = Tolerance::new(
        m.edge(a.edge)?.tolerance().max(m.edge(b.edge)?.tolerance()),
        precision.angular_tolerance,
    );
    match intersect_curves(&ca, &cb, tolerance, meter) {
        Ok(CurveIntersection::Points(hits)) => Ok(!hits.iter().any(|hit| {
            hit.tangent
                || (shift_into_range(ra, hit.ta, ca.period()).is_some()
                    && shift_into_range(rb, hit.tb, cb.period()).is_some())
        })),
        Ok(CurveIntersection::Coincident) => Ok(false),
        Err(GeomError::Interrupted(stop)) => Err(stop.into()),
        // An inconclusive support calculation cannot authorize subdivision.
        Err(_) => Ok(false),
    }
}

fn inside_ball(m: &Model, id: EdgeId, t: f64) -> Result<bool, MeshError> {
    let Some((curve, _)) = m.edge(id)?.curve() else {
        return Ok(false);
    };
    Ok(inside_end(&end_balls(m, id)?, m.curve(curve)?.point(t)))
}

fn request(
    m: &Model,
    trim: Trim,
    samples: &BTreeMap<EdgeId, EdgeSamples<SampleIndex>>,
    requests: &mut BTreeMap<EdgeId, BTreeSet<u64>>,
) -> Result<bool, MeshError> {
    if !trim.circular {
        return Ok(false);
    }
    let edge = m.edge(trim.edge)?;
    let Some((curve, _)) = edge.curve() else {
        return Ok(false);
    };
    if !matches!(m.curve(curve)?, Curve::Circle { .. }) {
        return Ok(false);
    }
    let t = f64::midpoint(trim.lo, trim.hi);
    if !(trim.lo < t && t < trim.hi) || inside_ball(m, trim.edge, t)? {
        return Ok(false);
    }
    let sample = samples.get(&trim.edge).ok_or(NotFound::new(trim.edge))?;
    let pending = requests.entry(trim.edge).or_default();
    if pending.contains(&t.to_bits()) {
        return Ok(true);
    }
    if sample.params.len() + pending.len() > MAX_SEGMENTS_PER_PIECE {
        return Ok(false);
    }
    Ok(pending.insert(t.to_bits()))
}

pub(super) fn refine(
    m: &Model,
    faces: &[PlanarFace<'_>],
    contacts: &[CircleContact<'_>],
    mut base: impl FnMut(EdgeId) -> Result<Vec<f64>, MeshError>,
    selected: impl Fn(FaceId) -> bool,
    meter: &mut Meter<'_>,
) -> Result<BTreeMap<EdgeId, Vec<f64>>, MeshError> {
    let mut extra = BTreeMap::<EdgeId, Vec<f64>>::new();
    for round in 0..=MAX_ROUNDS {
        let mut refined = circle_samples::refine(
            m,
            contacts,
            |edge| extra.get(&edge).cloned().map_or_else(|| base(edge), Ok),
            |edge, t| inside_ball(m, edge, t),
            meter,
        )?;
        for (&edge, params) in &extra {
            refined.entry(edge).or_insert_with(|| params.clone());
        }
        let mut requests = BTreeMap::new();
        let mut unresolved = None;
        for face in faces {
            let samples = ring_samples(
                m,
                &face.edges,
                |edge| refined.get(&edge).cloned().map_or_else(|| base(edge), Ok),
                meter,
            )?;
            let segments = segments(m, face, &samples)?;
            for (i, a) in segments.iter().enumerate() {
                for b in segments.iter().skip(i + 1) {
                    meter.tick()?;
                    if b.min_x() > a.max_x() {
                        break;
                    }
                    if !(a.trim.circular || b.trim.circular)
                        || !a.crosses(b)
                        || !disjoint(m, a.trim, b.trim, meter)?
                    {
                        continue;
                    }
                    let mut progress = false;
                    if round < MAX_ROUNDS {
                        progress |= request(m, a.trim, &samples, &mut requests)?;
                        progress |= request(m, b.trim, &samples, &mut requests)?;
                    }
                    if !progress && selected(face.id) {
                        unresolved.get_or_insert(MeshError::Face {
                            face: face.id,
                            source: CdtError::Crossing { a: a.id, b: b.id },
                        });
                    }
                }
            }
        }
        if requests.is_empty() {
            return unresolved.map_or(Ok(refined), Err);
        }
        for (edge, additions) in requests {
            let mut params = refined.remove(&edge).map_or_else(|| base(edge), Ok)?;
            params.extend(additions.into_iter().map(f64::from_bits));
            params.sort_by(f64::total_cmp);
            extra.insert(edge, params);
        }
    }
    Err(MeshError::Internal(
        "trim refinement exceeded its round bound",
    ))
}
