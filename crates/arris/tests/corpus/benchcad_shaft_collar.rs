use core::f64::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::{Surface, SurfaceKind};
use arris::io::{body as body_bytes, native};
use arris::math::{Isometry, Point3, Vec3, nalgebra::UnitQuaternion};
use arris::ops::{Control, OpError, Stop, boolean::interferences, cut, transform};
use arris::topo::{Body, Edge, Face, Model, Orientation, Provenance, Shape};
use arris_debug::{corpus, dump_text, fixtures};

fn assert_collar(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(report.euler().unwrap().genus, 1);
    assert_eq!(lumps(model, body).unwrap().len(), 1);
}

/// Hold both rims' provenance, the result's replay and native read-back,
/// and rollback while the cut is splitting the operand faces.
pub(super) fn two_rims(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let drill_faces = inputs.model.faces(drill).unwrap();
    let drill_wall_index = drill_faces
        .iter()
        .position(|wall| {
            let face = inputs.model.face(wall.id).unwrap();
            inputs.model.surface(face.surface()).unwrap().kind() == SurfaceKind::Cylinder
        })
        .unwrap();

    let mut model = inputs.model.clone();
    let (result, provenance) = cut(&mut model, stock, drill, &Control::NONE).unwrap();
    assert_rim_origins(
        &model,
        stock,
        drill_faces[drill_wall_index],
        result,
        &provenance,
    );

    let mut replay = inputs.model;
    let before = native::to_bytes(&replay).unwrap();
    let pave_ticks = AtomicU64::new(0);
    let count = || {
        pave_ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let paves = interferences(&replay, stock, drill, &Control::poll(&count)).unwrap();
    assert!(paves.contacts.is_empty(), "no extra cut-contact ticks");
    // The face pass follows the pave pass, one tick per face, stock
    // first. Stop at the tick that would split the drill wall.
    let first_split = pave_ticks.load(Ordering::Relaxed);
    let stock_faces = replay.faces(stock).unwrap().len() as u64;
    let wall_split = first_split + stock_faces + drill_wall_index as u64;
    let budget = cut(&mut replay, stock, drill, &Control::budget(wall_split)).unwrap_err();
    let OpError::Interrupted(budget) = budget else {
        panic!("expected budget interruption, got {budget}");
    };
    assert_eq!((budget.by, budget.steps), (Stop::Budget, wall_split));
    assert_eq!(native::to_bytes(&replay).unwrap(), before);

    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= wall_split;
    let poll = cut(&mut replay, stock, drill, &Control::poll(&stop)).unwrap_err();
    let OpError::Interrupted(poll) = poll else {
        panic!("expected caller interruption, got {poll}");
    };
    assert_eq!(poll.by, Stop::Poll);
    // Parallel work can poll in a different face order.
    assert!(
        (first_split..first_split + stock_faces + drill_faces.len() as u64).contains(&poll.steps)
    );
    assert_eq!(native::to_bytes(&replay).unwrap(), before);

    let (replayed, _) = cut(&mut replay, stock, drill, &Control::NONE).unwrap();
    let dump = dump_text(&model, result).unwrap();
    assert_eq!(dump_text(&replay, replayed).unwrap(), dump);
    assert_follow_on_cut(&model, result, &provenance, drill);
}

fn assert_rim_origins(
    model: &Model,
    stock: Body,
    drill_wall: Face,
    result: Body,
    provenance: &Provenance,
) {
    let stock_faces = model.faces(stock).unwrap();
    let cap_id = stock_faces
        .iter()
        .find(|f| {
            let face = model.face(f.id).unwrap();
            matches!(model.surface(face.surface()).unwrap(), Surface::Plane { frame }
                if frame.origin().x > 0.0)
        })
        .unwrap()
        .id;
    let result_faces = model.faces(result).unwrap();
    let source = Shape::new(cap_id, Orientation::Forward);
    assert_eq!(provenance.modified_from(source).len(), 2);
    let mut changed = vec![cap_id];
    let cap = model.face(cap_id).unwrap();
    assert_eq!(cap.loops().len(), 2);
    for ring in cap.loops() {
        let [rim] = ring.coedges() else {
            panic!("expected one circular edge in the original rim");
        };
        let rim = rim.edge();
        let torus = model
            .edge_uses(rim)
            .unwrap()
            .iter()
            .find(|u| u.face != cap_id)
            .unwrap()
            .face;
        changed.push(torus);
        let torus = Shape::new(torus, Orientation::Forward);
        assert_eq!(provenance.modified_from(torus).len(), 1);
        let drill = Shape::new(drill_wall.id, Orientation::Forward);
        let sections = provenance.generated_pair(torus, drill);
        let sections: Vec<_> = sections
            .iter()
            .filter_map(|&s| Edge::try_from(s).ok())
            .collect();
        assert_eq!(sections.len(), 2);
        let rim_pieces = provenance.modified_from(Shape::new(rim, Orientation::Forward));
        assert_eq!(rim_pieces.len(), 3);
        let mut rim_vertices = Vec::new();
        for &piece in rim_pieces {
            let edge = model.edge(Edge::try_from(piece).unwrap().id).unwrap();
            rim_vertices.extend([edge.start(), edge.end()]);
        }
        for section in sections {
            let edge = model.edge(section.id).unwrap();
            assert!(rim_vertices.contains(&edge.start()) && rim_vertices.contains(&edge.end()));
            assert_eq!(model.edge_uses(section.id).unwrap().len(), 2);
        }
    }

    assert_eq!(stock_faces.len() - changed.len(), 5);
    for face in stock_faces.iter().filter(|f| !changed.contains(&f.id)) {
        assert!(result_faces.contains(face), "lost kept face {face}");
        let source = Shape::new(face.id, Orientation::Forward);
        assert!(provenance.modified_from(source).is_empty());
        assert!(!provenance.is_deleted(source));
    }
}

fn assert_follow_on_cut(model: &Model, result: Body, provenance: &Provenance, drill: Body) {
    let bytes = body_bytes::write(model, result, provenance).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let read_back = body_bytes::read(&mut read, &bytes, &Control::NONE)
        .unwrap()
        .body;
    assert_collar(&read, read_back);

    let drill = body_bytes::write(model, drill, &Provenance::new()).unwrap();
    let drill = body_bytes::read(&mut read, &drill, &Control::NONE)
        .unwrap()
        .body;
    let quarter_turn =
        Isometry::from_rotation(UnitQuaternion::from_axis_angle(&Vec3::x_axis(), FRAC_PI_2));
    let (drill, _) = transform(&mut read, drill, &quarter_turn, &Control::NONE).unwrap();
    let next_channel = quarter_turn.apply(Point3::new(6.3975, 0.0, 12.345));
    assert_eq!(
        classify_point(&read, read_back, next_channel).unwrap(),
        Classification::Inside
    );
    let (twice, _) = cut(&mut read, read_back, drill, &Control::NONE).unwrap();
    assert_collar(&read, twice);
    assert_eq!(
        classify_point(&read, twice, next_channel).unwrap(),
        Classification::Outside
    );
}
