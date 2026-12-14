//! Axial divergence fields for a shell that certifies a planar prism.

use std::collections::BTreeMap;

use arris_check::flux::{FluxError, face_flux};
use arris_geom::{Curve2, Surface};
use arris_math::{Frame, Meter, RELATIVE_ROUNDING, Vec3, is_negligible};
use arris_topo::entity::Coedge;
use arris_topo::{FaceId, Model};

use super::{Integrand, Sum};
use crate::OpError;

/// A cap-aligned frame uses Z for the extrusion axis. Each field is the
/// Z antiderivative of the desired monomial times the axial area element.
pub(super) const FIRST: [Integrand; 4] = [
    |p, n| p.z * n.z,
    |p, n| p.x * p.z * n.z,
    |p, n| p.y * p.z * n.z,
    |p, n| p.z * p.z / 2.0 * n.z,
];

pub(super) const SECOND: [Integrand; 6] = [
    |p, n| p.x * p.x * p.z * n.z,
    |p, n| p.y * p.y * p.z * n.z,
    |p, n| p.z * p.z * p.z / 3.0 * n.z,
    |p, n| p.x * p.y * p.z * n.z,
    |p, n| p.y * p.z * p.z / 2.0 * n.z,
    |p, n| p.x * p.z * p.z / 2.0 * n.z,
];

pub(super) struct Caps {
    pub(super) faces: [(FaceId, f64); 2],
    pub(super) frame: Frame,
}

impl Caps {
    pub(super) fn find(
        m: &Model,
        faces: &[(FaceId, f64)],
        reference: Vec3,
        meter: &mut Meter<'_>,
    ) -> Result<Option<Self>, OpError> {
        let mut planes = Vec::new();
        for &face @ (id, _) in faces {
            meter.tick()?;
            let Surface::Plane { frame } = m.surface(m.face(id)?.surface())? else {
                return Ok(None);
            };
            planes.push((face, frame));
        }
        let Some((_, first)) = planes.first() else {
            return Ok(None);
        };
        let a = first.z().into_inner();
        let mut b = a;
        let mut separation = 0.0;
        for &(_, frame) in &planes {
            meter.tick()?;
            let candidate = frame.z().into_inner();
            let cross = a.cross(&candidate).norm_squared();
            if cross > separation {
                separation = cross;
                b = candidate;
            }
        }
        if is_negligible(separation, 1.0) {
            return Ok(None);
        }
        // If both well-separated normals are from side planes, their
        // cross product is axial. Otherwise one of the normals is axial.
        'axes: for axis in [a, b, a.cross(&b).normalize()] {
            let mut caps = Vec::with_capacity(2);
            for &(face, frame) in &planes {
                meter.tick()?;
                if is_negligible(axis.cross(&frame.z()).norm(), 1.0) {
                    if caps.len() == 2 {
                        continue 'axes;
                    }
                    caps.push((face, frame));
                } else if !is_negligible(axis.dot(&frame.z()), 1.0) {
                    continue 'axes;
                }
            }
            let &[(first, frame), (other, other_frame)] = caps.as_slice() else {
                continue;
            };
            let z = frame.z();
            let delta = other_frame.origin() - frame.origin();
            if first.1 * other.1 * z.dot(&other_frame.z()) >= 0.0
                || is_negligible(delta.dot(&z), delta.norm())
            {
                continue;
            }
            let cap_faces = [first, other];
            if is_negligible(z.cross(&other_frame.z()).norm(), 1.0)
                && (projected_boundary_agrees(m, &planes, frame, reference, meter)?
                    || cap_rims_agree(m, &planes, cap_faces, frame, reference, meter)?)
                && side_projection_is_negligible(m, &planes, cap_faces, frame, meter)?
            {
                return Ok(Some(Self {
                    faces: cap_faces,
                    frame: *frame,
                }));
            }
        }
        Ok(None)
    }

    pub(super) fn local_flux(&self, displacement: Vec3, normal: Vec3) -> (Vec3, Vec3) {
        let p = self.frame.vec_to_local(displacement);
        let axial_normal = Vec3::new(0.0, 0.0, self.frame.z().dot(&normal));
        (p, axial_normal)
    }
}

/// Bound the side flux by the sum of absolute projected side areas times
/// the largest magnitude of each field's antiderivative on the sides.
/// Using projected area accounts for tall, slightly drafted sides that
/// pass the angular filter but have a projection as large as the caps.
fn side_projection_is_negligible(
    m: &Model,
    planes: &[((FaceId, f64), &Frame)],
    caps: [(FaceId, f64); 2],
    cap: &Frame,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    let mut cap_area = Sum::default();
    let mut side_area = Sum::default();
    for &((id, _), plane) in planes {
        meter.tick()?;
        let is_cap = id == caps[0].0 || id == caps[1].0;
        // Use the same plane Jacobian and axial projection as the flux.
        let axial = cap.z().dot(&plane.x().cross(&plane.y()));
        if !is_cap && axial == 0.0 {
            continue;
        }
        let area = match face_flux(m, id, |_, _| axial) {
            Ok(area) if area.is_finite() => area.abs(),
            Ok(_) | Err(FluxError::Unintegrable { .. }) => return Ok(false),
            Err(FluxError::NotFound(e)) => return Err(e.into()),
        };
        if is_cap {
            if area == 0.0 {
                return Ok(false);
            }
            cap_area.add(area);
        } else {
            side_area.add(area);
        }
    }
    let scale = cap_area.value();
    Ok(scale.is_finite() && is_negligible(side_area.value(), scale))
}

/// A line or a single linear spline span with equal weights is affine in
/// the edge parameter. Matching each endpoint to its shared vertex in
/// projection certifies that the projected edge and its junctions agree
/// to rounding. A trim gap along the axis can therefore carry zero flux.
fn projected_boundary_agrees(
    m: &Model,
    planes: &[((FaceId, f64), &Frame)],
    cap: &Frame,
    reference: Vec3,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    for &((id, _), frame) in planes {
        meter.tick()?;
        for l in m.face(id)?.loops() {
            if l.coedges().is_empty() {
                return Ok(false);
            }
            for coedge in l.coedges() {
                meter.tick()?;
                let Some(ends) = trim_ends(m, coedge, frame, reference)? else {
                    return Ok(false);
                };
                if ends
                    .iter()
                    .any(|end| !transverse_is_negligible(end.vertex_delta, end.scale, cap))
                {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

/// Certify the same prism from its original cap trims when tolerance sewing
/// moves a junction shared by the caps and sides. Each pair of opposed rim
/// segments must close in its original cap loop and have the same projection.
/// The paired segments are the opposite edges of one side face, where their
/// full trim points agree and the other two coedges run axially. Thus the
/// side supports extend the same oriented section along the cap axis.
fn cap_rims_agree(
    m: &Model,
    planes: &[((FaceId, f64), &Frame)],
    caps: [(FaceId, f64); 2],
    cap: &Frame,
    reference: Vec3,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    let mut rim_edges = BTreeMap::new();
    for (cap_index, (id, sign)) in caps.into_iter().enumerate() {
        meter.tick()?;
        let face = m.face(id)?;
        let Surface::Plane { frame } = m.surface(face.surface())? else {
            return Ok(false);
        };
        for l in face.loops() {
            let mut first: Option<TrimEnd> = None;
            let mut previous: Option<TrimEnd> = None;
            for coedge in l.coedges() {
                meter.tick()?;
                let Some(mut ends) = trim_ends(m, coedge, frame, reference)? else {
                    return Ok(false);
                };
                if coedge.orientation().sign() < 0.0 {
                    ends.reverse();
                }
                if previous.is_some_and(|p| !p.same_projection(ends[0], cap)) {
                    return Ok(false);
                }
                first.get_or_insert(ends[0]);
                previous = Some(ends[1]);
                if sign < 0.0 {
                    ends.reverse();
                }
                if rim_edges.insert(coedge.edge(), (cap_index, ends)).is_some() {
                    return Ok(false);
                }
            }
            let (Some(first), Some(last)) = (first, previous) else {
                return Ok(false);
            };
            if !first.same_projection(last, cap) {
                return Ok(false);
            }
        }
    }

    for &((id, sign), frame) in planes {
        meter.tick()?;
        if id == caps[0].0 || id == caps[1].0 {
            continue;
        }
        let [l] = m.face(id)?.loops() else {
            return Ok(false);
        };
        if l.coedges().len() != 4 {
            return Ok(false);
        }
        let mut rims = [None; 2];
        for (index, coedge) in l.coedges().iter().enumerate() {
            meter.tick()?;
            let Some(mut ends) = trim_ends(m, coedge, frame, reference)? else {
                return Ok(false);
            };
            if let Some((cap_index, rim)) = rim_edges.remove(&coedge.edge()) {
                if sign * coedge.orientation().sign() < 0.0 {
                    ends.reverse();
                }
                if rims[cap_index].is_some()
                    || !ends[0].same_point(rim[1])
                    || !ends[1].same_point(rim[0])
                {
                    return Ok(false);
                }
                rims[cap_index] = Some((index, rim));
            } else if !ends[0].same_projection(ends[1], cap) {
                return Ok(false);
            }
        }
        let [Some((i, first)), Some((j, other))] = rims else {
            return Ok(false);
        };
        if i.abs_diff(j) != 2
            || !first[0].same_projection(other[1], cap)
            || !first[1].same_projection(other[0], cap)
        {
            return Ok(false);
        }
    }
    Ok(rim_edges.is_empty())
}

#[derive(Clone, Copy)]
struct TrimEnd {
    point: Vec3,
    vertex_delta: Vec3,
    scale: Vec3,
}

impl TrimEnd {
    fn same_point(self, other: Self) -> bool {
        let delta = self.point - other.point;
        let scale = self.scale + other.scale;
        delta
            .iter()
            .zip(scale.iter())
            .all(|(&d, &s)| s.is_finite() && is_negligible(d, s))
    }

    fn same_projection(self, other: Self, cap: &Frame) -> bool {
        transverse_is_negligible(self.point - other.point, self.scale + other.scale, cap)
    }
}

fn transverse_is_negligible(delta: Vec3, scale: Vec3, cap: &Frame) -> bool {
    let error = cap.vec_to_local(delta);
    let x_scale = cap.x().abs().dot(&scale);
    let y_scale = cap.y().abs().dot(&scale);
    x_scale.is_finite()
        && y_scale.is_finite()
        && is_negligible(error.x, x_scale)
        && is_negligible(error.y, y_scale)
}

/// Extract the affine trim endpoints with their geometry-scale rounding
/// bounds and require each lifted endpoint to meet its vertex tolerance.
fn trim_ends(
    m: &Model,
    coedge: &Coedge,
    frame: &Frame,
    reference: Vec3,
) -> Result<Option<[TrimEnd; 2]>, OpError> {
    let edge = m.edge(coedge.edge())?;
    let range = edge.range();
    if !range.is_bounded() || range.length() <= 0.0 {
        return Ok(None);
    }
    let curve = m.curve2(coedge.pcurve())?;
    let chart_scale = match curve {
        Curve2::Line { origin, direction } => {
            origin.coords.abs() + direction.abs() * range.lo().abs().max(range.hi().abs())
        }
        Curve2::Nurbs(spline) => {
            let ([a, b], [wa, wb]) = (spline.control_points(), spline.weights()) else {
                return Ok(None);
            };
            if spline.degree() != 1
                || wa != wb
                || spline.period().is_some()
                || !spline.domain().contains(range.lo())
                || !spline.domain().contains(range.hi())
            {
                return Ok(None);
            }
            a.coords.abs().sup(&b.coords.abs())
        }
        Curve2::Circle { .. } | Curve2::Ellipse { .. } => return Ok(None),
    };
    let origin = frame.origin().coords - reference;
    let chart_x = frame.x().abs() * chart_scale.x;
    let chart_y = frame.y().abs() * chart_scale.y;
    let end = |u, id| -> Result<Option<TrimEnd>, OpError> {
        let uv = curve.eval(u).point;
        let vertex = m.vertex(id)?;
        let displacement = frame.vec_to_world(Vec3::new(uv.x, uv.y, 0.0));
        // Use differences from the vertex or shell reference before adding
        // the chart displacement so a shared translation cancels first.
        let vertex_delta = (frame.origin() - vertex.point()) + displacement;
        let scale = origin.abs() + (vertex.point().coords - reference).abs() + chart_x + chart_y;
        let gap = (vertex_delta.abs() - RELATIVE_ROUNDING * scale).sup(&Vec3::zeros());
        Ok((gap.norm() <= vertex.tolerance()).then_some(TrimEnd {
            point: origin + displacement,
            vertex_delta,
            scale,
        }))
    };
    let [Some(start), Some(end)] = [end(range.lo(), edge.start())?, end(range.hi(), edge.end())?]
    else {
        return Ok(None);
    };
    Ok(Some([start, end]))
}
