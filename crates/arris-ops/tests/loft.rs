//! `ops::loft`, ruled and smooth (ADR-0065): a square frustum and a cone frustum have
//! the frustum's closed-form volume, every entity of a loft is `Generated`
//! once from a `Role::Loft` naming its span and the part of the sketch,
//! sections of unequal segment counts loft through the arc-length cut, a
//! closed loft builds no caps, a bad set of sections is refused with the
//! model untouched, and the dump is the same on two runs; a smooth loft is
//! one span through every section, three sections on one frustum loft to
//! that frustum, two sections are the ruled loft, and more than one
//! polynomial takes are refused. The checker runs
//! after every build (debug builds), so each `Ok` here is checker-green.

use std::collections::BTreeSet;

use arris_check::{Level, Unchecked, Violation, check};
use arris_debug::dump_text;
use arris_debug::testing::entities_of;
use arris_debug::unmetered::mass_properties;
use arris_geom::{
    LoftError, LoftParameterError, Profile, ProfileError, ProfileLoop, ProfileSegment, SurfaceKind,
};
use arris_io::native;
use arris_math::{Frame, Point2, Point3, Stop, Vec3, real};
use arris_ops::{Control, LoftKind, OpError, loft, loft_with_section_parameters};
use arris_topo::provenance::{Origin, PathPart, Relation, SweepPart};
use arris_topo::{Body, Face, Model, Provenance, Role};
use core::f64::consts::PI;

fn at(z: f64) -> Frame {
    Frame::new(Point3::new(0.0, 0.0, z), Vec3::z(), Vec3::x()).unwrap()
}

fn square(z: f64, h: f64) -> Profile {
    let p = |u, v| Point2::new(u, v);
    Profile {
        plane: at(z),
        outer: ProfileLoop::Path {
            start: p(h, h),
            segments: vec![
                ProfileSegment::LineTo(p(-h, h)),
                ProfileSegment::LineTo(p(-h, -h)),
                ProfileSegment::LineTo(p(h, -h)),
                ProfileSegment::LineTo(p(h, h)),
            ],
        },
        holes: Vec::new(),
    }
}

fn circle(z: f64, radius: f64) -> Profile {
    Profile {
        plane: at(z),
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius,
        },
        holes: Vec::new(),
    }
}

fn ruled(m: &mut Model, sections: &[Profile], closed: bool) -> Result<(Body, Provenance), OpError> {
    loft(m, sections, LoftKind::Ruled, closed, &Control::NONE)
}

fn smooth(
    m: &mut Model,
    sections: &[Profile],
    closed: bool,
) -> Result<(Body, Provenance), OpError> {
    loft(m, sections, LoftKind::Smooth, closed, &Control::NONE)
}

/// The loft's parts: every entity of the body `Generated` once from a
/// `Role::Loft`, nothing modified or deleted, every part naming one entity.
fn parts(m: &Model, body: Body, provenance: &Provenance) -> BTreeSet<PathPart> {
    let entities = entities_of(m, body);
    let mut found = BTreeSet::new();
    for &e in &entities {
        let origins = provenance.origins(e);
        assert_eq!(origins.len(), 1, "{e}: {origins:?}");
        let (relation, origin) = origins[0];
        assert_eq!(relation, Relation::Generated, "{e} from {origin}");
        let Origin::Role(Role::Loft(part)) = origin else {
            panic!("{e}: generated from {origin}, not a loft part");
        };
        assert!(found.insert(part), "{part:?} names two entities");
    }
    assert_eq!(provenance.deleted().count(), 0);
    assert_eq!(provenance.outputs().len(), entities.len());
    found
}

#[test]
fn a_square_frustum_has_the_frustums_volume() {
    let mut m = Model::default();
    let (body, _) = ruled(&mut m, &[square(0.0, 2.0), square(3.0, 1.0)], false).unwrap();
    let (a1, a2) = (16.0, 4.0);
    let want = 3.0 / 3.0 * (a1 + a2 + f64::sqrt(a1 * a2));
    let mp = mass_properties(&m, body).unwrap();
    assert!((mp.volume - want).abs() <= 1e-12 * want, "{}", mp.volume);
    assert_eq!(m.faces(body).unwrap().len(), 6);
    assert_eq!(m.edges(body).unwrap().len(), 12);
    assert_eq!(m.vertices(body).unwrap().len(), 8);
}

#[test]
fn coaxial_circles_loft_the_cone_frustum() {
    let mut m = Model::default();
    let (body, _) = ruled(&mut m, &[circle(0.0, 3.0), circle(4.0, 1.0)], false).unwrap();
    let want = PI * 4.0 / 3.0 * (9.0 + 3.0 + 1.0);
    let mp = mass_properties(&m, body).unwrap();
    assert!((mp.volume - want).abs() <= 1e-9 * want, "{}", mp.volume);
}

#[test]
fn every_entity_is_generated_from_its_span_and_part() {
    let mut m = Model::default();
    let sections = [square(0.0, 2.0), square(3.0, 1.0), square(5.0, 2.0)];
    let (body, provenance) = ruled(&mut m, &sections, false).unwrap();
    let found = parts(&m, body, &provenance);
    let role = |span, part| PathPart { span, part };
    for span in 0..2 {
        for segment in 0..4 {
            assert!(found.contains(&role(
                span,
                SweepPart::Side {
                    loop_index: 0,
                    segment
                }
            )));
            assert!(found.contains(&role(
                span,
                SweepPart::Rise {
                    loop_index: 0,
                    vertex: segment
                }
            )));
            assert!(found.contains(&role(
                span,
                SweepPart::StartEdge {
                    loop_index: 0,
                    segment
                }
            )));
        }
    }
    assert!(found.contains(&role(0, SweepPart::StartCap)));
    assert!(found.contains(&role(1, SweepPart::EndCap)));
    assert!(found.contains(&role(
        1,
        SweepPart::EndEdge {
            loop_index: 0,
            segment: 2
        }
    )));
    assert!(!found.contains(&role(0, SweepPart::EndCap)));
    // 3 rings of 4 vertices, 3 rings of 4 edges and 2 spans of 4 rails;
    // the caps and 8 sides, the shell and the body.
    assert_eq!(m.faces(body).unwrap().len(), 10);
    assert_eq!(m.edges(body).unwrap().len(), 20);
    assert_eq!(m.vertices(body).unwrap().len(), 12);
}

#[test]
fn a_circle_against_a_square_is_cut_where_the_squares_corners_are() {
    let mut m = Model::default();
    let (body, provenance) = ruled(&mut m, &[circle(0.0, 4.0), square(6.0, 4.0)], false).unwrap();
    let found = parts(&m, body, &provenance);
    assert_eq!(m.faces(body).unwrap().len(), 6, "four sides and two caps");
    assert!(found.contains(&PathPart {
        span: 0,
        part: SweepPart::Side {
            loop_index: 0,
            segment: 3
        }
    }));
    let mp = mass_properties(&m, body).unwrap();
    // Between the cone of the circle and the pyramid frustum of the
    // square that holds it, 6 high.
    let (lo, hi) = (PI * 16.0 * 6.0 / 3.0 * 3.0, 64.0 * 6.0);
    assert!(mp.volume > lo * 0.99 && mp.volume < hi, "{}", mp.volume);
}

#[test]
fn a_closed_loft_builds_no_caps() {
    let ring = |angle: f64| -> Profile {
        let (s, c) = real::sin_cos(angle);
        // The section's x is radial and its y is z: the meridian disc, its
        // normal against the ring's direction.
        Profile {
            plane: Frame::new(
                Point3::new(8.0 * c, 8.0 * s, 0.0),
                Vec3::new(s, -c, 0.0),
                Vec3::new(c, s, 0.0),
            )
            .unwrap(),
            outer: ProfileLoop::Circle {
                center: Point2::origin(),
                radius: 1.5,
            },
            holes: Vec::new(),
        }
    };
    let sections: Vec<Profile> = (0..4).map(|k| ring(k as f64 * PI / 2.0)).collect();
    let mut m = Model::default();
    let (body, provenance) = ruled(&mut m, &sections, true).unwrap();
    let found = parts(&m, body, &provenance);
    assert_eq!(m.faces(body).unwrap().len(), 4, "a side per span, no caps");
    assert!(
        !found
            .iter()
            .any(|p| matches!(p.part, SweepPart::StartCap | SweepPart::EndCap))
    );
    let mp = mass_properties(&m, body).unwrap();
    assert!(mp.volume > 0.0);
    assert!(mp.centroid.coords.norm() < 1e-9, "{:?}", mp.centroid);
}

#[test]
fn a_closed_loft_names_each_void_by_the_loop_the_consumer_wrote() {
    let ring = |angle: f64| -> Profile {
        let (s, c) = real::sin_cos(angle);
        let bore = |u: f64| ProfileLoop::Circle {
            center: Point2::new(u, 0.0),
            radius: 0.5,
        };
        Profile {
            plane: Frame::new(
                Point3::new(8.0 * c, 8.0 * s, 0.0),
                Vec3::new(s, -c, 0.0),
                Vec3::new(c, s, 0.0),
            )
            .unwrap(),
            outer: ProfileLoop::Circle {
                center: Point2::origin(),
                radius: 2.5,
            },
            holes: vec![bore(-1.0), bore(1.0)],
        }
    };
    let sections: Vec<Profile> = (0..4).map(|k| ring(k as f64 * PI / 2.0)).collect();
    let mut m = Model::default();
    let (body, provenance) = ruled(&mut m, &sections, true).unwrap();
    assert_eq!(
        m.shells(body).unwrap().len(),
        3,
        "the ring and its two bores"
    );
    let found = parts(&m, body, &provenance);
    for loop_index in [1, 2] {
        assert!(
            found.contains(&PathPart {
                span: 0,
                part: SweepPart::Cavity {
                    loop_index,
                    segment: 0
                }
            }),
            "bore {loop_index}"
        );
    }
}

#[test]
fn too_few_sections_are_refused_and_the_model_is_untouched() {
    let mut m = Model::default();
    let err = ruled(&mut m, &[square(0.0, 1.0)], false).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::TooFewSections {
            given: 1,
            needed: 2
        })
    ));
    // The failed call consumed no id: the next loft is the first body.
    let (body, _) = ruled(&mut m, &[square(0.0, 2.0), square(3.0, 1.0)], false).unwrap();
    let mut fresh = Model::default();
    let (same, _) = ruled(&mut fresh, &[square(0.0, 2.0), square(3.0, 1.0)], false).unwrap();
    assert_eq!(
        dump_text(&m, body).unwrap(),
        dump_text(&fresh, same).unwrap()
    );
}

#[test]
fn a_closed_loft_of_two_sections_is_refused() {
    let mut m = Model::default();
    let err = ruled(&mut m, &[square(0.0, 2.0), square(3.0, 1.0)], true).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::TooFewSections {
            given: 2,
            needed: 3
        })
    ));
}

#[test]
fn sections_with_unequal_loop_counts_are_refused_naming_the_section() {
    let mut m = Model::default();
    let mut holed = square(3.0, 2.0);
    holed.holes.push(ProfileLoop::Circle {
        center: Point2::origin(),
        radius: 0.5,
    });
    let err = ruled(&mut m, &[square(0.0, 2.0), holed], false).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::LoopCount {
            section: 1,
            expected: 1,
            found: 2
        })
    ));
}

#[test]
fn consecutive_sections_the_same_are_refused_naming_both() {
    let mut m = Model::default();
    let sections = [square(0.0, 2.0), square(3.0, 1.0), square(3.0, 1.0)];
    let err = ruled(&mut m, &sections, false).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::Coincident {
            section: 2,
            previous: 1
        })
    ));
}

#[test]
fn a_loop_that_collapses_is_refused_as_the_profile_naming_the_section() {
    let mut m = Model::default();
    let collapsed = Profile {
        plane: at(3.0),
        outer: ProfileLoop::Path {
            start: Point2::new(1.0, 1.0),
            segments: vec![
                ProfileSegment::LineTo(Point2::new(1.0, 1.0)),
                ProfileSegment::LineTo(Point2::new(1.0, 1.0)),
                ProfileSegment::LineTo(Point2::new(1.0, 1.0)),
            ],
        },
        holes: Vec::new(),
    };
    let err = ruled(&mut m, &[square(0.0, 2.0), collapsed], false).unwrap_err();
    let OpError::Loft(LoftError::Profile { section: 1, source }) = err else {
        panic!("expected the profile's refusal naming section 1, found {err:?}");
    };
    assert!(
        matches!(
            source,
            ProfileError::ShortSegment { .. } | ProfileError::TooFewSegments { .. }
        ),
        "{source:?}"
    );
    // A circle of no radius is the same refusal.
    let err = ruled(&mut m, &[square(0.0, 2.0), circle(3.0, 0.0)], false).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::Profile { section: 1, .. })
    ));
}

#[test]
fn a_loft_is_the_same_on_two_runs() {
    let build = || {
        let mut m = Model::default();
        let (body, _) = ruled(&mut m, &[circle(0.0, 4.0), square(6.0, 4.0)], false).unwrap();
        dump_text(&m, body).unwrap()
    };
    assert_eq!(build(), build());
}

/// The kinds of the body's faces, sorted.
fn kinds(m: &Model, body: Body) -> Vec<SurfaceKind> {
    let mut kinds: Vec<SurfaceKind> = m
        .faces(body)
        .unwrap()
        .iter()
        .map(|f| m.surface(m.face(f.id).unwrap().surface()).unwrap().kind())
        .collect();
    kinds.sort();
    kinds
}

#[test]
fn coplanar_lines_give_planes_and_coaxial_circles_a_cone_or_a_cylinder() {
    let mut m = Model::default();
    let (frustum, _) = ruled(&mut m, &[square(0.0, 2.0), square(3.0, 1.0)], false).unwrap();
    assert_eq!(kinds(&m, frustum), vec![SurfaceKind::Plane; 6]);
    let (cone, _) = ruled(&mut m, &[circle(0.0, 3.0), circle(4.0, 1.0)], false).unwrap();
    assert_eq!(
        kinds(&m, cone),
        vec![SurfaceKind::Plane, SurfaceKind::Plane, SurfaceKind::Cone]
    );
    let (tube, _) = ruled(&mut m, &[circle(0.0, 3.0), circle(4.0, 3.0)], false).unwrap();
    assert_eq!(
        kinds(&m, tube),
        vec![
            SurfaceKind::Plane,
            SurfaceKind::Plane,
            SurfaceKind::Cylinder
        ]
    );
    // The cone and the cylinder keep the closed forms.
    let want_tube = PI * 9.0 * 4.0;
    let mp = mass_properties(&m, tube).unwrap();
    assert!(
        (mp.volume - want_tube).abs() <= 1e-12 * want_tube,
        "{}",
        mp.volume
    );
}

#[test]
fn a_circle_against_a_square_and_a_twisted_square_stay_nurbs() {
    let mut m = Model::default();
    let (body, _) = ruled(&mut m, &[circle(0.0, 4.0), square(6.0, 4.0)], false).unwrap();
    assert_eq!(
        kinds(&m, body),
        vec![
            SurfaceKind::Plane,
            SurfaceKind::Plane,
            SurfaceKind::Nurbs,
            SurfaceKind::Nurbs,
            SurfaceKind::Nurbs,
            SurfaceKind::Nurbs
        ]
    );
}

#[test]
fn three_sections_on_one_frustum_loft_smooth_to_that_frustum() {
    // Equal steps of side and height: the chord parameters are 0, 1/2, 1
    // and the quadratic through collinear rows is the straight line.
    let mut m = Model::default();
    let sections = [square(0.0, 2.0), square(2.0, 1.5), square(4.0, 1.0)];
    let (body, provenance) = smooth(&mut m, &sections, false).unwrap();
    let want = 4.0 / 3.0 * (16.0 + 4.0 + 8.0);
    let mp = mass_properties(&m, body).unwrap();
    assert!((mp.volume - want).abs() <= 1e-12 * want, "{}", mp.volume);
    // One span: four sides through all three sections, rings only at the
    // ends, every part named once from span 0.
    let found = parts(&m, body, &provenance);
    assert!(found.iter().all(|p| p.span == 0), "{found:?}");
    assert_eq!(m.faces(body).unwrap().len(), 6);
    assert_eq!(m.edges(body).unwrap().len(), 12);
    assert_eq!(m.vertices(body).unwrap().len(), 8);
    assert_eq!(
        kinds(&m, body),
        [vec![SurfaceKind::Plane; 2], vec![SurfaceKind::Nurbs; 4]].concat()
    );
}

#[test]
fn a_smooth_loft_passes_through_its_middle_section() {
    // A circle between two squares: the side faces meet z = 3 on the
    // circle, wherever the surfaces' own parameters put it.
    let mut m = Model::default();
    let sections = [square(0.0, 2.0), circle(3.0, 1.5), square(7.0, 2.0)];
    let (body, _) = smooth(&mut m, &sections, false).unwrap();
    for f in m.faces(body).unwrap() {
        let surface = m.surface(m.face(f.id).unwrap().surface()).unwrap();
        if surface.kind() != SurfaceKind::Nurbs {
            continue;
        }
        let [du, dv] = surface.domain();
        // The row of the middle section: where z crosses 3 along v.
        for i in 0..=8 {
            let u = du.lerp(i as f64 / 8.0);
            let (mut lo, mut hi) = (dv.lo(), dv.hi());
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if surface.eval(u, mid).point.z < 3.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let q = surface.eval(u, lo).point;
            assert!(
                (q.coords.xy().norm() - 1.5).abs() <= 1e-9,
                "{:?} at u = {u}",
                q
            );
        }
    }
}

fn polygon(z: f64, points: &[Point2]) -> Profile {
    Profile {
        plane: at(z),
        outer: ProfileLoop::Path {
            start: points[0],
            segments: points[1..]
                .iter()
                .chain(&points[..1])
                .copied()
                .map(ProfileSegment::LineTo)
                .collect(),
        },
        holes: Vec::new(),
    }
}

fn gym_rings(outline: &[(f64, f64)]) -> [Vec<Point2>; 3] {
    [
        (0.0, 1.0, [0.0, 0.0]),
        (12.0, 0.8, [0.7, 0.4]),
        (28.0, 1.1, [1.2, -0.1]),
    ]
    .map(|(degrees, scale, [dx, dy])| {
        let (sin, cos) = real::sin_cos(degrees * PI / 180.0);
        outline
            .iter()
            .map(|&(x, y)| {
                Point2::new(
                    dx + scale * (x * cos - y * sin),
                    dy + scale * (x * sin + y * cos),
                )
            })
            .collect()
    })
}

/// Integrate shoelace area times dz/dv. Three Gauss points integrate the
/// degree-five product exactly. The xy coordinates come directly from
/// quadratic Lagrange interpolation of the written vertices.
fn polygon_skin_volume(rings: &[Vec<Point2>; 3], middle: f64, pole_height: f64) -> f64 {
    let node = 0.5 * (3.0_f64 / 5.0).sqrt();
    [
        (0.5 - node, 5.0 / 18.0),
        (0.5, 4.0 / 9.0),
        (0.5 + node, 5.0 / 18.0),
    ]
    .into_iter()
    .map(|(v, weight)| {
        let l0 = (v - middle) * (v - 1.0) / middle;
        let l1 = v * (v - 1.0) / (middle * (middle - 1.0));
        let l2 = v * (v - middle) / (1.0 - middle);
        let point = |j| {
            let [a, b, c]: [Point2; 3] = rings.each_ref().map(|ring| ring[j]);
            a.coords * l0 + b.coords * l1 + c.coords * l2
        };
        let n = rings[0].len();
        let twice_area: f64 = (0..n)
            .map(|j| {
                let a = point(j);
                let b = point((j + 1) % n);
                a.x * b.y - a.y * b.x
            })
            .sum();
        let dz_dv = 2.0 * pole_height * (1.0 - 2.0 * v) + 12.0 * v;
        0.5 * twice_area * dz_dv * weight
    })
    .sum()
}

fn assert_full(m: &Model, body: Body) {
    let report = check(m, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

#[test]
fn explicit_parameters_reproduce_the_two_gym_polygon_skins() {
    const RECTANGLE: &[(f64, f64)] = &[(-3., -1.), (3., -1.), (3., 1.), (-3., 1.)];
    const TOOTH: &[(f64, f64)] = &[
        (-3., -2.),
        (-1., -2.),
        (-1., -3.),
        (1., -3.),
        (1., -2.),
        (3., -2.),
        (3., 2.),
        (0., 3.),
        (-3., 2.),
    ];
    // arris-gym ba2c8496, tests/fixtures/lofts/README.md §Three-section regressions.
    // Middle Bézier height, pinned Open CASCADE volume and independent chord volume.
    for (outline, pole_height, oracle_volume, chord_volume) in [
        (
            RECTANGLE,
            2.704_478_616_894,
            56.712_614_267_518_845,
            56.649_760_144_0,
        ),
        (
            TOOTH,
            2.668_281_312_02,
            137.205_823_711_347_48,
            137.110_626_694_3,
        ),
    ] {
        let rings = gym_rings(outline);
        let heights = [0.0, 2.0, 6.0];
        let sections = [0, 1, 2].map(|i| polygon(heights[i], &rings[i]));
        // Solve 2 = 2h·v(1−v) + 6v² for the middle parameter.
        let linear = 2.0_f64 * pole_height;
        let middle = 4.0 / (linear + (linear * linear + 8.0 * (6.0 - linear)).sqrt());
        let parameters = [0.0, middle, 1.0];
        let mut m = Model::default();
        let (body, provenance) =
            loft_with_section_parameters(&mut m, &sections, &parameters, &Control::NONE).unwrap();
        assert_full(&m, body);
        parts(&m, body, &provenance);
        let mut side_count = 0;
        for face in m.faces(body).unwrap() {
            let origins = provenance.origins(Face::forward(face.id));
            let [(Relation::Generated, Origin::Role(Role::Loft(path)))] = origins.as_slice() else {
                panic!("unexpected loft face origin: {origins:?}");
            };
            let SweepPart::Side {
                loop_index,
                segment,
            } = path.part
            else {
                continue;
            };
            assert_eq!((path.span, loop_index), (0, 0));
            side_count += 1;
            let surface = m.surface(m.face(face.id).unwrap().surface()).unwrap();
            assert_eq!(surface.kind(), SurfaceKind::Nurbs);
            let [u_range, _] = surface.domain();
            let ring = &rings[1];
            let a = ring[segment];
            let b = ring[(segment + 1) % ring.len()];
            for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let xy = a + (b - a) * f;
                let want = Point3::new(xy.x, xy.y, heights[1]);
                let got = surface.eval(u_range.lerp(f), middle).point;
                assert!((want - got).norm() < 1e-12, "{got:?} vs {want:?}");
            }
        }
        assert_eq!(side_count, outline.len());
        let independent = polygon_skin_volume(&rings, middle, pole_height);
        assert!((independent - oracle_volume).abs() < 1e-9);
        let got = mass_properties(&m, body).unwrap().volume;
        assert!((got - independent).abs() < 1e-9, "{got} vs {independent}");

        let mut repeated = Model::default();
        let (again, _) =
            loft_with_section_parameters(&mut repeated, &sections, &parameters, &Control::NONE)
                .unwrap();
        assert_eq!(
            dump_text(&m, body).unwrap(),
            dump_text(&repeated, again).unwrap()
        );

        let mut chord = Model::default();
        let (default, _) = smooth(&mut chord, &sections, false).unwrap();
        assert_full(&chord, default);
        let got = mass_properties(&chord, default).unwrap().volume;
        assert!((got - chord_volume).abs() < 1e-9, "{got} vs {chord_volume}");
    }
}

#[test]
fn translated_polygon_lofts_preserve_area_times_normal_travel() {
    let parameters_nine = [0., 0.10, 0.20, 0.35, 0.50, 0.61, 0.73, 0.88, 1.];
    let parameters_close = [0., 0.0001, 1.];
    // An area-12 rectangle translated in a straight line. The sideways
    // translation does not contribute to the volume.
    for parameters in [&parameters_nine[..], &parameters_close] {
        let sections: Vec<_> = parameters
            .iter()
            .map(|&v| {
                let vertices = [(-3., -1.), (3., -1.), (3., 1.), (-3., 1.)]
                    .map(|(x, y)| Point2::new(x + 2.0 * v, y - 3.0 * v));
                polygon(6.0 * v, &vertices)
            })
            .collect();
        let mut m = Model::default();
        let (body, _) =
            loft_with_section_parameters(&mut m, &sections, parameters, &Control::NONE).unwrap();
        assert_full(&m, body);
        let volume = mass_properties(&m, body).unwrap().volume;
        assert!((volume - 72.0).abs() < 1e-9, "{volume} vs 72");
    }
}

#[test]
fn explicit_parameter_refusals_name_the_bad_inputs() {
    let sections: Vec<_> = (0..10).map(|i| square(i as f64, 1.0)).collect();
    let mut m = Model::default();
    let before = native::to_bytes(&m).unwrap();
    let mut build = |count, parameters: &[f64]| {
        loft_with_section_parameters(&mut m, &sections[..count], parameters, &Control::NONE)
            .unwrap_err()
    };
    assert!(matches!(
        build(2, &[0., 1.]),
        OpError::Loft(LoftError::TooFewSections {
            given: 2,
            needed: 3
        })
    ));
    assert!(matches!(
        build(10, &[]),
        OpError::Loft(LoftError::TooManySections { given: 10, max: 9 })
    ));
    assert!(matches!(
        build(3, &[0., 1.]),
        OpError::Loft(LoftError::SectionParameters(LoftParameterError::Count {
            sections: 3,
            parameters: 2
        }))
    ));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            build(3, &[0., value, 1.]),
            OpError::Loft(LoftError::SectionParameters(LoftParameterError::NonFinite {
                index: 1, value: actual
            })) if actual.to_bits() == value.to_bits()
        ));
    }
    for (parameters, index, expected, value) in
        [([0.1, 0.5, 1.], 0, 0., 0.1), ([0., 0.5, 0.9], 2, 1., 0.9)]
    {
        assert!(matches!(
            build(3, &parameters),
            OpError::Loft(LoftError::SectionParameters(LoftParameterError::Endpoint {
                index: i, expected: e, value: v
            })) if (i, e, v) == (index, expected, value)
        ));
    }
    for second in [0.5, 0.25] {
        assert!(matches!(
            build(4, &[0., 0.5, second, 1.]),
            OpError::Loft(LoftError::SectionParameters(LoftParameterError::Order {
                index: 1, first: 0.5, second: actual
            })) if actual == second
        ));
    }
    // A close pair and a cluster of seven sections whose individual gaps
    // are much larger than the three-section case.
    for parameters in [
        &[0., 1e-12, 1.][..],
        &[0., 0.497, 0.498, 0.499, 0.5, 0.501, 0.502, 0.503, 1.],
    ] {
        assert!(matches!(
            build(parameters.len(), parameters),
            OpError::Loft(LoftError::SectionParameters(LoftParameterError::IllConditioned {
                index, first, second
            })) if first == parameters[index] && second == parameters[index + 1]
                && parameters.windows(2).all(|p| p[1] - p[0] >= second - first)
        ));
    }
    assert_eq!(native::to_bytes(&m).unwrap(), before);
}

#[test]
fn interrupted_explicit_lofts_restore_the_model() {
    let mut m = Model::default();
    let sections = [square(0., 1.), square(2., 2.), square(6., 1.)];
    let parameters = [0., 0.35, 1.];
    ruled(&mut m, &[square(10., 1.), square(11., 1.)], false).unwrap();
    let before = native::to_bytes(&m).unwrap();
    for (control, by, steps) in [
        (Control::poll(&|| true), Stop::Poll, 0),
        // Four skin and eight vertex ticks precede ring-curve insertion.
        (Control::budget(15), Stop::Budget, 15),
    ] {
        let err =
            loft_with_section_parameters(&mut m, &sections, &parameters, &control).unwrap_err();
        assert!(
            matches!(err, OpError::Interrupted(stop) if (stop.by, stop.steps) == (by, steps)),
            "{err}"
        );
        assert_eq!(native::to_bytes(&m).unwrap(), before);
    }
}

#[test]
fn two_sections_loft_smooth_as_they_loft_ruled() {
    let sections = [circle(0.0, 3.0), circle(4.0, 1.0)];
    let mut a = Model::default();
    let (ruled_body, _) = ruled(&mut a, &sections, false).unwrap();
    let mut b = Model::default();
    let (smooth_body, _) = smooth(&mut b, &sections, false).unwrap();
    assert_eq!(
        dump_text(&a, ruled_body).unwrap(),
        dump_text(&b, smooth_body).unwrap()
    );
}

#[test]
fn a_smooth_loft_through_more_sections_than_one_polynomial_takes_is_refused() {
    let tower: Vec<Profile> = (0..10)
        .map(|k| square(k as f64, 2.0 - 0.1 * k as f64))
        .collect();
    let mut m = Model::default();
    let err = smooth(&mut m, &tower, false).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::TooManySections { given: 10, max: 9 })
    ));
    // Closed, the first counts twice: nine sections are ten rows.
    let err = smooth(&mut m, &tower[..9], true).unwrap_err();
    assert!(matches!(
        err,
        OpError::Loft(LoftError::TooManySections { given: 10, max: 9 })
    ));
    // Ruled takes any number.
    assert!(ruled(&mut m, &tower, false).is_ok());
}

/// A rectangle, a circle of radius 0.8 turned `turn` about the axis and a
/// wider rectangle, a unit apart.
fn rect_circle_rect(half: [f64; 2], turn: f64) -> Vec<Profile> {
    let rectangle = |z: f64, w: f64, h: f64| Profile {
        plane: at(z),
        outer: ProfileLoop::Path {
            start: Point2::new(-w, -h),
            segments: vec![
                ProfileSegment::LineTo(Point2::new(w, -h)),
                ProfileSegment::LineTo(Point2::new(w, h)),
                ProfileSegment::LineTo(Point2::new(-w, h)),
                ProfileSegment::LineTo(Point2::new(-w, -h)),
            ],
        },
        holes: Vec::new(),
    };
    let ring = Profile {
        plane: Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::z(),
            Vec3::new(real::cos(turn), real::sin(turn), 0.0),
        )
        .unwrap(),
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius: 0.8,
        },
        holes: Vec::new(),
    };
    vec![
        rectangle(0.0, half[0], 0.8),
        ring,
        rectangle(2.0, half[1], 0.8),
    ]
}

/// S5 on a ruled loft's NURBS side faces: sections whose starts agree
/// give neighbours that meet along their shared edge only, clean at
/// `Full` with at most face pairs the intersector leaves undecided; the
/// same sections with the circle started at angle zero twist the
/// rulings across the axis, and two side faces cross away from every
/// edge they share — the finding is true, the solid folds (mesh slices of
/// it cross themselves at z 0.6 to 0.7).
#[test]
fn s5_holds_a_twisted_ruled_loft_to_its_fold_and_a_matched_one_clean() {
    let mut m = Model::default();
    let sections = rect_circle_rect([1.5, 2.25], real::atan2(-0.8, -1.5));
    let (body, _) = ruled(&mut m, &sections, false).unwrap();
    let report = check(&m, body, Level::Full);
    assert!(report.violations().is_empty(), "{report}");
    assert!(
        report
            .unchecked()
            .iter()
            .all(|u| matches!(u, Unchecked::FacePair { .. })),
        "{report}"
    );

    let mut m = Model::default();
    let sections = rect_circle_rect([1.934535465760151, 2.702202017311052], 0.0);
    let (body, _) = ruled(&mut m, &sections, false).unwrap();
    let report = check(&m, body, Level::Full);
    assert!(
        report
            .violations()
            .iter()
            .any(|v| matches!(v, Violation::FacesIntersect { .. })),
        "{report}"
    );
}
