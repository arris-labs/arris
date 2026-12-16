//! The frozen BenchCAD plate and tubes share a bounded axial ruling.

use arris::check::{Level, check};
use arris::geom::{CurveKind, GeomKind, SurfaceKind};
use arris::io::{native, step};
use arris::math::{Axis, Control, Interrupted, Isometry, Point3, Stop, Vec3};
use arris::ops::query::{
    Clash, Contact, Interference, Operand, distance, interference, interference_many,
};
use arris::ops::{
    BooleanReason, OpError, Reason, common, cut, primitive_box, primitive_cylinder, transform,
};
use arris::topo::{Body, Model, Shape};
use arris_debug::fixtures;

const CONTROL: Control<'static> = Control::NONE;

#[test]
fn step_hinge_tangency_end() {
    let (model, pair) = read_pair("end", [45, 324]);
    check_round_trip(&model, pair);
}

#[test]
fn step_hinge_tangency_middle() {
    let (model, pair @ [plate, tube]) = read_pair("middle", [324, 841]);
    check_round_trip(&model, pair);
    for (a, b) in [(plate, tube), (tube, plate)] {
        let err = common(&mut model.clone(), a, b, &CONTROL).unwrap_err();
        assert!(
            matches!(
                err,
                OpError::Degenerate {
                    reason: Reason::Boolean(BooleanReason::Empty),
                    ..
                }
            ),
            "{err:?}"
        );
    }
}

#[test]
fn step_hinge_tangency_middle_offset_sample() {
    // Translating along the plane keeps the tangent ruling but moves the
    // face centre off it by more than rounding and less than tolerance.
    let (mut model, [plate, tube]) = read_pair("middle", [324, 841]);
    let offset = 0.5 * model.precision().tolerance().linear;
    let shift = Isometry::from_translation(Vec3::y() * offset);
    let (moved, _) = transform(&mut model, plate, &shift, &CONTROL).unwrap();
    let report = check(&model, moved, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    for (a, b) in [(moved, tube), (tube, moved)] {
        let err = common(&mut model.clone(), a, b, &CONTROL).unwrap_err();
        assert!(
            matches!(
                err,
                OpError::Unsupported {
                    a: (GeomKind::Surface(SurfaceKind::Plane), _),
                    b: (GeomKind::Curve(CurveKind::Line), _),
                }
            ),
            "{err:?}"
        );
    }
}

#[test]
fn step_hinge_tangency_budget_retry_keeps_operands() {
    for (case, ids) in [("end", [45, 324]), ("middle", [324, 841])] {
        let (mut model, [a, b]) = read_pair(case, ids);
        let far = primitive_box(
            &mut model,
            Point3::new(100.0, 100.0, 100.0),
            Point3::new(101.0, 101.0, 101.0),
            &CONTROL,
        )
        .unwrap()
        .0;
        let before = native::to_bytes(&model).unwrap();
        for (first, second) in [(a, b), (b, a)] {
            let pair = |control| interference(&model, first, second, control);
            let assembly = |control| interference_many(&model, &[first, far, second], control);
            let expected = pair(&CONTROL).unwrap();
            assert!(
                matches!(
                    expected,
                    Interference::Touching {
                        contact: Contact::Curve,
                        ..
                    }
                ),
                "{case}: {expected:?}"
            );
            let budget = Control::budget(1);
            for error in [pair(&budget).unwrap_err(), assembly(&budget).unwrap_err()] {
                assert!(
                    matches!(
                        error,
                        OpError::Interrupted(Interrupted {
                            by: Stop::Budget,
                            steps: 1
                        })
                    ),
                    "{case}: {error:?}"
                );
            }
            assert_eq!(
                native::to_bytes(&model).unwrap(),
                before,
                "{case} after interruption"
            );
            assert_eq!(pair(&CONTROL).unwrap(), expected, "{case} after retry");
            assert_eq!(
                assembly(&CONTROL).unwrap(),
                [Clash {
                    operands: [0, 2],
                    verdict: expected
                }],
                "{case} after assembly retry"
            );
            assert_eq!(
                native::to_bytes(&model).unwrap(),
                before,
                "{case} after retry"
            );
        }
    }
}

#[test]
fn step_hinge_tangency_primitive_control() {
    let (model, pair) = primitive();
    check_round_trip(&model, pair);
}

#[test]
fn step_hinge_tangency_periodic_seam() {
    // The opposite ruling is the primitive's periodic seam.
    let (mut model, [tube, _]) = primitive();
    let plate = primitive_box(
        &mut model,
        Point3::new(33.695, -1.45, -40.665),
        Point3::new(45.0, 1.45, 40.665),
        &CONTROL,
    )
    .unwrap()
    .0;
    check_round_trip(&model, [tube, plate]);
}

#[test]
fn step_hinge_tangency_trim_limits() {
    let (mut model, [tube, _]) = read_pair("end", [45, 324]);
    let tol = model.precision().tolerance().linear;
    for (x, y, z, point) in [
        // Only the bottom end of the tangent ruling lies on the box.
        (23.235, -1.45, 14.521, true),
        // The plane is tangent, but the plate stops short of y = 0.
        (23.235, 0.5, 40.665, false),
        (23.235 - 2.0 * tol, -1.45, 40.665, false),
    ] {
        let plate = primitive_box(
            &mut model,
            Point3::new(-23.235, y, -40.665),
            Point3::new(x, 1.45, z),
            &CONTROL,
        )
        .unwrap()
        .0;
        for body in [tube, plate] {
            let report = check(&model, body, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        }
        for (a, b) in [(tube, plate), (plate, tube)] {
            let got = interference(&model, a, b, &CONTROL).unwrap();
            if point {
                assert!(
                    matches!(
                        got,
                        Interference::Touching {
                            contact: Contact::Point,
                            ..
                        }
                    ),
                    "{got:?}"
                );
            } else {
                assert!(
                    matches!(got, Interference::Apart(d) if d.distance > tol),
                    "{got:?}"
                );
            }
        }
    }
}

fn primitive() -> (Model, [Body; 2]) {
    let mut model = Model::default();
    let plate = primitive_box(
        &mut model,
        Point3::new(-23.235, -1.45, -40.665),
        Point3::new(23.235, 1.45, 40.665),
        &CONTROL,
    )
    .unwrap()
    .0;
    let cylinder = |model: &mut Model, z, radius, length| {
        primitive_cylinder(
            model,
            Axis::z_at(Point3::new(28.465, 0.0, z)),
            radius,
            length,
            &CONTROL,
        )
        .unwrap()
        .0
    };
    let length = 37.761 - 14.521;
    let outer = cylinder(&mut model, 14.521, 5.23, length);
    let bore = cylinder(&mut model, 14.521 - 1.0, 2.615, length + 2.0);
    let (tube, _) = cut(&mut model, outer, bore, &CONTROL).unwrap();
    (model, [tube, plate])
}

fn read_pair(case: &str, ids: [u64; 2]) -> (Model, [Body; 2]) {
    let path = fixtures::corpus_root()
        .join("query")
        .join("step-hinge-tangency")
        .join(format!("{case}.step"));
    let text = std::fs::read_to_string(path).unwrap();
    let mut model = Model::default();
    let read = step::read(&mut model, &text, &step::ReadOptions::default(), &CONTROL).unwrap();
    let [a, b] = read.solids.try_into().expect("two STEP solids");
    assert_eq!([a.entity.id, b.entity.id], ids);
    (model, [a.result.unwrap().body, b.result.unwrap().body])
}

fn check_round_trip(model: &Model, [a, b]: [Body; 2]) {
    let back = native::from_bytes(&native::to_bytes(model).unwrap()).unwrap();
    for model in [model, &back] {
        for body in [a, b] {
            let report = check(model, body, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        }
    }
    for model in [model, &back] {
        for (first, second) in [(a, b), (b, a)] {
            let got = interference(model, first, second, &CONTROL).unwrap();
            let Interference::Touching {
                contact: Contact::Curve,
                at,
            } = got
            else {
                panic!("expected curve contact, got {got:?}");
            };
            for body in [first, second] {
                let separation = distance(
                    model,
                    Operand::Point(at),
                    Operand::Shape(Shape::new(body.id, body.orientation)),
                    &CONTROL,
                )
                .unwrap();
                assert!(
                    separation.distance <= model.precision().tolerance().linear
                        && !separation.contained,
                    "witness {at:?} on {body:?}: {separation:?}"
                );
            }
        }
    }
}
