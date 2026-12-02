//! Uniform scale through the public facade, including transactional refusals.

use std::sync::atomic::{AtomicU64, Ordering};

use arris::{
    Control, Stop,
    check::{Level, check, lumps},
    geom::{Curve, Curve2, NurbsCurve, Profile, ProfileLoop, SECTION_FIT_FRACTION, Surface},
    io::native,
    math::{Axis, Frame, Frame2, Handedness, Point2, Point3, Precision, Vec2, real},
    ops::{
        InputReason, OpError, Reason, common, fuse, measure::mass_properties, planar_face,
        primitive_box, primitive_cylinder, query::tight_bounds, scale_body,
    },
    topo::{
        Body, Edge, EdgeId, EntityId, Face, FaceId, Model, Role,
        builder::{Assembly, Builder, EdgeKey, EdgeSpec, FaceSpec, KeepGeometry},
        entity::{BodyKind, EdgeGeometry},
        provenance::CylinderPart,
    },
};
use arris_debug::{corpus, fixtures};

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

#[test]
fn thin_annulus_keeps_clearance_only_above_the_floor() {
    let dir = fixtures::corpus_root().join("transform/scale-thin-annulus-refusal");
    let input = corpus::inputs(&dir, "default").unwrap();
    let stock = input.bodies["stock"];
    let mut m = input.model;
    let report = check(&m, stock, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let walls = m
        .faces(stock)
        .unwrap()
        .into_iter()
        .filter(|f| {
            let face = m.face(f.id).unwrap();
            matches!(m.surface(face.surface()).unwrap(), Surface::Cylinder { .. })
        })
        .map(|f| Face::forward(f.id).shape())
        .collect::<Vec<_>>();
    assert_eq!(walls.len(), 2);
    let error = rollback(&mut m, |m| {
        scale_body(m, stock, 0.099, &Control::NONE).unwrap_err()
    });
    assert!(
        matches!(
            &error,
            OpError::Degenerate { entities, reason: Reason::Input(InputReason::UnrepresentableScale) }
                if *entities == walls
        ),
        "{error}"
    );

    let steps = AtomicU64::new(0);
    let poll = || {
        steps.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (near, _) = scale_body(&mut m, stock, 0.101, &Control::poll(&poll)).unwrap();
    let report = check(&m, near, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let budget = steps.load(Ordering::Relaxed) - 1;
    assert!(matches!(
        rollback(&mut m, |m| scale_body(m, stock, 0.101, &Control::budget(budget)).unwrap_err()),
        OpError::Interrupted(stop) if stop.by == Stop::Budget && stop.steps == budget
    ));

    let (scaled, _) = scale_body(&mut m, stock, 0.5, &Control::NONE).unwrap();
    let tool = box_at(
        &mut m,
        Point3::new(-1.0, -1.0, -1.0),
        Point3::new(0.0, 1.0, 2.0),
    );
    let (half, _) = common(&mut m, scaled, tool, &Control::NONE).unwrap();
    for body in [scaled, half] {
        let report = check(&m, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }
    let measured = mass_properties(&m, half, &Control::NONE).unwrap().volume;
    // OCCT 8.0.1, gp_Trsf::SetScale followed by BRepAlgoAPI_Common.
    let oracle = 0.074_612_825_522_757_58;
    assert!((measured - oracle).abs() <= Precision::DEFAULT.parametric_tolerance * oracle);
}

#[test]
fn a_touching_edge_survives_the_clearance_check() {
    let mut m = Model::new(Precision {
        default_tolerance: 0.01,
        min_tolerance: 0.01,
        max_tolerance: 0.1,
        ..Precision::DEFAULT
    })
    .unwrap();
    let a = box_at(&mut m, Point3::origin(), Point3::new(1.0, 1.0, 1.0));
    let b = box_at(
        &mut m,
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(2.0, 2.0, 1.0),
    );
    let (touching, _) = fuse(&mut m, a, b, &Control::NONE).unwrap();
    let (scaled, _) = scale_body(&mut m, touching, 0.1, &Control::NONE).unwrap();
    let report = check(&m, scaled, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(&m, scaled).unwrap().len(), 2);
}

/// Put a slightly bowed circular pcurve on each translate of the seam.
/// The ends agree with the straight seam exactly and the arc agrees with
/// its 3D image to the model's tolerance. The 3D edge is represented as a
/// linear B-spline, so scale keeps its parameter and the mixed chart map
/// itself makes the pcurve's conic basis oblique.
fn cylinder_with_conic_seam(m: &mut Model) -> (Body, FaceId, EdgeId) {
    let height = 0.05;
    let (cylinder, p) =
        primitive_cylinder(m, Axis::z_at(Point3::origin()), 2.0, height, &Control::NONE).unwrap();
    let (mut assembly, index) = Assembly::of_body(m, cylinder, &mut KeepGeometry).unwrap();
    let EntityId::Face(wall) = p.generated_from(Role::Cylinder(CylinderPart::Wall))[0].id else {
        unreachable!();
    };
    let EntityId::Edge(seam) = p.generated_from(Role::Cylinder(CylinderPart::Seam))[0].id else {
        unreachable!();
    };
    let (curve, range) = m.edge(seam).unwrap().curve().unwrap();
    let ends = [range.lo(), range.hi()];
    let points = ends.map(|t| m.curve(curve).unwrap().point(t));
    let spline = NurbsCurve::new(
        1,
        vec![ends[0], ends[0], ends[1], ends[1]],
        points.to_vec(),
        vec![1.0; 2],
    )
    .unwrap();
    let edge_slot = index.edges[&seam];
    let EdgeSpec::New { geometry, .. } = &mut assembly.edges[edge_slot] else {
        unreachable!();
    };
    *geometry = EdgeGeometry::Curve {
        curve: m.add_curve(Curve::Nurbs(spline)),
        range,
    };

    let (shell, slot) = index.faces[&wall];
    let FaceSpec::New { loops, .. } = &mut assembly.shells[shell][slot] else {
        unreachable!();
    };
    let half = height * 0.5;
    let radius = half / real::sin(half);
    for coedge in loops.iter_mut().flatten() {
        if coedge.edge != EdgeKey::New(edge_slot) {
            continue;
        }
        let middle = m.curve2(coedge.pcurve).unwrap().point(half);
        let frame = Frame2::new(
            middle - Vec2::new(radius * real::cos(half), 0.0),
            Vec2::new(real::cos(half), -real::sin(half)),
            Handedness::Right,
        )
        .unwrap();
        coedge.pcurve = m.add_curve2(Curve2::Circle { frame, radius });
    }

    let (builder, slots) = Builder::assemble(m, m.precision().default_tolerance, assembly).unwrap();
    let built = builder.finish(m, BodyKind::Solid).unwrap();
    (
        built.body,
        built.faces[&slots.faces[shell][slot]],
        built.edges[&slots.edges[edge_slot]],
    )
}

#[test]
fn analytic_conic_seam_fit_is_checked_charged_and_propagated() {
    let precision = Precision {
        default_tolerance: 1e-3,
        ..Precision::DEFAULT
    };
    let mut m = Model::new(precision).unwrap();
    let (body, wall, seam) = cylinder_with_conic_seam(&mut m);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let factor = 1.5;
    let steps = AtomicU64::new(0);
    let poll = || {
        steps.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (copy, p) = scale_body(&mut m, body, factor, &Control::poll(&poll)).unwrap();
    let report = check(&m, copy, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let EntityId::Face(new_wall) = p.modified_from(Face::forward(wall).shape())[0].id else {
        unreachable!();
    };
    let EntityId::Edge(new_seam) = p.modified_from(Edge::forward(seam).shape())[0].id else {
        unreachable!();
    };
    let old = m.edge(seam).unwrap();
    let new = m.edge(new_seam).unwrap();
    let range = old.range();
    assert_eq!(new.range(), range);
    let required = factor * old.tolerance() * (1.0 + SECTION_FIT_FRACTION);
    assert!(
        new.tolerance() >= required,
        "{} < {required}",
        new.tolerance()
    );
    for v in [new.start(), new.end()] {
        assert_eq!(m.vertex(v).unwrap().tolerance(), new.tolerance());
    }

    let old_wall = m.face(wall).unwrap();
    let new_wall = m.face(new_wall).unwrap();
    assert!(new_wall.tolerance() < new.tolerance());
    let surface = m.surface(new_wall.surface()).unwrap();
    let uses = |face: &arris::topo::entity::Face, edge| {
        face.loops()
            .iter()
            .flat_map(|lp| lp.coedges())
            .filter(|coedge| coedge.edge() == edge)
            .map(|coedge| (coedge.orientation(), coedge.pcurve()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = uses(old_wall, seam);
    let after = uses(new_wall, new_seam);
    assert_eq!(before.len(), 2);
    assert_eq!(after.len(), 2);
    for (orientation, original) in before {
        let a = m.curve2(original).unwrap();
        let b = m.curve2(after[&orientation]).unwrap();
        assert!(matches!(a, Curve2::Circle { .. }));
        let Curve2::Nurbs(fit) = b else {
            panic!("the mixed chart needs a same-parameter conic fit");
        };
        assert!(fit.degree() > 1);
        let map = |t| {
            let uv = a.point(t);
            Point2::new(uv.x, factor * uv.y)
        };
        for t in [range.lo(), range.hi()] {
            assert_eq!(b.point(t), map(t));
        }
        for t in range.samples(precision.check_samples) {
            let (qa, qb) = (map(t), b.point(t));
            let d = (surface.point(qa.x, qa.y) - surface.point(qb.x, qb.y)).norm();
            assert!(d <= new.tolerance() - factor * old.tolerance());
        }
    }

    // This leaves more than the work after the final fit on this cylinder.
    let budget = steps.load(Ordering::Relaxed) - precision.check_samples as u64;
    assert!(matches!(
        rollback(&mut m, |m| scale_body(m, body, factor, &Control::budget(budget)).unwrap_err()),
        OpError::Interrupted(stop) if stop.by == Stop::Budget && stop.steps == budget
    ));
}
