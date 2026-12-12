// Append to the historical split_prop.rs after capturing both revisions.
#[test]
fn dec11_inspect_witnesses() {
    use arris_check::Violation;
    use arris_geom::trace_section;
    use arris_math::{Aabb, Meter};
    use arris_topo::{BodyId, EdgeId};
    use std::{env, fs, path::PathBuf};

    let capture = PathBuf::from(env::var_os("ARRIS_SPLIT_DEC11_CAPTURE").unwrap());
    let old_model = |root: &str, chunk: &str| {
        let bytes = fs::read(capture.join(root).join(chunk).join("model.arris")).unwrap();
        arris_io::native::from_bytes(&bytes).unwrap()
    };
    let m = old_model("historical", "0-96");
    let e = m.edge(EdgeId::new(114, 0)).unwrap();
    let (curve, range) = e.curve().unwrap();
    let c = m.curve(curve).unwrap();
    let report = check(&m, Body::forward(BodyId::new(14, 0)), Level::Full);
    println!("e114 range {range:?}, tolerance {:?}", e.tolerance());
    for v in report.violations() {
        let Violation::EdgeSelfIntersects { t0, t1, .. } = *v else {
            continue;
        };
        let (p0, p1, between) = (c.point(t0), c.point(t1), c.point(t0.midpoint(t1)));
        println!(
            "{t0:.15} {t1:.15} gap {:.12e} excursion {:.12e}",
            (p0 - p1).norm(),
            (between - p0).norm().min((between - p1).norm())
        );
    }
    let m = old_model("historical", "2-12");
    let a = m.face(FaceId::new(66, 0)).unwrap();
    let b = m.face(FaceId::new(67, 0)).unwrap();
    let tol = m.precision().tolerance();
    let within = Aabb {
        min: [-100.; 3],
        max: [100.; 3],
    };
    let trace = trace_section(
        m.surface(a.surface()).unwrap(),
        m.surface(b.surface()).unwrap(),
        &within,
        tol,
        &mut Meter::default(),
    );
    println!(
        "trace {:?}",
        trace.map(|t| (t.branches().len(), t.circles().len(), t.points().len()))
    );
}
