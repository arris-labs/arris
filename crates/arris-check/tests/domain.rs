//! `FaceDomain` on periodic surfaces (`docs/ARCHITECTURE.md` §The
//! checker): the translate of the domain a face's loops are written in
//! changes nothing about the side a point is on.

use arris_math::real;
use core::f64::consts::TAU;

use arris_check::domain::{FaceDomain, band};
use arris_check::flux::face_flux;
use arris_check::{Level, check};
use arris_debug::prop::finite_f64;
use arris_debug::unmetered::face_surface_properties;
use arris_geom::region2::{Side, point_side};
use arris_geom::{Curve, Curve2, Surface};
use arris_math::{Frame, Interval, Point2, Point3, Vec2, Vec3};
use arris_topo::entity::{
    Body as BodyEntity, BodyKind, Coedge, Edge, EdgeGeometry, Face, Loop, Shell, Vertex,
};
use arris_topo::{Body, Face as FaceUse, FaceId, Model, NotFound, Orientation, Shell as ShellUse};
use proptest::prelude::*;

const MAJOR: f64 = 5.0;
const MINOR: f64 = 2.0;

/// The patch `[u0, u0 + du] × [v0, v0 + dv]` of a cylinder of radius
/// `MINOR` about the z axis, or of the torus of radii `MAJOR` and `MINOR`
/// about it, as a face bounded by its four iso-curves: two circles and
/// two rulings on the cylinder, four circles on the torus. Each edge runs
/// over its range in the first translate. Each pcurve adds its own shift.
fn patch(m: &mut Model, torus: bool, [u0, du, v0, dv]: [f64; 4], shifts: [Vec2; 4]) -> FaceId {
    let tol = m.precision().default_tolerance;
    let frame = Frame::world();
    let surface = if torus {
        Surface::Torus {
            frame,
            major_radius: MAJOR,
            minor_radius: MINOR,
        }
    } else {
        Surface::Cylinder {
            frame,
            radius: MINOR,
        }
    };
    let (u1, v1) = (u0 + du, v0 + dv);
    let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
        .map(|(u, v)| m.raw().add_vertex(Vertex::new(surface.point(u, v), tol)));
    // The iso-curve along `u` at `v`: a circle whose parameter is `u`.
    let along_u = |v: f64| {
        let (rho, z) = if torus {
            (MAJOR + MINOR * real::cos(v), MINOR * real::sin(v))
        } else {
            (MINOR, v)
        };
        Curve::Circle {
            frame: Frame::world().with_origin(Point3::new(0.0, 0.0, z)),
            radius: rho,
        }
    };
    // The iso-curve along `v` at `u`, whose parameter is `v`: a ruling on
    // the cylinder, the circle of the tube's section on the torus.
    let along_v = |u: f64| {
        let radial = Vec3::new(real::cos(u), real::sin(u), 0.0);
        if torus {
            Curve::Circle {
                frame: Frame::new(
                    Point3::origin() + MAJOR * radial,
                    radial.cross(&Vec3::z()),
                    radial,
                )
                .unwrap(),
                radius: MINOR,
            }
        } else {
            Curve::Line {
                origin: Point3::origin() + MINOR * radial,
                direction: Vec3::z_axis(),
            }
        }
    };
    let edge = |m: &mut Model, curve: Curve, lo: f64, hi: f64, from, to| {
        let curve = m.add_curve(curve);
        let range = Interval::new(lo, hi).unwrap();
        m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            from,
            to,
            tol,
        ))
    };
    let bottom = edge(m, along_u(v0), u0, u1, corners[0], corners[1]);
    let right = edge(m, along_v(u1), v0, v1, corners[1], corners[2]);
    let top = edge(m, along_u(v1), u0, u1, corners[3], corners[2]);
    let left = edge(m, along_v(u0), v0, v1, corners[0], corners[3]);
    let line = |m: &mut Model, origin: Point2, u_wise: bool, shift: Vec2| {
        m.add_curve2(Curve2::Line {
            origin: origin + shift,
            direction: if u_wise {
                Vec2::x_axis()
            } else {
                Vec2::y_axis()
            },
        })
    };
    let coedges = vec![
        Coedge::new(
            bottom,
            Orientation::Forward,
            line(m, Point2::new(0.0, v0), true, shifts[0]),
        ),
        Coedge::new(
            right,
            Orientation::Forward,
            line(m, Point2::new(u1, 0.0), false, shifts[1]),
        ),
        Coedge::new(
            top,
            Orientation::Reversed,
            line(m, Point2::new(0.0, v1), true, shifts[2]),
        ),
        Coedge::new(
            left,
            Orientation::Reversed,
            line(m, Point2::new(u0, 0.0), false, shifts[3]),
        ),
    ];
    let surface = m.add_surface(surface);
    m.raw()
        .add_face(Face::new(surface, vec![Loop::new(coedges)], tol))
}

arris_debug::prop_shards! {
    /// A point inside a patch written in the first translate is inside the
    /// same patch translated by whole periods in `u`, in `v` on the
    /// torus, or both; `side` returns the shift that takes it into the loops'
    /// translate, and the loops wind around it either way.
    a_face_translated_by_periods_answers_alike [shard_0 shard_1 shard_2 shard_3]
        ((torus, u0, du, v0, dv, s, t, ku, kv)) = (
            any::<bool>(),
            finite_f64(0.0..=TAU),
            finite_f64(0.1..=3.0),
            finite_f64(-3.0..=3.0),
            finite_f64(0.1..=3.0),
            finite_f64(0.05..=0.95),
            finite_f64(0.05..=0.95),
            -8i32..=8,
            -8i32..=8,
        ) => {
            let tolerance = Model::default().precision().parametric_tolerance;
            let rect = [u0, du, v0, dv];
            let uv = Point2::new(u0 + s * du, v0 + t * dv);
            // A cylinder has no period in `v`.
            let along = Vec2::new(
                f64::from(ku) * TAU,
                if torus { f64::from(kv) * TAU } else { 0.0 },
            );
            let fail = |e: NotFound| TestCaseError::fail(e.to_string());
            let mut first = Model::default();
            let face = patch(&mut first, torus, rect, [Vec2::zeros(); 4]);
            let a = FaceDomain::of(&first, face, tolerance).map_err(fail)?;
            let mut moved = Model::default();
            let moved_face = patch(&mut moved, torus, rect, [along; 4]);
            let b = FaceDomain::of(&moved, moved_face, tolerance).map_err(fail)?;
            prop_assert_eq!(a.side(uv), (Side::Inside, Vec2::zeros()), "{:?}", rect);
            prop_assert_eq!(b.side(uv), (Side::Inside, along), "{:?} translated by {:?}", rect, along);
            prop_assert!(a.winds_around(uv) && b.winds_around(uv), "{:?}", rect);
            Ok(())
        }
}

/// A walk over every segment in every translate within the property
/// generator's range, independent of the domain's index and box.
fn walk(d: &FaceDomain, uv: Point2) -> (Side, Vec2) {
    let near = band(d.surface(), uv, d.tolerance());
    let periods = d.surface().period();
    let shifts = |period: Option<f64>| {
        [0, 1, -1, 2, -2, 3, -3, 4, -4]
            .into_iter()
            .take(if period.is_some() { 9 } else { 1 })
            .map(move |k| f64::from(k) * period.unwrap_or(0.0))
    };
    let mut best = (Side::Outside, Vec2::zeros());
    for du in shifts(periods[0]) {
        for dv in shifts(periods[1]) {
            let shift = Vec2::new(du, dv);
            match point_side(d.polygons(), uv + shift, near) {
                Side::Inside => return (Side::Inside, shift),
                Side::Boundary => {
                    if best.0 == Side::Outside {
                        best = (Side::Boundary, shift);
                    }
                }
                Side::Outside => {}
            }
        }
    }
    best
}

arris_debug::prop_shards! {
    /// `FaceDomain::side`, which reads an index, answers as the walk over
    /// every segment: a cylinder or torus patch written in any translate,
    /// at points across and around its (u, v) box and on its loops'
    /// vertices (docs/ARCHITECTURE.md §The checker).
    the_indexed_side_is_the_walk [shard_0 shard_1 shard_2 shard_3]
        ((torus, u0, du, v0, dv, ku, kv, spots)) = (
            any::<bool>(),
            finite_f64(0.0..=TAU),
            finite_f64(0.1..=3.0),
            finite_f64(-3.0..=3.0),
            finite_f64(0.1..=3.0),
            -3i32..=3,
            -3i32..=3,
            proptest::collection::vec((finite_f64(-0.2..=1.2), finite_f64(-0.2..=1.2)), 16),
        ) => {
            let tolerance = Model::default().precision().parametric_tolerance;
            let mut m = Model::default();
            let along = Vec2::new(
                f64::from(ku) * TAU,
                if torus { f64::from(kv) * TAU } else { 0.0 },
            );
            let face = patch(&mut m, torus, [u0, du, v0, dv], [along; 4]);
            let d = FaceDomain::of(&m, face, tolerance)
                .map_err(|e| TestCaseError::fail(e.to_string()))?;
            let mut points: Vec<Point2> = spots
                .iter()
                .map(|&(s, t)| Point2::new(u0 + s * du, v0 + t * dv))
                .collect();
            points.extend(
                d.polygons()
                    .iter()
                    .flat_map(|p| p.points().iter().copied())
                    .step_by(7),
            );
            for uv in points {
                prop_assert_eq!(d.side(uv), walk(&d, uv), "{:?}", uv);
            }
            Ok(())
        }
}

#[test]
fn translated_torus_trim_keeps_its_boundary_band_on_both_axes() {
    let mut m = Model::default();
    let tolerance = m.precision().parametric_tolerance;
    let along = Vec2::new(-7.0 * TAU, 9.0 * TAU);
    let face = patch(&mut m, true, [0.0, 4.0, 0.0, 4.0], [along; 4]);
    let domain = FaceDomain::of(&m, face, tolerance).unwrap();
    for seam in [Point2::new(0.0, 2.0), Point2::new(2.0, 0.0)] {
        let near = band(domain.surface(), seam, tolerance);
        let inward = if seam.x == 0.0 { Vec2::x() } else { Vec2::y() };
        assert_eq!(domain.side(seam), (Side::Boundary, along));
        let near_inside = seam + inward * (0.5 * near);
        assert_eq!(domain.side(near_inside), (Side::Boundary, along));
        assert!(domain.winds_around(near_inside));
        let near_outside = seam - inward * (0.5 * near);
        assert_eq!(domain.side(near_outside), (Side::Boundary, along));
        assert!(!domain.winds_around(near_outside));
        assert_eq!(
            domain.side(seam + inward * (2.0 * near)),
            (Side::Inside, along)
        );
        assert_eq!(domain.side(seam - inward * (2.0 * near)).0, Side::Outside);
    }
}

#[test]
fn torus_area_is_independent_of_coedge_period_shifts() {
    let (du, dv) = (0.5, 0.5);
    // ∬ r(R + r cos v) du dv over [0, du] × [0, dv].
    let expected = du * MINOR * (MAJOR * dv + MINOR * real::sin(dv));
    for (coedge, shift) in [
        (0, Vec2::zeros()),
        (2, Vec2::new(0.0, TAU)),
        (1, Vec2::new(TAU, 0.0)),
        (0, Vec2::new(0.0, -TAU)),
    ] {
        let mut m = Model::default();
        let mut shifts = [Vec2::zeros(); 4];
        shifts[coedge] = shift;
        let face = patch(&mut m, true, [0.0, du, 0.0, dv], shifts);
        let shell = m.raw().add_shell(Shell::new(vec![FaceUse::forward(face)]));
        let body = Body::forward(m.raw().add_body(BodyEntity::new(
            BodyKind::Sheet,
            vec![ShellUse::forward(shell)],
            Vec::new(),
            Vec::new(),
        )));
        let report = check(&m, body, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "coedge {coedge} shift {shift:?}: {report}"
        );
        let flux = face_flux(&m, face, |_, normal| normal.norm()).unwrap();
        let area = face_surface_properties(&m, FaceUse::forward(face))
            .unwrap()
            .area;
        for value in [flux, area] {
            assert!(
                (value - expected).abs() < 1e-12,
                "coedge {coedge} shift {shift:?}: {value} vs {expected}"
            );
        }
    }
}

#[test]
fn either_copy_of_a_cylinder_seam_has_the_same_side() {
    let mut m = Model::default();
    let body = arris_debug::sample::cylinder(&mut m, MINOR, 4.0).unwrap();
    let wall = m.faces(body).unwrap()[0].id;
    let domain = FaceDomain::of(&m, wall, m.precision().parametric_tolerance).unwrap();
    for (u, shift) in [
        (-4.0 * TAU, 4.0 * TAU),
        (0.0, 0.0),
        (TAU, 0.0),
        (5.0 * TAU, -4.0 * TAU),
    ] {
        assert_eq!(
            domain.side(Point2::new(u, 2.0)),
            (Side::Boundary, Vec2::new(shift, 0.0))
        );
    }
}
