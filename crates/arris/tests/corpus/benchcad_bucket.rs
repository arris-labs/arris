use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Level, check, lumps};
use arris::io::{body as body_bytes, native};
use arris::ops::{Control, OpError, Stop, boolean::interferences, fuse};
use arris::topo::{Model, Shape};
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
