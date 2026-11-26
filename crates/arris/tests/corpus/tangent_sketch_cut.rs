use std::f64::consts::{FRAC_PI_2, FRAC_PI_3};
use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Level, check};
use arris::geom::{Curve, MeetKind, Surface};
use arris::io::native;
use arris::math::{Isometry, Point3, UnitVec3, Vec3, nalgebra::UnitQuaternion};
use arris::ops::{BooleanReason, OpError, Reason, boolean::interferences, cut, transform};
use arris::topo::{Body, Model, Shape};
use arris::{Control, Stop};
use arris_debug::{corpus, fixtures};

/// Both flush caps bound the contact, which must name the input side and wall
/// in the original pose, after a rigid motion, and with a rotated wall chart.
#[test]
fn boolean_tangent_sketch_cut_from_bottom_reports_source_faces() {
    let dir = fixtures::corpus_root().join("boolean/tangent-sketch-cut-from-bottom");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (plate, bore) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let original_seam = Point3::new(2.0, -2.0, 2.5);
    assert_tangent_cut(&mut model, plate, bore, Isometry::identity(), original_seam);

    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::repeat(1.0)), FRAC_PI_3),
        Vec3::new(7.0, -4.0, 11.0),
    );
    let (posed_plate, _) = transform(&mut model, plate, &pose, &Control::NONE).unwrap();
    let (posed_bore, _) = transform(&mut model, bore, &pose, &Control::NONE).unwrap();
    assert_tangent_cut(&mut model, posed_plate, posed_bore, pose, original_seam);

    // A quarter turn around the bore's own axis moves the seam without
    // changing the occupied volume or the tangent ruling.
    let axis_origin = Point3::new(0.0, -2.0, 0.0);
    let turn = UnitQuaternion::from_axis_angle(&Vec3::z_axis(), FRAC_PI_2);
    let rechart = Isometry::new(turn, axis_origin.coords - turn * axis_origin.coords);
    let (recharted_bore, _) = transform(&mut model, bore, &rechart, &Control::NONE).unwrap();
    assert_tangent_cut(
        &mut model,
        plate,
        recharted_bore,
        Isometry::identity(),
        Point3::new(0.0, 0.0, 2.5),
    );
}

fn assert_tangent_cut(model: &mut Model, plate: Body, bore: Body, pose: Isometry, seam: Point3) {
    for body in [plate, bore] {
        let report = check(model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }

    let pave = interferences(model, plate, bore, &Control::NONE).unwrap();
    let [contact] = pave.contacts.as_slice() else {
        panic!("expected one tangent ruling:\n{pave}");
    };
    let pair = &pave.pairs[contact.pair];
    assert_eq!(pair.operands, [0, 1]);
    let side = model
        .faces(plate)
        .unwrap()
        .into_iter()
        .find(|f| f.id == pair.a)
        .unwrap();
    let wall = model
        .faces(bore)
        .unwrap()
        .into_iter()
        .find(|f| f.id == pair.b)
        .unwrap();
    let surface = |face: arris::topo::Face| {
        model
            .surface(model.face(face.id).unwrap().surface())
            .unwrap()
    };
    assert!(matches!(surface(side), Surface::Plane { .. }));
    let wall_surface = surface(wall);
    assert!(matches!(wall_surface, Surface::Cylinder { .. }));

    let touch = &pair.intersection.curves()[contact.curve];
    assert_eq!(touch.kind, MeetKind::Touch);
    assert!(matches!(touch.curve, Curve::Line { .. }));
    let tol = model.precision().tolerance().linear;
    let close = |a: Point3, b: Point3| (a - b).norm() <= tol;
    let lo = touch.curve.point(contact.range.lo());
    let hi = touch.curve.point(contact.range.hi());
    let bottom = pose.apply(Point3::new(0.0, -4.0, 0.0));
    let top = pose.apply(Point3::new(0.0, -4.0, 5.0));
    assert!(
        (close(lo, bottom) && close(hi, top)) || (close(hi, bottom) && close(lo, top)),
        "the ruling must run between the flush caps: {lo:?} to {hi:?}"
    );
    assert!(close(wall_surface.point(0.0, 2.5), pose.apply(seam)));

    let before = native::to_bytes(model).unwrap();
    let result = cut(model, plate, bore, &Control::NONE);
    let Err(OpError::Degenerate {
        reason: Reason::Boolean(BooleanReason::TangentContact),
        entities,
    }) = result
    else {
        panic!("expected TangentContact for {side:?} and {wall:?}, got {result:?}");
    };
    assert_eq!(entities, [Shape::from(side), Shape::from(wall)]);
    assert_eq!(native::to_bytes(model).unwrap(), before);

    let polls = AtomicU64::new(0);
    let poll = || polls.fetch_add(1, Ordering::Relaxed) >= 8;
    let result = cut(model, plate, bore, &Control::poll(&poll));
    assert!(
        matches!(result, Err(OpError::Interrupted(stop)) if stop.by == Stop::Poll && stop.steps > 0),
        "{result:?}"
    );
    assert_eq!(native::to_bytes(model).unwrap(), before);
}
