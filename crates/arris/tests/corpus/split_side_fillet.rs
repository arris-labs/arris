//! An oblique split cylinder whose rolling-ball contact can reach the far cap.

use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native};
use arris_ops::{BlendReason, Control, OpError, Reason, Stop, fillet};
use arris_topo::provenance::{PlaneSide, Role, SplitPart};
use arris_topo::{Body, Edge, EntityId, Face, Model};

const ADMITTED: f64 = 0.0348;

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let mut chain = corpus::chain(&dir, &variant).unwrap();
        let split = &chain.steps["side"];
        assert_eq!(split.outputs.len(), 2);
        for &side in &split.outputs {
            let report = check(&chain.model, side, Level::Full);
            assert!(
                report.is_ok() && report.unchecked().is_empty(),
                "{variant}: {report}"
            );
        }
        let side = split.body;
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

        let (built, report) = corpus::check_stage(&fixture, &chain).unwrap();
        assert!(report.unchecked().is_empty(), "{variant}: {report}");
        let expected = &fixture.expected.results[&variant];
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::measure_stage(&fixture, &chain, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
        corpus::provenance_stage(&fixture, &chain).unwrap();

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
        let dump_path = corpus::dump_path(&dir, &variant);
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
            assert_interruptions(&inputs.model, side, selected);
        }
    }
}

fn assert_interruptions(model: &Model, side: Body, rim: Edge) {
    let before = native::to_bytes(model).unwrap();
    let mut baseline = model.clone();
    let calls = AtomicU64::new(0);
    let count = || {
        calls.fetch_add(1, Ordering::Relaxed);
        false
    };
    let expected = fillet(
        &mut baseline,
        side,
        &[rim],
        ADMITTED,
        &Control::poll(&count),
    )
    .unwrap();
    let total = calls.load(Ordering::Relaxed);
    let mut retry = model.clone();
    for step in [total / 2, total - 1] {
        let asked = AtomicU64::new(0);
        let stop = || asked.fetch_add(1, Ordering::Relaxed) == step;
        for (control, cause) in [
            (Control::budget(step), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let error = fillet(&mut retry, side, &[rim], ADMITTED, &control).unwrap_err();
            let OpError::Interrupted(interrupted) = error else {
                panic!("expected interruption at step {step}, got {error}");
            };
            assert_eq!((interrupted.by, interrupted.steps), (cause, step));
            assert_eq!(native::to_bytes(&retry).unwrap(), before);
        }
    }
    let repeated = fillet(&mut retry, side, &[rim], ADMITTED, &Control::NONE).unwrap();
    assert_eq!(repeated, expected);
    assert_eq!(
        native::to_bytes(&retry).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
}
