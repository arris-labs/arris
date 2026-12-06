//! Keep a resolved plane section and a nearby cylinder seam distinct.

use std::collections::BTreeSet;

use arris_geom::region2::Side;
use arris_geom::{Curve, Curve2, MeetKind, Surface};
use arris_math::{Frame, Interval, Point3, RELATIVE_ROUNDING, is_negligible};
use arris_topo::{Edge, EdgeId, FaceId, Shape};

use super::{Build, projected_origin_rounding, tangent_plane_distance};
use crate::boolean::faces::{EdgeInfo, FaceInfo};
use crate::boolean::meet_curves;
use crate::error::OpError;

pub(super) struct ResolvedSeam<'m> {
    pub(super) edge: EdgeId,
    seam: &'m Curve,
    range: Interval,
    wall: FaceId,
    plane: FaceId,
    trim: Vec<EdgeId>,
    frame: &'m Frame,
    height: f64,
    linear: f64,
}

impl<'m, 'c> Build<'m, 'c> {
    /// Find a straight, two-use cylinder seam whose written ruling is
    /// separated from a plane that crosses the cylinder beside it or
    /// lies tangent to the void.
    pub(super) fn find_resolved_seams(&mut self) -> Result<(), OpError> {
        let mut resolved = Vec::new();
        let mut separated = BTreeSet::new();
        for (pi, pair) in self.pairs.iter().enumerate() {
            let (a, b) = self.pair_infos(pi);
            let [a_side, b_side] = pair.operands;
            let (plane, wall, plane_side, wall_side) = if matches!(a.surface, Surface::Plane { .. })
            {
                (a, b, a_side, b_side)
            } else {
                (b, a, b_side, a_side)
            };
            let (
                Surface::Plane { frame },
                Surface::Cylinder {
                    frame: axis,
                    radius,
                },
            ) = (plane.surface, wall.surface)
            else {
                continue;
            };
            let lines = || {
                meet_curves(&pair.intersection, MeetKind::Crossing)
                    .map(|(_, c)| c)
                    .filter(|c| matches!(c, Curve::Line { .. }))
            };
            let crossing = is_negligible(frame.z().dot(&axis.z()), 1.0) && lines().next().is_some();
            let tangent_bore = wall.orientation.is_reversed()
                && meet_curves(&pair.intersection, MeetKind::Touch)
                    .any(|(_, curve)| matches!(curve, Curve::Line { .. }))
                && tangent_plane_distance(frame, axis, *radius)
                    .is_some_and(|distance| distance * plane.orientation.sign() < 0.0);
            if !crossing && !tangent_bore {
                continue;
            }
            for &id in wall.edges() {
                let Some(edge) = self.edge_info(wall_side, id) else {
                    continue;
                };
                let Curve::Line { direction, .. } = edge.curve else {
                    continue;
                };
                if !is_negligible(direction.cross(&axis.z()).norm(), 1.0)
                    || !edge.bounds.intersects(&plane.bounds)
                {
                    continue;
                }
                let at = edge.curve.point(edge.range.midpoint());
                let height = frame.z().dot(&(at - frame.origin()));
                let linear = edge.tolerance.max(plane.tolerance).max(wall.tolerance);
                if height.abs() > linear {
                    continue;
                }
                self.tick()?;
                let rounding = plane_rounding(frame, at);
                if height.abs() <= rounding || !written_ruling(wall, edge, axis) {
                    continue;
                }
                if tangent_bore {
                    // A straight edge on the material side at both ends
                    // misses the plane over its entire written range.
                    if [edge.range.lo(), edge.range.hi()].into_iter().all(|t| {
                        let point = edge.curve.point(t);
                        let height = frame.z().dot(&(point - frame.origin()));
                        // Line evaluation also rounds its parameter offset.
                        let rounding = plane_rounding(frame, point) + RELATIVE_ROUNDING * t.abs();
                        height * plane.orientation.sign() < -rounding
                    }) {
                        separated.insert((edge.id, plane.id));
                    }
                    continue;
                }
                let record = ResolvedSeam {
                    edge: edge.id,
                    seam: edge.curve,
                    range: edge.range,
                    wall: wall.id,
                    plane: plane.id,
                    trim: plane.edges().to_vec(),
                    frame,
                    height,
                    linear,
                };
                if lines()
                    .filter(|curve| {
                        curve
                            .project(at)
                            .is_ok_and(|p| p.distance <= linear + rounding)
                    })
                    .count()
                    == 1
                    && !self.faces[plane_side].iter().any(|f| {
                        !matches!(f.surface, Surface::Plane { .. } | Surface::Cylinder { .. })
                            && f.edges().iter().any(|id| {
                                record.trim.contains(id)
                                    && self
                                        .edge_info(plane_side, *id)
                                        .is_some_and(|trim| edge.bounds.intersects(&trim.bounds))
                            })
                    })
                {
                    resolved.push(record);
                }
            }
        }
        self.resolved_seams = resolved;
        self.separated_bore_seams = separated;
        Ok(())
    }

    /// A boundary-band sample beside the certified seam or its opposed
    /// planar trim has a resolved side in the chart.
    pub(super) fn resolved_trim_side(
        &self,
        face: &FaceInfo<'_>,
        boundary: Shape,
        point: Point3,
        uv: arris_math::Point2,
    ) -> Option<Side> {
        let edge = Edge::try_from(boundary).ok()?;
        self.resolved_seams
            .iter()
            .any(|s| s.separates_from_trim(face, edge.id, point))
            .then(|| {
                if face.domain.winds_around(uv) {
                    Side::Inside
                } else {
                    Side::Outside
                }
            })
    }
}

fn plane_rounding(frame: &Frame, point: Point3) -> f64 {
    let normal = frame.z().into_inner();
    RELATIVE_ROUNDING * (point - frame.origin()).norm()
        + projected_origin_rounding(normal, point, frame.origin())
}

/// Both written pcurves must carry the same spatial ruling.
pub(super) fn written_ruling(wall: &FaceInfo<'_>, edge: &EdgeInfo<'_>, axis: &Frame) -> bool {
    let mut uses = wall.uses.iter().filter(|(id, _)| *id == edge.id);
    let (Some((_, a)), Some((_, b)), None) = (uses.next(), uses.next(), uses.next()) else {
        return false;
    };
    [a, b]
        .into_iter()
        .all(|pcurve| pcurve_is_ruling(wall, edge, axis, pcurve))
}

pub(super) fn pcurve_is_ruling(
    wall: &FaceInfo<'_>,
    edge: &EdgeInfo<'_>,
    axis: &Frame,
    pcurve: &Curve2,
) -> bool {
    let Curve2::Line { direction, .. } = pcurve else {
        return false;
    };
    is_negligible(direction.x, 1.0)
        && [edge.range.lo(), edge.range.hi()].into_iter().all(|t| {
            let spatial = edge.curve.point(t);
            let uv = pcurve.point(t);
            let written = wall.surface.point(uv.x, uv.y);
            let scale = spatial.coords.norm() + (spatial - axis.origin()).norm() + t.abs();
            is_negligible((spatial - written).norm(), scale)
        })
}

impl ResolvedSeam<'_> {
    fn height(&self, point: Point3) -> f64 {
        self.frame.z().dot(&(point - self.frame.origin()))
    }

    pub(super) fn on_plane(&self, point: Point3) -> bool {
        self.height(point).abs() <= plane_rounding(self.frame, point)
    }

    pub(super) fn near(&self, point: Point3) -> bool {
        self.seam.project(point).is_ok_and(|on| {
            on.distance <= self.linear + plane_rounding(self.frame, point)
                && self.range.contains(on.t)
        })
    }

    /// Label nearby candidates by the closer of the two supports. The
    /// ordinary merge can still coalesce estimates of one incidence.
    pub(super) fn near_plane(&self, point: Point3) -> Option<bool> {
        self.near(point).then(|| {
            let height = self.height(point);
            height.abs() <= (height - self.height).abs()
        })
    }

    fn is_trim(&self, face: &FaceInfo<'_>, edge: EdgeId) -> bool {
        (face.id == self.wall && edge == self.edge)
            || (face.id != self.plane && self.trim.contains(&edge))
    }

    fn separates_from_trim(&self, face: &FaceInfo<'_>, edge: EdgeId, point: Point3) -> bool {
        if !self.is_trim(face, edge) || !self.near(point) {
            return false;
        }
        if edge == self.edge {
            (self.height(point) - self.height).abs() > plane_rounding(self.frame, point)
        } else {
            !self.on_plane(point)
        }
    }

    pub(super) fn neighbors_plane(&self, face: &FaceInfo<'_>) -> bool {
        face.id != self.plane && face.edges().iter().any(|e| self.trim.contains(e))
    }

    pub(super) fn resolves_hit(
        &self,
        edge: &EdgeInfo<'_>,
        face: &FaceInfo<'_>,
        point: Point3,
    ) -> bool {
        self.edge == edge.id && self.neighbors_plane(face) && self.near(point)
    }

    pub(super) fn is_seam_plane(&self, edge: &EdgeInfo<'_>, face: &FaceInfo<'_>) -> bool {
        self.edge == edge.id && self.plane == face.id
    }

    pub(super) fn is_pair(&self, first: &FaceInfo<'_>, second: &FaceInfo<'_>) -> bool {
        [first.id, second.id].contains(&self.plane) && [first.id, second.id].contains(&self.wall)
    }
}
