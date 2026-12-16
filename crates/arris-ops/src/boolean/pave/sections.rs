//! The section curves of the face pairs, cut into blocks and kept as section edges with their pcurves, or laid along an operand edge as an image.

use arris_geom::region2::Side;
use arris_geom::{
    Curve, Curve2, CurveSurfaceIntersection, MeetKind, Surface, SurfaceIntersection,
    curves_coincide, intersect_curve_surface, pcurve_ending_on, pcurve_on,
};
use arris_math::{
    Interval, Point2, Point3, RELATIVE_ROUNDING, Tolerance, Vec2, period_end, wrap_into,
};
use arris_topo::{EdgeId, FaceId};

use arris_check::domain::{bands, shifts};

use super::{Along, Block, Build, End, VertexBuild, geometry, samples, tolerance_of};
use crate::boolean::faces::{EdgeInfo, FaceInfo};
use crate::boolean::{
    Contact, Pave, SectionCurve, SectionEdge, SharedSection, VertexSource, meet_curves,
};
use crate::error::{Fault, OpError};

/// The sine of the angle between two faces' surfaces below which a vertex
/// within the vertex tolerance of both is not taken to be on their section
/// by that alone ([`Build::on_by_surfaces`]): the distance to the curve it
/// allows, `tol / sin θ`, is at most a hundred tolerances. A structural
/// bound on the amplification, not a tolerance.
const SHALLOW_SECTION_SINE: f64 = 0.01;

enum SectionReuse {
    /// Add the missing chart incidence to an earlier section edge.
    Add(usize, SharedSection, f64),
    /// Both chart incidences are already present.
    Existing(usize),
}

/// Lengths entering the analytic line intersections. A ruling origin
/// can be near zero after subtracting offsets of this scale.
pub(super) fn line_source_scale(surface: &Surface) -> f64 {
    let origin = surface.frame().map_or(0.0, |f| f.origin().coords.norm());
    let radius = match surface {
        Surface::Cylinder { radius, .. } => *radius,
        Surface::EllipticCylinder {
            major_radius,
            minor_radius,
            ..
        } => major_radius.max(*minor_radius),
        _ => 0.0,
    };
    origin + radius
}

/// Compare two straight blocks in corresponding pave order. Matching
/// endpoints within tolerance bounds the entire affine difference.
/// First require the same analytic support to rounding: distinct lines
/// can pass within the endpoint tolerances at both paves.
pub(super) fn same_line_block(
    a: &Curve,
    ta: [f64; 2],
    b: &Curve,
    tb: [f64; 2],
    source_scale: f64,
    within: f64,
) -> bool {
    let (
        Curve::Line {
            origin: oa,
            direction: da,
        },
        Curve::Line {
            origin: ob,
            direction: db,
        },
    ) = (a, b)
    else {
        return false;
    };
    let rounding = RELATIVE_ROUNDING * (source_scale + oa.coords.norm() + ob.coords.norm());
    rounding.is_finite()
        && da.cross(db).norm() <= RELATIVE_ROUNDING
        && (ob - oa).cross(da).norm() <= rounding
        && ta
            .into_iter()
            .zip(tb)
            .all(|(ta, tb)| (a.point(ta) - b.point(tb)).norm() <= within)
}

/// For affine pcurves on planes and circular cylinders the chart bands
/// are constant. If both corresponding endpoints agree in the written
/// chart, the entire traces agree there. Placement selects the period
/// translate first, so opposite uses of a seam stay distinct.
pub(super) fn same_written_line(
    surface: &Surface,
    a: &Curve2,
    ta: [f64; 2],
    b: &Curve2,
    tb: [f64; 2],
    within: f64,
) -> bool {
    let periods = surface.period();
    matches!(surface, Surface::Plane { .. } | Surface::Cylinder { .. })
        && matches!((a, b), (Curve2::Line { .. }, Curve2::Line { .. }))
        && ta.into_iter().zip(tb).all(|(ta, tb)| {
            let pa = a.point(ta);
            let pb = b.point(tb);
            let d = pa - pb;
            bands(surface, pa, within)
                .into_iter()
                .zip(periods)
                .enumerate()
                .all(|(axis, (band, period))| {
                    let distance = d[axis].abs();
                    distance <= band && period.is_none_or(|p| distance < p / 2.0)
                })
        })
}

/// The largest deviation of the pcurve's image from the spatial curve
/// at the model's check parameters, including coordinate rounding (E4).
pub(super) fn pcurve_residual(
    surface: &Surface,
    curve: &Curve,
    range: Interval,
    pc: &Curve2,
    check_samples: usize,
) -> f64 {
    samples(range, check_samples)
        .into_iter()
        .map(|t| {
            let q = pc.point(t);
            let (on_surface, on_curve) = (surface.point(q.x, q.y), curve.point(t));
            (on_surface - on_curve).norm()
                + RELATIVE_ROUNDING * on_surface.coords.norm().max(on_curve.coords.norm())
        })
        .fold(0.0, f64::max)
}

impl<'m, 'c> Build<'m, 'c> {
    /// The section curves of every pair, paved and cut into blocks, the
    /// blocks interior to both faces kept as section edges. A pair's
    /// crossing curves are its sections whatever else its `Meets` holds:
    /// a touching curve beside them — a pipe's bend tangent to the
    /// straight run along the tube circle and crossing it in a quartic —
    /// is [`Self::contacts`]'.
    pub(super) fn sections(&mut self) -> Result<(), OpError> {
        for pi in 0..self.pairs.len() {
            let curves: Vec<(usize, Curve)> =
                meet_curves(&self.pairs[pi].intersection, MeetKind::Crossing)
                    .map(|(ci, c)| (ci, c.clone()))
                    .collect();
            for (ci, curve) in &curves {
                self.section_curve(pi, *ci, curve)?;
            }
        }
        Ok(())
    }

    /// The touching curves of every pair, paved by the touches and cut
    /// into blocks, the blocks interior to both faces kept as contacts.
    pub(super) fn contacts(&mut self, mut ruling: Option<&mut bool>) -> Result<(), OpError> {
        for pi in 0..self.pairs.len() {
            let curves: Vec<(usize, Curve)> =
                meet_curves(&self.pairs[pi].intersection, MeetKind::Touch)
                    .map(|(ci, c)| (ci, c.clone()))
                    .collect();
            for (ci, curve) in &curves {
                self.contact_curve(pi, *ci, curve, ruling.as_deref_mut())?;
            }
        }
        Ok(())
    }

    /// One tangent curve: its paves are the hits of either face's edges
    /// on the other face that lie on it — where the curve leaves one
    /// face inside the other, a touch, since every curve in a face
    /// tangent to the other surface is tangent to it there — and each
    /// block between consecutive paves whose midpoint is inside both
    /// faces is a contact. A block that is interior to both faces has a
    /// pave at each end: the ends of the overlap of the two faces' spans
    /// along it are each an end of one span inside the other. On a
    /// closed curve — a ball in a bore of its radius, along the circle
    /// they share — the last block wraps round to the first pave, as a
    /// section loop's does, and a curve no edge reaches is one block, a
    /// contact when it is interior to both faces. Where a third operand's
    /// boundary crosses the curve, a pave separates blocks whose pieces
    /// can have different selections.
    fn contact_curve(
        &mut self,
        pi: usize,
        ci: usize,
        curve: &Curve,
        mut ruling: Option<&mut bool>,
    ) -> Result<(), OpError> {
        let [oa, ob] = self.pairs[pi].operands;
        let (ia, ib) = self.pair_faces[pi];
        let (fa, fb) = (&self.faces[oa][ia], &self.faces[ob][ib]);
        let mut paves: Vec<f64> = Vec::new();
        for (k, h) in self.hits.iter().enumerate() {
            let on_pair = (h.face == fb.id && fa.edges().contains(&h.edge))
                || (h.face == fa.id && fb.edges().contains(&h.edge));
            if !on_pair {
                continue;
            }
            let Ok(projection) = curve.project(h.point) else {
                continue;
            };
            if projection.distance <= self.hit_tolerance[k] {
                paves.push(curve.period().map_or(projection.t, |p| {
                    wrap_into(projection.t, curve.domain().lo(), p)
                }));
            }
        }
        if self.operands.len() > 2 {
            let range = curve.period().map(|_| curve.domain()).or_else(|| {
                let lo = paves.iter().copied().reduce(f64::min)?;
                let hi = paves.iter().copied().reduce(f64::max)?;
                Interval::new(lo, hi).ok().filter(|r| r.length() > 0.0)
            });
            if let Some(range) = range {
                paves.extend(self.contact_cuts(pi, curve, range)?);
            }
        }
        paves.sort_by(f64::total_cmp);
        paves.dedup();
        let mut blocks: Vec<(f64, f64)> = paves.windows(2).map(|w| (w[0], w[1])).collect();
        if let Some(period) = curve.period() {
            match (paves.first(), paves.last()) {
                (Some(&first), Some(&last)) => {
                    blocks.push((last, (first + period).min(period_end(last, period))));
                }
                _ => {
                    let lo = curve.domain().lo();
                    blocks.push((lo, period_end(lo, period)));
                }
            }
        }
        for (lo, hi) in blocks {
            let Ok(range) = Interval::new(lo, hi) else {
                continue;
            };
            if range.length() <= 0.0 {
                continue;
            }
            // A touch along a seam of either face — a cylinder lying on a
            // plane by its seam — is interior to that face in 3D, and a
            // contact as one off the seam is.
            let point = curve.point(range.midpoint());
            let (Some(ua), Some(ub)) = (
                self.interior_or_seam(oa, fa, point),
                self.interior_or_seam(ob, fb, point),
            ) else {
                if let Some(found) = ruling.as_deref_mut()
                    && !*found
                {
                    *found = self.boundary_ruling(pi, curve, range);
                }
                continue;
            };
            let uv = [ua, ub];
            self.contacts.push(Contact {
                pair: pi,
                curve: ci,
                range,
                point,
                uv,
            });
        }
        Ok(())
    }

    /// ADR-0147. A single use cannot support an interior boolean contact.
    /// For dimension alone a straight trim carrying this tangent block
    /// suffices. Strict interior on the plane gives a neighbourhood of
    /// the midpoint even when the plate has holes.
    fn boundary_ruling(&self, pi: usize, curve: &Curve, range: Interval) -> bool {
        let (a, b) = self.pair_infos(pi);
        let [oa, ob] = self.pairs[pi].operands;
        let (wall, plate, side) = match a.surface {
            Surface::Cylinder { .. } => (a, b, oa),
            Surface::Plane { .. } => (b, a, ob),
            Surface::EllipticCylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Nurbs(_) => return false,
        };
        let (
            Surface::Cylinder { frame, radius },
            Surface::Plane { frame: plane },
            Curve::Line { .. },
        ) = (wall.surface, plate.surface, curve)
        else {
            return false;
        };
        if super::tangent_plane_distance(plane, frame, *radius).is_none() {
            return false;
        }
        let point = curve.point(range.midpoint());
        let Ok(p) = plate.surface.project(point) else {
            return false;
        };
        if p.distance > plate.tolerance || plate.domain.side(p.uv).0 != Side::Inside {
            return false;
        }
        let scale = line_source_scale(wall.surface) + line_source_scale(plate.surface);
        let ends = [range.lo(), range.hi()];
        wall.uses.iter().any(|&(id, pc)| {
            let Curve2::Line { direction, .. } = pc else {
                return false;
            };
            if direction.x != 0.0 || wall.uses.iter().filter(|(e, _)| *e == id).count() != 1 {
                return false;
            }
            let Some(edge) = self.edge_info(side, id) else {
                return false;
            };
            if !matches!(edge.curve, Curve::Line { .. }) || edge.vertex_at(point).is_some() {
                return false;
            }
            let [Some(lo), Some(hi)] =
                ends.map(|t| edge.in_range(edge.curve.project(curve.point(t)).ok()?.t))
            else {
                return false;
            };
            lo != hi && same_line_block(curve, ends, edge.curve, [lo, hi], scale, edge.tolerance)
        })
    }

    /// Parameters where a third operand's faces meet the contact curve.
    /// They divide the contact for selection and make no section vertex.
    fn contact_cuts(
        &self,
        pair: usize,
        curve: &Curve,
        range: Interval,
    ) -> Result<Vec<f64>, OpError> {
        let [oa, ob] = self.pairs[pair].operands;
        let (fa, fb) = self.pair_infos(pair);
        let bounds = curve.bounds(range);
        let mut cuts = Vec::new();
        for (side, faces) in self.faces.iter().enumerate() {
            if side == oa || side == ob {
                continue;
            }
            for fc in faces {
                if !fc.bounds.intersects(&fa.bounds) || !fc.bounds.intersects(&fb.bounds) {
                    continue;
                }
                let tol = tolerance_of(
                    &self.precision,
                    fa.tolerance.max(fb.tolerance),
                    fc.tolerance,
                );
                if let Some(bounds) = bounds
                    && !bounds.inflated(tol.linear).intersects(&fc.bounds)
                {
                    continue;
                }
                self.tick()?;
                let hits = self
                    .metered(|mt| intersect_curve_surface(curve, fc.surface, tol, mt))
                    .map_err(|e| geometry(e, fa.shape(), fc.shape()))?;
                if let CurveSurfaceIntersection::Points(hits) = hits {
                    for hit in hits {
                        let t = curve
                            .period()
                            .map_or(hit.t, |p| wrap_into(hit.t, range.lo(), p));
                        if range.contains(t) && self.on_face(fc, hit.point)?.is_some() {
                            cuts.push(t);
                        }
                    }
                }
            }
        }
        Ok(cuts)
    }

    /// One section curve: its paves from the vertices on it, a seed
    /// vertex for a closed curve with none, then its blocks.
    /// `true` when `point`, `distance` from the section curve of `fa` and
    /// `fb` at `on`, lies within `tol` of both surfaces and the distance
    /// is what that leaves at the angle the surfaces meet at: a point `d`
    /// from each surface is up to `d / sin θ` from their section, so two
    /// surfaces crossing at a shallow angle (a plane a hair inside a
    /// cylinder's wall) put a vertex well within `tol` of both a few
    /// `tol` from the curve. Only down to [`SHALLOW_SECTION_SINE`]: nearer
    /// tangent, the band is the tangent contact's, not a vertex's.
    fn on_by_surfaces(
        &self,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        point: Point3,
        on: Point3,
        distance: f64,
        tol: f64,
    ) -> bool {
        let (Ok(pa), Ok(pb)) = (fa.surface.project(point), fb.surface.project(point)) else {
            return false;
        };
        if pa.distance > tol || pb.distance > tol {
            return false;
        }
        let (Ok(qa), Ok(qb)) = (fa.surface.project(on), fb.surface.project(on)) else {
            return false;
        };
        let (Some(na), Some(nb)) = (
            fa.surface.normal(qa.uv.x, qa.uv.y),
            fb.surface.normal(qb.uv.x, qb.uv.y),
        ) else {
            return false;
        };
        let sine = na.cross(&nb).norm();
        sine >= SHALLOW_SECTION_SINE && distance * sine <= tol
    }

    pub(super) fn section_curve(
        &mut self,
        pi: usize,
        ci: usize,
        curve: &Curve,
    ) -> Result<(), OpError> {
        let m = self.m;
        let [oa, ob] = self.pairs[pi].operands;
        let (ia, ib) = self.pair_faces[pi];
        let (fa, fb) = (&self.faces[oa][ia], &self.faces[ob][ib]);
        let periodic = curve.period().is_some();
        let resolved: Vec<_> = self
            .resolved_seams
            .iter()
            .filter(|s| s.is_pair(fa, fb))
            .collect();
        // An open curve that ends on a section vertex is paved at that end
        // — at both, for a traced branch that leaves a singular point and
        // comes back to it, which a projection finds once (ADR-0018).
        let mut ends: Vec<Pave> = Vec::new();
        if !periodic {
            let domain = curve.domain();
            for t in [domain.lo(), domain.hi()] {
                if !t.is_finite() {
                    continue;
                }
                let at = curve.point(t);
                for (k, v) in self.vertices.iter().enumerate() {
                    if (v.point(m) - at).norm() <= v.tolerance(m) {
                        ends.push(Pave { t, vertex: k });
                    }
                }
            }
        }
        let mut paves: Vec<Pave> = Vec::new();
        for (k, v) in self.vertices.iter().enumerate() {
            let point = v.point(m);
            if resolved.iter().any(|s| s.near(point) && !s.on_plane(point)) {
                continue;
            }
            let Ok(projection) = curve.project(point) else {
                continue;
            };
            let at_an_end = ends.iter().any(|e| {
                e.vertex == k && (curve.point(e.t) - projection.point).norm() <= v.tolerance(m)
            });
            if at_an_end {
                continue;
            }
            if projection.distance <= v.tolerance(m)
                || self.on_by_surfaces(
                    fa,
                    fb,
                    point,
                    projection.point,
                    projection.distance,
                    v.tolerance(m),
                )
            {
                // Where a section crossing of this curve and another, or
                // a triple point found on this curve, is one of the
                // vertex's members, the curve is paved at that member's
                // own parameter, as an edge is at its hit's: the curves
                // then end on the same point whatever the vertex's
                // representative one is.
                let t = v
                    .section_crossings
                    .iter()
                    .map(|&x| &self.section_crossings[x])
                    .filter(|x| x.pair == pi && x.curves[0] != x.curves[1])
                    .find_map(|x| x.curves.iter().position(|&c| c == ci).map(|i| x.t[i]))
                    .or_else(|| {
                        v.triple_points
                            .iter()
                            .map(|&x| &self.triple_points[x])
                            .find(|x| x.pair == pi && x.curve == ci)
                            .map(|x| x.t)
                    })
                    .unwrap_or(projection.t);
                paves.push(Pave {
                    t: curve
                        .period()
                        .map_or(t, |p| wrap_into(t, curve.domain().lo(), p)),
                    vertex: k,
                });
            }
        }
        paves.extend(ends);
        paves.sort_by(|x, y| x.t.total_cmp(&y.t).then(x.vertex.cmp(&y.vertex)));
        let curve_index = self.curves.len();
        if paves.is_empty() && periodic {
            // Nothing cuts it: it is interior to both faces or clear of
            // one, and only in the first case does it become an edge, from
            // its own point at the start of its domain.
            let domain = curve.domain();
            if Self::inside_both(fa, fb, curve.point(domain.midpoint())).is_some() {
                self.vertices.push(VertexBuild {
                    points: vec![curve.point(domain.lo())],
                    on_edge: None,
                    base: fa.tolerance.max(fb.tolerance),
                    floor: 0.0,
                    hits: Vec::new(),
                    crossings: Vec::new(),
                    section_crossings: Vec::new(),
                    triple_points: Vec::new(),
                    existing: Vec::new(),
                    source: VertexSource::CurveStart {
                        pair: pi,
                        curve: ci,
                    },
                });
                paves.push(Pave {
                    t: domain.lo(),
                    vertex: self.vertices.len() - 1,
                });
            }
        }
        // The blocks between consecutive paves; on a periodic curve the
        // last wraps round to the first.
        let mut blocks: Vec<(f64, f64, usize, usize)> = Vec::new();
        for w in paves.windows(2) {
            blocks.push((w[0].t, w[1].t, w[0].vertex, w[1].vertex));
        }
        if periodic {
            if let (Some(first), Some(last)) = (paves.first(), paves.last()) {
                let period = curve.period().ok_or(OpError::Internal(Fault::Invariant {
                    what: "a periodic curve's period",
                }))?;
                // A block that wraps ends one period after the first
                // pave, and never more than one period after the last —
                // with a single pave the two are the same turn, and the
                // sum can round one unit in the last place past it
                // (the checker's E1).
                let hi = (first.t + period).min(period_end(last.t, period));
                blocks.push((last.t, hi, last.vertex, first.vertex));
            }
        }
        // The operand edges of the two faces that lie on this curve: a
        // block that is a piece of one of them is that edge, not a section
        // edge, whatever the polygons' band says of its midpoint — its
        // split of the other face, where one is needed, is the edge's
        // image through the coincident neighbour (ADR-0004).
        let mut along: Vec<&EdgeInfo<'m>> = Vec::new();
        for (side, f, other) in [(oa, fa, fb), (ob, fb, fa)] {
            for &eid in f.edges() {
                if resolved.iter().any(|s| s.edge == eid) {
                    continue;
                }
                let Some(e) = self.edge_info(side, eid) else {
                    continue;
                };
                let tol =
                    tolerance_of(&self.precision, e.tolerance, fa.tolerance.max(fb.tolerance));
                // The surfaces first: an edge whose other face lies on
                // the other face's surface is on this pair's section, and
                // along this branch when it lies on it at all.
                if let Some(on) = self.known_by_surfaces(side, e, f, other, curve, tol) {
                    if on {
                        along.push(e);
                    }
                    continue;
                }
                // Only the verdict: an edge in the plane of a planar
                // section conic — a rim circle beside the ellipse its cap
                // plane cuts from the other wall — has no closed form for
                // where the two meet, and needs none here.
                if self
                    .metered(|mt| curves_coincide(curve, e.curve, tol, mt))
                    .map_err(|err| geometry(err, fa.shape(), e.shape()))?
                {
                    along.push(e);
                }
            }
        }
        let is_an_edge: Vec<bool> = blocks
            .iter()
            .map(|&(lo, hi, _, _)| {
                let mid = curve.point(0.5 * (lo + hi));
                along.iter().any(|e| {
                    e.curve
                        .project(mid)
                        .is_ok_and(|on| Self::strictly_inside(e, e.range, on.t))
                })
            })
            .collect();
        drop(along);
        // Each block's ends and midpoint, for a block whose midpoint the
        // polygons put on a face's boundary to look past its ends.
        let mids: Vec<(usize, usize, Point3)> = blocks
            .iter()
            .map(|&(lo, hi, start, end)| {
                let mid = Interval::new(lo, hi).map_or(0.5 * (lo + hi), |r| r.midpoint());
                (start, end, curve.point(mid))
            })
            .collect();
        let mut edges = Vec::new();
        for (k, (lo, hi, start, end)) in blocks.into_iter().enumerate() {
            if is_an_edge[k] {
                continue;
            }
            let Ok(range) = Interval::new(lo, hi) else {
                continue;
            };
            if range.length() <= 0.0 {
                continue;
            }
            // Along an edge of one face, the block is on that face's
            // boundary and its polygons cannot say it is inside: the
            // verdict comes first, and the other face decides the image.
            let along = [(oa, fa), (ob, fb)].into_iter().find_map(|(side, f)| {
                self.along_block(side, f, fa, fb, curve, range, start, end)
                    .map(|(edge, block)| (side, edge, block))
            });
            if let Some((side, edge, block)) = along {
                // Along an edge of the other face as well, wherever that
                // edge is paved, it is both faces' boundary: each edge's
                // own piece there, neither a section edge nor an image of
                // one on the other face.
                let other = if side == oa { (ob, fb) } else { (oa, fa) };
                if !self.along_boundary(other.0, other.1, fa, fb, curve, range) {
                    self.along.push(Along {
                        pair: pi,
                        operand: side,
                        edge,
                        block,
                    });
                }
                continue;
            }
            // Inside both faces, the ends deciding where the polygons put
            // the midpoint on one face's boundary.
            let Some(uv) = self.inside_block(fa, fb, &mids, k)? else {
                continue;
            };
            // Along an edge of a third operand lying in both faces, it is
            // that edge's piece on each, as along an edge of either.
            if let Some(placed) = self.along_third(pi, fa, fb, curve, range, start, end) {
                self.along.extend(placed);
                continue;
            }
            match self.shared_section(pi, [(oa, fa), (ob, fb)], curve, range, uv, [start, end])? {
                Some(SectionReuse::Existing(k)) => {
                    // This curve supplies a source pair as well. Assembly
                    // uses the edge's existing pcurve on each face.
                    edges.push(k);
                    continue;
                }
                Some(SectionReuse::Add(k, shared, tolerance)) => {
                    let s = &mut self.sections[k];
                    s.tolerance = s.tolerance.max(tolerance);
                    s.shared.push(shared);
                    for v in [s.start, s.end] {
                        let floor = &mut self.vertices[v].floor;
                        *floor = floor.max(tolerance);
                    }
                    continue;
                }
                None => {}
            }
            let section = self.section_edge(
                [oa, ob],
                (fa, fb),
                curve,
                range,
                uv,
                curve_index,
                start,
                end,
            )?;
            // Every vertex ≥ its edges: the ends carry at least the
            // section edge's tolerance.
            for k in [start, end] {
                let v = &mut self.vertices[k];
                v.floor = v.floor.max(section.tolerance);
            }
            edges.push(self.sections.len());
            self.sections.push(section);
        }
        self.curves.push(SectionCurve {
            pair: pi,
            index: ci,
            curve: curve.clone(),
            paves,
            edges,
        });
        Ok(())
    }

    /// Reuse an earlier edge between the same paves. With one new face,
    /// add its pcurve under ADR-0050's existing sharing rule. With neither
    /// face new, require a straight block and matching written pcurves
    /// over its entire length (ADR-0118).
    fn shared_section(
        &self,
        pi: usize,
        faces: [(usize, &FaceInfo<'m>); 2],
        curve: &Curve,
        range: Interval,
        uv: [Point2; 2],
        [start, end]: [usize; 2],
    ) -> Result<Option<SectionReuse>, OpError> {
        let [(oa, fa), (ob, fb)] = faces;
        let base = fa.tolerance.max(fb.tolerance);
        let points: Vec<Point3> = samples(range, self.precision.check_samples)
            .into_iter()
            .map(|t| curve.point(t))
            .collect();
        for (k, s) in self.sections.iter().enumerate() {
            // The current pair's own edges have no curve listed yet.
            let Some(c) = self.curves.get(s.curve) else {
                continue;
            };
            let same_ends = (s.start, s.end) == (start, end) || (s.start, s.end) == (end, start);
            if c.pair == pi || !same_ends {
                continue;
            }
            let held = &self.pairs[c.pair];
            let placed = |face| {
                if held.a == face {
                    Some(&s.pcurves[0])
                } else if held.b == face {
                    Some(&s.pcurves[1])
                } else {
                    s.shared.iter().find(|u| u.face == face).map(|u| &u.pcurve)
                }
            };
            if let [Some(a), Some(b)] = [placed(fa.id), placed(fb.id)] {
                let (held_a, held_b) = self.pair_infos(c.pair);
                let source_scale = [held_a, held_b, fa, fb]
                    .into_iter()
                    .map(|f| line_source_scale(f.surface))
                    .sum();
                let incoming = [range.lo(), range.hi()];
                let mut existing = [s.range.lo(), s.range.hi()];
                if s.start != start {
                    existing.reverse();
                }
                if start == end
                    || !same_line_block(
                        &c.curve,
                        existing,
                        curve,
                        incoming,
                        source_scale,
                        s.tolerance.max(base),
                    )
                {
                    continue;
                }
                self.tick()?;
                let proposed = self.section_edge(
                    [oa, ob],
                    (fa, fb),
                    curve,
                    range,
                    uv,
                    self.curves.len(),
                    start,
                    end,
                )?;
                if [fa, fb].into_iter().zip([a, b]).zip(&proposed.pcurves).all(
                    |((f, stored), new)| {
                        same_written_line(
                            f.surface,
                            stored,
                            existing,
                            new,
                            incoming,
                            f.tolerance.min(self.precision.parametric_tolerance),
                        )
                    },
                ) {
                    return Ok(Some(SectionReuse::Existing(k)));
                }
                continue;
            }
            let Some(own) = [0, 1]
                .into_iter()
                .find(|&i| faces[1 - i].1.id == held.a || faces[1 - i].1.id == held.b)
            else {
                continue;
            };
            let ((operand, f), (_, shared)) = (faces[own], faces[1 - own]);
            let within = s.tolerance.max(base);
            let along = points
                .iter()
                .all(|&p| c.curve.project(p).is_ok_and(|on| on.distance <= within));
            let mid = c.curve.point(s.range.midpoint());
            let on_block = curve.project(mid).is_ok_and(|on| {
                let t = curve
                    .period()
                    .map_or(on.t, |p| wrap_into(on.t, range.lo(), p));
                on.distance <= within && range.contains(t)
            });
            if !(along && on_block) {
                continue;
            }
            let Some([uv, _]) = Self::inside_both(f, shared, mid) else {
                continue;
            };
            let m = self.m;
            let ends = [s.start, s.end].map(|v| {
                let v = &self.vertices[v];
                (v.point(m), v.tolerance(m))
            });
            let fitted = self.pcurve_of(f, shared, &c.curve, s.range, uv, base, &ends)?;
            let (pcurve, residual) = self.ended(
                operand,
                f,
                shared,
                &c.curve,
                s.range,
                base,
                [s.start, s.end],
                fitted,
            )?;
            let tolerance = base.max(residual);
            if tolerance > self.precision.max_tolerance {
                return Err(OpError::Tolerance {
                    entity: f.shape(),
                    wanted: tolerance,
                });
            }
            let shared = SharedSection {
                pair: pi,
                face: f.id,
                pcurve,
            };
            return Ok(Some(SectionReuse::Add(k, shared, tolerance)));
        }
        Ok(None)
    }

    /// Whether a face of operand `side` other than `f` that uses `e` lies
    /// on a surface `Coincident` with `other`'s, a face of the other
    /// operand, by the face pair's own verdict.
    pub(super) fn beside_on(&self, side: usize, e: EdgeId, f: FaceId, other: FaceId) -> bool {
        let Some(other_side) = self.operand_of_face(other) else {
            return false;
        };
        self.faces[side]
            .iter()
            .filter(|g| g.id != f && g.edges().contains(&e))
            .any(|g| {
                let (a, b) = if side < other_side {
                    (g.id, other)
                } else {
                    (other, g.id)
                };
                self.pairs.iter().any(|p| {
                    p.a == a && p.b == b && p.intersection == SurfaceIntersection::Coincident
                })
            })
    }

    /// Whether `e`, an edge of face `f` of operand `side`, runs along
    /// `curve`, a section of `f`'s surface and `other`'s, known by the
    /// surfaces rather than by comparing the curves: where a face beside
    /// `f` in `e`'s own operand lies on a surface `Coincident` with
    /// `other`'s, the edge lies on both of the pair's surfaces to its own
    /// tolerance (E4) and so on their section, and along `curve` exactly
    /// when its midpoint lies on it within `tol`. Two fits of one traced
    /// section over different regions are two splines no closed form
    /// compares, and each is held to the exact branch (ADR-0022), so the
    /// midpoint decides. `None` when no such face is beside `f`, and the
    /// curves have to be asked.
    pub(super) fn known_by_surfaces(
        &self,
        side: usize,
        e: &EdgeInfo<'m>,
        f: &FaceInfo<'m>,
        other: &FaceInfo<'m>,
        curve: &Curve,
        tol: Tolerance,
    ) -> Option<bool> {
        if !self.beside_on(side, e.id, f.id, other.id) {
            return None;
        }
        let mid = e.curve.point(e.range.midpoint());
        Some(curve.project(mid).is_ok_and(|on| on.distance <= tol.linear))
    }

    /// Whether `ea` of `fa` and `eb` of `fb`, two faces on one surface,
    /// are one section by their surfaces: a face beside `fa` using `ea`
    /// and one beside `fb` using `eb` lie on one surface too, so both
    /// edges lie on the section of the two surfaces, and they are the
    /// same curve when `ea`'s midpoint lies on `eb` within `tol`. Where the
    /// face beside an edge lies on the other face's surface too — an edge
    /// two coplanar pieces of one operand share — the faces have no
    /// section, the edge is any curve on the plane, and the midpoint says
    /// nothing: two edges crossing at it are not one curve.
    pub(super) fn same_section(
        &self,
        ea: &EdgeInfo<'m>,
        fa: &FaceInfo<'m>,
        eb: &EdgeInfo<'m>,
        fb: &FaceInfo<'m>,
        tol: Tolerance,
    ) -> bool {
        let (Some(oa), Some(ob)) = (self.operand_of_face(fa.id), self.operand_of_face(fb.id))
        else {
            return false;
        };
        if self.beside_on(oa, ea.id, fa.id, fb.id) || self.beside_on(ob, eb.id, fb.id, fa.id) {
            return false;
        }
        let beside = self.faces[ob]
            .iter()
            .filter(|g| g.id != fb.id && g.edges().contains(&eb.id))
            .any(|g| self.beside_on(oa, ea.id, fa.id, g.id));
        beside
            && eb
                .curve
                .project(ea.curve.point(ea.range.midpoint()))
                .is_ok_and(|on| on.distance <= tol.linear)
    }

    /// The piece of an operand edge of `f`, the pair's face of operand
    /// `side`, that the block `range` of `curve` of the pair `fa`, `fb`,
    /// from section vertex `start` to `end`, lies along: a piece between
    /// the same two vertices, in either order,
    /// that every point the model checks the block at lies within the
    /// tolerance of, inside the piece's own range. Two curves of one
    /// surface crossing at a shallow angle twice stay within the
    /// tolerance of each other over the whole stretch between — a small
    /// circle through a sphere's pole 2e-4 of a radian off the seam, back
    /// across it 1.8e-4 on — and the block between the two crossings is
    /// then no curve of its own but the edge's piece: built as a section
    /// edge it would bound a sliver of zero area on the edge's face. The
    /// verdict is the block's alone, beside the whole-curve one
    /// (`curves_coincide`) the curve's blocks are first held to; `None`
    /// when no piece is along it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn along_block(
        &self,
        side: usize,
        f: &FaceInfo<'m>,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        curve: &Curve,
        range: Interval,
        start: usize,
        end: usize,
    ) -> Option<(EdgeId, Block)> {
        let points: Vec<Point3> = samples(range, self.precision.check_samples)
            .into_iter()
            .map(|t| curve.point(t))
            .collect();
        f.edges().iter().find_map(|&eid| {
            if self
                .resolved_seams
                .iter()
                .any(|s| s.edge == eid && s.is_pair(fa, fb))
            {
                return None;
            }
            let e = self.edge_info(side, eid)?;
            if Self::tangent_to_planar_section(e.curve, fa, fb, curve) {
                return None;
            }
            let block = self.piece_along(e, fa, fb, &points, start, end)?;
            Some((eid, block))
        })
    }

    /// A circle tangent to the line where two planes cross meets that
    /// section at one point. Shared paves and proximity over a short arc
    /// do not make it a boundary block of the section.
    fn tangent_to_planar_section(
        edge: &Curve,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        section: &Curve,
    ) -> bool {
        let (
            Surface::Plane { .. },
            Surface::Plane { .. },
            Curve::Line { origin, direction },
            Curve::Circle { frame, radius },
        ) = (fa.surface, fb.surface, section, edge)
        else {
            return false;
        };
        let to_centre = frame.origin() - origin;
        let rounding =
            RELATIVE_ROUNDING * (frame.origin().coords.norm() + origin.coords.norm() + radius);
        rounding.is_finite()
            && frame.z().dot(direction).abs() <= RELATIVE_ROUNDING
            && frame.z().dot(&to_centre).abs() <= rounding
            && (to_centre.cross(direction).norm() - radius).abs() <= rounding
    }

    /// The piece of `e` between section vertices `start` and `end`, in
    /// either order, that every one of `points` — a block of a section
    /// curve of the pair `fa`, `fb`, at the model's check parameters —
    /// lies within the tolerance of, inside the piece's own range.
    fn piece_along(
        &self,
        e: &EdgeInfo<'m>,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        points: &[Point3],
        start: usize,
        end: usize,
    ) -> Option<Block> {
        let (start, end) = (End::Section(start), End::Section(end));
        let within = e.tolerance.max(fa.tolerance.max(fb.tolerance));
        self.blocks_of(e).into_iter().find(|block| {
            let ends = (self.canonical(block.start), self.canonical(block.end));
            (ends == (start, end) || ends == (end, start))
                && points.iter().all(|&p| {
                    e.curve.project(p).is_ok_and(|on| {
                        on.distance <= within
                            && e.in_range(on.t)
                                .is_some_and(|t| Self::within_period_of_block(e, block.range, t))
                    })
                })
        })
    }

    /// The piece of an edge of a third operand — neither of pair `pi`'s —
    /// that the block `range` of `curve` of the pair `fa`, `fb`, from
    /// section vertex `start` to `end`, lies along, where the edge lies on
    /// both faces' surfaces: the piece placed on each face as an image,
    /// each under a pair of that face and a face of the edge's own, in
    /// place of a section edge on both. A bore's rim on the hole wall of
    /// its width, crossed there by a counterbore's top: the rim is imaged
    /// on the wall and on the top through the bore's faces coincident
    /// with them, and a section edge beside it would enter one curve
    /// twice on each. `None` when no such piece is along the block, or
    /// when a face has no pair to place it under.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn along_third(
        &self,
        pi: usize,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        curve: &Curve,
        range: Interval,
        start: usize,
        end: usize,
    ) -> Option<[Along; 2]> {
        let [oa, ob] = self.pairs[pi].operands;
        let mut points: Vec<Point3> = Vec::new();
        for &(eid, face) in &self.coincident {
            if face != fa.id || !self.coincident.contains(&(eid, fb.id)) {
                continue;
            }
            let Some(side) = self.operand_of_edge(eid) else {
                continue;
            };
            if side == oa || side == ob {
                continue;
            }
            let Some(e) = self.edge_info(side, eid) else {
                continue;
            };
            if points.is_empty() {
                points = samples(range, self.precision.check_samples)
                    .into_iter()
                    .map(|t| curve.point(t))
                    .collect();
            }
            let Some(block) = self.piece_along(e, fa, fb, &points, start, end) else {
                continue;
            };
            // A pair of `target` and a face of the edge's own operand
            // that uses it: the image's pair, as a coincident neighbour's.
            let under = |target: FaceId| {
                self.pairs.iter().position(|p| {
                    let g = if p.a == target {
                        p.b
                    } else if p.b == target {
                        p.a
                    } else {
                        return false;
                    };
                    self.faces[side]
                        .iter()
                        .any(|h| h.id == g && h.edges().contains(&eid))
                })
            };
            let (Some(pa), Some(pb)) = (under(fa.id), under(fb.id)) else {
                continue;
            };
            let along = |pair: usize, block: Block| Along {
                pair,
                operand: side,
                edge: eid,
                block,
            };
            return Some([along(pa, block.clone()), along(pb, block)]);
        }
        None
    }

    /// Whether every point the model checks the block `range` of `curve`
    /// at lies within the tolerance of an edge of `f`, the face of operand
    /// `side` of the pair `fa`, `fb`, inside that edge's range: the block
    /// runs along `f`'s boundary, whatever vertices pave the edges there.
    /// Two edges crossing at a grazing angle are hit at points scattered
    /// along them by the rounding over the angle, further apart than a
    /// tolerance, so the pieces of the two edges need not end on the same
    /// vertices.
    pub(super) fn along_boundary(
        &self,
        side: usize,
        f: &FaceInfo<'m>,
        fa: &FaceInfo<'m>,
        fb: &FaceInfo<'m>,
        curve: &Curve,
        range: Interval,
    ) -> bool {
        let edges: Vec<&EdgeInfo<'m>> = f
            .edges()
            .iter()
            .filter_map(|&eid| self.edge_info(side, eid))
            .filter(|e| !Self::tangent_to_planar_section(e.curve, fa, fb, curve))
            .collect();
        samples(range, self.precision.check_samples)
            .into_iter()
            .all(|t| {
                let p = curve.point(t);
                edges.iter().any(|e| {
                    let within = e.tolerance.max(fa.tolerance.max(fb.tolerance));
                    e.curve
                        .project(p)
                        .is_ok_and(|on| on.distance <= within && e.in_range(on.t).is_some())
                })
            })
    }

    /// `t`, placed in `e`'s range, inside `range` or beyond either end by
    /// no more than the edge's tolerance converted to the parameter there.
    pub(super) fn within_block(e: &EdgeInfo<'m>, range: Interval, t: f64) -> bool {
        let speed = e.curve.eval(t).d1.norm();
        let slack = if speed > 0.0 {
            e.tolerance / speed
        } else {
            0.0
        };
        t >= range.lo() - slack && t <= range.hi() + slack
    }

    /// [`Self::within_block`] for `t` or a period from it: on a closed
    /// edge the point where it closes is both ends of its range, and a
    /// projection names it at the start whatever block it ends. A low
    /// cylinder's top rim, crossed by a box's wall, ends its last block
    /// at its own vertex, which the rim's projection reads as `t` = 0.
    fn within_period_of_block(e: &EdgeInfo<'m>, range: Interval, t: f64) -> bool {
        shifts(e.curve.period()).any(|d| Self::within_block(e, range, t + d))
    }

    /// A kept block as a section edge: the pcurve on each face, placed
    /// in the face's translate of the domain and ending on its vertices'
    /// own (u, v) there ([`Self::ended`]), and the tolerance raised to
    /// the pcurves' residual.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn section_edge(
        &self,
        operands: [usize; 2],
        (fa, fb): (&FaceInfo<'m>, &FaceInfo<'m>),
        curve: &Curve,
        range: Interval,
        uv_mid: [Point2; 2],
        curve_index: usize,
        start: usize,
        end: usize,
    ) -> Result<SectionEdge, OpError> {
        let base = fa.tolerance.max(fb.tolerance);
        let m = self.m;
        let ends = [start, end].map(|k| {
            let v = &self.vertices[k];
            (v.point(m), v.tolerance(m))
        });
        let (pa, ra) = self.pcurve_of(fa, fb, curve, range, uv_mid[0], base, &ends)?;
        let (pb, rb) = self.pcurve_of(fb, fa, curve, range, uv_mid[1], base, &ends)?;
        let (pa, ra) = self.ended(
            operands[0],
            fa,
            fb,
            curve,
            range,
            base,
            [start, end],
            (pa, ra),
        )?;
        let (pb, rb) = self.ended(
            operands[1],
            fb,
            fa,
            curve,
            range,
            base,
            [start, end],
            (pb, rb),
        )?;
        let tolerance = base.max(ra).max(rb);
        if tolerance > self.precision.max_tolerance {
            return Err(OpError::Tolerance {
                entity: fa.shape(),
                wanted: tolerance,
            });
        }
        Ok(SectionEdge {
            curve: curve_index,
            range,
            start,
            end,
            tolerance,
            pcurves: [pa, pb],
            shared: Vec::new(),
        })
    }

    /// The pcurve of a curve block on one face, placed, with the largest
    /// deviation of its image from the curve at the model's check
    /// parameters. `base` is the tolerance the fit is asked for; `ends`
    /// the balls of the vertices the block ends on, as [`Self::place`]
    /// reads them.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pcurve_of(
        &self,
        f: &FaceInfo<'m>,
        other: &FaceInfo<'m>,
        curve: &Curve,
        range: Interval,
        uv_mid: Point2,
        base: f64,
        ends: &[(Point3, f64)],
    ) -> Result<(Curve2, f64), OpError> {
        let tol = Tolerance::new(base, self.precision.angular_tolerance);
        let pc = self
            .metered(|mt| pcurve_on(curve, range, f.surface, tol, mt))
            .map_err(|e| geometry(e, other.shape(), f.shape()))?;
        let pc = self.place(f, other, pc, range, uv_mid, base, ends)?;
        let residual = pcurve_residual(f.surface, curve, range, &pc, self.precision.check_samples);
        Ok((pc, residual))
    }

    /// A section edge's placed pcurve on face `f` of operand `side`, with
    /// its residual, ended on the (u, v) of the section vertices it ends
    /// on ([`Self::vertex_uv`]) wherever it lies further from it than
    /// half the band L2 holds a junction to — so that any two ends there
    /// meet within the band — and its residual measured again with the
    /// move. A section vertex merged from points further apart than a
    /// face's tolerance ([`components`]) has the curve's ends and the
    /// edge it paves apart by that much, and exact curves cannot meet on
    /// it: the section edge's pcurve moves, and its tolerance with it
    /// (`docs/DATA-MODEL.md` §Tolerances), never the operand's.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ended(
        &self,
        side: usize,
        f: &FaceInfo<'m>,
        other: &FaceInfo<'m>,
        curve: &Curve,
        range: Interval,
        base: f64,
        vertices: [usize; 2],
        (pc, residual): (Curve2, f64),
    ) -> Result<(Curve2, f64), OpError> {
        let [start, end] = [(range.lo(), vertices[0]), (range.hi(), vertices[1])].map(|(t, k)| {
            let at = pc.point(t);
            let target = self
                .vertex_uv(side, f, k, at)
                .or_else(|| self.singular_arrival(f, k, at))?;
            let bound = bands(f.surface, target, self.precision.parametric_tolerance);
            let d = target - at;
            (d.x.abs() > 0.5 * bound[0] || d.y.abs() > 0.5 * bound[1]).then_some(target)
        });
        if start.is_none() && end.is_none() {
            return Ok((pc, residual));
        }
        let pc = self
            .metered(|mt| pcurve_ending_on(&pc, range, [start, end], f.surface, base, mt))
            .map_err(|e| geometry(e, other.shape(), f.shape()))?;
        let residual = pcurve_residual(f.surface, curve, range, &pc, self.precision.check_samples);
        Ok((pc, residual))
    }

    /// Where a pcurve arriving at `at` on section vertex `k`, a singular
    /// vertex of `f`, ends: `at` with each periodic parameter held to the
    /// face's (u, v) box. The vertex is a whole line of (u, v), any `u` on
    /// it one point, and the `u` a curve arrives with is its tangent there;
    /// one that arrives past the box's edge crossed the seam inside the
    /// vertex's ball — a small circle through a pole a hair off the seam's
    /// meridian, crossing it again nearer the pole than the vertex's
    /// tolerance — and ends on the seam's own corner of the box, where the
    /// degenerate edge meets it. `None` for any other vertex, and for an
    /// arrival inside the box.
    pub(super) fn singular_arrival(
        &self,
        f: &FaceInfo<'m>,
        k: usize,
        at: Point2,
    ) -> Option<Point2> {
        let v = &self.vertices[k];
        if !f.singular.iter().any(|s| v.existing.contains(&s.vertex)) {
            return None;
        }
        let mut held = at;
        for (d, period) in f.surface.period().iter().enumerate() {
            if period.is_some() {
                held[d] = at[d].clamp(f.uv_lo[d], f.uv_hi[d]);
            }
        }
        (held != at).then_some(held)
    }

    /// Where section vertex `k` is on face `f` of operand `side`, in the
    /// translate nearest `near`: an operand edge of the face paved there
    /// at its pave, or ending on an operand vertex it holds at that end —
    /// the point every piece of that edge will meet the vertex at — and
    /// otherwise the (u, v) of the vertex's point. Where the face holds
    /// several, the nearest; ties to the first in loop order. `None` at a
    /// singular vertex of the face, a whole line of (u, v) whose pcurves
    /// meet along the degenerate edge (ADR-0021), and where the point
    /// does not project.
    pub(super) fn vertex_uv(
        &self,
        side: usize,
        f: &FaceInfo<'m>,
        k: usize,
        near: Point2,
    ) -> Option<Point2> {
        let v = &self.vertices[k];
        if f.singular.iter().any(|s| v.existing.contains(&s.vertex)) {
            return None;
        }
        let mut candidates: Vec<Point2> = Vec::new();
        for &(eid, pcurve) in &f.uses {
            if let Some(paves) = self.paves.get(&eid) {
                candidates.extend(
                    paves
                        .iter()
                        .filter(|p| p.vertex == k)
                        .map(|p| pcurve.point(p.t)),
                );
            }
            if let Some(e) = self.edge_info(side, eid) {
                for (end, t) in [(e.ends[0].0, e.range.lo()), (e.ends[1].0, e.range.hi())] {
                    if v.existing.contains(&end) {
                        candidates.push(pcurve.point(t));
                    }
                }
            }
        }
        if candidates.is_empty() {
            candidates.push(f.surface.project(v.point(self.m)).ok()?.uv);
        }
        let periods = f.surface.period();
        candidates
            .into_iter()
            .map(|mut c| {
                for (d, period) in periods.iter().enumerate() {
                    if let Some(p) = period {
                        c[d] += ((near[d] - c[d]) / p).round() * p;
                    }
                }
                c
            })
            .min_by(|x, y| (x - near).norm().total_cmp(&(y - near).norm()))
    }

    /// The pcurve translated by whole periods so its point at the block's
    /// midpoint is the face's own (u, v) there, and held to the face's
    /// (u, v) box in every periodic direction within `tolerance` converted
    /// at each point checked, in that direction: a block that still
    /// leaves it crosses a seam inside itself, which the seam's own hit
    /// should have paved (ADR-0004). Converted where the pcurve is and not
    /// once at the midpoint, because on a sphere or a cone a tolerance is
    /// no one step in `u`: a loop round a pole ends on the seam at a
    /// latitude where the fit's rounding in `u` is many times what the
    /// same length allows at the loop's far side. Inside the ball of a
    /// vertex it ends on (`ends`, point and tolerance) the block is that
    /// vertex, and held to its tolerance: a section vertex merged from
    /// points a tolerance apart ([`components`]) has the seam crossing inside
    /// its ball, and the stretch of the block up to it is no crossing the
    /// block makes.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place(
        &self,
        f: &FaceInfo<'m>,
        other: &FaceInfo<'m>,
        pc: Curve2,
        range: Interval,
        uv_mid: Point2,
        tolerance: f64,
        ends: &[(Point3, f64)],
    ) -> Result<Curve2, OpError> {
        let periods = f.surface.period();
        let at = pc.point(range.midpoint());
        let mut by = Vec2::zeros();
        for (d, period) in periods.iter().enumerate() {
            if let Some(p) = period {
                by[d] = ((uv_mid[d] - at[d]) / p).round() * p;
            }
        }
        let pc = pc.translated(by);
        for (d, period) in periods.iter().enumerate() {
            if period.is_none() {
                continue;
            }
            for t in samples(range, self.precision.check_samples) {
                let at = pc.point(t);
                let outside = |reach: f64| {
                    let near = bands(f.surface, at, reach)[d];
                    at[d] < f.uv_lo[d] - near || at[d] > f.uv_hi[d] + near
                };
                if !outside(tolerance) {
                    continue;
                }
                let point = f.surface.point(at.x, at.y);
                // Within the ball of a singular point of the face, a step
                // of `u` is no length at all ([`Self::singular_arrival`]).
                let singular = |p: Point3, reach: f64| {
                    f.singular.iter().any(|s| (s.point - p).norm() <= reach)
                };
                let within_an_end = ends.iter().any(|&(p, reach)| {
                    (point - p).norm() <= reach && (singular(p, reach) || !outside(reach))
                });
                if !within_an_end {
                    return Err(OpError::Internal(Fault::Seam {
                        face: f.id,
                        other: other.id,
                    }));
                }
            }
        }
        Ok(pc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::{Frame, Precision, UnitVec2, UnitVec3, Vec3};
    use core::f64::consts::TAU;

    #[test]
    fn line_blocks_require_bounded_agreement_and_one_support() {
        let tolerance = Precision::default().default_tolerance;
        let source_scale = 4.0;
        let line = |origin, direction| Curve::Line { origin, direction };
        let a = line(Point3::new(1.0, 0.0, 0.0), Vec3::x_axis());
        let b = line(
            Point3::new(3.0, 0.0, 0.0),
            UnitVec3::new_unchecked(-Vec3::x()),
        );
        for (factor, matches) in [(0.5, true), (2.0, false)] {
            assert_eq!(
                same_line_block(
                    &a,
                    [0.0, 2.0],
                    &b,
                    [2.0, factor * tolerance],
                    source_scale,
                    tolerance,
                ),
                matches,
            );
            let parallel = line(
                Point3::new(1.0, factor * (source_scale + 2.0) * RELATIVE_ROUNDING, 0.0),
                Vec3::x_axis(),
            );
            assert_eq!(
                same_line_block(
                    &a,
                    [0.0, 2.0],
                    &parallel,
                    [0.0, 2.0],
                    source_scale,
                    tolerance
                ),
                matches,
            );
            let turned = line(
                Point3::new(1.0, 0.0, 0.0),
                UnitVec3::new_normalize(Vec3::new(1.0, factor * RELATIVE_ROUNDING, 0.0)),
            );
            assert_eq!(
                same_line_block(&a, [0.0, 2.0], &turned, [0.0, 2.0], source_scale, tolerance),
                matches,
            );
        }
        // A distinct straight branch can approach both ends closely
        // enough for them to have the same canonical paves.
        let branch = line(Point3::new(1.0, tolerance / 2.0, 0.0), Vec3::x_axis());
        assert!(!same_line_block(
            &a,
            [0.0, 2.0],
            &branch,
            [0.0, 2.0],
            source_scale,
            tolerance
        ));
    }

    #[test]
    fn line_pcurves_require_agreement_in_the_written_chart() {
        let tolerance = Precision::default().parametric_tolerance;
        let surface = Surface::Cylinder {
            frame: Frame::world(),
            radius: 4.0,
        };
        let line = |u| Curve2::Line {
            origin: Point2::new(u, 0.0),
            direction: UnitVec2::new_unchecked(Vec2::y()),
        };
        let t = [0.0, 2.0];
        for u in [0.0, TAU, -TAU] {
            for (factor, matches) in [(0.5, true), (2.0, false)] {
                let uv_step = tolerance / 4.0;
                let shifted = line(u + factor * uv_step);
                assert_eq!(
                    same_written_line(&surface, &line(u), t, &shifted, t, tolerance),
                    matches,
                );
            }
        }
        assert!(!same_written_line(
            &surface,
            &line(0.0),
            t,
            &line(TAU),
            t,
            tolerance
        ));
        let narrow = Surface::Cylinder {
            frame: Frame::world(),
            radius: tolerance / TAU,
        };
        for (factor, matches) in [(0.25, true), (0.75, false), (1.0, false)] {
            assert_eq!(
                same_written_line(&narrow, &line(0.0), t, &line(factor * TAU), t, tolerance),
                matches,
            );
        }
    }
}
