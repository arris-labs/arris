//! Axial divergence fields for a shell that certifies a planar prism.

use arris_check::flux::{FluxError, face_flux};
use arris_geom::{Curve2, Surface};
use arris_math::{Frame, Meter, RELATIVE_ROUNDING, Vec3, is_negligible};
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
                && projected_boundary_agrees(m, &planes, frame, reference, meter)?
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
        let x = frame.x().abs();
        let y = frame.y().abs();
        let origin = (frame.origin().coords - reference).abs();
        for l in m.face(id)?.loops() {
            if l.coedges().is_empty() {
                return Ok(false);
            }
            for coedge in l.coedges() {
                meter.tick()?;
                let edge = m.edge(coedge.edge())?;
                let range = edge.range();
                if !range.is_bounded() || range.length() <= 0.0 {
                    return Ok(false);
                }
                let curve = m.curve2(coedge.pcurve())?;
                let chart_scale = match curve {
                    Curve2::Line { origin, direction } => {
                        origin.coords.abs()
                            + direction.abs() * range.lo().abs().max(range.hi().abs())
                    }
                    Curve2::Nurbs(spline) => {
                        let ([a, b], [wa, wb]) = (spline.control_points(), spline.weights()) else {
                            return Ok(false);
                        };
                        if spline.degree() != 1
                            || wa != wb
                            || spline.period().is_some()
                            || !spline.domain().contains(range.lo())
                            || !spline.domain().contains(range.hi())
                        {
                            return Ok(false);
                        }
                        a.coords.abs().sup(&b.coords.abs())
                    }
                    Curve2::Circle { .. } | Curve2::Ellipse { .. } => return Ok(false),
                };
                for (u, id) in [(range.lo(), edge.start()), (range.hi(), edge.end())] {
                    let uv = curve.eval(u).point;
                    let vertex = m.vertex(id)?;
                    // Subtract the origin and vertex before adding the chart
                    // displacement so a shared translation cancels first.
                    let origin_minus_vertex = frame.origin() - vertex.point();
                    let delta =
                        origin_minus_vertex + frame.vec_to_world(Vec3::new(uv.x, uv.y, 0.0));
                    let error = cap.vec_to_local(delta);
                    // Bound the subtraction by the operands in the shell's
                    // frame to allow input rounding at the geometry's scale.
                    // The chart terms and projection weights are componentwise.
                    let scale = origin
                        + (vertex.point().coords - reference).abs()
                        + x * chart_scale.x
                        + y * chart_scale.y;
                    let x_scale = cap.x().abs().dot(&scale);
                    let y_scale = cap.y().abs().dot(&scale);
                    let gap = (delta.abs() - RELATIVE_ROUNDING * scale).sup(&Vec3::zeros());
                    if !(x_scale.is_finite()
                        && y_scale.is_finite()
                        && is_negligible(error.x, x_scale)
                        && is_negligible(error.y, y_scale)
                        && gap.norm() <= vertex.tolerance())
                    {
                        return Ok(false);
                    }
                }
            }
        }
    }
    Ok(true)
}
