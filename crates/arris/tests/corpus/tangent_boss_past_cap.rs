use std::sync::atomic::{AtomicU64, Ordering};

use arris_check::{Level, check};
use arris_debug::prop::tangent::{BarBosses, Boss};
use arris_debug::{corpus, fixtures};
use arris_geom::{Curve, Surface};
use arris_io::native;
use arris_math::{
    Isometry, Point3, RELATIVE_ROUNDING, Stop, Vec3,
    nalgebra::{Quaternion, UnitQuaternion},
    real,
};
use arris_ops::{
    BooleanReason, Control, OpError, Reason,
    boolean::{Interferences, SectionEdge, interferences},
    common, cut, fuse,
    measure::mass_properties,
};
use arris_topo::{Model, provenance::audit};

use super::cad_recode_edge_vertex_contact::translate_cylinder_charts;
use super::tangent_boss_corner::{assert_volume, checked_fuse};

pub(super) fn past_cap(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut input = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = input.operands().unwrap();
    let paves = interferences(&input.model, bar, boss, &Control::NONE).unwrap();
    let contact = &paves.contacts[0];
    let end = paves.pairs[contact.pair].a;
    let wall = paves.pairs[contact.pair].b;
    let arc = paves
        .curves
        .iter()
        .find(|c| paves.pairs[c.pair].b == wall && matches!(c.curve, Curve::Circle { .. }))
        .expect("the bar cap cuts the cylinder in a circle");
    let cap = paves.pairs[arc.pair].a;
    let [long, short] = arc.edges.as_slice() else {
        panic!("expected both interior cap sections:\n{paves}");
    };
    let long = &paves.sections[*long];
    let short = &paves.sections[*short];
    assert_section_floor(&input.model, &paves, short);
    let near = short.start;
    let seam = short.end;
    assert_eq!(long.start, seam);
    assert_eq!(short.range.hi(), std::f64::consts::TAU);
    assert!(short.range.length() < 0.001);
    assert!(
        paves.sections.iter().any(|s| {
            s.end == near && matches!(paves.curves[s.curve].curve, Curve::Line { .. })
        })
    );
    let corner_point = Point3::new(2.0, -1.0, 1.0);
    let gap = (paves.vertices[near].point - corner_point).norm();
    assert!(gap > input.model.precision().default_tolerance);
    assert!(gap / 3.0 < input.model.precision().parametric_tolerance);

    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    assert_eq!(
        interferences(&input.model, bar, boss, &Control::poll(&count)).unwrap(),
        paves
    );
    let at = ticks.load(Ordering::Relaxed);
    let stop = AtomicU64::new(0);
    let poll = || stop.fetch_add(1, Ordering::Relaxed) >= at;
    let before = native::to_bytes(&input.model).unwrap();
    for (control, cause) in [
        (Control::budget(at), Stop::Budget),
        (Control::poll(&poll), Stop::Poll),
    ] {
        let Err(OpError::Interrupted(interrupted)) = fuse(&mut input.model, bar, boss, &control)
        else {
            panic!("expected interruption before resolving the narrow cap");
        };
        assert_eq!((interrupted.by, interrupted.steps), (cause, at));
        assert_eq!(native::to_bytes(&input.model).unwrap(), before);
    }

    let (solid, back) = checked_fuse(&mut input.model, bar, boss);
    let props = mass_properties(&back, solid, &Control::NONE).unwrap();
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let volume = expected.volume.unwrap();
    let area = expected.area.unwrap();
    let centroid = Point3::from(expected.centroid.unwrap());
    let tolerance = &fixture.recipe.tolerances;
    let close = arris_debug::testing::close_to;
    assert!(close(props.volume, volume, volume, tolerance.volume_rel));
    assert!(close(props.area, area, area, tolerance.area_rel));
    assert!((props.centroid - centroid).norm() <= tolerance.centroid_abs);
    let end_surface = back.face(end).unwrap().surface();
    let cap_surface = back.face(cap).unwrap().surface();
    let wall_surface = back.face(wall).unwrap().surface();
    let faces = back.faces(solid).unwrap();
    for surface in [end_surface, cap_surface] {
        assert_eq!(
            faces
                .iter()
                .filter(|f| back.face(f.id).unwrap().surface() == surface)
                .count(),
            1
        );
    }
    let [end, wall] = [end_surface, wall_surface].map(|surface| {
        faces
            .iter()
            .find(|f| back.face(f.id).unwrap().surface() == surface)
            .unwrap()
            .id
    });
    let trim = back.face(end).unwrap().loops()[0]
        .coedges()
        .iter()
        .find(|use_| {
            back.edge_uses(use_.edge())
                .unwrap()
                .iter()
                .any(|u| u.face == wall)
        })
        .expect("the planar end trim has the twin on the wall");
    let edge = back.edge(trim.edge()).unwrap();
    let (curve, range) = edge.curve().unwrap();
    assert!(matches!(back.curve(curve).unwrap(), Curve::Line { .. }));
    assert!(edge.tolerance() >= gap);
    let twin = back
        .edge_uses(trim.edge())
        .unwrap()
        .iter()
        .find(|u| u.face == wall)
        .unwrap();
    let use_ = &back.face(wall).unwrap().loops()[twin.loop_index].coedges()[twin.coedge_index];
    assert_eq!(use_.orientation(), trim.orientation().flipped());
    let pc = back.curve2(use_.pcurve()).unwrap();
    let near_uv = short.pcurves[1].point(short.range.lo());
    let seam_uv = short.pcurves[1].point(short.range.hi());
    let ends = [pc.point(range.lo()), pc.point(range.hi())];
    assert!(ends.contains(&near_uv) && ends.contains(&seam_uv));
    assert!(
        [edge.start(), edge.end()]
            .into_iter()
            .any(|v| back.vertex(v).unwrap().point() == corner_point)
    );

    let shared = 16.0 + 1.5 * std::f64::consts::PI - volume;
    for ((body, history), exact) in [
        (
            common(&mut input.model, bar, boss, &Control::NONE).unwrap(),
            shared,
        ),
        (
            cut(&mut input.model, boss, bar, &Control::NONE).unwrap(),
            volume - 16.0,
        ),
    ] {
        let report = check(&input.model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        audit(&input.model, &[bar, boss], body, &history).unwrap();
        assert_volume(&input.model, body, exact);
    }
    let exact = native::to_bytes(&input.model).unwrap();
    assert!(matches!(
        cut(&mut input.model, bar, boss, &Control::NONE),
        Err(OpError::Degenerate {
            reason: Reason::Boolean(BooleanReason::TangentContact),
            ..
        })
    ));
    assert_eq!(native::to_bytes(&input.model).unwrap(), exact);

    let recharted = translate_cylinder_charts(&mut input.model, boss);
    let mut recipe = fixture.recipe;
    let mut loose_recipe = recipe.clone();
    loose_recipe.precision.default_tolerance *= 1.125;
    let loose = corpus::inputs_for_step(name, &loose_recipe, &loose_recipe.result).unwrap();
    let (loose_bar, loose_boss) = loose.operands().unwrap();
    let (loose_bar, _) = input.model.import(&loose.model, loose_bar).unwrap();
    let (loose_boss, _) = input.model.import(&loose.model, loose_boss).unwrap();
    for (a, b) in [
        (boss, bar),
        (bar, recharted),
        (loose_bar, boss),
        (bar, loose_boss),
    ] {
        let (s, read) = checked_fuse(&mut input.model, a, b);
        assert_volume(&read, s, volume);
    }

    // Bracket the cap's mean width independently of positional tolerance.
    recipe.precision.parametric_tolerance = 4.2e-8;
    let mut inputs = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
    let (a, b) = inputs.operands().unwrap();
    let (s, read) = checked_fuse(&mut inputs.model, a, b);
    assert_eq!(read.faces(s).unwrap().len(), 9);
    assert_volume(&read, s, volume);

    recipe.precision.max_tolerance = 1.2e-7;
    let mut inputs = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
    let (a, b) = inputs.operands().unwrap();
    let before = native::to_bytes(&inputs.model).unwrap();
    assert!(matches!(
        fuse(&mut inputs.model, a, b, &Control::NONE),
        Err(OpError::Tolerance { wanted, .. }) if wanted >= gap
    ));
    assert_eq!(native::to_bytes(&inputs.model).unwrap(), before);
}

pub(super) fn resolved(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut input = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = input.operands().unwrap();
    let paves = interferences(&input.model, bar, boss, &Control::NONE).unwrap();
    let (solid, back) = checked_fuse(&mut input.model, bar, boss);
    let face_count = back.faces(solid).unwrap().len();
    let arc = paves.sections.iter().find(|s| {
        matches!(paves.curves[s.curve].curve, Curve::Circle { .. }) && s.range.length() < 0.01
    });
    if name.ends_with("clearance") {
        let arc = arc.expect("the resolved short circle splits the cap");
        assert_section_floor(&input.model, &paves, arc);
        assert_eq!(face_count, 10);
        assert!(back.closure(solid).unwrap().edges.iter().any(|&id| {
            let e = back.edge(id).unwrap();
            e.range() == arc.range
                && e.curve()
                    .is_some_and(|(curve, _)| matches!(back.curve(curve), Ok(Curve::Circle { .. })))
        }));
    } else {
        assert!(arc.is_none() && paves.contacts.is_empty(), "{paves}");
        let circle = paves
            .curves
            .iter()
            .find(|c| matches!(c.curve, Curve::Circle { .. }))
            .unwrap();
        assert_eq!(circle.paves.len(), 2, "{paves}");
        assert!(back.faces(solid).unwrap().into_iter().any(|f| {
            matches!(
                back.surface(back.face(f.id).unwrap().surface()),
                Ok(Surface::Cylinder { .. })
            )
        }));
    }
}

fn assert_section_floor(model: &Model, paves: &Interferences, section: &SectionEdge) {
    let arc = &paves.curves[section.curve];
    let pair = &paves.pairs[arc.pair];
    let samples = section
        .range
        .samples(model.precision().check_samples.max(2));
    for (face, pc) in [pair.a, pair.b].into_iter().zip(&section.pcurves) {
        let face = model.face(face).unwrap();
        let surface = model.surface(face.surface()).unwrap();
        assert!(section.tolerance >= face.tolerance());
        for &t in &samples {
            let uv = pc.point(t);
            let spatial = arc.curve.point(t);
            let image = surface.point(uv.x, uv.y);
            let roundoff = RELATIVE_ROUNDING * spatial.coords.norm().max(image.coords.norm());
            assert!(section.tolerance >= (spatial - image).norm() + roundoff);
        }
    }
    for v in [section.start, section.end] {
        assert!(paves.vertices[v].tolerance >= section.tolerance);
    }
}

/// At an interior tangent point the short block and the long arc meet
/// in the same cylinder chart. The cutoff for using the planar end trim
/// is independent of the amount by which the wall chart is translated.
#[test]
fn boolean_fuse_tangent_boss_second_union_cap_clearance() {
    let name = "boolean/fuse-tangent-boss-second-union-reduced";
    let dir = fixtures::corpus_root().join(name);
    let mut recipe = fixtures::load(&dir).unwrap().recipe;
    for (clearance, across, rechart, collapsed) in [
        (8.0e-8, -0.9993, false, false),
        (8.0e-8, -0.9993, true, false),
        (8.3e-8, -0.9993, false, true),
        (8.3e-8, -0.9993, true, true),
        (1.0e-7, -0.999, false, false),
    ] {
        recipe.precision.parametric_tolerance = clearance;
        recipe.params.insert("across".into(), across);
        let mut inputs = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
        let (bar, mut boss) = inputs.operands().unwrap();
        if rechart {
            boss = translate_cylinder_charts(&mut inputs.model, boss);
        }
        let paves = interferences(&inputs.model, bar, boss, &Control::NONE).unwrap();
        let circle = paves
            .curves
            .iter()
            .find(|c| matches!(c.curve, Curve::Circle { .. }))
            .unwrap();
        let [_, tangent, near, _] = circle.paves.as_slice() else {
            panic!("expected separate seam, tangency and both side crossings:\n{paves}");
        };
        let [long, short, _] = circle.edges.as_slice() else {
            panic!("expected all three interior blocks:\n{paves}");
        };
        let long = &paves.sections[*long];
        let short = &paves.sections[*short];
        let circle_pair = &paves.pairs[circle.pair];
        let wall_at_contact = short.pcurves[1].point(short.range.lo());
        assert_eq!(
            (long.end, short.start, short.end),
            (tangent.vertex, tangent.vertex, near.vertex)
        );
        assert!((wall_at_contact - long.pcurves[1].point(long.range.hi())).norm() < 1e-12);
        if rechart {
            assert!(wall_at_contact.x > std::f64::consts::TAU);
        }
        assert_section_floor(&inputs.model, &paves, short);

        let (result, read) = checked_fuse(&mut inputs.model, bar, boss);
        let faces = read.faces(result).unwrap();
        assert_eq!(faces.len(), if collapsed { 9 } else { 10 });
        let output_on = |input_face| {
            let surface = read.face(input_face).unwrap().surface();
            faces
                .iter()
                .find(|f| read.face(f.id).unwrap().surface() == surface)
                .unwrap()
                .id
        };
        let wall = output_on(circle_pair.b);
        let end = output_on(paves.pairs[paves.contacts[0].pair].a);
        let end_trim_supplies_wall = read.face(end).unwrap().loops()[0]
            .coedges()
            .iter()
            .any(|c| {
                read.edge_uses(c.edge())
                    .unwrap()
                    .iter()
                    .any(|u| u.face == wall)
            });
        assert_eq!(end_trim_supplies_wall, collapsed);

        let offset = 1.0 + across;
        let overlap =
            std::f64::consts::PI - real::acos(offset) + offset * (1.0 - offset * offset).sqrt();
        assert_volume(&read, result, 16.0 + 2.0 * std::f64::consts::PI - overlap);
    }
}

/// Common and cut use the exact circular section with its interior tangency.
#[test]
fn boolean_fuse_tangent_boss_second_union_exact_section() {
    let dir = fixtures::corpus_root().join("boolean/fuse-tangent-boss-second-union-reduced");
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = inputs.operands().unwrap();
    let model = &mut inputs.model;
    let disk = std::f64::consts::PI;
    let offset = 0.0007_f64;
    let overlap = disk - real::acos(offset) + offset * (1.0 - offset * offset).sqrt();
    for ((body, history), volume) in [
        (common(model, bar, boss, &Control::NONE).unwrap(), overlap),
        (
            cut(model, boss, bar, &Control::NONE).unwrap(),
            2.0 * disk - overlap,
        ),
    ] {
        let report = check(model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        audit(model, &[bar, boss], body, &history).unwrap();
        assert_volume(model, body, volume);
    }
    let before = native::to_bytes(model).unwrap();
    assert!(matches!(
        cut(model, bar, boss, &Control::NONE),
        Err(OpError::Degenerate {
            reason: Reason::Boolean(BooleanReason::TangentContact),
            ..
        })
    ));
    assert_eq!(native::to_bytes(model).unwrap(), before);
}

/// The saved noncoplanar draws from Nightly chunks 107, 311 and 592.
#[test]
fn boolean_fuse_tangent_boss_past_bar_cap_historical() {
    for (chunk, bar, boss, xyzw, translation, second) in [
        (
            107,
            [13.250226942863206, 1.752762455083332, 0.9765045266804228],
            [1.0, -1.7523142470757525, 2.69338122076439],
            [
                0.1692134324013256,
                0.9133792679219128,
                -0.3044057135310297,
                0.21081339804447313,
            ],
            [-91.2170556641115, -68.57702290667876, 24.460799581170534],
            false,
        ),
        (
            311,
            [13.856391928196787, 3.9922528544954856, 1.236050161334784],
            [1.789183272694106, 3.9913427368283503, 1.4553580859259614],
            [
                -0.0004314104383459331,
                -0.754665989529017,
                0.13802002559621462,
                -0.6414277283277077,
            ],
            [-22.29527893343243, 98.44496806613016, -71.48662658947039],
            true,
        ),
        (
            592,
            [7.6363279076331425, 1.6908095722043637, 1.4542436509748782],
            [2.7273242693714086, 1.6897123241935061, 2.894220383701024],
            [
                0.1355128978346136,
                -0.4237873912600571,
                -0.8576373019908425,
                0.2578735344375788,
            ],
            [1.7331942298026637, -24.116306071005184, 91.37499493076668],
            true,
        ),
    ] {
        let [half_length, half_width, half_thickness] = bar;
        let [radius, across, height] = boss;
        let [x, y, z, w] = xyzw;
        let first = Boss {
            radius,
            across,
            z: (0.0, height),
        };
        let case = BarBosses {
            half_length,
            half_width,
            half_thickness,
            first,
            second: second.then_some(Boss {
                radius: 1.0,
                across: 0.0,
                z: (0.0, 0.5),
            }),
            pose: Isometry::new(
                UnitQuaternion::new_unchecked(Quaternion::new(w, x, y, z)),
                Vec3::from(translation),
            ),
        };
        let mut model = Model::default();
        let (bar, bosses) = case.build(&mut model).unwrap();
        let (boss_volume, shared) = case.boss_volumes(&first);
        let first_volume = case.bar_volume() + boss_volume - shared;
        eprintln!("saved tangent boss chunk {chunk}");
        let (solid, back) = checked_fuse(&mut model, bar, bosses[0]);
        assert_volume(&back, solid, first_volume);
    }
}
