//! Keep a resolved plane section and a nearby cylinder seam distinct.

use arris_geom::region2::Side;
use arris_geom::{Curve, Curve2, MeetKind, Surface};
use arris_math::{Frame, Interval, Point3, RELATIVE_ROUNDING, is_negligible};
use arris_topo::{Edge, EdgeId, FaceId, Shape};

use super::{Build, projected_origin_rounding};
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
    /// separated from a plane that crosses the cylinder beside it.
    pub(super) fn find_resolved_seams(&mut self) -> Result<(), OpError> {
        let mut resolved = Vec::new();
        for (pi, pair) in self.pairs.iter().enumerate() {
            let (a, b) = self.pair_infos(pi);
            let (plane, wall, plane_side, wall_side, frame, axis) = match (a.surface, b.surface) {
                (Surface::Plane { frame }, Surface::Cylinder { frame: axis, .. }) => {
                    (a, b, pair.operands[0], pair.operands[1], frame, axis)
                }
                (Surface::Cylinder { frame: axis, .. }, Surface::Plane { frame }) => {
                    (b, a, pair.operands[1], pair.operands[0], frame, axis)
                }
                _ => continue,
            };
            let lines = || {
                meet_curves(&pair.intersection, MeetKind::Crossing)
                    .map(|(_, c)| c)
                    .filter(|c| matches!(c, Curve::Line { .. }))
            };
            if !is_negligible(frame.z().dot(&axis.z()), 1.0) || lines().next().is_none() {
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
                let rounding = record.rounding(at);
                if height.abs() <= rounding || !written_ruling(wall, edge, axis) {
                    continue;
                }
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

/// Both written pcurves must carry the same spatial ruling.
fn written_ruling(wall: &FaceInfo<'_>, edge: &EdgeInfo<'_>, axis: &Frame) -> bool {
    let mut uses = wall.uses.iter().filter(|(id, _)| *id == edge.id);
    let (Some((_, a)), Some((_, b)), None) = (uses.next(), uses.next(), uses.next()) else {
        return false;
    };
    [a, b].into_iter().all(|pcurve| {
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
    })
}

impl ResolvedSeam<'_> {
    fn height(&self, point: Point3) -> f64 {
        self.frame.z().dot(&(point - self.frame.origin()))
    }

    fn rounding(&self, point: Point3) -> f64 {
        let normal = self.frame.z().into_inner();
        RELATIVE_ROUNDING * (point - self.frame.origin()).norm()
            + projected_origin_rounding(normal, point, self.frame.origin())
    }

    pub(super) fn on_plane(&self, point: Point3) -> bool {
        self.height(point).abs() <= self.rounding(point)
    }

    pub(super) fn near(&self, point: Point3) -> bool {
        self.seam.project(point).is_ok_and(|on| {
            on.distance <= self.linear + self.rounding(point) && self.range.contains(on.t)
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
            (self.height(point) - self.height).abs() > self.rounding(point)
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
