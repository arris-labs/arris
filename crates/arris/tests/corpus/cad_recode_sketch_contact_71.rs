use std::collections::{BTreeMap, BTreeSet};

use arris::Control;
use arris::check::{Classification, EdgeUseFault, Level, Violation, check, classify_point, lumps};
use arris::geom::Surface;
use arris::io::{body as body_bytes, native};
use arris::math::{Aabb, Point3, Vec3, real};
use arris::ops::boolean::interferences;
use arris::ops::measure::{face_surface_properties, mass_properties};
use arris::ops::query::{Operand, distance, interference, tight_bounds};
use arris::ops::{BooleanReason, OpError, Reason, cut, extrude};
use arris::topo::{Body, Edge, EdgeId, Face, FaceId, Model, Orientation, Shape, Shell, entity};
use arris_debug::{corpus, fixtures};

const NAME: &str = "regression/cad-recode-sketch-contact-71";
const CONTROL: &Control<'_> = &Control::NONE;
const STOCK_JOIN: EdgeId = EdgeId::new(49, 0);
const TOOL_JOIN: EdgeId = EdgeId::new(83, 0);
const STOCK_ARC: FaceId = FaceId::new(12, 0);
const TOOL_PLANE: FaceId = FaceId::new(23, 0);
const RELATIVE_LIMIT: f64 = 1e-9;
const EXTENT_LIMIT: f64 = 1e-6;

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

pub(super) fn solid_probe() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    for body in [stock, tool] {
        assert_full(&model, body);
    }
    let operands = [stock, tool].map(|body| Operand::Shape(body.into()));
    let gap = distance(&model, operands[0], operands[1], CONTROL).unwrap();
    assert!(gap.distance <= model.precision().default_tolerance);
    let paves = interferences(&model, stock, tool, CONTROL).unwrap();
    let [image] = paves.images.as_slice() else {
        panic!("{paves}")
    };
    assert!(paves.blocks.is_empty());
    assert_eq!((image.edge, image.index), (TOOL_JOIN, 1));
    assert_eq!(paves.pairs[image.pair].a, STOCK_ARC);
    let expected_error = OpError::Degenerate {
        entities: vec![
            Shape::from(Face::forward(STOCK_ARC)),
            Shape::from(Edge::forward(STOCK_JOIN)),
            Shape::from(Face::forward(TOOL_PLANE)),
        ],
        reason: Reason::Boolean(BooleanReason::TangentContact),
    };
    let before = native::to_bytes(&model).unwrap();
    assert_eq!(
        interference(&model, stock, tool, CONTROL).unwrap_err(),
        expected_error
    );
    assert_eq!(
        arris::ops::common(&mut model, stock, tool, CONTROL).unwrap_err(),
        expected_error
    );
    assert_eq!(
        cut(&mut model, stock, tool, CONTROL).unwrap_err(),
        expected_error
    );
    assert_eq!(native::to_bytes(&model).unwrap(), before);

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
    let bounds = assert_extents(&model, clipped, [[5.0, -18.0, -29.0], [30.0, 24.0, 28.0]]);
    assert!(
        (common.centroid - Point3::from(common_oracle.centroid.unwrap())).norm()
            <= RELATIVE_LIMIT * bounds.diagonal()
    );
    assert_probes(&model, clipped, &common_oracle.probes);

    let cut_oracle: fixtures::Expected =
        serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap();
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
    let bounds = assert_extents(
        &model,
        boundary,
        [[-44.0, -50.0, -29.0], [44.0, 28.0, 28.0]],
    );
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
