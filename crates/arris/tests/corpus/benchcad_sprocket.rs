use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point};
use arris::io::{body as body_bytes, native};
use arris::math::{Isometry, Point3, UnitVec3, Vec3, nalgebra::UnitQuaternion};
use arris::ops::measure::mass_properties;
use arris::ops::{BlendReason, Control, OpError, Reason, Stop, chamfer, transform};
use arris::topo::{Body, Edge, EntityId, Face, Model, Orientation, Provenance, Shape};
use arris_debug::{corpus, fixtures};

pub(super) fn point_contact(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let stock = inputs.bodies["prism"];
    full(&inputs.model, stock);
    let fixtures::Step::Chamfer {
        edges, distance, ..
    } = inputs.result
    else {
        panic!("expected a chamfer");
    };
    let params = fixture.recipe.params_of("default").unwrap();
    let [a, b] = edges.as_slice() else {
        panic!("expected two selected edges");
    };
    let points =
        [a, b].map(|coords| Point3::from(coords.each_ref().map(|n| n.eval(&params).unwrap())));
    let distance = distance.eval(&params).unwrap();
    let selected = points.map(|p| edge_at(&inputs.model, stock, p));

    let mut model = inputs.model.clone();
    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (result, record) = chamfer(
        &mut model,
        stock,
        &selected,
        distance,
        &Control::poll(&count),
    )
    .unwrap();
    check_origins(&model, stock, result, selected, &record);
    check_read_back(&model, result, &record, &fixture, Isometry::identity());

    let mut repeated = inputs.model;
    check_interruption(
        &mut repeated,
        stock,
        selected,
        distance,
        ticks.load(Ordering::Relaxed),
    );
    let reverse = [selected[1], selected[0]];
    let (same, repeated_record) =
        chamfer(&mut repeated, stock, &reverse, distance, &Control::NONE).unwrap();
    assert_eq!((same, repeated_record), (result, record));
    assert_eq!(
        native::to_bytes(&model).unwrap(),
        native::to_bytes(&repeated).unwrap()
    );

    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::repeat(1.0)), 0.6),
        Vec3::new(7.0, -4.0, 11.0),
    );
    let (moved, _) = transform(&mut model, stock, &pose, &Control::NONE).unwrap();
    full(&model, moved);
    let selected = points.map(|p| edge_at(&model, moved, pose.apply(p)));
    let (result, record) = chamfer(&mut model, moved, &selected, distance, &Control::NONE).unwrap();
    check_origins(&model, moved, result, selected, &record);
    check_read_back(&model, result, &record, &fixture, pose);
}

fn edge_at(model: &Model, body: Body, point: Point3) -> Edge {
    let mut edges = model.edges(body).unwrap().into_iter().filter(|e| {
        let edge = model.edge(e.id).unwrap();
        let (curve, range) = edge.curve().unwrap();
        (model.curve(curve).unwrap().point(range.midpoint()) - point).norm() <= edge.tolerance()
    });
    let edge = edges.next().expect("an edge at the fixture midpoint");
    assert!(edges.next().is_none(), "ambiguous edge at {point}");
    edge
}

fn full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn face_uses(model: &Model, face: Face, edge: Edge) -> bool {
    model
        .face(face.id)
        .unwrap()
        .loops()
        .iter()
        .any(|l| l.coedges().iter().any(|c| c.edge() == edge.id))
}

fn check_origins(model: &Model, stock: Body, result: Body, [a, b]: [Edge; 2], record: &Provenance) {
    use arris::topo::provenance::audit;

    audit(model, &[stock], result, record).unwrap();
    let [old_cap] = model
        .faces(stock)
        .unwrap()
        .into_iter()
        .filter(|&f| face_uses(model, f, a) && face_uses(model, f, b))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let [cap] = record.modified_from(Shape::new(old_cap.id, Orientation::Forward)) else {
        panic!("expected one retained cap: {record}");
    };
    let cap = Face::try_from(*cap).unwrap();
    let origins = [a, b].map(|edge| Shape::new(edge.id, Orientation::Forward));
    for origin in origins {
        assert!(record.is_deleted(origin));
        let contacts = record
            .generated_from(origin)
            .iter()
            .filter_map(|s| Edge::try_from(*s).ok())
            .filter(|&e| face_uses(model, cap, e))
            .count();
        assert_eq!(contacts, 1, "one cap contact from {origin}");
    }
    let shared = record.generated_pair(origins[0], origins[1]);
    assert_eq!(
        shared
            .iter()
            .filter(|s| matches!(s.id, EntityId::Edge(_)))
            .count(),
        1
    );
    assert_eq!(
        shared
            .iter()
            .filter(|s| matches!(s.id, EntityId::Vertex(_)))
            .count(),
        2
    );
}

fn check_read_back(
    model: &Model,
    body: Body,
    record: &Provenance,
    fixture: &fixtures::Fixture,
    pose: Isometry,
) {
    full(model, body);
    let mut read = Model::new(model.precision()).unwrap();
    let bytes = body_bytes::write(model, body, record).unwrap();
    let imported = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
    assert_eq!(&imported.provenance, record);
    full(&read, imported.body);
    let measured = mass_properties(&read, imported.body, &Control::NONE).unwrap();
    let params = fixture.recipe.params_of("default").unwrap();
    let analytic = &fixture.recipe.analytic;
    let eval = |n: &fixtures::Num| n.eval(&params).unwrap();
    let volume = eval(analytic.volume.as_ref().unwrap());
    let area = eval(analytic.area.as_ref().unwrap());
    let centroid = pose.apply(Point3::from(
        analytic.centroid.as_ref().unwrap().each_ref().map(eval),
    ));
    assert!((measured.volume - volume).abs() <= fixture.recipe.tolerances.volume_rel * volume);
    assert!((measured.area - area).abs() <= fixture.recipe.tolerances.area_rel * area);
    assert!((measured.centroid - centroid).norm() <= fixture.recipe.tolerances.centroid_abs);
    for probe in &fixture.expected.results["default"].probes {
        let point = pose.apply(Point3::from(probe.point));
        let class = match classify_point(&read, imported.body, point).unwrap() {
            Classification::Inside => fixtures::Class::In,
            Classification::Outside => fixtures::Class::Out,
            Classification::On(_) => fixtures::Class::On,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}

fn check_interruption(
    model: &mut Model,
    stock: Body,
    selected: [Edge; 2],
    distance: f64,
    ticks: u64,
) {
    let before = native::to_bytes(model).unwrap();
    for at in 0..ticks {
        let polls = AtomicU64::new(0);
        let stop = || polls.fetch_add(1, Ordering::Relaxed) >= at;
        for (control, cause) in [
            (Control::budget(at), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let Err(OpError::Interrupted(interrupted)) =
                chamfer(model, stock, &selected, distance, &control)
            else {
                panic!("expected interruption at tick {at}");
            };
            assert_eq!(interrupted.by, cause);
            if cause == Stop::Budget {
                assert_eq!(interrupted.steps, at);
            }
            assert_eq!(native::to_bytes(model).unwrap(), before);
        }
    }
    let error = chamfer(model, stock, &selected, 5.0, &Control::NONE).unwrap_err();
    assert!(
        matches!(
            error,
            OpError::Degenerate {
                reason: Reason::Blend(BlendReason::TooLarge),
                ..
            }
        ),
        "{error}"
    );
    assert_eq!(native::to_bytes(model).unwrap(), before);
}
