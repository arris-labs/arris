use arris::Control;
use arris::check::{Level, check};
use arris::io::step;
use arris::ops::query::{Interference, interference, tight_bounds};
use arris_debug::{corpus, fixtures};

/// Run the public overlap query the sketch uses before its cut. The reference
/// volumes are Open CASCADE's common of the extended tool and target. The
/// bounds are from the CAD-Recode cut prefix before STEP export.
pub(super) fn run(name: &str, common_volume: f64, bounds: [[f64; 3]; 2]) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let tolerance = fixture.recipe.tolerances;
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (target, tool) = inputs.operands().unwrap();
    for operand in [target, tool] {
        let report = check(&inputs.model, operand, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }
    let found = interference(&inputs.model, target, tool, &Control::NONE);
    let Ok(Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    }) = found
    else {
        panic!("{name} interference: expected partial overlap, got {found:?}");
    };
    assert!((volume - common_volume).abs() <= common_volume * tolerance.volume_rel);

    corpus::run(&dir, "default").unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let result = chain.result().unwrap();
    let actual = tight_bounds(&chain.model, result.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let [min, max] = bounds;
    for (axis, (min, max)) in min.into_iter().zip(max).enumerate() {
        assert!((actual.min[axis] - min).abs() <= tolerance.probe);
        assert!((actual.max[axis] - max).abs() <= tolerance.probe);
    }
    let text = step::write(&chain.model, &[result]).unwrap();
    corpus::read_back_stage(
        &fixture,
        "default",
        &text,
        &fixture.expected.results["default"],
    )
    .unwrap();
}
