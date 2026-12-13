//! Edge pieces on another face: paves on their edges, images in the
//! receiving chart, and common blocks along shared boundaries.

use std::collections::{BTreeMap, BTreeSet};

use arris_geom::region2::Side;
use arris_geom::{
    Curve, Curve2, FitError, GeomError, GeomKind, MeetKind, PCURVE_SAMPLES, Surface,
    SurfaceIntersection,
};
use arris_math::{
    Frame, Interval, Point3, RELATIVE_ROUNDING, Vec3, is_negligible, real, shift_into_range,
};
use arris_topo::{EdgeId, FaceId};

use super::seam::{pcurve_is_ruling, written_ruling};
use super::sections::{line_source_scale, same_line_block};
use super::{
    Block, Build, End, g_face_of, geometry, projected_origin_rounding, tangent_plane_distance,
};
use crate::boolean::faces::{EdgeInfo, FaceInfo};
use crate::boolean::{CommonBlock, EdgeImage, Pave, meet_curves, pairs_reusing_section};
use crate::error::{Fault, OpError};

enum TrimSides {
    /// Ordinary image placement applies.
    Unclassified,
    SameSide,
    /// Both rays of a convex planar corner enter the receiving solid.
    InteriorCorner,
}

type IncidentFaces<'a, 'm> = [(&'a FaceInfo<'m>, Option<usize>)];

struct PlanarWedge {
    normals: [Vec3; 2],
    rays: [Vec3; 2],
}

impl PlanarWedge {
    fn enters(&self, ray: Vec3, threshold: f64) -> bool {
        self.normals
            .iter()
            .all(|&normal| signed_angle(normal, ray) < -threshold)
    }
}

fn shares_trim(blocks: &[CommonBlock], piece: (EdgeId, usize), face: &FaceInfo<'_>) -> bool {
    blocks.iter().any(|b| {
        (b.a == piece && face.edges().contains(&b.b.0))
            || (b.b == piece && face.edges().contains(&b.a.0))
    })
}

/// A fitted image keeps the edge's spatial curve. On a cylinder the radial
/// distance is a lower bound on any pcurve's residual at that parameter.
/// A witness above the fitter's half-tolerance margin (ADR-0018) rules out
/// refining the fit alone. A curve on the source face can be this far from
/// the receiver when both faces are coincident within their tolerances.
fn cylindrical_image_exceeds_fit_margin(
    curve: &Curve,
    range: Interval,
    surface: &Surface,
    fit: f64,
) -> bool {
    let (Curve::Nurbs(_), Surface::Cylinder { frame, radius }) = (curve, surface) else {
        return false;
    };
    (0..=PCURVE_SAMPLES).any(|i| {
        let point = curve.point(range.lerp(i as f64 / PCURVE_SAMPLES as f64));
        let local = frame.to_local(point);
        let distance = (real::hypot(local.x, local.y) - radius).abs();
        let roundoff = RELATIVE_ROUNDING * (point.coords.norm() + frame.origin().coords.norm());
        distance > 0.5 * fit + roundoff
    })
}

impl<'m, 'c> Build<'m, 'c> {
    /// Every edge of a face of a `Coincident` pair paved by every section
    /// vertex that lies on it within the vertex's tolerance and is not
    /// one of its ends: the vertices the other operand's edges made on
    /// neighbouring faces, which the pieces along the shared surface
    /// have to meet at (ADR-0004). A vertex nothing ends at — two branches
    /// of a traced section crossing on the faces' boundary and leaving
    /// both, no hit, no operand vertex and no section edge there — has
    /// nothing for the pieces to meet, and paves nothing.
    pub(super) fn pave_coincident_edges(&mut self) {
        let m = self.m;
        let mut used = vec![false; self.vertices.len()];
        for (k, v) in self.vertices.iter().enumerate() {
            used[k] = !(v.hits.is_empty() && v.crossings.is_empty() && v.existing.is_empty());
        }
        for s in &self.sections {
            for k in [s.start, s.end] {
                if let Some(u) = used.get_mut(k) {
                    *u = true;
                }
            }
        }
        let mut edges: BTreeSet<(usize, EdgeId)> = BTreeSet::new();
        for (pi, pair) in self.pairs.iter().enumerate() {
            if pair.intersection != SurfaceIntersection::Coincident {
                continue;
            }
            let (fa, fb) = self.pair_infos(pi);
            let [oa, ob] = pair.operands;
            edges.extend(fa.edges().iter().map(|&e| (oa, e)));
            edges.extend(fb.edges().iter().map(|&e| (ob, e)));
        }
        // An edge lying in a face of the other operand is paved the same
        // way, whether or not a face of its own is coincident with it: its
        // pieces can also split that face as images.
        for &(e, _) in &self.coincident {
            if let Some(operand) = self.operand_of_edge(e) {
                edges.insert((operand, e));
            }
        }
        let mut wanted: Vec<(EdgeId, f64, usize)> = Vec::new();
        for (side, id) in edges {
            let Some(e) = self.edge_info(side, id) else {
                continue;
            };
            for (k, v) in self.vertices.iter().enumerate() {
                if !used[k] {
                    continue;
                }
                let point = v.point(m);
                if e.vertex_at(point).is_some() || e.ends.iter().any(|x| v.existing.contains(&x.0))
                {
                    continue;
                }
                let Ok(projection) = e.curve.project(point) else {
                    continue;
                };
                if projection.distance > v.tolerance(m) {
                    continue;
                }
                let Some(t) = e.in_range(projection.t) else {
                    continue;
                };
                if t == e.range.lo() || t == e.range.hi() {
                    continue;
                }
                wanted.push((id, t, k));
            }
        }
        for (edge, t, vertex) in wanted {
            let list = self.paves.entry(edge).or_default();
            if list.iter().all(|p| p.vertex != vertex) {
                list.push(Pave { t, vertex });
                list.sort_by(|x, y| x.t.total_cmp(&y.t));
            }
        }
    }

    /// The piece of an edge of `other` that `block` of `e` is a piece
    /// of: an edge on the same curve (the curve–curve `Coincident`
    /// verdict, never the polygon band) whose piece overlaps it — either
    /// midpoint strictly inside the other's range — and then the same
    /// piece: both midpoints inside, the same ends. `None` when no piece
    /// of `other` overlaps; the fault when one overlaps without being the
    /// same piece, since every vertex the two edges share should have
    /// paved both.
    pub(super) fn matching_block(
        &self,
        side: usize,
        e: &EdgeInfo<'m>,
        block: &Block,
        other: &FaceInfo<'m>,
    ) -> Result<Option<(EdgeId, Block, bool)>, OpError> {
        let fault = || {
            OpError::Internal(Fault::CommonBlock {
                edge: e.id,
                face: other.id,
            })
        };
        let mid = e.curve.point(block.range.midpoint());
        let Some(other_side) = self.operand_of_face(other.id) else {
            return Ok(None);
        };
        for &gid in other.edges() {
            let same = if side < other_side {
                self.same_curve.contains(&(e.id, gid))
            } else {
                self.same_curve.contains(&(gid, e.id))
            };
            if !same {
                continue;
            }
            let Some(g) = self.edge_info(other_side, gid) else {
                continue;
            };
            let Ok(on_g) = g.curve.project(mid) else {
                continue;
            };
            for gb in self.blocks_of(g) {
                let g_mid = g.curve.point(gb.range.midpoint());
                let Ok(on_e) = e.curve.project(g_mid) else {
                    continue;
                };
                let e_in_g = Self::strictly_inside(g, gb.range, on_g.t);
                let g_in_e = Self::strictly_inside(e, block.range, on_e.t);
                if !(e_in_g || g_in_e) {
                    continue;
                }
                if !(e_in_g && g_in_e) {
                    return Err(fault());
                }
                let reversed = e.curve.eval(block.range.midpoint()).d1.dot(
                    &g.curve
                        .eval(g.in_range(on_g.t).unwrap_or(gb.range.midpoint()))
                        .d1,
                ) < 0.0;
                let (es, ee) = (self.canonical(block.start), self.canonical(block.end));
                let (gs, ge) = (self.canonical(gb.start), self.canonical(gb.end));
                let ends_match = if reversed {
                    es == ge && ee == gs
                } else {
                    es == gs && ee == ge
                };
                if !ends_match {
                    return Err(fault());
                }
                return Ok(Some((gid, gb, reversed)));
            }
        }
        Ok(None)
    }

    /// `block` of `e`, an edge of face `f` of operand `side`, as an image
    /// on `other` under pair `pi`: kept when the block lies inside that
    /// face, with its pcurve there and the edge's tolerance raised to
    /// cover the receiving face and the pcurve's residual. A midpoint in
    /// the polygon band uses winding unless the block contains an exterior
    /// trim touch of this pair.
    pub(super) fn image(
        &self,
        pi: usize,
        side: usize,
        e: &EdgeInfo<'m>,
        f: &FaceInfo<'m>,
        other: &FaceInfo<'m>,
        block: &Block,
    ) -> Result<Option<EdgeImage>, OpError> {
        let mid = e.curve.point(block.range.midpoint());
        let projection = other
            .surface
            .project(mid)
            .map_err(|err| geometry(err, e.shape(), other.shape()))?;
        let (s, shift) = other.domain.side(projection.uv);
        let uv_mid = projection.uv + shift;
        let inside = match s {
            Side::Outside => false,
            Side::Inside => true,
            Side::Boundary => {
                for hit in &self.crossings {
                    if hit.pair != pi || !hit.tangent || (hit.a != e.id && hit.b != e.id) {
                        continue;
                    }
                    self.tick()?;
                    let t = if hit.a == e.id { hit.ta } else { hit.tb };
                    // Neither trim enters the other beside this touch.
                    // A crossing that could change sides would pave the
                    // edge, so the touch decides this block's side.
                    if shift_into_range(block.range, t, e.curve.period()).is_some() {
                        return Ok(None);
                    }
                }
                other.domain.winds_around(projection.uv)
            }
        };
        if !inside {
            return Ok(None);
        }
        let fit = e.tolerance + f.tolerance.max(other.tolerance);
        let (pcurve, residual) = self
            .pcurve_of(other, f, e.curve, block.range, uv_mid, fit, &[])
            .map_err(|error| {
                if matches!(
                    error,
                    OpError::Internal(Fault::Geometry(GeomError::Fit(FitError::Diverged { .. })))
                ) && cylindrical_image_exceeds_fit_margin(
                    e.curve,
                    block.range,
                    other.surface,
                    fit,
                ) {
                    return OpError::Unsupported {
                        a: (GeomKind::Curve(e.curve.kind()), e.shape()),
                        b: (GeomKind::Surface(other.surface.kind()), other.shape()),
                    };
                }
                error
            })?;
        let tolerance = e.tolerance.max(other.tolerance).max(residual);
        if tolerance > self.precision.max_tolerance {
            return Err(OpError::Tolerance {
                entity: e.shape(),
                wanted: tolerance,
            });
        }
        let on = self
            .operand_of_face(other.id)
            .ok_or(OpError::Internal(Fault::Invariant {
                what: "the operand of an image's face",
            }))?;
        Ok(Some(EdgeImage {
            pair: pi,
            operand: side,
            on,
            edge: e.id,
            index: block.index,
            range: block.range,
            pcurve,
            tolerance,
        }))
    }

    /// Whether piece `index` of `edge` is already among `images` on
    /// `face`: an edge piece is placed on a face once, whichever pair
    /// meets it first.
    fn held(&self, images: &[EdgeImage], edge: EdgeId, index: usize, face: FaceId) -> bool {
        images.iter().any(|x| {
            let pair = &self.pairs[x.pair];
            let on = if x.on == pair.operands[1] {
                pair.b
            } else {
                pair.a
            };
            (x.edge, x.index, on) == (edge, index, face)
        })
    }

    /// On a plane or a cylinder's axial isoparameter the direction into
    /// the trim is constant along the straight edge. It is the natural
    /// normal crossed with the stored coedge tangent. An inward convex
    /// planar corner can bound two cut sectors if its block spans the wall.
    fn trim_sides(
        &self,
        edge: &EdgeInfo<'m>,
        other: &FaceInfo<'m>,
        owners: &IncidentFaces<'_, 'm>,
    ) -> Result<TrimSides, OpError> {
        let (Curve::Line { origin, direction }, Surface::Plane { frame }) =
            (edge.curve, other.surface)
        else {
            return Ok(TrimSides::Unclassified);
        };
        let [(a, _), (b, _)] = owners else {
            return Ok(TrimSides::Unclassified);
        };
        let plane_normal = frame.z();
        let mut angles = [0.0; 2];
        let mut into_trims = [Vec3::zeros(); 2];
        for (i, owner) in [a, b].into_iter().enumerate() {
            let face = self.m.face(owner.id)?;
            let mut uses = face
                .loops()
                .iter()
                .flat_map(|l| l.coedges())
                .filter(|c| c.edge() == edge.id);
            let Some(coedge) = uses.next() else {
                return Err(OpError::Internal(Fault::Invariant {
                    what: "an incident face's coedge for a coincident edge",
                }));
            };
            if uses.next().is_some() {
                return Ok(TrimSides::Unclassified);
            }
            let (normal, tangent, axial_pcurve) = match owner.surface {
                Surface::Plane { frame } => (frame.z(), direction.into_inner(), None),
                Surface::Cylinder {
                    frame: cylinder,
                    radius,
                } => {
                    self.tick()?;
                    let pcurve = self.m.curve2(coedge.pcurve())?;
                    let Curve2::Line { origin, direction } = pcurve else {
                        return Ok(TrimSides::Unclassified);
                    };
                    if direction.x != 0.0 {
                        return Ok(TrimSides::Unclassified);
                    }
                    let axis = cylinder.z().into_inner();
                    let Some(normal) = owner.surface.normal(origin.x, origin.y) else {
                        return Ok(TrimSides::Unclassified);
                    };
                    (normal, axis * direction.y, Some((pcurve, cylinder, radius)))
                }
                Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_) => return Ok(TrimSides::Unclassified),
            };
            let into_trim = normal.cross(&(tangent * coedge.orientation().sign()));
            let signed = plane_normal.dot(&into_trim);
            if let Some((pcurve, cylinder, radius)) = axial_pcurve {
                for t in [edge.range.lo(), edge.range.hi()] {
                    let v = pcurve.point(t).y;
                    // At constant u the radial normal is the ruling's
                    // radial direction, and v is its axial displacement.
                    let trim = *radius * normal.into_inner() + v * cylinder.z().into_inner();
                    let distances = [
                        plane_distance(*origin, t * direction.into_inner(), t.abs(), frame),
                        plane_distance(cylinder.origin(), trim, *radius + v.abs(), frame),
                    ];
                    if distances
                        .into_iter()
                        .any(|distance| leaves_toward_plane(distance, signed))
                    {
                        return Ok(TrimSides::Unclassified);
                    }
                }
            }
            into_trims[i] = into_trim;
            angles[i] = signed_angle(plane_normal.into_inner(), into_trim);
        }
        let threshold = self.precision.angular_tolerance;
        let [first, second] = angles;
        if !((first > threshold && second > threshold)
            || (first < -threshold && second < -threshold))
        {
            return Ok(TrimSides::Unclassified);
        }
        if angles
            .iter()
            .all(|angle| angle * other.orientation.sign() < -threshold)
            && let (Surface::Plane { frame: fa }, Surface::Plane { frame: fb }) =
                (a.surface, b.surface)
            && signed_angle(fa.z().into_inner() * a.orientation.sign(), into_trims[1]) < -threshold
            && signed_angle(fb.z().into_inner() * b.orientation.sign(), into_trims[0]) < -threshold
        {
            return Ok(TrimSides::InteriorCorner);
        }
        Ok(TrimSides::SameSide)
    }

    /// Two convex planar trims determine the material sector in the
    /// normal plane at every interior point of a straight block.
    fn planar_wedge(
        &self,
        edge: &EdgeInfo<'m>,
        block: &Block,
        owners: [&FaceInfo<'m>; 2],
    ) -> Result<Option<PlanarWedge>, OpError> {
        let Curve::Line { origin, direction } = edge.curve else {
            return Ok(None);
        };
        let mut wedge = PlanarWedge {
            normals: [Vec3::zeros(); 2],
            rays: [Vec3::zeros(); 2],
        };
        for ((normal, ray), owner) in wedge.normals.iter_mut().zip(&mut wedge.rays).zip(owners) {
            let Surface::Plane { frame } = owner.surface else {
                return Ok(None);
            };
            let face = self.m.face(owner.id)?;
            let mut uses = face
                .loops()
                .iter()
                .flat_map(|l| l.coedges())
                .filter(|c| c.edge() == edge.id);
            let Some(coedge) = uses.next() else {
                return Ok(None);
            };
            let pc = self.m.curve2(coedge.pcurve())?;
            let Curve2::Line { direction: uv, .. } = pc else {
                return Ok(None);
            };
            if uses.next().is_some()
                || !is_negligible(frame.z().dot(direction), 1.0)
                || !is_negligible(
                    (frame.vec_to_local(direction.into_inner()).xy() - **uv).norm(),
                    1.0,
                )
            {
                return Ok(None);
            }
            let within = owner.tolerance.min(self.precision.parametric_tolerance);
            let on_support = [block.range.lo(), block.range.hi()].into_iter().all(|t| {
                let (distance, rounding) =
                    plane_distance(*origin, t * direction.into_inner(), t.abs(), frame);
                rounding.is_finite()
                    && distance.abs() <= rounding
                    && (pc.point(t) - frame.to_local(edge.curve.point(t)).xy()).norm() <= within
            });
            if !on_support {
                return Ok(None);
            }
            *normal = frame.z().into_inner() * owner.orientation.sign();
            *ray = frame.z().cross(direction) * coedge.orientation().sign();
        }
        let [na, nb] = wedge.normals;
        let [ra, rb] = wedge.rays;
        let threshold = self.precision.angular_tolerance;
        Ok(
            (signed_angle(na, rb) < -threshold && signed_angle(nb, ra) < -threshold)
                .then_some(wedge),
        )
    }

    /// Find a receiving trim that would be drawn twice if this block
    /// were imaged. Canonical ends give the correspondence. The bounded
    /// spatial supports and the affine trace in the receiving chart
    /// establish coincidence throughout that interval.
    fn matching_planar_trim(
        &self,
        e: &EdgeInfo<'m>,
        block: &Block,
        owners: &IncidentFaces<'_, 'm>,
        wall_side: usize,
        wall: &FaceInfo<'m>,
    ) -> Result<Option<(EdgeId, Block, bool)>, OpError> {
        let (Curve::Line { direction, .. }, Surface::Plane { frame }, [(a, _), (b, _)]) =
            (e.curve, wall.surface, owners)
        else {
            return Ok(None);
        };
        let [start @ End::Section(_), end @ End::Section(_)] =
            [block.start, block.end].map(|v| self.canonical(v))
        else {
            return Ok(None);
        };
        if start == end {
            return Ok(None);
        }
        let ta = [block.range.lo(), block.range.hi()];
        let chart = ta.map(|t| frame.to_local(e.curve.point(t)).xy());
        let within_chart = wall.tolerance.min(self.precision.parametric_tolerance);
        for &(gid, pc) in &wall.uses {
            self.tick()?;
            if !matches!(pc, Curve2::Line { .. }) {
                continue;
            }
            let Some(g) = self.edge_info(wall_side, gid) else {
                continue;
            };
            let Curve::Line {
                direction: trim, ..
            } = g.curve
            else {
                continue;
            };
            for gb in self.blocks_of(g) {
                self.tick()?;
                let ends = [gb.start, gb.end].map(|v| self.canonical(v));
                let reversed = ends == [end, start];
                if (ends != [start, end] && !reversed) || (direction.dot(trim) < 0.0) != reversed {
                    continue;
                }
                let mut tb = [gb.range.lo(), gb.range.hi()];
                if reversed {
                    tb.reverse();
                }
                if !same_line_block(
                    e.curve,
                    ta,
                    g.curve,
                    tb,
                    frame.origin().coords.norm(),
                    e.tolerance.max(g.tolerance),
                ) || !chart
                    .into_iter()
                    .zip(tb)
                    .all(|(p, t)| (p - pc.point(t)).norm() <= within_chart)
                {
                    continue;
                }
                let mut neighbours = self.faces[wall_side]
                    .iter()
                    .filter(|f| f.id != wall.id && f.edges().contains(&gid));
                let (Some(neighbour), None) = (neighbours.next(), neighbours.next()) else {
                    continue;
                };
                let (Some(source), Some(receiving)) = (
                    self.planar_wedge(e, block, [a, b])?,
                    self.planar_wedge(g, &gb, [wall, neighbour])?,
                ) else {
                    continue;
                };
                let threshold = self.precision.angular_tolerance;
                if source
                    .rays
                    .iter()
                    .any(|&ray| receiving.enters(ray, threshold))
                    && receiving
                        .rays
                        .iter()
                        .any(|&ray| source.enters(ray, threshold))
                {
                    return Ok(Some((gid, gb, reversed)));
                }
            }
        }
        Ok(None)
    }

    /// Two outward cylindrical faces can carry one axial edge between
    /// them. Require one written ruling per face and a transverse meeting
    /// of each ruling's cylinder with both planes through the corner.
    fn transverse_cylinder_join(
        &self,
        edge: &EdgeInfo<'m>,
        wall: &FaceInfo<'m>,
        wall_side: usize,
        planes: [&FaceInfo<'m>; 2],
    ) -> Result<bool, OpError> {
        let Curve::Line {
            direction: axial, ..
        } = edge.curve
        else {
            return Ok(false);
        };
        // A retained result can share this edge with the operand.
        let mut neighbours = self.faces[wall_side]
            .iter()
            .filter(|f| f.id != wall.id && f.edges().contains(&edge.id));
        let (Some(other), None) = (neighbours.next(), neighbours.next()) else {
            return Ok(false);
        };
        for face in [wall, other] {
            self.tick()?;
            let Surface::Cylinder { frame, .. } = face.surface else {
                return Ok(false);
            };
            let mut uses = face.uses.iter().filter(|(id, _)| *id == edge.id);
            let (Some((_, pc @ Curve2::Line { origin, direction })), None) =
                (uses.next(), uses.next())
            else {
                return Ok(false);
            };
            if face.orientation.is_reversed()
                || direction.x != 0.0
                || !is_negligible(axial.cross(&frame.z()).norm(), 1.0)
                || !pcurve_is_ruling(face, edge, frame, pc)
            {
                return Ok(false);
            }
            let Some(normal) = face.surface.normal(origin.x, origin.y) else {
                return Ok(false);
            };
            for plane in planes {
                let Surface::Plane { frame } = plane.surface else {
                    return Ok(false);
                };
                if normal.cross(&frame.z()).norm() <= self.precision.angular_tolerance
                    || self
                        .resolved_seams
                        .iter()
                        .any(|s| s.edge == edge.id && s.is_pair(face, plane))
                {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Two bounded pieces of the same ruling in canonical pave order.
    fn same_ruling_block(
        &self,
        a: &EdgeInfo<'m>,
        ab: &Block,
        b: &EdgeInfo<'m>,
        bb: &Block,
        scale: f64,
    ) -> Option<bool> {
        let [start @ End::Section(_), end @ End::Section(_)] =
            [ab.start, ab.end].map(|v| self.canonical(v))
        else {
            return None;
        };
        if start == end {
            return None;
        }
        let ends = [bb.start, bb.end].map(|v| self.canonical(v));
        let mut tb = [bb.range.lo(), bb.range.hi()];
        let reversed = ends == [end, start];
        if reversed {
            tb.reverse();
        } else if ends != [start, end] {
            return None;
        }
        let ta = [ab.range.lo(), ab.range.hi()];
        let (Curve::Line { direction: da, .. }, Curve::Line { direction: db, .. }) =
            (a.curve, b.curve)
        else {
            return None;
        };
        ((da.dot(db) < 0.0) == reversed
            && same_line_block(
                a.curve,
                ta,
                b.curve,
                tb,
                scale,
                a.tolerance.min(b.tolerance),
            ))
        .then_some(reversed)
    }

    /// Find an axial trim already carrying the planar corner's bounded
    /// ruling: a seam at a tangent corner, or a transverse two-face join.
    fn matching_cylinder_trim(
        &self,
        edge: &EdgeInfo<'m>,
        block: &Block,
        (wall, wall_side): (&FaceInfo<'m>, usize),
        owners: [&FaceInfo<'m>; 2],
        tangent: bool,
    ) -> Result<Option<(EdgeId, Block, bool)>, OpError> {
        let Surface::Cylinder { frame: axis, .. } = wall.surface else {
            return Ok(None);
        };
        let Curve::Line { direction, .. } = edge.curve else {
            return Ok(None);
        };
        if !matches!(
            [block.start, block.end].map(|v| self.canonical(v)),
            [End::Section(start), End::Section(end)] if start != end
        ) || !is_negligible(direction.cross(&axis.z()).norm(), 1.0)
            || self.planar_wedge(edge, block, owners)?.is_none()
        {
            return Ok(None);
        }
        let scale = [wall, owners[0], owners[1]]
            .into_iter()
            .map(|f| line_source_scale(f.surface))
            .sum();
        for &id in wall.edges() {
            let Some(trim) = self.edge_info(wall_side, id) else {
                continue;
            };
            if !matches!(trim.curve, Curve::Line { .. }) {
                continue;
            }
            if !trim.bounds.intersects(&edge.bounds)
                || self
                    .resolved_seams
                    .iter()
                    .any(|s| s.edge == id && owners.iter().any(|f| s.is_pair(wall, f)))
                || (tangent && !written_ruling(wall, trim, axis))
            {
                continue;
            }
            for other in self.blocks_of(trim) {
                self.tick()?;
                let Some(reversed) = self.same_ruling_block(edge, block, trim, &other, scale)
                else {
                    continue;
                };
                if tangent || self.transverse_cylinder_join(trim, wall, wall_side, owners)? {
                    return Ok(Some((id, other, reversed)));
                }
            }
        }
        Ok(None)
    }

    /// A bounded axial join can have a plane and a cylinder on each
    /// operand. Read both faces from that operand, with one written line
    /// on each face.
    fn mixed_join(&self, side: usize, edge: &EdgeInfo<'m>) -> Option<[&FaceInfo<'m>; 2]> {
        let Curve::Line { direction, .. } = edge.curve else {
            return None;
        };
        let mut owners = self.faces[side]
            .iter()
            .filter(|f| f.edges().contains(&edge.id));
        let (Some(a), Some(b), None) = (owners.next(), owners.next(), owners.next()) else {
            return None;
        };
        let (cylinder, plane) = match (a.surface, b.surface) {
            (Surface::Cylinder { .. }, Surface::Plane { .. }) => (a, b),
            (Surface::Plane { .. }, Surface::Cylinder { .. }) => (b, a),
            _ => return None,
        };
        let Surface::Cylinder { frame: axis, .. } = cylinder.surface else {
            return None;
        };
        let Surface::Plane { frame } = plane.surface else {
            return None;
        };
        let written_line = |face: &FaceInfo<'m>| {
            let mut uses = face.uses.iter().filter(|(id, _)| *id == edge.id);
            match (uses.next(), uses.next()) {
                (Some((_, pc @ Curve2::Line { .. })), None) => Some(*pc),
                _ => None,
            }
        };
        let cylinder_pc = written_line(cylinder)?;
        let Curve2::Line { direction: uv, .. } = cylinder_pc else {
            return None;
        };
        let plane_pc = written_line(plane)?;
        (uv.x == 0.0
            && is_negligible(direction.cross(&axis.z()).norm(), 1.0)
            && pcurve_is_ruling(cylinder, edge, axis, cylinder_pc)
            && is_negligible(frame.z().dot(direction), 1.0)
            && [edge.range.lo(), edge.range.hi()].into_iter().all(|t| {
                let spatial = edge.curve.point(t);
                let uv = plane_pc.point(t);
                let lifted = plane.surface.point(uv.x, uv.y);
                let scale = spatial.coords.norm() + (spatial - frame.origin()).norm() + t.abs();
                is_negligible((spatial - lifted).norm(), scale)
            }))
        .then_some([cylinder, plane])
    }

    /// All four pairs cross along this same ruling. A crossing elsewhere
    /// on one of the supports cannot certify these trims.
    fn crossing_mixed_join(
        &self,
        a: [&FaceInfo<'m>; 2],
        b: [&FaceInfo<'m>; 2],
        operands: [usize; 2],
        edge: &EdgeInfo<'m>,
        block: &Block,
    ) -> Option<usize> {
        let mut first = None;
        let ta = [block.range.lo(), block.range.hi()];
        for fa in a {
            for fb in b {
                let pi = self
                    .pairs
                    .iter()
                    .position(|p| p.operands == operands && p.a == fa.id && p.b == fb.id)?;
                let scale = line_source_scale(fa.surface) + line_source_scale(fb.surface);
                let crosses = meet_curves(&self.pairs[pi].intersection, MeetKind::Crossing).any(
                    |(_, crossing)| {
                        let Curve::Line { origin, direction } = crossing else {
                            return false;
                        };
                        let tb = ta.map(|t| (edge.curve.point(t) - origin).dot(direction));
                        same_line_block(edge.curve, ta, crossing, tb, scale, edge.tolerance)
                    },
                );
                if !crosses {
                    return None;
                }
                first.get_or_insert(pi);
            }
        }
        first
    }

    /// Register the common block of two transverse plane–cylinder joins
    /// before the coincident-edge pass can repeat either written trim.
    fn mixed_trim_blocks(
        &self,
        blocks: &mut Vec<CommonBlock>,
        representative: &mut BTreeMap<(EdgeId, usize), (EdgeId, usize)>,
        floors: &mut Vec<(End, f64)>,
    ) -> Result<(), OpError> {
        for &(id, face) in &self.coincident {
            let (Some(side), Some(wall_side)) =
                (self.operand_of_edge(id), self.operand_of_face(face))
            else {
                continue;
            };
            if side == wall_side {
                continue;
            }
            let Some(wall) = self.faces[wall_side].iter().find(|f| f.id == face) else {
                continue;
            };
            // Visit the pair from its outward cylinder. Registration
            // below still chooses the representative by operand order.
            if wall.orientation.is_reversed() || !matches!(wall.surface, Surface::Cylinder { .. }) {
                continue;
            }
            let Some(edge) = self.edge_info(side, id) else {
                continue;
            };
            let Some(source @ [cylinder, _]) = self.mixed_join(side, edge) else {
                continue;
            };
            if !cylinder.orientation.is_reversed() {
                continue;
            }
            self.tick()?;
            for &id in wall.edges() {
                let Some(trim) = self.edge_info(wall_side, id) else {
                    continue;
                };
                if !edge.bounds.intersects(&trim.bounds) {
                    continue;
                }
                self.tick()?;
                let Some(receiving @ [cylinder, _]) = self.mixed_join(wall_side, trim) else {
                    continue;
                };
                if cylinder.id != wall.id {
                    continue;
                }
                let ((a, af), (b, bf)) = if side < wall_side {
                    ((edge, source), (trim, receiving))
                } else {
                    ((trim, receiving), (edge, source))
                };
                let operands = [side.min(wall_side), side.max(wall_side)];
                let scale = af
                    .into_iter()
                    .chain(bf)
                    .map(|f| line_source_scale(f.surface))
                    .sum();
                let b_blocks = self.blocks_of(b);
                for ab in self.blocks_of(a) {
                    for bb in &b_blocks {
                        self.tick()?;
                        let Some(reversed) = self.same_ruling_block(a, &ab, b, bb, scale) else {
                            continue;
                        };
                        let Some(pi) = self.crossing_mixed_join(af, bf, operands, a, &ab) else {
                            continue;
                        };
                        self.register_direct_block(
                            pi,
                            (a.id, &ab),
                            (b, bb),
                            reversed,
                            blocks,
                            representative,
                            floors,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Register the paired trims before either can become an image,
    /// independently of operand order and which side supplied the hit.
    fn cylinder_trim_blocks(
        &self,
        blocks: &mut Vec<CommonBlock>,
        representative: &mut BTreeMap<(EdgeId, usize), (EdgeId, usize)>,
        floors: &mut Vec<(End, f64)>,
    ) -> Result<(), OpError> {
        for &(id, face) in &self.coincident {
            let (Some(side), Some(wall_side)) =
                (self.operand_of_edge(id), self.operand_of_face(face))
            else {
                continue;
            };
            let Some(wall) = self.faces[wall_side].iter().find(|f| f.id == face) else {
                continue;
            };
            let Surface::Cylinder {
                frame: axis,
                radius,
            } = wall.surface
            else {
                continue;
            };
            let Some(edge) = self.edge_info(side, id) else {
                continue;
            };
            if wall.orientation.is_reversed() || !matches!(edge.curve, Curve::Line { .. }) {
                continue;
            }
            self.tick()?;
            let mut owners = self.faces[side].iter().filter(|f| f.edges().contains(&id));
            let (Some(a), Some(b), None) = (owners.next(), owners.next(), owners.next()) else {
                continue;
            };
            let tangent = |f: &FaceInfo<'_>| {
                matches!(f.surface, Surface::Plane { frame }
                    if tangent_plane_distance(frame, axis, *radius)
                        .is_some_and(|d| d * f.orientation.sign() < 0.0))
            };
            let (crossing, tangent) = match [tangent(a), tangent(b)] {
                [true, false] => (b, true),
                [false, true] => (a, true),
                [false, false] => (a, false),
                [true, true] => continue,
            };
            let Some(pi) = self.pairs.iter().position(|p| {
                [p.a, p.b].contains(&face)
                    && [p.a, p.b].contains(&crossing.id)
                    && meet_curves(&p.intersection, MeetKind::Crossing)
                        .any(|(_, c)| matches!(c, Curve::Line { .. }))
            }) else {
                continue;
            };
            for block in self.blocks_of(edge) {
                self.tick()?;
                let Some((trim, trim_block, reversed)) =
                    self.matching_cylinder_trim(edge, &block, (wall, wall_side), [a, b], tangent)?
                else {
                    continue;
                };
                let Some(trim) = self.edge_info(wall_side, trim) else {
                    continue;
                };
                let ((a, ab), (b, bb)) = if side < wall_side {
                    ((edge, &block), (trim, &trim_block))
                } else {
                    ((trim, &trim_block), (edge, &block))
                };
                self.register_direct_block(
                    pi,
                    (a.id, ab),
                    (b, bb),
                    reversed,
                    blocks,
                    representative,
                    floors,
                )?;
            }
        }
        Ok(())
    }

    /// Add a direct alias without rewriting an existing alias group.
    #[allow(clippy::too_many_arguments)]
    fn register_direct_block(
        &self,
        pi: usize,
        (a, ab): (EdgeId, &Block),
        (b, bb): (&EdgeInfo<'m>, &Block),
        reversed: bool,
        blocks: &mut Vec<CommonBlock>,
        representative: &mut BTreeMap<(EdgeId, usize), (EdgeId, usize)>,
        floors: &mut Vec<(End, f64)>,
    ) -> Result<bool, OpError> {
        let pa = (a, ab.index);
        let pb = (b.id, bb.index);
        if representative.contains_key(&pa)
            || representative.contains_key(&pb)
            || representative.values().any(|&piece| piece == pb)
        {
            return Ok(false);
        }
        let (common, raised) = self.common_block(pi, b, bb, a, ab, reversed)?;
        floors.extend(
            [ab.start, ab.end, bb.start, bb.end]
                .into_iter()
                .map(|end| (end, raised)),
        );
        representative.insert(common.b, common.a);
        blocks.push(common);
        Ok(true)
    }

    /// The straight corner spans the receiving face. Its two ends are
    /// already on the boundary and on crossing sections of both incident
    /// faces. Coincidence of the three planes' line is checked to rounding
    /// at both ends, independently of the pave's entity tolerance.
    fn spans_wall(
        &self,
        edge: &EdgeInfo<'m>,
        block: &Block,
        wall: &FaceInfo<'m>,
        wall_side: usize,
        owners: &IncidentFaces<'_, 'm>,
    ) -> Result<bool, OpError> {
        let [End::Section(start), End::Section(end)] =
            [block.start, block.end].map(|end| self.canonical(end))
        else {
            return Ok(false);
        };
        if start == end {
            return Ok(false);
        }
        let Curve::Line { origin, direction } = edge.curve else {
            return Ok(false);
        };
        self.tick()?;
        let ends = [block.range.lo(), block.range.hi()];
        for face in std::iter::once(wall).chain(owners.iter().map(|&(face, _)| face)) {
            let Surface::Plane { frame } = face.surface else {
                return Ok(false);
            };
            if !is_negligible(frame.z().dot(direction), 1.0)
                || !ends.into_iter().all(|t| {
                    let (distance, rounding) =
                        plane_distance(*origin, t * direction.into_inner(), t.abs(), frame);
                    rounding.is_finite() && distance.abs() <= rounding
                })
            {
                return Ok(false);
            }
        }
        let mid = edge.curve.point(block.range.midpoint());
        let uv = wall
            .surface
            .project(mid)
            .map_err(|err| geometry(err, edge.shape(), wall.shape()))?
            .uv;
        if wall.domain.side(uv).0 != Side::Inside
            || !self.ends_on_boundary(wall_side, wall, [start, end])?
        {
            return Ok(false);
        }
        let mut joins = [[false; 2]; 2];
        for (k, section) in self.sections.iter().enumerate() {
            let curve = &self.curves[section.curve];
            let crossing = self.pairs[curve.pair].intersection.curves()[curve.index].kind
                == MeetKind::Crossing;
            // A cap section may have been stored under a third operand's
            // pair first. Shared uses are added only by crossing curves.
            let uses = std::iter::once((curve.pair, crossing))
                .chain(section.shared.iter().map(|use_| (use_.pair, true)))
                .chain(pairs_reusing_section(&self.curves, k, section).map(|pair| (pair, true)));
            for (pair, crossing) in uses {
                self.tick()?;
                let pair = &self.pairs[pair];
                if !crossing || !pair.operands.contains(&wall_side) {
                    continue;
                }
                for ((owner, _), joined) in owners.iter().zip(&mut joins) {
                    if pair.a == owner.id || pair.b == owner.id {
                        for (vertex, found) in [start, end].into_iter().zip(joined) {
                            *found |= section.start == vertex || section.end == vertex;
                        }
                    }
                }
                if joins == [[true; 2]; 2] {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Every piece of every edge of both faces of each `Coincident` pair
    /// decided against the other face: inside it, an image with its
    /// pcurve there; along its boundary, a common block with the piece
    /// of the other face's edge it coincides with, recorded once — from
    /// `b`'s side, under the first pair it is met in — with a pcurve for
    /// each use of `b`'s piece; outside it, nothing.
    pub(super) fn coincident(&mut self) -> Result<(), OpError> {
        let mut images = Vec::new();
        let mut blocks = Vec::new();
        let mut representative = BTreeMap::new();
        let mut floors: Vec<(End, f64)> = Vec::new();
        for pi in 0..self.pairs.len() {
            if self.pairs[pi].intersection != SurfaceIntersection::Coincident {
                continue;
            }
            let (fa, fb) = self.pair_infos(pi);
            let [oa, ob] = self.pairs[pi].operands;
            for (side, f, other) in [(oa, fa, fb), (ob, fb, fa)] {
                for &eid in f.edges() {
                    let Some(e) = self.edge_info(side, eid) else {
                        continue;
                    };
                    for block in self.blocks_of(e) {
                        // Along the other face's boundary, by the curves: a
                        // common block, recorded once, from `b`'s side and
                        // under the first pair it is met in.
                        if let Some((gid, gb, reversed)) =
                            self.matching_block(side, e, &block, other)?
                        {
                            if side == ob && !representative.contains_key(&(e.id, block.index)) {
                                let (b, raised) =
                                    self.common_block(pi, e, &block, gid, &gb, reversed)?;
                                floors.extend(
                                    [block.start, block.end, gb.start, gb.end]
                                        .into_iter()
                                        .map(|end| (end, raised)),
                                );
                                representative.insert(b.b, b.a);
                                blocks.push(b);
                            }
                            continue;
                        }
                        // An edge two coplanar faces of its operand share
                        // lies in one face of the other operand coincident
                        // with both: imaged there once, under the first
                        // pair, or the arrangement meets one curve twice.
                        if self.held(&images, e.id, block.index, other.id) {
                            continue;
                        }
                        if let Some(image) = self.image(pi, side, e, f, other, &block)? {
                            floors.push((block.start, image.tolerance));
                            floors.push((block.end, image.tolerance));
                            images.push(image);
                        }
                    }
                }
            }
        }
        // An edge lying in a face of the other operand that no face of its
        // own is coincident with — a seam on a ruling two parallel walls
        // cross along, whose block of the section curve is the edge and
        // not a section edge — has no coincident neighbour to place it on
        // that face, so pieces that split its interior are placed here,
        // under the pair of the first face that uses the edge.
        let direct_start = blocks.len();
        self.cylinder_trim_blocks(&mut blocks, &mut representative, &mut floors)?;
        self.mixed_trim_blocks(&mut blocks, &mut representative, &mut floors)?;
        for &(eid, gid) in &self.coincident {
            let Some(side) = self.operand_of_edge(eid) else {
                continue;
            };
            let Some((other_side, other)) = (0..self.operands.len())
                .filter(|&o| o != side)
                .find_map(|o| Some((o, self.faces[o].iter().find(|g| g.id == gid)?)))
            else {
                continue;
            };
            let Some(e) = self.edge_info(side, eid) else {
                continue;
            };
            let pair_with = |f: FaceId| {
                self.pairs.iter().position(|p| {
                    if side < other_side {
                        p.a == f && p.b == gid
                    } else {
                        p.a == gid && p.b == f
                    }
                })
            };
            let owners: Vec<(&FaceInfo<'m>, Option<usize>)> = self.faces[side]
                .iter()
                .filter(|f| f.edges().contains(&eid))
                .map(|f| (f, pair_with(f.id)))
                .collect();
            let placed = owners.iter().any(|&(_, pi)| {
                pi.is_some_and(|pi| self.pairs[pi].intersection == SurfaceIntersection::Coincident)
            });
            let Some((f, pi)) = owners.iter().find_map(|&(f, pi)| Some((f, pi?))) else {
                continue;
            };
            if placed {
                continue;
            }
            // An edge every face of its own only touches the other face
            // along — a seam, a cylinder lying on a plane by it — is a
            // contact there ([`Self::contacts`]), bounding nothing on that
            // face. One with a face crossing it there, a half disc's edge
            // on the rim of a bite tangent to it, is that crossing's image.
            let mid = e.curve.point(e.range.midpoint());
            let touches_along = |pi: usize| {
                meet_curves(&self.pairs[pi].intersection, MeetKind::Touch)
                    .any(|(_, c)| c.project(mid).is_ok_and(|p| p.distance <= e.tolerance))
            };
            if owners.iter().all(|&(_, pi)| pi.is_some_and(touches_along)) {
                continue;
            }
            let trims = self.trim_sides(e, other, &owners)?;
            for block in self.blocks_of(e) {
                // A piece along the other face's boundary is that face's
                // edge, not a curve inside it — a pipe's cap circle on the
                // bend it runs into, the two walls tangent along it — and
                // coincident faces elsewhere give them a direct common
                // block or the same representative on a third operand.
                // A direct block still holds when the piece representing
                // it is itself an alias.
                if let Some((gid, gb, _)) = self.matching_block(side, e, &block, other)? {
                    let (ours, theirs) = ((e.id, block.index), (gid, gb.index));
                    let representative_of =
                        |piece| representative.get(&piece).copied().unwrap_or(piece);
                    let (our_rep, their_rep) = (representative_of(ours), representative_of(theirs));
                    if our_rep != their_rep && our_rep != theirs && their_rep != ours {
                        return Err(OpError::Internal(Fault::Invariant {
                            what: "an edge along a face's boundary with no common block",
                        }));
                    }
                    continue;
                }
                if shares_trim(&blocks[direct_start..], (e.id, block.index), other) {
                    continue;
                }
                if let Some((gid, gb, reversed)) =
                    self.matching_planar_trim(e, &block, &owners, other_side, other)?
                {
                    let Some(g) = self.edge_info(other_side, gid) else {
                        return Err(OpError::Internal(Fault::Invariant {
                            what: "the edge of a matching planar trim",
                        }));
                    };
                    let (a, ab, b, bb) = if side < other_side {
                        (e, &block, g, &gb)
                    } else {
                        (g, &gb, e, &block)
                    };
                    if self.register_direct_block(
                        pi,
                        (a.id, ab),
                        (b, bb),
                        reversed,
                        &mut blocks,
                        &mut representative,
                        &mut floors,
                    )? {
                        continue;
                    }
                }
                if self.held(&images, e.id, block.index, other.id) {
                    continue;
                }
                let place = match trims {
                    TrimSides::Unclassified => true,
                    TrimSides::SameSide => false,
                    TrimSides::InteriorCorner => {
                        self.spans_wall(e, &block, other, other_side, &owners)?
                    }
                };
                if !place {
                    continue;
                }
                if let Some(image) = self.image(pi, side, e, f, other, &block)? {
                    floors.push((block.start, image.tolerance));
                    floors.push((block.end, image.tolerance));
                    images.push(image);
                }
            }
        }
        // A piece of an edge that a block of a section curve lies along
        // ([`Self::along_block`]) is that block on the pair's other face:
        // its image there, where the section edge would have been.
        for along in &self.along {
            let (fa, fb) = self.pair_infos(along.pair);
            let [oa, _] = self.pairs[along.pair].operands;
            let (f, other) = if along.operand == oa {
                (fa, fb)
            } else {
                (fb, fa)
            };
            let Some(e) = self.edge_info(along.operand, along.edge) else {
                continue;
            };
            // The piece is placed once on a face, whichever pair placed it
            // first: an edge lying in the face is imaged there already.
            if shares_trim(
                &blocks[direct_start..],
                (along.edge, along.block.index),
                other,
            ) || self.held(&images, along.edge, along.block.index, other.id)
            {
                continue;
            }
            // Outside the other face, the block bounds nothing there.
            let Some(image) = self.image(along.pair, along.operand, e, f, other, &along.block)?
            else {
                continue;
            };
            floors.push((along.block.start, image.tolerance));
            floors.push((along.block.end, image.tolerance));
            images.push(image);
        }
        for (end, tolerance) in floors {
            if let End::Section(k) = self.canonical(end) {
                let v = &mut self.vertices[k];
                v.floor = v.floor.max(tolerance);
            }
        }
        self.images = images;
        self.blocks = blocks;
        Ok(())
    }

    /// A common block: `b`'s piece `block` of `e` is `a`'s piece `gb` of
    /// `gid`, with the pcurve of `a`'s piece for every use of `b`'s by a
    /// face of `b`, and the tolerance the two edges' raised to the
    /// residuals.
    pub(super) fn common_block(
        &self,
        pi: usize,
        e: &EdgeInfo<'m>,
        block: &Block,
        gid: EdgeId,
        gb: &Block,
        reversed: bool,
    ) -> Result<(CommonBlock, f64), OpError> {
        let m = self.m;
        let [oa, ob] = self.pairs[pi].operands;
        let g = self
            .edge_info(oa, gid)
            .ok_or(OpError::Internal(Fault::Invariant {
                what: "a's edge info for a common block",
            }))?;
        let g_mid = g.curve.point(gb.range.midpoint());
        // `b`'s parameter of `a`'s midpoint: where each use's own pcurve
        // gives the (u, v) the fitted one has to be placed at.
        let on_e = e
            .curve
            .project(g_mid)
            .map_err(|err| geometry(err, g.shape(), e.shape()))?;
        let t_e = e.in_range(on_e.t).unwrap_or(block.range.midpoint());
        let mut tolerance = g.tolerance.max(e.tolerance);
        let mut pcurves = Vec::new();
        for fb in &self.faces[ob] {
            if !fb.edges().contains(&e.id) {
                continue;
            }
            let face = m.face(fb.id)?;
            for c in face.loops().iter().flat_map(|l| l.coedges()) {
                if c.edge() != e.id {
                    continue;
                }
                let own = m.curve2(c.pcurve())?;
                let uv_mid = own.point(t_e);
                let fit = g.tolerance.max(e.tolerance) + fb.tolerance;
                let (pc, residual) = self.pcurve_of(
                    fb,
                    g_face_of(self, oa, gid),
                    g.curve,
                    gb.range,
                    uv_mid,
                    fit,
                    &[],
                )?;
                tolerance = tolerance.max(residual);
                pcurves.push((c.pcurve(), pc));
            }
        }
        if tolerance > self.precision.max_tolerance {
            return Err(OpError::Tolerance {
                entity: e.shape(),
                wanted: tolerance,
            });
        }
        Ok((
            CommonBlock {
                pair: pi,
                a: (gid, gb.index),
                b: (e.id, block.index),
                reversed,
                pcurves,
                tolerance,
            },
            tolerance,
        ))
    }
}

/// A ruling may lie in the plane's tolerance band with the trim leaving
/// toward the plane. Its crossing can be distinct from the ruling.
fn leaves_toward_plane((distance, rounding): (f64, f64), signed_direction: f64) -> bool {
    !distance.is_finite()
        || !rounding.is_finite()
        || (distance * signed_direction < 0.0 && distance.abs() > rounding)
}

fn plane_distance(
    origin: Point3,
    displacement: Vec3,
    displacement_scale: f64,
    plane: &Frame,
) -> (f64, f64) {
    let normal = plane.z();
    let offset = origin - plane.origin();
    // Evaluate the ruling before adding a world-coordinate origin.
    // Include the local lengths before cancellation to account for
    // rounding of the ruling direction and the plane normal.
    let rounding = RELATIVE_ROUNDING * (offset.norm() + displacement_scale)
        + projected_origin_rounding(normal.into_inner(), origin, plane.origin());
    (normal.dot(&(offset + displacement)), rounding)
}

fn signed_angle(normal: Vec3, into: Vec3) -> f64 {
    real::atan2(normal.dot(&into), normal.cross(&into).norm())
}

#[cfg(test)]
mod tests {
    use arris_geom::{NurbsCurve, pcurve_on};
    use arris_math::{Meter, Precision, Tolerance};
    use serde_json::{Value, from_str, from_value};

    use super::*;

    #[test]
    fn cylindrical_image_witness_exceeds_the_fit_margin() {
        let captured: Value = from_str(include_str!(
            "../../../../../tests/fixtures/regression/torsion-spring-interference/cylindrical-image.json"
        ))
        .unwrap();
        let oracle: Value = from_str(include_str!(
            "../../../../../tests/fixtures/regression/torsion-spring-interference/cylindrical-image-oracle.json"
        ))
        .unwrap();
        let degree = from_value(captured["curve_degree"].clone()).unwrap();
        let knots = from_value(captured["curve_knots"].clone()).unwrap();
        let controls: Vec<[f64; 3]> = from_value(captured["curve_control_points"].clone()).unwrap();
        let weights = from_value(captured["curve_weights"].clone()).unwrap();
        let curve = Curve::Nurbs(
            NurbsCurve::new(
                degree,
                knots,
                controls.into_iter().map(Point3::from).collect(),
                weights,
            )
            .unwrap(),
        );
        let axis = |key| Vec3::from(from_value::<[f64; 3]>(captured[key].clone()).unwrap());
        let origin =
            Point3::from(from_value::<[f64; 3]>(captured["cylinder_origin"].clone()).unwrap());
        let frame = Frame::from_orthonormal(
            origin,
            axis("cylinder_x"),
            axis("cylinder_y"),
            axis("cylinder_z"),
        )
        .unwrap();
        let cylinder = Surface::Cylinder {
            frame,
            radius: captured["cylinder_radius"].as_f64().unwrap(),
        };
        let [lo, hi]: [f64; 2] = from_value(captured["range"].clone()).unwrap();
        let range = Interval::new(lo, hi).unwrap();
        let fit = captured["fit_tolerance_mm"].as_f64().unwrap();
        let point = curve.point(oracle["parameter"].as_f64().unwrap());
        let distance = cylinder.project(point).unwrap().distance;
        let expected = oracle["nearest_distance_mm"].as_f64().unwrap();
        assert!(
            (distance - expected).abs() <= RELATIVE_ROUNDING * point.coords.norm(),
            "distance {distance} differs from OCCT {expected}"
        );
        assert!(distance < fit);
        assert!(cylindrical_image_exceeds_fit_margin(
            &curve, range, &cylinder, fit
        ));
        assert!(!cylindrical_image_exceeds_fit_margin(
            &curve,
            range,
            &cylinder,
            2.0 * fit
        ));
        let tolerance = Tolerance::new(fit, Precision::DEFAULT.angular_tolerance);
        let mut meter = Meter::default();
        assert!(matches!(
            pcurve_on(&curve, range, &cylinder, tolerance, &mut meter),
            Err(GeomError::Fit(FitError::Diverged { .. }))
        ));
    }
}
