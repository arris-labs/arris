use super::*;
use Orientation::{Forward, Reversed};
use arris_math::{Frame2, UnitVec2};

fn line(u: f64, direction: Vec2) -> Curve2 {
    Curve2::Line {
        origin: Point2::new(u, 0.),
        direction: UnitVec2::new_normalize(direction),
    }
}

fn range(h: f64) -> Interval {
    Interval::new(0., h).unwrap()
}

#[test]
fn complementary_halves_have_opposite_sweeps_with_the_same_endpoints() {
    let a = Point3::new(2., 0., 0.);
    let b = Point3::new(-2., 0., 0.);
    let wall = Surface::Cylinder {
        frame: Frame::world(),
        radius: 2.,
    };
    for (x, u, ends, dir, sweep) in [
        (Vec3::x(), 0., [a, b], Forward, 1),
        (-Vec3::x(), -PI, [b, a], Reversed, -1),
    ] {
        let frame = Frame::new(Point3::origin(), Vec3::z(), x).unwrap();
        let circle = Curve::Circle { frame, radius: 2. };
        let expected = TrimImage::Arc {
            center: Point3::origin(),
            radius: 2.,
            start: Vec2::x(),
            end: -Vec2::x(),
            sweep,
        };
        assert_eq!(
            decode(&wall, &circle, &line(u, Vec2::x()), range(PI), ends, dir)
                .unwrap()
                .1,
            expected
        );
        let plane = Surface::Plane {
            frame: Frame::world(),
        };
        let uv =
            Frame2::from_orthonormal(Point2::origin(), x.xy(), Vec3::z().cross(&x).xy()).unwrap();
        let cap = Curve2::Circle {
            frame: uv,
            radius: 2.,
        };
        assert_eq!(
            decode(&plane, &circle, &cap, range(PI), ends, dir),
            Ok((Chart::Cap, expected))
        );
        let flipped = Curve2::Circle {
            frame: Frame2::from_orthonormal(uv.origin(), *uv.x(), -*uv.y()).unwrap(),
            radius: 2.,
        };
        assert_eq!(
            decode(&plane, &circle, &flipped, range(PI), ends, dir),
            Err(TrimReason::Chart)
        );
    }
}

#[test]
fn full_turns_and_seams_across_all_cardinal_frames_and_even_translates() {
    for (z, sweep) in [(Vec3::z(), 2), (-Vec3::z(), -2)] {
        for x in [Vec3::x(), -Vec3::x(), Vec3::y(), -Vec3::y()] {
            let frame = Frame::new(Point3::origin(), z, x).unwrap();
            let wall = Surface::Cylinder { frame, radius: 2. };
            let circle = Curve::Circle { frame, radius: 2. };
            let a = Point3::from(x * 2.);
            let b = a + z * 3.;
            let generator = Curve::Line {
                origin: a,
                direction: frame.z(),
            };
            for left in [-4i8, -2, 0, 2] {
                let u = f64::from(left) * PI;
                assert_eq!(
                    decode(
                        &wall,
                        &circle,
                        &line(u, Vec2::x()),
                        range(TAU),
                        [a, a],
                        Forward
                    ),
                    Ok((
                        Chart::Rim {
                            left,
                            right: left + 2,
                            v: 0.
                        },
                        TrimImage::Arc {
                            center: Point3::origin(),
                            radius: 2.,
                            start: x.xy(),
                            end: x.xy(),
                            sweep
                        }
                    ))
                );
                assert_eq!(
                    decode(
                        &wall,
                        &generator,
                        &line(u + TAU, Vec2::y()),
                        range(3.),
                        [a, b],
                        Reversed
                    ),
                    Ok((
                        Chart::Generator {
                            column: left + 2,
                            height: 3.
                        },
                        TrimImage::Line { start: b, end: a }
                    ))
                );
            }
        }
    }
}

#[test]
fn a_closed_edge_and_angle_alone_do_not_prove_a_turn() {
    let frame = Frame::world();
    let circle = Curve::Circle { frame, radius: 2. };
    let wall = Surface::Cylinder { frame, radius: 2. };
    let a = Point3::new(2., 0., 0.);
    let trial = |s: &Surface, r, u| decode(s, &circle, &line(u, Vec2::x()), r, [a, a], Forward);
    for r in [
        range(2. * TAU),
        range(TAU.next_up()),
        Interval::new(f64::EPSILON, TAU).unwrap(),
    ] {
        assert_eq!(trial(&wall, r, 0.), Err(TrimReason::Range));
    }
    assert_eq!(trial(&wall, range(PI), 0.), Err(TrimReason::Endpoint));
    for u in [PI, TAU.next_up(), 2. * TAU] {
        assert_eq!(trial(&wall, range(TAU), u), Err(TrimReason::Chart));
    }
    for altered in [
        Surface::Cylinder {
            frame,
            radius: 2_f64.next_up(),
        },
        Surface::Cylinder {
            frame: frame.with_origin(Point3::new(0_f64.next_up(), 0., 0.)),
            radius: 2.,
        },
    ] {
        assert_eq!(trial(&altered, range(TAU), 0.), Err(TrimReason::Support));
    }
}

#[test]
fn arithmetic_must_retain_every_bit() {
    let tiny = f64::from_bits(1);
    assert_eq!(
        add(f64::MIN_POSITIVE, -tiny),
        Ok(f64::from_bits((1 << 52) - 1))
    );
    assert_eq!(add(f64::MAX, f64::MAX), Err(TrimReason::Arithmetic));
    assert_eq!(add(1., tiny), Err(TrimReason::Arithmetic));
    let frame = Frame::world().with_origin(Point3::new(1., 0., 0.));
    let wall = Surface::Cylinder {
        frame,
        radius: 2_f64.next_up(),
    };
    let curve = Curve::Circle {
        frame,
        radius: 2_f64.next_up(),
    };
    let a = Point3::new(3_f64.next_up(), 0., 0.);
    assert!(
        decode(
            &wall,
            &curve,
            &line(0., Vec2::x()),
            range(TAU),
            [a, a],
            Forward
        )
        .is_ok()
    );
    let frame = frame.with_origin(Point3::new(1_f64.next_up(), 0., 0.));
    let wall = Surface::Cylinder { frame, radius: 2. };
    let curve = Curve::Circle { frame, radius: 2. };
    assert_eq!(
        decode(
            &wall,
            &curve,
            &line(0., Vec2::x()),
            range(TAU),
            [Point3::new(3., 0., 0.); 2],
            Forward
        ),
        Err(TrimReason::Arithmetic)
    );
}

#[test]
fn generator_rejects_a_perturbed_seam_and_rounded_height() {
    let frame = Frame::world().with_origin(Point3::new(0., 0., 1.));
    let wall = Surface::Cylinder { frame, radius: 2. };
    let a = Point3::new(2., 0., 1.);
    let curve = Curve::Line {
        origin: a,
        direction: frame.z(),
    };
    let trial = |u, h, z| {
        decode(
            &wall,
            &curve,
            &line(u, Vec2::y()),
            range(h),
            [a, Point3::new(2., 0., z)],
            Forward,
        )
    };
    assert_eq!(trial(TAU.next_up(), 2., 3.), Err(TrimReason::Chart));
    assert_eq!(trial(TAU, 2_f64.next_up(), 3.), Err(TrimReason::Range));
    // 2^54 - 1 rounds to 2^54.
    let z = 18_014_398_509_481_984.;
    assert_eq!(trial(TAU, z, z), Err(TrimReason::Arithmetic));
}
