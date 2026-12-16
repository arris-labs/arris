//! The stripe of one blended edge: its section, contact lines and the ball between them.

use arris_math::real;
use core::f64::consts::TAU;

use arris_check::domain::{FaceDomain, band, shifts};
use arris_geom::region2::{Piece, Side, segments_intersect};
use arris_geom::{
    Curve, Curve2, GeomKind, MeetKind, Surface, SurfaceIntersection, SurfaceKind,
    intersect_surfaces, pcurve_on,
};
use arris_math::{
    Aabb, Frame, Interval, Meter, Point2, Point3, Tolerance, UnitVec3, Vec2, Vec3,
    shift_into_range, shift_nearest,
};
use arris_topo::{EdgeId, FaceId, Model, VertexId};

use super::build::Env;
use super::cap_transfer::{CapTransfer, transfer};
use super::ends::EndKind;
use super::ends::{Remnant, stretch_between};
use super::run_over::{self, Leaving, RunOver};
use super::traced;
use super::walked_blend::Path;
use super::{Kind, degenerate, invariant};
use crate::body_view::tangent_normals;
use crate::body_view::{BodyView, UseAt, faces_tolerance};
use crate::error::{BlendReason, OpError, Reason, fault_of};
use crate::rebuild::forward;

/// A contact of the blend with one of the edge's faces: the line at
/// distance `r tan(φ/2)` from the edge, its `u` on the blend, and its
/// pcurves.
pub(super) struct Contact {
    pub(super) face: FaceId,
    pub(super) line: Curve,
    pub(super) range: Interval,
    pub(super) on_face: Curve2,
    pub(super) on_blend: Curve2,
    pub(super) tolerance: f64,
}

/// A stripe's cross-section, which its end curves are decided from.
#[derive(Debug, Clone, Copy)]
pub(super) enum Section {
    /// A fillet's cylinder of `radius` about the axis through
    /// `axis_origin`, a point level with the edge's line origin.
    Round { axis_origin: Point3, radius: f64 },
    /// A chamfer's plane, its frame's origin on the contact at `u = 0`
    /// and its `X` across to the other.
    Flat,
    /// A walked stripe's NURBS surface (ADR-0062), `u` across from the
    /// contact at `0` to the one at `1` and `v` along the edge's own
    /// direction; the stripe's `lines` are its two contact isocurves, with
    /// the surface's `v` as their parameter. It has no closed form to
    /// decide an end from, so a face across (`walked::walked_end`) ends
    /// it, or the next stripe of its chain at a tangent vertex, on the
    /// ball's arc there (`junction`).
    Walked {
        /// The surface's `v` at the ball of the edge's start, then of its
        /// end.
        ends: [f64; 2],
        /// `true` when the surface's normal `∂u × ∂v` points toward the
        /// ball's centre where it points away from it on the table's
        /// cylinder: the blend's face is then the other way round.
        flipped: bool,
        /// The centre of the ball whose arc is the surface's isocurve at
        /// each of `ends`: where a chain's next stripe shares that arc at a
        /// tangent vertex (ADR-0035 §3). `None` for a chamfer, whose
        /// isocurve there is a chord.
        centres: Option<[Point3; 2]>,
        /// `true` at an end where the stripe narrows to its vertex, a
        /// vanishing end whose ball touches both faces there (ADR-0062
        /// §5): the surface's row at that end is collapsed to the vertex,
        /// a pole, and the end is no arc. Also `true` where it stops short
        /// of the vertex there, its row exact (`remnants`).
        poles: [bool; 2],
        /// At a vanishing end whose ball does not close on the vertex,
        /// where the stripe stops short of it and the edge's remnant runs
        /// on (ADR-0074).
        remnants: [Option<Remnant>; 2],
    },
}

/// One edge's stripe: the blend surface with its two contact lines and
/// the faces they lie on, nothing about its ends decided yet.
pub(super) struct Stripe {
    pub(super) edge: EdgeId,
    pub(super) start: VertexId,
    pub(super) end: VertexId,
    /// The edge's direction: the cylinder's `Z`, the plane's `Y`.
    pub(super) d: Vec3,
    /// `true` when one of the edge's faces is a cylinder the edge is a
    /// ruling of, its contact there a ruling too.
    pub(super) ruling: bool,
    pub(super) section: Section,
    pub(super) frame: Frame,
    pub(super) surface: Surface,
    /// The angle the dihedral turns a ball through, `π − φ` for normals
    /// `φ` apart.
    pub(super) beta: f64,
    /// The `u` of the contact at the blend's far side: `β` on a fillet's
    /// cylinder, the chamfer's width on its plane.
    pub(super) u1: f64,
    pub(super) convex: bool,
    /// The contact lines, at `u = 0` then at `u = β`.
    pub(super) lines: [Curve; 2],
    /// The face each contact lies on, in the same order.
    pub(super) faces: [FaceId; 2],
    /// The edge's use by each of those faces, in the same order.
    pub(super) uses: [UseAt; 2],
    pub(super) tolerance: f64,
    /// A walked stripe's spine or chords and the tolerance its surface is
    /// fitted to, which a junction off the vertex refits the surface along
    /// so that it ends at the shared ball's arc or chord (ADR-0072,
    /// ADR-0083); `None` for the table's stripes.
    pub(super) path: Option<(Path, Tolerance)>,
}

/// The parameters of the closest points of two lines with unit
/// directions, or `None` when the lines are parallel within `tol.angular`.
pub(super) fn lines_cross(
    o1: Point3,
    d1: Vec3,
    o2: Point3,
    d2: Vec3,
    tol: Tolerance,
) -> Option<(f64, f64)> {
    let normal = d1.cross(&d2);
    if normal.norm() <= tol.angular {
        return None;
    }
    // Cross the line-to-line displacement with each direction and project
    // onto the common normal. This avoids subtracting nearly equal unit
    // dot products when the directions are nearly parallel.
    let separation = o2 - o1;
    let denom = normal.norm_squared();
    Some((
        separation.cross(&d2).dot(&normal) / denom,
        separation.cross(&d1).dot(&normal) / denom,
    ))
}

/// The origin of a contact line.
pub(super) fn line_origin(line: &Curve) -> Result<Point3, OpError> {
    match line {
        Curve::Line { origin, .. } => Ok(*origin),
        Curve::Circle { .. } | Curve::Ellipse { .. } | Curve::Nurbs(_) => {
            Err(invariant("a contact line"))
        }
    }
}

/// `pcurve` translated by whole periods of the surface in `u` so that its
/// point at `t` has `u` nearest `target`: the blend loop is written in one
/// translate of the cylinder's domain, and `pcurve_on` reports `u` in
/// `[0, 2π)`. A surface with no period in `u` leaves it as it is.
pub(super) fn placed(pcurve: Curve2, t: f64, target: f64, period: Option<f64>) -> Curve2 {
    let Some(period) = period else {
        return pcurve;
    };
    let by = shift_nearest(pcurve.point(t).x, target, period);
    if by == 0.0 {
        pcurve
    } else {
        pcurve.translated(Vec2::new(by, 0.0))
    }
}

impl Stripe {
    /// `pcurve` on the blend placed so that its point at `t` has `u`
    /// nearest `target`: moved by whole turns on a fillet's cylinder, as
    /// it is on a chamfer's plane.
    pub(super) fn place(&self, pcurve: Curve2, t: f64, target: f64) -> Curve2 {
        match self.section {
            Section::Round { .. } => placed(pcurve, t, target, self.surface.period()[0]),
            Section::Flat | Section::Walked { .. } => pcurve,
        }
    }
}

/// The segment from `a` to `b`: a line starting at `a` over
/// `[0, |b − a|]`.
pub(super) fn chord(a: Point3, b: Point3, tol: Tolerance) -> Result<(Curve, Interval), OpError> {
    let v = b - a;
    let direction =
        UnitVec3::try_new(v, tol.linear).ok_or(invariant("a segment of positive length"))?;
    let range =
        Interval::new(0.0, v.norm()).map_err(|_| invariant("a segment of positive length"))?;
    Ok((
        Curve::Line {
            origin: a,
            direction,
        },
        range,
    ))
}

/// `true` when `pcurve` over `range` lies strictly on `side` of `face` at
/// `samples` interior parameters, by the face's own domain at its own
/// tolerance: the test a contact line and an end arc pass before a blend
/// is built (ADR-0007, the `BlendTooLarge` bound). A contact lies inside
/// its face; an end arc inside the face across when the blend removes
/// material and outside it when a concave blend adds the corner to it —
/// either way, a curve that changes side crosses an edge of the face
/// that is not the corner's own. A sample off `side` within a boundary
/// edge's own tolerance of that edge's curve, in 3D, is on that edge: a
/// read edge's pcurve may stand off its curve by as much (ADR-0062, step
/// 10b), and an arc ending on the edge at a grazing angle runs inside it.
/// A separate loop crossing can locate an excursion between samples.
pub(super) fn on_side_of_face(
    m: &Model,
    face: FaceId,
    pcurve: &Curve2,
    range: Interval,
    side: Side,
    samples: usize,
) -> Result<bool, OpError> {
    fit_on_side(m, face, pcurve, range, side, samples, None)
}

/// A walked stripe's retained contact lies inside its face, including
/// between crossings of the loops its ends meet.
pub(super) fn walked_contact_fits(
    m: &Model,
    face: FaceId,
    pcurve: &Curve2,
    range: Interval,
    samples: usize,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    fit_on_side(m, face, pcurve, range, Side::Inside, samples, Some(meter))
}

fn fit_on_side(
    m: &Model,
    face: FaceId,
    pcurve: &Curve2,
    range: Interval,
    side: Side,
    samples: usize,
    end_loop_meter: Option<&mut Meter<'_>>,
) -> Result<bool, OpError> {
    let tolerance = m.face(face)?.tolerance();
    let domain = FaceDomain::of(m, face, tolerance)?;
    fit_in_domain(m, &domain, pcurve, range, side, samples, end_loop_meter)
}

fn fit_in_domain(
    m: &Model,
    domain: &FaceDomain<'_>,
    pcurve: &Curve2,
    range: Interval,
    side: Side,
    samples: usize,
    end_loop_meter: Option<&mut Meter<'_>>,
) -> Result<bool, OpError> {
    let n = samples.max(1);
    for i in 1..=n {
        let t = range.lerp(i as f64 / (n + 1) as f64);
        let uv = pcurve.point(t);
        if domain.side(uv).0 != side && !near_wide_edge(m, domain, uv)? {
            return Ok(false);
        }
    }
    Ok(!crosses_a_loop(m, domain, pcurve, range, end_loop_meter)?)
}

/// A loop away from the contact ends must not meet the contact. With
/// `end_loop_meter`, a walked contact also checks that its pcurve stays
/// inside between its crossings of loops an end meets. The face's
/// periodic translates are used together so a seam alone does not change sides.
fn crosses_a_loop(
    m: &Model,
    domain: &FaceDomain<'_>,
    pcurve: &Curve2,
    range: Interval,
    mut end_loop_meter: Option<&mut Meter<'_>>,
) -> Result<bool, OpError> {
    let piece = Piece::along(pcurve, range);
    let surface = domain.surface();
    let ends = [piece.first(), piece.last()];
    let mid = pcurve.point(range.midpoint());
    let near = band(surface, mid, domain.tolerance());
    let mut widest = domain.tolerance();
    for &x in domain.edges() {
        widest = widest.max(m.edge(x)?.tolerance());
    }
    let wide = band(surface, mid, widest).max(near);
    let segments = piece.segment_count(near);
    let points = piece.sample(segments);
    let periods = surface.period();
    let mut crossings = Vec::new();
    for polygon in domain.polygons() {
        // A read edge's pcurve may stand off its curve by its tolerance.
        let reach = 2.0 * (wide + polygon.chord_deviation());
        let holds_an_end = ends.iter().any(|&end| {
            polygon
                .segments()
                .any(|(a, b)| distance_to_segment(end, a, b) <= reach)
        });
        let mut meter = end_loop_meter.as_deref_mut().filter(|_| holds_an_end);
        if holds_an_end && meter.is_none() {
            continue;
        }
        let mut ring: Vec<Point2> = polygon.points().to_vec();
        if let Some(&first) = ring.first() {
            ring.push(first);
        }
        let loop_runs = runs(&ring);
        for du in shifts(periods[0]) {
            for dv in shifts(periods[1]) {
                let shift = Vec2::new(du, dv);
                let moved: Vec<Point2> = points.iter().map(|&p| p + shift).collect();
                for (run, (curve_run, curve_box)) in runs(&moved).into_iter().enumerate() {
                    for (i, (loop_run, loop_box)) in loop_runs.iter().enumerate() {
                        let overlap = boxes_meet(curve_box, *loop_box);
                        // Bound both the cheap box tests and the more
                        // expensive segment tests between polls.
                        if let Some(meter) = meter
                            .as_deref_mut()
                            .filter(|_| overlap || i % BOX_CHECKS_PER_STEP == 0)
                        {
                            meter.tick()?;
                        }
                        if !overlap {
                            continue;
                        }
                        for (i, (&a0, &a1)) in
                            curve_run.iter().zip(curve_run.iter().skip(1)).enumerate()
                        {
                            for (&b0, &b1) in loop_run.iter().zip(loop_run.iter().skip(1)) {
                                if !segments_intersect(a0, a1, b0, b1) {
                                    continue;
                                }
                                if !holds_an_end {
                                    return Ok(true);
                                }
                                let across = b1 - b0;
                                let denominator = (a1 - a0).perp(&across);
                                if denominator != 0.0 {
                                    let s = ((b0 - a0).perp(&across) / denominator).clamp(0.0, 1.0);
                                    crossings.push((run * RUN + i) as f64 + s);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let Some(meter) = end_loop_meter else {
        return Ok(false);
    };
    if crossings.is_empty() {
        return Ok(false);
    }
    // A polyline crossing locates a place to try the actual curve.
    crossings.extend([0.0, segments as f64]);
    crossings.sort_by(f64::total_cmp);
    crossings.dedup();
    for (&lo, &hi) in crossings.iter().zip(crossings.iter().skip(1)) {
        meter.tick()?;
        let t = range.lerp(lo.midpoint(hi) / segments as f64);
        let uv = pcurve.point(t);
        let found = domain.side(uv).0;
        if found == Side::Outside && !near_wide_edge(m, domain, uv)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The segments of [`crosses_a_loop`]'s polylines in a run, tried pair by
/// pair only where two runs' boxes meet.
const RUN: usize = 64;

/// Box tests between checkpoints when the runs do not overlap.
const BOX_CHECKS_PER_STEP: usize = 64;

/// `points` as runs of [`RUN`] segments, consecutive runs sharing an end
/// point, each with its box.
fn runs(points: &[Point2]) -> Vec<(&[Point2], [Point2; 2])> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 1 < points.len() {
        let run = &points[at..(at + RUN + 1).min(points.len())];
        let first = run[0];
        let corners = run.iter().fold([first, first], |[lo, hi], p| {
            [
                Point2::new(lo.x.min(p.x), lo.y.min(p.y)),
                Point2::new(hi.x.max(p.x), hi.y.max(p.y)),
            ]
        });
        out.push((run, corners));
        at += RUN;
    }
    out
}

/// `true` when two boxes, as their corners, overlap or touch.
fn boxes_meet([a_lo, a_hi]: [Point2; 2], [b_lo, b_hi]: [Point2; 2]) -> bool {
    a_lo.x <= b_hi.x && b_lo.x <= a_hi.x && a_lo.y <= b_hi.y && b_lo.y <= a_hi.y
}

/// The distance from `p` to the segment from `a` to `b`.
fn distance_to_segment(p: Point2, a: Point2, b: Point2) -> f64 {
    let ab = b - a;
    let length2 = ab.norm_squared();
    let s = if length2 > 0.0 {
        ((p - a).dot(&ab) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p - (a + s * ab)).norm()
}

/// `true` when the point of the domain's surface at `uv` lies within one
/// of its boundary edges' tolerance of that edge's curve over its range,
/// an edge as tight as the face itself never counting: the boundary band
/// [`FaceDomain::side`] already reads.
fn near_wide_edge(m: &Model, domain: &FaceDomain<'_>, uv: Point2) -> Result<bool, OpError> {
    let face_tolerance = domain.tolerance();
    let p = domain.surface().point(uv.x, uv.y);
    for &x in domain.edges() {
        let edge = m.edge(x)?;
        if edge.tolerance() <= face_tolerance {
            continue;
        }
        let Some((curve_id, edge_range)) = edge.curve() else {
            continue;
        };
        let curve = m.curve(curve_id)?;
        let Ok(q) = curve.project(p) else {
            continue;
        };
        // Off the range, the nearer end stands for the edge: never nearer
        // than the edge's own nearest point.
        let nearest = match shift_into_range(edge_range, q.t, curve.period()) {
            Some(_) => q.distance,
            None => (curve.point(edge_range.lo()) - p)
                .norm()
                .min((curve.point(edge_range.hi()) - p).norm()),
        };
        if nearest <= edge.tolerance() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The range of the end curve between `t_a` and `t_b` that holds
/// `t_mid`, the two candidates being the two ways round a closed curve:
/// the interval and whether it starts at `t_a`.
pub(super) fn arc_between(t_a: f64, t_b: f64, t_mid: f64) -> Result<(Interval, bool), OpError> {
    let up = |t: f64, from: f64| if t >= from { t } else { t + TAU };
    let (b, mid) = (up(t_b, t_a), up(t_mid, t_a));
    let (lo, hi, a_first) = if mid <= b {
        (t_a, b, true)
    } else {
        (t_b, up(t_a, t_b), false)
    };
    Interval::new(lo, hi)
        .map(|r| (r, a_first))
        .map_err(|_| invariant("an end arc of positive length"))
}

/// A face's trace in the plane square to a ruling edge: the curve the face
/// cuts there, which the blending ball rolls along.
#[derive(Clone, Copy)]
pub(super) enum Trace<'a> {
    /// A plane, of outward normal `normal`.
    Line { normal: Vec3 },
    /// A cylinder about `axis` (parallel to the edge) of radius `big`, whose
    /// outward normal at the edge is `normal`.
    Circle {
        normal: Vec3,
        axis: &'a Frame,
        big: f64,
    },
}

/// The edge and the two traces [`ruling_ball`] fits a ball to: the edge
/// through `origin` along `d`, the ball's `radius` and the side `s` it is on.
#[derive(Clone, Copy)]
pub(super) struct RulingBall<'a> {
    pub(super) origin: Point3,
    pub(super) d: Vec3,
    pub(super) traces: [Trace<'a>; 2],
    pub(super) radius: f64,
    pub(super) s: f64,
}

/// The ball of `radius` rolling along a line edge, through `origin` along
/// `d`, between two faces whose traces are planes or cylinders about axes
/// parallel to `d`, the edge a ruling of each cylinder; `s` is `−1` on a
/// convex edge, `1` on a concave one. Returns the ball's centre, level with
/// `origin`, and the directions from it to its contact with each trace, in
/// the traces' order.
///
/// The centre is where the two traces offset by `r` toward the ball cross:
/// a line moves `r` along its normal, a circle becomes the coaxial one at
/// `R ∓ r` (`R − r` when the ball is inside the cylinder, `R + r` when
/// outside). Of the two crossings it is the one on the edge's own side of
/// the line (a plane and a cylinder) or of the line through the two axes
/// (two cylinders), the side the edge is on, whose limit as `r → 0` is the
/// edge. `None` when no ball of `radius` touches both: the offsets clear of
/// one another, a circle offset to no radius, coaxial cylinders, or two
/// planes, which are the stripe's own construction.
pub(super) fn ruling_ball(ball: &RulingBall<'_>, tol: Tolerance) -> Option<(Point3, [Vec3; 2])> {
    let RulingBall {
        origin,
        d,
        traces,
        radius,
        s,
    } = *ball;
    match traces {
        [
            Trace::Line { normal },
            Trace::Circle {
                normal: n_cylinder,
                axis,
                big,
            },
        ] => {
            let (centre, on_plane, on_cylinder) =
                plane_cylinder(origin, d, normal, n_cylinder, axis, big, radius, s, tol)?;
            Some((centre, [on_plane, on_cylinder]))
        }
        [
            Trace::Circle {
                normal: n_cylinder,
                axis,
                big,
            },
            Trace::Line { normal },
        ] => {
            let (centre, on_plane, on_cylinder) =
                plane_cylinder(origin, d, normal, n_cylinder, axis, big, radius, s, tol)?;
            Some((centre, [on_cylinder, on_plane]))
        }
        [
            Trace::Circle {
                normal: n_a,
                axis: axis_a,
                big: big_a,
            },
            Trace::Circle {
                normal: n_b,
                axis: axis_b,
                big: big_b,
            },
        ] => {
            // Each axis's point level with the edge, and the face's normal
            // against the axis's outward direction there.
            let level = |axis: &Frame| axis.origin() + (origin - axis.origin()).dot(&d) * d;
            let (pa, pb) = (level(axis_a), level(axis_b));
            let sigma = |n: Vec3, p: Point3| n.dot(&(origin - p)).signum();
            let rho_a = big_a + s * sigma(n_a, pa) * radius;
            let rho_b = big_b + s * sigma(n_b, pb) * radius;
            let between = pb - pa;
            let gap = between.norm();
            if rho_a <= tol.linear || rho_b <= tol.linear || gap <= tol.linear {
                return None;
            }
            let along = between / gap;
            let w = d.cross(&along);
            // The crossing at `x` along the axes' line and `y` off it.
            let x = (gap * gap + rho_a * rho_a - rho_b * rho_b) / (2.0 * gap);
            let across = rho_a * rho_a - x * x;
            if across <= 0.0 || across.sqrt() <= tol.linear {
                return None;
            }
            let side = (origin - pa).dot(&w).signum();
            let centre = pa + x * along + side * across.sqrt() * w;
            let contact = |n: Vec3, p: Point3, rho: f64| -s * sigma(n, p) * ((centre - p) / rho);
            Some((centre, [contact(n_a, pa, rho_a), contact(n_b, pb, rho_b)]))
        }
        [Trace::Line { .. }, Trace::Line { .. }] => None,
    }
}

/// [`ruling_ball`] between a plane of outward normal `n_plane` and a
/// cylinder (`axis`, radius `big`) of outward normal `n_cylinder` at the
/// edge: the centre and the directions to the plane and to the cylinder.
#[allow(clippy::too_many_arguments)]
fn plane_cylinder(
    origin: Point3,
    d: Vec3,
    n_plane: Vec3,
    n_cylinder: Vec3,
    axis: &Frame,
    big: f64,
    radius: f64,
    s: f64,
    tol: Tolerance,
) -> Option<(Point3, Vec3, Vec3)> {
    // The axis's point level with the edge's origin, and the face's
    // normal against the axis's outward direction there.
    let axis_point = axis.origin() + (origin - axis.origin()).dot(&d) * d;
    let radial = origin - axis_point;
    let sigma = n_cylinder.dot(&radial).signum();
    // The ball is on the side `s` times each face's outward normal points
    // to: its centre at `s r` along the plane's normal from the plane, and
    // `s r` along the cylinder's from the cylinder.
    let rho = big + s * sigma * radius;
    let h = (axis_point - origin).dot(&n_plane) - s * radius;
    let across = rho * rho - h * h;
    if rho <= tol.linear || across <= 0.0 || across.sqrt() <= tol.linear {
        return None;
    }
    let w = d.cross(&n_plane);
    let side = radial.dot(&w).signum();
    let centre = axis_point - h * n_plane + side * across.sqrt() * w;
    let out = (centre - axis_point) / rho;
    Some((centre, -s * n_plane, -s * sigma * out))
}

/// One row of the closed-form surface-pair table. The cylinders' axes
/// are checked against the edge after its curve has been read.
enum StripePair {
    Planes,
    PlaneCylinder { k: usize, axis: Frame, big: f64 },
    ParallelCylinders([(Frame, f64); 2]),
}

impl StripePair {
    fn of(surfaces: [&Surface; 2], unsupported: &dyn Fn() -> OpError) -> Result<Self, OpError> {
        Ok(match (surfaces[0], surfaces[1]) {
            (Surface::Plane { .. }, Surface::Plane { .. }) => Self::Planes,
            (Surface::Plane { .. }, &Surface::Cylinder { frame, radius }) => Self::PlaneCylinder {
                k: 1,
                axis: frame,
                big: radius,
            },
            (&Surface::Cylinder { frame, radius }, Surface::Plane { .. }) => Self::PlaneCylinder {
                k: 0,
                axis: frame,
                big: radius,
            },
            (
                &Surface::Cylinder {
                    frame: a,
                    radius: ra,
                },
                &Surface::Cylinder {
                    frame: b,
                    radius: rb,
                },
            ) => Self::ParallelCylinders([(a, ra), (b, rb)]),
            (
                Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_),
                Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_),
            ) => return Err(unsupported()),
        })
    }
}

/// The edge, its uses and its dihedral, read once for every table row.
struct StripeRead {
    edge: EdgeId,
    vertices: [VertexId; 2],
    faces: [FaceId; 2],
    uses: [UseAt; 2],
    kinds: [SurfaceKind; 2],
    normals: [Vec3; 2],
    origin: Point3,
    direction: UnitVec3,
    d: Vec3,
    convex: bool,
    s: f64,
    unit_offset: Vec3,
    unit_contact: [Vec3; 2],
    tolerance: f64,
    tol: Tolerance,
}

impl StripeRead {
    fn read(
        m: &Model,
        view: &BodyView,
        edge: EdgeId,
        kind: Kind,
        tol: Tolerance,
    ) -> Result<(Self, StripePair), OpError> {
        let e = forward(edge);
        let entity = *m.edge(edge)?;
        let Some((curve_id, range)) = entity.curve() else {
            return Err(degenerate(vec![e], Reason::Blend(BlendReason::VertexBlend)));
        };
        if entity.start() == entity.end() {
            return Err(invariant("an open edge, a closed one being a ring"));
        }
        let uses = view
            .uses
            .get(&edge)
            .filter(|u| u.len() == 2)
            .ok_or(invariant("two uses of the blended edge"))?;
        let (ua, ub) = (uses[0], uses[1]);
        let faces = [ua.face, ub.face];
        let pcurves = [m.curve2(ua.pcurve)?, m.curve2(ub.pcurve)?];
        let mut normals = [Vec3::zeros(); 2];
        for i in 0..2 {
            normals[i] = view.outward(m, faces[i], pcurves[i].point(range.midpoint()))?;
        }
        let [n1, n2] = normals;
        let [f1, f2] = faces;
        let tolerance = faces_tolerance(m, f1, f2)?;
        // A tangent dihedral has no corner to roll a ball into, whatever the
        // surfaces are. It builds no stripe, so the edge's own tolerance, which
        // is where a loose file puts the gap between its faces, may widen the
        // test (ADR-0045).
        if tangent_normals(n1, n2, kind.size(), tolerance.max(entity.tolerance()), tol) {
            return Err(degenerate(
                vec![e, forward(f1), forward(f2)],
                Reason::Blend(BlendReason::TangentChain),
            ));
        }
        let surfaces = [
            m.surface(m.face(f1)?.surface())?,
            m.surface(m.face(f2)?.surface())?,
        ];
        let unsupported = || OpError::Unsupported {
            a: (GeomKind::Surface(surfaces[0].kind()), forward(f1)),
            b: (GeomKind::Surface(surfaces[1].kind()), forward(f2)),
        };
        let pair = StripePair::of(surfaces, &unsupported)?;
        let curve = m.curve(curve_id)?;
        let &Curve::Line { origin, direction } = curve else {
            return Err(OpError::Unsupported {
                a: (GeomKind::Curve(curve.kind()), e),
                b: (GeomKind::Surface(SurfaceKind::Plane), forward(f1)),
            });
        };
        let d: Vec3 = direction.into_inner();
        // Two cylinders whose axes run along the edge: it is a ruling of both
        // and the blend is found in the cross-section (ADR-0036 §5). Any other
        // pair of them is a quartic, named.
        if let StripePair::ParallelCylinders([(a, _), (b, _)]) = &pair {
            let along = |f: &Frame| f.z().cross(&d).norm() <= tol.angular;
            if !(along(a) && along(b)) {
                return Err(unsupported());
            }
        }
        // Convex or concave is read from the dihedral: the direction into
        // face 1 from the edge against face 2's outward normal.
        let t1 = d * view.orientation[&f1].compose(ua.orientation).sign();
        let convex = n1.cross(&t1).dot(&n2) < 0.0;
        let s = if convex { -1.0 } else { 1.0 };
        let c = n1.dot(&n2);
        // A unit ball's centre against the edge, on both offset planes, and
        // each of its contacts against the edge: two planes' construction.
        let unit_offset: Vec3 = (n1 + n2) * (s / (1.0 + c));
        let unit_contact = [unit_offset - n1 * s, unit_offset - n2 * s];
        Ok((
            Self {
                edge,
                vertices: [entity.start(), entity.end()],
                faces,
                uses: [ua, ub],
                kinds: surfaces.map(Surface::kind),
                normals,
                origin,
                direction,
                d,
                convex,
                s,
                unit_offset,
                unit_contact,
                tolerance,
                tol,
            },
            pair,
        ))
    }

    fn unsupported(&self) -> OpError {
        OpError::Unsupported {
            a: (GeomKind::Surface(self.kinds[0]), forward(self.faces[0])),
            b: (GeomKind::Surface(self.kinds[1]), forward(self.faces[1])),
        }
    }

    fn too_large(&self) -> OpError {
        degenerate(
            vec![
                forward(self.edge),
                forward(self.faces[0]),
                forward(self.faces[1]),
            ],
            Reason::Blend(BlendReason::TooLarge),
        )
    }

    /// `X` toward one contact, so `u` runs from `0` there to its value at
    /// the other, which a ball reaches turning by `β` about the edge's
    /// direction — `π − φ` between two planes. `x` is the direction from
    /// the ball's centre to each contact.
    fn order(&self, x: [Vec3; 2]) -> (usize, f64) {
        let d = self.d;
        let turn = |from: Vec3, to: Vec3| real::atan2(to.dot(&d.cross(&from)), to.dot(&from));
        if turn(x[0], x[1]) > 0.0 {
            (0, turn(x[0], x[1]))
        } else {
            (1, turn(x[1], x[0]))
        }
    }

    fn ball(&self, traces: [Trace<'_>; 2], radius: f64) -> Result<(Point3, [Vec3; 2]), OpError> {
        ruling_ball(
            &RulingBall {
                origin: self.origin,
                d: self.d,
                traces,
                radius,
                s: self.s,
            },
            self.tol,
        )
        .ok_or_else(|| self.too_large())
    }

    fn round(
        &self,
        axis_origin: Point3,
        x: [Vec3; 2],
        radius: f64,
    ) -> Result<StripeSection, OpError> {
        let (lo, beta) = self.order(x);
        // The cylinder's `Z` is the edge's direction, so `v` is its
        // parameter.
        let frame = Frame::new(axis_origin, self.d, x[lo])?;
        Ok(StripeSection {
            lo,
            beta,
            contact_offset: x.map(|w| axis_origin + w * radius - self.origin),
            section: Section::Round {
                axis_origin,
                radius,
            },
            frame,
            surface: Surface::Cylinder { frame, radius },
            u1: beta,
        })
    }

    fn chamfer_contacts(&self, distance: f64) -> Result<[Vec3; 2], OpError> {
        // Each contact at `distance` from the edge along its face, the
        // way the unit ball's contact lies from it.
        let mut contact_offset = [Vec3::zeros(); 2];
        for (offset, w) in contact_offset.iter_mut().zip(self.unit_contact) {
            let into = UnitVec3::try_new(w, self.tol.angular)
                .ok_or(invariant("a contact off the blended edge"))?;
            *offset = into.into_inner() * distance;
        }
        Ok(contact_offset)
    }

    fn flat(
        &self,
        lo: usize,
        beta: f64,
        contact_offset: [Vec3; 2],
    ) -> Result<StripeSection, OpError> {
        let hi = 1 - lo;
        let chord = contact_offset[hi] - contact_offset[lo];
        let width = chord.norm();
        let across = chord / width;
        // `X` across to the far contact and `Y` the edge's direction,
        // so `v` is its parameter.
        let frame = Frame::new(
            self.origin + contact_offset[lo],
            across.cross(&self.d),
            across,
        )?;
        Ok(StripeSection {
            lo,
            beta,
            contact_offset,
            section: Section::Flat,
            frame,
            surface: Surface::Plane { frame },
            u1: width,
        })
    }

    fn finish(self, made: StripeSection, ruling: bool) -> Stripe {
        let by_u = [made.lo, 1 - made.lo];
        Stripe {
            edge: self.edge,
            start: self.vertices[0],
            end: self.vertices[1],
            d: self.d,
            ruling,
            section: made.section,
            frame: made.frame,
            surface: made.surface,
            beta: made.beta,
            u1: made.u1,
            convex: self.convex,
            lines: by_u.map(|i| Curve::Line {
                origin: self.origin + made.contact_offset[i],
                direction: self.direction,
            }),
            faces: by_u.map(|i| self.faces[i]),
            uses: by_u.map(|i| self.uses[i]),
            tolerance: self.tolerance,
            path: None,
        }
    }
}

/// A table row's cross-section and contacts, before the edge's uses are
/// put in the order of the blend's `u`.
struct StripeSection {
    lo: usize,
    beta: f64,
    contact_offset: [Vec3; 2],
    section: Section,
    frame: Frame,
    surface: Surface,
    u1: f64,
}

/// The two-plane row, on the two offset planes for a fillet and at equal
/// distances along the faces for a chamfer.
fn two_planes(read: &StripeRead, kind: Kind) -> Result<StripeSection, OpError> {
    let [n1, n2] = read.normals;
    let s = read.s;
    match kind {
        Kind::Fillet { radius } => read.round(
            read.origin + read.unit_offset * radius,
            [-s * n1, -s * n2],
            radius,
        ),
        Kind::Chamfer { distance } => {
            let (lo, beta) = read.order([-s * n1, -s * n2]);
            let contact_offset = read.chamfer_contacts(distance)?;
            read.flat(lo, beta, contact_offset)
        }
    }
}

/// The plane-cylinder row along a ruling, with contacts from the two
/// offset traces. A chamfer of this pair remains unsupported.
fn plane_cylinder_stripe(
    read: &StripeRead,
    kind: Kind,
    k: usize,
    axis: &Frame,
    big: f64,
) -> Result<StripeSection, OpError> {
    match kind {
        Kind::Fillet { radius } => {
            let mut traces = [Trace::Line {
                normal: read.normals[1 - k],
            }; 2];
            traces[k] = Trace::Circle {
                normal: read.normals[k],
                axis,
                big,
            };
            let (centre, x) = read.ball(traces, radius)?;
            read.round(centre, x, radius)
        }
        Kind::Chamfer { .. } => Err(read.unsupported()),
    }
}

/// The parallel-cylinder row: the ball at the offset circles' crossing,
/// or the chamfer's contacts at the prescribed chord from the edge.
fn parallel_cylinders(
    read: &StripeRead,
    kind: Kind,
    walls: &[(Frame, f64); 2],
) -> Result<StripeSection, OpError> {
    let [n1, n2] = read.normals;
    let s = read.s;
    match kind {
        Kind::Fillet { radius } => {
            let [(a, big_a), (b, big_b)] = walls;
            let traces = [
                Trace::Circle {
                    normal: n1,
                    axis: a,
                    big: *big_a,
                },
                Trace::Circle {
                    normal: n2,
                    axis: b,
                    big: *big_b,
                },
            ];
            let (centre, x) = read.ball(traces, radius)?;
            read.round(centre, x, radius)
        }
        Kind::Chamfer { distance } => {
            let (lo, beta) = read.order([-s * n1, -s * n2]);
            let mut contact_offset = read.chamfer_contacts(distance)?;
            // On a cylinder's section the contact is where the circle of
            // radius `distance` about the edge meets the wall's circle: the
            // chord, at the angle `asin(distance / 2R)` from the tangent
            // toward the axis (ADR-0036 §2).
            for (offset, (axis, big)) in contact_offset.iter_mut().zip(walls) {
                let tangent = *offset / distance;
                let mut radial = read.origin - axis.origin();
                radial -= read.d * radial.dot(&read.d);
                let sin = distance / (2.0 * big);
                if radial.norm() <= read.tol.linear || sin >= 1.0 - read.tol.angular {
                    return Err(read.too_large());
                }
                let toward_axis = -radial / radial.norm();
                let cos = (1.0 - sin * sin).sqrt();
                *offset = (tangent * cos + toward_axis * sin) * distance;
            }
            read.flat(lo, beta, contact_offset)
        }
    }
}

/// The stripe of one edge: the blend surface — a fillet's cylinder or a
/// chamfer's plane — and its two contact lines decided from the edge's two
/// faces, two planes, a plane and a cylinder along a ruling, or two
/// cylinders with parallel axes along a ruling, its ends not yet.
pub(super) fn stripe(
    m: &Model,
    view: &BodyView,
    edge: EdgeId,
    kind: Kind,
    tol: Tolerance,
) -> Result<Stripe, OpError> {
    let (read, pair) = StripeRead::read(m, view, edge, kind, tol)?;
    let ruling = !matches!(pair, StripePair::Planes);
    let made = match pair {
        StripePair::Planes => two_planes(&read, kind)?,
        StripePair::PlaneCylinder { k, axis, big } => {
            plane_cylinder_stripe(&read, kind, k, &axis, big)?
        }
        StripePair::ParallelCylinders(walls) => parallel_cylinders(&read, kind, &walls)?,
    };
    Ok(read.finish(made, ruling))
}

/// Whether `p` lies on the stripe's band between its contacts: `u` in
/// `[0, u₁]`, widened by `tolerance` — on a fillet's cylinder by the angle
/// it subtends.
pub(super) fn in_band(s: &Stripe, p: Point3, tolerance: f64) -> Result<bool, OpError> {
    Ok(match s.section {
        Section::Round { radius, .. } => {
            let u = s.surface.project(p).map_err(fault_of)?.uv.x;
            let slack = tolerance / radius;
            u <= s.u1 + slack || u >= TAU - slack
        }
        Section::Flat => {
            let u = s.frame.to_local(p).x;
            u >= -tolerance && u <= s.u1 + tolerance
        }
        Section::Walked { .. } => {
            // `u` across the surface is the ball's arc, parametrised by
            // the fraction of it, so the tolerance is read as a fraction
            // of the arc's chord there.
            let projection = s.surface.project(p).map_err(fault_of)?;
            let u = projection.uv.x;
            u >= -tolerance && u <= 1.0 + tolerance
        }
    })
}

/// The `u` of `p`, a point of the stripe's band, in the blend loop's
/// translate: a fillet's just below `0` rather than just below `2π`.
pub(super) fn band_u(s: &Stripe, p: Point3) -> Result<f64, OpError> {
    Ok(match s.section {
        Section::Round { .. } => {
            let u = s.surface.project(p).map_err(fault_of)?.uv.x;
            if u > (s.u1 + TAU) / 2.0 { u - TAU } else { u }
        }
        Section::Flat => s.frame.to_local(p).x,
        Section::Walked { .. } => s.surface.project(p).map_err(fault_of)?.uv.x,
    })
}

/// The section of the stripe `s` by a face across of `surface` from
/// `points[0]` to `points[1]`, each on both, on the stripe's band: a
/// chamfer's chord on a plane; a fillet's conic on a plane and a chamfer's
/// on a cylinder or a cone, the intersector's, exact; a fillet's quartic on
/// a cylinder or a cone, traced and fitted (ADR-0037). `refuse` — the
/// caller's `Unsupported` naming the blend and the face — where no single
/// stretch holds both points within `tol.linear` on the band, or the
/// surface is none of these.
pub(super) fn section_between(
    s: &Stripe,
    surface: &Surface,
    points: [Point3; 2],
    refuse: &dyn Fn() -> OpError,
    tol: Tolerance,
    meter: &mut Meter<'_>,
) -> Result<traced::TracedEnd, OpError> {
    let band = |p: Point3| in_band(s, p, tol.linear);
    let reach = match s.section {
        Section::Round { radius, .. } => 2.0 * radius,
        Section::Flat => s.u1,
        Section::Walked { .. } => return Err(invariant("closed-form stripes in a section")),
    };
    let within = Aabb::of_point(points[0])
        .union(Aabb::of_point(points[1]))
        .inflated(reach);
    let exact = |meter: &mut Meter<'_>| -> Result<traced::TracedEnd, OpError> {
        let cut = intersect_surfaces(&s.surface, surface, &within, tol, meter).map_err(fault_of)?;
        let curves: Vec<Curve> = match cut {
            SurfaceIntersection::Meets { curves, .. } => curves
                .into_iter()
                .filter(|c| c.kind == MeetKind::Crossing)
                .map(|c| c.curve)
                .collect(),
            SurfaceIntersection::Empty | SurfaceIntersection::Coincident => Vec::new(),
        };
        let found = stretch_between(&curves, points, &band, tol.linear)?;
        let (curve, range, lo_first) = found.ok_or_else(refuse)?;
        let ends = if lo_first {
            [range.lo(), range.hi()]
        } else {
            [range.hi(), range.lo()]
        };
        let gaps = [0, 1].map(|k| (points[k] - curve.point(ends[k])).norm());
        Ok(traced::TracedEnd {
            curve,
            range,
            lo_first,
            gaps,
        })
    };
    match (surface, s.section) {
        (Surface::Plane { .. }, Section::Flat) => {
            let (curve, range) = chord(points[0], points[1], tol)?;
            Ok(traced::TracedEnd {
                curve,
                range,
                lo_first: true,
                gaps: [0.0; 2],
            })
        }
        // A plane meets a cylinder or a cone in a conic, which the
        // intersector writes exactly.
        (Surface::Plane { .. }, Section::Round { .. })
        | (Surface::Cylinder { .. } | Surface::Cone { .. }, Section::Flat) => exact(meter),
        (Surface::Cylinder { .. } | Surface::Cone { .. }, Section::Round { .. }) => {
            traced::traced_end(
                [&s.surface, surface],
                points,
                &within,
                &band,
                refuse,
                tol,
                meter,
            )
        }
        (
            Surface::EllipticCylinder { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Nurbs(_),
            Section::Round { .. } | Section::Flat,
        ) => Err(refuse()),
        (_, Section::Walked { .. }) => Err(invariant("closed-form stripes in a section")),
    }
}

/// Two transverse hits on one retained ellipse locate a possible excursion.
/// Only a point clear of the entire planar boundary proves one (ADR-0149).
fn ellipse_obstruction(
    m: &Model,
    domain: &FaceDomain<'_>,
    line: &Curve,
    on_face: &Curve2,
    range: Interval,
    tol: Tolerance,
    meter: &mut Meter<'_>,
) -> Result<Option<EdgeId>, OpError> {
    let mut first = None;
    for &id in domain.edges() {
        meter.tick()?;
        let edge = m.edge(id)?;
        let Some((curve, trim)) = edge.curve() else {
            continue;
        };
        let curve = m.curve(curve)?;
        if !matches!(curve, Curve::Ellipse { .. }) {
            continue;
        }
        let local = Tolerance::new(tol.linear.max(edge.tolerance()), tol.angular);
        let Some(hits) =
            run_over::crossings(line, range, curve, trim, local, meter).map_err(fault_of)?
        else {
            continue;
        };
        let [a, b] = hits.as_slice() else { continue };
        if a.tangent || b.tangent {
            continue;
        }
        let start = a.t.min(b.t);
        let t = a.t.midpoint(b.t);
        if !(start < t && t < a.t.max(b.t)) {
            continue;
        }
        let uv = on_face.point(t);
        if domain.side(uv).0 != Side::Outside {
            continue;
        }
        let p = line.point(t);
        let fit = (domain.surface().point(uv.x, uv.y) - p).norm();
        let scale = line.point(0.0).coords.norm()
            + t.abs()
            + on_face.point(0.0).coords.norm()
            + p.coords.norm()
            + uv.coords.norm();
        let contact = tol.linear + fit + evaluation_guard(scale);
        if clear_of_trims(m, domain, uv, contact, meter)?
            && first.is_none_or(|(old, _)| start < old)
        {
            first = Some((start, id));
        }
    }
    Ok(first.map(|(_, id)| id))
}

/// Allow eight rounded vector operations (projection, affine evaluation
/// and distance), each at the scale of its inputs, before cancellation.
fn evaluation_guard(scale: f64) -> f64 {
    8.0 * arris_math::RELATIVE_ROUNDING * scale
}

/// In a plane UV distances are spatial distances. Reserve the contact
/// error and the largest boundary error, including the junctions where
/// the polygon uses the preceding piece's last point.
fn clear_of_trims(
    m: &Model,
    domain: &FaceDomain<'_>,
    uv: Point2,
    contact: f64,
    meter: &mut Meter<'_>,
) -> Result<bool, OpError> {
    let loops = m.face(domain.face())?.loops();
    if loops.len() != domain.polygons().len() {
        return Ok(false);
    }
    for (boundary, ring) in loops.iter().zip(domain.polygons()) {
        let mut widest = domain.tolerance();
        let mut scale = uv.coords.norm();
        for c in boundary.coedges() {
            meter.tick()?;
            let e = m.edge(c.edge_use().id)?;
            widest = widest
                .max(e.tolerance())
                .max(m.vertex(e.start())?.tolerance())
                .max(m.vertex(e.end())?.tolerance());
            let magnitude = match m.curve2(c.pcurve())? {
                Curve2::Line { origin, .. } => {
                    origin.coords.norm() + e.range().lo().abs().max(e.range().hi().abs())
                }
                Curve2::Circle { frame, radius } => frame.origin().coords.norm() + radius,
                Curve2::Ellipse {
                    frame,
                    major_radius,
                    ..
                } => frame.origin().coords.norm() + major_radius,
                // The polygon's second derivative estimate is sampled here.
                Curve2::Nurbs(_) => return Ok(false),
            };
            scale = scale.max(magnitude);
        }
        let gap = ring.gaps().into_iter().fold(0.0, f64::max);
        let budget =
            contact + 2.0 * widest + ring.chord_deviation() + gap + evaluation_guard(scale);
        if !budget.is_finite() {
            return Ok(false);
        }
        for (i, (a, b)) in ring.segments().enumerate() {
            if i % RUN == 0 {
                meter.tick()?;
            }
            let distance = distance_to_segment(uv, a, b);
            if !distance.is_finite() || distance <= budget {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// A contact that leaves its face through a rim or a convex edge.
pub(super) enum Leaves {
    RunOver(usize, Box<RunOver>),
    Cap(Box<CapTransfer>),
}

/// The contact lines of `s` between their parameters at its two ends,
/// `t[end][contact]`, each checked against its face. One contact may cross
/// a coplanar cap partition (ADR-0132) or run over a convex edge (ADR-0071).
/// Other crossings are refused naming the first edge crossed when found.
pub(super) fn contacts(
    env: &Env<'_>,
    s: &Stripe,
    t: [[f64; 2]; 2],
    ends: &[EndKind; 2],
    meter: &mut Meter<'_>,
) -> Result<([Contact; 2], Option<Leaves>), OpError> {
    meter.tick()?;
    let (m, tol, samples) = (env.m, env.tol, env.samples);
    let e = forward(s.edge);
    let mut contacts: Vec<Contact> = Vec::with_capacity(2);
    let mut leaves = None;
    let spans = [0, 1].map(|k| (t[0][k], t[1][k]));
    for (k, ((&face, line), &(lo, hi))) in s.faces.iter().zip(&s.lines).zip(&spans).enumerate() {
        let too_large = || degenerate(vec![e, forward(face)], Reason::Blend(BlendReason::TooLarge));
        if hi - lo <= s.tolerance {
            return Err(too_large());
        }
        let range = Interval::new(lo, hi).map_err(|_| too_large())?;
        let surface = m.surface(m.face(face)?.surface())?;
        let line_tol = Tolerance::new(s.tolerance, tol.angular);
        let on_face = pcurve_on(line, range, surface, line_tol, meter).map_err(fault_of)?;
        // On a cylinder, in the translate of the face's own loop: by whole
        // turns to the `u` of the blended edge's pcurve there.
        let on_face = match surface {
            Surface::Cylinder { .. } => {
                let edge_u = m.curve2(s.uses[k].pcurve)?.point(range.midpoint()).x;
                placed(on_face, range.lo(), edge_u, surface.period()[0])
            }
            Surface::Plane { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Nurbs(_) => on_face,
        };
        let domain = FaceDomain::of(m, face, m.face(face)?.tolerance())?;
        if !fit_in_domain(m, &domain, &on_face, range, Side::Inside, samples, None)? {
            let axis = match s.section {
                Section::Round { axis_origin, .. } => Some(Curve::Line {
                    origin: axis_origin,
                    direction: UnitVec3::new_normalize(s.d),
                }),
                Section::Flat | Section::Walked { .. } => None,
            };
            let leaving = axis.as_ref().map(|centres| Leaving {
                blended: s.edge,
                face,
                other: s.faces[1 - k],
                contact: line,
                range,
                centres,
                tolerance: s.tolerance,
            });
            if leaves.is_some() {
                return Err(run_over::refusal(env, leaving.as_ref(), too_large(), meter));
            }
            leaves = Some(match transfer(env, s, k, range, ends, meter)? {
                Some(cap) => Leaves::Cap(Box::new(cap)),
                None => Leaves::RunOver(
                    k,
                    Box::new(run_over::run(env, leaving.as_ref(), too_large(), meter)?),
                ),
            });
        } else if s.convex
            && matches!(s.section, Section::Round { .. })
            && matches!(surface, Surface::Plane { .. })
            && let Some(id) =
                ellipse_obstruction(m, &domain, line, &on_face, range, line_tol, meter)?
        {
            return Err(run_over::crossed(s.edge, id));
        }
        let u = if k == 0 { 0.0 } else { s.u1 };
        let on_blend = pcurve_on(line, range, &s.surface, line_tol, meter).map_err(fault_of)?;
        let on_blend = s.place(on_blend, range.lo(), u);
        contacts.push(Contact {
            face,
            line: line.clone(),
            range,
            on_face,
            on_blend,
            tolerance: s.tolerance,
        });
    }
    let contacts = contacts
        .try_into()
        .map_err(|_| invariant("two contacts of the blend"))?;
    Ok((contacts, leaves))
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::Precision;
    use proptest::prelude::*;

    #[test]
    fn retained_ellipse_excursion_respects_charts_ends_and_tolerance() {
        use arris_geom::{Profile, ProfileLoop};
        use arris_math::Control;
        for (x, major) in [
            (Vec3::x(), Vec2::new(2., 0.)),
            (Vec3::y(), Vec2::new(0., -2.)),
        ] {
            let profile = Profile {
                plane: Frame::new(Point3::origin(), Vec3::z(), x).unwrap(),
                outer: ProfileLoop::Circle {
                    center: Point2::origin(),
                    radius: 5.,
                },
                holes: vec![ProfileLoop::Ellipse {
                    center: Point2::origin(),
                    major,
                    minor_radius: 1.,
                }],
            };
            let mut m = Model::default();
            let (body, _) = crate::planar_face(&mut m, &profile, &Control::NONE).unwrap();
            let face = m.faces(body).unwrap()[0].id;
            let domain = FaceDomain::of(&m, face, tol().linear).unwrap();
            let blocked = |y, lo, hi, linear| {
                let mut meter = Meter::new(&Control::NONE);
                let line = Curve::Line {
                    origin: Point3::new(0., y, 0.),
                    direction: Vec3::x_axis(),
                };
                let range = Interval::new(lo, hi).unwrap();
                let tolerance = Tolerance::new(linear, tol().angular);
                let uv = pcurve_on(&line, range, domain.surface(), tolerance, &mut meter).unwrap();
                ellipse_obstruction(&m, &domain, &line, &uv, range, tolerance, &mut meter)
                    .unwrap()
                    .is_some()
            };
            let narrow = tol().linear;
            assert!(blocked(0., -4., 4., narrow));
            // The roots at ±2 are trimmed away or reached only at the end.
            assert!(!blocked(0., -4., -3., narrow));
            assert!(!blocked(0., -4., -2., narrow));
            assert!(!blocked(1.0_f64.next_down(), -4., 4., narrow));
            assert!(blocked(1. - 20. * narrow, -4., 4., narrow));
            assert!(!blocked(1. - 20. * narrow, -4., 4., 30. * narrow));
        }
    }

    fn tol() -> Tolerance {
        Precision::DEFAULT.tolerance()
    }

    fn circle<'a>(axis: &'a Frame, big: f64, normal: Vec3) -> Trace<'a> {
        Trace::Circle { normal, axis, big }
    }

    /// Two cylinders about the lines through `pa` and `pb` along `d`, meeting
    /// on the ruling through `edge`, which must sit level with both.
    #[allow(clippy::too_many_arguments)]
    fn two_circles(
        pa: Point3,
        pb: Point3,
        d: Vec3,
        edge: Point3,
        ra: f64,
        rb: f64,
        r: f64,
        s: f64,
    ) -> Option<(Point3, [Vec3; 2])> {
        let fa = Frame::new(pa, d, (pb - pa).cross(&d)).unwrap();
        let fb = Frame::new(pb, d, (pb - pa).cross(&d)).unwrap();
        let (na, nb) = ((edge - pa) / ra, (edge - pb) / rb);
        ruling_ball(
            &RulingBall {
                origin: edge,
                d,
                traces: [circle(&fa, ra, na), circle(&fb, rb, nb)],
                radius: r,
                s,
            },
            tol(),
        )
    }

    /// The ogive bar's fillet: arcs of radius 2 about (4, ±1), meeting at
    /// (4 + √3, 0), convex; centre at (4 + √((2 − r)² − 1), 0).
    #[test]
    fn ogive_centre_is_the_closed_form() {
        let r = 0.2;
        let (centre, x) = two_circles(
            Point3::new(4.0, 1.0, 0.0),
            Point3::new(4.0, -1.0, 0.0),
            Vec3::z(),
            Point3::new(4.0 + 3f64.sqrt(), 0.0, 0.5),
            2.0,
            2.0,
            r,
            -1.0,
        )
        .unwrap();
        let want = Point3::new(4.0 + ((2.0 - r) * (2.0 - r) - 1.0).sqrt(), 0.0, 0.5);
        assert!((centre - want).norm() < 1e-12, "{centre:?}");
        // Each contact is the foot of the centre on its wall.
        for (dir, p) in x
            .iter()
            .zip([Point3::new(4.0, 1.0, 0.5), Point3::new(4.0, -1.0, 0.5)])
        {
            let foot = centre + dir * r;
            assert!(((foot - p).norm() - 2.0).abs() < 1e-12);
        }
    }

    /// The figure eight's waist: discs of radius 1 about (0, 0) and
    /// (1.5, 0), concave; centre at (0.75, √((1 + r)² − 0.75²)).
    #[test]
    fn waist_centre_is_the_closed_form() {
        let r = 0.2;
        let (centre, _) = two_circles(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.5, 0.0, 0.0),
            Vec3::z(),
            Point3::new(0.75, (1.0f64 - 0.75 * 0.75).sqrt(), 0.5),
            1.0,
            1.0,
            r,
            1.0,
        )
        .unwrap();
        let want = Point3::new(0.75, ((1.0 + r) * (1.0 + r) - 0.75 * 0.75).sqrt(), 0.5);
        assert!((centre - want).norm() < 1e-12, "{centre:?}");
    }

    /// A ball too large for the ogive's corner (`R − r` below the distance
    /// the offsets need to cross) is refused, not clamped.
    #[test]
    fn offsets_that_do_not_cross_give_none() {
        let ball = two_circles(
            Point3::new(4.0, 1.0, 0.0),
            Point3::new(4.0, -1.0, 0.0),
            Vec3::z(),
            Point3::new(4.0 + 3f64.sqrt(), 0.0, 0.5),
            2.0,
            2.0,
            1.2, // offsets of radius 0.8 about axes 2 apart
            -1.0,
        );
        assert!(ball.is_none());
        let eaten = two_circles(
            Point3::new(4.0, 1.0, 0.0),
            Point3::new(4.0, -1.0, 0.0),
            Vec3::z(),
            Point3::new(4.0 + 3f64.sqrt(), 0.0, 0.5),
            2.0,
            2.0,
            2.5, // a circle offset to no radius
            -1.0,
        );
        assert!(eaten.is_none());
    }

    proptest! {
        /// Random parallel pairs in random poses: the centre is `r` from
        /// both walls, each contact is the foot of the centre on its wall,
        /// and the centre is on the edge's side of the axes' line.
        #[test]
        fn centre_is_r_from_both_walls(
            (az, el) in (0.0..TAU, -1.4f64..1.4),
            ra in 0.5f64..4.0,
            rb in 0.5f64..4.0,
            gap_frac in 0.2f64..0.9,
            side in prop::bool::ANY,
            concave in prop::bool::ANY,
            r_frac in 0.01f64..0.3,
            at in (-5.0f64..5.0, -5.0f64..5.0, -5.0f64..5.0),
        ) {
            let d = Vec3::new(real::cos(el) * real::cos(az), real::cos(el) * real::sin(az), real::sin(el));
            let e = d.cross(&Vec3::new(0.3, -0.5, 0.8)).normalize();
            let w = d.cross(&e);
            let pa = Point3::new(at.0, at.1, at.2);
            // The axes closer than the radii sum, farther than their difference.
            let (lo, hi) = ((ra - rb).abs(), ra + rb);
            let gap = lo + (hi - lo) * gap_frac;
            let pb = pa + e * gap;
            let x = (gap * gap + ra * ra - rb * rb) / (2.0 * gap);
            let y = (ra * ra - x * x).max(0.0).sqrt();
            let sign = if side { 1.0 } else { -1.0 };
            let edge = pa + e * x + w * (sign * y) + d * 0.7;
            let s = if concave { 1.0 } else { -1.0 };
            let r = r_frac * ra.min(rb);
            if let Some((centre, dirs)) = two_circles(pa, pb, d, edge, ra, rb, r, s) {
                for (dir, (p, big)) in dirs.iter().zip([(pa, ra), (pb, rb)]) {
                    let p = p + d * 0.7;
                    // The ball's surface touches the wall at the foot.
                    let foot = centre + dir * r;
                    prop_assert!(((foot - p).norm() - big).abs() < 1e-9);
                    let radial = (foot - p) / big;
                    prop_assert!((centre - foot).dot(&radial).abs() > r - 1e-9);
                }
                prop_assert!((centre - edge).dot(&d).abs() < 1e-9);
                prop_assert!((centre - pa).dot(&w) * sign >= -1e-9 || y < 1e-6);
            }
        }
    }
}
