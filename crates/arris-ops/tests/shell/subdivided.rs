use std::sync::atomic::{AtomicU64, Ordering};

use arris_debug::unmetered::primitive_box;
use arris_debug::{corpus, fixtures};
use arris_io::{body as native_body, native};
use arris_ops::{Control, Stop, shell as metered_shell};

use super::*;

const OPENINGS: [Point3; 3] = [
    Point3::new(0.0, 0.0, 3.0),
    Point3::new(4.0, 0.0, 3.0),
    Point3::new(8.0, 0.0, 3.0),
];

fn stock() -> (Model, Body, [Face; 3]) {
    let dir = fixtures::corpus_root().join("shell/fused-box");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let body = inputs.bodies["stock"];
    let openings = OPENINGS.map(|at| face_at(&inputs.model, body, at));
    (inputs.model, body, openings)
}

#[test]
fn the_subdivided_opening_matches_the_single_box_and_preserves_rim_origins() {
    let (mut m, body, openings) = stock();
    let mut reversed = m.clone();
    let (out, record) = shell(&mut m, body, &openings, 1.0, ShellSide::Inward).unwrap();
    let mut reverse_order = openings;
    reverse_order.reverse();
    let reversed_out = shell(&mut reversed, body, &reverse_order, 1.0, ShellSide::Inward).unwrap();
    assert_eq!(reversed_out, (out, record.clone()));
    assert_eq!(
        native::to_bytes(&reversed).unwrap(),
        native::to_bytes(&m).unwrap()
    );
    assert_clean(&m, body, out, &record);

    let (single, _) = primitive_box(
        &mut m,
        Point3::new(-5.0, -4.0, -3.0),
        Point3::new(13.0, 4.0, 3.0),
    )
    .unwrap();
    let top = face_at(&m, single, OPENINGS[1]);
    let (single_cup, single_record) =
        shell(&mut m, single, &[top], 1.0, ShellSide::Inward).unwrap();
    assert_clean(&m, single, single_cup, &single_record);
    let cup = mass_properties(&m, out).unwrap();
    let control = mass_properties(&m, single_cup).unwrap();
    let tol = m.precision().default_tolerance;
    assert!((cup.volume - control.volume).abs() <= tol);
    assert!((cup.area - control.area).abs() <= tol);
    assert!((cup.centroid - control.centroid).norm() <= tol);
    assert!((cup.inertia - control.inertia).norm() <= tol);

    for wall in m.faces(body).unwrap() {
        let wall = Face::forward(wall.id);
        if !openings.contains(&wall) {
            assert_eq!(record.modified_from(wall.shape()), [wall.shape()]);
            assert_eq!(record.generated_from(wall.shape()).len(), 1);
        }
    }
    for (point, opening) in OPENINGS.into_iter().zip(openings) {
        let rims = record.modified_from(opening.shape());
        let expected =
            [-3.5, 3.5].map(|y| face_at(&m, out, Point3::new(point.x, y, point.z)).shape());
        assert_eq!(rims.len(), if opening == openings[1] { 2 } else { 1 });
        assert_eq!(expected[0] != expected[1], opening == openings[1]);
        assert!(expected.iter().all(|face| rims.contains(face)));
    }
    for x in [3.0, 5.0] {
        let seam = on(&m, body, Point3::new(x, 0.0, 3.0));
        assert!(matches!(seam.id, EntityId::Edge(_)));
        assert_eq!(
            classify_point(&m, out, Point3::new(x, 0.0, 3.0)).unwrap(),
            Classification::Outside
        );
        let stretches = record.modified_from(seam);
        assert_eq!(stretches.len(), 2);
        assert!(!record.is_deleted(seam));
        assert!(record.generated_from(seam).is_empty());
        for sign in [-1.0, 1.0] {
            let at = |y| Point3::new(x, sign * y, 3.0);
            let strip = on(&m, out, at(3.5));
            assert_ne!(strip.id, seam.id);
            assert!(stretches.iter().any(|piece| piece.id == strip.id));
            let on_stock = on(&m, body, at(4.0));
            let on_wall = on(&m, out, at(3.0));
            assert!(matches!(on_stock.id, EntityId::Vertex(_)));
            assert!(matches!(on_wall.id, EntityId::Vertex(_)));
            assert_eq!(record.modified_from(on_stock), [on_stock]);
            assert_eq!(record.generated_from(on_stock), [on_wall]);
        }
    }

    let bytes = native_body::write(&m, out, &record).unwrap();
    let mut read = Model::default();
    let imported = native_body::read(&mut read, &bytes, &Control::NONE).unwrap();
    let report = check(&read, imported.body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(imported.provenance, record);
    let mapped = imported.translated(&Default::default());
    assert_eq!(mapped, record.mapped(&imported.map));
    assert_ne!(mapped, record);
    for (point, opening) in OPENINGS.into_iter().zip(openings) {
        let rim = face_at(&read, imported.body, Point3::new(point.x, 3.5, point.z));
        assert!(mapped.modified_from(opening.shape()).contains(&rim.shape()));
        assert_eq!(
            classify_point(&read, imported.body, point).unwrap(),
            Classification::Outside
        );
    }
}

#[test]
fn leaving_a_coplanar_neighbour_fixed_drags_the_openings() {
    let (mut m, body, [left, _, right]) = stock();
    let before = native::to_bytes(&m).unwrap();
    let err = shell(&mut m, body, &[left, right], 1.0, ShellSide::Inward).unwrap_err();
    assert!(
        matches!(
            err,
            OpError::Degenerate {
                reason: Reason::Shell(ShellReason::OpeningDragged),
                ref entities,
            } if entities == &[left.shape()] || entities == &[right.shape()]
        ),
        "{err:?}"
    );
    assert_eq!(native::to_bytes(&m).unwrap(), before);
}

#[test]
fn interruption_rolls_back_the_subdivided_rim_and_retry_reuses_its_ids() {
    let (mut m, body, openings) = stock();
    let before = native::to_bytes(&m).unwrap();
    let asked = AtomicU64::new(0);
    let poll = || {
        asked.fetch_add(1, Ordering::Relaxed);
        false
    };
    let run = |m: &mut Model, control: &Control<'_>| {
        metered_shell(m, body, &openings, 1.0, ShellSide::Inward, control)
    };
    let mut baseline = m.clone();
    let expected = run(&mut baseline, &Control::poll(&poll)).unwrap();
    // The last tick reads a spliced rim edge before winding groups its loops.
    let last = asked.load(Ordering::Relaxed) - 1;
    asked.store(0, Ordering::Relaxed);
    let interrupt = || asked.fetch_add(1, Ordering::Relaxed) == last;
    for (control, by, steps) in [
        (Control::budget(0), Stop::Budget, 0),
        (Control::budget(last), Stop::Budget, last),
        (Control::poll(&interrupt), Stop::Poll, last),
    ] {
        let err = run(&mut m, &control).unwrap_err();
        assert!(matches!(err, OpError::Interrupted(stop) if stop.by == by && stop.steps == steps));
        assert_eq!(native::to_bytes(&m).unwrap(), before);
    }
    let retry = run(&mut m, &Control::NONE).unwrap();
    assert_eq!(retry, expected);
    assert_eq!(
        native::to_bytes(&m).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
}
