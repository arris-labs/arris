use std::sync::atomic::{AtomicU64, Ordering};

use arris_debug::{corpus, fixtures};
use arris_geom::Surface;
use arris_io::native;
use arris_math::Frame;
use arris_ops::{Control, OpError, Stop, cut};
use arris_topo::{
    Body, Face, Model,
    provenance::{Origin, Relation, audit},
};

/// Retain the tangent wall's origin through a cut that can be interrupted
/// at its last controlled step and retried on the same model.
#[test]
fn boolean_benchcad_bore_wall_keyway_late_interruption() {
    let dir = fixtures::corpus_root().join("boolean/benchcad-bore-wall-keyway");
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let before = native::to_bytes(&inputs.model).unwrap();
    let mut baseline = native::from_bytes(&before).unwrap();

    let count = AtomicU64::new(0);
    let count_poll = || {
        count.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (result, history) = cut(&mut baseline, stock, tool, &Control::poll(&count_poll)).unwrap();
    audit(&baseline, &[stock, tool], result, &history).unwrap();

    let far = plane_face(&baseline, tool, |frame| {
        frame.origin().y == 2.0 && frame.z().y > 0.0
    });
    let side = plane_face(&baseline, stock, |frame| {
        frame.origin().x == -10.0 && frame.z().x < 0.0
    });
    let wall = plane_face(&baseline, result, |frame| {
        frame.origin().y == 2.0 && frame.z().y > 0.0
    });
    assert_eq!(
        history.origins(Face::forward(wall.id)),
        [(Relation::Generated, Origin::Entity(far.into()))]
    );
    assert!(history.is_kept(side, &baseline, result));

    let completed = count.load(Ordering::Relaxed);
    let late = completed.checked_sub(1).unwrap();
    assert!(late > 0);
    let polls = AtomicU64::new(0);
    let stop = || polls.fetch_add(1, Ordering::Relaxed) >= late;
    for (control, cause) in [
        (Control::budget(late), Stop::Budget),
        (Control::poll(&stop), Stop::Poll),
    ] {
        let Err(OpError::Interrupted(stop)) = cut(&mut inputs.model, stock, tool, &control) else {
            panic!("expected {cause:?} interruption at {late}");
        };
        assert_eq!((stop.by, stop.steps), (cause, late));
        assert_eq!(native::to_bytes(&inputs.model).unwrap(), before);
    }
    assert_eq!(polls.load(Ordering::Relaxed), completed);
    assert_eq!(
        cut(&mut inputs.model, stock, tool, &Control::NONE).unwrap(),
        (result, history)
    );
    assert_eq!(
        native::to_bytes(&inputs.model).unwrap(),
        native::to_bytes(&baseline).unwrap()
    );
    eprintln!(
        "{completed} successful polls, interrupted at {late}; far wall {far:?} → {wall:?}, side {side:?} retained"
    );
}

fn plane_face(model: &Model, body: Body, test: impl Fn(&Frame) -> bool) -> Face {
    model
        .faces(body)
        .unwrap()
        .into_iter()
        .find(|f| {
            let face = model.face(f.id).unwrap();
            matches!(model.surface(face.surface()).unwrap(), Surface::Plane { frame } if test(frame))
        })
        .expect("fixture face on the specified plane")
}
