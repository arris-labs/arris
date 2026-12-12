//! Full validation and provenance for fillets of oblique cylinder splits.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native};
use arris_ops::{BlendReason, Control, OpError, Reason, Stop, fillet, measure::mass_properties};
use arris_topo::provenance::{PlaneSide, Role, SplitPart};
use arris_topo::{Body, Edge, EntityId, Face, Model, Provenance};

const ADMITTED: f64 = 0.0348;

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let mut chain = corpus::chain(&dir, &variant).unwrap();
        let ([selected, mate], wall) = audit_fillet(&dir, &fixture, &chain, &variant);
        let side = chain.steps["side"].body;

        let before = native::to_bytes(&chain.model).unwrap();
        // Both radii exceed the closed-form limit of 0.034894831338601.
        for radius in [0.05, 0.035] {
            match fillet(&mut chain.model, side, &[selected], radius, &Control::NONE) {
                Err(OpError::Degenerate {
                    reason: Reason::Blend(BlendReason::TooLarge),
                    entities,
                }) => {
                    assert_eq!(
                        entities,
                        [mate.shape(), wall.shape()],
                        "{variant} at {radius}"
                    );
                    assert_eq!(native::to_bytes(&chain.model).unwrap(), before);
                }
                Err(other) => panic!("{variant} at {radius}: expected BlendTooLarge, got {other}"),
                Ok((result, _)) => panic!(
                    "{variant} at {radius}: expected BlendTooLarge, got a body\n{}",
                    check(&chain.model, result, Level::Full)
                ),
            }
        }
        if variant == "default" {
            let inputs = corpus::inputs(&dir, &variant).unwrap();
            assert_interruptions(fillet, &inputs.model, side, selected, ADMITTED);
        }
    }
}

pub(super) fn run_seam(name: &str) {
    const RADIUS: f64 = 0.05;
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let nx: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/blend/split-side-fillet-full/nx-diagnostics.json"
    ))
    .unwrap();
    let delta = &nx["cases"]["dec07-seam"]["delta"];
    for variant in fixture.recipe.variant_names() {
        let chain = corpus::chain(&dir, &variant).unwrap();
        let ([selected, _], _) = audit_fillet(&dir, &fixture, &chain, &variant);
        let side = chain.steps["side"].body;
        let measure = |body| mass_properties(&chain.model, body, &Control::NONE).unwrap();
        let operand = measure(side);
        let result = measure(chain.steps["result"].body);
        for (quantity, change) in [
            ("volume", result.volume - operand.volume),
            ("area", result.area - operand.area),
        ] {
            let expected = delta[quantity].as_f64().unwrap();
            // The difference between the two oracles is over 1e-5 for
            // each change. The in-memory NX and Arris changes agree to
            // 7e-8, leaving room for integration and the fitted skin.
            assert!(
                (change - expected).abs() <= 1e-6,
                "{variant} {quantity} change {change} vs NX {expected}"
            );
        }
        if variant == "default" {
            let inputs = corpus::inputs(&dir, &variant).unwrap();
            assert_interruptions(fillet, &inputs.model, side, selected, RADIUS);
        }
    }
}

fn audit_fillet(
    dir: &Path,
    fixture: &fixtures::Fixture,
    chain: &corpus::Chain,
    variant: &str,
) -> ([Edge; 2], Face) {
    let split = &chain.steps["side"];
    assert_eq!(split.outputs.len(), 2);
    for &side in &split.outputs {
        let report = check(&chain.model, side, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{variant}: {report}"
        );
    }
    let cap = split
        .provenance
        .generated_from(Role::Split(SplitPart::Cap(PlaneSide::Positive)))
        .iter()
        .find_map(|s| match s.id {
            EntityId::Face(id) => Some(Face::forward(id)),
            _ => None,
        })
        .unwrap();
    let cap_loop = chain.model.face(cap.id).unwrap().loops()[0].coedges();
    let selected = Edge::forward(cap_loop[0].edge_use().id);
    let wall = chain
        .model
        .edge_uses(selected.id)
        .unwrap()
        .iter()
        .find(|incidence| incidence.face != cap.id)
        .map(|incidence| Face::forward(incidence.face))
        .unwrap();
    let mate = Edge::forward(cap_loop[1].edge_use().id);

    let (built, report) = corpus::check_stage(fixture, chain).unwrap();
    assert!(report.unchecked().is_empty(), "{variant}: {report}");
    let expected = &fixture.expected.results[variant];
    corpus::counts_stage(fixture, chain, &report, expected).unwrap();
    corpus::measure_stage(fixture, chain, expected).unwrap();
    corpus::probe_stage(fixture, chain, expected).unwrap();
    corpus::provenance_stage(fixture, chain).unwrap();

    let provenance = &chain.steps["result"].provenance;
    for rim in [selected, mate] {
        assert_eq!(
            provenance
                .generated_from(rim.shape())
                .iter()
                .filter(|shape| matches!(shape.id, EntityId::Face(_)))
                .count(),
            1,
            "{variant}: one stripe on {rim:?}"
        );
        assert!(provenance.is_deleted(rim.shape()));
    }
    for support in [cap, wall] {
        assert_eq!(provenance.modified_from(support.shape()).len(), 1);
    }

    let dump = dump_text(&chain.model, built).unwrap();
    let dump_path = corpus::dump_path(dir, variant);
    if corpus::blessing() {
        std::fs::write(&dump_path, &dump).unwrap();
    } else {
        assert_eq!(std::fs::read_to_string(&dump_path).unwrap(), dump);
    }
    let bytes = body::write(&chain.model, built, provenance).unwrap();
    let mut read_back = Model::default();
    let read = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    let report = check(&read_back, read.body, Level::Full);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{variant}: {report}"
    );

    ([selected, mate], wall)
}

pub(super) type Blend =
    fn(&mut Model, Body, &[Edge], f64, &Control<'_>) -> Result<(Body, Provenance), OpError>;

pub(super) fn assert_interruptions(blend: Blend, model: &Model, side: Body, rim: Edge, size: f64) {
    let before = native::to_bytes(model).unwrap();
    let mut baseline = model.clone();
    let calls = AtomicU64::new(0);
    let count = || {
        calls.fetch_add(1, Ordering::Relaxed);
        false
    };
    let expected = blend(&mut baseline, side, &[rim], size, &Control::poll(&count)).unwrap();
    let total = calls.load(Ordering::Relaxed);
    let mut retry = model.clone();
    for step in [total / 2, total - 1] {
        let asked = AtomicU64::new(0);
        let stop = || asked.fetch_add(1, Ordering::Relaxed) == step;
        for (control, cause) in [
            (Control::budget(step), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let error = blend(&mut retry, side, &[rim], size, &control).unwrap_err();
            let OpError::Interrupted(interrupted) = error else {
                panic!("expected interruption at step {step}, got {error}");
            };
            assert_eq!((interrupted.by, interrupted.steps), (cause, step));
            assert_eq!(native::to_bytes(&retry).unwrap(), before);
        }
    }
    let repeated = blend(&mut retry, side, &[rim], size, &Control::NONE).unwrap();
    assert_eq!(repeated, expected);
    assert_eq!(
        native::to_bytes(&retry).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
}
