// Append to split_prop.rs in the historical checkout after capturing 3/72.
#[test]
fn dec11_inspect_fillet_3_72() {
    use arris_check::domain::FaceDomain;
    use arris_geom::region2::Side;
    use arris_math::{Interval, Point2};
    use arris_topo::EdgeId;
    use std::{env, fs, path::PathBuf};

    let capture = PathBuf::from(env::var_os("ARRIS_SPLIT_DEC11_CAPTURE").unwrap());
    let bytes = fs::read(capture.join("historical/3-72/model.arris")).unwrap();
    let model = arris_io::native::from_bytes(&bytes).unwrap();
    let face = |id| model.face(FaceId::new(id, 0)).unwrap();
    let surface = |id| model.surface(face(id).surface()).unwrap();
    let domain = |id| FaceDomain::of(&model, FaceId::new(id, 0), face(id).tolerance()).unwrap();
    let bore = surface(29);
    let Surface::Cylinder { frame, radius } = bore else {
        panic!("f29 must be the first bore wall")
    };
    let clearance = |point: Point3| {
        let local = frame.to_local(point);
        local.x.hypot(local.y) - radius
    };

    // Isolate candidate parameters from the independent bore equation.
    // Test the witnesses on the original stored pcurves after isolation.
    fn roots(range: Interval, value: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut found = Vec::new();
        const PANELS: usize = 1024;
        for i in 0..PANELS {
            let mut a = range.lerp(i as f64 / PANELS as f64);
            let mut b = range.lerp((i + 1) as f64 / PANELS as f64);
            let sign = value(a).is_sign_positive();
            if value(b).is_sign_positive() == sign {
                continue;
            }
            for _ in 0..50 {
                let t = a.midpoint(b);
                if value(t).is_sign_positive() == sign {
                    a = t;
                } else {
                    b = t;
                }
            }
            found.push(a.midpoint(b));
        }
        found
    }

    let pcurve = |face_id, edge_id| {
        let edge_id = EdgeId::new(edge_id, 0);
        let edge = model.edge(edge_id).unwrap();
        let (curve, range) = edge.curve().unwrap();
        let coedge = face(face_id).loops()[0]
            .coedges()
            .iter()
            .find(|c| c.edge() == edge_id)
            .unwrap();
        (
            model.curve2(coedge.pcurve()).unwrap(),
            model.curve(curve).unwrap(),
            range,
            edge,
        )
    };

    for (historical, support, contact, bore_edge) in [(73, 27, 143, 20), (76, 32, 144, 48)] {
        let (c, c3, rc, ec) = pcurve(historical, contact);
        let (b, b3, rb, eb) = pcurve(historical, bore_edge);
        let support_domain = domain(support);
        let hits = roots(rc, |v| clearance(c3.point(v)));
        assert_eq!(hits.len(), 2);
        let mut crossings = Vec::new();
        for mut t in hits {
            let mut q = (0..=1024)
                .map(|i| rb.lerp(i as f64 / 1024.0))
                .min_by(|&a, &b| {
                    (b3.point(a) - c3.point(t))
                        .norm_squared()
                        .total_cmp(&(b3.point(b) - c3.point(t)).norm_squared())
                })
                .unwrap();
            for _ in 0..8 {
                let pc = c.eval(t);
                let pb = b.eval(q);
                let difference = pb.point - pc.point;
                let determinant = pc.d1.perp(&pb.d1);
                t += difference.perp(&pb.d1) / determinant;
                q += difference.perp(&pc.d1) / determinant;
            }
            assert!(rc.lo() < t && t < rc.hi() && rb.lo() < q && q < rb.hi());
            let uv_gap = (c.point(t) - b.point(q)).norm();
            let point = c3.point(t);
            let space_gap = (point - b3.point(q)).norm();
            assert!(uv_gap < model.precision().parametric_tolerance);
            assert!(space_gap < ec.tolerance().max(eb.tolerance()));
            assert!(face(historical).loops()[0].coedges().iter().all(|coedge| {
                let edge = model.edge(coedge.edge()).unwrap();
                [edge.start(), edge.end()].into_iter().all(|id| {
                    let vertex = model.vertex(id).unwrap();
                    (point - vertex.point()).norm() > vertex.tolerance()
                })
            }));
            let sine = c.eval(t).d1.normalize().perp(&b.eval(q).d1.normalize());
            assert!(sine.abs() > 0.01);
            println!(
                "f{historical}: e{contact}({t:.12}) e{bore_edge}({q:.12}) at [{:.9}, {:.9}, {:.9}], UV gap {uv_gap:.3e}, spatial gap {space_gap:.3e}, crossing sine {sine:.6}",
                point.x, point.y, point.z
            );
            crossings.push(t);
        }
        let midpoint = crossings[0].midpoint(crossings[1]);
        let uv = c.point(midpoint);
        let point = surface(support).point(uv.x, uv.y);
        assert_eq!(support_domain.side(uv).0, Side::Outside);
        assert!(clearance(point) < -1000.0 * support_domain.tolerance());
        println!(
            "f{support}: retained at {midpoint:.12}, UV [{:.9}, {:.9}], Outside, bore clearance {:.9}",
            uv.x,
            uv.y,
            clearance(point)
        );
    }

    let bore_domain = domain(29);
    let stripe_domain = domain(78);
    assert!(
        bore_domain
            .edges()
            .iter()
            .all(|edge| !stripe_domain.edges().contains(edge))
    );
    assert!(bore_domain.edges().iter().all(|id| {
        let edge = model.edge(*id).unwrap();
        stripe_domain.edges().iter().all(|id| {
            let stripe = model.edge(*id).unwrap();
            [edge.start(), edge.end()]
                .into_iter()
                .all(|vertex| vertex != stripe.start() && vertex != stripe.end())
        })
    }));
    // A transverse section through the interior of the fitted stripe.
    let u = 0.9;
    let [_, v] = stripe_domain.uv_box().unwrap();
    let section = |v| surface(78).point(u, v);
    let hits = roots(v, |v| clearance(section(v)));
    assert_eq!(hits.len(), 2);
    for v in hits {
        let p = section(v);
        let bore_uv = bore.project(p).unwrap();
        let stripe_uv = Point2::new(u, v);
        let before = clearance(section(v - 0.00001));
        let after = clearance(section(v + 0.00001));
        assert!(before * after < 0.0);
        assert!(bore_uv.distance < bore_domain.tolerance());
        let trim_clearance = |domain: &FaceDomain<'_>, uv: Point2| {
            assert_eq!(domain.side(uv).0, Side::Inside);
            assert!(domain.boundary_entity(&model, p).unwrap().is_none());
            let gap = domain
                .polygons()
                .iter()
                .flat_map(|polygon| {
                    polygon.segments().map(move |(a, b)| {
                        let segment = b - a;
                        let t = if segment.norm_squared() == 0.0 {
                            0.0
                        } else {
                            ((uv - a).dot(&segment) / segment.norm_squared()).clamp(0.0, 1.0)
                        };
                        (uv - (a + t * segment)).norm() - polygon.chord_deviation()
                    })
                })
                .fold(f64::INFINITY, f64::min);
            assert!(gap > model.precision().parametric_tolerance);
            gap
        };
        let bore_trim = trim_clearance(&bore_domain, bore_uv.uv);
        let stripe_trim = trim_clearance(&stripe_domain, stripe_uv);
        println!(
            "f29/f78: bore UV [{:.9}, {:.9}], stripe UV [{u:.9}, {v:.12}], point [{:.9}, {:.9}, {:.9}], gap {:.3e}, transverse signs {before:.3e} {after:.3e}, trim gaps {bore_trim:.6} {stripe_trim:.6}",
            bore_uv.uv.x, bore_uv.uv.y, p.x, p.y, p.z, bore_uv.distance
        );
    }
}
