use std::collections::BTreeSet;

use arris_check::classify::{Classification, classify_point};
use arris_check::{Level, check};
use arris_debug::corpus;
use arris_debug::fixtures::{self, Step};
use arris_geom::Surface;
use arris_math::Point3;
use arris_topo::EntityId;

/// Check the stock and the opening selection before running the shell through the corpus.
pub(super) fn run(name: &str, top_faces: usize) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let Step::Shell { of, openings, .. } = inputs.result else {
        panic!("{name}: expected a shell step");
    };
    let body = inputs.bodies[&of];
    let model = &inputs.model;
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");

    let top: BTreeSet<_> = model
        .faces(body)
        .unwrap()
        .into_iter()
        .filter(|face| {
            let surface = model.face(face.id).unwrap().surface();
            matches!(model.surface(surface).unwrap(), Surface::Plane { frame }
                if (frame.origin().z - 3.0).abs() <= fixture.recipe.tolerances.probe
                && frame.z().cross(&arris_math::Vec3::z()).norm() <= model.precision().angular_tolerance)
        })
        .map(|face| face.id)
        .collect();
    assert_eq!(top.len(), top_faces, "{name}");
    assert_eq!(openings.len(), top_faces, "{name}");
    let params = fixture.recipe.params_of("default").unwrap();
    let selected: BTreeSet<_> = openings
        .into_iter()
        .map(|point| {
            let [x, y, z] = point.map(|num| num.eval(&params).unwrap());
            let point = Point3::new(x, y, z);
            match classify_point(model, body, point).unwrap() {
                Classification::On(shape) => match shape.id {
                    EntityId::Face(id) => id,
                    other => panic!("{name}: {point} is on {other}, expected a face"),
                },
                other => panic!("{name}: {point} classified as {other:?}, expected a face"),
            }
        })
        .collect();
    assert_eq!(selected, top, "{name}");
    super::run(name);
}
