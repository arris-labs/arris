//! Axial divergence fields for a shell that certifies a planar prism.

use arris_geom::{Curve2, Surface};
use arris_math::{Frame, Meter, Point3, RELATIVE_ROUNDING, Vec3, is_negligible};
use arris_topo::{FaceId, Model};

use super::Integrand;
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
            // Confirm all supports against the actual frame used for flux.
            // The candidate axis can be a cross product of two side normals.
            for &((id, _), plane) in &planes {
                meter.tick()?;
                let residual = if id == first.0 || id == other.0 {
                    z.cross(&plane.z()).norm()
                } else {
                    z.dot(&plane.z())
                };
                if !is_negligible(residual, 1.0) {
                    continue 'axes;
                }
            }
            if projected_boundary_agrees(m, &planes, frame, meter)? {
                return Ok(Some(Self {
                    faces: [first, other],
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

/// A line or a single linear spline span with equal weights is affine in
/// the edge parameter. Matching each endpoint to its shared vertex in
/// projection certifies that the projected edge and its junctions agree
/// to rounding. A trim gap along the axis can therefore carry zero flux.
fn projected_boundary_agrees(
    m: &Model,
    planes: &[((FaceId, f64), &Frame)],
    cap: &Frame,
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
                let edge = m.edge(coedge.edge())?;
                let range = edge.range();
                if !range.is_bounded() || range.length() <= 0.0 {
                    return Ok(false);
                }
                let curve = m.curve2(coedge.pcurve())?;
                let chart_scale = match curve {
                    Curve2::Line { origin, .. } => {
                        origin.coords.amax() + range.lo().abs().max(range.hi().abs())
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
                        a.coords.amax().max(b.coords.amax())
                    }
                    Curve2::Circle { .. } | Curve2::Ellipse { .. } => return Ok(false),
                };
                for (u, id) in [(range.lo(), edge.start()), (range.hi(), edge.end())] {
                    let uv = curve.eval(u).point;
                    let image = frame.to_world(Point3::new(uv.x, uv.y, 0.0));
                    let vertex = m.vertex(id)?;
                    let delta = image - vertex.point();
                    let error = cap.vec_to_local(delta);
                    let scale =
                        frame.origin().coords.amax() + chart_scale + vertex.point().coords.amax();
                    if !is_negligible(error.x, scale)
                        || !is_negligible(error.y, scale)
                        || delta.norm() > vertex.tolerance() + RELATIVE_ROUNDING * scale
                    {
                        return Ok(false);
                    }
                }
            }
        }
    }
    Ok(true)
}
