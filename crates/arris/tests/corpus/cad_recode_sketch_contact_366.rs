use arris::Control;
use arris::check::{Level, check};
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, interference};
use arris::ops::{common, cut};
use arris::topo::provenance::audit;
use arris_debug::{corpus, fixtures};

/// Both operations can use the corner ruling as one boundary, even when
/// it is also the cylinder seam. The interference volume is the common's.
#[test]
#[ignore = "the arrangement enters the stock seam and polygon ruling as separate edges"]
fn regression_cad_recode_sketch_contact_366() {
    let dir = fixtures::corpus_root().join("regression/cad-recode-sketch-contact-366");
    let fixture = fixtures::load(&dir).unwrap();
    let cut_oracle: fixtures::Expected =
        serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let mut model = inputs.model;
    for body in [a, b] {
        let report = check(&model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }

    let control = &Control::NONE;
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = interference(&model, a, b, control).unwrap()
    else {
        panic!("the prisms must overlap without containment");
    };
    let (common, common_history) = common(&mut model, a, b, control).unwrap();
    let (cut, cut_history) = cut(&mut model, a, b, control).unwrap();
    for (body, history) in [(common, common_history), (cut, cut_history)] {
        let report = check(&model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        audit(&model, &[a, b], body, &history).unwrap();
    }
    let stock = mass_properties(&model, a, control).unwrap().volume;
    let shared = mass_properties(&model, common, control).unwrap().volume;
    let kept = mass_properties(&model, cut, control).unwrap().volume;
    let tolerance = fixture.recipe.tolerances.volume_rel;
    for (found, oracle) in [
        (shared, &fixture.expected.results["default"]),
        (kept, &cut_oracle.results["default"]),
    ] {
        let expected = oracle.volume.unwrap();
        assert!(
            (found / expected - 1.0).abs() <= tolerance,
            "{found} vs {expected}"
        );
    }
    assert_eq!(volume.to_bits(), shared.to_bits());
    assert!(((shared + kept) / stock - 1.0).abs() <= tolerance);
}
