use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::testing::{REL, close_to};
use arris_debug::{corpus, fixtures};
use arris_io::native;
use arris_math::{Isometry, Point3, Vec3, nalgebra::UnitQuaternion};
use arris_ops::{Control, OpError, Stop, boolean::interferences, cut, measure::mass_properties};
use arris_topo::{Body, Edge, Model, euler::EulerLine, provenance::audit};

pub(super) fn fixture(name: &str, aligned: bool) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (bored, column) = inputs.operands().unwrap();
    let local = checked_cut(&mut inputs.model, bored, column, aligned);

    let pose = Isometry::new(
        UnitQuaternion::from_euler_angles(0.31, -0.62, 0.18),
        Vec3::new(12.5, -8.0, 3.25),
    );
    let moved_bored = arris_ops::transform(&mut inputs.model, bored, &pose, &Control::NONE)
        .unwrap()
        .0;
    let moved_column = arris_ops::transform(&mut inputs.model, column, &pose, &Control::NONE)
        .unwrap()
        .0;
    let posed = checked_cut(&mut inputs.model, moved_bored, moved_column, aligned);

    for (body, centre) in [
        (local, Point3::origin()),
        (posed, pose.apply(Point3::origin())),
    ] {
        let measured = mass_properties(&inputs.model, body, &Control::NONE).unwrap();
        let linear = inputs.model.precision().default_tolerance;
        assert!(
            close_to(measured.volume, expected.volume.unwrap(), linear, REL),
            "{measured:?}"
        );
        assert!(
            close_to(measured.area, expected.area.unwrap(), linear, REL),
            "{measured:?}"
        );
        assert!(
            (measured.centroid - centre).norm() <= linear,
            "{measured:?}"
        );
    }
}

fn checked_cut(model: &mut Model, bored: Body, column: Body, aligned: bool) -> Body {
    let seam = model
        .edges(bored)
        .unwrap()
        .into_iter()
        .find(|edge| matches!(model.edge_uses(edge.id).unwrap(), [a, b] if a.face == b.face))
        .expect("the bore has a two-use seam");
    let paves = interferences(model, bored, column, &Control::NONE).unwrap();
    assert_eq!(
        paves.coincident.iter().any(|&(edge, _)| edge == seam.id),
        aligned,
        "only the aligned bore seam lies in the column wall"
    );
    assert!(!paves.images.iter().any(|image| image.edge == seam.id));

    let before = native::to_bytes(model).unwrap();
    let polls = AtomicU64::new(0);
    let count = || {
        polls.fetch_add(1, Ordering::Relaxed);
        false
    };
    let (result, history) = cut(model, bored, column, &Control::poll(&count)).unwrap();
    audit(model, &[bored, column], result, &history).unwrap();
    assert!(history.is_deleted(Edge::forward(seam.id)));

    let mut replay = native::from_bytes(&before).unwrap();
    let budget = polls.load(Ordering::Relaxed) - 1;
    let error = cut(&mut replay, bored, column, &Control::budget(budget)).unwrap_err();
    let OpError::Interrupted(stop) = error else {
        panic!("expected interruption, got {error}");
    };
    assert_eq!((stop.by, stop.steps), (Stop::Budget, budget));
    assert_eq!(native::to_bytes(&replay).unwrap(), before);
    assert_eq!(
        cut(&mut replay, bored, column, &Control::NONE).unwrap(),
        (result, history)
    );
    let after = native::to_bytes(model).unwrap();
    assert_eq!(native::to_bytes(&replay).unwrap(), after);

    let read = native::from_bytes(&after).unwrap();
    let report = check(&read, result, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(report.euler(), Some(EulerLine::new(24, 32, 10, 12, 1)));
    result
}
