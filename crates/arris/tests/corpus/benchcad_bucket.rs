use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::domain::FaceDomain;
use arris::check::{Classification, Level, Report, check, classify_point, lumps};
use arris::geom::region2::Side;
use arris::io::{body as body_bytes, native};
use arris::math::Point3;
use arris::ops::{
    BooleanReason, Control, OpError, Reason, Stop,
    boolean::{Interferences, interferences},
    common, cut, fuse,
};
use arris::topo::{
    Body, Edge, EntityId, IdMap, Model, Provenance, Shape, Vertex, provenance::audit,
};
use arris_debug::{corpus, dump_text, fixtures};

pub(super) fn rim_midpoint(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (cone, lug) = inputs.operands().unwrap();
    let mut model = inputs.model.clone();
    let before = native::to_bytes(&model).unwrap();

    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let paves = interferences(&model, cone, lug, &Control::poll(&count)).unwrap();
    let [touch] = paves.crossings.as_slice() else {
        panic!("expected one coincident-trim hit:\n{paves}");
    };
    assert!(touch.tangent && touch.vertex.is_none(), "{paves}");
    assert!(
        paves.images.is_empty() && paves.blocks.is_empty(),
        "{paves}"
    );

    // No image or common block is fitted here. The final pave tick
    // checks the exterior trim touch in the coincident image pass.
    let at_image = ticks.load(Ordering::Relaxed) - 1;
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= at_image;
    for (control, cause) in [
        (Control::budget(at_image), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let err = fuse(&mut model, cone, lug, &control).unwrap_err();
        let OpError::Interrupted(interrupted) = err else {
            panic!("expected interruption in image placement, got {err}");
        };
        assert_eq!((interrupted.by, interrupted.steps), (cause, at_image));
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }

    let (result, provenance) = fuse(&mut model, cone, lug, &Control::NONE).unwrap();
    let dump = dump_text(&model, result).unwrap();
    let mut replay = inputs.model;
    let (replayed, replay_provenance) = fuse(&mut replay, cone, lug, &Control::NONE).unwrap();
    assert_eq!(dump_text(&replay, replayed).unwrap(), dump);
    assert_eq!(replay_provenance, provenance);

    let result_ids = model.closure(result).unwrap();
    assert_eq!(provenance.outputs().len(), 3, "one body and two shells");
    assert_eq!(provenance.origins_recorded().count(), 4);
    assert_eq!(provenance.deleted().count(), 0);
    for input in [cone, lug] {
        assert_eq!(
            provenance.modified_from(Shape::from(input)),
            [result.into()]
        );
        let source = model.closure(input).unwrap();
        assert!(source.faces.iter().all(|id| result_ids.faces.contains(id)));
        assert!(source.edges.iter().all(|id| result_ids.edges.contains(id)));
        assert!(
            source
                .vertices
                .iter()
                .all(|id| result_ids.vertices.contains(id))
        );
    }

    let bytes = body_bytes::write(&model, result, &provenance).unwrap();
    let mut read = Model::default();
    let imported = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
    let report = check(&read, imported.body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(report.euler().unwrap().genus, 0, "{report}");
    assert_eq!(lumps(&read, imported.body).unwrap().len(), 2);
    assert_eq!(imported.provenance, provenance);
}

pub(super) fn rim_offset(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let inputs = corpus::inputs(&dir, &variant).unwrap();
        let (cone, lug) = inputs.operands().unwrap();
        let mut model = inputs.model;
        assert_lumps(&model, cone, 1);
        assert_lumps(&model, lug, 1);

        let paves = interferences(&model, cone, lug, &Control::NONE).unwrap();
        let [touch] = paves.crossings.as_slice() else {
            panic!("expected one exterior trim touch:\n{paves}");
        };
        let rim = model.edge(touch.a).unwrap();
        let lug_edge = model.edge(touch.b).unwrap();
        let (curve, range) = rim.curve().unwrap();
        let midpoint = model.curve(curve).unwrap().point(range.midpoint());
        let offset = (midpoint - touch.point).norm();
        let linear = rim.tolerance().max(lug_edge.tolerance());
        assert_eq!(
            offset <= linear,
            variant == "within-hit-tolerance",
            "midpoint displacement {offset}, hit tolerance {linear}"
        );
        let cap = paves.pairs[touch.pair].b;
        let face = model.face(cap).unwrap();
        let domain = FaceDomain::of(&model, cap, face.tolerance()).unwrap();
        let surface = model.surface(face.surface()).unwrap();
        let uv = surface.project(midpoint).unwrap().uv;
        assert_eq!(domain.side(uv).0, Side::Boundary);

        let (fused, history) = fuse(&mut model, cone, lug, &Control::NONE).unwrap();
        assert_contact(&model, &paves, &history);
        audit(&model, &[cone, lug], fused, &history).unwrap();
        let bytes = body_bytes::write(&model, fused, &history).unwrap();
        let mut read = Model::default();
        let imported = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
        assert_lumps(&read, imported.body, 2);
        assert_eq!(imported.provenance, history);

        let (cut_body, history) = cut(&mut model, cone, lug, &Control::NONE).unwrap();
        assert_lumps(&model, cut_body, 1);
        audit(&model, &[cone, lug], cut_body, &history).unwrap();
        let cone_ids = model.closure(cone).unwrap();
        let cut_ids = model.closure(cut_body).unwrap();
        assert_eq!(cut_ids.faces, cone_ids.faces);
        assert_eq!(cut_ids.edges, cone_ids.edges);
        assert_eq!(cut_ids.vertices, cone_ids.vertices);
        let common = common(&mut model, cone, lug, &Control::NONE);
        assert!(
            matches!(
                common,
                Err(OpError::Degenerate {
                    reason: Reason::Boolean(BooleanReason::Empty),
                    ..
                })
            ),
            "{common:?}"
        );
    }
}

/// Exercise both fuses with the first result read into a fresh model.
pub(super) fn frustum(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let mut recipe = fixture.recipe.clone();
        recipe.params = recipe.params_of(&variant).unwrap();
        let mut inputs = corpus::inputs_for_step(name, &recipe, "first").unwrap();
        let (cup, positive) = inputs.operands().unwrap();
        let fixtures::Step::Fuse {
            b: Some(negative), ..
        } = fixture.recipe.steps.last().unwrap()
        else {
            panic!("{name}: expected a pairwise fuse");
        };
        assert_lumps(&inputs.model, cup, 1);
        assert_lumps(&inputs.model, positive, 1);

        let first_paves = interferences(&inputs.model, cup, positive, &Control::NONE).unwrap();
        let (first, history) = fuse(&mut inputs.model, cup, positive, &Control::NONE).unwrap();
        audit(&inputs.model, &[cup, positive], first, &history).unwrap();
        assert_contact(&inputs.model, &first_paves, &history);
        let first_bytes = body_bytes::write(&inputs.model, first, &history).unwrap();

        // Take the second operand from a model built at four times the
        // default tolerance. Its geometry is the same as in the oracle recipe.
        let unequal = variant == "unequal";
        let negative_bytes = if unequal {
            let mut loose = recipe.clone();
            loose.precision.default_tolerance *= 4.0;
            let inputs = corpus::inputs_for_step(name, &loose, "first").unwrap();
            body_bytes::write(&inputs.model, inputs.bodies[negative], &Provenance::new())
        } else {
            body_bytes::write(&inputs.model, inputs.bodies[negative], &Provenance::new())
        }
        .unwrap();

        let mut model = Model::new(recipe.precision.precision()).unwrap();
        let first = body_bytes::read(&mut model, &first_bytes, &Control::NONE).unwrap();
        assert_eq!(first.provenance, history);
        let negative = body_bytes::read(&mut model, &negative_bytes, &Control::NONE).unwrap();
        assert_lumps(&model, first.body, 2);
        assert_lumps(&model, negative.body, 1);
        let paves = interferences(&model, first.body, negative.body, &Control::NONE).unwrap();
        let (result, history) = fuse(&mut model, first.body, negative.body, &Control::NONE)
            .unwrap_or_else(|err| panic!("{name} [{variant}]: {err}\n{paves}"));
        audit(&model, &[first.body, negative.body], result, &history).unwrap();

        let gap = recipe.params["gap"];
        if gap > 0.0 {
            assert_clearance(&model, first.body, negative.body, gap, &variant, &paves);
            assert_kept_trims(&history);
        } else if gap < 0.0 {
            assert_overlap(&paves, &history);
        } else {
            assert_contact(&model, &paves, &history);
        }

        let bytes = body_bytes::write(&model, result, &history).unwrap();
        let mut read = Model::new(recipe.precision.precision()).unwrap();
        let imported = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
        let expected = &fixture.expected.results[&variant];
        let report = assert_lumps(&read, imported.body, expected.counts.solids);
        assert_eq!(imported.provenance, history);
        let chain = corpus::Chain {
            model: read,
            steps: BTreeMap::from([(
                recipe.result.clone(),
                corpus::Made {
                    body: imported.body,
                    provenance: imported.translated(&IdMap::default()),
                    inputs: Vec::new(),
                    outputs: vec![imported.body],
                },
            )]),
            profiles: BTreeMap::new(),
            result: recipe.result,
            params: recipe.params,
            variant: variant.clone(),
        };
        corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
        corpus::measure_stage(&fixture, &chain, expected).unwrap();
        corpus::probe_stage(&fixture, &chain, expected).unwrap();
    }
    super::run(name);
}

fn assert_lumps(model: &Model, body: Body, expected: usize) -> Report {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(report.euler().unwrap().genus, 0, "{report}");
    let lumps = lumps(model, body).unwrap();
    assert_eq!(lumps.len(), expected, "{report}");
    assert!(lumps.iter().all(|lump| lump.voids.is_empty()));
    report
}

fn assert_contact(model: &Model, paves: &Interferences, history: &Provenance) {
    let [touch] = paves.crossings.as_slice() else {
        panic!("expected one exterior trim touch:\n{paves}");
    };
    assert!(touch.tangent && touch.vertex.is_none(), "{paves}");
    assert!(
        paves.images.is_empty() && paves.blocks.is_empty(),
        "{paves}"
    );

    // At the closed rim's seam the existing vertex participates in
    // the contact. Each shell gets its own copy from that origin.
    let rim = model.edge(touch.a).unwrap();
    let source = model.vertex(rim.start()).unwrap();
    let copies = history.modified_from(Shape::from(Vertex::forward(rim.start())));
    if (source.point() - touch.point).norm() <= source.tolerance() {
        let [a, b] = copies else {
            panic!("expected two copies from the rim vertex, got {copies:?}");
        };
        assert_ne!(a, b);
        for copy in [a, b] {
            let copy = model.vertex(Vertex::try_from(*copy).unwrap().id).unwrap();
            assert!((copy.point() - source.point()).norm() <= copy.tolerance());
        }
    } else {
        assert_kept_trims(history);
    }
}

// With the provenance audit above, these records require the result to
// keep all the input face, edge and vertex ids.
fn assert_kept_trims(history: &Provenance) {
    assert_eq!(history.deleted().count(), 0);
    assert!(
        history
            .outputs()
            .iter()
            .all(|out| matches!(out.id, EntityId::Body(_) | EntityId::Shell(_))),
        "{history:?}"
    );
}

fn assert_overlap(paves: &Interferences, history: &Provenance) {
    assert!(
        !paves.sections.is_empty() && !paves.images.is_empty(),
        "{paves}"
    );
    assert_eq!(paves.crossings.len(), 2, "{paves}");
    for crossing in &paves.crossings {
        assert!(!crossing.tangent && crossing.vertex.is_some(), "{paves}");
        for edge in [crossing.a, crossing.b] {
            assert!(
                history
                    .generated_from(Shape::from(Edge::forward(edge)))
                    .iter()
                    .any(|out| Vertex::try_from(*out).is_ok()),
                "crossing on {edge} has no generated vertex"
            );
        }
    }
}

fn assert_clearance(
    model: &Model,
    cup_with_positive_box: Body,
    negative_box: Body,
    gap: f64,
    variant: &str,
    paves: &Interferences,
) {
    let rim_point = Point3::new(-2.0, 3.0, 0.0);
    let box_point = Point3::new(-2.0 - gap, 3.0, 0.0);
    let edge_at = |body, point| {
        let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
            panic!("expected an incident edge at {point}");
        };
        model.edge(Edge::try_from(shape).unwrap().id).unwrap()
    };
    let rim_tol = edge_at(cup_with_positive_box, rim_point).tolerance();
    let box_tol = edge_at(negative_box, box_point).tolerance();
    let distance = (rim_point - box_point).norm();
    if variant == "unequal" {
        assert!(rim_tol < distance && distance < box_tol);
    } else {
        assert_eq!(rim_tol, box_tol);
    }
    let near = distance <= rim_tol.max(box_tol);
    assert_eq!(
        near,
        variant != "default",
        "gap {distance}, tolerances {rim_tol} and {box_tol}"
    );
    assert_eq!(paves.crossings.len(), usize::from(near), "{paves}");
    assert!(
        paves
            .crossings
            .iter()
            .all(|hit| hit.tangent && hit.vertex.is_none()),
        "{paves}"
    );
    assert!(
        paves.images.is_empty() && paves.blocks.is_empty(),
        "{paves}"
    );
}
