//! The positive split side has an oblique rim that almost reaches the far cap.

use arris_check::{Level, check};
use arris_debug::{corpus, fixtures};
use arris_ops::{BlendReason, Control, OpError, Reason, chamfer};
use arris_topo::provenance::{PlaneSide, Role, SplitPart};
use arris_topo::{Edge, EntityId, Face, Model};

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
        let bytes =
            arris_io::body::write(&chain.model, body, &chain.steps["result"].provenance).unwrap();
        let mut read_back = Model::default();
        let native = arris_io::body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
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
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
