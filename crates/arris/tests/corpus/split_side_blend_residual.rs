//! Public blend calls on the reducers of the Dec 1, Dec 8 and Dec 9 split draws.

use arris_check::{Classification, Level, check, classify_point};
use arris_debug::{corpus, dump_text, fixtures};
use arris_io::{body, native};
use arris_math::Point3;
use arris_ops::{BlendReason, Control, OpError, Reason, chamfer, fillet, measure::mass_properties};
use arris_topo::provenance::audit;
use arris_topo::{Body, Edge, EntityId, Face, Model, Provenance, Shape};

use super::split_side_fillet::{Blend, assert_interruptions};

#[derive(Clone, Copy)]
pub(super) enum Case {
    BoreChamfer,
    SplitCapFillet,
    FarCapFillet,
}

pub(super) fn run(name: &str, case: Case) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let step = fixture.recipe.steps.last().unwrap();
    let (selector, size, blend) = match step {
        fixtures::Step::Chamfer {
            edges, distance, ..
        } => (&edges[0], distance, chamfer as Blend),
        fixtures::Step::Fillet { edges, radius, .. } => (&edges[0], radius, fillet as Blend),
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
                match (case, surface) {
                    (
                        Case::BoreChamfer | Case::FarCapFillet,
                        arris_geom::Surface::Cylinder { .. },
                    )
                    | (Case::SplitCapFillet, arris_geom::Surface::Plane { .. }) => {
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
        let witness = if matches!(case, Case::FarCapFillet) {
            let mate = tangent_mate(&chain.model, edge, face);
            for rim in [edge, mate] {
                assert_eq!(
                    admitted
                        .provenance
                        .generated_from(rim.shape())
                        .iter()
                        .filter(|shape| matches!(shape.id, EntityId::Face(_)))
                        .count(),
                    1,
                    "{variant}: one stripe on {rim:?}"
                );
                assert!(admitted.provenance.is_deleted(rim.shape()));
            }
            mate
        } else {
            edge
        };
        let delta = match case {
            // Exact BRepCheck accepts the OCCT control. Its absolute differences
            // from the reduced Arris control are below 1e-7 for both changes.
            Case::BoreChamfer => [-0.000744757526263129, -0.013097411021988137],
            // NX meets the rolling-ball law to 2.84e-15. The record carries
            // measurements of both exact bodies in this variant.
            Case::SplitCapFillet => {
                let record = fixture.second_oracle.as_ref().expect("Dec 8 NX record");
                let result = &record.results[&variant];
                let operand = result.operand.as_ref().expect("Dec 8 NX operand measures");
                [result.volume - operand.volume, result.area - operand.area]
            }
            // NX stays on the rolling-ball law to 2.19e-15 on this control.
            Case::FarCapFillet => [-0.000012172849535942078, -0.03540111255403608],
        };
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
        let refused_sizes: &[f64] = match case {
            Case::BoreChamfer => &[0.05, 0.035],
            Case::FarCapFillet => &[0.05],
            Case::SplitCapFillet => &[0.05, 0.045],
        };
        for &size in refused_sizes {
            match blend(&mut chain.model, side, &[edge], size, &Control::NONE) {
                Err(OpError::Degenerate {
                    reason: Reason::Blend(BlendReason::TooLarge),
                    entities,
                }) => {
                    assert_eq!(
                        entities,
                        [witness.shape(), face.shape()],
                        "{variant} at {size}"
                    );
                    assert_eq!(native::to_bytes(&chain.model).unwrap(), before);
                }
                Err(other) => panic!("{variant} at {size}: expected BlendTooLarge, got {other}"),
                Ok((body, _)) => panic!(
                    "{variant} at {size}: expected BlendTooLarge, got a body\n{}",
                    check(&chain.model, body, Level::Full)
                ),
            }
        }
        if matches!(case, Case::BoreChamfer) {
            corpus::run(&dir, &variant).unwrap();
        } else {
            let dump = dump_text(&chain.model, admitted.body).unwrap();
            let path = corpus::dump_path(&dir, &variant);
            if corpus::blessing() {
                std::fs::write(&path, dump).unwrap();
            } else {
                assert_eq!(std::fs::read_to_string(&path).unwrap(), dump);
            }
        }

        let near_limit = match case {
            // The equal-chord contact folds at distance 0.034502000358.
            Case::BoreChamfer => Some(0.034),
            // The plane contact reaches the bore at radius 0.044339419545.
            Case::SplitCapFillet => Some(0.044),
            Case::FarCapFillet => None,
        };
        if let Some(size) = near_limit {
            let (body, record) =
                blend(&mut chain.model, side, &[edge], size, &Control::NONE).unwrap();
            full_and_native(&chain.model, body, &record, &variant);
            audit(&chain.model, &[side], body, &record).unwrap();
        }
        if variant == "default" {
            let inputs = corpus::inputs(&dir, &variant).unwrap();
            assert_interruptions(
                blend,
                &inputs.model,
                side,
                edge,
                size.eval(&params).unwrap(),
            );
        }
    }
}

fn tangent_mate(model: &Model, selected: Edge, wall: Face) -> Edge {
    let curve = model.edge(selected.id).unwrap().curve().unwrap().0;
    let mut mates = model
        .face(wall.id)
        .unwrap()
        .loops()
        .iter()
        .flat_map(|loop_| loop_.coedges())
        .map(|coedge| coedge.edge_use().id)
        .filter(|&id| {
            id != selected.id && model.edge(id).unwrap().curve().map(|(id, _)| id) == Some(curve)
        });
    let mate = mates.next().unwrap();
    assert!(mates.next().is_none());
    Edge::forward(mate)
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
