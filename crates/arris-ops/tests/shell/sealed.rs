use std::f64::consts::SQRT_2;
use std::sync::atomic::{AtomicU64, Ordering};

use arris_debug::unmetered::transform;
use arris_debug::{corpus, fixtures};
use arris_io::{body as native_body, native};
use arris_math::{Isometry, UnitVec3, Vec3, nalgebra::UnitQuaternion};
use arris_ops::{Control, Stop, offset_faces, shell as metered_shell};
use arris_topo::builder::{Assembly, Builder, EdgeSpec, FaceSpec, KeepGeometry, VertexSpec};
use arris_topo::entity::BodyKind;

use super::*;

const CAP: Point3 = Point3::new(0.0, 0.0, 3.0);

fn stock() -> (Model, Body) {
    let dir = fixtures::corpus_root().join("shell/vanishing-rim");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    (inputs.model, inputs.bodies["stock"])
}

fn poses() -> [Isometry; 3] {
    [
        Isometry::identity(),
        Isometry::new(
            UnitQuaternion::from_axis_angle(
                &UnitVec3::new_normalize(Vec3::new(2.0, -3.0, 5.0)),
                0.61,
            ),
            Vec3::new(-15.0, 6.0, 23.0),
        ),
        Isometry::new(
            UnitQuaternion::from_axis_angle(
                &UnitVec3::new_normalize(Vec3::new(4.0, 1.0, -2.0)),
                2.1,
            ),
            Vec3::new(700.0, -850.0, 1100.0),
        ),
    ]
}

#[test]
fn the_sealed_cap_and_inner_intersections_keep_their_origins_in_rigid_poses() {
    for pose in poses() {
        let (mut m, input) = stock();
        let body = transform(&mut m, input, &pose).unwrap().0;
        let opening = face_at(&m, body, pose.apply(CAP));
        let (out, record) = shell(&mut m, body, &[opening], 1.0, ShellSide::Inward).unwrap();
        assert_clean(&m, body, out, &record);

        let shells = m.shells(out).unwrap();
        assert_eq!(shells.len(), 2);
        let source_faces = m.faces(body).unwrap();
        assert_eq!(m.shell(shells[0].id).unwrap().faces(), source_faces);
        assert_eq!(record.modified_from(opening.shape()), [opening.shape()]);
        assert!(record.generated_from(opening.shape()).is_empty());
        assert_eq!(record.generated_from(body.shape()), [shells[1].shape()]);
        assert_eq!(record.deleted().count(), 0);

        let ridge_height = 7.0 - 3.9 - SQRT_2;
        let ridge = on(&m, out, pose.apply(Point3::new(0.0, 0.0, ridge_height)));
        let ridge_end = on(&m, out, pose.apply(Point3::new(1.0, 0.0, ridge_height)));
        assert!(matches!(ridge.id, EntityId::Edge(_)));
        assert!(matches!(ridge_end.id, EntityId::Vertex(_)));
        let bevels = [
            Point3::new(0.0, -2.0, 1.1),
            Point3::new(0.0, 2.0, 1.1),
            Point3::new(3.0, 0.0, 1.1),
        ]
        .map(|at| face_at(&m, body, pose.apply(at)).id);
        let origins_of = |entity| {
            source_faces
                .iter()
                .filter(|face| {
                    record
                        .generated_from(face.shape())
                        .iter()
                        .any(|s| s.id == entity)
                })
                .map(|face| face.id)
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(origins_of(ridge.id), [bevels[0], bevels[1]].into());
        assert_eq!(origins_of(ridge_end.id), bevels.into());
        for (outer, inner) in [
            (Point3::new(5.0, 0.0, -3.0), Point3::new(4.0, 0.0, -2.0)),
            (Point3::new(5.0, 4.0, -3.0), Point3::new(4.0, 3.0, -2.0)),
        ] {
            let outer = on(&m, body, pose.apply(outer));
            let inner = on(&m, out, pose.apply(inner));
            assert_eq!(record.modified_from(outer), [outer]);
            assert_eq!(record.generated_from(outer), [inner]);
        }

        let bytes = native_body::write(&m, out, &record).unwrap();
        let mut read = Model::default();
        let imported = native_body::read(&mut read, &bytes, &Control::NONE).unwrap();
        let report = check(&read, imported.body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        assert_eq!(imported.provenance, record);
        let mapped = imported.translated(&Default::default());
        let cap = imported.map.map(opening.shape()).unwrap();
        let void = imported.map.map(shells[1].shape()).unwrap();
        assert_eq!(mapped.modified_from(cap), [cap]);
        assert_eq!(mapped.generated_from(body.shape()), [void]);
        assert_eq!(mapped, record.mapped(&imported.map));
        assert_eq!(on(&read, imported.body, pose.apply(CAP)).id, cap.id);
        for (point, expected) in [
            (Point3::new(0.0, 0.0, 2.75), Classification::Inside),
            (Point3::origin(), Classification::Outside),
        ] {
            assert_eq!(
                classify_point(&read, imported.body, pose.apply(point)).unwrap(),
                expected,
            );
        }
        let measured = mass_properties(&read, imported.body).unwrap();
        let tol = m.precision().default_tolerance;
        assert!((measured.volume - 198.39425099390857).abs() <= tol);
        assert!((measured.area - 403.6391022698653).abs() <= tol);
        assert!(
            (measured.centroid - pose.apply(Point3::new(0.0, 0.0, -1.1328399961517155))).norm()
                <= tol
        );
    }
}

fn unequal_tolerances(m: &mut Model, body: Body, opening: Face, floor: Face, wide: f64) -> Body {
    let (mut specs, index) = Assembly::of_body(m, body, &mut KeepGeometry).unwrap();
    for (face, face_tol) in [(opening, wide / 4.0), (floor, wide / 8.0)] {
        let (s, f) = index.faces[&face.id];
        let FaceSpec::New { tolerance, .. } = &mut specs.shells[s][f] else {
            unreachable!()
        };
        *tolerance = face_tol;
        for (i, use_) in m.face(face.id).unwrap().loops()[0]
            .coedges()
            .iter()
            .enumerate()
        {
            let edge_tol = if i == 0 { 2.0 * face_tol } else { face_tol };
            let EdgeSpec::New { tolerance, .. } = &mut specs.edges[index.edges[&use_.edge()]]
            else {
                unreachable!()
            };
            *tolerance = edge_tol;
            let edge = m.edge(use_.edge()).unwrap();
            for id in [edge.start(), edge.end()] {
                let VertexSpec::New { tolerance, .. } = &mut specs.vertices[index.vertices[&id]]
                else {
                    unreachable!()
                };
                *tolerance = tolerance.max(2.0 * edge_tol);
            }
        }
    }
    Builder::assemble(m, m.precision().default_tolerance, specs)
        .unwrap()
        .0
        .finish(m, BodyKind::Solid)
        .unwrap()
        .body
}

#[test]
fn the_rim_must_resolve_below_the_opening_and_the_cavity_must_have_volume() {
    for pose in poses() {
        let (mut m, stock) = stock();
        let body = transform(&mut m, stock, &pose).unwrap().0;
        let opening = face_at(&m, body, pose.apply(CAP));
        let floor = face_at(&m, body, pose.apply(Point3::new(0.0, 0.0, -3.0)));
        let wide = 300.0 * m.precision().default_tolerance;
        let unequal = unequal_tolerances(&mut m, body, opening, floor, wide);
        let at_clearance = |gap| (0.1 + gap) / SQRT_2;
        for (body, thickness, shells) in [
            (body, 0.05, 1),
            (body, at_clearance(-wide), 1),
            (body, at_clearance(0.0), 0),
            (body, 0.1, 2),
            (body, at_clearance(wide), 2),
            (unequal, at_clearance(wide), 0),
            (unequal, at_clearance(4.0 * wide), 2),
            (unequal, 3.0, 0),
        ] {
            let opening = face_at(&m, body, pose.apply(CAP));
            let before = native::to_bytes(&m).unwrap();
            let result = shell(&mut m, body, &[opening], thickness, ShellSide::Inward);
            if shells == 0 {
                let walls = m
                    .faces(body)
                    .unwrap()
                    .into_iter()
                    .filter(|f| f.id != opening.id)
                    .collect::<Vec<_>>();
                let original =
                    offset_faces(&mut m, body, &walls, -thickness, &Control::NONE).unwrap_err();
                assert!(
                    matches!(&original, OpError::Degenerate {
                    reason: Reason::Offset(OffsetReason::Vanishes), entities
                } if !entities.is_empty()),
                    "{original:?}"
                );
                assert_eq!(result.unwrap_err(), original);
                assert_eq!(native::to_bytes(&m).unwrap(), before);
            } else {
                let (out, record) = result.unwrap();
                assert_clean(&m, body, out, &record);
                assert_eq!(
                    m.shells(out).unwrap().len(),
                    shells,
                    "thickness {thickness}"
                );
            }
        }
    }
}

#[test]
fn interruption_rolls_back_the_sealed_cavity_and_retry_reuses_its_ids() {
    let (mut m, body) = stock();
    let opening = face_at(&m, body, CAP);
    let before = native::to_bytes(&m).unwrap();
    let steps = AtomicU64::new(0);
    let poll = || {
        steps.fetch_add(1, Ordering::Relaxed);
        false
    };
    let run = |m: &mut Model, control: &Control<'_>| {
        metered_shell(m, body, &[opening], 1.0, ShellSide::Inward, control)
    };
    let mut baseline = m.clone();
    let expected = run(&mut baseline, &Control::poll(&poll)).unwrap();
    let last = steps.load(Ordering::Relaxed) - 1;

    let asked = AtomicU64::new(0);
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
