use arris::Control;
use arris::check::{Classification, Level, check, classify_point};
use arris::math::{
    Isometry, Point3, Vec3,
    nalgebra::{Quaternion, UnitQuaternion},
};
use arris::ops::measure::mass_properties;
use arris::ops::{fillet, transform};
use arris::topo::{Body, Edge, Model, provenance};
use arris_debug::prop::twin::nurbs_twin_faces;
use arris_debug::testing::{close_to, fitted_rel};
use arris_debug::{corpus, fixtures};

pub(super) fn fillet_both(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let analytic = corpus::chain(&dir, "default").unwrap();
    let (analytic_body, analytic_report) = corpus::check_stage(&fixture, &analytic).unwrap();
    assert!(analytic_report.unchecked().is_empty(), "{analytic_report}");
    corpus::counts_stage(&fixture, &analytic, &analytic_report, expected).unwrap();
    corpus::measure_stage(&fixture, &analytic, expected).unwrap();
    corpus::probe_stage(&fixture, &analytic, expected).unwrap();
    corpus::provenance_stage(&fixture, &analytic).unwrap();
    let analytic_mass = mass_properties(&analytic.model, analytic_body, &Control::NONE).unwrap();

    let inputs = corpus::inputs(&dir, "default").unwrap();
    let fixtures::Step::Fillet { edges, radius, .. } = inputs.result else {
        panic!("expected a fillet");
    };
    let params = fixture.recipe.params_of("default").unwrap();
    let [point] = edges.as_slice() else {
        panic!("expected one fillet edge");
    };
    let point = Point3::from(point.each_ref().map(|n| n.eval(&params).unwrap()));
    let mut model = inputs.model;
    let (body, _) = transform(
        &mut model,
        inputs.bodies["part"],
        &draw_pose(),
        &Control::NONE,
    )
    .unwrap();
    let report = check(&model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let edge = edge_at(&model, body, point);
    let incident: Vec<_> = model
        .edge_uses(edge.id)
        .unwrap()
        .iter()
        .map(|use_| use_.face)
        .collect();
    let faces: [_; 2] = incident.try_into().expect("two faces at the junction");
    let twin = nurbs_twin_faces(&mut model, body, &faces).unwrap();
    let report = check(&model, twin, Level::Fast);
    assert!(report.is_ok(), "{report}");
    let selected = edge_at(&model, twin, point);
    let (result, record) = fillet(
        &mut model,
        twin,
        &[selected],
        radius.eval(&params).unwrap(),
        &Control::NONE,
    )
    .expect("the closed cone–cylinder fillet should build on its NURBS twins");

    let report = check(&model, result, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert_eq!(report.euler(), analytic_report.euler());
    provenance::audit(&model, &[twin], result, &record).unwrap();
    let mass = mass_properties(&model, result, &Control::NONE).unwrap();
    let rel = fitted_rel(&model, &analytic_mass);
    assert!(close_to(
        mass.volume,
        analytic_mass.volume,
        analytic_mass.volume,
        rel
    ));
    assert!(close_to(
        mass.area,
        analytic_mass.area,
        analytic_mass.area,
        rel
    ));
}

/// The property printed a unit quaternion. Preserve its bits for the
/// twin: the recipe's axis–angle conversion rounds the lower endpoint
/// of the mirrored contact trim in the other direction.
fn draw_pose() -> Isometry {
    Isometry::new(
        UnitQuaternion::new_unchecked(Quaternion::new(
            -0.8376785548808714,
            0.3954429922613625,
            -0.36155115893635337,
            0.10583117705031428,
        )),
        Vec3::new(34.987307035295345, 3.656213938068909, 23.131308027878603),
    )
}

fn edge_at(model: &Model, body: Body, point: Point3) -> Edge {
    let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
        panic!("expected the fillet junction at {point}");
    };
    Edge::try_from(shape).expect("the fillet junction is an edge")
}
