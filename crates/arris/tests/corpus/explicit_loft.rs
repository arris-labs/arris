//! Pinned Arris Gym three-section reductions (ADR-0129).

use arris::check::{Level, check};
use arris::geom::{Profile, ProfileLoop};
use arris::math::{Control, Frame, Point2, Point3, Vec3};
use arris::ops::{loft_with_section_parameters, measure::mass_properties, query::tight_bounds};
use arris::topo::{Body, IdMap, Model};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native, step};

/// Rebuild the Python bounds fixture from its pinned section recipe.
#[test]
fn loft_gym_venturi_matches_dump() {
    let dir = fixtures::corpus_root().join("query/gym-tilted-circle-loft");
    let mut recipe: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("sections.json")).unwrap()).unwrap();
    let circles: [([f64; 3], [f64; 3], f64); 3] =
        serde_json::from_value(recipe["sections"].take()).unwrap();
    let parameters: [f64; 3] = serde_json::from_value(recipe["section_parameters"].take()).unwrap();
    let sections = circles.map(|(origin, normal, radius)| Profile {
        plane: Frame::new(
            Point3::from(origin),
            Vec3::from(normal),
            Vec3::new(-normal[1], normal[0], 0.0),
        )
        .unwrap(),
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius,
        },
        holes: vec![],
    });
    let mut model = Model::default();
    let (loft, record) =
        loft_with_section_parameters(&mut model, &sections, &parameters, &Control::NONE).unwrap();
    let expected = std::fs::read_to_string(dir.join("dump.txt")).unwrap();
    assert_eq!(dump_text(&model, loft).unwrap(), expected);

    let bytes = body::write(&model, loft, &record).unwrap();
    let mut restored = Model::default();
    let imported = body::read(&mut restored, &bytes, &Control::NONE).unwrap();
    assert_eq!(dump_text(&restored, imported.body).unwrap(), expected);
    assert_eq!(imported.translated(&IdMap::default()), record);
}

struct GymMeasures {
    volume: f64,
    area: f64,
    centroid: Point3,
    bounds: [[f64; 3]; 2],
}

// Arris Gym ba2c8496c328b3d7ca205958bc486b1a50a43346,
// tests/fixtures/regression/arris-loft-three-{rectangles,tooth-outlines}/expected.json.
pub(super) fn rectangles(name: &str) {
    run(
        name,
        GymMeasures {
            volume: 56.712614267518845,
            area: 114.68808025123413,
            centroid: Point3::new(0.8315286526166853, 0.23721052370028997, 3.1545373711688365),
            bounds: [
                [-3.0000001000000025, -2.62049860933826, -1e-7],
                [4.63014587549894, 2.4204986093382597, 6.0000001],
            ],
        },
    );
}

pub(super) fn tooth_outlines(name: &str) {
    run(
        name,
        GymMeasures {
            volume: 137.20582371134748,
            area: 189.82889964143266,
            centroid: Point3::new(0.8127727455094284, 0.2945080309977689, 3.1566928794477103),
            bounds: [
                [-3.0000001, -3.5917409614830866, -1e-7],
                [5.1465645945634195, 3.3917409614830794, 6.0000001],
            ],
        },
    );
}

fn run(name: &str, want: GymMeasures) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let body = chain.result().unwrap();
    check_gym_measures(&chain.model, body, &want);

    let bytes = native::to_bytes(&chain.model).unwrap();
    let back = native::from_bytes(&bytes).unwrap();
    check_gym_measures(&back, body, &want);
    assert_eq!(native::to_bytes(&back).unwrap(), bytes);

    let text = step::write(&back, &[body]).unwrap();
    corpus::read_back_stage(
        &fixture,
        "default",
        &text,
        &fixture.expected.results["default"],
    )
    .unwrap();
}

fn check_gym_measures(model: &Model, body: Body, want: &GymMeasures) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let euler = report.euler().unwrap();
    assert_eq!(euler.shells, 1);
    assert_eq!(euler.genus, 0);

    // The pinned Gym comparison uses relative mass measures, centroid
    // distance per bounding-box diagonal and absolute bounds.
    let got = mass_properties(model, body, &Control::NONE).unwrap();
    for (name, got, want) in [
        ("volume", got.volume, want.volume),
        ("area", got.area, want.area),
    ] {
        assert!(
            (got - want).abs() <= 1e-9 * got.abs().max(want.abs()),
            "{name}: {got} versus {want}"
        );
    }
    let [lo, hi] = want.bounds;
    let diagonal = (Point3::from(hi) - Point3::from(lo)).norm();
    assert!(
        (got.centroid - want.centroid).norm() <= 1e-9 * diagonal,
        "centroid: {:?} versus {:?}",
        got.centroid,
        want.centroid
    );
    let bounds = tight_bounds(model, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    for axis in 0..3 {
        assert!(
            (bounds.min[axis] - lo[axis]).abs() <= 1e-6
                && (bounds.max[axis] - hi[axis]).abs() <= 1e-6,
            "bounds: {bounds:?} versus {:?}",
            want.bounds
        );
    }
}
