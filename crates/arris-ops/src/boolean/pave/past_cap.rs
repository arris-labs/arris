//! Resolve the circular cap block beside a tangent end of a planar corner.

use arris_check::domain::{FaceDomain, band};
use arris_geom::{Curve, Curve2, NurbsCurve2, Surface};
use arris_math::{
    Interval, Meter, Point2, Point3, RELATIVE_ROUNDING, is_negligible, period_end, real,
};
use arris_topo::{EdgeId, FaceId, Model, Orientation, Shape, VertexId};

use super::sections::pcurve_residual;
use crate::boolean::{Contact, EdgeImage, FacePair, Interferences, Pave, SectionEdge};
use crate::error::{Fault, OpError};

/// The three trims and crossing ruling that close the short cap region.
struct Cap {
    cap_curve: usize,
    long: usize,
    short: Option<usize>,
    ruling: usize,
    side: FaceId,
    side_trim: EdgeId,
    end_trim: EdgeId,
    vertex: VertexId,
    near: usize,
    seam: usize,
    wall: usize,
    near_first: bool,
    short_range: Interval,
    gap: f64,
    roundoff: f64,
}

/// Add a proved interior short circle to the exact arrangement.
pub(super) fn complete(
    m: &Model,
    i: &mut Interferences,
    meter: &mut Meter<'_>,
) -> Result<(), OpError> {
    let Some(cap) = find(m, i, meter)? else {
        return Ok(());
    };
    if cap.short.is_none() {
        meter.tick()?;
        let section = cap.short_section(m, i)?;
        // The circle may wrap at its seam. Keep its blocks in range order.
        let k = if section.range.lo() < i.sections[cap.long].range.lo() {
            cap.long
        } else {
            cap.long + 1
        };
        for curve in &mut i.curves {
            for edge in &mut curve.edges {
                if *edge >= k {
                    *edge += 1;
                }
            }
        }
        for v in [section.start, section.end] {
            i.vertices[v].tolerance = i.vertices[v].tolerance.max(section.tolerance);
        }
        i.sections.insert(k, section);
        let edges = &mut i.curves[cap.cap_curve].edges;
        edges.push(k);
        edges.sort_unstable();
    }
    Ok(())
}

/// Fuse-only incidence replacement and its written ruling direction.
pub(in crate::boolean) struct ResolvedTangentCap {
    /// The decomposition with the end trim supplying the wall use.
    pub(in crate::boolean) interferences: Interferences,
    /// The planar face that reads the continued pcurve.
    pub(in crate::boolean) side: FaceId,
    /// The index of the corresponding section ruling.
    pub(in crate::boolean) ruling: usize,
}

/// Use the end trim for the short circle in a fuse if the cap region
/// falls below L4. The side still reaches the original crossing ruling.
pub(in crate::boolean) fn narrow_tangent_cap(
    m: &Model,
    i: &Interferences,
    meter: &mut Meter<'_>,
) -> Result<Option<ResolvedTangentCap>, OpError> {
    let Some(cap) = find(m, i, meter)? else {
        return Ok(None);
    };
    let Some(short) = cap.short else {
        return Ok(None);
    };
    let cap_pair = &i.pairs[i.curves[cap.cap_curve].pair];
    let cap_surface = surface(m, face_at(cap_pair, 1 - cap.wall))?;
    let section = &i.sections[short];
    let uv = section.pcurves[1 - cap.wall].point(section.range.midpoint());
    let clearance = band(cap_surface, uv, m.precision().parametric_tolerance);
    // At distance x along the tangent from the contact, the circle
    // retreats at most gap * (x / width)^2 up to the side crossing. The
    // area is bounded by gap * width / 3 and the perimeter by 2 * width
    // from below. Compare 2 * area / perimeter with L4's chart band.
    if (cap.gap + cap.roundoff) / 3.0 > clearance {
        return Ok(None);
    }

    let trim = m.edge(cap.end_trim)?;
    let seam_t = i.paves[&cap.end_trim][0].t;
    let from_corner = trim.start() == cap.vertex;
    let trim_end = if from_corner {
        trim.range().lo()
    } else {
        trim.range().hi()
    };
    let Some(trim_range) = positive_interval(trim_end.min(seam_t), trim_end.max(seam_t)) else {
        return Ok(None);
    };
    let mut wall_ends =
        [section.range.lo(), section.range.hi()].map(|t| section.pcurves[cap.wall].point(t));
    if from_corner != cap.near_first {
        wall_ends.reverse();
    }
    let wall_pcurve = linear_spline(trim_range, wall_ends.to_vec(), Vec::new())?;
    let sweep = section.range.length();
    // Linear interpolation of the arc's tangent coordinate deviates
    // by at most span² sup |y''| / 8. Its normal retreat is monotone.
    let tangent_residual = trim_range.length() * sweep * sweep / 8.0;
    let residual = real::hypot(cap.gap, tangent_residual) + cap.roundoff;
    let ruling = &i.sections[cap.ruling];
    let side_idx =
        on_face(&i.pairs[i.curves[ruling.curve].pair], cap.side).ok_or_else(inconsistent_cap)?;
    let corner_point = m.vertex(cap.vertex)?.point();
    let near_end = ruling.end == cap.near;
    let side_pc = &ruling.pcurves[side_idx];
    let Some(uv) = trim_vertex_uv(m, cap.side, cap.side_trim, cap.vertex)? else {
        return Ok(None);
    };
    let [lo, hi] = [ruling.range.lo(), ruling.range.hi()];
    // Carry the exact chart up to one displacement away in the axial
    // parameter of its unit-speed ruling. A local diagonal extension
    // ends at the written trim and gives the corner two distinct rays.
    let taper = if near_end { hi - cap.gap } else { lo + cap.gap };
    if !(lo < taper && taper < hi) {
        return Ok(None);
    }
    let points = if near_end {
        vec![side_pc.point(lo), side_pc.point(taper), uv]
    } else {
        vec![uv, side_pc.point(taper), side_pc.point(hi)]
    };
    let side_surface = surface(m, cap.side)?;
    let spatial = &i.curves[ruling.curve].curve;
    // Both the spatial ruling and the written pcurve are affine on
    // each knot span. The maximum between them is at a knot.
    let local_residual = [lo, taper, hi]
        .into_iter()
        .zip(&points)
        .map(|(t, p)| (spatial.point(t) - side_surface.point(p.x, p.y)).norm())
        .fold(cap.gap, f64::max);
    let side_pcurve = linear_spline(ruling.range, points, vec![taper])?;
    let tolerance = trim
        .tolerance()
        .max(m.face(face_at(cap_pair, cap.wall))?.tolerance())
        .max(section.tolerance)
        .max(residual);
    let ruling_floor = ruling.tolerance.max(local_residual + cap.roundoff);
    let floor = tolerance.max(ruling_floor);
    if floor > m.precision().max_tolerance {
        return Err(OpError::Tolerance {
            entity: Shape::new(face_at(cap_pair, 1 - cap.wall), Orientation::Forward),
            wanted: floor,
        });
    }

    let mut adjusted = i.clone();
    adjusted.images.push(EdgeImage {
        pair: i.curves[cap.cap_curve].pair,
        edge: cap.end_trim,
        index: usize::from(!from_corner),
        range: trim_range,
        operand: cap_pair.operands[1 - cap.wall],
        on: cap_pair.operands[cap.wall],
        pcurve: wall_pcurve,
        tolerance,
    });
    let vertex = &mut adjusted.vertices[cap.near];
    vertex.point = corner_point;
    vertex.tolerance = vertex.tolerance.max(floor);
    vertex.existing.push(cap.vertex);
    adjusted.vertices[cap.seam].tolerance = adjusted.vertices[cap.seam].tolerance.max(tolerance);
    let ruling = &mut adjusted.sections[cap.ruling];
    ruling.pcurves[side_idx] = side_pcurve;
    ruling.tolerance = ruling_floor;
    for v in [ruling.start, ruling.end] {
        adjusted.vertices[v].tolerance = adjusted.vertices[v].tolerance.max(ruling_floor);
    }
    adjusted
        .paves
        .get_mut(&cap.side_trim)
        .ok_or_else(inconsistent_cap)?
        .retain(|p| p.vertex != cap.near);
    adjusted.sections.remove(short);
    for curve in &mut adjusted.curves {
        curve.edges.retain(|&edge| edge != short);
        for edge in &mut curve.edges {
            if *edge > short {
                *edge -= 1;
            }
        }
    }
    let ruling = cap.ruling - usize::from(cap.ruling > short);
    Ok(Some(ResolvedTangentCap {
        interferences: adjusted,
        side: cap.side,
        ruling,
    }))
}

impl Cap {
    fn short_section(&self, m: &Model, i: &Interferences) -> Result<SectionEdge, OpError> {
        let long = &i.sections[self.long];
        let near = &i.sections[self.ruling];
        let mut pcurves = long.pcurves.clone();
        let [t, _] = arc_ends(self.short_range, self.near_first);
        let at_near = parameter_at(near, self.near);
        let translate = near.pcurves[self.wall].point(at_near) - pcurves[self.wall].point(t);
        pcurves[self.wall] = pcurves[self.wall].translated(translate);
        let curve = &i.curves[self.cap_curve];
        let pair = &i.pairs[curve.pair];
        let precision = m.precision();
        let mut tolerance: f64 = 0.0;
        for (id, pc) in [pair.a, pair.b].into_iter().zip(&pcurves) {
            let face = m.face(id)?;
            let wanted = face.tolerance().max(pcurve_residual(
                m.surface(face.surface())?,
                &curve.curve,
                self.short_range,
                pc,
                precision.check_samples,
            ));
            if wanted > precision.max_tolerance {
                return Err(OpError::Tolerance {
                    entity: Shape::new(id, Orientation::Forward),
                    wanted,
                });
            }
            tolerance = tolerance.max(wanted);
        }
        let [start, end] = if self.near_first {
            [self.near, self.seam]
        } else {
            [self.seam, self.near]
        };
        Ok(SectionEdge {
            curve: self.cap_curve,
            range: self.short_range,
            start,
            end,
            tolerance,
            pcurves,
            shared: Vec::new(),
        })
    }
}

fn find(m: &Model, i: &Interferences, meter: &mut Meter<'_>) -> Result<Option<Cap>, OpError> {
    let [contact] = i.contacts.as_slice() else {
        return Ok(None);
    };
    if i.operands.len() != 2 {
        return Ok(None);
    }
    meter.tick()?;
    let pair = &i.pairs[contact.pair];
    let (wall, end) = match (surface(m, pair.a)?, surface(m, pair.b)?) {
        (Surface::Cylinder { .. }, Surface::Plane { .. }) => (pair.a, pair.b),
        (Surface::Plane { .. }, Surface::Cylinder { .. }) => (pair.b, pair.a),
        _ => return Ok(None),
    };
    for (index, curve) in i.curves.iter().enumerate() {
        let pair = &i.pairs[curve.pair];
        if on_face(pair, wall).is_none() || !matches!(curve.curve, Curve::Circle { .. }) {
            continue;
        }
        meter.tick()?;
        if let Some(cap) = candidate(m, i, contact, index, wall, end, meter)? {
            return Ok(Some(cap));
        }
    }
    Ok(None)
}

fn candidate(
    m: &Model,
    i: &Interferences,
    contact: &Contact,
    cap_curve: usize,
    wall: FaceId,
    end: FaceId,
    meter: &mut Meter<'_>,
) -> Result<Option<Cap>, OpError> {
    let curve = &i.curves[cap_curve];
    if curve.paves.len() != 3 {
        return Ok(None);
    }
    let pair = &i.pairs[curve.pair];
    let Some(wall_slot) = on_face(pair, wall) else {
        return Ok(None);
    };
    let cap = face_at(pair, 1 - wall_slot);
    let (
        Surface::Plane { frame: cap_plane },
        Surface::Plane { frame: end_plane },
        Surface::Cylinder {
            frame: axis,
            radius,
        },
    ) = (surface(m, cap)?, surface(m, end)?, surface(m, wall)?)
    else {
        return Ok(None);
    };
    if !is_negligible(cap_plane.z().cross(&axis.z()).norm(), 1.0)
        || !is_negligible(end_plane.z().dot(&axis.z()), 1.0)
    {
        return Ok(None);
    }
    let Some(end_trim) = shared_trim(m, cap, end)? else {
        return Ok(None);
    };
    let [seam] = paves(i, end_trim) else {
        return Ok(None);
    };
    let seam_point = i.vertices[seam.vertex].point;
    let contact_curve = &i.pairs[contact.pair].intersection.curves()[contact.curve].curve;
    let Ok(tangent) = contact_curve.project(seam_point) else {
        return Ok(None);
    };
    let round = |p: Point3| {
        RELATIVE_ROUNDING
            * (p.coords.norm()
                + axis.origin().coords.norm()
                + cap_plane.origin().coords.norm()
                + end_plane.origin().coords.norm()
                + radius)
    };
    let Some(written_seam) = written_seam(m, i, wall, seam.vertex, meter)? else {
        return Ok(None);
    };
    if tangent.distance > round(seam_point)
        || ![contact.range.lo(), contact.range.hi()]
            .into_iter()
            .any(|t| (contact_curve.point(t) - seam_point).norm() <= round(seam_point))
    {
        return Ok(None);
    }

    let face = m.face(cap)?;
    let [ring] = face.loops() else {
        return Ok(None);
    };
    for coedge in ring.coedges() {
        if !matches!(m.curve2(coedge.pcurve())?, Curve2::Line { .. }) {
            return Ok(None);
        }
    }
    let domain = FaceDomain::of(m, cap, face.tolerance())?;
    for (ruling, section) in i.sections.iter().enumerate() {
        meter.tick()?;
        let near = match (section.start, section.end) {
            (a, _) if a != seam.vertex && curve.paves.iter().any(|p| p.vertex == a) => a,
            (_, b) if b != seam.vertex && curve.paves.iter().any(|p| p.vertex == b) => b,
            _ => continue,
        };
        let ruling_curve = &i.curves[section.curve];
        let rule_pair = &i.pairs[ruling_curve.pair];
        let (Some(slot), Curve::Line { direction, .. }) =
            (on_face(rule_pair, wall), &ruling_curve.curve)
        else {
            continue;
        };
        if !is_negligible(axis.z().cross(direction).norm(), 1.0) || !section.shared.is_empty() {
            continue;
        }
        let side = face_at(rule_pair, 1 - slot);
        let Surface::Plane { frame: side_plane } = surface(m, side)? else {
            continue;
        };
        if !is_negligible(side_plane.z().dot(&end_plane.z()), 1.0)
            || !is_negligible(side_plane.z().dot(&axis.z()), 1.0)
        {
            continue;
        }
        let Some(side_trim) = shared_trim(m, cap, side)? else {
            continue;
        };
        let [one, two] = paves(i, side_trim) else {
            continue;
        };
        let far = match (*one, *two) {
            (a, b) if a.vertex == near => b.vertex,
            (a, b) if b.vertex == near => a.vertex,
            _ => continue,
        };
        let Some(vertex) = trim_corner(m, end_trim, side_trim)? else {
            continue;
        };
        let Some(corner_ruling) = shared_trim(m, side, end)? else {
            continue;
        };
        let corner_edge = m.edge(corner_ruling)?;
        if ![corner_edge.start(), corner_edge.end()].contains(&vertex)
            || !i.vertices[near].existing.is_empty()
            || i.vertices.iter().any(|v| v.existing.contains(&vertex))
        {
            continue;
        }
        let corner = m.vertex(vertex)?.point();
        let crossing = i.vertices[near].point;
        let gap = (crossing - corner).norm();
        let roundoff = round(corner) + round(crossing) + round(seam_point);
        if gap <= roundoff || !paves_are_local(i, side_trim, end_trim, near) {
            continue;
        }
        let Some((short_range, near_first)) = arc(curve.paves.as_slice(), near, seam.vertex) else {
            continue;
        };
        if short_range.length() >= core::f64::consts::FRAC_PI_2 {
            continue;
        }
        let [near_t, seam_t] = arc_ends(short_range, near_first);
        let at_near = curve.curve.point(near_t);
        let at_seam = curve.curve.eval(seam_t);
        let crossing_t = parameter_at(section, near);
        let across = (seam_point - corner).norm();
        let Some((trim_curve, _)) = m.edge(end_trim)?.curve() else {
            continue;
        };
        let Curve::Line {
            direction: end_direction,
            ..
        } = m.curve(trim_curve)?
        else {
            continue;
        };
        if (crossing - at_near).norm() > roundoff
            || (crossing - ruling_curve.curve.point(crossing_t)).norm() > roundoff
            || (seam_point - at_seam.point).norm() > roundoff
            || (seam_point - m.curve(trim_curve)?.point(seam.t)).norm() > roundoff
            || at_seam.d1.cross(end_direction).norm() > roundoff
            || (crossing - corner).dot(end_direction).abs() > roundoff
            || across <= roundoff
        {
            continue;
        }
        let midpoint = curve.curve.point(short_range.midpoint());
        let offset = midpoint - cap_plane.origin();
        let uv = Point2::new(cap_plane.x().dot(&offset), cap_plane.y().dot(&offset));
        let Some(long) = curve.edges.iter().copied().find(|&k| {
            let s = &i.sections[k];
            [s.start, s.end].contains(&seam.vertex) && [s.start, s.end].contains(&far)
        }) else {
            continue;
        };
        let short = curve.edges.iter().copied().find(|&k| {
            let s = &i.sections[k];
            [s.start, s.end].contains(&seam.vertex) && [s.start, s.end].contains(&near)
        });
        let into_side = crossing - corner;
        let into_end = seam_point - corner;
        if into_side.dot(&(midpoint - corner)) <= 0.0
            || into_end.dot(&(midpoint - corner)) <= 0.0
            || !domain.winds_around(uv)
            || !matches!(
                i.sections[long].pcurves[1 - wall_slot],
                Curve2::Circle { .. }
            )
            || curve.edges.len() != 1 + usize::from(short.is_some())
            || !wall_charts_match(
                i,
                long,
                wall_slot,
                section,
                slot,
                near,
                written_seam,
                [near_t, seam_t],
                roundoff / radius.min(1.0),
            )
        {
            continue;
        }
        return Ok(Some(Cap {
            cap_curve,
            long,
            short,
            ruling,
            side,
            side_trim,
            end_trim,
            vertex,
            near,
            seam: seam.vertex,
            wall: wall_slot,
            near_first,
            short_range,
            gap,
            roundoff,
        }));
    }
    Ok(None)
}

fn written_seam(
    m: &Model,
    i: &Interferences,
    wall: FaceId,
    vertex: usize,
    meter: &mut Meter<'_>,
) -> Result<Option<[Point2; 2]>, OpError> {
    for ring in m.face(wall)?.loops() {
        for c in ring.coedges() {
            meter.tick()?;
            let Some(pave) = paves(i, c.edge()).iter().find(|p| p.vertex == vertex) else {
                continue;
            };
            let mut uses = ring.coedges().iter().filter(|d| d.edge() == c.edge());
            if let (Some(a), Some(b), None) = (uses.next(), uses.next(), uses.next()) {
                return Ok(Some([
                    m.curve2(a.pcurve())?.point(pave.t),
                    m.curve2(b.pcurve())?.point(pave.t),
                ]));
            }
        }
    }
    Ok(None)
}

fn arc(paves: &[Pave], near: usize, seam: usize) -> Option<(Interval, bool)> {
    let period = core::f64::consts::TAU;
    let first = *paves.first()?;
    let last = *paves.last()?;
    let wrap = Pave {
        t: (first.t + period).min(period_end(last.t, period)),
        ..first
    };
    paves
        .windows(2)
        .map(|w| (w[0], w[1]))
        .chain([(last, wrap)])
        .find_map(|(a, b)| {
            (a.vertex == near && b.vertex == seam || a.vertex == seam && b.vertex == near)
                .then(|| positive_interval(a.t, b.t).map(|range| (range, a.vertex == near)))
                .flatten()
        })
}

#[allow(clippy::too_many_arguments)]
fn wall_charts_match(
    i: &Interferences,
    long: usize,
    wall: usize,
    ruling: &SectionEdge,
    ruling_wall: usize,
    near: usize,
    seam: [Point2; 2],
    [near_t, seam_t]: [f64; 2],
    roundoff: f64,
) -> bool {
    let Curve2::Line { direction, .. } = &i.sections[long].pcurves[wall] else {
        return false;
    };
    if !is_negligible(direction.y, 1.0) {
        return false;
    }
    let near = ruling.pcurves[ruling_wall].point(parameter_at(ruling, near));
    let actual = near + direction.into_inner() * (seam_t - near_t);
    seam.into_iter().any(|uv| (actual - uv).norm() <= roundoff)
}

fn arc_ends(range: Interval, near_first: bool) -> [f64; 2] {
    if near_first {
        [range.lo(), range.hi()]
    } else {
        [range.hi(), range.lo()]
    }
}

fn parameter_at(section: &SectionEdge, vertex: usize) -> f64 {
    if section.start == vertex {
        section.range.lo()
    } else {
        section.range.hi()
    }
}

fn paves_are_local(i: &Interferences, side: EdgeId, end: EdgeId, near: usize) -> bool {
    i.paves
        .iter()
        .all(|(&edge, paves)| edge == side || paves.iter().all(|p| p.vertex != near))
        && i.images.iter().all(|im| im.edge != side && im.edge != end)
        && i.blocks
            .iter()
            .all(|b| ![side, end].contains(&b.a.0) && ![side, end].contains(&b.b.0))
        && i.sections
            .iter()
            .filter(|s| [s.start, s.end].contains(&near))
            .count()
            <= 2
}

fn shared_trim(m: &Model, a: FaceId, b: FaceId) -> Result<Option<EdgeId>, OpError> {
    let a = m.face(a)?;
    let b = m.face(b)?;
    let mut common = a
        .loops()
        .iter()
        .flat_map(|ring| ring.coedges())
        .filter(|a| {
            b.loops()
                .iter()
                .flat_map(|ring| ring.coedges())
                .any(|b| a.edge() == b.edge())
        });
    let (Some(edge), None) = (common.next(), common.next()) else {
        return Ok(None);
    };
    let Some((curve, _)) = m.edge(edge.edge())?.curve() else {
        return Ok(None);
    };
    Ok(matches!(m.curve(curve)?, Curve::Line { .. }).then(|| edge.edge()))
}

fn trim_corner(m: &Model, a: EdgeId, b: EdgeId) -> Result<Option<VertexId>, OpError> {
    let a = m.edge(a)?;
    let b = m.edge(b)?;
    Ok([a.start(), a.end()]
        .into_iter()
        .find(|v| [b.start(), b.end()].contains(v)))
}

fn trim_vertex_uv(m: &Model, f: FaceId, e: EdgeId, v: VertexId) -> Result<Option<Point2>, OpError> {
    let edge = m.edge(e)?;
    let t = if edge.start() == v {
        edge.range().lo()
    } else {
        edge.range().hi()
    };
    let c = m
        .face(f)?
        .loops()
        .iter()
        .flat_map(|ring| ring.coedges())
        .find(|c| c.edge() == e);
    c.map(|c| Ok(m.curve2(c.pcurve())?.point(t))).transpose()
}

fn paves(i: &Interferences, edge: EdgeId) -> &[Pave] {
    i.paves.get(&edge).map_or(&[], Vec::as_slice)
}

fn face_at(pair: &FacePair, side: usize) -> FaceId {
    [pair.a, pair.b][side]
}

fn on_face(pair: &FacePair, face: FaceId) -> Option<usize> {
    [pair.a, pair.b].into_iter().position(|id| id == face)
}

fn surface(m: &Model, f: FaceId) -> Result<&Surface, OpError> {
    Ok(m.surface(m.face(f)?.surface())?)
}

fn positive_interval(lo: f64, hi: f64) -> Option<Interval> {
    (lo < hi).then(|| Interval::new(lo, hi).ok()).flatten()
}

fn linear_spline(
    range: Interval,
    points: Vec<Point2>,
    between: Vec<f64>,
) -> Result<Curve2, OpError> {
    let knots = [range.lo(); 2]
        .into_iter()
        .chain(between)
        .chain([range.hi(); 2])
        .collect();
    let weights = vec![1.0; points.len()];
    NurbsCurve2::new(1, knots, points, weights)
        .map(Curve2::Nurbs)
        .map_err(crate::error::fault_of)
}

fn inconsistent_cap() -> OpError {
    OpError::Internal(Fault::Invariant {
        what: "the certified tangent cap incidence",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::{Axis, Precision, Vec2};

    use crate::{Control, boolean::interferences, primitive_box, primitive_cylinder};

    #[test]
    fn restored_section_checks_the_placed_wall_image() {
        let base = Precision::DEFAULT.default_tolerance;
        let shift = 2.0 * base;
        for max_tolerance in [4.0 * base, 1.5 * base] {
            let mut model = Model::new(Precision {
                max_tolerance,
                ..Precision::DEFAULT
            })
            .unwrap();
            let (bar, _) = primitive_box(
                &mut model,
                Point3::new(-2.0, -1.0, -1.0),
                Point3::new(2.0, 1.0, 1.0),
                &Control::NONE,
            )
            .unwrap();
            let (boss, _) = primitive_cylinder(
                &mut model,
                Axis::z_at(Point3::new(1.0, -0.9995, 0.0)),
                1.0,
                1.5,
                &Control::NONE,
            )
            .unwrap();
            let mut i = interferences(&model, bar, boss, &Control::NONE).unwrap();
            let cap = find(&model, &i, &mut Meter::new(&Control::NONE))
                .unwrap()
                .unwrap();
            let wall = face_at(&i.pairs[i.curves[cap.cap_curve].pair], cap.wall);
            let inherited = i.sections[cap.long].tolerance;

            // Perturb the ruling's chart after recognition. Its axial
            // shift carries over to the restored circle on the cylinder.
            let ruling = &mut i.sections[cap.ruling].pcurves[cap.wall];
            *ruling = ruling.translated(Vec2::new(0.0, shift));
            let section = cap.short_section(&model, &i);
            if shift < max_tolerance {
                let wanted = section.unwrap().tolerance;
                assert!(wanted >= shift && wanted > inherited && wanted < max_tolerance);
            } else {
                assert!(matches!(
                    section,
                    Err(OpError::Tolerance { entity, wanted })
                        if entity == Shape::new(wall, Orientation::Forward) && wanted >= shift
                ));
            }
        }
    }
}
