use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Level, check};
use arris::geom::SurfaceKind;
use arris::io::native;
use arris::ops::{Control, OpError, Stop, boolean::interferences, cut};
use arris::topo::{Body, Edge, Model, Orientation, Shape, provenance::audit};
use arris_debug::{corpus, dump_text, fixtures};

pub(super) fn fillet_seam(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let mut model = inputs.model.clone();
    let before = native::to_bytes(&model).unwrap();

    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let paves = interferences(&model, stock, drill, &Control::poll(&count)).unwrap();
    assert!(paves.contacts.is_empty(), "no extra cut-contact ticks");
    // The face pass charges one tick per operand face. Stop as piece
    // selection starts, after the drill's tangent section is ordered.
    let after_split = ticks.load(Ordering::Relaxed)
        + (model.faces(stock).unwrap().len() + model.faces(drill).unwrap().len()) as u64;
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= after_split;
    for (control, cause) in [
        (Control::budget(after_split), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let error = cut(&mut model, stock, drill, &control).unwrap_err();
        let OpError::Interrupted(stopped) = error else {
            panic!("expected interruption after the face split, got {error}");
        };
        assert_eq!((stopped.by, stopped.steps), (cause, after_split));
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }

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
