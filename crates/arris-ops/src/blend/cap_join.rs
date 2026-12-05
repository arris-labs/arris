//! One convex fillet across a tangent cap split, with cone and wall trims (ADR-0132).

use core::f64::consts::FRAC_PI_2;

use arris_geom::region2::Side;
use arris_geom::{
    Curve, Curve2, FitError, GeomError, SECTION_FIT_DEGREE, SECTION_FIT_FRACTION, Surface,
    fit_curve, pcurve_on,
};
use arris_math::{Frame, Interval, Meter, Point2, Point3, Tolerance, UnitVec3, Vec2, Vec3, real};
use arris_topo::{EdgeId, FaceId, VertexId};

use super::build::Env;
use super::ends::{Trim, beside_at, cut_corner, on_corner_edge};
use super::stripe::{Section, Stripe, on_side_of_face, placed};
use super::{degenerate, invariant};
use crate::error::{BlendReason, OpError, Reason, fault_of};
use crate::rebuild::forward;

/// The two three-edged slivers between the selected line and the cap partition, and
/// the four retained edges cut on each side.
pub(super) struct CapWing {
    pub(super) sliver: FaceId,
    pub(super) arc: EdgeId,
    pub(super) source: EdgeId,
    pub(super) flat_edge: EdgeId,
    pub(super) wall: FaceId,
    pub(super) cone: FaceId,
    pub(super) cap_flank: FaceId,
    pub(super) outer: VertexId,
    pub(super) flank: VertexId,
    pub(super) rim: EdgeId,
    partition: EdgeId,
    cone_wall: EdgeId,
    incline_wall: EdgeId,
}

/// An edge to make and its two pcurves, along the same parameter interval.
pub(super) struct Boundary {
    pub(super) curve: Curve,
    pub(super) range: Interval,
    pub(super) on_face: Curve2,
    pub(super) on_stripe: Curve2,
}

/// A cone branch followed by a wall trim, and their incidences with the old skin.
pub(super) struct CapEnd {
    pub(super) wing: CapWing,
    pub(super) cone_trim: Boundary,
    pub(super) wall_trim: Boundary,
    /// In order: the cap/rim, cone/wall, and wall/inclined incidences, then the
    /// cap contact's crossing of the partition.
    pub(super) points: [Point3; 4],
    pub(super) cuts: [Trim; 4],
    pub(super) v: [f64; 2],
}

/// One stripe with cone trims at both ends and three pieces along the cap contact.
pub(super) struct CapJoin {
    pub(super) sources: [EdgeId; 2],
    pub(super) cap: FaceId,
    pub(super) incline: FaceId,
    pub(super) ends: [CapEnd; 2],
    pub(super) cap_contacts: [Boundary; 3],
    pub(super) incline_contact: Boundary,
    pub(super) surface: Surface,
    pub(super) cap_first: bool,
    pub(super) tolerance: f64,
}

fn surface<'a>(env: &Env<'a>, f: FaceId) -> Result<&'a Surface, OpError> {
    Ok(env.m.surface(env.m.face(f)?.surface())?)
}

fn other_face(env: &Env<'_>, edge: EdgeId, face: FaceId) -> Option<FaceId> {
    let [a, b] = env.view.uses.get(&edge)?.as_slice() else {
        return None;
    };
    if a.face == face && b.face != face {
        Some(b.face)
    } else if b.face == face && a.face != face {
        Some(a.face)
    } else {
        None
    }
}

fn other_vertex(env: &Env<'_>, edge: EdgeId, vertex: VertexId) -> Result<VertexId, OpError> {
    let edge = env.m.edge(edge)?;
    match (edge.start() == vertex, edge.end() == vertex) {
        (true, false) => Ok(edge.end()),
        (false, true) => Ok(edge.start()),
        _ => Err(invariant("the other end of the cap split's open edge")),
    }
}

fn cap_wing(
    env: &Env<'_>,
    source: EdgeId,
    sliver: FaceId,
    vertex: VertexId,
) -> Result<Option<(FaceId, CapWing)>, OpError> {
    let m = env.m;
    let [l] = m.face(sliver)?.loops() else {
        return Ok(None);
    };
    if l.coedges().len() != 3 {
        return Ok(None);
    }
    let outer = other_vertex(env, source, vertex)?;
    let Some(arc) = beside_at(m, sliver, source, vertex)? else {
        return Ok(None);
    };
    if !matches!(
        m.edge(arc)?.curve().map(|(c, _)| m.curve(c)),
        Some(Ok(Curve::Circle { .. }))
    ) {
        return Ok(None);
    }
    let flank = other_vertex(env, arc, vertex)?;
    let Some(cap) = other_face(env, arc, sliver) else {
        return Ok(None);
    };
    let Some(flat_edge) = beside_at(m, sliver, source, outer)? else {
        return Ok(None);
    };
    let flat = m.edge(flat_edge)?;
    if ![flat.start(), flat.end()].contains(&flank) {
        return Ok(None);
    }
    let Some(wall) = other_face(env, flat_edge, sliver) else {
        return Ok(None);
    };
    let Some(cone_wall) = beside_at(m, wall, flat_edge, flank)? else {
        return Ok(None);
    };
    let Some(incline_wall) = beside_at(m, wall, flat_edge, outer)? else {
        return Ok(None);
    };
    let Some(cone) = other_face(env, cone_wall, wall) else {
        return Ok(None);
    };
    let Some(partition) = beside_at(m, cap, arc, flank)? else {
        return Ok(None);
    };
    let Some(cap_flank) = other_face(env, partition, cap) else {
        return Ok(None);
    };
    let Some(rim) = beside_at(m, cone, cone_wall, flank)? else {
        return Ok(None);
    };
    if other_face(env, rim, cone) != Some(cap_flank)
        || !matches!(surface(env, wall)?, Surface::Plane { .. })
        || !matches!(surface(env, cone)?, Surface::Cone { .. })
        || !matches!(
            m.edge(rim)?.curve().map(|(c, _)| m.curve(c)),
            Some(Ok(Curve::Circle { .. }))
        )
    {
        return Ok(None);
    }
    Ok(Some((
        cap,
        CapWing {
            sliver,
            arc,
            source,
            flat_edge,
            wall,
            cone,
            cap_flank,
            outer,
            flank,
            rim,
            partition,
            cone_wall,
            incline_wall,
        },
    )))
}

/// Read just the supported incidence here. Once it matches, a failed geometric
/// bound refuses this join with its own entities.
pub(super) fn cap_join(
    env: &Env<'_>,
    meter: &mut Meter<'_>,
    a: &Stripe,
    b: &Stripe,
    vertex: VertexId,
) -> Result<Option<CapJoin>, OpError> {
    let m = env.m;
    if !(a.convex && b.convex && !a.ruling && !b.ruling)
        || !matches!(
            (a.section, b.section),
            (Section::Round { .. }, Section::Round { .. })
        )
        || env
            .view
            .vertex_edges
            .get(&vertex)
            .is_none_or(|edges| edges.len() != 4)
    {
        return Ok(None);
    }
    let shared = a.faces.map(|face| b.faces.contains(&face));
    let ka = match shared {
        [true, false] => 0,
        [false, true] => 1,
        [true, true] | [false, false] => return Ok(None),
    };
    let incline = a.faces[ka];
    let kb = usize::from(b.faces[1] == incline);
    let (Some((cap, wa)), Some((cap_b, wb))) = (
        cap_wing(env, a.edge, a.faces[1 - ka], vertex)?,
        cap_wing(env, b.edge, b.faces[1 - kb], vertex)?,
    ) else {
        return Ok(None);
    };
    if cap != cap_b
        || wa.wall == wb.wall
        || other_face(env, wa.incline_wall, wa.wall) != Some(incline)
        || other_face(env, wb.incline_wall, wb.wall) != Some(incline)
    {
        return Ok(None);
    }
    let sources = [a.edge, b.edge];
    let refusal = || {
        degenerate(
            vec![forward(a.edge), forward(b.edge), forward(vertex)],
            Reason::Blend(BlendReason::VertexBlend),
        )
    };
    let tolerance = a.tolerance.max(b.tolerance);
    let tol = Tolerance::new(tolerance, env.tol.angular);
    meter.tick()?;
    let c = m.vertex(vertex)?.point();
    let Some(cap_frame) = plane(env, cap)? else {
        return Ok(None);
    };
    let normal = env.view.outward(m, cap, Point2::origin())?;
    for face in [wa.sliver, wb.sliver, wa.cap_flank, wb.cap_flank] {
        let Some(frame) = plane(env, face)? else {
            return Ok(None);
        };
        let face_tol = tol.linear.max(m.face(face)?.tolerance());
        if (env.view.outward(m, face, Point2::origin())? - normal).norm() > tol.angular
            || cap_frame.to_local(frame.origin()).z.abs() > face_tol
        {
            return Err(refusal());
        }
    }
    let cone_a = ConeAtCap::of(surface(env, wa.cone)?, c)?;
    let cone_b = ConeAtCap::of(surface(env, wb.cone)?, c)?;
    if (cone_a.height - cone_b.height).norm() > tol.angular
        || (cone_a.center - cone_b.center).norm() > tol.linear
        || (cone_a.radius - cone_b.radius).abs() > tol.linear
        || (cone_a.taper - cone_b.taper).abs() > tol.angular
    {
        return Err(refusal());
    }
    let v_at = |p| a.frame.to_local(p).z;
    let va = v_at(m.vertex(wa.outer)?.point());
    let vb = v_at(m.vertex(wb.outer)?.point());
    let v0 = v_at(c);
    // Compare both cylinders and both contact rulings in one stripe chart.
    if !(va.min(vb) < v0 - tolerance && va.max(vb) > v0 + tolerance)
        || a.d.cross(&b.d).norm() > tol.angular
        || (a.beta - b.beta).abs() > tol.angular
        || [0, 1].into_iter().any(|k| {
            let ua = if k == ka { a.u1 } else { 0.0 };
            let ub = if k == kb { b.u1 } else { 0.0 };
            [va, vb].into_iter().any(|v| {
                let pa = a.surface.point(ua, v);
                let pb = b.surface.point(ub, b.frame.to_local(pa).z);
                (pa - pb).norm() > tolerance
            })
        })
    {
        return Err(refusal());
    }
    let cap_first = ka == 1;
    let [(low, cone_lo), (high, cone_hi)] = if va < vb {
        [(wa, cone_a), (wb, cone_b)]
    } else {
        [(wb, cone_b), (wa, cone_a)]
    };
    let fit = CapFit {
        env,
        vertex,
        stripe: a,
        cap_normal: cap_frame.z(),
        cap_first,
        tol,
    };
    let ends = [
        fit.end(low, cone_lo, meter)?,
        fit.end(high, cone_hi, meter)?,
    ];
    let [lo, hi] = &ends;
    let cap_u = if cap_first { 0.0 } else { a.u1 };
    let top_u = a.u1 - cap_u;
    let cap_contacts = [
        fit.contact(lo.wing.cap_flank, cap_u, [lo.v[0], lo.v[1]], meter)?,
        fit.contact(cap, cap_u, [lo.v[1], hi.v[1]], meter)?,
        fit.contact(hi.wing.cap_flank, cap_u, [hi.v[1], hi.v[0]], meter)?,
    ];
    let incline_contact = fit.contact(incline, top_u, [lo.v[1], hi.v[1]], meter)?;
    Ok(Some(CapJoin {
        sources,
        cap,
        incline,
        ends,
        cap_contacts,
        incline_contact,
        cap_first,
        surface: a.surface.clone(),
        tolerance,
    }))
}

struct CapFit<'a> {
    env: &'a Env<'a>,
    vertex: VertexId,
    stripe: &'a Stripe,
    cap_normal: UnitVec3,
    cap_first: bool,
    tol: Tolerance,
}

fn plane(env: &Env<'_>, face: FaceId) -> Result<Option<Frame>, OpError> {
    Ok(if let Surface::Plane { frame } = *surface(env, face)? {
        Some(frame)
    } else {
        None
    })
}

/// The cone's section at the split, invariant under rotation or translation
/// of its chart, and its direction toward the apex.
struct ConeAtCap {
    center: Point3,
    height: Vec3,
    radius: f64,
    taper: f64,
}

impl ConeAtCap {
    fn of(surface: &Surface, split: Point3) -> Result<Self, OpError> {
        let Surface::Cone {
            frame,
            radius,
            half_angle,
        } = *surface
        else {
            return Err(invariant("the cap split's cone"));
        };
        let axis = frame.z().into_inner();
        let z = (split - frame.origin()).dot(&axis);
        let slope = real::tan(half_angle);
        Ok(Self {
            center: frame.origin() + z * axis,
            height: -slope.signum() * axis,
            radius: radius + z * slope,
            taper: slope.abs(),
        })
    }
}

/// The section measured from the cap, about the common tangent at the split.
struct ConeBand {
    radius: f64,
    cone_radius: f64,
    taper: f64,
    x_center: f64,
}

impl ConeBand {
    fn radicand(&self, angle: f64) -> f64 {
        let (sin, cos) = real::sin_cos(angle);
        let x = self.x_center + self.radius * sin;
        let rho = self.cone_radius - self.taper * self.radius * (1.0 - cos);
        (rho - x) * (rho + x)
    }

    /// The radicand decreases in the certified band. Bisect its unique
    /// intersection with the wall's squared ordinate to angular precision.
    fn cross_wall(
        &self,
        wall: f64,
        beta: f64,
        tolerance: Tolerance,
        meter: &mut Meter<'_>,
    ) -> Result<Option<f64>, OpError> {
        if wall <= tolerance.linear
            || self.radicand(0.0) <= real::powi(wall + tolerance.linear, 2)
            || self.radicand(beta) >= real::powi(wall - tolerance.linear, 2)
        {
            return Ok(None);
        }
        let (mut lo, mut hi) = (0.0, beta);
        for _ in 0..f64::MANTISSA_DIGITS {
            meter.tick()?;
            let mid = lo + (hi - lo) * 0.5;
            if hi - lo <= tolerance.angular {
                return Ok(Some(mid));
            }
            if self.radicand(mid) > wall * wall {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok(None)
    }
}

impl CapFit<'_> {
    fn to_u(&self, angle_from_cap: f64) -> f64 {
        if self.cap_first {
            angle_from_cap
        } else {
            self.stripe.u1 - angle_from_cap
        }
    }

    fn refuse(&self, face: FaceId) -> OpError {
        degenerate(
            vec![
                forward(self.stripe.edge),
                forward(self.vertex),
                forward(face),
            ],
            Reason::Blend(BlendReason::TooLarge),
        )
    }

    fn end(
        &self,
        wing: CapWing,
        cone: ConeAtCap,
        meter: &mut Meter<'_>,
    ) -> Result<CapEnd, OpError> {
        let env = self.env;
        let m = env.m;
        let s = self.stripe;
        let tol = self.tol;
        let wall_frame = plane(env, wing.wall)?.ok_or(invariant("the cap split's wall"))?;
        let Section::Round { radius, .. } = s.section else {
            return Err(invariant("the cap split's round stripe"));
        };
        let fail = || self.refuse(wing.cone);
        let split = m.vertex(self.vertex)?.point();
        let ConeAtCap {
            center,
            height,
            radius: cone_radius,
            taper,
        } = cone;
        let radial = UnitVec3::try_new(split - center, tol.linear)
            .ok_or_else(fail)?
            .into_inner();
        let v0 = s.frame.to_local(center).z;
        let wall = s.frame.to_local(m.vertex(wing.outer)?.point()).z;
        let wing_side = (wall - v0).signum();
        let cap_u = self.to_u(0.0);
        let cap_eval = s.surface.eval(cap_u, v0);
        let cap_turn = cap_eval.du / radius * if self.cap_first { 1.0 } else { -1.0 };
        let cap_radial = (cap_eval.point - (s.frame.origin() + v0 * s.d)) / radius;
        let offset = cap_eval.point - center;
        let x_center = offset.dot(&radial);
        let beta = s.beta;
        if s.d.dot(&height).abs() > tol.angular
            || (s.d.cross(&wall_frame.z().into_inner())).norm() > tol.angular
            || self.cap_normal.cross(&height).norm() > tol.angular
            || (cap_turn - radial).norm() > tol.angular
            || (cap_radial + height).norm() > tol.angular
            || (offset - x_center * radial).norm() > tol.linear
            || ((split - center).norm() - cone_radius).abs() > tol.linear
            || (v0 - s.frame.to_local(split).z).abs() > tol.linear
            || x_center <= tol.linear
            || beta <= tol.angular
            || beta >= FRAC_PI_2
            || cone_radius - taper * radius * (1.0 - real::cos(beta)) <= tol.linear
        {
            return Err(fail());
        }
        let band = ConeBand {
            radius,
            cone_radius,
            taper,
            x_center,
        };
        let angle_wall = band
            .cross_wall((wall - v0).abs(), beta, tol, meter)?
            .ok_or_else(fail)?;
        let u_wall = self.to_u(angle_wall);
        let u_incline = self.to_u(beta);
        let cone_v = |u| v0 + wing_side * band.radicand(self.to_u(u)).sqrt();
        let rim_v = cone_v(cap_u);
        let rim_point = s.surface.point(cap_u, rim_v);
        let wall_point = s.surface.point(u_wall, wall);
        let incline_point = s.surface.point(u_incline, wall);
        let partition_point = s.surface.point(cap_u, wall);
        let cuts = [
            self.cut(&wing, wing.rim, wing.flank, rim_point)?,
            self.cut(&wing, wing.cone_wall, wing.flank, wall_point)?,
            self.cut(&wing, wing.incline_wall, wing.outer, incline_point)?,
            self.cut(&wing, wing.partition, wing.flank, partition_point)?,
        ];
        let cone_range = Interval::new(cap_u.min(u_wall), cap_u.max(u_wall)).map_err(|_| fail())?;
        let cone_point = |u| s.surface.point(u, cone_v(u));
        let cone_curve = fit_curve(
            cone_point,
            cone_range,
            SECTION_FIT_DEGREE,
            |u, p| (p - cone_point(u)).norm(),
            tol.linear * SECTION_FIT_FRACTION,
            meter,
        )
        .map_err(|err| fit_error(err, &fail))?;
        let cone_curve = Curve::Nurbs(cone_curve);
        let rim_use = env
            .view
            .uses
            .get(&wing.rim)
            .into_iter()
            .flatten()
            .find(|u| u.face == wing.cone)
            .ok_or(invariant("the cone's use of the cap rim"))?;
        let cone_surface = surface(env, wing.cone)?;
        let anchor = m.curve2(rim_use.pcurve)?.point(cuts[0].t).x;
        let on_cone = placed(
            pcurve_on(&cone_curve, cone_range, cone_surface, tol, meter)
                .map_err(|error| pcurve_error(error, &fail))?,
            cap_u,
            anchor,
            cone_surface.period()[0],
        );
        let on_stripe = s.place(
            pcurve_on(&cone_curve, cone_range, &s.surface, tol, meter)
                .map_err(|error| pcurve_error(error, &fail))?,
            cap_u,
            cap_u,
        );
        let cone_trim = Boundary {
            curve: cone_curve,
            range: cone_range,
            on_face: on_cone,
            on_stripe,
        };
        self.check(wing.cone, &cone_trim, meter)?;

        let wall_range =
            Interval::new(u_wall.min(u_incline), u_wall.max(u_incline)).map_err(|_| fail())?;
        let wall_curve = Curve::Circle {
            frame: Frame::new(s.frame.origin() + wall * s.d, s.d, s.frame.x().into_inner())?,
            radius,
        };
        let on_face = pcurve_on(
            &wall_curve,
            wall_range,
            surface(env, wing.wall)?,
            tol,
            meter,
        )
        .map_err(|error| pcurve_error(error, &|| self.refuse(wing.wall)))?;
        let wall_trim = Boundary {
            curve: wall_curve,
            range: wall_range,
            on_face,
            on_stripe: Curve2::Line {
                origin: Point2::new(0.0, wall),
                direction: Vec2::x_axis(),
            },
        };
        self.check(wing.wall, &wall_trim, meter)?;
        Ok(CapEnd {
            wing,
            cone_trim,
            wall_trim,
            cuts,
            points: [rim_point, wall_point, incline_point, partition_point],
            v: [rim_v, wall],
        })
    }

    fn cut(
        &self,
        w: &CapWing,
        edge: EdgeId,
        from: VertexId,
        point: Point3,
    ) -> Result<Trim, OpError> {
        let m = self.env.m;
        if !on_corner_edge(m, edge, point)? {
            return Err(degenerate(
                vec![forward(w.source), forward(edge), forward(from)],
                Reason::Blend(BlendReason::VertexBlend),
            ));
        }
        cut_corner(m, w.source, edge, from, point)
    }

    fn contact(
        &self,
        face: FaceId,
        u: f64,
        [lo, hi]: [f64; 2],
        meter: &mut Meter<'_>,
    ) -> Result<Boundary, OpError> {
        if hi - lo <= self.tol.linear {
            return Err(self.refuse(face));
        }
        let range = Interval::new(lo, hi).map_err(|_| self.refuse(face))?;
        let curve = Curve::Line {
            origin: self.stripe.surface.point(u, 0.0),
            direction: self.stripe.frame.z(),
        };
        let on_face = pcurve_on(&curve, range, surface(self.env, face)?, self.tol, meter)
            .map_err(|error| pcurve_error(error, &|| self.refuse(face)))?;
        let on_stripe = Curve2::Line {
            origin: Point2::new(u, 0.0),
            direction: Vec2::y_axis(),
        };
        let contact = Boundary {
            curve,
            range,
            on_face,
            on_stripe,
        };
        self.check(face, &contact, meter)?;
        Ok(contact)
    }

    fn check(&self, face: FaceId, trim: &Boundary, meter: &mut Meter<'_>) -> Result<(), OpError> {
        meter.tick()?;
        let env = self.env;
        if !on_side_of_face(
            env.m,
            face,
            &trim.on_face,
            trim.range,
            Side::Inside,
            env.samples,
        )? {
            return Err(self.refuse(face));
        }
        let face_surface = surface(env, face)?;
        let check = |surface: &Surface, pcurve: &Curve2, t| {
            let uv = pcurve.point(t);
            (surface.point(uv.x, uv.y) - trim.curve.point(t)).norm() <= self.tol.linear
        };
        for t in trim.range.samples(env.samples) {
            if !check(face_surface, &trim.on_face, t)
                || !check(&self.stripe.surface, &trim.on_stripe, t)
            {
                return Err(self.refuse(face));
            }
        }
        Ok(())
    }
}

fn fit_error(error: FitError, refuse: &dyn Fn() -> OpError) -> OpError {
    match error {
        FitError::Interrupted(stop) => stop.into(),
        FitError::Degenerate(_)
        | FitError::InvalidTolerance(_)
        | FitError::NonFinite { .. }
        | FitError::Diverged { .. } => refuse(),
    }
}

fn pcurve_error(error: GeomError, refuse: &dyn Fn() -> OpError) -> OpError {
    match error {
        GeomError::Fit(error) => fit_error(error, refuse),
        GeomError::NotOnSurface { .. }
        | GeomError::ThroughSingularity { .. }
        | GeomError::Ambiguous { .. }
        | GeomError::AmbiguousUv { .. } => refuse(),
        GeomError::Interrupted(_)
        | GeomError::Unsupported { .. }
        | GeomError::Degenerate { .. }
        | GeomError::InvalidTolerance(_)
        | GeomError::DegenerateSection { .. }
        | GeomError::OffsetFolds { .. } => fault_of(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::{Control, Precision};
    use core::f64::consts::{FRAC_PI_4, FRAC_PI_8};

    #[test]
    fn wing_wall_bisection_stops_at_its_iteration_limit() {
        // The pinned wing fixture's unique, interior crossing. Demand a
        // bracket narrower than floating-point resolution at that angle.
        let radius = 0.443;
        let band = ConeBand {
            radius,
            cone_radius: 7.0,
            taper: 0.091,
            x_center: 7.0 - radius * real::tan(FRAC_PI_8),
        };
        let mut tolerance = Precision::DEFAULT.tolerance();
        let mut meter = Meter::new(&Control::NONE);
        let angle = band
            .cross_wall(0.583, FRAC_PI_4, tolerance, &mut meter)
            .unwrap()
            .unwrap();
        assert!((angle - 0.36122646772336).abs() <= tolerance.angular);

        tolerance.angular = f64::MIN_POSITIVE;
        let mut meter = Meter::new(&Control::NONE);
        assert_eq!(
            band.cross_wall(0.583, FRAC_PI_4, tolerance, &mut meter)
                .unwrap(),
            None
        );
        assert_eq!(meter.steps(), u64::from(f64::MANTISSA_DIGITS));
    }
}
