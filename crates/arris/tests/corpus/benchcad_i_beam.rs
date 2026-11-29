use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Level, check, lumps};
use arris::geom::{Curve, MeetKind, SurfaceKind};
use arris::io::{body as body_bytes, native, step};
use arris::ops::{
    Control, Fault, OpError, SplitFault, Stop,
    boolean::{Interferences, interferences},
    cut, cut_many,
};
use arris::topo::{Body, Edge, Face, Model, Orientation, Provenance, Shape, provenance::audit};
use arris_debug::{corpus, dump_text, fixtures, oracle};

pub(super) fn fillet_seam(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let mut model = inputs.model.clone();
    assert_split_rollback(&mut model, stock, drill);

    let (result, provenance) = cut(&mut model, stock, drill, &Control::NONE).unwrap();
    let report = check(&model, result, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let dump = dump_text(&model, result).unwrap();
    assert_eq!(
        dump,
        std::fs::read_to_string(corpus::dump_path(&dir, "default")).unwrap()
    );

    audit(&model, &[stock, drill], result, &provenance).unwrap();
    let fillet = cylinder_face(&model, stock);
    let drill_wall = cylinder_face(&model, drill);
    assert!(provenance.is_deleted(drill_wall));
    let sections: Vec<_> = provenance
        .generated_pair(fillet, drill_wall)
        .into_iter()
        .filter_map(|s| Edge::try_from(s).ok())
        .collect();
    assert_eq!(sections.len(), 2);
    for section in sections {
        assert_eq!(model.edge_uses(section.id).unwrap().len(), 2);
    }

    let mut replay = inputs.model;
    let (replayed, replay_provenance) = cut(&mut replay, stock, drill, &Control::NONE).unwrap();
    assert_eq!((replayed, replay_provenance), (result, provenance));
    assert_eq!(
        native::to_bytes(&replay).unwrap(),
        native::to_bytes(&model).unwrap()
    );
}

pub(super) fn near_plane(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    for variant in ["default", "outboard"] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (stock, drill) = inputs.operands().unwrap();
        let mut model = inputs.model;
        let paves = assert_split_rollback(&mut model, stock, drill);
        let (pair, faces) = paves
            .pairs
            .iter()
            .enumerate()
            .find(|(_, pair)| {
                pair.intersection
                    .curves()
                    .iter()
                    .filter(|m| {
                        m.kind == MeetKind::Crossing && matches!(m.curve, Curve::Line { .. })
                    })
                    .count()
                    == 2
            })
            .unwrap();
        let wall = Face::try_from(cylinder_face(&model, drill)).unwrap();
        assert_eq!(faces.b, wall.id);
        let wall = model.face(wall.id).unwrap();
        let uses: Vec<_> = wall.loops().iter().flat_map(|l| l.coedges()).collect();
        let seam = uses
            .iter()
            .find(|c| uses.iter().filter(|d| d.edge() == c.edge()).count() == 2)
            .unwrap()
            .edge();
        let lines: Vec<_> = paves.curves.iter().filter(|s| s.pair == pair).collect();
        assert_eq!(lines.len(), 2);
        for line in lines {
            assert_eq!(line.edges.len(), 1, "{variant}: {line:?}");
            for pave in &line.paves {
                assert!(!paves.paves.get(&seam).is_some_and(|seam_paves| {
                    seam_paves.iter().any(|s| s.vertex == pave.vertex)
                }));
            }
        }
        assert!(!paves.coincident.contains(&(seam, faces.a)));
        assert!(!paves.images.iter().any(|image| image.edge == seam));
    }

    // The stored strip has chart area 2.232802e-5 and perimeter
    // 18.006327 on the radius-two drill. L4's linear limit is
    // 4 * area / perimeter, about 4.960039e-6.
    let (mut model, stock, drill) = chart_inputs(name, 4.95e-6);
    assert_split_rollback(&mut model, stock, drill);
    let (result, history) = cut(&mut model, stock, drill, &Control::NONE).unwrap();
    audit(&model, &[stock, drill], result, &history).unwrap();
    assert_oracle_result(name, "default", "above-chart-clearance", &model, result);

    let (mut model, stock, drill) = chart_inputs(name, 4.97e-6);
    assert_chart_refusal(&mut model, stock, drill);
}

pub(super) fn narrow_chart(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    assert_chart_refusal(&mut inputs.model, stock, drill);
}

pub(super) fn narrow_chart_step(name: &str) {
    let (mut model, stock, drill) = chart_inputs(name, 4.9e-8);
    let (result, history) = cut(&mut model, stock, drill, &Control::NONE).unwrap();
    audit(&model, &[stock, drill], result, &history).unwrap();
    assert_oracle_result(name, "default", "narrow-chart-step", &model, result);
}

fn chart_inputs(name: &str, parametric_tolerance: f64) -> (Model, Body, Body) {
    let dir = fixtures::corpus_root().join(name);
    let mut recipe = fixtures::load(&dir).unwrap().recipe;
    recipe.precision.parametric_tolerance = parametric_tolerance;
    let inputs = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    (inputs.model, stock, drill)
}

fn assert_chart_refusal(model: &mut Model, stock: Body, drill: Body) {
    let wall = Face::try_from(cylinder_face(model, drill)).unwrap();
    assert_full(model, stock);
    assert_full(model, drill);
    let before = native::to_bytes(model).unwrap();
    let error = cut(model, stock, drill, &Control::NONE).unwrap_err();
    assert!(
        matches!(error, OpError::Internal(Fault::Split(SplitFault::NoInterior { face })) if face == wall.id),
        "expected the drill wall's chart refusal, got {error}"
    );
    assert_eq!(native::to_bytes(model).unwrap(), before);
}

fn assert_split_rollback(model: &mut Model, stock: Body, drill: Body) -> Interferences {
    let before = native::to_bytes(model).unwrap();
    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let paves = interferences(model, stock, drill, &Control::poll(&count)).unwrap();
    assert!(paves.contacts.is_empty(), "no extra cut-contact ticks");
    // The face pass charges one tick per operand face. Interrupt at
    // piece selection, after the arrangements have been built.
    let after_split = ticks.load(Ordering::Relaxed)
        + (model.faces(stock).unwrap().len() + model.faces(drill).unwrap().len()) as u64;
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= after_split;
    for (control, cause) in [
        (Control::budget(after_split), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let error = cut(model, stock, drill, &control).unwrap_err();
        let OpError::Interrupted(stopped) = error else {
            panic!("expected interruption after the face split, got {error}");
        };
        assert_eq!((stopped.by, stopped.steps), (cause, after_split));
        assert_eq!(native::to_bytes(model).unwrap(), before);
    }
    paves
}

pub(super) fn unequal_tolerances(name: &str, looser_stock: bool) {
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let mut recipe = fixtures::load(&dir).unwrap().recipe;
    recipe.precision.default_tolerance *= 2.0;
    let loose = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
    let (loose_stock, loose_drill) = loose.operands().unwrap();
    let model = &mut inputs.model;
    let (stock, drill, tag) = if looser_stock {
        let (stock, _) = model.import(&loose.model, loose_stock).unwrap();
        (stock, drill, "loose-stock")
    } else {
        let (drill, _) = model.import(&loose.model, loose_drill).unwrap();
        (stock, drill, "loose-drill")
    };
    let fillet = Face::try_from(cylinder_face(model, stock)).unwrap();
    let drill_wall = cylinder_face(model, drill);
    let wall = Face::try_from(drill_wall).unwrap();
    let stock_tolerance = model.face(fillet.id).unwrap().tolerance();
    let drill_tolerance = model.face(wall.id).unwrap().tolerance();
    if looser_stock {
        assert!(stock_tolerance > drill_tolerance);
    } else {
        assert!(drill_tolerance > stock_tolerance);
    }
    assert_full(model, stock);
    assert_full(model, drill);
    let paves = assert_split_rollback(model, stock, drill);
    let [image] = paves.images.as_slice() else {
        panic!("expected one image of the drill seam on the stock");
    };
    let pair = &paves.pairs[image.pair];
    assert_eq!(pair.b, wall.id);
    let front = Shape::new(pair.a, Orientation::Forward);
    assert_eq!(model.face(pair.a).unwrap().tolerance(), stock_tolerance);
    let seam = model.edge(image.edge).unwrap();
    assert_eq!(seam.tolerance(), drill_tolerance);
    let seam_uses = model.edge_uses(image.edge).unwrap();
    assert_eq!(seam_uses.len(), 2);
    assert!(seam_uses.iter().all(|u| u.face == wall.id));
    let image_tolerance = stock_tolerance.max(drill_tolerance);
    assert_eq!(image.tolerance, image_tolerance);

    let (result, history) = cut(model, stock, drill, &Control::NONE).unwrap();
    audit(model, &[stock, drill], result, &history).unwrap();
    assert_oracle_result(name, "default", tag, model, result);
    let source = Shape::new(image.edge, Orientation::Forward);
    let piece = history
        .generated_from(source)
        .iter()
        .map(|&s| Edge::try_from(s).unwrap())
        .find(|e| model.edge(e.id).unwrap().range() == image.range)
        .expect("the imaged block is a retained piece of the drill seam");
    let edge = model.edge(piece.id).unwrap();
    assert_eq!(edge.tolerance(), image_tolerance);
    for end in [edge.start(), edge.end()] {
        assert!(model.vertex(end).unwrap().tolerance() >= image_tolerance);
    }
    let uses = model.edge_uses(piece.id).unwrap();
    assert_eq!(uses.len(), 2);
    for origin in [
        history.modified_from(front),
        history.generated_from(drill_wall),
    ] {
        assert!(
            uses.iter()
                .any(|u| origin.contains(&Shape::new(u.face, Orientation::Forward)))
        );
    }

    if looser_stock {
        let dump = dump_text(model, result).unwrap();
        let path = corpus::dump_path(&dir, "default");
        if corpus::blessing() {
            std::fs::write(path, dump).unwrap();
        } else {
            assert_eq!(dump, std::fs::read_to_string(path).unwrap());
        }
    }
}

fn cylinder_face(model: &Model, body: Body) -> Shape {
    let faces: Vec<_> = model
        .faces(body)
        .unwrap()
        .into_iter()
        .filter(|face| {
            let face = model.face(face.id).unwrap();
            model.surface(face.surface()).unwrap().kind() == SurfaceKind::Cylinder
        })
        .collect();
    let [face] = faces.as_slice() else {
        panic!("expected one cylinder face on {body}");
    };
    Shape::new(face.id, Orientation::Forward)
}

pub(super) fn three_bores(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    for variant in ["default", "010860"] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (stock, tools) = inputs.cut_operands().unwrap();
        let [_, _, _] = tools.as_slice() else {
            panic!("expected the through, end and outside drills");
        };
        let mut model = inputs.model;
        let mut sequential = stock;
        for &tool in &tools {
            let (next, history) = cut(&mut model, sequential, tool, &Control::NONE).unwrap();
            audit(&model, &[sequential, tool], next, &history).unwrap();
            assert_full(&model, next);
            sequential = next;
        }
        assert_oracle_result(name, variant, "sequential", &model, sequential);

        let bytes = body_bytes::write(&model, stock, &Provenance::default()).unwrap();
        let read_stock = body_bytes::read(&mut model, &bytes, &Control::NONE)
            .unwrap()
            .body;
        assert_full(&model, read_stock);
        let (result, history) = cut_many(&mut model, read_stock, &tools, &Control::NONE).unwrap();
        let operands: Vec<_> = core::iter::once(read_stock)
            .chain(tools.iter().copied())
            .collect();
        audit(&model, &operands, result, &history).unwrap();
        let result_bytes = body_bytes::write(&model, result, &history).unwrap();
        let mut read_model = Model::new(model.precision()).unwrap();
        let read_result = body_bytes::read(&mut read_model, &result_bytes, &Control::NONE)
            .unwrap()
            .body;
        assert_oracle_result(name, variant, "native-read", &read_model, read_result);
    }
}

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn assert_oracle_result(name: &str, variant: &str, path: &str, model: &Model, body: Body) {
    assert_full(model, body);
    assert_eq!(lumps(model, body).unwrap().len(), 1);
    let text = step::write(model, &[body]).unwrap();
    oracle::compare(
        name,
        &text,
        Some(variant),
        &format!("{}-{variant}-{path}", name.replace('/', "-")),
    )
    .unwrap();
}
