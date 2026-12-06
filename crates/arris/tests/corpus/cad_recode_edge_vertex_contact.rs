use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_3, TAU};

use arris::Control;
use arris::check::{Classification, Level, Report, check, classify_point, lumps};
use arris::geom::{CurveKind, GeomKind, Surface, SurfaceKind};
use arris::io::step;
use arris::math::{Isometry, Point3, UnitVec3, Vec2, Vec3, nalgebra::UnitQuaternion};
use arris::ops::boolean::{interferences, interferences_many};
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, interference, tight_bounds};
use arris::ops::{InputReason, OpError, Reason, cut, cut_many, fuse, transform};
use arris::topo::entity::{self, Coedge, Loop, Shell};
use arris::topo::{Body, EdgeId, EntityId, EntityKind, Model, Orientation, Shape};
use arris_debug::corpus::{self, CorpusError, Inputs};
use arris_debug::fixtures::{self, Class, ProbeResult};

fn inputs(name: &str) -> Inputs {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    full(&inputs.model, a);
    full(&inputs.model, b);
    inputs
}

fn full(model: &Model, body: Body) -> Report {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    report
}

/// The ruling remains a source edge outside the plate. Its covered part
/// lies on the result cap's interior, including in equivalent charts.
pub(super) fn covered_ruling(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    corpus::run(&dir, "default").unwrap();
    let inputs = inputs(name);
    let (plate, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let ruling = Point3::new(-24.0, 25.0, -16.0);
    let exposed = Point3::new(-24.0, 31.0, -16.0);
    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::repeat(1.0)), FRAC_PI_3),
        Vec3::new(7.0, -4.0, 11.0),
    );
    let (posed_plate, _) = transform(&mut model, plate, &pose, &Control::NONE).unwrap();
    let (posed_tool, _) = transform(&mut model, tool, &pose, &Control::NONE).unwrap();
    let far_pose = Isometry::new(pose.rotation(), Vec3::new(1e8, 0.0, 1e8));
    let (far_plate, _) = transform(&mut model, plate, &far_pose, &Control::NONE).unwrap();
    let (far_tool, _) = transform(&mut model, tool, &far_pose, &Control::NONE).unwrap();
    let recharted_tool = translate_cylinder_charts(&mut model, tool);
    for (plate, tool, pose) in [
        (plate, tool, Isometry::identity()),
        (posed_plate, posed_tool, pose),
        (far_plate, far_tool, far_pose),
        (plate, recharted_tool, Isometry::identity()),
    ] {
        full(&model, plate);
        full(&model, tool);
        let pave = interferences(&model, plate, tool, &Control::NONE).unwrap();
        let [(edge, _)] = pave.coincident.as_slice() else {
            panic!("expected one coincident ruling:\n{pave}");
        };
        assert!(pave.images.iter().all(|image| image.edge != *edge));
        let (body, provenance) = fuse(&mut model, plate, tool, &Control::NONE).unwrap();
        assert_eq!(full(&model, body).euler().unwrap().genus, 1);
        assert_eq!(lumps(&model, body).unwrap().len(), 1);
        let Classification::On(exposed_edge) =
            classify_point(&model, body, pose.apply(exposed)).unwrap()
        else {
            panic!("the arc walls' ruling must survive beyond the plate");
        };
        assert_eq!(
            provenance.modified_from(Shape::new(*edge, Orientation::Forward)),
            &[exposed_edge]
        );
        assert!(matches!(
            classify_point(&model, body, pose.apply(ruling)).unwrap(),
            Classification::On(Shape {
                id: EntityId::Face(_),
                ..
            })
        ));

        let text = step::write(&model, &[body]).unwrap();
        let mut read = Model::default();
        let options = step::ReadOptions {
            heal: step::Heal::Off,
            ..Default::default()
        };
        let back = step::read(&mut read, &text, &options, &Control::NONE).unwrap();
        assert_eq!(back.solids.len(), 1);
        let body = back.solids[0].result.as_ref().unwrap().body;
        assert_eq!(full(&read, body).euler().unwrap().genus, 1);
    }

    // Displace the cap through the tolerance band on the covered side,
    // and outside it in both directions. The prism and plate still join.
    let tolerance = model.precision().default_tolerance;
    for (offset, coincident, boundary) in [
        (-4.0, false, Some(EntityKind::Edge)),
        (0.5, true, Some(EntityKind::Face)),
        (4.0, false, None),
    ] {
        let shift = Isometry::from_translation(Vec3::z() * (offset * tolerance));
        let (moved, _) = transform(&mut model, plate, &shift, &Control::NONE).unwrap();
        full(&model, moved);
        let pave = interferences(&model, moved, tool, &Control::NONE).unwrap();
        assert_eq!(!pave.coincident.is_empty(), coincident, "offset {offset}");
        let (body, _) = fuse(&mut model, moved, tool, &Control::NONE).unwrap();
        assert_eq!(full(&model, body).euler().unwrap().genus, 1);
        let found = match classify_point(&model, body, ruling).unwrap() {
            Classification::Inside => None,
            Classification::On(entity) => Some(entity.id.kind()),
            Classification::Outside => panic!("offset {offset}: ruling escaped the fuse"),
        };
        assert_eq!(found, boundary, "offset {offset}");
    }
}

pub(super) fn translate_cylinder_charts(model: &mut Model, body: Body) -> Body {
    let shell = model.shells(body).unwrap()[0];
    let mut faces = model.shell(shell.id).unwrap().faces().to_vec();
    for face_use in &mut faces {
        let face = model.face(face_use.id).unwrap().clone();
        if !matches!(
            model.surface(face.surface()).unwrap(),
            Surface::Cylinder { .. }
        ) {
            continue;
        }
        let loops = face
            .loops()
            .iter()
            .map(|ring| {
                Loop::new(
                    ring.coedges()
                        .iter()
                        .map(|coedge| {
                            let curve = model
                                .curve2(coedge.pcurve())
                                .unwrap()
                                .translated(Vec2::new(TAU, 0.0));
                            Coedge::new(
                                coedge.edge(),
                                coedge.orientation(),
                                model.add_curve2(curve),
                            )
                        })
                        .collect(),
                )
            })
            .collect();
        face_use.id =
            model
                .raw()
                .add_face(entity::Face::new(face.surface(), loops, face.tolerance()));
    }
    let shell_id = model.raw().add_shell(Shell::new(faces));
    let id = model
        .raw()
        .add_body(entity::Body::solid(vec![arris::topo::Shell::new(
            shell_id,
            shell.orientation,
        )]));
    Body::new(id, body.orientation)
}

/// The cut copies the corner ruling and endpoints for each material sector.
pub(super) fn planar_corner_cut(name: &str) {
    separate_lumps(
        name,
        0.45,
        [[-3.0, 0.0, -2.0], [2.0, 2.0, 2.0]],
        [4.8, 0.75],
    );

    let inputs = inputs(name);
    let (plate, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::repeat(1.0)), FRAC_PI_3),
        Vec3::new(7.0, -4.0, 11.0),
    );
    let (posed_plate, _) = transform(&mut model, plate, &pose, &Control::NONE).unwrap();
    let (posed_tool, _) = transform(&mut model, tool, &pose, &Control::NONE).unwrap();
    let far_pose = Isometry::new(pose.rotation(), Vec3::new(1e8, 0.0, 1e8));
    let (far_plate, _) = transform(&mut model, plate, &far_pose, &Control::NONE).unwrap();
    let (far_tool, _) = transform(&mut model, tool, &far_pose, &Control::NONE).unwrap();
    for (plate, tool, pose) in [
        (plate, tool, Isometry::identity()),
        (posed_plate, posed_tool, pose),
        (far_plate, far_tool, far_pose),
    ] {
        full(&model, plate);
        full(&model, tool);
        let pave = interferences(&model, plate, tool, &Control::NONE).unwrap();
        let [image] = pave.images.as_slice() else {
            panic!("expected one corner image:\n{pave}");
        };
        let (body, provenance) = cut(&mut model, plate, tool, &Control::NONE).unwrap();
        assert_eq!(full(&model, body).euler().unwrap().genus, 0);
        let source = Shape::new(image.edge, Orientation::Forward);
        let generated = provenance.generated_from(source);
        let copies: Vec<_> = generated
            .iter()
            .filter(|copy| copy.id.kind() == EntityKind::Edge)
            .collect();
        assert_eq!(copies.len(), 2);
        assert_ne!(copies[0].id, copies[1].id);
        assert_eq!(lumps(&model, body).unwrap().len(), 2);
        let mut vertices = Vec::new();
        for copy in copies {
            let EntityId::Edge(id) = copy.id else {
                panic!("expected a copied edge, got {copy:?}");
            };
            let edge = model.edge(id).unwrap();
            let ends = [edge.start(), edge.end()];
            for (vertex, y) in ends.into_iter().zip([0.0, 2.0]) {
                assert!(generated.contains(&Shape::new(vertex, Orientation::Forward)));
                let vertex = model.vertex(vertex).unwrap();
                assert!(
                    (vertex.point() - pose.apply(Point3::new(0.0, y, 1.0))).norm()
                        <= vertex.tolerance()
                );
            }
            vertices.extend(ends);
        }
        vertices.sort_unstable();
        vertices.dedup();
        assert_eq!(vertices.len(), 4);
    }

    // A displacement inside the coincidence band does not certify an
    // exact contact. Beyond the band, classify the clearance and opening.
    let tolerance = model.precision().default_tolerance;
    for (offset, expected_lumps) in [(-4.0, Some(1)), (-0.5, None), (0.5, None), (4.0, Some(2))] {
        let shift = Isometry::from_translation(Vec3::z() * (offset * tolerance));
        let (moved, _) = transform(&mut model, tool, &shift, &Control::NONE).unwrap();
        full(&model, moved);
        let pave = interferences(&model, plate, moved, &Control::NONE).unwrap();
        assert_eq!(!pave.coincident.is_empty(), expected_lumps.is_none());
        assert!(pave.images.is_empty(), "offset {offset}: {pave}");
        if let Some(count) = expected_lumps {
            let (body, _) = cut(&mut model, plate, moved, &Control::NONE).unwrap();
            let report = full(&model, body);
            assert_eq!(report.euler().unwrap().genus, 0);
            assert_eq!(lumps(&model, body).unwrap().len(), count, "offset {offset}");
        }
    }
}

/// The box caps hold the sections that attach the corner to the prism wall.
pub(super) fn shared_corner_sections(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (target, tools) = inputs.cut_operands().unwrap();
    let [plate, tool] = tools.as_slice() else {
        panic!("expected the prism and rectangular tool");
    };
    let model = &inputs.model;
    for operand in [target, *plate, *tool] {
        full(model, operand);
    }
    let pave = interferences_many(model, &[target, *plate, *tool], &Control::NONE).unwrap();
    let plate_faces = model.closure(*plate).unwrap().faces;
    let tool_edges = model.closure(*tool).unwrap().edges;
    let contacts: Vec<_> = pave
        .coincident
        .iter()
        .filter(|(edge, face)| tool_edges.contains(edge) && plate_faces.contains(face))
        .copied()
        .collect();
    let [(corner, wall)] = contacts.as_slice() else {
        panic!("expected the corner on the prism wall:\n{pave}");
    };
    let owners: BTreeSet<_> = model
        .faces(*tool)
        .unwrap()
        .into_iter()
        .filter(|face| {
            model
                .face(face.id)
                .unwrap()
                .loops()
                .iter()
                .flat_map(|ring| ring.coedges())
                .any(|use_| use_.edge() == *corner)
        })
        .map(|face| face.id)
        .collect();
    assert_eq!(owners.len(), 2);

    for end in [Point3::new(0.0, 0.0, 1.0), Point3::new(0.0, 2.0, 1.0)] {
        let shared_owners: BTreeSet<_> = pave
            .sections
            .iter()
            .filter(|section| {
                let primary = &pave.pairs[pave.curves[section.curve].pair];
                primary.operands == [0, 2]
                    && [section.start, section.end].into_iter().any(|index| {
                        let vertex = &pave.vertices[index];
                        (vertex.point - end).norm() <= vertex.tolerance
                    })
            })
            .flat_map(|section| &section.shared)
            .map(|shared| &pave.pairs[shared.pair])
            .filter(|pair| pair.operands == [1, 2])
            .map(|pair| pair.b)
            .collect();
        assert_eq!(shared_owners, owners, "attachments at {end:?}");
    }
    assert!(
        pave.images.iter().any(|image| {
            image.edge == *corner
                && (image.operand, image.on) == (2, 1)
                && pave.pairs[image.pair].a == *wall
        }),
        "expected the corner image on the prism wall:\n{pave}"
    );

    let mut model = inputs.model;
    let (body, _) = cut_many(&mut model, target, &tools, &Control::NONE).unwrap();
    let euler = full(&model, body).euler().unwrap();
    let actual = tight_bounds(&model, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let expected = tight_bounds(&model, target.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    assert_eq!(actual, expected);
    let text = step::write(&model, &[body]).unwrap();
    let mut read = Model::default();
    let options = step::ReadOptions {
        heal: step::Heal::Off,
        ..Default::default()
    };
    let back = step::read(&mut read, &text, &options, &Control::NONE).unwrap();
    let [root] = back.solids.as_slice() else {
        panic!("expected one solid in the analytic STEP");
    };
    let body = root.result.as_ref().unwrap().body;
    assert_eq!(full(&read, body).euler().unwrap(), euler);
    corpus::run(&dir, "default").unwrap();
}

/// Both offsets are in the coincidence band but distinguishable from
/// exact contact, even at these translated coordinates.
pub(super) fn far_planar_corner_offsets(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    for variant in ["default", "outboard"] {
        corpus::run(&dir, variant).unwrap();
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (plate, tool) = inputs.operands().unwrap();
        let mut model = inputs.model;
        full(&model, plate);
        full(&model, tool);
        let pave = interferences(&model, plate, tool, &Control::NONE).unwrap();
        let [(ruling, wall)] = pave.coincident.as_slice() else {
            panic!("{variant}: expected one coincident ruling:\n{pave}");
        };
        assert!(pave.images.is_empty(), "{variant}: {pave}");
        let query = interference(&model, plate, tool, &Control::NONE).unwrap_err();
        let cut = cut(&mut model, plate, tool, &Control::NONE).unwrap_err();
        for error in [query, cut] {
            assert!(
                matches!(
                    error,
                    OpError::Unsupported {
                        a: (GeomKind::Surface(SurfaceKind::Plane), face),
                        b: (GeomKind::Curve(CurveKind::Line), edge),
                    } if face.id == (*wall).into() && edge.id == (*ruling).into()
                ),
                "{variant}: {error:?}"
            );
        }
    }
}

/// The nonzero clearance connects the material on the inboard side. The
/// outboard gap separates it. Open CASCADE coalesces both offsets at its
/// confusion precision, so its measures are compared independently.
pub(super) fn near_planar_corner_cut(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for (variant, count) in [("default", 1), ("outboard", 2)] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (plate, tool) = inputs.operands().unwrap();
        full(&inputs.model, plate);
        full(&inputs.model, tool);
        let mut model = inputs.model.clone();
        let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
        let body = result.body;
        assert_eq!(full(&model, body).euler().unwrap().genus, 0);
        assert_eq!(lumps(&model, body).unwrap().len(), count);
        let expected = &fixture.expected.results[variant];
        let properties = mass_properties(&model, body, &Control::NONE).unwrap();
        let volume = expected.volume.unwrap();
        let area = expected.area.unwrap();
        assert!(
            (properties.volume - volume).abs() <= volume * fixture.recipe.tolerances.volume_rel
        );
        assert!((properties.area - area).abs() <= area * fixture.recipe.tolerances.area_rel);
    }
}

/// The cut images its tool ruling across the full target wall and refuses
/// on that source edge because the material wraps around the notch.
pub(super) fn same_lump_ruling(name: &str, ends: [[f64; 3]; 2]) {
    let dir = fixtures::corpus_root().join(name);
    corpus::run(&dir, "default").unwrap();
    let inputs = inputs(name);
    let (target, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let pave = interferences(&model, target, tool, &Control::NONE).unwrap();
    let [image] = pave.images.as_slice() else {
        panic!("expected one ruling image across the wall:\n{pave}");
    };
    assert_eq!(image.operand, 1);
    assert_eq!(image.on, 0);
    assert!(model.closure(tool).unwrap().edges.contains(&image.edge));
    let edge = model.edge(image.edge).unwrap();
    let (curve, _) = edge.curve().unwrap();
    let curve = model.curve(curve).unwrap();
    for (parameter, end) in [image.range.lo(), image.range.hi()].into_iter().zip(ends) {
        let point = curve.eval(parameter).point;
        assert!((point - Point3::from(end)).norm() <= edge.tolerance());
    }
    let result = cut(&mut model, target, tool, &Control::NONE);
    let Err(OpError::Degenerate {
        reason: Reason::Input(InputReason::NonManifold),
        entities,
    }) = result
    else {
        panic!("{name}: expected the same-lump ruling refusal, got {result:?}");
    };
    assert_eq!(entities, [Shape::new(image.edge, Orientation::Forward)]);
}

/// A pinched fan in one lump names the exact source vertex at the contact.
pub(super) fn same_lump_vertex(name: &str, operand: &str, point: [f64; 3]) {
    let inputs = inputs(name);
    let (a, b) = inputs.operands().unwrap();
    let source = inputs.bodies[operand];
    assert!([a, b].contains(&source));
    let mut model = inputs.model;
    let point = Point3::from(point);
    let vertices: Vec<_> = model
        .closure(source)
        .unwrap()
        .vertices
        .into_iter()
        .filter(|&id| {
            let vertex = model.vertex(id).unwrap();
            (vertex.point() - point).norm() <= vertex.tolerance()
        })
        .collect();
    let [vertex] = vertices.as_slice() else {
        panic!("{name}: expected one {operand} vertex at {point:?}, got {vertices:?}");
    };
    let result = fuse(&mut model, a, b, &Control::NONE);
    let Err(OpError::Degenerate {
        reason: Reason::Input(InputReason::NonManifold),
        entities,
    }) = result
    else {
        panic!("{name}: expected the pinched vertex refusal, got {result:?}");
    };
    assert_eq!(entities, [Shape::new(*vertex, Orientation::Forward)]);
}

/// Both cap-and-wall pairs retain the shared block in the fused lump.
pub(super) fn flush_prong_contact(name: &str) {
    let inputs = inputs(name);
    let (lower, upper) = inputs.operands().unwrap();
    let model = &inputs.model;
    let pave = interferences(model, lower, upper, &Control::NONE).unwrap();
    let [block] = pave.blocks.as_slice() else {
        panic!("{name}: expected one common block: {pave}");
    };
    let (edge, index) = block.a;
    assert!(model.closure(lower).unwrap().edges.contains(&edge));
    assert!(model.closure(upper).unwrap().edges.contains(&block.b.0));
    assert!(block.reversed);

    let source = model.edge(edge).unwrap();
    let (curve, range) = source.curve().unwrap();
    let curve = model.curve(curve).unwrap();
    let mut parameters = vec![range.lo()];
    parameters.extend(pave.paves[&edge].iter().map(|pave| pave.t));
    parameters.push(range.hi());
    for (&t, point) in parameters[index..=index + 1]
        .iter()
        .zip([[-4.0, 19.0, -45.0], [-10.0, 19.0, -45.0]])
    {
        assert!((curve.eval(t).point - Point3::from(point)).norm() <= source.tolerance());
    }
    assert_edge_refusal(name, &inputs, edge);
}

/// The notch images its ruling on the bore wall, with two retained trims
/// along the same tangent ray.
pub(super) fn annulus_notch_contact(name: &str) {
    let inputs = inputs(name);
    let (ring, tool) = inputs.operands().unwrap();
    let model = &inputs.model;
    let pave = interferences(model, ring, tool, &Control::NONE).unwrap();
    let [image] = pave.images.as_slice() else {
        panic!("{name}: expected one image on the bore wall: {pave}");
    };
    assert_eq!((image.operand, image.on), (1, 0));
    let bore = model.face(pave.pairs[image.pair].a).unwrap();
    assert!(matches!(
        model.surface(bore.surface()).unwrap(),
        Surface::Cylinder { .. }
    ));
    assert!(model.closure(tool).unwrap().edges.contains(&image.edge));
    let source = model.edge(image.edge).unwrap();
    let (curve, _) = source.curve().unwrap();
    let curve = model.curve(curve).unwrap();
    for (t, point) in [image.range.lo(), image.range.hi()]
        .into_iter()
        .zip([[3.0, 0.0, 0.0], [3.0, 2.0, 0.0]])
    {
        assert!((curve.eval(t).point - Point3::from(point)).norm() <= source.tolerance());
    }
    assert_edge_refusal(name, &inputs, image.edge);
}

fn assert_edge_refusal(name: &str, inputs: &Inputs, edge: EdgeId) {
    let mut model = inputs.model.clone();
    let result = inputs.run_result(&mut model, &Control::NONE);
    let Err(CorpusError::Op {
        source:
            OpError::Degenerate {
                reason: Reason::Input(InputReason::NonManifold),
                entities,
            },
        ..
    }) = result
    else {
        panic!("{name}: expected the same-lump edge refusal, got {result:?}");
    };
    assert_eq!(entities, [Shape::new(edge, Orientation::Forward)]);
}

/// Check the separated material and both copies of each contact before and
/// after STEP. The oracle's solid volumes are in interior witness order.
pub(super) fn separate_lumps(
    name: &str,
    removed_volume: f64,
    bounds: [[f64; 3]; 2],
    solid_volumes: [f64; 2],
) {
    let dir = fixtures::corpus_root().join(name);
    corpus::run(&dir, "default").unwrap();
    let fixture = fixtures::load(&dir).unwrap();
    let want = &fixture.expected.results["default"];
    let tolerance = fixture.recipe.tolerances;
    let inputs = inputs(name);
    let mut model = inputs.model.clone();
    let (a, b) = inputs.operands().unwrap();
    let overlap = interference(&model, a, b, &Control::NONE).unwrap();
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = overlap
    else {
        panic!("{name}: expected partial overlap, got {overlap:?}");
    };
    assert!((volume - removed_volume).abs() <= removed_volume * tolerance.volume_rel);

    let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
    let report = full(&model, result.body);
    let partition = lumps(&model, result.body).unwrap();
    assert_eq!(partition.len(), want.counts.solids, "{name}: lump count");
    assert_eq!(model.shells(result.body).unwrap().len(), want.counts.shells);
    assert_eq!(report.euler().unwrap().genus, 0);

    let actual = tight_bounds(&model, result.body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    for (actual, expected) in [actual.min, actual.max].into_iter().zip(bounds) {
        assert!((Point3::from(actual) - Point3::from(expected)).norm() <= tolerance.probe);
    }
    let [first, second] = partition.as_slice() else {
        panic!("{name}: expected two lumps");
    };
    let native = [first, second].map(|lump| {
        assert!(lump.voids.is_empty());
        let id = model.raw().add_body(entity::Body::solid(vec![lump.outer]));
        Body::new(id, Orientation::Forward)
    });
    let mut contacts = lump_contacts(
        &model,
        native,
        &want.probes,
        solid_volumes,
        tolerance.volume_rel,
    );
    let pave = interferences(&model, a, b, &Control::NONE).unwrap();
    assert_eq!(pave.images.len(), contacts.len());
    for image in pave.images {
        let source = Shape::new(image.edge, Orientation::Forward);
        let generated = result.provenance.generated_from(source);
        let edges: Vec<_> = generated
            .iter()
            .filter_map(|copy| match copy.id {
                EntityId::Edge(id) => Some(id),
                _ => None,
            })
            .collect();
        let [first, second] = edges.as_slice() else {
            panic!("{source:?}: expected two copies, got {generated:?}");
        };
        let mut copies = [*first, *second];
        copies.sort_unstable();
        assert!(
            contacts.remove(&copies),
            "{source:?}: copies must lie on the two shells"
        );
        for copy in copies {
            let edge = model.edge(copy).unwrap();
            for vertex in [edge.start(), edge.end()] {
                assert!(generated.contains(&Shape::new(vertex, Orientation::Forward)));
            }
        }
    }

    let text = step::write(&model, &[result.body]).unwrap();
    let mut back_model = Model::default();
    let options = step::ReadOptions {
        heal: step::Heal::Off,
        ..Default::default()
    };
    let back = step::read(&mut back_model, &text, &options, &Control::NONE).unwrap();
    let [first, second] = back.solids.as_slice() else {
        panic!("{name}: expected two STEP roots, got {}", back.solids.len());
    };
    let roots = [first, second].map(|root| root.result.as_ref().unwrap().body);
    lump_contacts(
        &back_model,
        roots,
        &want.probes,
        solid_volumes,
        tolerance.volume_rel,
    );
}

pub(super) fn lump_contacts(
    model: &Model,
    bodies: [Body; 2],
    probes: &[ProbeResult],
    solid_volumes: [f64; 2],
    volume_rel: f64,
) -> BTreeSet<[EdgeId; 2]> {
    let volumes = bodies.map(|body| {
        let line = full(model, body).euler().unwrap();
        assert_eq!(line.shells, 1);
        assert_eq!(line.genus, 0);
        mass_properties(model, body, &Control::NONE).unwrap().volume
    });
    let mut expected_volumes = solid_volumes.into_iter();
    let mut witnessed = [false; 2];
    let mut contacts = BTreeSet::new();
    let mut vertices = BTreeSet::new();
    for probe in probes {
        use Classification::{Inside, On, Outside};
        let classes =
            bodies.map(|body| classify_point(model, body, Point3::from(probe.point)).unwrap());
        match (probe.class, classes) {
            (Class::In, [Inside, Outside] | [Outside, Inside]) => {
                let index = usize::from(classes[0] == Outside);
                assert!(
                    !witnessed[index],
                    "{}: repeated interior witness",
                    probe.label
                );
                witnessed[index] = true;
                let expected = expected_volumes.next().unwrap();
                assert!((volumes[index] - expected).abs() <= expected * volume_rel);
            }
            (Class::On, [On(left), On(right)]) => {
                let [EntityId::Edge(left), EntityId::Edge(right)] = [left.id, right.id] else {
                    panic!(
                        "{}: expected an edge on each shell, got {classes:?}",
                        probe.label
                    );
                };
                let mut pair = [left, right];
                pair.sort_unstable();
                assert!(contacts.insert(pair));
                for id in pair {
                    let edge = model.edge(id).unwrap();
                    assert!(vertices.insert(edge.start()));
                    assert!(vertices.insert(edge.end()));
                }
            }
            (Class::Out, [Outside, Outside]) => {}
            _ => panic!(
                "{}: expected {:?}, got {classes:?}",
                probe.label, probe.class
            ),
        }
    }
    assert_eq!(witnessed, [true, true]);
    contacts
}
