use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, Unchecked, check, classify_point};
use arris::geom::{Curve, Curve2, Surface, SurfaceKind};
use arris::io::{body as body_bytes, native};
use arris::math::{
    Isometry, Point2, Point3, Vec3,
    nalgebra::{Quaternion, UnitQuaternion},
};
use arris::ops::measure::mass_properties;
use arris::ops::{OpError, fillet, transform};
use arris::topo::{Body, Edge, Face, FaceId, Model, Provenance, ShellId, entity::BodyKind};
use arris::{Control, Stop};
use arris_debug::prop::twin::nurbs_twin_faces;
use arris_debug::testing::{close_to, fitted_rel};
use arris_debug::{corpus, dump_text, fixtures};

pub(super) fn fillet_both(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let analytic = corpus::chain(&dir, "default").unwrap();
    let (analytic_body, analytic_report) = corpus::check_stage(&fixture, &analytic).unwrap();
    assert!(analytic_report.unchecked().is_empty(), "{analytic_report}");
    corpus::counts_stage(&fixture, &analytic, &analytic_report, expected).unwrap();
    corpus::measure_stage(&fixture, &analytic, expected).unwrap();
    corpus::probe_stage(&fixture, &analytic, expected).unwrap();
    corpus::provenance_stage(&fixture, &analytic).unwrap();
    let analytic_mass = mass_properties(&analytic.model, analytic_body, &Control::NONE).unwrap();

    let inputs = corpus::inputs(&dir, "default").unwrap();
    let fixtures::Step::Fillet { edges, radius, .. } = inputs.result else {
        panic!("expected a fillet");
    };
    let params = fixture.recipe.params_of("default").unwrap();
    let [point] = edges.as_slice() else {
        panic!("expected one fillet edge");
    };
    let point = Point3::from(point.each_ref().map(|n| n.eval(&params).unwrap()));
    let mut model = inputs.model;
    let (body, _) = transform(
        &mut model,
        inputs.bodies["part"],
        &draw_pose(),
        &Control::NONE,
    )
    .unwrap();
    let report = check(&model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let edge = edge_at(&model, body, point);
    let incident: Vec<_> = model
        .edge_uses(edge.id)
        .unwrap()
        .iter()
        .map(|use_| use_.face)
        .collect();
    let faces: [_; 2] = incident.try_into().expect("two faces at the junction");
    let twin = nurbs_twin_faces(&mut model, body, &faces).unwrap();
    let report = check(&model, twin, Level::Fast);
    assert!(report.is_ok(), "{report}");
    let selected = edge_at(&model, twin, point);
    let radius = radius.eval(&params).unwrap();
    let run = |m: &mut Model, control: &Control<'_>| fillet(m, twin, &[selected], radius, control);
    let mut replay = model.clone();
    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (result, record) = run(&mut model, &Control::poll(&count))
        .expect("the closed cone–cylinder fillet should build on its NURBS twins");
    assert_eq!(model.body(result.id).unwrap().kind(), BodyKind::Solid);
    check_ring(&model, selected, &record);

    let output = fixture.recipe.result.clone();
    let bytes = body_bytes::write(&model, result, &record).unwrap();
    let dump = dump_text(&model, result).unwrap();
    let chain = corpus::Chain {
        model,
        steps: [(
            output.clone(),
            corpus::Made {
                body: result,
                provenance: record.clone(),
                inputs: vec![twin],
                outputs: vec![result],
            },
        )]
        .into(),
        profiles: inputs.profiles,
        result: output,
        params,
        variant: "default".into(),
    };
    let (_, report) = corpus::check_stage(&fixture, &chain).unwrap();
    eprintln!("{report}");
    let pairs = [[20, 21], [20, 22], [21, 22]];
    let undecided = |shell, [face_a, face_b]: [FaceId; 2]| Unchecked::FacePair {
        shell,
        face_a,
        face_b,
        kinds: (SurfaceKind::Nurbs, SurfaceKind::Nurbs),
    };
    let shell = ShellId::new(4, 0);
    let pairs = pairs.map(|pair| pair.map(|id| FaceId::new(id, 0)));
    assert_eq!(report.unchecked(), pairs.map(|pair| undecided(shell, pair)));
    assert_eq!(report.euler(), analytic_report.euler());
    corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
    corpus::measure_stage(&fixture, &chain, expected).unwrap();
    corpus::probe_stage(&fixture, &chain, expected).unwrap();
    corpus::provenance_stage(&fixture, &chain).unwrap();
    let mass = mass_properties(&chain.model, result, &Control::NONE).unwrap();
    eprintln!(
        "Analytic volume {:.16}, area {:.16}, centroid {}\nTwin volume {:.16}, area {:.16}, centroid {}",
        analytic_mass.volume,
        analytic_mass.area,
        analytic_mass.centroid,
        mass.volume,
        mass.area,
        mass.centroid
    );
    let rel = fitted_rel(&chain.model, &analytic_mass);
    assert!(close_to(
        mass.volume,
        analytic_mass.volume,
        analytic_mass.volume,
        rel
    ));
    assert!(close_to(
        mass.area,
        analytic_mass.area,
        analytic_mass.area,
        rel
    ));

    let mut read = Model::new(chain.model.precision()).unwrap();
    let back = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
    assert_eq!(back.provenance, record);
    let read_report = check(&read, back.body, Level::Full);
    eprintln!("{read_report}");
    assert!(read_report.is_ok(), "{read_report}");
    assert_eq!(read_report.euler(), report.euler());
    let mut mapped_rows = pairs.map(|pair| {
        let mut pair = pair.map(|id| back.map.faces[&id]);
        pair.sort();
        undecided(back.map.shells[&shell], pair)
    });
    mapped_rows.sort();
    assert_eq!(read_report.unchecked(), mapped_rows);

    // Let each kind of interruption reach the last tick of this fillet.
    let before = native::to_bytes(&replay).unwrap();
    let late = ticks.load(Ordering::Relaxed).checked_sub(1).unwrap();
    assert!(late > 0);
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= late;
    for (control, reason) in [
        (Control::budget(late), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let Err(OpError::Interrupted(stop)) = run(&mut replay, &control) else {
            panic!("expected {reason:?} interruption at {late}");
        };
        assert_eq!((stop.by, stop.steps), (reason, late));
        assert_eq!(native::to_bytes(&replay).unwrap(), before);
    }
    let repeated = run(&mut replay, &Control::NONE).unwrap();
    assert_eq!(repeated, (result, record));
    assert_eq!(dump_text(&replay, repeated.0).unwrap(), dump);
    assert_eq!(
        native::to_bytes(&replay).unwrap(),
        native::to_bytes(&chain.model).unwrap()
    );

    let path = corpus::dump_path(&dir, "default");
    if corpus::blessing() {
        std::fs::write(path, &dump).unwrap();
    } else {
        assert_eq!(std::fs::read_to_string(path).unwrap(), dump);
    }
}

/// The ring's two contacts fill the fitted interval. Its own pcurves
/// follow the surface's isocurves, and the other uses evaluate at the
/// same edge parameter on the two twinned supports.
fn check_ring(model: &Model, selected: Edge, record: &Provenance) {
    let generated = record.generated_from(Edge::forward(selected.id).shape());
    let [stripe] = generated
        .iter()
        .filter_map(|&shape| Face::try_from(shape).ok())
        .collect::<Vec<_>>()
        .try_into()
        .expect("one generated stripe");
    let face = model.face(stripe.id).unwrap();
    let Surface::Nurbs(surface) = model.surface(face.surface()).unwrap() else {
        panic!("expected a NURBS stripe");
    };
    let [across, along] = surface.domain();
    let [loop_] = face.loops() else {
        panic!("expected one stripe loop");
    };
    let [near, upper, far, lower] = loop_.coedges() else {
        panic!("expected two contacts and two seam uses");
    };
    assert_eq!(near.edge_use(), far.edge_use().reversed());
    let seam = model.edge(near.edge()).unwrap();
    let (curve, range) = seam.curve().unwrap();
    let Curve::Nurbs(arc) = model.curve(curve).unwrap() else {
        panic!("expected a NURBS seam");
    };
    assert_eq!(range, arc.domain());
    assert_eq!(range, across);
    for (coedge, v) in [(near, along.lo()), (far, along.hi())] {
        let pcurve = model.curve2(coedge.pcurve()).unwrap();
        for u in range.samples(3) {
            assert_eq!(pcurve.point(u), Point2::new(u, v));
        }
    }
    for (coedge, u, vertex) in [
        (lower, across.lo(), seam.start()),
        (upper, across.hi(), seam.end()),
    ] {
        let id = coedge.edge();
        let contact = model.edge(id).unwrap();
        let (curve, range) = contact.curve().unwrap();
        let Curve::Nurbs(curve) = model.curve(curve).unwrap() else {
            panic!("expected a fitted NURBS contact");
        };
        assert_eq!(range, along);
        assert_eq!(range, curve.domain());
        assert_eq!((contact.start(), contact.end()), (vertex, vertex));
        let on_stripe = model.curve2(coedge.pcurve()).unwrap();
        let uses = model.edge_uses(id).unwrap();
        assert_eq!(uses.len(), 2);
        let support = uses.iter().find(|use_| use_.face != stripe.id).unwrap();
        let support_face = model.face(support.face).unwrap();
        let surface = model.surface(support_face.surface()).unwrap();
        let use_ = &support_face.loops()[support.loop_index].coedges()[support.coedge_index];
        let pcurve = model.curve2(use_.pcurve()).unwrap();
        if let Curve2::Nurbs(pcurve) = pcurve {
            assert_eq!(pcurve.domain(), range);
        }
        for v in range.samples(3) {
            assert_eq!(on_stripe.point(v), Point2::new(u, v));
            let uv = pcurve.point(v);
            assert!(
                (surface.point(uv.x, uv.y) - curve.eval(v).point).norm() <= contact.tolerance()
            );
        }
    }
    for id in [near.edge(), lower.edge(), upper.edge()] {
        assert!(generated.contains(&Edge::forward(id).into()));
    }
}

/// The property printed a unit quaternion. Preserve its bits for the
/// twin: the recipe's axis–angle conversion rounds the lower endpoint
/// of the mirrored contact trim in the other direction.
fn draw_pose() -> Isometry {
    Isometry::new(
        UnitQuaternion::new_unchecked(Quaternion::new(
            -0.8376785548808714,
            0.3954429922613625,
            -0.36155115893635337,
            0.10583117705031428,
        )),
        Vec3::new(34.987307035295345, 3.656213938068909, 23.131308027878603),
    )
}

fn edge_at(model: &Model, body: Body, point: Point3) -> Edge {
    let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
        panic!("expected the fillet junction at {point}");
    };
    Edge::try_from(shape).expect("the fillet junction is an edge")
}
