use std::collections::BTreeSet;

use arris::Control;
use arris::check::{Level, check, lumps};
use arris::geom::{Curve, Surface};
use arris::io::step;
use arris::math::{Isometry, Point3, UnitVec3, Vec3, nalgebra::UnitQuaternion};
use arris::ops::query::{Interference, interference, tight_bounds};
use arris::topo::euler::EulerLine;
use arris::topo::{EntityId, Model, Orientation, Origin, Relation, Shape};
use arris_debug::{corpus, fixtures};

/// Run the public overlap query the sketch uses before its cut. The reference
/// volumes are Open CASCADE's common of the extended tool and target. The
/// bounds are from the CAD-Recode cut prefix before STEP export.
pub(super) fn run(name: &str, common_volume: f64, bounds: [[f64; 3]; 2]) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let tolerance = fixture.recipe.tolerances;
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (target, tool) = inputs.operands().unwrap();
    for operand in [target, tool] {
        let report = check(&inputs.model, operand, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }
    let found = interference(&inputs.model, target, tool, &Control::NONE);
    let Ok(Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    }) = found
    else {
        panic!("{name} interference: expected partial overlap, got {found:?}");
    };
    assert!((volume - common_volume).abs() <= common_volume * tolerance.volume_rel);

    corpus::run(&dir, "default").unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    bounds_and_step(&fixture, &chain, bounds);
}

/// Check the two copies of each ruling against its audited coordinates,
/// including their incident piece orientations, endpoints and origins.
pub(super) fn tangent_lumps(
    name: &str,
    rulings: [[[f64; 3]; 2]; 2],
    bounds: [[f64; 3]; 2],
    seam_contact: Option<usize>,
) {
    tangent_lumps_in_variant(name, "default", rulings, bounds, seam_contact);
}

fn tangent_lumps_in_variant(
    name: &str,
    variant: &str,
    rulings: [[[f64; 3]; 2]; 2],
    bounds: [[f64; 3]; 2],
    seam_contact: Option<usize>,
) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    corpus::run(&dir, variant).unwrap();
    let chain = corpus::chain(&dir, variant).unwrap();
    let result = chain.result().unwrap();
    let model = &chain.model;
    let target = chain.steps["target"].body;
    let tool = chain.steps["tool"].body;
    for operand in [target, tool, result] {
        let report = check(model, operand, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    }
    let target_faces = model.closure(target).unwrap().faces;
    let tool_topology = model.closure(tool).unwrap();
    let provenance = &chain.steps["result"].provenance;
    let lump_list = lumps(model, result).unwrap();
    assert_eq!(lump_list.len(), 2);
    let ruling_points = rulings.map(|ends| ends.map(Point3::from));
    let tolerance = fixture.recipe.tolerances.probe;
    let mut contact_edges = BTreeSet::new();
    let mut contact_vertices = BTreeSet::new();
    for lump in lump_list {
        assert!(lump.voids.is_empty());
        let shell = model.shell(lump.outer.id).unwrap();
        for (k, [a, b]) in ruling_points.into_iter().enumerate() {
            let mut uses = Vec::new();
            for face in shell.faces() {
                let geometry = model.face(face.id).unwrap();
                for coedge in geometry.loops().iter().flat_map(|l| l.coedges()) {
                    let edge = model.edge(coedge.edge()).unwrap();
                    let [x, y] =
                        [edge.start(), edge.end()].map(|v| model.vertex(v).unwrap().point());
                    let near = |x: Point3, y: Point3| (x - y).norm() <= tolerance;
                    if (near(x, a) && near(y, b)) || (near(x, b) && near(y, a)) {
                        uses.push((face, coedge, edge));
                    }
                }
            }
            let [(f, u, edge), (g, v, _)] = uses.as_slice() else {
                panic!(
                    "{name}: ruling {k} has {} coedges in {}",
                    uses.len(),
                    lump.outer.id
                );
            };
            assert_eq!(u.edge(), v.edge());
            assert_ne!(
                f.orientation.compose(u.orientation()),
                g.orientation.compose(v.orientation())
            );
            let kind = |face| {
                let surface = model.face(face).unwrap().surface();
                model.surface(surface).unwrap()
            };
            let (plane, cylinder) = if matches!(kind(f.id), Surface::Plane { .. }) {
                (f.id, g.id)
            } else {
                (g.id, f.id)
            };
            assert!(matches!(kind(plane), Surface::Plane { .. }));
            assert!(matches!(kind(cylinder), Surface::Cylinder { .. }));
            let face_origin = |output, relation| {
                let origins = provenance.origins(Shape::new(output, Orientation::Forward));
                let [(actual, Origin::Entity(origin))] = origins.as_slice() else {
                    panic!("{name}: ruling {k} incident face origins are {origins:?}");
                };
                assert_eq!(*actual, relation);
                let EntityId::Face(id) = origin.id else {
                    panic!("{name}: ruling {k} incident face origin is {origin:?}");
                };
                id
            };
            let plane = face_origin(plane, Relation::Modified);
            let cylinder = face_origin(cylinder, Relation::Generated);
            assert!(target_faces.contains(&plane));
            assert!(tool_topology.faces.contains(&cylinder));
            let (curve, _) = edge.curve().unwrap();
            assert!(matches!(model.curve(curve).unwrap(), Curve::Line { .. }));
            assert!(contact_edges.insert(u.edge()));
            assert!(contact_vertices.insert(edge.start()));
            assert!(contact_vertices.insert(edge.end()));
            let origins = provenance.origins(Shape::new(u.edge(), Orientation::Forward));
            if seam_contact == Some(k) {
                let [(Relation::Generated, Origin::Entity(origin))] = origins.as_slice() else {
                    panic!("{name}: seam origins are {origins:?}");
                };
                let EntityId::Edge(id) = origin.id else {
                    panic!("{name}: seam origin is {origin:?}");
                };
                assert!(tool_topology.edges.contains(&id));
                assert_eq!(model.edge_uses(id).unwrap().len(), 2);
                assert!(
                    model
                        .edge_uses(id)
                        .unwrap()
                        .iter()
                        .all(|u| u.face == cylinder)
                );
            } else {
                for face in [plane, cylinder] {
                    assert!(origins.contains(&(
                        Relation::Generated,
                        Shape::new(face, Orientation::Forward).into()
                    )));
                }
                assert_eq!(origins.len(), 2);
            }
        }
    }
    assert_eq!(contact_edges.len(), 4);
    assert_eq!(contact_vertices.len(), 8);
    bounds_and_step(&fixture, &chain, bounds);
}

pub(super) fn assert_posed_tangent_lumps(name: &str) {
    for (variant, shift) in [("rotation-only", 0.0), ("default", 35.0)] {
        let pose = bore_pose(shift);
        let apply = |p| <[f64; 3]>::from(pose.apply(Point3::from(p)).coords);
        let rulings = [-1.0, 1.0].map(|x| [apply([x, 0.0, 0.0]), apply([x, 0.0, 2.0])]);
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for x in [-1.0, 1.0] {
            for y in [-3.0, 3.0] {
                for z in [0.0, 2.0] {
                    for (axis, coordinate) in apply([x, y, z]).into_iter().enumerate() {
                        min[axis] = min[axis].min(coordinate);
                        max[axis] = max[axis].max(coordinate);
                    }
                }
            }
        }
        tangent_lumps_in_variant(name, variant, rulings, [min, max], Some(1));
    }
}

fn bore_pose(shift: f64) -> Isometry {
    let rotation = UnitQuaternion::from_axis_angle(
        &UnitVec3::new_normalize(Vec3::new(1.0, 1.0, 1.0)),
        std::f64::consts::FRAC_PI_4,
    );
    Isometry::new(rotation, Vec3::repeat(shift))
}

fn bounds_and_step(fixture: &fixtures::Fixture, chain: &corpus::Chain, bounds: [[f64; 3]; 2]) {
    let result = chain.result().unwrap();
    let actual = tight_bounds(&chain.model, result.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let [min, max] = bounds;
    let tolerance = fixture.recipe.tolerances.probe;
    for (axis, (min, max)) in min.into_iter().zip(max).enumerate() {
        assert!((actual.min[axis] - min).abs() <= tolerance);
        assert!((actual.max[axis] - max).abs() <= tolerance);
    }
    let text = step::write(&chain.model, &[result]).unwrap();
    let expected = &fixture.expected.results[&chain.variant];
    corpus::read_back_stage(fixture, &chain.variant, &text, expected).unwrap();
    let mut imported = Model::default();
    let options = step::ReadOptions {
        heal: step::Heal::Off,
        ..Default::default()
    };
    let read = step::read(&mut imported, &text, &options, &Control::NONE).unwrap();
    let mut counts = EulerLine::new(0, 0, 0, 0, 0);
    for solid in &read.solids {
        let body = solid.result.as_ref().unwrap().body;
        let back = check(&imported, body, Level::Full);
        assert!(back.is_ok() && back.unchecked().is_empty(), "{back}");
        let line = back.euler().unwrap();
        counts = EulerLine::new(
            counts.vertices + line.vertices,
            counts.edges + line.edges,
            counts.faces + line.faces,
            counts.loops + line.loops,
            counts.shells + line.shells,
        );
    }
    assert_eq!(
        lumps(&chain.model, result).unwrap().len(),
        expected.counts.solids
    );
    assert_eq!(read.solids.len(), expected.counts.solids);
    assert_eq!(
        Some(counts),
        check(&chain.model, result, Level::Full).euler()
    );
}

pub(super) fn assert_signed_offsets(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let bounds = [[-5.0, -4.0, 0.0], [5.0, 4.0, 5.0]];
    for (variant, genus) in [("default", 1), ("outboard", 0)] {
        corpus::run(&dir, variant).unwrap();
        let chain = corpus::chain(&dir, variant).unwrap();
        let body = chain.result().unwrap();
        for operand in [chain.steps["plate"].body, chain.steps["bore"].body] {
            let report = check(&chain.model, operand, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        }
        assert_eq!(lumps(&chain.model, body).unwrap().len(), 1);
        let report = check(&chain.model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        assert_eq!(report.euler().unwrap().genus, genus);
        bounds_and_step(&fixture, &chain, bounds);
    }
}

#[test]
fn sketch_left_edge_cut_contact_band() {
    use arris::io::native;
    use arris::math::Axis;
    use arris::ops::boolean::interferences;
    use arris::ops::{
        BooleanReason, OpError, Reason, cut, primitive_box, primitive_cylinder, transform,
    };

    let mut base = Model::default();
    let (plate, _) = primitive_box(
        &mut base,
        Point3::new(-1.0, -3.0, 0.0),
        Point3::new(1.0, 3.0, 2.0),
        &Control::NONE,
    )
    .unwrap();
    let tolerance = base.precision().default_tolerance;
    let controls = [
        (0.0, Some(2)),
        (-0.25, None),
        (0.25, None),
        (-4.0, Some(1)),
        (4.0, Some(2)),
    ];
    for (seam_angle, tool_start, pose) in [
        (0.0, -1.0, None),
        (std::f64::consts::FRAC_PI_4, -1.0, None),
        (0.0, -100_000_000.0, None),
        (0.0, -1.0, Some(bore_pose(35.0))),
    ] {
        for (ratio, expected_lumps) in controls {
            let mut model = base.clone();
            let radius = 1.0 + ratio * tolerance;
            let (tool, _) = primitive_cylinder(
                &mut model,
                Axis::z_at(Point3::new(0.0, 0.0, tool_start)),
                radius,
                3.0 - tool_start,
                &Control::NONE,
            )
            .unwrap();
            let turn = Isometry::from_rotation(UnitQuaternion::from_axis_angle(
                &Vec3::z_axis(),
                seam_angle,
            ));
            let (tool, _) = transform(&mut model, tool, &turn, &Control::NONE).unwrap();
            let (plate, tool) = if let Some(motion) = pose {
                (
                    transform(&mut model, plate, &motion, &Control::NONE)
                        .unwrap()
                        .0,
                    transform(&mut model, tool, &motion, &Control::NONE)
                        .unwrap()
                        .0,
                )
            } else {
                (plate, tool)
            };
            let pave = interferences(&model, plate, tool, &Control::NONE).unwrap();
            let in_band = (radius - 1.0).abs() <= tolerance;
            assert_eq!(pave.contacts.len(), if in_band { 2 } else { 0 });
            let before = native::to_bytes(&model).unwrap();
            let result = cut(&mut model, plate, tool, &Control::NONE);
            if let Some(expected) = expected_lumps {
                let (body, _) = result.unwrap();
                let report = check(&model, body, Level::Full);
                assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
                assert_eq!(lumps(&model, body).unwrap().len(), expected);
            } else {
                let OpError::Degenerate {
                    entities,
                    reason: Reason::Boolean(BooleanReason::TangentContact),
                } = result.unwrap_err()
                else {
                    panic!("ratio {ratio} at seam {seam_angle} did not give TangentContact");
                };
                assert!(pave.contacts.iter().any(|contact| {
                    let pair = &pave.pairs[contact.pair];
                    entities
                        .iter()
                        .map(|face| face.id)
                        .eq([pair.a.into(), pair.b.into()])
                }));
                assert_eq!(native::to_bytes(&model).unwrap(), before);
            }
        }
    }
}

#[test]
fn sketch_left_edge_cut_same_lump_ruling_and_interruption_are_transactional() {
    use std::sync::atomic::{AtomicU64, Ordering};

    use arris::Stop;
    use arris::io::native;
    use arris::math::Axis;
    use arris::ops::boolean::interferences;
    use arris::ops::{BooleanReason, OpError, Reason, cut, primitive_box, primitive_cylinder};

    let mut model = Model::default();
    let (plate, _) = primitive_box(
        &mut model,
        Point3::new(-1.0, -3.0, 0.0),
        Point3::new(2.0, 3.0, 2.0),
        &Control::NONE,
    )
    .unwrap();
    let (tool, _) = primitive_cylinder(
        &mut model,
        Axis::z_at(Point3::new(0.0, 0.0, -1.0)),
        1.0,
        4.0,
        &Control::NONE,
    )
    .unwrap();
    let before = native::to_bytes(&model).unwrap();
    let asked = AtomicU64::new(0);
    let poll = || {
        asked.fetch_add(1, Ordering::Relaxed);
        false
    };
    let pave = interferences(&model, plate, tool, &Control::NONE).unwrap();
    let [contact] = pave.contacts.as_slice() else {
        panic!("expected one bounded ruling");
    };
    let pair = &pave.pairs[contact.pair];
    let error = cut(&mut model, plate, tool, &Control::poll(&poll)).unwrap_err();
    let OpError::Degenerate {
        entities,
        reason: Reason::Boolean(BooleanReason::TangentContact),
    } = error
    else {
        panic!("the two sectors reconnect in one lump: {error}");
    };
    assert!(
        entities
            .iter()
            .map(|face| face.id)
            .eq([pair.a.into(), pair.b.into()])
    );
    assert_eq!(native::to_bytes(&model).unwrap(), before);

    let steps = asked.load(Ordering::Relaxed);
    for budget in [steps / 2, steps - 1] {
        let error = cut(&mut model, plate, tool, &Control::budget(budget)).unwrap_err();
        assert!(
            matches!(error, OpError::Interrupted(s) if s.by == Stop::Budget && s.steps == budget)
        );
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }
}

#[test]
fn sketch_left_edge_cut_roughly_parallel_tool_has_no_contact_split() {
    use arris::io::native;
    use arris::math::{Axis, Vec3};
    use arris::ops::{BooleanReason, OpError, Reason, cut, primitive_box, primitive_cylinder};

    let mut base = Model::default();
    let (plate, _) = primitive_box(
        &mut base,
        Point3::new(-1.0, -3.0, 0.0),
        Point3::new(1.0, 3.0, 2.0),
        &Control::NONE,
    )
    .unwrap();
    let angular = base.precision().angular_tolerance;
    for multiplier in [0.5, 4.0] {
        let mut model = base.clone();
        let axis = Axis::new(
            Point3::new(0.0, 0.0, -1.0),
            Vec3::new(multiplier * angular, 0.0, 1.0),
        )
        .unwrap();
        let (tool, _) = primitive_cylinder(&mut model, axis, 1.0, 4.0, &Control::NONE).unwrap();
        let before = native::to_bytes(&model).unwrap();
        let reason = cut(&mut model, plate, tool, &Control::NONE).unwrap_err();
        if multiplier < 1.0 {
            assert!(matches!(
                reason,
                OpError::Degenerate {
                    reason: Reason::Boolean(BooleanReason::TangentContact),
                    ..
                }
            ));
        } else {
            assert!(matches!(reason, OpError::Unsupported { .. }));
        }
        assert_eq!(native::to_bytes(&model).unwrap(), before);
    }
}
