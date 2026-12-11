//! Public blend calls on the reducers of the Dec 1 and Dec 8 split draws.

use arris_check::{Classification, Level, check, classify_point};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native};
use arris_math::Point3;
use arris_ops::{BlendReason, Control, OpError, Reason, chamfer, fillet, measure::mass_properties};
use arris_topo::provenance::audit;
use arris_topo::{Body, Edge, EntityId, Face, Model, Provenance, Shape};

use super::split_side_fillet::assert_interruptions;

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let step = fixture.recipe.steps.last().unwrap();
    let (selector, blend, support, delta) = match step {
        // Exact BRepCheck accepts the OCCT control. Its absolute differences
        // from the reduced Arris control are below 1e-7 for both changes.
        fixtures::Step::Chamfer { edges, .. } => (
            &edges[0],
            chamfer as Blend,
            Support::Bore,
            [-0.000744757526263129, -0.013097411021988137],
        ),
        // NX stays on the rolling-ball law to 5e-15 and measures the
        // control closer than OCCT, whose fitted wall residual is 5e-6.
        fixtures::Step::Fillet { edges, .. } => (
            &edges[0],
            fillet as Blend,
            Support::Cap,
            [-0.007572075212538242, -0.38184208908644507],
        ),
        _ => panic!("expected a blend result"),
    };
    for variant in fixture.recipe.variant_names() {
        let params = fixture.recipe.params_of(&variant).unwrap();
        let point = Point3::from(selector.clone().map(|n| n.eval(&params).unwrap()));
        let mut chain = corpus::chain(&dir, &variant).unwrap();
        let split = &chain.steps["side"];
        let side = split.body;
        assert_eq!(split.outputs.len(), 2);
        for &half in &split.outputs {
            full_and_native(&chain.model, half, &split.provenance, &variant);
        }
        let edge = match classify_point(&chain.model, side, point).unwrap() {
            Classification::On(Shape {
                id: EntityId::Edge(id),
                ..
            }) => Edge::forward(id),
            answer => panic!("{variant}: rim selector {point} gives {answer:?}"),
        };
        let face = chain
            .model
            .edge_uses(edge.id)
            .unwrap()
            .iter()
            .find_map(|incidence| {
                let face = chain.model.face(incidence.face).unwrap();
                let surface = chain.model.surface(face.surface()).unwrap();
                match (&support, surface) {
                    (Support::Bore, arris_geom::Surface::Cylinder { .. })
                    | (Support::Cap, arris_geom::Surface::Plane { .. }) => {
                        Some(Face::forward(incidence.face))
                    }
                    _ => None,
                }
            })
            .unwrap();

        let admitted = &chain.steps["result"];
        let report = full_and_native(&chain.model, admitted.body, &admitted.provenance, &variant);
        let expected = &fixture.expected.results[&variant];
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
        corpus::provenance_stage(&fixture, &chain).unwrap();
        let before = mass_properties(&chain.model, side, &Control::NONE).unwrap();
        let after = mass_properties(&chain.model, admitted.body, &Control::NONE).unwrap();
        for (change, expected) in [after.volume - before.volume, after.area - before.area]
            .into_iter()
            .zip(delta)
        {
            assert!(
                (change - expected).abs() <= 1e-6,
                "{variant}: in-memory change {change} vs oracle {expected}"
            );
        }

        let before = native::to_bytes(&chain.model).unwrap();
        let refused_radii: &[f64] = match support {
            Support::Bore => &[0.05],
            Support::Cap => &[0.05, 0.045],
        };
        for &radius in refused_radii {
            match blend(&mut chain.model, side, &[edge], radius, &Control::NONE) {
                Err(OpError::Degenerate {
                    reason: Reason::Blend(BlendReason::TooLarge),
                    entities,
                }) => {
                    if matches!(support, Support::Cap) {
                        assert_eq!(
                            entities,
                            [edge.shape(), face.shape()],
                            "{variant} at {radius}"
                        );
                    } else {
                        assert!(entities.contains(&edge.shape()), "{variant}: {entities:?}");
                        assert!(entities.contains(&face.shape()), "{variant}: {entities:?}");
                    }
                    assert_eq!(native::to_bytes(&chain.model).unwrap(), before);
                }
                Err(other) => panic!("{variant} at {radius}: expected BlendTooLarge, got {other}"),
                Ok((body, _)) => panic!(
                    "{variant} at {radius}: expected BlendTooLarge, got a body\n{}",
                    check(&chain.model, body, Level::Full)
                ),
            }
        }
        if matches!(support, Support::Cap) {
            let dump = dump_text(&chain.model, admitted.body).unwrap();
            let path = corpus::dump_path(&dir, &variant);
            if corpus::blessing() {
                std::fs::write(&path, dump).unwrap();
            } else {
                assert_eq!(std::fs::read_to_string(&path).unwrap(), dump);
            }

            // The plane contact reaches the bore at radius 0.044339419545.
            let (body, record) =
                fillet(&mut chain.model, side, &[edge], 0.044, &Control::NONE).unwrap();
            full_and_native(&chain.model, body, &record, &variant);
            audit(&chain.model, &[side], body, &record).unwrap();
            if variant == "default" {
                let inputs = corpus::inputs(&dir, &variant).unwrap();
                assert_interruptions(&inputs.model, side, edge, 0.04);
            }
        }
    }
}

type Blend =
    fn(&mut Model, Body, &[Edge], f64, &Control<'_>) -> Result<(Body, Provenance), OpError>;

enum Support {
    Bore,
    Cap,
}

fn full_and_native(
    model: &Model,
    body: Body,
    record: &Provenance,
    variant: &str,
) -> arris_check::Report {
    let report = check(model, body, Level::Full);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{variant}: {report}"
    );
    let bytes = body::write(model, body, record).unwrap();
    let mut read_back = Model::default();
    let read = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    let native = check(&read_back, read.body, Level::Full);
    assert!(
        native.is_ok() && native.unchecked().is_empty(),
        "{variant} native: {native}"
    );
    report
}
