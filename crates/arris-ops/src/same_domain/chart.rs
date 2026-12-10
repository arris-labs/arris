use std::collections::BTreeSet;

use arris_geom::{Curve, Curve2, Surface, region2::segments_intersect};
use arris_math::{Frame, Interval, Meter, Point2, Point3, RELATIVE_ROUNDING, UnitVec2, Vec3, real};
use arris_topo::entity::EdgeGeometry;
use arris_topo::{EdgeId, FaceId, Model, Orientation, VertexId};
use core::f64::consts::TAU;

use super::{ChartCurve, Draft, Edge, Use};
use crate::error::OpError;

pub(super) struct Merge {
    pub faces: [FaceId; 2],
    pub divider: EdgeId,
    pub boundary: Vec<Use>,
}

pub(super) fn merge(
    m: &Model,
    draft: &Draft,
    divider: EdgeId,
    faces: &[FaceId],
    meter: &mut Meter<'_>,
) -> Result<Option<Merge>, OpError> {
    let &[a, b] = faces else { return Ok(None) };
    if a == b {
        return Ok(None);
    }
    let (a_face, b_face) = (&draft.faces[&a], &draft.faces[&b]);
    let ([a_loop], [b_loop]) = (a_face.loops.as_slice(), b_face.loops.as_slice()) else {
        return Ok(None);
    };
    if a_face.shell != b_face.shell || a_face.orientation != b_face.orientation {
        return Ok(None);
    }
    let (a_surface, b_surface) = (m.surface(a_face.surface)?, m.surface(b_face.surface)?);
    let (
        Surface::Cylinder {
            frame: af,
            radius: ar,
        },
        Surface::Cylinder {
            frame: bf,
            radius: br,
        },
    ) = (a_surface, b_surface)
    else {
        return Ok(None);
    };
    if !near(ar - br, ar.abs().max(br.abs())) || !parallel(af, bf) || !coaxial(af, bf) {
        return Ok(None);
    }
    let (Some((a_use, a_tail)), Some((b_use, b_tail))) = (
        open_at(a_loop, divider, meter)?,
        open_at(b_loop, divider, meter)?,
    ) else {
        return Ok(None);
    };
    if a_use.orientation == b_use.orientation {
        return Ok(None);
    }
    let Some((curve, range)) = curve_span(m, &draft.edges[&divider])? else {
        return Ok(None);
    };
    let (a_pc, b_pc) = (a_use.pcurve.get(m)?, b_use.pcurve.get(m)?);
    let mut map = ChartMap::between(af, bf);
    map.lift(a_pc.point(range.lo()).x, b_pc.point(range.lo()).x);
    let Some(mapped) = map.line(b_pc) else {
        return Ok(None);
    };
    let map_error = [range.lo(), range.hi()].into_iter().any(|t| {
        !same_uv(
            a_pc.point(t),
            mapped.point(t),
            range.lo().abs() + range.hi().abs(),
        )
    });
    if map_error
        || certified_cylinder(curve, range, af, *ar, a_pc).is_none()
        || certified_cylinder(curve, range, bf, *br, b_pc).is_none()
    {
        return Ok(None);
    }

    let mut boundary = Vec::new();
    let mut segments = Vec::new();
    for (tail, chart) in [(a_tail, None), (b_tail, Some(map))] {
        for u in tail {
            meter.tick()?;
            let edge = &draft.edges[&u.edge];
            let Some((curve, range)) = curve_span(m, edge)? else {
                return Ok(None);
            };
            let mut u = u.clone();
            let pcurve = u.pcurve.get(m)?;
            let mapped = match chart {
                Some(chart) => {
                    if certified_cylinder(curve, range, bf, *br, pcurve).is_none() {
                        return Ok(None);
                    }
                    let Some(pc) = chart.line(pcurve) else {
                        return Ok(None);
                    };
                    pc
                }
                None => pcurve.clone(),
            };
            let Some(gap) = certified_cylinder(curve, range, af, *ar, &mapped) else {
                return Ok(None);
            };
            let ts = oriented([range.lo(), range.hi()], u.orientation);
            segments.push(Segment {
                ends: oriented(edge.ends, u.orientation),
                uv: ts.map(|t| mapped.point(t)),
                scale: range.lo().abs() + range.hi().abs(),
            });
            if chart.is_some() {
                u.pcurve = ChartCurve::Mapped { curve: mapped, gap };
            }
            boundary.push(u);
        }
    }
    if !simple(&segments, a_face.orientation, meter)? {
        return Ok(None);
    }
    Ok(Some(Merge {
        faces: [a, b],
        divider,
        boundary,
    }))
}

fn open_at<'a>(
    walk: &'a [Use],
    edge: EdgeId,
    meter: &mut Meter<'_>,
) -> Result<Option<(&'a Use, impl Iterator<Item = &'a Use> + use<'a>)>, OpError> {
    for (i, u) in walk.iter().enumerate() {
        meter.tick()?;
        if u.edge == edge {
            return Ok(Some((u, walk[i + 1..].iter().chain(&walk[..i]))));
        }
    }
    Ok(None)
}

#[derive(Clone, Copy)]
struct ChartMap {
    sign: f64,
    u: f64,
    v: f64,
}

impl ChartMap {
    fn between(to: &Frame, from: &Frame) -> Self {
        Self {
            sign: sense(to, from),
            u: phase(to, from),
            v: to.z().dot(&(from.origin() - to.origin())),
        }
    }

    fn lift(&mut self, to: f64, from: f64) {
        self.u += turn_shift(to, self.sign * from + self.u);
    }

    fn line(self, pcurve: &Curve2) -> Option<Curve2> {
        let Curve2::Line { origin, direction } = pcurve else {
            return None;
        };
        Some(Curve2::Line {
            origin: Point2::new(self.sign * origin.x + self.u, self.sign * origin.y + self.v),
            direction: UnitVec2::new_unchecked(self.sign * direction.into_inner()),
        })
    }
}

pub(super) fn oriented<T>([a, b]: [T; 2], orientation: Orientation) -> [T; 2] {
    if orientation.is_reversed() {
        [b, a]
    } else {
        [a, b]
    }
}

pub(super) fn near(delta: f64, scale: f64) -> bool {
    delta.is_finite() && scale.is_finite() && delta.abs() <= RELATIVE_ROUNDING * scale
}

pub(super) fn parallel(a: &Frame, b: &Frame) -> bool {
    near(a.z().cross(&b.z()).norm(), 1.0)
}

fn coaxial(a: &Frame, b: &Frame) -> bool {
    let offset = b.origin() - a.origin();
    [a.x(), a.y()].into_iter().all(|n| {
        let dot = n.dot(&offset);
        let projection = n.abs().dot(&offset.abs());
        let rounded_origins =
            [a.origin(), b.origin()].map(|p| n.abs().dot(&p.coords.map(half_ulp)));
        dot.abs() <= RELATIVE_ROUNDING * projection + rounded_origins[0] + rounded_origins[1]
    })
}

fn half_ulp(x: f64) -> f64 {
    let x = x.abs();
    (-real::next_down(-x) - x) * 0.5
}

pub(super) fn sense(a: &Frame, b: &Frame) -> f64 {
    if a.z().dot(&b.z()) < 0.0 { -1.0 } else { 1.0 }
}

pub(super) fn phase(a: &Frame, b: &Frame) -> f64 {
    real::atan2(b.x().dot(&a.y()), b.x().dot(&a.x()))
}

pub(super) fn turn_shift(to: f64, from: f64) -> f64 {
    ((to - from) / TAU).round() * TAU
}

pub(super) fn curve_span<'a>(
    m: &'a Model,
    e: &Edge,
) -> Result<Option<(&'a Curve, Interval)>, OpError> {
    let EdgeGeometry::Curve { curve, range } = e.geometry else {
        return Ok(None);
    };
    if !range.is_bounded() || range.length() <= 0.0 {
        return Ok(None);
    }
    Ok(Some((m.curve(curve)?, range)))
}

/// The residual bound compares the spatial edge with the written cylinder
/// pcurve for the entire parameter interval. A ruling has an affine error
/// plus the radius times angular drift. On a circle, compare its constant,
/// cosine and sine coefficients at mid-span, then bound the axial and
/// angular drift. No agreement is inferred from sample points alone.
pub(super) fn certified_cylinder(
    curve: &Curve,
    range: Interval,
    frame: &Frame,
    radius: f64,
    pcurve: &Curve2,
) -> Option<f64> {
    let Curve2::Line { origin, direction } = pcurve else {
        return None;
    };
    let t = range.midpoint();
    let h = range.length() * 0.5;
    let uv = pcurve.point(t);
    let [radial, tangent] = circle_basis(frame, radius, uv.x);
    let center = frame.origin() + frame.z().into_inner() * uv.y;
    let (gap, scale) = match curve {
        Curve::Line {
            origin: line,
            direction: along,
        } => (
            (center + radial - curve.point(t)).norm()
                + h * ((frame.z().into_inner() * direction.y - along.into_inner()).norm()
                    + radius * direction.x.abs()),
            line.coords.norm() + radius,
        ),
        Curve::Circle {
            frame: circle,
            radius: r,
        } => {
            let sign = direction.x.signum();
            let [actual_radial, actual_tangent] = circle_basis(circle, *r, t);
            (
                (center - circle.origin()).norm()
                    + (radial - actual_radial).norm()
                    + (sign * tangent - actual_tangent).norm()
                    + h * (direction.y.abs() + radius * (direction.x - sign).abs()),
                circle.origin().coords.norm() + r * (1.0 + t.abs()),
            )
        }
        Curve::Ellipse { .. } | Curve::Nurbs(_) => return None,
    };
    let scale = scale
        + frame.origin().coords.norm()
        + origin.y.abs()
        + uv.y.abs()
        + radius * (origin.x.abs() + uv.x.abs())
        + t.abs()
        + h;
    // The bound uses the stored coefficients. Keep its numerical error in
    // the same rounding band as their evaluation.
    near(gap, scale).then_some(gap + RELATIVE_ROUNDING * scale)
}

pub(super) fn circle_basis(frame: &Frame, radius: f64, t: f64) -> [Vec3; 2] {
    let (sin, cos) = real::sin_cos(t);
    let (x, y) = (frame.x().into_inner(), frame.y().into_inner());
    [radius * (cos * x + sin * y), radius * (-sin * x + cos * y)]
}

fn same_uv(a: Point2, b: Point2, scale: f64) -> bool {
    near((a - b).norm(), a.coords.norm() + b.coords.norm() + scale)
}

struct Segment {
    ends: [VertexId; 2],
    uv: [Point2; 2],
    scale: f64,
}

fn simple(
    segments: &[Segment],
    orientation: Orientation,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    let n = segments.len();
    if n < 3 {
        return Ok(false);
    }
    let mut seen = BTreeSet::new();
    let anchor = segments[0].uv[0];
    let (mut lo, mut hi, mut area) = (0.0_f64, 0.0_f64, 0.0);
    let mut param_scale = TAU;
    for (i, a) in segments.iter().enumerate() {
        meter.tick()?;
        let b = &segments[(i + 1) % n];
        let [p, q] = a.uv;
        let gap = chart_rounding(a, b);
        let (d, e) = (q - p, b.uv[1] - b.uv[0]);
        // Adjacent segments meet at one vertex. A nearly collinear reversal
        // may overlap there, even when the remaining segments do not cross.
        if a.ends[1] != b.ends[0]
            || !seen.insert(a.ends[0])
            || (q - b.uv[0]).norm() > gap
            || d.norm() <= gap
            || !gap.is_finite()
            || (d.dot(&e) < 0.0 && d.perp(&e).abs() <= gap * (d.norm() + e.norm()))
        {
            return Ok(false);
        }
        lo = lo.min(p.x - anchor.x).min(q.x - anchor.x);
        hi = hi.max(p.x - anchor.x).max(q.x - anchor.x);
        param_scale = param_scale.max(p.x.abs()).max(q.x.abs());
        area += (p - anchor).perp(&(q - anchor));
        let last = if i == 0 { n - 1 } else { n };
        for b in segments.iter().take(last).skip(i + 2) {
            meter.tick()?;
            if segments_intersect(p, q, b.uv[0], b.uv[1]) || clearance(a, b) <= chart_rounding(a, b)
            {
                return Ok(false);
            }
        }
    }
    // Width below one turn certifies that neither the loop nor its interior
    // overlaps a period translate. The effective winding supplies the side.
    Ok(hi - lo < TAU - RELATIVE_ROUNDING * param_scale && area * orientation.sign() > 0.0)
}

fn chart_rounding(a: &Segment, b: &Segment) -> f64 {
    RELATIVE_ROUNDING
        * (a.scale
            + b.scale
            + a.uv
                .into_iter()
                .chain(b.uv)
                .map(|p| p.coords.norm())
                .sum::<f64>())
}

fn clearance(a: &Segment, b: &Segment) -> f64 {
    let distance = |p: Point2, [u, v]: [Point2; 2]| {
        let d = v - u;
        let t = (p - u).dot(&d) / d.norm_squared();
        (p - (u + d * t.clamp(0.0, 1.0))).norm()
    };
    a.uv.into_iter()
        .map(|p| distance(p, b.uv))
        .chain(b.uv.into_iter().map(|p| distance(p, a.uv)))
        .fold(f64::INFINITY, f64::min)
}

/// The same phase relation over a complete turn bounds the distance of
/// two circle supports everywhere, independently of their trimmed ranges.
pub(super) fn same_circle(a: &Frame, ar: f64, b: &Frame, br: f64) -> bool {
    let phase = phase(a, b);
    let [x, y] = circle_basis(a, ar, phase);
    let [u, v] = circle_basis(b, br, 0.0);
    let gap = (x - u).norm() + (sense(a, b) * y - v).norm();
    let center_scale = |p: Point3| p.coords.map(half_ulp).norm();
    (a.origin() - b.origin()).norm() <= center_scale(a.origin()) + center_scale(b.origin())
        && near(gap, ar.abs() + br.abs())
}
