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

pub(super) fn run_native_oracle(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let chain = corpus::chain(&dir, &variant).unwrap();
        let split = &chain.steps["side"];
        assert_eq!(split.outputs.len(), 2);
        for &side in &split.outputs {
            assert_full(&chain.model, side, &variant);
            assert_native_full(&chain.model, side, &split.provenance, &variant);
        }
        let (built, report) = corpus::check_stage(&fixture, &chain).unwrap();
        assert!(report.unchecked().is_empty(), "{variant}: {report}");
        let expected = &fixture.expected.results[&variant];
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::measure_stage(&fixture, &chain, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
        corpus::provenance_stage(&fixture, &chain).unwrap();
        assert_native_full(
            &chain.model,
            built,
            &chain.steps["result"].provenance,
            &variant,
        );
        assert_dump(&dir, &chain.model, built, &variant);
    }
}

fn assert_full(model: &Model, shape: Body, context: &str) {
    let report = check(model, shape, Level::Full);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{context}: {report}"
    );
}

fn assert_native_full(model: &Model, shape: Body, provenance: &Provenance, variant: &str) {
    let bytes = body::write(model, shape, provenance).unwrap();
    let mut read_back = Model::default();
    let read = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    assert_full(
        &read_back,
        read.body,
        &format!("{variant} native read-back"),
    );
}

fn assert_dump(dir: &Path, model: &Model, built: Body, variant: &str) {
    let dump = dump_text(model, built).unwrap();
    let path = corpus::dump_path(dir, variant);
    if corpus::blessing() {
        std::fs::write(&path, &dump).unwrap();
    } else {
        assert_eq!(std::fs::read_to_string(&path).unwrap(), dump);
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

    assert_dump(dir, &chain.model, built, variant);
    assert_native_full(&chain.model, built, provenance, variant);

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

/// The recipes omit the property draw's earlier operations, so ids are
/// local to the recipe. Check the exact calls separately in split_prop.
pub(super) fn run_rim(name: &str) {
    use arris_topo::{EdgeId, FaceId};
    let edge = |id| Edge::forward(EdgeId::new(id, 0)).shape();
    let witness = match name {
        "blend/split-side-dec12-1-17" => [edge(68), edge(43)],
        "blend/split-side-dec13-2-35" => [edge(84), edge(87)],
        "blend/split-side-dec13-0-91" => [edge(70), edge(44)],
        "blend/split-side-dec13-1-110" => [edge(64), edge(30)],
        "blend/split-side-dec14-1-52" => [edge(33), Face::forward(FaceId::new(20, 0)).shape()],
        _ => panic!("unknown rim recipe {name}"),
    };
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        if variant == "nominal" || name.ends_with("14-1-52") {
            let inputs = corpus::inputs(&dir, &variant).unwrap();
            let mut model = inputs.model.clone();
            let result = inputs.run_result(&mut model, &Control::NONE);
            assert!(
                matches!(result, Err(corpus::CorpusError::Op {
                    source: OpError::Degenerate {
                        reason: Reason::Blend(BlendReason::TooLarge),
                        ref entities,
                    }, ..
                }) if entities == &witness),
                "{variant} {result:?}"
            );
            assert_eq!(
                native::to_bytes(&model).unwrap(),
                native::to_bytes(&inputs.model).unwrap()
            );
            assert_dump(&dir, &model, inputs.bodies["side"], &variant);
            continue;
        }
        let chain = corpus::chain(&dir, &variant).unwrap();
        let (built, report) = corpus::check_stage(&fixture, &chain).unwrap();
        assert!(report.unchecked().is_empty());
        assert_native_full(
            &chain.model,
            built,
            &chain.steps["result"].provenance,
            &variant,
        );
        let expected = &fixture.expected.results[&variant];
        let counts = expected.counts;
        let found = report.euler().unwrap();
        // OCCT splits a loop on the tangent seam in these two recipes.
        let seam = usize::from(name.ends_with("12-1-17") || name.ends_with("13-0-91"));
        assert_eq!(
            (
                found.vertices,
                found.edges,
                found.faces,
                found.loops + seam,
                found.shells
            ),
            (
                counts.vertices,
                counts.edges,
                counts.faces,
                counts.loops,
                counts.shells
            )
        );
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
        corpus::provenance_stage(&fixture, &chain).unwrap();
        let before =
            mass_properties(&chain.model, chain.steps["side"].body, &Control::NONE).unwrap();
        let after = mass_properties(&chain.model, built, &Control::NONE).unwrap();
        let occt: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("occt.json")).unwrap()).unwrap();
        let tol = occt["probe_tolerance"].as_f64().unwrap();
        assert!(
            (after.centroid - arris_math::Point3::from(expected.centroid.unwrap())).norm() <= tol
        );
        let delta = if name.ends_with("13-0-91") {
            let record = fixture
                .second_oracle
                .as_ref()
                .expect("walked rim NX record");
            let nx = &record.results[&variant];
            let operand = nx.operand.as_ref().unwrap();
            [nx.volume - operand.volume, nx.area - operand.area]
        } else {
            ["volume", "area"].map(|k| occt["variants"][&variant]["change"][k].as_f64().unwrap())
        };
        assert!((after.volume - before.volume - delta[0]).abs() <= tol);
        let area_tol = tol.min(fixture.recipe.tolerances.area_rel * after.area);
        assert!((after.area - before.area - delta[1]).abs() <= area_tol);
        assert_dump(&dir, &chain.model, built, &variant);
    }
}
