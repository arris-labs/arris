use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::Surface;
use arris::io::{body as native_body, native};
use arris::math::Point3;
use arris::ops::{Control, OpError, Stop, fuse};
use arris::topo::{Body, Edge, FaceId, Model, Orientation, Provenance, Shape};
use arris_debug::{corpus, fixtures, oracle};

pub(super) fn contact_ruling(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let chain = corpus::chain(&dir, "default").unwrap();
    let model = &chain.model;
    let pair = &chain.steps["pair"];
    let result = &chain.steps["result"];
    assert_full(model, pair.body, 2);
    let result_euler = assert_full(model, result.body, 1);
    let ruling = Point3::new(0.0, 0.0, chain.params["h"] / 2.0);
    let seam = ruling_of(model, chain.steps["left"].body, ruling);
    let retained = ruling_of(model, result.body, ruling);
    let history = pair.provenance.then(&result.provenance);
    if retained == seam {
        assert!(!history.is_deleted(seam));
    } else {
        assert_eq!(history.modified_from(seam), &[retained]);
    }

    let mut old_wall_images = Vec::new();
    for source in ["right", "left", "bridge"] {
        let wall = model
            .faces(chain.steps[source].body)
            .unwrap()
            .into_iter()
            .find(|f| {
                let surface = model.face(f.id).unwrap().surface();
                matches!(model.surface(surface).unwrap(), Surface::Cylinder { .. })
            })
            .unwrap();
        let wall = Shape::new(wall.id, Orientation::Forward);
        assert!(history.generated_from(wall).contains(&retained), "{source}");
        if source != "bridge" {
            old_wall_images.push(history.modified_from(wall));
        }
    }
    let [a, b] = assert_shared_ruling(model, result.body, retained);
    assert!(
        old_wall_images
            .iter()
            .all(|images| { images.iter().any(|f| f.id == a.into() || f.id == b.into()) })
    );

    let fixture = fixtures::load(&dir).unwrap();
    let (imported, imported_body) =
        native_round_trip(model, result.body, &result.provenance, result_euler);
    check_measures(&fixture, &imported, imported_body);
    ruling_of(&imported, imported_body, ruling);

    let mut operands = Model::new(model.precision()).unwrap();
    let read = |operand: &corpus::Made, into: &mut Model| {
        let bytes = native_body::write(model, operand.body, &operand.provenance).unwrap();
        native_body::read(into, &bytes, &Control::NONE)
            .unwrap()
            .body
    };
    let pair = read(pair, &mut operands);
    let bridge = read(&chain.steps["bridge"], &mut operands);
    assert_full(&operands, pair, 2);
    assert_full(&operands, bridge, 1);
    for (order, a, b) in [("forward", pair, bridge), ("reversed", bridge, pair)] {
        let (body, provenance) = fuse(&mut operands, a, b, &Control::NONE).unwrap();
        assert_eq!(assert_full(&operands, body, 1), result_euler);
        assert_shared_ruling(&operands, body, ruling_of(&operands, body, ruling));
        let (imported, imported_body) =
            native_round_trip(&operands, body, &provenance, result_euler);
        check_measures(&fixture, &imported, imported_body);
        assert_shared_ruling(
            &imported,
            imported_body,
            ruling_of(&imported, imported_body, ruling),
        );
        let step = arris::io::step::write(&operands, &[body]).unwrap();
        oracle::compare_dir(
            &dir,
            &step,
            None,
            &format!("cylinder-bridge-native-{order}"),
        )
        .unwrap();
    }

    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let mut scratch = inputs.model.clone();
    let polls = AtomicU64::new(0);
    let count = || {
        polls.fetch_add(1, Ordering::Relaxed);
        false
    };
    fuse(&mut scratch, a, b, &Control::poll(&count)).unwrap();
    let last = polls.into_inner() - 1;
    let mut model = inputs.model;
    let before = native::to_bytes(&model).unwrap();
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= last;
    for (control, cause) in [
        (Control::budget(last), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let Err(OpError::Interrupted(stop)) = fuse(&mut model, a, b, &control) else {
            panic!("expected late interruption");
        };
        assert_eq!(stop.by, cause);
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }
}

pub(super) fn shared_ruling(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let model = &chain.model;
    let result = &chain.steps["result"];
    assert_full(model, chain.steps["pair"].body, 2);
    let euler = assert_full(model, result.body, 1);
    let (imported, imported_body) =
        native_round_trip(model, result.body, &result.provenance, euler);
    check_measures(&fixture, &imported, imported_body);
    let ruling = fixture.expected.results["default"]
        .probes
        .iter()
        .find(|probe| probe.label == "on_ruling")
        .unwrap()
        .point
        .into();
    for (model, body) in [(model, result.body), (&imported, imported_body)] {
        assert_shared_ruling(model, body, ruling_of(model, body, ruling));
    }
}

pub(super) fn offset(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let model = &chain.model;
    let result = &chain.steps["result"];
    assert_full(model, chain.steps["pair"].body, 2);
    let euler = assert_full(model, result.body, 1);
    let (imported, imported_body) =
        native_round_trip(model, result.body, &result.provenance, euler);
    check_measures(&fixture, &imported, imported_body);
    if let Some(probe) = fixture.expected.results["default"]
        .probes
        .iter()
        .find(|probe| probe.label == "on_ruling")
    {
        for (model, body) in [(model, result.body), (&imported, imported_body)] {
            let ruling = ruling_of(model, body, probe.point.into());
            let uses = ruling_uses(model, body, ruling);
            let [(a, first), (b, second)] = uses.as_slice() else {
                panic!("expected two uses of the exposed seam, got {uses:?}");
            };
            assert_eq!(*first, second.flipped());
            // Both uses are on the left cylinder. The touching right wall
            // has no trim on the ruling in this offset.
            assert_eq!(
                model.face(*a).unwrap().surface(),
                model.face(*b).unwrap().surface()
            );
        }
    }
}

fn native_round_trip(
    model: &Model,
    body: Body,
    provenance: &Provenance,
    euler: arris::topo::euler::EulerLine,
) -> (Model, Body) {
    let bytes = native_body::write(model, body, provenance).unwrap();
    let mut imported = Model::new(model.precision()).unwrap();
    let read = native_body::read(&mut imported, &bytes, &Control::NONE).unwrap();
    assert_eq!(&read.provenance, provenance);
    assert_eq!(assert_full(&imported, read.body, 1), euler);
    (imported, read.body)
}

fn check_measures(fixture: &fixtures::Fixture, model: &Model, body: Body) {
    let props = arris::ops::measure::mass_properties(model, body, &Control::NONE).unwrap();
    let expected = &fixture.expected.results["default"];
    assert!(
        (props.volume / expected.volume.unwrap() - 1.0).abs()
            <= fixture.recipe.tolerances.volume_rel
    );
    assert!(
        (props.area / expected.area.unwrap() - 1.0).abs() <= fixture.recipe.tolerances.area_rel
    );
    assert!(
        (props.centroid - Point3::from(expected.centroid.unwrap())).norm()
            <= fixture.recipe.tolerances.centroid_abs
    );
    for probe in &expected.probes {
        let actual = classify_point(model, body, Point3::from(probe.point)).unwrap();
        let class = match actual {
            Classification::Inside => fixtures::Class::In,
            Classification::Outside => fixtures::Class::Out,
            Classification::On(_) => fixtures::Class::On,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}

fn ruling_uses(model: &Model, body: Body, ruling: Shape) -> Vec<(FaceId, Orientation)> {
    let edge = Edge::try_from(ruling).unwrap().id;
    model
        .faces(body)
        .unwrap()
        .into_iter()
        .flat_map(|f| {
            model.face(f.id).unwrap().loops().iter().flat_map(move |l| {
                l.coedges().iter().filter_map(move |u| {
                    (u.edge() == edge).then_some((f.id, f.orientation.compose(u.orientation())))
                })
            })
        })
        .collect()
}

fn assert_shared_ruling(model: &Model, body: Body, ruling: Shape) -> [FaceId; 2] {
    let uses = ruling_uses(model, body, ruling);
    let [(a, first), (b, second)] = uses.as_slice() else {
        panic!("expected two uses of the ruling, got {uses:?}");
    };
    assert_ne!(
        model.face(*a).unwrap().surface(),
        model.face(*b).unwrap().surface()
    );
    assert_eq!(*first, second.flipped());
    [*a, *b]
}

fn ruling_of(model: &Model, body: Body, point: Point3) -> Shape {
    let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
        panic!("expected a ruling at {point}");
    };
    Shape::new(Edge::try_from(shape).unwrap().id, Orientation::Forward)
}

fn assert_full(model: &Model, body: Body, count: usize) -> arris::topo::euler::EulerLine {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let euler = report.euler().unwrap();
    assert_eq!(euler.shells, count);
    assert_eq!(euler.genus, 0);
    assert_eq!(lumps(model, body).unwrap().len(), count);
    euler
}
