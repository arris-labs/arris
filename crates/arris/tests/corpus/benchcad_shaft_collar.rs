use core::f64::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, Report, check, classify_point, lumps};
use arris::geom::{Curve2, Surface, SurfaceKind};
use arris::io::{body as body_bytes, native};
use arris::math::{
    Isometry, Point3, Vec3,
    nalgebra::{Unit, UnitQuaternion},
};
use arris::ops::measure::mass_properties;
use arris::ops::{Control, OpError, Stop, boolean::interferences, cut, transform};
use arris::topo::{Body, Edge, Face, Model, Orientation, Provenance, Shape};
use arris_debug::{corpus, dump_text, fixtures};

fn assert_full(model: &Model, body: Body) -> Report {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    report
}

fn assert_collar(model: &Model, body: Body) {
    assert_eq!(assert_full(model, body).euler().unwrap().genus, 1);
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
    assert_follow_on_cut(
        &model,
        result,
        &provenance,
        drill,
        &Vec3::x_axis(),
        Point3::new(6.3975, 0.0, 12.345),
    );
}

/// Check the exact contact and the next transverse channel after native read-back.
pub(super) fn one_rim(name: &str) {
    super::run_variant(name, "default");
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    assert_collar(&inputs.model, stock);
    assert_full(&inputs.model, drill);
    let paves = interferences(&inputs.model, stock, drill, &Control::NONE).unwrap();
    let [(seam, _)] = paves.coincident.as_slice() else {
        panic!("expected the drill seam in the cap plane");
    };
    assert_eq!(paves.paves[seam].len(), 4);
    assert_eq!(
        paves
            .images
            .iter()
            .filter(|image| image.edge == *seam)
            .count(),
        2
    );

    let (result, provenance) = cut(&mut inputs.model, stock, drill, &Control::NONE).unwrap();
    let result_faces = inputs.model.faces(result).unwrap();
    let kept: Vec<_> = inputs
        .model
        .faces(stock)
        .unwrap()
        .into_iter()
        .filter(|face| result_faces.contains(face))
        .collect();
    let [bottom] = kept.as_slice() else {
        panic!("expected only the bottom cap to keep its id");
    };
    let surface = inputs.model.face(bottom.id).unwrap().surface();
    assert!(
        matches!(inputs.model.surface(surface).unwrap(), Surface::Plane { frame }
        if frame.origin().z < 0.0)
    );

    assert_follow_on_cut(
        &inputs.model,
        result,
        &provenance,
        drill,
        &Vec3::z_axis(),
        Point3::new(0.0, 38.9225, 9.6725),
    );
}

/// Measure the signed seam height in units of each incident face pair's tolerance.
pub(super) fn one_rim_offset(name: &str, variant: &str, offset: f64) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, variant).unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let model = &inputs.model;
    assert_collar(model, stock);
    assert_full(model, drill);
    let paves = interferences(model, stock, drill, &Control::NONE).unwrap();
    assert!(
        paves.coincident.is_empty(),
        "the ruling should clear the cap plane"
    );
    let mut torus_pairs = 0;
    for pair in &paves.pairs {
        let stock = model.face(pair.a).unwrap();
        let drill = model.face(pair.b).unwrap();
        if let (
            Surface::Torus {
                frame: torus,
                minor_radius,
                ..
            },
            Surface::Cylinder {
                frame: cylinder,
                radius,
            },
        ) = (
            model.surface(stock.surface()).unwrap(),
            model.surface(drill.surface()).unwrap(),
        ) {
            let seam = cylinder.origin() + cylinder.x().into_inner() * *radius;
            let height = torus.z().dot(&(seam - torus.origin())) - minor_radius;
            let tolerance = stock.tolerance().max(drill.tolerance());
            assert!(
                (height / tolerance - offset).abs() < 0.01,
                "{variant}: height {height}, tolerance {tolerance}"
            );
            torus_pairs += 1;
        }
    }
    assert_eq!(torus_pairs, 2);
    super::run_variant(name, variant);
}

/// Hold the near-seam cut to Open CASCADE's measures with the seam on
/// the exposed side of the same drill.
pub(super) fn seam_within_tolerance(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    assert_collar(&inputs.model, stock);
    assert_full(&inputs.model, drill);
    let (body, _) = cut(&mut inputs.model, stock, drill, &Control::NONE).unwrap();
    assert_collar(&inputs.model, body);

    let expected = &fixture.expected.results["seam-above"];
    let tolerance = fixture.recipe.tolerances;
    let found = mass_properties(&inputs.model, body, &Control::NONE).unwrap();
    let volume = expected.volume.unwrap();
    let area = expected.area.unwrap();
    assert!((found.volume - volume).abs() <= volume * tolerance.volume_rel);
    assert!((found.area - area).abs() <= area * tolerance.area_rel);
    assert!(
        (found.centroid - Point3::from(expected.centroid.unwrap())).norm()
            <= tolerance.centroid_abs
    );
    for probe in &expected.probes {
        let class = match classify_point(&inputs.model, body, Point3::from(probe.point)).unwrap() {
            Classification::Inside => fixtures::Class::In,
            Classification::Outside => fixtures::Class::Out,
            Classification::On(_) => fixtures::Class::On,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}

pub(super) fn bored_rim(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let model = &mut inputs.model;
    assert_collar(model, stock);
    assert_full(model, drill);
    let paves = interferences(model, stock, drill, &Control::NONE).unwrap();
    let (result, provenance) = cut(model, stock, drill, &Control::NONE).unwrap();

    let mut rounded_rims = 0;
    for pair in &paves.pairs {
        if model
            .surface(model.face(pair.a).unwrap().surface())
            .unwrap()
            .kind()
            == SurfaceKind::Torus
        {
            let torus = Shape::new(pair.a, Orientation::Forward);
            let wall = Shape::new(pair.b, Orientation::Forward);
            assert_eq!(provenance.modified_from(torus).len(), 1);
            let edges = provenance.generated_pair(torus, wall);
            assert_eq!(
                edges.iter().filter(|&&s| Edge::try_from(s).is_ok()).count(),
                2
            );
            rounded_rims += 1;
        }
    }
    assert_eq!(rounded_rims, 2);
    assert_follow_on_cut(
        model,
        result,
        &provenance,
        drill,
        &Vec3::x_axis(),
        Point3::new(10.5, 0.0, 52.0),
    );
}

pub(super) fn repeated_drill(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, drill) = inputs.operands().unwrap();
    let model = &mut inputs.model;
    assert_collar(model, stock);
    assert_full(model, drill);
    let paves = interferences(model, stock, drill, &Control::NONE).unwrap();
    assert!(paves.sections.is_empty());
    assert_eq!(paves.blocks.len(), 2);
    let (result, provenance) = cut(model, stock, drill, &Control::NONE).unwrap();

    let mut fitted_images = 0;
    for image in &paves.images {
        if matches!(image.pcurve, Curve2::Nurbs(_)) {
            let source = Shape::new(image.edge, Orientation::Forward);
            let [piece] = provenance.modified_from(source) else {
                panic!("expected a retained image of {source}");
            };
            let edge = Edge::try_from(*piece).unwrap();
            assert_eq!(model.edge_uses(edge.id).unwrap().len(), 2);
            fitted_images += 1;
        }
    }
    assert_eq!(fitted_images, 4);
    assert_follow_on_cut(
        model,
        result,
        &provenance,
        drill,
        &Vec3::y_axis(),
        Point3::new(0.0, -7.2, 16.0),
    );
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

fn assert_follow_on_cut(
    model: &Model,
    result: Body,
    provenance: &Provenance,
    drill: Body,
    axis: &Unit<Vec3>,
    channel: Point3,
) {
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
    let quarter_turn = Isometry::from_rotation(UnitQuaternion::from_axis_angle(axis, FRAC_PI_2));
    let (drill, _) = transform(&mut read, drill, &quarter_turn, &Control::NONE).unwrap();
    let next_channel = quarter_turn.apply(channel);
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
