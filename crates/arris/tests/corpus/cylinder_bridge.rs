use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::Surface;
use arris::io::{body as native_body, native};
use arris::math::Point3;
use arris::ops::{Control, OpError, Stop, fuse};
use arris::topo::{Body, Edge, Model, Orientation, Shape};
use arris_debug::{corpus, fixtures};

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
    let edge = Edge::try_from(retained).unwrap().id;
    let uses: Vec<_> = model
        .faces(result.body)
        .unwrap()
        .into_iter()
        .flat_map(|f| {
            model.face(f.id).unwrap().loops().iter().flat_map(move |l| {
                l.coedges().iter().filter_map(move |u| {
                    (u.edge() == edge).then_some((f.id, f.orientation.compose(u.orientation())))
                })
            })
        })
        .collect();
    let [(a, first), (b, second)] = uses.as_slice() else {
        panic!("expected two uses of the ruling, got {uses:?}");
    };
    assert_ne!(a, b);
    assert_eq!(*first, second.flipped());
    assert!(old_wall_images.iter().all(|images| {
        images
            .iter()
            .any(|f| f.id == (*a).into() || f.id == (*b).into())
    }));

    let bytes = native_body::write(model, result.body, &result.provenance).unwrap();
    let mut imported = Model::new(model.precision()).unwrap();
    let read = native_body::read(&mut imported, &bytes, &Control::NONE).unwrap();
    assert_eq!(read.provenance, result.provenance);
    assert_eq!(assert_full(&imported, read.body, 1), result_euler);
    let fixture = fixtures::load(&dir).unwrap();
    for (model, body) in [(model, result.body), (&imported, read.body)] {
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
        ruling_of(model, body, ruling);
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
