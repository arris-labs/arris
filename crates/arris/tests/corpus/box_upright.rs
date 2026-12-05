use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::io::{body as native_body, native};
use arris::math::Point3;
use arris::ops::boolean::interferences;
use arris::ops::measure::mass_properties;
use arris::ops::query::tight_bounds;
use arris::ops::{Control, InputReason, OpError, Reason, Stop, fuse};
use arris::topo::{Body, Edge, EdgeId, Model, Orientation, Shape, provenance::audit};
use arris_debug::{corpus, fixtures};

pub(super) fn rear_edge(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let control = &Control::NONE;
    for (a, b) in [(a, b), (b, a)] {
        let mut model = inputs.model.clone();
        let [ea, eb] = [a, b].map(|body| rear_edge_of(&model, body).0);
        let pave = interferences(&model, a, b, control).unwrap();
        let block = pave
            .blocks
            .iter()
            .find(|block| block.a == (ea, 0) && block.b == (eb, 0));
        assert!(block.is_some_and(|block| block.reversed), "{pave}");

        let ticks = AtomicU64::new(0);
        let count = || {
            ticks.fetch_add(1, Ordering::Relaxed);
            false
        };
        let (body, record) = fuse(&mut model, a, b, &Control::poll(&count)).unwrap();
        audit(&model, &[a, b], body, &record).unwrap();
        let (edge, _) = rear_edge_of(&model, body);
        for source in [ea, eb] {
            let source = Shape::new(source, Orientation::Forward);
            if source.id == edge.into() {
                assert!(record.modified_from(source).is_empty());
                assert!(!record.is_deleted(source));
            } else {
                assert_eq!(
                    record.modified_from(source),
                    &[Shape::new(edge, Orientation::Forward)]
                );
            }
        }

        let bytes = native_body::write(&model, body, &record).unwrap();
        let mut read = Model::new(model.precision()).unwrap();
        let imported = native_body::read(&mut read, &bytes, control).unwrap();
        assert_eq!(record, imported.provenance);
        for (m, body) in [(&model, body), (&read, imported.body)] {
            let report = check(m, body, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
            assert_eq!(report.euler().unwrap().shells, 1);
            assert_eq!(lumps(m, body).unwrap().len(), 1);
            let (_, uses) = rear_edge_of(m, body);
            let [first, second] = uses.as_slice() else {
                panic!("expected two uses of the rear edge, got {uses:?}");
            };
            assert_eq!(*first, second.flipped());

            let expected = &fixture.expected.results["default"];
            let tolerance = &fixture.recipe.tolerances;
            let props = mass_properties(m, body, control).unwrap();
            let volume = expected.volume.unwrap();
            let area = expected.area.unwrap();
            assert!((props.volume - volume).abs() <= volume * tolerance.volume_rel);
            assert!((props.area - area).abs() <= area * tolerance.area_rel);
            let centroid = Point3::from(expected.centroid.unwrap());
            assert!((props.centroid - centroid).norm() <= tolerance.centroid_abs);
            let bounds = tight_bounds(m, body.id.into(), control).unwrap().unwrap();
            let padding = m.precision().default_tolerance;
            assert!((Point3::from(bounds.min) - Point3::new(-1.0, 0.0, 0.0)).amax() <= padding);
            assert!((Point3::from(bounds.max) - Point3::new(1.0, 3.0, 2.0)).amax() <= padding);
        }

        let mut model = inputs.model.clone();
        check_interruption(&mut model, a, b, ticks.load(Ordering::Relaxed));
    }
}

fn rear_edge_of(model: &Model, body: Body) -> (EdgeId, Vec<Orientation>) {
    let point = Point3::new(0.0, 2.0, 0.0);
    let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
        panic!("expected an edge at the bottom rear point");
    };
    let edge = Edge::try_from(shape).unwrap().id;
    let mut uses = Vec::new();
    for face in model.faces(body).unwrap() {
        for coedge in model
            .face(face.id)
            .unwrap()
            .loops()
            .iter()
            .flat_map(|l| l.coedges())
        {
            if coedge.edge() == edge {
                uses.push(face.orientation.compose(coedge.orientation()));
            }
        }
    }
    (edge, uses)
}

fn check_interruption(model: &mut Model, a: Body, b: Body, ticks: u64) {
    let before = native::to_bytes(model).unwrap();
    for at in [0, ticks / 2, ticks - 1] {
        let polls = AtomicU64::new(0);
        let stop = || polls.fetch_add(1, Ordering::Relaxed) >= at;
        for (control, cause) in [
            (Control::budget(at), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let Err(OpError::Interrupted(interrupted)) = fuse(model, a, b, &control) else {
                panic!("expected interruption at tick {at} of {ticks}");
            };
            assert_eq!(interrupted.by, cause);
            if cause == Stop::Budget {
                assert_eq!(interrupted.steps, at);
            }
            assert_eq!(native::to_bytes(model).unwrap(), before);
        }
    }
}

pub(super) fn exposed_join(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let before = native::to_bytes(&model).unwrap();
    for (a, b) in [(a, b), (b, a)] {
        let error = fuse(&mut model, a, b, &Control::NONE).unwrap_err();
        assert!(
            matches!(
                error,
                OpError::Degenerate {
                    reason: Reason::Input(InputReason::NonManifold),
                    ..
                }
            ),
            "{error}"
        );
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }
}
