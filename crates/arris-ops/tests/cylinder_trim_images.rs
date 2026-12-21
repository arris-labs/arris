//! ADR-0152. Freeze the source occurrences before decoding their world intervals.
//! The two Gym angular programs have the same construction.

use arris_check::{Level, check};
use arris_debug::prop;
use arris_debug::unmetered::{extrude, fuse, mass_properties, primitive_cylinder};
use arris_geom::{Curve2, Profile, ProfileLoop, ProfileSegment, Surface};
use arris_io::body;
use arris_math::{Axis, Control, Frame, Point2, Point3, Vec2, Vec3};
use arris_ops::query::{
    TrimEvidence, TrimImage, TrimLoopRole, TrimPosition, TrimReason, TrimRegion, TrimRegionKind,
    TrimWallSide, world_trim_images,
};
use arris_ops::{Interrupted, OpError, Stop, primitive_box};
use arris_topo::{
    Body, BodyId, EntityId, Face, Model, NotFound, Orientation, Provenance, Shell, entity,
};
use proptest::{prop_assert, prop_assert_eq};
use serde_json::Value;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug)]
enum Case {
    Primitive,
    Reversed,
    Turned,
    Shifted,
    Short,
    Next,
    Extra,
    Angular,
    Axial,
}

impl Case {
    fn build(self, m: &mut Model) -> Body {
        let cylinder = |m: &mut Model, x, y, z, r, h| {
            primitive_cylinder(m, Axis::z_at(Point3::new(x, y, z)), r, h)
                .unwrap()
                .0
        };
        match self {
            Self::Primitive => cylinder(m, 0., 0., 0., 2., 3.),
            Self::Shifted => cylinder(m, 1., -2., 0., 2., 3.),
            Self::Short => cylinder(m, 0., 0., 0., 2., 2.),
            Self::Next => cylinder(m, 0., 0., 0., f64::from_bits(2_f64.to_bits() + 1), 3.),
            Self::Reversed => {
                primitive_cylinder(
                    m,
                    Axis::new(Point3::new(0., -0., 3.), -Vec3::z()).unwrap(),
                    2.,
                    3.,
                )
                .unwrap()
                .0
            }
            Self::Extra | Self::Axial => {
                let (a, b) = if matches!(self, Self::Extra) {
                    (
                        cylinder(m, 0., 0., 0., 2., 3.),
                        cylinder(m, 8., 0., 0., 1., 3.),
                    )
                } else {
                    (
                        cylinder(m, 0., 0., 0., 2., 1.),
                        cylinder(m, 0., 0., 1., 2., 2.),
                    )
                };
                fuse(m, a, b).unwrap().0
            }
            Self::Turned | Self::Angular => {
                let (plane, outer) = if matches!(self, Self::Turned) {
                    (
                        Frame::new(Point3::origin(), Vec3::z(), Vec3::y()).unwrap(),
                        ProfileLoop::Circle {
                            center: Point2::origin(),
                            radius: 2.,
                        },
                    )
                } else {
                    (Frame::world(), semicircles(2.))
                };
                extrude(
                    m,
                    &Profile {
                        plane,
                        outer,
                        holes: vec![],
                    },
                    Vec3::z(),
                    3.,
                )
                .unwrap()
                .0
            }
        }
    }

    fn verify(self, m: &Model, b: Body, oracle: &Value) {
        let report = check(m, b, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{self:?}: {report}"
        );
        let key = match self {
            Self::Short => "short",
            Self::Shifted => "shift",
            Self::Next => "next",
            Self::Extra => "extra",
            Self::Primitive | Self::Reversed | Self::Turned | Self::Angular | Self::Axial => {
                "standard"
            }
        };
        let expected = &oracle[key];
        let mass = mass_properties(m, b).unwrap();
        let tol = m.precision().tolerance().linear;
        for (actual, target) in [
            (mass.volume, &expected["volume"]),
            (mass.area, &expected["area"]),
        ] {
            let target = target.as_f64().unwrap();
            assert!(
                (actual - target).abs() <= tol * target,
                "{self:?}: {actual} vs {target}"
            );
        }
        for i in 0..3 {
            assert!((mass.centroid[i] - expected["centroid"][i].as_f64().unwrap()).abs() <= tol);
        }
        assert_eq!(
            m.shells(b).unwrap().len() as u64,
            expected["counts"]["shells"].as_u64().unwrap()
        );

        // Signed one-based edge ranks in stored loop order. A seam occurs twice.
        let rows: &[&[i32]] = match self {
            Self::Turned => &[&[-1], &[2], &[1, 3, -2, -3]],
            Self::Angular => &[&[-2, -1], &[3, 4], &[1, 6, -3, -5], &[2, 5, -4, -6]],
            Self::Axial => &[&[-1], &[1, 2, -3, -2], &[5, -4, -5, 3], &[4]],
            Self::Extra => &[&[-1], &[1, 2, -3, -2], &[3], &[-4], &[4, 5, -6, -5], &[6]],
            Self::Primitive | Self::Reversed | Self::Shifted | Self::Short | Self::Next => {
                &[&[-1], &[1, 2, -3, -2], &[3]]
            }
        };
        let mut ids: Vec<_> = m.edges(b).unwrap().iter().map(|edge| edge.id).collect();
        ids.sort();
        let faces = m.faces(b).unwrap();
        assert_eq!(faces.len(), rows.len());
        for (face, row) in faces.iter().zip(rows) {
            let loops = m.face(face.id).unwrap().loops();
            assert_eq!(loops.len(), 1);
            let actual: Vec<_> = loops[0]
                .coedges()
                .iter()
                .map(|c| {
                    let rank = i32::try_from(ids.binary_search(&c.edge()).unwrap() + 1).unwrap();
                    if c.orientation() == face.orientation {
                        rank
                    } else {
                        -rank
                    }
                })
                .collect();
            assert_eq!(actual, *row, "{self:?}");
        }
        assert_eq!(b.orientation, Orientation::Forward);
    }
}

fn semicircles(radius: f64) -> ProfileLoop {
    let start = Point2::new(radius, 0.);
    ProfileLoop::Path {
        start,
        segments: vec![
            ProfileSegment::ArcTo {
                via: Point2::new(0., radius),
                to: Point2::new(-radius, 0.),
            },
            ProfileSegment::ArcTo {
                via: Point2::new(0., -radius),
                to: start,
            },
        ],
    }
}

#[test]
fn native_occurrences_and_measures() {
    use Case::*;
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/query/cylinder-trim-images/measures.json"
    ))
    .unwrap();
    let mut reference = Model::default();
    let b = Primitive.build(&mut reference);
    let primitive = coverage(&certify(&reference, b));
    for case in [
        Primitive, Reversed, Turned, Shifted, Short, Next, Extra, Angular, Axial,
    ] {
        let mut m = Model::default();
        let b = case.build(&mut m);
        case.verify(&m, b, &oracle);
        let bytes = body::write(&m, b, &Provenance::default()).unwrap();
        let live = certify(&m, b);
        assert_eq!(body::write(&m, b, &Provenance::default()).unwrap(), bytes);
        let mut fresh = Model::default();
        let imported = body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
        case.verify(&fresh, imported.body, &oracle);
        let imported_bytes = body::write(&fresh, imported.body, &imported.provenance).unwrap();
        let reread = certify(&fresh, imported.body);
        assert_eq!(
            body::write(&fresh, imported.body, &imported.provenance).unwrap(),
            imported_bytes
        );
        let live_cover = coverage(&live);
        assert_eq!(live_cover, coverage(&reread));

        // Independent expected supports and intervals for the exact query.
        let mut supports = vec![(0_f64, 0_f64, 2_f64, 3_f64)];
        match case {
            Shifted => supports[0] = (1., -2., 2., 3.),
            Short => supports[0].3 = 2.,
            Next => supports[0].2 = 2_f64.next_up(),
            Extra => supports.push((8., 0., 1., 3.)),
            Primitive | Reversed | Turned | Angular | Axial => {}
        }
        let mut expected_caps = Vec::new();
        let mut expected_walls = Vec::new();
        for (x, y, r, top) in supports {
            let [x, y, r, top] = [x, y, r, top].map(f64::to_bits);
            expected_caps.extend([([x, y, 0, r], -1), ([x, y, top, r], 1)]);
            expected_walls.extend((0..4).map(|q| ([x, y, r], q, 0, top)));
        }
        expected_caps.sort();
        expected_walls.sort();
        assert_eq!(live_cover, (expected_caps, expected_walls), "{case:?}");
        let equivalent = matches!(case, Primitive | Reversed | Turned | Angular | Axial);
        assert_eq!(live_cover == primitive, equivalent);
        assert_eq!(primitive == live_cover, equivalent);
        if matches!(case, Axial) {
            let ranges: Vec<_> = reread
                .iter()
                .filter_map(|row| match row.kind {
                    TrimRegionKind::Wall { low, high, .. } => Some((low, high)),
                    _ => None,
                })
                .collect();
            assert_eq!(ranges, [(0., 1.), (1., 3.)]);
        }
    }
}

/// Compute a small test-only tiling by cardinal quadrants and height.
/// Coordinates are keys by their exact binary64 values (with zero normalized).
fn coverage(rows: &[TrimRegion]) -> (Vec<Cap>, Vec<WallTile>) {
    let point = |x: f64| if x == 0. { 0 } else { x.to_bits() };
    let mut caps = Vec::new();
    let mut walls = Vec::new();
    let rays = [Vec2::x(), Vec2::y(), -Vec2::x(), -Vec2::y()];
    for row in rows {
        match row.kind {
            TrimRegionKind::Disc {
                center,
                radius,
                normal_z,
            } => caps.push((
                [
                    point(center.x),
                    point(center.y),
                    point(center.z),
                    point(radius),
                ],
                normal_z,
            )),
            TrimRegionKind::Wall {
                axis,
                radius,
                low,
                high,
                start,
                sweep,
                side,
            } => {
                assert_eq!(side, TrimWallSide::Outward);
                let first = rays.iter().position(|&r| r == start).unwrap() as i8;
                let width = sweep.abs() * 2;
                assert!([2, 4].contains(&width));
                for step in 0..width {
                    let quadrant = if sweep > 0 {
                        first + step
                    } else {
                        first - step - 1
                    };
                    walls.push((
                        [point(axis.x), point(axis.y), point(radius)],
                        quadrant.rem_euclid(4),
                        point(low),
                        point(high),
                    ));
                }
            }
            TrimRegionKind::Planar { .. } => panic!("expected a cylinder face"),
        }
    }
    caps.sort();
    walls.sort();
    let mut merged: Vec<WallTile> = Vec::new();
    for (support, quadrant, low, high) in walls {
        if let Some(last) = merged.last_mut()
            && last.0 == support
            && last.1 == quadrant
        {
            assert!(last.3 <= low, "overlapping wall tiles");
            if last.3 == low {
                last.3 = high;
                continue;
            }
        }
        merged.push((support, quadrant, low, high));
    }
    (caps, merged)
}

type Cap = ([u64; 4], i8);
type WallTile = ([u64; 3], i8, u64, u64);

fn certify(m: &Model, b: Body) -> Vec<TrimRegion> {
    let evidence = world_trim_images(m, b, &Control::NONE).unwrap();
    let TrimEvidence::Complete(rows) = evidence else {
        panic!("{evidence:?}");
    };
    let shells = m.body(b.id).unwrap().shells();
    let mut regions = rows.iter();
    let mut uses = BTreeMap::new();
    for (si, shell) in shells.iter().enumerate() {
        let shell = shell.oriented_by(b.orientation);
        for (fi, f) in m.shell(shell.id).unwrap().faces().iter().enumerate() {
            let face = f.oriented_by(shell.orientation);
            let row = regions.next().unwrap();
            assert_eq!(row.shell, shell);
            assert_eq!(row.face, face);
            let [outer] = row.loops.as_slice() else {
                panic!("expected one loop");
            };
            assert_eq!(outer.role, TrimLoopRole::Outer);
            let [actual] = m.face(face.id).unwrap().loops() else {
                panic!("expected one stored loop");
            };
            assert_eq!(outer.uses.len(), actual.coedges().len());
            for (known, u) in outer.uses.iter().enumerate() {
                let ci = if face.orientation == Orientation::Reversed {
                    outer.uses.len() - known - 1
                } else {
                    known
                };
                assert_eq!(
                    u.position,
                    TrimPosition {
                        shell: si,
                        face: fi,
                        loop_index: 0,
                        coedge: ci
                    }
                );
                assert_eq!(
                    u.edge,
                    actual.coedges()[ci]
                        .edge_use()
                        .oriented_by(face.orientation)
                );
                assert!(uses.insert(u.position, u).is_none());
            }
        }
    }
    assert!(regions.next().is_none());
    for u in uses.values() {
        let v = uses[&u.opposite];
        assert_ne!(u.position, v.position);
        assert_eq!(v.opposite, u.position);
        assert_eq!(v.edge, u.edge.reversed());
        match (u.image, v.image) {
            (TrimImage::Line { start: a, end: b }, TrimImage::Line { start: c, end: d }) => {
                assert_eq!((a, b), (d, c));
            }
            (
                TrimImage::Arc {
                    center,
                    radius,
                    start,
                    end,
                    sweep,
                },
                TrimImage::Arc {
                    center: c,
                    radius: r,
                    start: s,
                    end: e,
                    sweep: w,
                },
            ) => {
                assert_eq!((center, radius, start, end, sweep), (c, r, e, s, -w));
            }
            _ => panic!("opposite uses disagree on interval kind"),
        }
    }
    rows
}

#[test]
fn cardinal_frames_and_chart_translations_preserve_world_intervals() {
    prop::check(
        (-8..=8i32, -8..=8i32, 1..=8i32, 1..=8i32),
        |(x, y, radius, height)| {
            let (x, y, radius, height) = (
                f64::from(x),
                f64::from(y),
                f64::from(radius),
                f64::from(height),
            );
            let mut m = Model::default();
            let primitive =
                primitive_cylinder(&mut m, Axis::z_at(Point3::new(x, y, 0.)), radius, height)
                    .unwrap()
                    .0;
            let expected = coverage(&certify(&m, primitive));
            for (z, direction) in [(0., Vec3::z()), (height, -Vec3::z())] {
                for cardinal in [Vec3::x(), Vec3::y(), -Vec3::x(), -Vec3::y()] {
                    let plane = Frame::new(Point3::new(x, y, z), direction, cardinal).unwrap();
                    for outer in [
                        ProfileLoop::Circle {
                            center: Point2::origin(),
                            radius,
                        },
                        semicircles(radius),
                    ] {
                        let b = extrude(
                            &mut m,
                            &Profile {
                                plane,
                                outer,
                                holes: vec![],
                            },
                            direction,
                            height,
                        )
                        .unwrap()
                        .0;
                        let baseline = certify(&m, b);
                        prop_assert_eq!(&coverage(&baseline), &expected);
                        for shift in [-TAU, TAU] {
                            let translated = translate_wall_charts(&mut m, b, shift);
                            let report = check(&m, translated, Level::Full);
                            prop_assert!(
                                report.is_ok() && report.unchecked().is_empty(),
                                "{report}"
                            );
                            let shifted = certify(&m, translated);
                            prop_assert_eq!(baseline.len(), shifted.len());
                            for (before, after) in baseline.iter().zip(&shifted) {
                                prop_assert_eq!(&before.kind, &after.kind);
                                prop_assert_eq!(&before.loops, &after.loops);
                            }
                        }
                    }
                }
            }
            Ok(())
        },
    );
}

fn translate_wall_charts(m: &mut Model, b: Body, shift: f64) -> Body {
    let &[shell] = m.body(b.id).unwrap().shells() else {
        panic!("expected one shell");
    };
    let mut faces = m.shell(shell.id).unwrap().faces().to_vec();
    for f in &mut faces {
        let face = m.face(f.id).unwrap().clone();
        if !matches!(m.surface(face.surface()).unwrap(), Surface::Cylinder { .. }) {
            continue;
        }
        let [boundary] = face.loops() else {
            panic!("expected one wall loop");
        };
        assert_eq!(boundary.coedges().len(), 4);
        let translated = boundary
            .coedges()
            .iter()
            .map(|coedge| {
                let mut curve = m.curve2(coedge.pcurve()).unwrap().clone();
                let Curve2::Line { origin, .. } = &mut curve else {
                    panic!("expected a wall chart line");
                };
                origin.x += shift;
                entity::Coedge::new(coedge.edge(), coedge.orientation(), m.add_curve2(curve))
            })
            .collect();
        let id = m.raw().add_face(entity::Face::new(
            face.surface(),
            vec![entity::Loop::new(translated)],
            face.tolerance(),
        ));
        *f = Face::forward(id).oriented_by(f.orientation);
    }
    let id = m.raw().add_shell(entity::Shell::new(faces));
    let shell = Shell::forward(id).oriented_by(shell.orientation);
    let id = m.raw().add_body(entity::Body::solid(vec![shell]));
    Body::forward(id).oriented_by(b.orientation)
}

#[test]
fn trim_evidence_is_metered_and_retryable() {
    let mut m = Model::default();
    let b = Case::Primitive.build(&mut m);
    let provenance = Provenance::default();
    let bytes = body::write(&m, b, &provenance).unwrap();
    let stop = AtomicBool::new(true);
    let poll = || stop.load(Ordering::Relaxed);
    let cancelled = Control::poll(&poll);
    assert_eq!(
        world_trim_images(&m, b, &cancelled),
        Err(OpError::Interrupted(Interrupted {
            by: Stop::Poll,
            steps: 0
        }))
    );
    stop.store(false, Ordering::Relaxed);
    let recovered = world_trim_images(&m, b, &cancelled).unwrap();
    assert!(matches!(recovered, TrimEvidence::Complete(_)));
    // Pairing starts after 11 ticks: entry, shell, three faces and six coedges.
    for steps in [0, 3, 11] {
        assert_eq!(
            world_trim_images(&m, b, &Control::budget(steps)),
            Err(OpError::Interrupted(Interrupted {
                by: Stop::Budget,
                steps
            }))
        );
        assert_eq!(world_trim_images(&m, b, &Control::NONE).unwrap(), recovered);
        assert_eq!(body::write(&m, b, &provenance).unwrap(), bytes);
    }
}

#[test]
fn trim_evidence_refuses_unsupported_and_reports_missing_handles() {
    let mut m = Model::default();
    let (b, _) = primitive_box(
        &mut m,
        Point3::origin(),
        Point3::new(1., 1., 1.),
        &Control::NONE,
    )
    .unwrap();
    assert!(matches!(
        world_trim_images(&m, b, &Control::NONE).unwrap(),
        TrimEvidence::Uncertified {
            entity: EntityId::Face(_),
            reason: TrimReason::Boundary
        }
    ));
    let absent = BodyId::new(999, 0);
    assert_eq!(
        world_trim_images(&m, Body::forward(absent), &Control::NONE),
        Err(NotFound::new(absent).into())
    );
}
