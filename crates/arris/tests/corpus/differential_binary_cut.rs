use arris::check::classify::Classification;
use arris::check::{Level, check};
use arris::io::body as native_body;
use arris::math::Point3;
use arris::ops::{Control, query::classify_points};
use arris::topo::Model;
use arris_debug::{
    corpus::{self, Stage},
    differential::{Outcome, judge},
    fixtures,
};

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    corpus::run(&dir, "default").unwrap();

    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let mut points = Vec::new();
    let mut classes = Vec::new();
    for (label, oracle, arris) in [
        ("m2-centre", fixtures::Class::In, Classification::Outside),
        ("o1-cap-inside", fixtures::Class::In, Classification::Inside),
        (
            "o1-cap-outside",
            fixtures::Class::Out,
            Classification::Outside,
        ),
    ] {
        let probe = expected.probes.iter().find(|p| p.label == label).unwrap();
        assert_eq!(probe.class, oracle, "{label}");
        points.push(Point3::from(probe.point));
        classes.push(Some(arris));
    }

    let mut chain = corpus::chain(&dir, "default").unwrap();
    let made = &chain.steps[&chain.result];
    let bytes = native_body::write(&chain.model, made.body, &made.provenance).unwrap();
    let mut fresh = Model::new(chain.model.precision()).unwrap();
    let imported = native_body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
    assert_eq!(imported.provenance, made.provenance);
    for (model, body) in [(&chain.model, made.body), (&fresh, imported.body)] {
        let report = check(model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        assert_eq!(
            classify_points(model, body, &points, &Control::budget(points.len() as u64)).unwrap(),
            classes
        );
    }

    assert_eq!(
        judge(name, &fixture.recipe, Ok(&fixture)),
        Outcome::KnownOracleDisagreement("m2-centre".into())
    );
    assert!(matches!(
        corpus::stages(&fixture, &chain, expected),
        Err(corpus::CorpusError::Probe { label, .. }) if label == "m2-centre"
    ));
    chain.result = "r1".into();
    assert!(matches!(
        corpus::probe_stage(&fixture, &chain, expected),
        Err(corpus::CorpusError::Probe { label, .. }) if label == "m2-centre"
    ));

    let mut stale_recipe = fixture.clone();
    stale_recipe.recipe.result = chain.result;
    let outcome = judge(name, &stale_recipe.recipe, Ok(&stale_recipe));
    assert_probe_disagreement(outcome, "m2-centre");

    let mut missing_controls = fixture.clone();
    missing_controls
        .expected
        .results
        .get_mut("default")
        .unwrap()
        .probes
        .retain(|p| p.label == "m2-centre");
    let outcome = judge(name, &missing_controls.recipe, Ok(&missing_controls));
    assert_probe_disagreement(outcome, "m2-centre");

    let mut wrong_control = fixture.clone();
    let control = wrong_control
        .expected
        .results
        .get_mut("default")
        .unwrap()
        .probes
        .iter_mut()
        .find(|p| p.label == "o1-cap-outside")
        .unwrap();
    control.class = fixtures::Class::In;
    let outcome = judge(name, &wrong_control.recipe, Ok(&wrong_control));
    assert_probe_disagreement(outcome, "o1-cap-outside");
}

fn assert_probe_disagreement(outcome: Outcome, label: &str) {
    assert!(
        matches!(&outcome, Outcome::Disagree { stage: Stage::Probes, what } if what.contains(label)),
        "{outcome}"
    );
}
