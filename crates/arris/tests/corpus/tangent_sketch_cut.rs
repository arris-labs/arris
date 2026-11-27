use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};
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
    assert_flush_tangent_cut(
        "boolean/tangent-sketch-cut-from-bottom",
        Point3::new(0.0, -2.0, 0.0),
        Point3::new(0.0, -4.0, 0.0),
        FRAC_PI_2,
        Point3::new(0.0, 0.0, 2.5),
    );
}

/// The tangent ruling would have four uses within a single lump. The
/// refusal names the source faces whether the bore seam is on or off it.
#[test]
fn boolean_sketch_left_edge_cut_refuses_at_the_source_faces() {
    let name = "boolean/tangent-sketch-cut-from-left";
    corpus::run(&fixtures::corpus_root().join(name), "default").unwrap();
    assert_flush_tangent_cut(
        name,
        Point3::new(-3.0, 0.0, 0.0),
        Point3::new(-5.0, 0.0, 0.0),
        PI,
        Point3::new(-5.0, 0.0, 2.5),
    );
}

fn assert_flush_tangent_cut(
    name: &str,
    axis_origin: Point3,
    ruling_start: Point3,
    seam_turn: f64,
    moved_seam: Point3,
) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (plate, bore) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let original_seam = axis_origin + Vec3::new(2.0, 0.0, 2.5);
    assert_tangent_cut(
        &mut model,
        plate,
        bore,
        Isometry::identity(),
        ruling_start,
        original_seam,
    );

    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::repeat(1.0)), FRAC_PI_3),
        Vec3::new(7.0, -4.0, 11.0),
    );
    let (posed_plate, _) = transform(&mut model, plate, &pose, &Control::NONE).unwrap();
    let (posed_bore, _) = transform(&mut model, bore, &pose, &Control::NONE).unwrap();
    assert_tangent_cut(
        &mut model,
        posed_plate,
        posed_bore,
        pose,
        ruling_start,
        original_seam,
    );

    // A turn about the bore's own axis moves its seam and chart.
    let turn = UnitQuaternion::from_axis_angle(&Vec3::z_axis(), seam_turn);
    let rechart = Isometry::new(turn, axis_origin.coords - turn * axis_origin.coords);
    let (recharted_bore, _) = transform(&mut model, bore, &rechart, &Control::NONE).unwrap();
    assert_tangent_cut(
        &mut model,
        plate,
        recharted_bore,
        Isometry::identity(),
        ruling_start,
        moved_seam,
    );
}

fn assert_tangent_cut(
    model: &mut Model,
    plate: Body,
    bore: Body,
    pose: Isometry,
    ruling_start: Point3,
    seam: Point3,
) {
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
    let tol = model.precision().tolerance().linear;
    let mid = pose.apply(ruling_start + Vec3::new(0.0, 0.0, 2.5));
    let surface = |face: arris::topo::Face| {
        model
            .surface(model.face(face.id).unwrap().surface())
            .unwrap()
    };
    let side = model
        .faces(plate)
        .unwrap()
        .into_iter()
        .filter(|&face| {
            matches!(surface(face), Surface::Plane { frame }
                if (mid - frame.origin()).dot(&frame.z()).abs() <= tol)
        })
        .collect::<Vec<_>>();
    let wall = model
        .faces(bore)
        .unwrap()
        .into_iter()
        .filter(|&face| matches!(surface(face), Surface::Cylinder { .. }))
        .collect::<Vec<_>>();
    let ([side], [wall]) = (side.as_slice(), wall.as_slice()) else {
        panic!("expected one side at the ruling and one bore wall");
    };
    assert_eq!([pair.a, pair.b], [side.id, wall.id]);
    let (side, wall) = (*side, *wall);
    let wall_surface = surface(wall);

    let touch = &pair.intersection.curves()[contact.curve];
    assert_eq!(touch.kind, MeetKind::Touch);
    assert!(matches!(touch.curve, Curve::Line { .. }));
    let close = |a: Point3, b: Point3| (a - b).norm() <= tol;
    let lo = touch.curve.point(contact.range.lo());
    let hi = touch.curve.point(contact.range.hi());
    let bottom = pose.apply(ruling_start);
    let top = pose.apply(ruling_start + Vec3::new(0.0, 0.0, 5.0));
    assert!(
        (close(lo, bottom) && close(hi, top)) || (close(hi, bottom) && close(lo, top)),
        "the ruling must run between the flush caps: {lo:?} to {hi:?}"
    );
    let seam_mid = pose.apply(seam);
    assert!(close(wall_surface.point(0.0, 2.5), seam_mid));
    let seam_edge = model
        .face(wall.id)
        .unwrap()
        .loops()
        .iter()
        .flat_map(|boundary| boundary.coedges())
        .find_map(|coedge| {
            let uses = model.edge_uses(coedge.edge()).unwrap();
            (uses.len() == 2 && uses.iter().all(|usage| usage.face == wall.id))
                .then_some(coedge.edge())
        })
        .unwrap();
    let (curve, range) = model.edge(seam_edge).unwrap().curve().unwrap();
    assert!(close(
        model.curve(curve).unwrap().point(range.midpoint()),
        seam_mid
    ));

    let before = native::to_bytes(model).unwrap();
    let polls = AtomicU64::new(0);
    let poll = || {
        polls.fetch_add(1, Ordering::Relaxed);
        false
    };
    let result = cut(model, plate, bore, &Control::poll(&poll));
    let Err(OpError::Degenerate {
        reason: Reason::Boolean(BooleanReason::TangentContact),
        entities,
    }) = result
    else {
        panic!("expected TangentContact for {side:?} and {wall:?}, got {result:?}");
    };
    assert_eq!(entities, [Shape::from(side), Shape::from(wall)]);
    assert_eq!(native::to_bytes(model).unwrap(), before);

    let steps = polls.load(Ordering::Relaxed);
    for budget in [steps / 2, steps - 1] {
        let result = cut(model, plate, bore, &Control::budget(budget));
        assert!(
            matches!(result, Err(OpError::Interrupted(stop)) if stop.by == Stop::Budget && stop.steps == budget),
            "{result:?}"
        );
        assert_eq!(native::to_bytes(model).unwrap(), before);
    }

    let polls = AtomicU64::new(0);
    let poll = || polls.fetch_add(1, Ordering::Relaxed) >= 8;
    let result = cut(model, plate, bore, &Control::poll(&poll));
    assert!(
        matches!(result, Err(OpError::Interrupted(stop)) if stop.by == Stop::Poll && stop.steps > 0),
        "{result:?}"
    );
    assert_eq!(native::to_bytes(model).unwrap(), before);
}
