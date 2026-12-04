//! An inward planar shell whose cavity closes below its selected opening.
//! Intersect the shifted wall half-spaces and the fixed opening half-space,
//! then keep the stock's exterior and build the cavity as a reversed shell.

use std::collections::{BTreeMap, BTreeSet};

use arris_geom::{Curve, Surface};
use arris_math::{Frame, Meter, Point3, RELATIVE_ROUNDING, Tolerance, real};
use arris_topo::builder::{
    Assembly, Builder, EdgeKey, EdgeSpec, FaceSpec, UseSpec, VertexKey, VertexSpec,
};
use arris_topo::entity::BodyKind;
use arris_topo::{Body, Face, FaceId, Model, Provenance};

use crate::body_view::BodyView;
use crate::error::{Fault, OpError};
use crate::offset::{self, PlaneEq, faces_at, three_plane_point};
use crate::primitive::{line, line_in_plane};
use crate::rebuild::{along, forward};

struct Plane {
    face: Face,
    frame: Frame,
    eq: PlaneEq,
    tolerance: f64,
}

impl Plane {
    fn distance(&self, point: Point3) -> f64 {
        self.eq.normal.dot(&point.coords) - self.eq.offset
    }
}

struct Corner {
    point: Point3,
    supports: BTreeSet<FaceId>,
    rounding: f64,
}

pub(super) fn build(
    m: &mut Model,
    body: Body,
    opening: FaceId,
    thickness: f64,
    meter: &mut Meter<'_>,
) -> Result<Option<(Body, Provenance)>, OpError> {
    let shells = m.shells(body)?;
    let &[shell] = shells.as_slice() else {
        return Ok(None);
    };
    let view = BodyView::of(m, body)?;
    let Some(stock) = Stock::read(m, &view, opening, thickness, meter)? else {
        return Ok(None);
    };
    let Some(cavity) = stock.cavity(meter)? else {
        return Ok(None);
    };
    Ok(Some(cavity.assemble(m, body, shell, &view, meter)?))
}

/// The shifted supporting planes, expressed relative to the opening's origin.
struct Stock {
    origin: Point3,
    planes: Vec<Plane>,
    opening: FaceId,
    tol: Tolerance,
    clearance: f64,
    rounding: f64,
}

impl Stock {
    fn read(
        m: &Model,
        view: &BodyView,
        opening: FaceId,
        thickness: f64,
        meter: &mut Meter<'_>,
    ) -> Result<Option<Self>, OpError> {
        let Surface::Plane { frame } = m.surface(m.face(opening)?.surface())? else {
            return Ok(None);
        };
        let origin = frame.origin();
        let tol = m.precision().tolerance();
        let mut tolerance = tol.linear;
        for (&id, uses) in &view.uses {
            meter.tick()?;
            let edge = m.edge(id)?;
            let Some((curve, range)) = edge.curve() else {
                return Ok(None);
            };
            if !matches!(m.curve(curve)?, Curve::Line { .. }) {
                return Ok(None);
            }
            if uses.iter().any(|u| u.face == opening)
                && view.tangent_at(m, id, range.midpoint(), thickness, tol)? == Some(true)
            {
                return Ok(None);
            }
            tolerance = tolerance.max(edge.tolerance());
        }
        let vertices = view
            .vertex_edges
            .keys()
            .map(|&id| m.vertex(id))
            .collect::<Result<Vec<_>, _>>()?;
        let mut reach = origin.coords.norm() + thickness;
        for v in &vertices {
            tolerance = tolerance.max(v.tolerance());
            reach = reach.max(v.point().coords.norm() + (v.point() - origin).norm());
        }
        let mut planes = Vec::with_capacity(view.faces.len());
        for &id in &view.faces {
            meter.tick()?;
            let face = m.face(id)?;
            let Surface::Plane { frame } = m.surface(face.surface())? else {
                return Ok(None);
            };
            if face.loops().len() != 1 {
                return Ok(None);
            }
            let orientation = view.orientation[&id];
            let normal = frame.z().into_inner() * orientation.sign();
            for v in &vertices {
                meter.tick()?;
                if normal.dot(&(v.point() - frame.origin()))
                    > tol.linear.max(face.tolerance()).max(v.tolerance())
                {
                    return Ok(None);
                }
            }
            let frame = if id == opening {
                *frame
            } else {
                frame.with_origin(frame.origin() - normal * thickness)
            };
            let eq = PlaneEq {
                normal,
                offset: normal.dot(&(frame.origin() - origin)),
            };
            planes.push(Plane {
                face: Face::new(id, orientation),
                frame,
                eq,
                tolerance: face.tolerance(),
            });
            tolerance = tolerance.max(face.tolerance());
            reach = reach.max(frame.origin().coords.norm() + eq.offset.abs());
        }
        let rounding = RELATIVE_ROUNDING * reach;
        let clearance = 2.0 * tolerance + rounding;
        if !reach.is_finite() || rounding >= tol.linear || thickness <= clearance {
            return Ok(None);
        }
        Ok(Some(Self {
            origin,
            planes,
            opening,
            tol,
            clearance,
            rounding,
        }))
    }

    /// The half-spaces are bounded if their recession cone contains only zero.
    /// Once the normals span 3D, any nonzero cone has an extreme ray along
    /// the intersection of two of its bounding planes.
    fn bounded(&self, meter: &mut Meter<'_>) -> Result<bool, OpError> {
        for (i, a) in self.planes.iter().enumerate() {
            for b in &self.planes[..i] {
                meter.tick()?;
                let cross = a.eq.normal.cross(&b.eq.normal);
                let length = cross.norm();
                if length == 0.0 {
                    continue;
                }
                let direction = cross / length;
                let mut positive = false;
                let mut negative = false;
                for p in &self.planes {
                    meter.tick()?;
                    let dot = p.eq.normal.dot(&direction);
                    positive |= dot > self.tol.angular;
                    negative |= dot < -self.tol.angular;
                    if positive && negative {
                        break;
                    }
                }
                if !positive || !negative {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Enumerate feasible triple intersections. Multiple triples may
    /// describe one corner. Merge them within arithmetic precision, and
    /// refuse when distinct corners or the opening cannot be resolved.
    fn cavity(&self, meter: &mut Meter<'_>) -> Result<Option<Cavity<'_>>, OpError> {
        let Some(opening) = self.planes.iter().find(|p| p.face.id == self.opening) else {
            return Err(invariant("the selected plane of a sealed shell"));
        };
        let mut corners: Vec<Corner> = Vec::new();
        for (i, a) in self.planes.iter().enumerate() {
            for (j, b) in self.planes[..i].iter().enumerate() {
                let cross = a.eq.normal.cross(&b.eq.normal);
                for c in &self.planes[..j] {
                    meter.tick()?;
                    let det = cross.dot(&c.eq.normal);
                    if det.abs() <= self.tol.angular {
                        continue;
                    }
                    let point = three_plane_point(a.eq, b.eq, c.eq, det);
                    let rounding = self.rounding
                        + RELATIVE_ROUNDING
                            * (point.coords.norm()
                                + a.eq.offset.abs()
                                + b.eq.offset.abs()
                                + c.eq.offset.abs())
                            / det.abs();
                    let mut supports = BTreeSet::new();
                    for p in &self.planes {
                        meter.tick()?;
                        let d = p.distance(point);
                        if d > rounding {
                            supports.clear();
                            break;
                        }
                        if d.abs() <= rounding {
                            supports.insert(p.face.id);
                        }
                    }
                    if supports.is_empty() {
                        continue;
                    }
                    if !rounding.is_finite()
                        || rounding >= self.tol.linear
                        || [a, b, c].iter().any(|p| !supports.contains(&p.face.id))
                        || opening.distance(point) + rounding >= -self.clearance
                    {
                        return Ok(None);
                    }
                    let mut duplicate = false;
                    for other in &corners {
                        meter.tick()?;
                        let distance = (other.point - point).norm();
                        let rounding = rounding + other.rounding;
                        if distance <= rounding && supports == other.supports {
                            duplicate = true;
                            break;
                        }
                        if distance <= self.clearance + rounding || supports == other.supports {
                            return Ok(None);
                        }
                    }
                    if !duplicate {
                        corners.push(Corner {
                            point,
                            supports,
                            rounding,
                        });
                    }
                }
            }
        }
        if corners.len() < 4 || !self.bounded(meter)? {
            return Ok(None);
        }
        // A ball around the mean must fit inside every plane. This certifies
        // positive volume even when an offset has nearly collapsed.
        let centre = Point3::from(
            corners
                .iter()
                .map(|c| c.point.coords)
                .sum::<arris_math::Vec3>()
                / corners.len() as f64,
        );
        let rounding = corners
            .iter()
            .map(|c| c.rounding)
            .fold(self.rounding, f64::max);
        if self
            .planes
            .iter()
            .any(|p| p.distance(centre) + rounding >= -self.clearance)
        {
            return Ok(None);
        }
        let mut facets = Vec::new();
        let mut directed_edges = BTreeSet::new();
        for plane in &self.planes {
            meter.tick()?;
            let mut walk: Vec<usize> = corners
                .iter()
                .enumerate()
                .filter_map(|(i, v)| v.supports.contains(&plane.face.id).then_some(i))
                .collect();
            if walk.is_empty() {
                continue;
            }
            if walk.len() < 3 {
                return Ok(None);
            }
            let centre = Point3::from(
                walk.iter()
                    .map(|&i| corners[i].point.coords)
                    .sum::<arris_math::Vec3>()
                    / walk.len() as f64,
            );
            let angle = |i: usize| {
                let d = plane.frame.vec_to_local(corners[i].point - centre);
                real::atan2(d.y, d.x)
            };
            walk.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
            if !plane.face.orientation.is_reversed() {
                walk.reverse();
            }
            for (&a, &b) in walk.iter().zip(walk.iter().cycle().skip(1)) {
                meter.tick()?;
                if !directed_edges.insert((a, b)) {
                    return Ok(None);
                }
            }
            facets.push((plane, walk));
        }
        // A missing or unresolved corner can leave an artificial chord
        // on a plane. Every facet edge must also bound the opposite walk.
        for &(a, b) in &directed_edges {
            meter.tick()?;
            if !directed_edges.contains(&(b, a)) {
                return Ok(None);
            }
        }
        Ok(Some(Cavity {
            origin: self.origin,
            corners,
            facets,
        }))
    }
}

struct Cavity<'a> {
    origin: Point3,
    corners: Vec<Corner>,
    facets: Vec<(&'a Plane, Vec<usize>)>,
}

impl Cavity<'_> {
    fn assemble(
        &self,
        m: &mut Model,
        body: Body,
        shell: arris_topo::Shell,
        view: &BodyView,
        meter: &mut Meter<'_>,
    ) -> Result<(Body, Provenance), OpError> {
        let tol = m.precision().default_tolerance;
        let points: Vec<_> = self
            .corners
            .iter()
            .map(|v| self.origin + v.point.coords)
            .collect();
        let face_tolerances: BTreeMap<_, _> = self
            .facets
            .iter()
            .map(|(plane, _)| (plane.face.id, plane.tolerance))
            .collect();
        let tolerance_of = |supports: &BTreeSet<FaceId>| {
            supports
                .iter()
                .filter_map(|id| face_tolerances.get(id).copied())
                .fold(tol, f64::max)
        };
        let mut assembly = Assembly {
            vertices: points
                .iter()
                .zip(&self.corners)
                .map(|(&point, corner)| VertexSpec::New {
                    point,
                    tolerance: tolerance_of(&corner.supports),
                })
                .collect(),
            ..Assembly::default()
        };
        let exterior = m.faces(body)?.into_iter().map(FaceSpec::Keep).collect();
        assembly.shells.push(exterior);
        let mut inner = Vec::new();
        let mut edge_at = BTreeMap::new();
        let mut edge_sources = Vec::new();
        for (plane, walk) in &self.facets {
            meter.tick()?;
            let mut boundary = Vec::with_capacity(walk.len());
            for (&a, &b) in walk.iter().zip(walk.iter().cycle().skip(1)) {
                meter.tick()?;
                let (lo, hi) = (a.min(b), a.max(b));
                let (p, q) = (points[lo], points[hi]);
                let edge = match edge_at.entry((lo, hi)) {
                    std::collections::btree_map::Entry::Occupied(slot) => *slot.get(),
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        let index = assembly.edges.len();
                        slot.insert(index);
                        let supports = self.corners[lo]
                            .supports
                            .intersection(&self.corners[hi].supports)
                            .copied()
                            .collect();
                        assembly.edges.push(EdgeSpec::New {
                            geometry: line(m, p, q)?,
                            start: VertexKey::New(lo),
                            end: VertexKey::New(hi),
                            tolerance: tolerance_of(&supports),
                        });
                        edge_sources.push(supports);
                        index
                    }
                };
                boundary.push(UseSpec {
                    edge: EdgeKey::New(edge),
                    orientation: along(a < b),
                    pcurve: line_in_plane(m, &plane.frame, p, q),
                });
            }
            inner.push(FaceSpec::New {
                surface: m.add_surface(Surface::Plane { frame: plane.frame }),
                orientation: plane.face.orientation.flipped(),
                loops: vec![boundary],
                tolerance: plane.tolerance,
            });
        }
        assembly.shells.push(inner);
        let (builder, slots) = Builder::assemble(m, tol, assembly)?;
        let built = builder.finish(m, BodyKind::Solid)?;
        meter.tick()?;
        offset::checked_full(m, built.body)?;

        let mut record = Provenance::new();
        let [outer, void] = built.shells.as_slice() else {
            return Err(invariant("the two shells of a sealed cavity"));
        };
        record.add_modified(forward(shell.id), forward(*outer));
        record.add_generated(body.shape(), forward(*void));
        record.add_modified(body.shape(), built.body.shape());
        for &face in &view.faces {
            meter.tick()?;
            record.add_modified(forward(face), forward(face));
        }
        let [_, inner] = slots.faces.as_slice() else {
            return Err(invariant("the face slots of a sealed cavity"));
        };
        for ((plane, _), slot) in self.facets.iter().zip(inner) {
            meter.tick()?;
            let face = *built
                .faces
                .get(slot)
                .ok_or(invariant("a face of the cavity"))?;
            record.add_generated(forward(plane.face.id), forward(face));
        }
        let mut edges = BTreeMap::new();
        for (&id, uses) in &view.uses {
            meter.tick()?;
            let supports: BTreeSet<_> = uses.iter().map(|u| u.face).collect();
            edges
                .entry(supports)
                .and_modify(|parent| *parent = None)
                .or_insert(Some(id));
        }
        for (supports, slot) in edge_sources.iter().zip(&slots.edges) {
            meter.tick()?;
            let edge = *built
                .edges
                .get(slot)
                .ok_or(invariant("an edge of the cavity"))?;
            if let Some(Some(parent)) = edges.get(supports) {
                record.add_modified(forward(*parent), forward(*parent));
                record.add_generated(forward(*parent), forward(edge));
            } else {
                for &face in supports {
                    record.add_generated(forward(face), forward(edge));
                }
            }
        }
        let mut vertices = BTreeMap::new();
        for &id in view.vertex_edges.keys() {
            meter.tick()?;
            let supports: BTreeSet<_> = faces_at(view, id).into_iter().collect();
            vertices
                .entry(supports)
                .and_modify(|parent| *parent = None)
                .or_insert(Some(id));
        }
        for (corner, slot) in self.corners.iter().zip(&slots.vertices) {
            meter.tick()?;
            let vertex = *built
                .vertices
                .get(slot)
                .ok_or(invariant("a vertex of the cavity"))?;
            if let Some(Some(parent)) = vertices.get(&corner.supports) {
                record.add_modified(forward(*parent), forward(*parent));
                record.add_generated(forward(*parent), forward(vertex));
            } else {
                for &face in &corner.supports {
                    record.add_generated(forward(face), forward(vertex));
                }
            }
        }
        Ok((built.body, record))
    }
}

fn invariant(what: &'static str) -> OpError {
    OpError::Internal(Fault::Invariant { what })
}
