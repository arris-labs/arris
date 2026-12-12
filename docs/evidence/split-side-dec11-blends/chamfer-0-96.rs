// Append to split_prop.rs in the historical checkout after capturing 0/96.
#[test]
fn dec11_inspect_chamfer_0_96() {
    use arris_check::domain::FaceDomain;
    use arris_geom::region2::Side;
    use arris_geom::{Curve, CurveSurfaceIntersection, intersect_curve_surface};
    use arris_math::{Meter, Point2, Tolerance};
    use arris_topo::EdgeId;
    use std::{env, fs, path::PathBuf};

    let capture = PathBuf::from(env::var_os("ARRIS_SPLIT_DEC11_CAPTURE").unwrap());
    let bytes = fs::read(capture.join("historical/0-96/model.arris")).unwrap();
    let model = arris_io::native::from_bytes(&bytes).unwrap();
    let face = |id| model.face(FaceId::new(id, 0)).unwrap();
    let surface = |id| model.surface(face(id).surface()).unwrap();
    let domain = |id| FaceDomain::of(&model, FaceId::new(id, 0), face(id).tolerance()).unwrap();
    let edge = |id| {
        let edge = model.edge(EdgeId::new(id, 0)).unwrap();
        let (curve, range) = edge.curve().unwrap();
        (edge, model.curve(curve).unwrap(), range)
    };
    let (contact, wall_curve, kept) = edge(114);
    let (_, rim_curve, _) = edge(47);
    let Curve::Ellipse { frame: rim, .. } = rim_curve else {
        panic!("expected the elliptical rim")
    };
    let bore = surface(68);
    let Surface::Cylinder {
        frame: axis,
        radius,
    } = bore
    else {
        panic!("expected the bore cylinder")
    };
    let meridian = Surface::Plane {
        frame: Frame::from_z(rim.origin(), rim.y().into_inner()).unwrap(),
    };
    let tol = Tolerance::new(contact.tolerance(), model.precision().angular_tolerance);
    let section_tol = Tolerance::new(arris_geom::SECTION_FIT_FRACTION * tol.linear, tol.angular);
    let CurveSurfaceIntersection::Points(hits) =
        intersect_curve_surface(wall_curve, &meridian, section_tol, &mut Meter::default()).unwrap()
    else {
        panic!("expected discrete meridian hits")
    };
    let kept_hits = hits
        .iter()
        .filter(|hit| kept.lo() < hit.t && hit.t < kept.hi())
        .collect::<Vec<_>>();
    assert_eq!(kept_hits.len(), 3);
    let (a, b) = (kept_hits[0], kept_hits[2]);
    let gap = (a.point - b.point).norm();
    let between = wall_curve.point(a.t.midpoint(b.t));
    let excursion = (between - a.point).norm().min((between - b.point).norm());
    assert!(!a.tangent && !b.tangent && gap < tol.linear && excursion > tol.linear);
    for hit in &kept_hits {
        let point = rim_curve.eval(hit.t);
        let chord = hit.point - point.point;
        assert!((chord.norm() - 0.05).abs() < tol.linear);
        assert!(chord.dot(&point.d1.normalize()).abs() < tol.linear);
    }
    let theta = std::f64::consts::TAU;
    let limit = radius * rim.z().dot(&axis.z()).abs() / rim.z().cross(&axis.z()).norm();
    let delta = 2.0 * ((0.05_f64.powi(2) - limit * limit).sqrt() / (2.0 * radius)).asin();
    assert!((a.t - (theta - delta)).abs() < tol.linear);
    assert!((b.t - (theta + delta)).abs() < tol.linear);
    println!(
        "meridian: limit {limit:.14}, analytic t {:.12} {:.12}, fitted t {:.12} {:.12} {:.12}, gap {gap:.6e}, excursion {excursion:.6e}",
        theta - delta,
        theta + delta,
        a.t,
        kept_hits[1].t,
        b.t
    );
    let above_limit = 0.0231;
    let near_excursion = (above_limit - limit).powi(2) / (2.0 * limit);
    assert!(0.0228 < limit && near_excursion > tol.linear);
    println!("near-limit excursion at {above_limit}: {near_excursion:.6e}");

    let coedge = face(68).loops()[0]
        .coedges()
        .iter()
        .find(|c| c.edge() == EdgeId::new(114, 0))
        .unwrap();
    let pcurve = model.curve2(coedge.pcurve()).unwrap();
    let (mut t, mut q) = (6.216049984987714, 6.350320593193365);
    for _ in 0..8 {
        let a = pcurve.eval(t);
        let b = pcurve.eval(q);
        let difference = b.point - a.point;
        let determinant = a.d1.perp(&b.d1);
        t += difference.perp(&b.d1) / determinant;
        q += difference.perp(&a.d1) / determinant;
    }
    let a = pcurve.eval(t);
    let b = pcurve.eval(q);
    let p = bore.point(a.point.x, a.point.y);
    let loop_gap = (a.point - b.point).norm();
    let space_gap = (wall_curve.point(t) - wall_curve.point(q)).norm();
    let crossing_sine = a.d1.normalize().perp(&b.d1.normalize());
    let vertex_gap = [contact.start(), contact.end()]
        .into_iter()
        .map(|id| {
            let vertex = model.vertex(id).unwrap();
            let gap = (p - vertex.point()).norm();
            assert!(gap > vertex.tolerance());
            gap
        })
        .fold(f64::INFINITY, f64::min);
    assert!(kept.lo() < t && t < q && q < kept.hi());
    assert!(loop_gap < model.precision().parametric_tolerance && space_gap < tol.linear);
    assert!(crossing_sine.abs() > 0.01);
    println!(
        "f68 L5: pcurve t {t:.12} {q:.12}, UV [{:.9}, {:.9}], UV gap {loop_gap:.6e}, 3D gap {space_gap:.6e}, nearest vertex {vertex_gap:.6e}, crossing sine {crossing_sine:.6e}",
        a.point.x, a.point.y
    );

    let (wall_domain, stripe_domain) = (domain(68), domain(70));
    let shared = wall_domain
        .edges()
        .iter()
        .filter(|e| stripe_domain.edges().contains(e))
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(shared, [EdgeId::new(114, 0)]);
    let Surface::Nurbs(stripe) = surface(70) else {
        panic!("expected the ruled stripe")
    };
    let v = 6.226361431380;
    let at_stripe = |u| stripe.eval(u, v).point;
    let clearance = |u| {
        let xyz = axis.to_local(at_stripe(u));
        xyz.x.hypot(xyz.y) - radius
    };
    // Bracket the interior root directly on the fitted rational surface.
    let (mut lo, mut hi) = (0.13_f64, 0.16_f64);
    let left = clearance(lo);
    let right = clearance(hi);
    assert!(left < -tol.linear && right > tol.linear);
    for _ in 0..50 {
        let u = lo.midpoint(hi);
        if clearance(u) < 0.0 {
            lo = u;
        } else {
            hi = u;
        }
    }
    let u = lo.midpoint(hi);
    let error = clearance(u);
    assert!(error.abs() < tol.linear);
    let p = at_stripe(u);
    let projected = bore.project(p).unwrap();
    let normal = bore.normal(projected.uv.x, projected.uv.y).unwrap();
    assert!(normal.dot(&stripe.eval(u, v).du) > 0.0);
    assert!(wall_domain.boundary_entity(&model, p).unwrap().is_none());
    assert!(stripe_domain.boundary_entity(&model, p).unwrap().is_none());
    let trim_gap = |domain: &FaceDomain<'_>, uv: Point2| {
        let (side, shift) = domain.side(uv);
        let uv = uv + shift;
        assert_eq!(side, Side::Inside);
        let gap = domain
            .polygons()
            .iter()
            .flat_map(|polygon| {
                polygon.segments().map(move |(a, b)| {
                    let line = b - a;
                    let t = if line.norm_squared() == 0.0 {
                        0.0
                    } else {
                        ((uv - a).dot(&line) / line.norm_squared()).clamp(0.0, 1.0)
                    };
                    (uv - (a + t * line)).norm() - polygon.chord_deviation()
                })
            })
            .fold(f64::INFINITY, f64::min);
        assert!(gap > model.precision().parametric_tolerance);
        gap
    };
    let wall_gap = trim_gap(&wall_domain, projected.uv);
    let stripe_gap = trim_gap(&stripe_domain, Point2::new(u, v));
    println!(
        "f68/f70 S5: wall UV [{:.9}, {:.9}], stripe UV [{u:.9}, {v:.12}], point [{:.9}, {:.9}, {:.9}], radial residual {error:.6e}, transverse signs {left:.6e} {right:.6e}, trim gaps {wall_gap:.6e} {stripe_gap:.6e}",
        projected.uv.x, projected.uv.y, p.x, p.y, p.z
    );
}
