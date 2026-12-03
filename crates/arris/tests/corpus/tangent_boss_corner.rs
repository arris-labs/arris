use std::f64::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::prop::tangent::{BarBosses, Boss};
use arris_debug::testing::{REL, close_to};
use arris_debug::{corpus, fixtures};
use arris_geom::{Curve2, CurveKind, GeomKind, Surface, SurfaceKind};
use arris_io::native;
use arris_math::{
    Isometry, Point3, Stop, Vec3,
    nalgebra::{Quaternion, UnitQuaternion},
};
use arris_ops::{
    Control, OpError,
    boolean::interferences,
    fuse,
    measure::{MassProperties, mass_properties},
};
use arris_topo::{Body, EntityId, Model, provenance::audit};

pub(super) fn corner(name: &str) {
    fixture(name, true);
}

pub(super) fn fixture(name: &str, merged: bool) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    for variant in fixtures::load(&dir).unwrap().recipe.variant_names() {
        let mut inputs = corpus::inputs(&dir, &variant).unwrap();
        let (bar, boss) = inputs.operands().unwrap();
        let paves = interferences(&inputs.model, bar, boss, &Control::NONE).unwrap();
        let mut near_corner: Vec<_> = paves
            .crossings
            .iter()
            .filter(|h| h.point.x < -1.0 && h.point.z < 0.0)
            .collect();
        near_corner.sort_by(|a, b| b.point.x.total_cmp(&a.point.x));
        let [side, end] = near_corner.as_slice() else {
            panic!("{variant}: expected a side crossing and an end incidence");
        };
        let vertex = &paves.vertices[side.vertex.unwrap()];
        let gap = (side.point - Point3::new(-2.0, -1.0, -1.0)).norm();
        let tolerance = inputs
            .model
            .edge(side.a)
            .unwrap()
            .tolerance()
            .max(inputs.model.edge(side.b).unwrap().tolerance());
        assert_eq!(gap <= tolerance, merged, "{variant}: gap {gap}");
        assert_eq!(!vertex.existing.is_empty(), merged, "{variant}");
        assert_eq!(side.vertex == end.vertex, merged, "{variant}");
        if variant == "exact" {
            assert_eq!(vertex.point, Point3::new(-2.0, -1.0, -1.0));
            assert!(gap < inputs.model.precision().min_tolerance);
        }
        let arc = paves
            .images
            .iter()
            .find(|im| im.pair == side.pair && im.edge == side.b && im.range.length() > FRAC_PI_2)
            .expect("the coplanar cap receives the long rim image");
        let (result, read) = checked_fuse(&mut inputs.model, bar, boss);
        let source = read.edge(arc.edge).unwrap().curve().unwrap().0;
        assert!(read.closure(result).unwrap().edges.iter().any(|&id| {
            let edge = read.edge(id).unwrap();
            edge.curve().is_some_and(|(curve, _)| curve == source) && edge.range() == arc.range
        }));
    }
}

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

pub(super) fn checked_fuse(model: &mut Model, a: Body, b: Body) -> (Body, Model) {
    for body in [a, b] {
        assert_full(model, body);
    }
    let before = native::to_bytes(model).unwrap();
    let mut replay = native::from_bytes(&before).unwrap();
    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let expected = fuse(&mut replay, a, b, &Control::poll(&count)).unwrap();
    let last_tick = ticks.load(Ordering::Relaxed) - 1;
    let polls = AtomicU64::new(0);
    let poll = || polls.fetch_add(1, Ordering::Relaxed) >= last_tick;
    for (control, cause) in [
        (Control::budget(last_tick), Stop::Budget),
        (Control::poll(&poll), Stop::Poll),
    ] {
        let error = fuse(model, a, b, &control).unwrap_err();
        let OpError::Interrupted(stopped) = error else {
            panic!("expected interruption by {cause:?}, got {error}");
        };
        assert_eq!(stopped.by, cause);
        // Parallel workers can poll out of order. Budgets are charged in order.
        if cause == Stop::Budget || !cfg!(feature = "parallel") {
            assert_eq!(stopped.steps, last_tick);
        }
        assert_eq!(native::to_bytes(model).unwrap(), before);
    }

    let (result, history) = fuse(model, a, b, &Control::NONE).unwrap();
    audit(model, &[a, b], result, &history).unwrap();

    let after = native::to_bytes(model).unwrap();
    let read = native::from_bytes(&after).unwrap();
    let report = check(&read, result, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let line = report.euler().unwrap();
    assert_eq!((line.shells, line.genus), (1, 0));
    assert_eq!(line.residual(), 0);
    assert_eq!(native::to_bytes(&read).unwrap(), after);

    assert_eq!(expected, (result, history));
    assert_eq!(native::to_bytes(&replay).unwrap(), after);
    (result, read)
}

/// Nightly chunk 617. The second boss reaches a coplanar corner of the
/// first union in the common pose, including after native read-back.
#[test]
fn boolean_fuse_tangent_boss_coplanar_cap_corner_chained() {
    let pose = Isometry::new(
        UnitQuaternion::new_unchecked(Quaternion::new(
            -0.2787264710150148,
            -0.42077220062843235,
            0.5119724360412454,
            -0.6950874292258604,
        )),
        Vec3::new(37.67250606851163, -93.08441268249885, -67.10319724487381),
    );
    let thickness = 1.4524169841444154;
    let first = Boss {
        radius: 1.0,
        across: 0.0,
        z: (0.0, 0.5),
    };
    let second = Boss {
        radius: 2.9924259118273917,
        across: 1.811001820627632,
        z: (-thickness, thickness),
    };
    assert_chained_fuse(BarBosses {
        half_length: 9.656477465396735,
        half_width: 1.811568421411995,
        half_thickness: thickness,
        first,
        second: Some(second),
        pose,
    });
}

/// Nightly chunk 233. A radius-one boss crosses the opposite side of
/// the bar and reaches the coplanar cap corner of the first union.
#[test]
fn boolean_fuse_tangent_boss_coplanar_cap_corner_historical() {
    let thickness = 1.833546427474747;
    assert_chained_fuse(BarBosses {
        half_length: 14.1862407686666,
        half_width: 2.1207868134449663,
        half_thickness: thickness,
        first: Boss {
            radius: 1.0,
            across: 0.0,
            z: (0.0, 0.5),
        },
        second: Some(Boss {
            radius: 1.0,
            across: -2.120630313570325,
            z: (-thickness, thickness),
        }),
        pose: Isometry::new(
            UnitQuaternion::new_unchecked(Quaternion::new(
                0.877186453844987,
                -0.20120525351383012,
                0.4251660701363137,
                0.0964063481008125,
            )),
            Vec3::new(31.465041329595746, 31.58243339662936, -66.61267730196191),
        ),
    });
}

/// Nightly chunk 280, using the property draw's quaternion directly.
#[test]
fn boolean_fuse_tangent_boss_second_union_chained() {
    let first = assert_chained_fuse(BarBosses {
        half_length: 11.234332850380092,
        half_width: 1.758861808003254,
        half_thickness: 1.0295344025214965,
        first: Boss {
            radius: 1.0,
            across: 0.0,
            z: (0.0, 0.5),
        },
        second: Some(Boss {
            radius: 1.0,
            across: -1.7581576648753987,
            z: (0.0, 3.8544014739698933),
        }),
        pose: Isometry::new(
            UnitQuaternion::new_unchecked(Quaternion::new(
                -0.8218162348425629,
                -0.47730138725510307,
                -0.19742681608445706,
                0.24046645122407753,
            )),
            Vec3::new(-50.25362945269697, 39.63861541539294, 43.77511162787474),
        ),
    });
    // The pinned Open CASCADE first union has the bar's analytic measures.
    let area = 265.0926391071527;
    let centroid = Point3::new(-50.25362945269696, 39.638615415392934, 43.775111627874736);
    assert!(close_to(first.area, area, area, REL));
    assert!((first.centroid - centroid).norm() < REL);
}

fn assert_chained_fuse(case: BarBosses) -> MassProperties {
    let mut model = Model::default();
    let (bar, bosses) = case.build(&mut model).unwrap();
    let [first_body, second_body] = *bosses.as_slice() else {
        panic!("expected two bosses");
    };
    let (v1, shared1) = case.boss_volumes(&case.first);
    let (v2, shared2) = case.boss_volumes(&case.second.unwrap());
    let first_volume = case.bar_volume() + v1 - shared1;
    let (one, mut read) = checked_fuse(&mut model, bar, first_body);
    let first = assert_volume(&read, one, first_volume);
    let (two, both) = checked_fuse(&mut read, one, second_body);
    assert_volume(&both, two, first_volume + v2 - shared2);
    let (live, history) = fuse(&mut model, one, second_body, &Control::NONE).unwrap();
    audit(&model, &[one, second_body], live, &history).unwrap();
    assert_eq!(live, two);
    assert_eq!(
        native::to_bytes(&model).unwrap(),
        native::to_bytes(&both).unwrap()
    );
    first
}

pub(super) fn assert_volume(model: &Model, body: Body, volume: f64) -> MassProperties {
    let measured = mass_properties(model, body, &Control::NONE).unwrap();
    assert!(
        close_to(measured.volume, volume, volume, REL),
        "{} != {volume}",
        measured.volume,
    );
    measured
}

const SHORT_TANGENT_CAP: &str = "regression/fuse-tangent-boss-coplanar-cap-corner-short-seam";

/// Keep the merged corner and tangent seam fixed while the chart band
/// crosses the written junction gap of the two-coedge cap.
#[test]
fn boolean_fuse_tangent_boss_coplanar_cap_corner_short_seam_refusal() {
    let dir = fixtures::corpus_root().join(SHORT_TANGENT_CAP);
    let mut recipe = fixtures::load(&dir).unwrap().recipe;
    let nominal = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = nominal.operands().unwrap();
    let paves = interferences(&nominal.model, bar, boss, &Control::NONE).unwrap();
    let image = paves
        .images
        .iter()
        .find(|image| {
            image.on == 0
                && image.range.length() < FRAC_PI_2
                && matches!(image.pcurve, Curve2::Circle { .. })
        })
        .expect("the bar cap receives the short rim image");
    let cap = paves.pairs[image.pair].a;
    let rim = nominal.model.edge(image.edge).unwrap();
    assert_eq!(image.range.lo(), rim.range().lo(), "arc starts on the seam");
    let crossing = paves.paves[&image.edge]
        .iter()
        .find(|pave| pave.t == image.range.hi())
        .expect("arc ends at the side crossing");
    let corner = &paves.vertices[crossing.vertex];
    let bar_vertices = nominal.model.closure(bar).unwrap().vertices;
    assert!(corner.existing.iter().any(|id| bar_vertices.contains(id)));
    let face = nominal.model.face(cap).unwrap();
    let Surface::Plane { frame } = nominal.model.surface(face.surface()).unwrap() else {
        panic!("expected the planar cap");
    };
    let trim_end = frame.to_local(corner.point);
    let rim_end = image.pcurve.point(image.range.hi());
    let gap = (trim_end.x - rim_end.x)
        .abs()
        .max((trim_end.y - rim_end.y).abs());
    let tight = 4.9e-9;
    let loose = 5.1e-9;
    assert!(tight < gap && gap < loose, "written gap {gap}");

    // At 2e-9 even the upper bound on mean width exceeds the band.
    // The refusal there depends on the written junction falling outside L2.
    for clearance in [
        recipe.precision.parametric_tolerance,
        loose,
        gap,
        tight,
        2e-9,
    ] {
        recipe.precision.parametric_tolerance = clearance;
        let mut inputs =
            corpus::inputs_for_step(SHORT_TANGENT_CAP, &recipe, &recipe.result).unwrap();
        let (bar, boss) = inputs.operands().unwrap();
        let model = &mut inputs.model;
        assert_full(model, bar);
        assert_full(model, boss);
        assert_eq!(
            interferences(model, bar, boss, &Control::NONE).unwrap(),
            paves
        );

        let before = native::to_bytes(model).unwrap();
        let error = fuse(model, bar, boss, &Control::NONE).unwrap_err();
        assert!(
            matches!(error, OpError::Unsupported {
                a: (GeomKind::Surface(SurfaceKind::Plane), face),
                b: (GeomKind::Curve(CurveKind::Circle), edge),
            } if face.id == EntityId::Face(cap) && edge.id == EntityId::Edge(image.edge)),
            "expected the cap and rim at chart clearance {clearance}, got {error}"
        );
        assert_eq!(native::to_bytes(model).unwrap(), before);
    }
}
