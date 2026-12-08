//! The positive split side has an oblique rim that almost reaches the far cap.

use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native};
use arris_ops::{BlendReason, Control, OpError, Reason, Stop, chamfer};
use arris_topo::provenance::{PlaneSide, Role, SplitPart};
use arris_topo::{Body, Edge, EntityId, Face, Model};

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let operand: fixtures::Expected =
        serde_json::from_slice(&std::fs::read(dir.join("operand-expected.json")).unwrap()).unwrap();
    let mut failures = Vec::new();
    for variant in fixture.recipe.variant_names() {
        let mut chain = corpus::chain(&dir, &variant).unwrap();
        let result = std::mem::replace(&mut chain.result, "side".into());
        let (_, report) = corpus::check_stage(&fixture, &chain).unwrap();
        assert!(report.unchecked().is_empty(), "{variant}: {report}");
        let operand_expected = &operand.results[&variant];
        corpus::counts_stage(&fixture, &chain, &report, operand_expected).unwrap();
        corpus::measure_stage(&fixture, &chain, operand_expected).unwrap();
        corpus::probe_stage(&fixture, &chain, operand_expected).unwrap();
        chain.result = result;

        let expected = &fixture.expected.results[&variant];
        let (body, report) = corpus::check_stage(&fixture, &chain).unwrap();
        assert!(report.unchecked().is_empty(), "{variant}: {report}");
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::measure_stage(&fixture, &chain, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
        corpus::provenance_stage(&fixture, &chain).unwrap();
        let dump = dump_text(&chain.model, body).unwrap();
        let dump_path = corpus::dump_path(&dir, &variant);
        if corpus::blessing() {
            std::fs::write(&dump_path, &dump).unwrap();
        } else {
            assert_eq!(std::fs::read_to_string(&dump_path).unwrap(), dump);
        }
        let bytes = body::write(&chain.model, body, &chain.steps["result"].provenance).unwrap();
        let mut read_back = Model::default();
        let native = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
        let report = check(&read_back, native.body, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{variant}: {report}"
        );

        let side = &chain.steps["side"];
        for &half in &side.outputs {
            let report = check(&chain.model, half, Level::Full);
            assert!(
                report.is_ok() && report.unchecked().is_empty(),
                "{variant}: {report}"
            );
        }
        let cap = side
            .provenance
            .generated_from(Role::Split(SplitPart::Cap(PlaneSide::Positive)))
            .iter()
            .find_map(|s| match s.id {
                EntityId::Face(id) => Some(id),
                _ => None,
            })
            .unwrap();
        let rim = chain.model.face(cap).unwrap().loops()[0].coedges()[0].edge_use();
        assert!(
            chain.steps["result"]
                .provenance
                .generated_from(rim.shape())
                .iter()
                .any(|shape| matches!(shape.id, EntityId::Face(_)))
        );
        let wall = chain
            .model
            .edge_uses(rim.id)
            .unwrap()
            .iter()
            .find(|incidence| incidence.face != cap)
            .unwrap()
            .face;
        for distance in [0.05, 0.04970] {
            match chamfer(
                &mut chain.model,
                side.body,
                &[rim],
                distance,
                &Control::NONE,
            ) {
                Err(OpError::Degenerate {
                    reason: Reason::Blend(BlendReason::TooLarge),
                    entities,
                }) => {
                    assert!(entities.contains(&Edge::forward(rim.id).shape()));
                    assert!(entities.contains(&Face::forward(wall).shape()));
                }
                Err(other) => failures.push(format!(
                    "{variant} at {distance}: expected BlendTooLarge, got {other}"
                )),
                Ok((body, _)) => failures.push(format!(
                    "{variant} at {distance}: expected BlendTooLarge, got a body\n{}",
                    check(&chain.model, body, Level::Full)
                )),
            }
        }
        if variant == "default" {
            assert_interruptions(&chain.model, side.body, rim, 0.04965);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn assert_interruptions(model: &Model, body: Body, rim: Edge, distance: f64) {
    let before = native::to_bytes(model).unwrap();
    let mut baseline = model.clone();
    let calls = AtomicU64::new(0);
    let count = || {
        calls.fetch_add(1, Ordering::Relaxed);
        false
    };
    let expected = chamfer(
        &mut baseline,
        body,
        &[rim],
        distance,
        &Control::poll(&count),
    )
    .unwrap();
    let total = calls.load(Ordering::Relaxed);
    // The default contact first scans polygon runs on the cylinder wall,
    // then checks the curve between their crossings.
    let scan = 85_000;
    let interval = 91_454;
    assert!(total > interval + 1);
    let mut retry = model.clone();
    for step in [scan, interval, total - 1] {
        let asked = AtomicU64::new(0);
        let stop = || asked.fetch_add(1, Ordering::Relaxed) == step;
        for (control, cause) in [
            (Control::budget(step), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let error = chamfer(&mut retry, body, &[rim], distance, &control).unwrap_err();
            let OpError::Interrupted(interrupted) = error else {
                panic!("expected interruption at step {step}, got {error}");
            };
            assert_eq!((interrupted.by, interrupted.steps), (cause, step));
            assert_eq!(native::to_bytes(&retry).unwrap(), before);
        }
    }
    let repeated = chamfer(&mut retry, body, &[rim], distance, &Control::NONE).unwrap();
    assert_eq!(repeated, expected);
    assert_eq!(
        native::to_bytes(&retry).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
}
