use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use arris::check::{Level, check};
use arris::io::native;
use arris::math::{Isometry, Vec3};
use arris::ops::boolean::interferences;
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, Operand, distance, interference};
use arris::ops::{BooleanReason, OpError, Reason, common, cut, transform};
use arris::topo::provenance::{Provenance, audit};
use arris::topo::{Body, Edge, Model, Shape};
use arris::{Control, Stop};
use arris_debug::{corpus, fixtures};

const NAME: &str = "boolean/cad-recode-sketch-contact-366";
const CONTROL: &Control<'_> = &Control::NONE;

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    // S2 verifies the two directed uses in each shell. S5 verifies face contact.
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn overlap(value: Interference) -> f64 {
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = value
    else {
        panic!("expected overlap without containment, got {value:?}");
    };
    volume
}

fn assert_close(found: f64, expected: f64, tolerance: f64) {
    assert!(
        (found / expected - 1.0).abs() <= tolerance,
        "{found} vs {expected}"
    );
}

fn seam(model: &Model, stock: Body) -> Edge {
    model
        .edges(stock)
        .unwrap()
        .into_iter()
        .find(|e| matches!(model.edge_uses(e.id).unwrap(), [a, b] if a.face == b.face))
        .unwrap()
}

pub(super) fn assert_shared_provenance(
    model: &Model,
    body: Body,
    [seam, ruling]: [Shape; 2],
    provenance: &Provenance,
) {
    let result_edges = model.edges(body).unwrap();
    assert!(
        provenance
            .modified_from(ruling)
            .iter()
            .chain(provenance.generated_from(ruling))
            .any(|edge| {
                provenance.modified_from(seam).contains(edge)
                    || (edge.id == seam.id
                        && result_edges.iter().any(|e| Shape::from(*e).id == seam.id))
            })
    );
}

/// Both operations can use the corner ruling as one boundary, even when
/// it is also the cylinder seam. The interference volume is the common's.
pub(super) fn fixture(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let cut_oracle: fixtures::Expected =
        serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap();
    let tolerance = fixture.recipe.tolerances.volume_rel;
    for variant in fixture.recipe.variant_names() {
        let inputs = corpus::inputs(&dir, &variant).unwrap();
        let (a, b) = inputs.operands().unwrap();
        let mut model = inputs.model;
        for body in [a, b] {
            assert_full(&model, body);
        }
        let contact = (variant == "default").then(|| {
            let paves = interferences(&model, a, b, CONTROL).unwrap();
            let [block] = paves.blocks.as_slice() else {
                panic!("{paves}")
            };
            assert_eq!(block.a.0, seam(&model, a).id);
            assert!(
                paves
                    .images
                    .iter()
                    .all(|i| (i.edge, i.index) != block.a && (i.edge, i.index) != block.b)
            );
            [block.a.0, block.b.0].map(|id| Shape::from(Edge::forward(id)))
        });
        let before = native::to_bytes(&model).unwrap();
        let volume = overlap(interference(&model, a, b, CONTROL).unwrap());
        let reversed = overlap(interference(&model, b, a, CONTROL).unwrap());
        assert_close(reversed, volume, tolerance);
        assert_eq!(native::to_bytes(&model).unwrap(), before);
        let (shared, shared_provenance) = common(&mut model, a, b, CONTROL).unwrap();
        let (swapped, swapped_provenance) = common(&mut model, b, a, CONTROL).unwrap();
        let (kept, kept_provenance) = cut(&mut model, a, b, CONTROL).unwrap();
        for (body, provenance, args) in [
            (shared, &shared_provenance, [a, b]),
            (swapped, &swapped_provenance, [b, a]),
            (kept, &kept_provenance, [a, b]),
        ] {
            assert_full(&model, body);
            audit(&model, &args, body, provenance).unwrap();
        }
        if let Some(contact) = contact {
            assert_shared_provenance(&model, shared, contact, &shared_provenance);
            assert_shared_provenance(&model, kept, contact, &kept_provenance);
        }
        let stock_volume = mass_properties(&model, a, CONTROL).unwrap().volume;
        let shared_volume = mass_properties(&model, shared, CONTROL).unwrap().volume;
        let swapped_volume = mass_properties(&model, swapped, CONTROL).unwrap().volume;
        let kept_volume = mass_properties(&model, kept, CONTROL).unwrap().volume;
        assert_eq!(volume.to_bits(), shared_volume.to_bits());
        assert_eq!(reversed.to_bits(), swapped_volume.to_bits());
        assert_close(shared_volume + kept_volume, stock_volume, tolerance);

        let read = native::from_bytes(&native::to_bytes(&model).unwrap()).unwrap();
        for body in [shared, swapped, kept] {
            assert_full(&read, body);
        }
        let chain = corpus::Chain {
            model: read,
            steps: [(
                fixture.recipe.result.clone(),
                corpus::Made {
                    body: kept,
                    provenance: kept_provenance,
                    inputs: vec![a, b],
                    outputs: vec![kept],
                },
            )]
            .into(),
            profiles: Default::default(),
            result: fixture.recipe.result.clone(),
            params: fixture.recipe.params_of(&variant).unwrap(),
            variant: variant.clone(),
        };
        let expected = &cut_oracle.results[&variant];
        let (_, report) = corpus::check_stage(&fixture, &chain).unwrap();
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::measure_stage(&fixture, &chain, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
    }
}

pub(super) fn assert_stops<T: Debug + PartialEq>(
    model: &Model,
    run: impl Fn(&mut Model, &Control<'_>) -> Result<T, OpError>,
    budget: Option<u64>,
) {
    let before = native::to_bytes(model).unwrap();
    let polls = AtomicU64::new(0);
    let count = || {
        polls.fetch_add(1, Relaxed);
        false
    };
    let mut baseline = model.clone();
    let result = run(&mut baseline, &Control::poll(&count)).unwrap();
    let steps = polls.load(Relaxed);
    let late = steps - 1;
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Relaxed) == late;
    let mut retry = model.clone();
    let budget = budget.unwrap_or(late);
    for (control, cause) in [
        (Control::poll(&stop), Stop::Poll),
        (Control::budget(budget), Stop::Budget),
    ] {
        let error = run(&mut retry, &control).unwrap_err();
        let OpError::Interrupted(stop) = error else {
            panic!("{error}")
        };
        assert_eq!(stop.by, cause);
        if cause == Stop::Budget {
            assert_eq!(stop.steps, budget);
        }
        assert_eq!(native::to_bytes(&retry).unwrap(), before);
    }
    assert_eq!(run(&mut retry, CONTROL).unwrap(), result);
    assert_eq!(
        native::to_bytes(&retry).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
}

#[test]
fn boolean_cad_recode_sketch_contact_366_rolls_back() {
    let dir = fixtures::corpus_root().join(NAME);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let model = inputs.model;
    assert_stops(&model, |m, c| common(m, a, b, c), None);
    assert_stops(&model, |m, c| cut(m, a, b, c), None);
    // Each query stage gets a fresh meter. Distance takes the most steps
    // on this pair, so exhaust its budget and poll late in the full query.
    let [a_shape, b_shape] = [a, b].map(|body| Operand::Shape(Shape::from(body)));
    let distance_steps = AtomicU64::new(0);
    let count = || {
        distance_steps.fetch_add(1, Relaxed);
        false
    };
    distance(&model, a_shape, b_shape, &Control::poll(&count)).unwrap();
    let budget = distance_steps.load(Relaxed) - 1;
    assert_stops(&model, |m, c| interference(m, a, b, c), Some(budget));
}

#[test]
fn boolean_cad_recode_sketch_contact_366_separates_resolved_gaps() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let mut recipe = fixture.recipe;
    recipe.precision.default_tolerance *= 2.0;
    let loose = corpus::inputs_for_step(NAME, &recipe, &recipe.result).unwrap();
    let (_, loose_tool) = loose.operands().unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, _) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let (tool, _) = model.import(&loose.model, loose_tool).unwrap();
    let stock_seam = seam(&model, stock);
    let narrow = model.edge(stock_seam.id).unwrap().tolerance();
    assert!(
        model
            .edges(tool)
            .unwrap()
            .iter()
            .all(|e| model.edge(e.id).unwrap().tolerance() > narrow)
    );
    // Both translations stay within the entity tolerances. The smaller
    // translation is within rounding, and the larger resolves the seam
    // and crossing onto distinct supports.
    let ulp = 22.0_f64.next_up() - 22.0;
    for (steps, expect_block) in [(4.0, true), (256.0, false)] {
        let offset = ulp * steps;
        assert!(offset < narrow);
        let pose = Isometry::from_translation(Vec3::new(offset, 0.0, 0.0));
        let (shifted, _) = transform(&mut model, tool, &pose, CONTROL).unwrap();
        assert_full(&model, stock);
        assert_full(&model, shifted);
        let paves = interferences(&model, stock, shifted, CONTROL).unwrap();
        assert_eq!(
            paves.blocks.iter().any(|block| block.a.0 == stock_seam.id),
            expect_block,
            "{paves}"
        );
        let query = interference(&model, stock, shifted, CONTROL);
        let common = common(&mut model, stock, shifted, CONTROL);
        let cut = cut(&mut model, stock, shifted, CONTROL);
        if expect_block {
            let (shared, shared_provenance) = common.unwrap();
            let (kept, kept_provenance) = cut.unwrap();
            for (body, provenance) in [(shared, shared_provenance), (kept, kept_provenance)] {
                assert_full(&model, body);
                audit(&model, &[stock, shifted], body, &provenance).unwrap();
            }
            let volume = mass_properties(&model, shared, CONTROL).unwrap().volume;
            assert_eq!(overlap(query.unwrap()).to_bits(), volume.to_bits());
            assert_close(
                volume,
                fixture.expected.results["default"].volume.unwrap(),
                recipe.tolerances.volume_rel,
            );
        } else {
            let error = query.unwrap_err();
            assert!(
                matches!(&error, OpError::Degenerate {
                reason: Reason::Boolean(BooleanReason::TangentContact),
                entities,
            } if entities.iter().any(|e| e.id == Shape::from(stock_seam).id)),
                "{error}"
            );
            assert_eq!(common.unwrap_err(), error);
            assert_eq!(cut.unwrap_err(), error);
        }
    }
}
