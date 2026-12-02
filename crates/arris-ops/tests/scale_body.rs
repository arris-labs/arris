//! Closure and parameter maps of uniform body scale (ADR-0119).

use core::f64::consts::TAU;

use arris_check::{Level, check, lumps};
use arris_debug::testing::{REL, close_to, entities_of, fail};
use arris_debug::{corpus, fixtures, prop_shards};
use arris_geom::{Curve, Curve2, NurbsCurve2, Surface};
use arris_io::native;
use arris_math::{Axis, Isometry, Point3, RELATIVE_ROUNDING, UnitVec3, Vec2, Vec3, real};
use arris_ops::{
    Control, measure::mass_properties, primitive_cylinder, query::tight_bounds, scale_body,
    transform,
};
use arris_topo::builder::{
    Assembly, Builder, EdgeKey, EdgeSpec, FaceSpec, KeepGeometry, VertexSpec,
};
use arris_topo::entity::BodyKind;
use arris_topo::{Body, Edge, EntityId, Face, Model, Provenance, Relation, Shell};
use proptest::prelude::*;

fn full(m: &Model, body: Body) {
    let report = check(m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    // Only the checker's documented NURBS face-pair exemptions may remain.
    assert!(
        report.unchecked().iter().all(|row| match row {
            arris_check::Unchecked::FacePair { kinds, .. }
            | arris_check::Unchecked::ShellFacePair { kinds, .. } => {
                kinds.0 == arris_geom::SurfaceKind::Nurbs
                    || kinds.1 == arris_geom::SurfaceKind::Nurbs
            }
            arris_check::Unchecked::ShellNesting { .. } => false,
        }),
        "{report}"
    );
}

fn one_to_one(m: &Model, source: Body, image: Body, p: &Provenance) {
    let old = entities_of(m, source);
    let new = entities_of(m, image);
    assert!(old.is_disjoint(&new));
    assert_eq!(old.len(), new.len());
    assert_eq!(p.outputs(), new);
    assert_eq!(p.deleted().count(), 0);
    assert_eq!(p.origins_recorded().count(), old.len());
    for shape in old {
        let images = p.modified_from(shape);
        assert_eq!(images.len(), 1, "{shape}");
        assert_eq!(p.origins(images[0]), [(Relation::Modified, shape.into())]);
        assert!(p.generated_from(shape).is_empty());
    }
    let old_shells = m.shells(source).unwrap();
    let new_shells = m.shells(image).unwrap();
    assert_eq!(old_shells.len(), new_shells.len());
    for (&old, &new) in old_shells.iter().zip(&new_shells) {
        assert_eq!(old.orientation, new.orientation);
        assert_eq!(
            p.modified_from(Shell::forward(old.id).shape()),
            [Shell::forward(new.id).shape()]
        );
    }
}

fn chain(name: &str) -> corpus::Chain {
    corpus::chain(
        &fixtures::corpus_root().join("transform").join(name),
        "default",
    )
    .unwrap()
}

fn measure_power_laws(m: &Model, source: Body, image: Body, factor: f64) {
    let (a, b) = (
        mass_properties(m, source, &Control::NONE).unwrap(),
        mass_properties(m, image, &Control::NONE).unwrap(),
    );
    assert!(close_to(
        b.area,
        a.area * real::powi(factor, 2),
        b.area,
        REL
    ));
    assert!(close_to(
        b.volume,
        a.volume * real::powi(factor, 3),
        b.volume,
        REL
    ));
    assert!((b.centroid - a.centroid * factor).norm() <= m.precision().default_tolerance);
    let inertia = a.inertia * real::powi(factor, 5);
    assert!((b.inertia - inertia).amax() <= REL * inertia.amax());
}

/// Compare every coedge in world space at the corresponding parameter.
fn check_pcurve_images(m: &Model, source: Body, p: &Provenance, factor: f64) {
    for old in m.faces(source).unwrap() {
        let EntityId::Face(new) = p.modified_from(Face::forward(old.id).shape())[0].id else {
            unreachable!("the face image is a face");
        };
        let a = m.face(old.id).unwrap();
        let b = m.face(new).unwrap();
        let a_surface = m.surface(a.surface()).unwrap();
        let b_surface = m.surface(b.surface()).unwrap();
        assert_eq!(a_surface.kind(), b_surface.kind());
        assert_eq!(a.loops().len(), b.loops().len());
        let coedge_count = |face: &arris_topo::entity::Face| {
            face.loops()
                .iter()
                .map(|lp| lp.coedges().len())
                .sum::<usize>()
        };
        assert_eq!(coedge_count(a), coedge_count(b));
        for a_use in a.loops().iter().flat_map(|lp| lp.coedges()) {
            let EntityId::Edge(new_edge) =
                p.modified_from(Edge::forward(a_use.edge()).shape())[0].id
            else {
                unreachable!("the edge image is an edge");
            };
            // Copy assembly may change the first coedge of a loop.
            // Opposite orientations distinguish the two uses of a seam.
            let b_use = b
                .loops()
                .iter()
                .flat_map(|lp| lp.coedges())
                .find(|u| u.edge() == new_edge && u.orientation() == a_use.orientation())
                .unwrap_or_else(|| panic!("face {} has no image for {a_use:?}", old.id));
            let edge = m.edge(a_use.edge()).unwrap();
            let range = edge.range();
            let t_scale = match edge.curve().map(|(id, _)| m.curve(id).unwrap()) {
                Some(Curve::Line { .. }) => factor,
                _ => 1.0,
            };
            let a_curve = m.curve2(a_use.pcurve()).unwrap();
            let b_curve = m.curve2(b_use.pcurve()).unwrap();
            for t in range.samples(m.precision().check_samples) {
                let a_uv = a_curve.point(t);
                let b_uv = b_curve.point(t * t_scale);
                let a_point = a_surface.point(a_uv.x, a_uv.y);
                let b_point = b_surface.point(b_uv.x, b_uv.y);
                assert!(
                    (b_point - a_point * factor).norm() <= m.precision().default_tolerance,
                    "face {}, edge {}, parameter {t}: {a_point} -> {b_point}",
                    old.id,
                    a_use.edge(),
                );
            }
        }
    }
}

#[test]
fn scaled_solids_keep_shell_order_and_provenance_after_native_read_back() {
    for (name, scale_step, factor, lump_count, void_count) in [
        ("scale-cone-apex", "result", 0.5, 1, 0),
        ("scale-oblique-cylinder", "result", 1.5, 1, 0),
        ("scale-through-bore", "result", 0.5, 1, 0),
        ("scale-cavity", "result", 0.5, 1, 1),
        ("scale-disjoint-lumps", "result", 2.0, 2, 0),
        ("scale-boolean-tool", "scaled", 2.0, 1, 0),
        ("scale-lobed-knob", "result", 2.0, 1, 0),
        ("scale-nurbs-solid", "result", 0.5, 1, 0),
    ] {
        let chain = chain(name);
        let m = &chain.model;
        let scaled = &chain.steps[scale_step];
        let source = scaled.inputs[0];
        let image = scaled.body;
        one_to_one(m, source, image, &scaled.provenance);
        measure_power_laws(m, source, image, factor);
        check_pcurve_images(m, source, &scaled.provenance, factor);

        let read = native::from_bytes(&native::to_bytes(m).unwrap()).unwrap();
        let result = chain.result().unwrap();
        for body in std::collections::BTreeSet::from([source, image, result]) {
            full(&read, body);
            assert_eq!(
                m.shells(body).unwrap(),
                read.shells(body).unwrap(),
                "{name}"
            );
        }
        let new_lumps = lumps(&read, image).unwrap();
        assert_eq!(new_lumps.len(), lump_count, "{name}");
        assert_eq!(
            new_lumps.iter().map(|lump| lump.voids.len()).sum::<usize>(),
            void_count,
            "{name}"
        );
        measure_power_laws(&read, source, image, factor);
    }
}

#[test]
fn a_translated_box_scales_in_world_space_and_moves_as_an_independent_copy() {
    let chain = chain("scale-placed-box");
    let mut m = chain.model;
    let source = chain.steps["placed"].body;
    let image = chain.steps["result"].body;
    let rotation = arris_math::nalgebra::UnitQuaternion::from_axis_angle(
        &UnitVec3::new_normalize(Vec3::z()),
        TAU / 4.0,
    );
    let move_again = Isometry::new(rotation, Vec3::new(1.0, -2.0, 3.0));
    let (moved, _) = transform(&mut m, image, &move_again, &Control::NONE).unwrap();
    for (body, lo, hi, centre, area, volume) in [
        (
            source,
            [4.0, -5.0, -1.0],
            [6.0, -1.0, 5.0],
            [5.0, -3.0, 2.0],
            88.0,
            48.0,
        ),
        (
            image,
            [8.0, -10.0, -2.0],
            [12.0, -2.0, 10.0],
            [10.0, -6.0, 4.0],
            352.0,
            384.0,
        ),
        (
            moved,
            [3.0, 6.0, 1.0],
            [11.0, 10.0, 13.0],
            [7.0, 8.0, 7.0],
            352.0,
            384.0,
        ),
    ] {
        full(&m, body);
        let bounds = tight_bounds(&m, body.id.into(), &Control::NONE)
            .unwrap()
            .unwrap();
        let props = mass_properties(&m, body, &Control::NONE).unwrap();
        let eps = m.precision().default_tolerance;
        assert!((Point3::from(bounds.min) - Point3::from(lo)).norm() <= eps);
        assert!((Point3::from(bounds.max) - Point3::from(hi)).norm() <= eps);
        assert!((props.centroid - Point3::from(centre)).norm() <= eps);
        assert!(close_to(props.area, area, area, REL));
        assert!(close_to(props.volume, volume, volume, REL));
    }
}

fn finish(m: &mut Model, assembly: Assembly) -> Body {
    Builder::assemble(m, m.precision().default_tolerance, assembly)
        .unwrap()
        .0
        .finish(m, BodyKind::Solid)
        .unwrap()
        .body
}

// The cylindrical seam has two vertices. Offset those stored points by
// different distances from the unchanged curve endpoints and chart images.
fn cylinder_with_gaps(m: &mut Model, height: f64, gaps: [f64; 2]) -> Body {
    let body = primitive_cylinder(m, Axis::z_at(Point3::origin()), 2.0, height, &Control::NONE)
        .unwrap()
        .0;
    let (mut assembly, _) = Assembly::of_body(m, body, &mut KeepGeometry).unwrap();
    assert_eq!(assembly.vertices.len(), gaps.len());
    for (vertex, gap) in assembly.vertices.iter_mut().zip(gaps) {
        let VertexSpec::New { point, tolerance } = vertex else {
            unreachable!("the assembly copies vertices");
        };
        point.x += gap;
        *tolerance = gap * 1.25;
    }
    finish(m, assembly)
}

prop_shards! {
    /// Unequal endpoint gaps and their tolerances scale independently.
    /// Factor one copies the topology with its tolerances bit for bit.
    measured_gaps_and_tolerances_follow_the_factor
        [shard_0 shard_1 shard_2 shard_3]
        ((factor, height, gap)) = (0.25..4.0_f64, 1.0..8.0_f64, 2.0..8.0_f64) => {
            let mut m = Model::default();
            let gap = gap * m.precision().default_tolerance;
            let source = cylinder_with_gaps(&mut m, height, [gap, gap * 2.0]);
            full(&m, source);
            let roundoff = RELATIVE_ROUNDING * (height + 2.0 + 2.0 * gap);
            for factor in [1.0, factor] {
                let (image, p) = scale_body(&mut m, source, factor, &Control::NONE).map_err(fail)?;
                full(&m, image);
                one_to_one(&m, source, image, &p);
                measure_power_laws(&m, source, image, factor);
                for face in m.faces(source).unwrap() {
                    let EntityId::Face(new) = p.modified_from(Face::forward(face.id).shape())[0].id else {
                        unreachable!("the face image is a face");
                    };
                    let a = m.face(face.id).unwrap();
                    let b = m.face(new).unwrap();
                    if factor == 1.0 {
                        prop_assert_eq!(b.tolerance(), a.tolerance());
                    }
                }
                for edge in m.edges(source).unwrap() {
                    let a = m.edge(edge.id).unwrap();
                    let EntityId::Edge(new) = p.modified_from(Edge::forward(edge.id).shape())[0].id else {
                        unreachable!("the edge image is an edge");
                    };
                    let b = m.edge(new).unwrap();
                    let (a_curve, a_range) = a.curve().unwrap();
                    let (b_curve, b_range) = b.curve().unwrap();
                    let a_curve = m.curve(a_curve).unwrap();
                    let b_curve = m.curve(b_curve).unwrap();
                    for (av, bv, at, bt) in [
                        (a.start(), b.start(), a_range.lo(), b_range.lo()),
                        (a.end(), b.end(), a_range.hi(), b_range.hi()),
                    ] {
                        let av = m.vertex(av).unwrap();
                        let bv = m.vertex(bv).unwrap();
                        let a_gap = (a_curve.point(at) - av.point()).norm();
                        let b_gap = (b_curve.point(bt) - bv.point()).norm();
                        prop_assert!((a_gap - av.tolerance() / 1.25).abs() <= roundoff);
                        prop_assert!((b_gap - factor * a_gap).abs() <= factor * roundoff);
                        if factor == 1.0 {
                            prop_assert_eq!(av, bv);
                            prop_assert_eq!(a.tolerance(), b.tolerance());
                        } else {
                            let allowance = factor * roundoff;
                            prop_assert!(bv.tolerance() >= factor * av.tolerance());
                            prop_assert!(bv.tolerance() <= factor * av.tolerance() + allowance);
                        }
                    }
                }
            }
            Ok(())
        }
}

// A quadratic rational Bézier can describe the same affine function as
// a line: multiply its linear numerator and constant denominator by a
// linear weight function. Join two such spans at an interior knot.
fn rational_line(curve: &Curve2, range: arris_math::Interval, weight: f64) -> NurbsCurve2 {
    let (lo, mid, hi) = (range.lo(), range.lerp(0.375), range.hi());
    let (a, b, c) = (curve.point(lo), curve.point(mid), curve.point(hi));
    NurbsCurve2::new(
        2,
        vec![lo, lo, lo, mid, mid, hi, hi, hi],
        vec![
            a,
            a + (b - a) * (1.0 / (1.0 + weight)),
            b,
            b + (c - b) * (weight / (1.0 + weight)),
            c,
        ],
        vec![1.0, (1.0 + weight) / 2.0, weight, (1.0 + weight) / 2.0, 1.0],
    )
    .unwrap()
}

fn cylinder_on_translated_chart(m: &mut Model, turns: i32, weight: f64) -> Body {
    let base = Point3::new(0.0, 0.0, 3.0);
    let source = primitive_cylinder(m, Axis::z_at(base), 2.0, 4.0, &Control::NONE)
        .unwrap()
        .0;
    let (mut assembly, _) = Assembly::of_body(m, source, &mut KeepGeometry).unwrap();
    for spec in assembly.shells.iter_mut().flatten() {
        let FaceSpec::New { surface, loops, .. } = spec else {
            unreachable!("the assembly copies faces");
        };
        if !matches!(m.surface(*surface).unwrap(), Surface::Cylinder { .. }) {
            continue;
        }
        for u in loops.iter_mut().flatten() {
            let EdgeKey::New(i) = u.edge else {
                unreachable!("the assembly copies edges");
            };
            let EdgeSpec::New {
                geometry: arris_topo::entity::EdgeGeometry::Curve { curve, range },
                ..
            } = assembly.edges[i]
            else {
                unreachable!("this cylinder has a curve on every edge");
            };
            let moved = m
                .curve2(u.pcurve)
                .unwrap()
                .translated(Vec2::new(TAU * f64::from(turns), 0.0));
            let moved = if matches!(m.curve(curve).unwrap(), Curve::Line { .. }) {
                Curve2::Nurbs(rational_line(&moved, range, weight))
            } else {
                moved
            };
            u.pcurve = m.add_curve2(moved);
        }
    }
    finish(m, assembly)
}

prop_shards! {
    /// Keep the unreduced angular chart of each seam use and its rational
    /// weights, scaling only the axial coordinate and the line parameter.
    rational_seam_uses_keep_weights_and_their_periodic_translate
        [shard_0 shard_1 shard_2 shard_3]
        ((factor, turns, weight)) = (0.25..4.0_f64, -3..=3_i32, 1.25..3.0_f64) => {
            let mut m = Model::default();
            let source = cylinder_on_translated_chart(&mut m, turns, weight);
            full(&m, source);
            let (image, p) = scale_body(&mut m, source, factor, &Control::NONE).map_err(fail)?;
            full(&m, image);
            check_pcurve_images(&m, source, &p, factor);
            let wall = [source, image].map(|body| {
                m.faces(body).unwrap().into_iter().find_map(|f| {
                    let face = m.face(f.id).unwrap();
                    matches!(m.surface(face.surface()).unwrap(), Surface::Cylinder { .. }).then_some(face)
                }).unwrap()
            });
            let rational_uses = |face: &arris_topo::entity::Face| {
                face.loops().iter().flat_map(|lp| lp.coedges()).filter_map(|u| {
                    match m.curve2(u.pcurve()).unwrap() {
                        Curve2::Nurbs(c) => Some(c),
                        _ => None,
                    }
                }).collect::<Vec<_>>()
            };
            let [a, b] = wall.map(rational_uses);
            prop_assert_eq!(a.len(), 2);
            prop_assert_eq!(b.len(), 2);
            let roundoff = RELATIVE_ROUNDING * TAU * f64::from(turns.abs() + 1);
            let u = a.iter().map(|curve| curve.control_points()[0].x).collect::<Vec<_>>();
            prop_assert!(((u[1] - u[0]).abs() - TAU).abs() <= roundoff);
            prop_assert!((u[0].min(u[1]) - TAU * f64::from(turns)).abs() <= roundoff);
            for (a, b) in a.into_iter().zip(b) {
                prop_assert_eq!(b.degree(), a.degree());
                prop_assert_eq!(b.weights(), a.weights());
                let knots = a.knots().iter().map(|k| factor * k).collect::<Vec<_>>();
                prop_assert_eq!(b.knots(), knots.as_slice());
                for (a, b) in a.control_points().iter().zip(b.control_points()) {
                    prop_assert_eq!(b.x, a.x);
                    prop_assert_eq!(b.y, a.y * factor);
                }
            }
            Ok(())
        }
}
