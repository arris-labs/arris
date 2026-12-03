use std::f64::consts::PI;

use arris_check::{Classification, Classifier, Level, check};
use arris_debug::{corpus, fixtures, sample};
use arris_geom::{Curve, CurveKind, GeomKind, Surface, SurfaceKind};
use arris_io::native;
use arris_math::{Frame, Isometry, Point3, Vec3, nalgebra::UnitQuaternion, real};
use arris_ops::{
    Control, OpError, boolean::interferences, fuse, measure::mass_properties, query::tight_bounds,
};
use arris_topo::{Body, EntityId, FaceId, Model};

use super::tangent_boss_corner::checked_fuse;

pub(super) fn fixture(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (upright, crossbar) = inputs.operands().unwrap();
    let cap = inputs
        .model
        .faces(crossbar)
        .unwrap()
        .into_iter()
        .find(|f| f.orientation.is_reversed())
        .expect("the near cap");
    let cap_surface = inputs.model.face(cap.id).unwrap().surface();
    let [rim] = inputs.model.face(cap.id).unwrap().loops()[0].coedges() else {
        panic!("one input rim edge");
    };
    let rim_curve = inputs.model.edge(rim.edge()).unwrap().curve().unwrap().0;
    let (body, read) = checked_fuse(&mut inputs.model, upright, crossbar);
    check_reference(&read, body, &Isometry::identity(), -1.0);

    let bounds = tight_bounds(&read, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let tol = read.precision().default_tolerance;
    assert!((Point3::from(bounds.min) - Point3::new(-1.0, -1.0, -3.0)).amax() <= tol);
    assert!((Point3::from(bounds.max) - Point3::new(3.0, 1.0, 1.0)).amax() <= tol);

    let faces = read.faces(body).unwrap();
    let cap = faces
        .iter()
        .find(|f| read.face(f.id).unwrap().surface() == cap_surface)
        .expect("the whole near cap survives");
    let cap_loops = read.face(cap.id).unwrap().loops();
    let [cap_loop] = cap_loops else {
        panic!("the cap has a single rim");
    };
    let [first, second] = cap_loop.coedges() else {
        panic!("the rim is paved once at the lower end");
    };
    for coedge in [first, second] {
        assert_eq!(
            read.edge(coedge.edge()).unwrap().curve().unwrap().0,
            rim_curve
        );
    }

    let wall = faces
        .iter()
        .copied()
        .find(|f| {
            read.edge_uses(first.edge())
                .unwrap()
                .iter()
                .any(|u| u.face == f.id && u.face != cap.id)
        })
        .expect("the crossbar wall uses the near rim");
    let [wall_loop] = read.face(wall.id).unwrap().loops() else {
        panic!("the wall uses one loop through the lower contact twice");
    };
    let lower_end: Vec<_> = read
        .vertices(body)
        .unwrap()
        .into_iter()
        .filter(|v| {
            (read.vertex(v.id).unwrap().point() - Point3::new(-1.0, 0.0, -1.0)).norm() <= tol
        })
        .collect();
    let [lower_end] = lower_end.as_slice() else {
        panic!("one vertex at the lower end of the contact");
    };
    let at_lower_end: Vec<_> = wall_loop
        .coedges()
        .iter()
        .filter_map(|u| {
            let edge = read.edge(u.edge()).unwrap();
            [edge.start(), edge.end()]
                .contains(&lower_end.id)
                .then(|| edge.curve().unwrap().0)
        })
        .collect();
    assert_eq!(at_lower_end.iter().filter(|&&c| c == rim_curve).count(), 2);
    assert_eq!(
        at_lower_end
            .iter()
            .filter(|&&c| matches!(read.curve(c).unwrap(), Curve::Ellipse { .. }))
            .count(),
        2
    );
    assert_eq!(
        at_lower_end.len(),
        4,
        "only the rim and crossing coedges meet at its lower end"
    );
}

pub(super) fn offsets(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let recipe = fixtures::load(&dir).unwrap().recipe;
    for variant in recipe.variant_names() {
        let near = recipe.params_of(&variant).unwrap()["near"];
        let mut inputs = corpus::inputs(&dir, &variant).unwrap();
        let (upright, crossbar) = inputs.operands().unwrap();
        let (body, read) = checked_fuse(&mut inputs.model, upright, crossbar);
        check_reference(&read, body, &Isometry::identity(), near);
    }
}

/// The ruling ends at the ordinary rim or at its written seam vertex.
/// A common rigid pose and reversing the operands preserve the result.
#[test]
fn boolean_fuse_pull_handle_cylinder_tangency_charts() {
    let pose = Isometry::new(
        UnitQuaternion::from_euler_angles(0.31, -0.62, 0.18),
        Vec3::new(12.5, -8.0, 3.25),
    );
    for upright_seam in [Vec3::x(), -Vec3::x()] {
        for pose in [Isometry::identity(), pose] {
            for reverse in [false, true] {
                let (mut model, upright, crossbar) =
                    cylinders(-1.0, upright_seam, -Vec3::z(), &pose);
                let paves = interferences(&model, upright, crossbar, &Control::NONE).unwrap();
                let [contact] = paves.contacts.as_slice() else {
                    panic!("one bounded tangent ruling");
                };
                assert!(
                    (contact.range.length() - 1.0).abs() <= model.precision().default_tolerance
                );
                let seam = model
                    .edges(upright)
                    .unwrap()
                    .into_iter()
                    .find(|e| matches!(model.edge_uses(e.id).unwrap(), [a, b] if a.face == b.face))
                    .unwrap();
                assert_eq!(
                    paves.coincident.iter().any(|&(edge, _)| edge == seam.id),
                    upright_seam == -Vec3::x(),
                );
                let (a, b) = if reverse {
                    (crossbar, upright)
                } else {
                    (upright, crossbar)
                };
                let (body, read) = checked_fuse(&mut model, a, b);
                check_reference(&read, body, &pose, -1.0);
            }
        }
    }
}

/// A tolerance-band touch cannot select the cap. A resolved clearance
/// keeps the cap whole and a resolved overlap splits it.
#[test]
fn boolean_fuse_pull_handle_cylinder_tangency_tolerance_boundary() {
    let tol = Model::default().precision().default_tolerance;
    let pose = Isometry::identity();
    for factor in [-4.0, -0.5, 0.5, 4.0] {
        let near = -1.0 + factor * tol;
        let (mut model, upright, crossbar) = cylinders(near, Vec3::x(), -Vec3::z(), &pose);
        for body in [upright, crossbar] {
            let report = check(&model, body, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        }
        let paves = interferences(&model, upright, crossbar, &Control::NONE).unwrap();
        let in_band = factor.abs() < 1.0;
        assert_eq!(
            !paves.contacts.is_empty(),
            in_band,
            "offset {factor} tolerances"
        );

        if in_band {
            let before = native::to_bytes(&model).unwrap();
            let error = fuse(&mut model, upright, crossbar, &Control::NONE).unwrap_err();
            assert!(
                matches!(error, OpError::Unsupported {
                a: (GeomKind::Surface(SurfaceKind::Plane), a),
                b: (GeomKind::Curve(CurveKind::Circle), b),
            } if is_near_cap(&model, a.id, near) && model.edges(upright).unwrap().iter().any(|e| b.id == EntityId::Edge(e.id))),
                "offset {factor} tolerances: {error}"
            );
            assert_eq!(native::to_bytes(&model).unwrap(), before);
            continue;
        }

        let (body, read) = checked_fuse(&mut model, upright, crossbar);
        check_reference(&read, body, &pose, near);
        let cap_faces: Vec<FaceId> = read
            .faces(body)
            .unwrap()
            .into_iter()
            .filter_map(|f| is_near_cap(&read, f.id.into(), near).then_some(f.id))
            .collect();
        let [cap] = cap_faces.as_slice() else {
            panic!("one surviving near cap");
        };
        let cap = read.face(*cap).unwrap();
        assert_eq!(
            cap.loops()[0].coedges().iter().any(|u| {
                let (id, _) = read.edge(u.edge()).unwrap().curve().unwrap();
                matches!(read.curve(id).unwrap(), Curve::Line { .. })
            }),
            factor > 0.0
        );
    }
}

fn is_near_cap(model: &Model, id: EntityId, near: f64) -> bool {
    let EntityId::Face(id) = id else {
        return false;
    };
    let face = model.face(id).unwrap();
    matches!(model.surface(face.surface()).unwrap(),
        Surface::Plane { frame } if frame.origin() == Point3::new(near, 0.0, 0.0))
}

fn cylinders(
    near: f64,
    upright_seam: Vec3,
    crossbar_seam: Vec3,
    pose: &Isometry,
) -> (Model, Body, Body) {
    let mut model = Model::default();
    let mut cylinder = |origin, axis, seam, height| {
        let frame = Frame::new(origin, axis, seam).unwrap();
        let body = sample::cylinder_in(&mut model, frame, 1.0, height).unwrap();
        if *pose == Isometry::identity() {
            body
        } else {
            arris_ops::transform(&mut model, body, pose, &Control::NONE)
                .unwrap()
                .0
        }
    };
    let upright = cylinder(Point3::new(0.0, 0.0, -3.0), Vec3::z(), upright_seam, 3.0);
    let crossbar = cylinder(
        Point3::new(near, 0.0, 0.0),
        Vec3::x(),
        crossbar_seam,
        3.0 - near,
    );
    (model, upright, crossbar)
}

fn check_reference(model: &Model, body: Body, pose: &Isometry, near: f64) {
    let measures = mass_properties(model, body, &Control::NONE).unwrap();
    let (volume, area, centroid) = reference(near);
    assert!(
        (measures.volume - volume).abs() <= 1e-9 * volume,
        "{measures:?}, volume {volume}"
    );
    assert!(
        (measures.area - area).abs() <= 1e-9 * area,
        "{measures:?}, area {area}"
    );
    assert!(
        (measures.centroid - pose.apply(centroid)).norm() <= 1e-9,
        "{measures:?}, centroid {centroid}"
    );
    let classifier = Classifier::of_body(model, body).unwrap();
    for (point, want) in [
        (Point3::new(0.0, 0.0, -2.0), Some(true)),
        (Point3::origin(), Some(true)),
        (Point3::new(2.0, 0.0, 0.0), Some(true)),
        (Point3::new(-1.25, 0.0, 0.0), Some(false)),
        (Point3::new(3.0, 0.0, 0.0), None),
        (
            Point3::new(-1.0, 0.5, 0.5),
            if near == -1.0 {
                None
            } else {
                Some(near < -1.0)
            },
        ),
    ] {
        let class = classifier.classify(pose.apply(point)).unwrap();
        let side = match class {
            Classification::Inside => Some(true),
            Classification::Outside => Some(false),
            Classification::On(_) => None,
        };
        assert_eq!(side, want, "probe {point}, near {near}");
    }
}

// V and first moments of the exact union, with the far cap fixed.
// Moving the cap in subtracts a bar slice and restores its overlap with
// the upright. At x = -cos(t), that overlap is the lower half-disc
// restricted to |y| <= sin(t). Integrate its area and moments with
// dx = sin(t) dt. The area adds back the parts of the upright wall and
// top disc uncovered by the slice.
fn reference(near: f64) -> (f64, f64, Point3) {
    let d = near + 1.0;
    let mut volume = 7.0 * PI - 8.0 / 3.0 - PI * d;
    let mut area = 17.0 * PI - 8.0 - 2.0 * PI * d;
    let mut mx = 4.0 * PI + PI * d * (1.0 - d / 2.0);
    let mut mz = -33.0 * PI / 8.0;
    if d > 0.0 {
        let t = real::acos(-near);
        let (s, c) = (real::sin(t), real::cos(t));
        let sin2 = real::sin(2.0 * t);
        let sin4 = real::sin(4.0 * t);
        volume += s * s * s / 3.0 + s - t * c;
        area += 4.0 * s - 2.0 * t * c - 2.0 * s * c;
        mx += -t / 8.0 + sin4 / 32.0 + t * real::cos(2.0 * t) / 4.0 - sin2 / 8.0;
        mz += -3.0 * t / 8.0 + sin2 / 6.0 + sin4 / 96.0;
    }
    (volume, area, Point3::new(mx / volume, 0.0, mz / volume))
}
