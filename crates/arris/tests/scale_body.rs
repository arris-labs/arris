//! Uniform scale through the public facade, including transactional refusals.

use std::sync::atomic::{AtomicU64, Ordering};

use arris::{
    Control, Stop,
    check::{Level, check},
    geom::{Profile, ProfileLoop},
    io::native,
    math::{Frame, Point2, Point3, Precision},
    ops::{
        InputReason, OpError, Reason, planar_face, primitive_box, query::tight_bounds, scale_body,
    },
    topo::{Body, EntityId, Model},
};

fn box_at(m: &mut Model, min: Point3, max: Point3) -> Body {
    primitive_box(m, min, max, &Control::NONE).unwrap().0
}

/// A failed copy can leave neither geometry bytes nor holes in any id arena.
/// Append an independent solid to both models to compare the next live ids.
fn rollback(m: &mut Model, operation: impl FnOnce(&mut Model) -> OpError) -> OpError {
    let mut baseline = m.clone();
    let error = operation(m);
    assert_eq!(
        native::to_bytes(m).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
    let min = Point3::new(8.0, 9.0, 10.0);
    let max = Point3::new(9.0, 10.0, 11.0);
    assert_eq!(box_at(m, min, max), box_at(&mut baseline, min, max));
    assert_eq!(
        native::to_bytes(m).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
    error
}

#[test]
fn rejects_non_finite_non_positive_and_non_solid_inputs() {
    let mut m = Model::default();
    let body = box_at(&mut m, Point3::origin(), Point3::new(2.0, 3.0, 4.0));
    for factor in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0] {
        let expected = if factor.is_finite() {
            "NotPositive"
        } else {
            "NonFinite"
        };
        let OpError::Degenerate {
            entities,
            reason: Reason::Input(reason),
        } = rollback(&mut m, |m| {
            scale_body(m, body, factor, &Control::NONE).unwrap_err()
        })
        else {
            panic!("expected a degenerate factor {factor}");
        };
        assert_eq!(reason.name(), expected);
        assert_eq!(entities, [body.shape()]);
    }

    let profile = Profile {
        plane: Frame::world(),
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius: 3.0,
        },
        holes: vec![],
    };
    let sheet = planar_face(&mut m, &profile, &Control::NONE).unwrap().0;
    assert!(matches!(
        rollback(&mut m, |m| scale_body(m, sheet, 2.0, &Control::NONE).unwrap_err()),
        OpError::Degenerate { entities, reason: Reason::Input(InputReason::NotSolid) }
            if entities == [sheet.shape()]
    ));
}

#[test]
fn overflow_range_collapse_and_tolerance_cap_restore_the_model() {
    let precision = Precision {
        max_tolerance: 1.5 * Precision::DEFAULT.default_tolerance,
        ..Precision::DEFAULT
    };
    let mut m = Model::new(precision).unwrap();
    let large = box_at(&mut m, Point3::origin(), Point3::new(2.0, 3.0, 4.0));
    let small = box_at(&mut m, Point3::origin(), Point3::new(0.25, 0.25, 0.25));

    let refused = |m: &mut Model, body, factor| {
        let error = rollback(m, |m| {
            scale_body(m, body, factor, &Control::NONE).unwrap_err()
        });
        let OpError::Degenerate {
            entities,
            reason: Reason::Input(InputReason::UnrepresentableScale),
        } = error
        else {
            panic!("expected a precision refusal, got {error}");
        };
        assert_eq!(entities.len(), 1);
        entities[0].id
    };
    let EntityId::Vertex(vertex) = refused(&mut m, large, f64::MAX) else {
        panic!("overflow should name a source vertex");
    };
    assert!(m.vertices(large).unwrap().iter().any(|v| v.id == vertex));
    let EntityId::Edge(edge) = refused(&mut m, small, f64::from_bits(1)) else {
        panic!("underflow should name the edge with the collapsed line range");
    };
    assert!(m.edges(small).unwrap().iter().any(|e| e.id == edge));

    let OpError::Tolerance { entity, wanted } = rollback(&mut m, |m| {
        scale_body(m, large, 2.0, &Control::NONE).unwrap_err()
    }) else {
        panic!("expected a tolerance cap refusal");
    };
    assert!(wanted.is_finite() && wanted > precision.max_tolerance);
    let EntityId::Edge(edge) = entity.id else {
        panic!("the cap should name a source edge");
    };
    assert!(m.edges(large).unwrap().iter().any(|e| e.id == edge));
}

#[test]
fn poll_and_budget_stop_the_facade_after_new_geometry_was_staged() {
    let mut m = Model::default();
    let body = box_at(&mut m, Point3::origin(), Point3::new(2.0, 3.0, 4.0));
    let steps = 17;
    let asked = AtomicU64::new(0);
    let poll = || asked.fetch_add(1, Ordering::Relaxed) == steps;
    for (control, by) in [
        (Control::poll(&poll), Stop::Poll),
        (Control::budget(steps), Stop::Budget),
    ] {
        let stopped = rollback(&mut m, |m| scale_body(m, body, 0.5, &control).unwrap_err());
        assert!(
            matches!(stopped, OpError::Interrupted(stop) if stop.by == by && stop.steps == steps),
            "{stopped}"
        );
    }
    let (copy, _) = scale_body(&mut m, body, 0.5, &Control::NONE).unwrap();
    assert!(check(&m, body, Level::Full).is_ok());
    assert!(check(&m, copy, Level::Full).is_ok());
}

#[test]
fn placed_box_scales_about_the_world_origin() {
    let mut m = Model::default();
    let body = box_at(
        &mut m,
        Point3::new(4.0, -5.0, -1.0),
        Point3::new(6.0, -1.0, 5.0),
    );
    let (copy, _) = scale_body(&mut m, body, 2.0, &Control::NONE).unwrap();
    let bounds = tight_bounds(&m, copy.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    assert_eq!(bounds.min, [8.0, -10.0, -2.0]);
    assert_eq!(bounds.max, [12.0, -2.0, 10.0]);
}
