//! An oblique split cylinder whose rolling-ball contact reaches the far cap.

use arris_check::{Level, check};
use arris_debug::{corpus, fixtures};
use arris_io::{body, native};
use arris_ops::{BlendReason, Control, OpError, Reason, fillet};
use arris_topo::provenance::{PlaneSide, Role, SplitPart};
use arris_topo::{Edge, EntityId, Face, Model};

const FIXTURE: &str = "regression/split-side-fillet-full";

fn rim(chain: &corpus::Chain) -> (Edge, Face) {
    let side = &chain.steps["side"];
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
    let wall = chain
        .model
        .edge_uses(rim.id)
        .unwrap()
        .iter()
        .find(|incidence| incidence.face != cap)
        .unwrap()
        .face;
    (rim, Face::forward(wall))
}

fn check_split(chain: &corpus::Chain) {
    let split = &chain.steps["side"];
    assert_eq!(split.outputs.len(), 2);
    for &side in &split.outputs {
        let report = check(&chain.model, side, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }
}

pub(super) fn admitted() {
    let dir = fixtures::corpus_root().join(FIXTURE);
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    check_split(&chain);

    let result = &chain.steps["result"];
    let (rim, _) = rim(&chain);
    assert!(
        result
            .provenance
            .generated_from(rim.shape())
            .iter()
            .any(|shape| matches!(shape.id, EntityId::Face(_))),
        "the recipe must blend the first cap coedge selected by split_prop"
    );
    let (built, report) = corpus::check_stage(&fixture, &chain).unwrap();
    assert!(report.unchecked().is_empty(), "{report}");
    let expected = &fixture.expected.results["default"];
    corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
    corpus::measure_stage(&fixture, &chain, expected).unwrap();
    corpus::probe_stage(&fixture, &chain, expected).unwrap();
    corpus::provenance_stage(&fixture, &chain).unwrap();

    let bytes = body::write(&chain.model, built, &result.provenance).unwrap();
    let mut read_back = Model::default();
    let read = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    let report = check(&read_back, read.body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

pub(super) fn overrun(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let mut chain = corpus::chain(&dir, "default").unwrap();
    check_split(&chain);
    let (rim, wall) = rim(&chain);
    let side = chain.steps["side"].body;
    let before = native::to_bytes(&chain.model).unwrap();
    match fillet(&mut chain.model, side, &[rim], 0.05, &Control::NONE) {
        Err(OpError::Degenerate {
            reason: Reason::Blend(BlendReason::TooLarge),
            entities,
        }) => {
            assert!(entities.contains(&Edge::forward(rim.id).shape()));
            assert!(entities.contains(&wall.shape()));
            assert_eq!(native::to_bytes(&chain.model).unwrap(), before);
        }
        Err(other) => panic!("expected BlendTooLarge, got {other}"),
        Ok((result, _)) => panic!(
            "expected BlendTooLarge, got a body\n{}",
            check(&chain.model, result, Level::Full)
        ),
    }
}
