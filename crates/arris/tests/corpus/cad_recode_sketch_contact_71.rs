use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use arris::Control;
use arris::check::{Classification, EdgeUseFault, Level, Violation, check, classify_point, lumps};
use arris::geom::Surface;
use arris::io::{body as body_bytes, native};
use arris::math::{Aabb, Isometry, Point3, Vec3, real};
use arris::ops::boolean::interferences;
use arris::ops::measure::{face_surface_properties, mass_properties};
use arris::ops::query::{Interference, Operand, distance, interference, tight_bounds};
use arris::ops::{BooleanReason, InputReason, OpError, Reason, common, cut, extrude, transform};
use arris::topo::provenance::Provenance;
use arris::topo::{
    Body, Edge, EdgeId, EntityId, Face, FaceId, Model, Orientation, Shape, Shell, entity,
};
use arris_debug::{corpus, fixtures};

use super::cad_recode_sketch_contact_366::assert_stops;

const NAME: &str = "regression/cad-recode-sketch-contact-71";
const CONTROL: &Control<'_> = &Control::NONE;
const STOCK_JOIN: EdgeId = EdgeId::new(49, 0);
const TOOL_JOIN: EdgeId = EdgeId::new(83, 0);
const STOCK_ARC: FaceId = FaceId::new(12, 0);
const TOOL_ARC: FaceId = FaceId::new(35, 0);
const RELATIVE_LIMIT: f64 = 1e-9;
const EXTENT_LIMIT: f64 = 1e-6;
const COMMON_BOUNDS: [[f64; 3]; 2] = [[5.0, -18.0, -29.0], [30.0, 24.0, 28.0]];
const CUT_BOUNDS: [[f64; 3]; 2] = [[-44.0, -50.0, -29.0], [44.0, 28.0, 28.0]];

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn cap_and_wall_faces(model: &Model, body: Body) -> (Vec<Face>, Vec<Face>) {
    model.faces(body).unwrap().into_iter().partition(|face| {
        let surface = model.face(face.id).unwrap().surface();
        matches!(model.surface(surface).unwrap(), Surface::Plane { frame }
            if frame.z().dot(&Vec3::z()).abs() == 1.0)
    })
}

/// Assemble the exact prospective cut boundary from the stock and a tool
/// clipped to the stock's height. The cut removes one through-hole whose
/// edge touches the outside along the full height. Keep the four coedges
/// so Full can report the Solid invariant they violate.
fn reconstruct_cut(model: &mut Model, stock: Body, clipped_tool: Body) -> (Body, [Face; 2]) {
    let (caps, stock_walls) = cap_and_wall_faces(model, stock);
    let [top, bottom]: [Face; 2] = caps.try_into().unwrap();
    let (hole_caps, tool_walls) = cap_and_wall_faces(model, clipped_tool);
    let [hole_top, hole_bottom]: [Face; 2] = hole_caps.try_into().unwrap();

    let stock_join = *model.edge(STOCK_JOIN).unwrap();
    let ends = |edge: entity::Edge| {
        [edge.start(), edge.end()].map(|vertex| model.vertex(vertex).unwrap().point())
    };
    let tool_edges = model.edges(clipped_tool).unwrap();
    let tool_join = tool_edges
        .iter()
        .find(|edge| ends(*model.edge(edge.id).unwrap()) == ends(stock_join))
        .unwrap()
        .id;
    let tool_ruling = *model.edge(tool_join).unwrap();
    assert_eq!(tool_ruling.range(), stock_join.range());
    let vertices = BTreeMap::from([
        (tool_ruling.start(), stock_join.start()),
        (tool_ruling.end(), stock_join.end()),
    ]);
    let mut edges = BTreeMap::from([(tool_join, STOCK_JOIN)]);
    for handle in tool_edges.into_iter().filter(|edge| edge.id != tool_join) {
        let edge = *model.edge(handle.id).unwrap();
        let endpoints = [edge.start(), edge.end()];
        let replaced = endpoints.map(|vertex| vertices.get(&vertex).copied().unwrap_or(vertex));
        if endpoints != replaced {
            let copy = model.raw().add_edge(entity::Edge::new(
                edge.geometry(),
                replaced[0],
                replaced[1],
                edge.tolerance(),
            ));
            edges.insert(handle.id, copy);
        }
    }

    let mapped = |coedge: &entity::Coedge, orientation: Orientation| {
        entity::Coedge::new(
            edges.get(&coedge.edge()).copied().unwrap_or(coedge.edge()),
            orientation.compose(coedge.orientation()),
            coedge.pcurve(),
        )
    };
    let mut faces = stock_walls;
    for face in tool_walls {
        let record = model.face(face.id).unwrap();
        let loops = record
            .loops()
            .iter()
            .map(|lp| {
                entity::Loop::new(
                    lp.coedges()
                        .iter()
                        .map(|coedge| mapped(coedge, Orientation::Forward))
                        .collect(),
                )
            })
            .collect();
        let copied = entity::Face::new(record.surface(), loops, record.tolerance());
        faces.push(Face::new(
            model.raw().add_face(copied),
            face.orientation.flipped(),
        ));
    }
    let caps = [(top, hole_top), (bottom, hole_bottom)].map(|(outer, inner)| {
        let cap = model.face(outer.id).unwrap();
        let hole = model.face(inner.id).unwrap();
        assert_eq!(
            model.surface(cap.surface()).unwrap(),
            model.surface(hole.surface()).unwrap()
        );
        assert_eq!(outer.orientation, inner.orientation);
        let [rim] = hole.loops() else {
            panic!("one hole rim expected")
        };
        let mut loops = cap.loops().to_vec();
        loops.push(entity::Loop::new(
            rim.coedges()
                .iter()
                .rev()
                .map(|coedge| mapped(coedge, Orientation::Reversed))
                .collect(),
        ));
        let copied = entity::Face::new(cap.surface(), loops, cap.tolerance());
        Face::new(model.raw().add_face(copied), outer.orientation)
    });
    faces.extend(caps);
    let shell = Shell::forward(model.raw().add_shell(entity::Shell::new(faces)));
    (
        Body::forward(model.raw().add_body(entity::Body::solid(vec![shell]))),
        caps,
    )
}

fn assert_ruling_sectors_rejoin(model: &Model, cut: Body, caps: [Face; 2]) {
    let mut uses = BTreeMap::<_, Vec<_>>::new();
    for face in model.faces(cut).unwrap() {
        for lp in model.face(face.id).unwrap().loops() {
            for coedge in lp.coedges() {
                uses.entry(coedge.edge()).or_default().push((face, coedge));
            }
        }
    }
    let ruling = model.edge(STOCK_JOIN).unwrap();
    let (curve, range) = ruling.curve().unwrap();
    let midpoint = (range.lo() + range.hi()) / 2.0;
    let tangent = model.curve(curve).unwrap().eval(midpoint).d1;
    assert_eq!(tangent, -Vec3::z());
    let mut rays = Vec::new();
    for &(face, coedge) in &uses[&STOCK_JOIN] {
        let uv = model.curve2(coedge.pcurve()).unwrap().eval(midpoint).point;
        let surface = model
            .surface(model.face(face.id).unwrap().surface())
            .unwrap();
        let outward = surface.normal(uv.x, uv.y).unwrap().into_inner() * face.orientation.sign();
        let orientation = face.orientation.compose(coedge.orientation());
        let direction = outward.cross(&(tangent * orientation.sign()));
        let angle = real::atan2(-direction.y, direction.x).to_degrees();
        rays.push((angle, orientation, face));
    }
    rays.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The pinned Open CASCADE cut measures each ray about the same −Z
    // tangent. A reversed use starts a material sector and a forward
    // use ends it (ADR-0090). Opposite sector pairs rejoin at both caps.
    let oracle_angles = [
        -176.337_684_959_623_4,
        -4.727_987_818_841_267,
        75.963_756_532_087_42,
        108.434_948_822_922_01,
    ];
    assert_eq!(rays.len(), oracle_angles.len());
    for (index, ((angle, orientation, _), expected)) in rays.iter().zip(oracle_angles).enumerate() {
        assert!((angle - expected).abs() <= RELATIVE_LIMIT);
        assert_eq!(
            *orientation,
            [Orientation::Reversed, Orientation::Forward][index % 2]
        );
    }
    let incident: BTreeSet<_> = rays.iter().map(|&(_, _, face)| face).collect();
    for cap in caps {
        let touching: BTreeSet<_> = uses
            .iter()
            .filter(|&(&edge, faces)| {
                if edge == STOCK_JOIN {
                    return false;
                }
                assert_eq!(faces.len(), 2);
                faces.iter().any(|&(face, _)| face == cap)
            })
            .flat_map(|(_, faces)| faces.iter().map(|&(face, _)| face))
            .collect();
        assert!(
            incident.is_subset(&touching),
            "{cap} must connect both material sectors without the ruling"
        );
    }
}

fn assert_relative(actual: f64, expected: f64) {
    assert!(
        (actual / expected - 1.0).abs() <= RELATIVE_LIMIT,
        "{actual} vs {expected}"
    );
}

fn assert_extents(model: &Model, body: Body, expected: [[f64; 3]; 2]) -> Aabb {
    let bounds = tight_bounds(model, body.id.into(), CONTROL)
        .unwrap()
        .unwrap();
    for (actual, expected) in [bounds.min, bounds.max]
        .into_iter()
        .flatten()
        .zip(expected.into_iter().flatten())
    {
        assert!((actual - expected).abs() <= EXTENT_LIMIT);
    }
    bounds
}

fn compare_common(
    model: &Model,
    [a, b]: [Body; 2],
    oracle: &fixtures::Measured,
    bounds: [[f64; 3]; 2],
    ruling: bool,
) -> f64 {
    let before = native::to_bytes(model).unwrap();
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = interference(model, a, b, CONTROL).unwrap()
    else {
        panic!("expected overlap without containment")
    };
    assert_eq!(native::to_bytes(model).unwrap(), before);
    let mut model = model.clone();
    let (body, provenance) = common(&mut model, a, b, CONTROL).unwrap();
    if ruling {
        let contact = classify_point(&model, body, Point3::new(5.0, 18.0, 0.0)).unwrap();
        let Classification::On(Shape {
            id: EntityId::Edge(edge),
            ..
        }) = contact
        else {
            panic!("expected an edge at the contact ruling: {contact:?}")
        };
        for source in [STOCK_JOIN, TOOL_JOIN] {
            assert!(
                provenance
                    .modified_from(Shape::from(Edge::forward(source)))
                    .iter()
                    .any(|shape| shape.id == edge.into())
            );
        }
    }
    let common_volume = check_round_trip(&model, body, &provenance, oracle, bounds);
    assert_eq!(volume.to_bits(), common_volume.to_bits());
    volume
}

fn check_round_trip(
    model: &Model,
    body: Body,
    provenance: &Provenance,
    oracle: &fixtures::Measured,
    bounds: [[f64; 3]; 2],
) -> f64 {
    let volume = check_result(model, body, oracle, bounds);
    let bytes = body_bytes::write(model, body, provenance).unwrap();
    let mut read_back = Model::new(model.precision()).unwrap();
    let imported = body_bytes::read(&mut read_back, &bytes, CONTROL).unwrap();
    assert_eq!(&imported.provenance, provenance);
    check_result(&read_back, imported.body, oracle, bounds);
    volume
}

fn check_result(
    model: &Model,
    body: Body,
    oracle: &fixtures::Measured,
    bounds: [[f64; 3]; 2],
) -> f64 {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let line = report.euler().unwrap();
    assert_eq!(
        oracle.counts,
        fixtures::Counts {
            vertices: line.vertices,
            edges: line.edges,
            faces: line.faces,
            loops: line.loops,
            shells: line.shells,
            solids: lumps(model, body).unwrap().len(),
        }
    );
    let mass = mass_properties(model, body, CONTROL).unwrap();
    assert_relative(mass.volume, oracle.volume.unwrap());
    assert_relative(mass.area, oracle.area.unwrap());
    let bounds = assert_extents(model, body, bounds);
    assert!(
        (mass.centroid - Point3::from(oracle.centroid.unwrap())).norm()
            <= RELATIVE_LIMIT * bounds.diagonal()
    );
    assert_probes(model, body, &oracle.probes);
    mass.volume
}

fn shifted_chart(model: &Model, face: FaceId, shift: f64) -> Model {
    let face = model.face(face).unwrap();
    let mut json: serde_json::Value =
        serde_json::from_str(&native::to_json(model).unwrap()).unwrap();
    for pcurve in face.loops().iter().flat_map(|lp| lp.coedges()) {
        let id = pcurve.pcurve().index() as usize;
        let u = &mut json["model"]["curve2s"][id]["value"]["Line"]["origin"][0];
        *u = (u.as_f64().unwrap() + shift).into();
    }
    native::from_json(&json.to_string()).unwrap()
}

#[test]
fn cad_recode_sketch_contact_71_common_and_query() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let model = inputs.model;
    for body in [stock, tool] {
        assert_full(&model, body);
    }
    let operands = [stock, tool].map(|body| Operand::Shape(body.into()));
    let gap = distance(&model, operands[0], operands[1], CONTROL).unwrap();
    assert!(gap.distance <= model.precision().default_tolerance);
    let recharted = shifted_chart(&shifted_chart(&model, STOCK_ARC, TAU), TOOL_ARC, -TAU);
    for body in [stock, tool] {
        assert_full(&recharted, body);
    }
    let oracle = &fixture.expected.results["default"];
    let expected_blocks = [(STOCK_JOIN, 0), (TOOL_JOIN, 1)];
    for (model, args, expected_blocks) in [
        (&model, [stock, tool], expected_blocks),
        (
            &model,
            [tool, stock],
            [expected_blocks[1], expected_blocks[0]],
        ),
        (&recharted, [stock, tool], expected_blocks),
    ] {
        let paves = interferences(model, args[0], args[1], CONTROL).unwrap();
        let [block] = paves.blocks.as_slice() else {
            panic!("{paves}")
        };
        assert_eq!([block.a, block.b], expected_blocks);
        assert!(paves.images.is_empty(), "{paves}");
        let volume = compare_common(model, args, oracle, COMMON_BOUNDS, true);
        assert_relative(volume, oracle.volume.unwrap());
    }
}

#[test]
fn cad_recode_sketch_contact_71_resolves_gaps() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let mut recipe = fixture.recipe;
    recipe.precision.default_tolerance *= 2.0;
    let loose = corpus::inputs_for_step(NAME, &recipe, &recipe.result).unwrap();
    let (_, loose_tool) = loose.operands().unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, _) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let (tool, _) = model.import(&loose.model, loose_tool).unwrap();
    let narrow = model.edge(STOCK_JOIN).unwrap().tolerance();
    assert!(
        model
            .edges(tool)
            .unwrap()
            .iter()
            .all(|e| model.edge(e.id).unwrap().tolerance() > narrow)
    );
    let ulp = 18.0_f64.next_up() - 18.0;
    for (steps, expect_block, expect_common) in [
        (-512.0, false, false),
        (-4.0, true, true),
        (4.0, true, true),
        (512.0, false, true),
    ] {
        let offset = steps * ulp;
        assert!(offset.abs() < narrow);
        let pose = Isometry::from_translation(Vec3::new(offset, 0.0, 0.0));
        let (shifted, _) = transform(&mut model, tool, &pose, CONTROL).unwrap();
        assert_full(&model, shifted);
        let paves = interferences(&model, stock, shifted, CONTROL).unwrap();
        assert_eq!(
            paves.blocks.iter().any(|b| b.a.0 == STOCK_JOIN),
            expect_block,
            "{paves}"
        );
        if expect_common {
            compare_common(
                &model,
                [stock, shifted],
                &fixture.expected.results["default"],
                COMMON_BOUNDS,
                false,
            );
        } else {
            let query = interference(&model, stock, shifted, CONTROL).unwrap_err();
            let public = common(&mut model.clone(), stock, shifted, CONTROL).unwrap_err();
            assert_eq!(query, public);
            assert!(
                matches!(
                    &query,
                    OpError::Degenerate {
                        reason: Reason::Boolean(BooleanReason::TangentContact),
                        entities,
                    } if entities.iter().any(|e| e.id == STOCK_JOIN.into())
                ),
                "{query}"
            );
        }
    }
}

#[test]
fn cad_recode_sketch_contact_71_rolls_back() {
    let dir = fixtures::corpus_root().join(NAME);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let model = inputs.model;
    assert_stops(&model, |m, c| common(m, a, b, c), None);
    let [a_shape, b_shape] = [a, b].map(|body| Operand::Shape(body.into()));
    let distance_steps = AtomicU64::new(0);
    let count = || {
        distance_steps.fetch_add(1, Relaxed);
        false
    };
    distance(&model, a_shape, b_shape, &Control::poll(&count)).unwrap();
    assert_stops(
        &model,
        |m, c| interference(m, a, b, c),
        Some(distance_steps.load(Relaxed) - 1),
    );
}

fn check_cut_refusal(
    model: &mut Model,
    stock: Body,
    tool: Body,
    control: &Control<'_>,
) -> Result<(), OpError> {
    let before = native::to_bytes(model).unwrap();
    let error = cut(model, stock, tool, control).unwrap_err();
    if matches!(error, OpError::Interrupted(_)) {
        return Err(error);
    }
    assert_eq!(
        error,
        OpError::Degenerate {
            reason: Reason::Input(InputReason::NonManifold),
            entities: vec![Shape::from(Edge::forward(STOCK_JOIN))],
        }
    );
    assert_eq!(native::to_bytes(model).unwrap(), before);
    Ok(())
}

#[test]
fn cad_recode_sketch_contact_71_refuses_same_lump_cut() {
    let dir = fixtures::corpus_root().join(NAME);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    // Count polls to the checked refusal, then exercise the last poll and retry.
    assert_stops(
        &inputs.model,
        |model, control| check_cut_refusal(model, stock, tool, control),
        None,
    );
}

fn cut_oracle(dir: &Path) -> fixtures::Expected {
    serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap()
}

fn compare_cut(
    model: &Model,
    [stock, tool]: [Body; 2],
    oracle: &fixtures::Measured,
    common_volume: f64,
) {
    let mut model = model.clone();
    let (body, provenance) = cut(&mut model, stock, tool, CONTROL).unwrap();
    let cut_volume = check_round_trip(&model, body, &provenance, oracle, CUT_BOUNDS);
    let stock_volume = mass_properties(&model, stock, CONTROL).unwrap().volume;
    assert_relative(cut_volume + common_volume, stock_volume);
}

#[test]
fn cad_recode_sketch_contact_71_cuts_at_signed_offsets() {
    let dir = fixtures::corpus_root().join(NAME);
    let common_oracle = fixtures::load(&dir).unwrap().expected;
    let cut_oracle = cut_oracle(&dir);
    // Open CASCADE BRepBndLib::AddOptimal without triangulation or tolerance padding.
    for (variant, bounds) in [
        (
            "opening",
            [[4.994_285_714_285_714, -18.0, -29.0], [29.99, 24.0, 28.0]],
        ),
        ("clearance", [[5.01, -18.0, -29.0], [30.01, 24.0, 28.0]]),
    ] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (stock, tool) = inputs.operands().unwrap();
        let args = [stock, tool];
        let volume = compare_common(
            &inputs.model,
            args,
            &common_oracle.results[variant],
            bounds,
            false,
        );
        compare_cut(&inputs.model, args, &cut_oracle.results[variant], volume);
    }
}

pub(super) fn desired_cut(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let args = [stock, tool];
    let fixture = fixtures::load(&dir).unwrap();
    let common = compare_common(
        &inputs.model,
        args,
        &fixture.expected.results["default"],
        COMMON_BOUNDS,
        true,
    );
    compare_cut(
        &inputs.model,
        args,
        &cut_oracle(&dir).results["default"],
        common,
    );
}

pub(super) fn solid_probe() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    assert_full(&model, stock);
    assert_full(&model, tool);
    check_cut_refusal(&mut model, stock, tool, CONTROL).unwrap();
    let mut profile = inputs.profiles["pocket"].clone();
    profile.plane = inputs.profiles["outline"].plane;
    let (clipped, provenance) = extrude(&mut model, &profile, -Vec3::z(), 57.0, CONTROL).unwrap();
    assert_full(&model, clipped);
    let bytes = body_bytes::write(&model, clipped, &provenance).unwrap();
    let mut read_back = Model::default();
    let imported = body_bytes::read(&mut read_back, &bytes, CONTROL).unwrap();
    assert_full(&read_back, imported.body);
    let common = mass_properties(&model, clipped, CONTROL).unwrap();
    let common_oracle = &fixture.expected.results["default"];
    assert_relative(common.volume, common_oracle.volume.unwrap());
    assert_relative(common.area, common_oracle.area.unwrap());
    let bounds = assert_extents(&model, clipped, COMMON_BOUNDS);
    assert!(
        (common.centroid - Point3::from(common_oracle.centroid.unwrap())).norm()
            <= RELATIVE_LIMIT * bounds.diagonal()
    );
    assert_probes(&model, clipped, &common_oracle.probes);

    let cut_oracle = cut_oracle(&dir);
    let expected = &cut_oracle.results["default"];
    let stock_mass = mass_properties(&model, stock, CONTROL).unwrap();
    let (boundary, caps) = reconstruct_cut(&mut model, stock, clipped);
    assert_ruling_sectors_rejoin(&model, boundary, caps);
    let [shell] = model.shells(boundary).unwrap().try_into().unwrap();
    let report = check(&model, boundary, Level::Full);
    assert_eq!(
        report.violations(),
        [Violation::EdgeUses {
            shell: shell.id,
            edge: STOCK_JOIN,
            fault: EdgeUseFault::Count { coedges: 4 }
        }],
        "{report}"
    );
    assert!(report.unchecked().is_empty(), "{report}");
    let line = report.euler().unwrap();
    let cut_lumps = lumps(&model, boundary).unwrap();
    assert_eq!(cut_lumps.len(), 1);
    assert!(cut_lumps[0].voids.is_empty());
    assert_eq!(
        expected.counts,
        fixtures::Counts {
            vertices: line.vertices,
            edges: line.edges,
            faces: line.faces,
            loops: line.loops,
            shells: line.shells,
            solids: cut_lumps.len(),
        }
    );
    let volume = stock_mass.volume - common.volume;
    let centroid = (stock_mass.centroid.coords * stock_mass.volume
        - common.centroid.coords * common.volume)
        / volume;
    let area: f64 = model
        .faces(boundary)
        .unwrap()
        .into_iter()
        .map(|face| face_surface_properties(&model, face, CONTROL).unwrap().area)
        .sum();
    let bounds = assert_extents(&model, boundary, CUT_BOUNDS);
    assert_relative(volume, expected.volume.unwrap());
    assert_relative(area, expected.area.unwrap());
    assert!(
        (centroid - Point3::from(expected.centroid.unwrap()).coords).norm()
            <= RELATIVE_LIMIT * bounds.diagonal()
    );
    assert_probes(&model, boundary, &expected.probes);
}

fn assert_probes(model: &Model, body: Body, probes: &[fixtures::ProbeResult]) {
    for probe in probes {
        let class = match classify_point(model, body, Point3::from(probe.point)).unwrap() {
            Classification::Inside => fixtures::Class::In,
            Classification::On(_) => fixtures::Class::On,
            Classification::Outside => fixtures::Class::Out,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}
