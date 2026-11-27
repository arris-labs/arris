use arris::check::{Classification, Level, Report, check, classify_point, lumps};
use arris::io::step;
use arris::math::Point3;
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, interference, tight_bounds};
use arris::ops::{Control, InputReason, OpError, Reason};
use arris::topo::{Body, EntityId, Model};
use arris_debug::corpus::{self, CorpusError, Inputs};
use arris_debug::fixtures::{self, Class};

fn inputs(name: &str) -> Inputs {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    full(&inputs.model, a);
    full(&inputs.model, b);
    inputs
}

fn full(model: &Model, body: Body) -> Report {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    report
}

/// The refusal names source topology at the audited contact.
pub(super) fn same_lump(name: &str, contact: [f64; 3]) {
    let inputs = inputs(name);
    let mut model = inputs.model.clone();
    let result = inputs.run_result(&mut model, &Control::NONE);
    let Err(CorpusError::Op {
        source:
            OpError::Degenerate {
                reason: Reason::Input(InputReason::NonManifold),
                entities,
            },
        ..
    }) = result
    else {
        panic!("{name}: expected the same-lump refusal, got {result:?}");
    };
    let (a, b) = inputs.operands().unwrap();
    let sources = [a, b].map(|body| model.closure(body).unwrap());
    let contact = Point3::from(contact);
    let at_contact = |id| match id {
        EntityId::Vertex(id) => {
            if !sources.iter().any(|s| s.vertices.contains(&id)) {
                return false;
            }
            let vertex = model.vertex(id).unwrap();
            (vertex.point() - contact).norm() <= vertex.tolerance()
        }
        EntityId::Edge(id) => {
            if !sources.iter().any(|s| s.edges.contains(&id)) {
                return false;
            }
            let edge = model.edge(id).unwrap();
            let Some((curve, range)) = edge.curve() else {
                return false;
            };
            let curve = model.curve(curve).unwrap();
            let projection = curve.project(contact).unwrap();
            let nearest = range.clamp(projection.t);
            (curve.eval(nearest).point - contact).norm() <= edge.tolerance()
        }
        _ => false,
    };
    assert!(
        entities.iter().any(|entity| at_contact(entity.id)),
        "{name}: no source edge or vertex at {contact} in {entities:?}"
    );
}

/// A through-cut that separates the material keeps one closed shell per
/// lump. Check each STEP root separately when the contact is copied.
pub(super) fn separate_lumps(name: &str, removed_volume: f64, bounds: [[f64; 3]; 2]) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let want = &fixture.expected.results["default"];
    let tolerance = fixture.recipe.tolerances;
    let inputs = inputs(name);
    let mut model = inputs.model.clone();
    let (a, b) = inputs.operands().unwrap();
    let overlap = interference(&model, a, b, &Control::NONE).unwrap();
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = overlap
    else {
        panic!("{name}: expected partial overlap, got {overlap:?}");
    };
    assert!((volume - removed_volume).abs() <= removed_volume * tolerance.volume_rel);

    let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
    let report = full(&model, result.body);
    let partition = lumps(&model, result.body).unwrap();
    assert_eq!(partition.len(), want.counts.solids, "{name}: lump count");
    assert_eq!(model.shells(result.body).unwrap().len(), want.counts.shells);
    assert_eq!(report.euler().unwrap().genus, 0);

    let properties = mass_properties(&model, result.body, &Control::NONE).unwrap();
    let volume = want.volume.unwrap();
    let area = want.area.unwrap();
    assert!((properties.volume - volume).abs() <= volume * tolerance.volume_rel);
    assert!((properties.area - area).abs() <= area * tolerance.area_rel);
    assert!(
        (properties.centroid - Point3::from(want.centroid.unwrap())).norm()
            <= tolerance.centroid_abs
    );
    let actual = tight_bounds(&model, result.body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    for (actual, expected) in [actual.min, actual.max].into_iter().zip(bounds) {
        assert!((Point3::from(actual) - Point3::from(expected)).norm() <= tolerance.probe);
    }
    for probe in &want.probes {
        let class = classify_point(&model, result.body, Point3::from(probe.point)).unwrap();
        let actual = match class {
            Classification::Inside => Class::In,
            Classification::Outside => Class::Out,
            Classification::On(_) => Class::On,
        };
        assert_eq!(actual, probe.class, "{name}: {}", probe.label);
    }

    let text = step::write(&model, &[result.body]).unwrap();
    let mut back_model = Model::default();
    let options = step::ReadOptions {
        heal: step::Heal::Off,
        ..Default::default()
    };
    let back = step::read(&mut back_model, &text, &options, &Control::NONE).unwrap();
    assert_eq!(back.solids.len(), partition.len());
    for root in back.solids {
        let body = root.result.unwrap().body;
        full(&back_model, body);
        assert_eq!(lumps(&back_model, body).unwrap().len(), 1);
    }
}
