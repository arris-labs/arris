use std::collections::BTreeSet;
use std::f64::consts::TAU;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use arris::Control;
use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::Surface;
use arris::geom::profile::{Profile, ProfileLoop, ProfileSegment};
use arris::io::{body as body_bytes, native};
use arris::math::{Frame, Isometry, Point2, Point3, Vec3, real::powi};
use arris::ops::boolean::interferences;
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, Operand, distance, interference};
use arris::ops::{BooleanReason, OpError, Reason, common, cut, extrude, primitive_box, transform};
use arris::topo::provenance::Provenance;
use arris::topo::{Body, Edge, EdgeId, EntityId, Model, Shape, Vertex, VertexId, entity};
use arris_debug::{corpus, fixtures};

use super::cad_recode_edge_vertex_contact::lump_contacts;
use super::cad_recode_sketch_contact_366::assert_stops;

const NAME: &str = "boolean/cad-recode-sketch-contact-394";
const CONTROL: &Control<'_> = &Control::NONE;
const STOCK_JOIN: EdgeId = EdgeId::new(4, 0);
const TOOL_CORNER: EdgeId = EdgeId::new(17, 0);
const RULING: Point3 = Point3::new(24.0, 17.0, 4.0);
// Per-solid measurements of the pinned Open CASCADE prefix STEP.
const LUMP_VOLUMES: [f64; 2] = [6253.945035500779, 37.130528372545896];

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn overlap(query: Interference) -> f64 {
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = query
    else {
        panic!("expected overlap without containment, got {query:?}");
    };
    volume
}

fn modified_ids(provenance: &Provenance, source: Shape) -> BTreeSet<EntityId> {
    provenance
        .modified_from(source)
        .iter()
        .map(|shape| shape.id)
        .collect()
}

fn ruling_vertices(model: &Model, edge: EdgeId, tolerance: f64) -> [VertexId; 2] {
    let edge = model.edge(edge).unwrap();
    let mut vertices = [edge.start(), edge.end()];
    vertices.sort_by(|a, b| {
        model
            .vertex(*a)
            .unwrap()
            .point()
            .z
            .total_cmp(&model.vertex(*b).unwrap().point().z)
    });
    for (vertex, z) in vertices.into_iter().zip([-9.0, 17.0]) {
        let point = model.vertex(vertex).unwrap().point();
        assert!((point - Point3::new(RULING.x, RULING.y, z)).norm() <= tolerance);
    }
    vertices
}

fn assert_vertex_provenance(
    model: &Model,
    provenance: &Provenance,
    copies: &[[VertexId; 2]],
    tolerance: f64,
) {
    for (end, source) in ruling_vertices(model, STOCK_JOIN, tolerance)
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            modified_ids(provenance, Shape::from(Vertex::forward(source))),
            copies.iter().map(|vertices| vertices[end].into()).collect()
        );
    }
}

fn compare_result(
    fixture: &fixtures::Fixture,
    variant: &str,
    expected: &fixtures::Measured,
    model: Model,
    args: [Body; 2],
    (body, provenance): (Body, Provenance),
) {
    let result = fixture.recipe.result.clone();
    let chain = corpus::Chain {
        model,
        steps: [(
            result.clone(),
            corpus::Made {
                body,
                provenance,
                inputs: args.to_vec(),
                outputs: vec![body],
            },
        )]
        .into(),
        profiles: Default::default(),
        result,
        params: fixture.recipe.params_of(variant).unwrap(),
        variant: variant.into(),
    };
    corpus::stages(fixture, &chain, expected).unwrap();
}

fn compare_common(
    model: &Model,
    args: [Body; 2],
    fixture: &fixtures::Fixture,
    variant: &str,
) -> f64 {
    let [a, b] = args;
    let before = native::to_bytes(model).unwrap();
    let volume = overlap(interference(model, a, b, CONTROL).unwrap());
    assert_eq!(native::to_bytes(model).unwrap(), before);
    let mut model = model.clone();
    let (body, provenance) = common(&mut model, a, b, CONTROL).unwrap();
    assert_eq!(
        volume.to_bits(),
        mass_properties(&model, body, CONTROL)
            .unwrap()
            .volume
            .to_bits()
    );
    assert_full(&model, body);
    if variant == "default" {
        let Classification::On(Shape {
            id: EntityId::Edge(edge),
            ..
        }) = classify_point(&model, body, RULING).unwrap()
        else {
            panic!("the common must keep the shared ruling");
        };
        for source in [STOCK_JOIN, TOOL_CORNER] {
            assert_eq!(
                modified_ids(&provenance, Shape::from(Edge::forward(source))),
                [edge.into()].into()
            );
        }
        let tolerance = fixture.recipe.tolerances.probe;
        assert_vertex_provenance(
            &model,
            &provenance,
            &[ruling_vertices(&model, edge, tolerance)],
            tolerance,
        );
    }
    let bytes = body_bytes::write(&model, body, &provenance).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let back = body_bytes::read(&mut read, &bytes, CONTROL).unwrap();
    assert_eq!(back.provenance, provenance);
    assert_full(&read, back.body);
    compare_result(
        fixture,
        variant,
        &fixture.expected.results[variant],
        model,
        args,
        (body, provenance),
    );
    volume
}

fn cut_oracle(dir: &Path) -> fixtures::Expected {
    serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap()
}

fn cut_contacts(
    model: &Model,
    body: Body,
    expected: &fixtures::Measured,
    volume_rel: f64,
) -> [EdgeId; 2] {
    let partition = lumps(model, body).unwrap();
    let [first, second] = partition.as_slice() else {
        panic!("the cut must leave two lumps");
    };
    let mut model = model.clone();
    let bodies = [first, second].map(|lump| {
        assert!(lump.voids.is_empty());
        Body::forward(model.raw().add_body(entity::Body::solid(vec![lump.outer])))
    });
    // The per-lump Full checks include S2's opposite coedge uses.
    let contacts = lump_contacts(&model, bodies, &expected.probes, LUMP_VOLUMES, volume_rel);
    assert_eq!(contacts.len(), 1);
    contacts.into_iter().next().unwrap()
}

fn compare_cut(
    fixture: &fixtures::Fixture,
    variant: &str,
    mut expected: fixtures::Measured,
    mut model: Model,
    [stock, tool]: [Body; 2],
    shared_volume: f64,
) {
    let (body, provenance) = cut(&mut model, stock, tool, CONTROL).unwrap();
    let tolerances = fixture.recipe.tolerances;
    let stock_volume = mass_properties(&model, stock, CONTROL).unwrap().volume;
    let cut_volume = mass_properties(&model, body, CONTROL).unwrap().volume;
    assert!(((shared_volume + cut_volume) / stock_volume - 1.0).abs() <= tolerances.volume_rel);
    assert_full(&model, body);
    let bytes = body_bytes::write(&model, body, &provenance).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let back = body_bytes::read(&mut read, &bytes, CONTROL).unwrap();
    assert_eq!(back.provenance, provenance);
    assert_full(&read, back.body);
    if variant == "default" {
        let edges = cut_contacts(&model, body, &expected, tolerances.volume_rel);
        assert_eq!(
            modified_ids(&provenance, Shape::from(Edge::forward(STOCK_JOIN))),
            edges.map(EntityId::from).into()
        );
        assert_eq!(
            provenance
                .generated_from(Shape::from(Edge::forward(TOOL_CORNER)))
                .iter()
                .filter_map(|shape| match shape.id {
                    EntityId::Edge(edge) => Some(edge),
                    _ => None,
                })
                .collect::<BTreeSet<_>>(),
            edges.into()
        );
        assert_vertex_provenance(
            &model,
            &provenance,
            &edges.map(|edge| ruling_vertices(&model, edge, tolerances.probe)),
            tolerances.probe,
        );
        for edge in cut_contacts(&read, back.body, &expected, tolerances.volume_rel) {
            ruling_vertices(&read, edge, tolerances.probe);
        }
        // The oracle's in-memory compound shares one ruling and its two
        // endpoints. One copy per closed shell adds an edge and two vertices.
        expected.counts.edges += 1;
        expected.counts.vertices += 2;
        expected.genus = Some(0);
    }
    compare_result(
        fixture,
        variant,
        &expected,
        model,
        [stock, tool],
        (body, provenance),
    );
}

fn shifted_chart(model: &Model, stock: Body) -> Model {
    let mut ids = BTreeSet::new();
    for face in model.faces(stock).unwrap() {
        let face = model.face(face.id).unwrap();
        if matches!(
            model.surface(face.surface()).unwrap(),
            Surface::Cylinder { .. }
        ) {
            ids.extend(
                face.loops()
                    .iter()
                    .flat_map(|l| l.coedges())
                    .map(|c| c.pcurve()),
            );
        }
    }
    assert_eq!(ids.len(), 8);
    let mut json: serde_json::Value =
        serde_json::from_str(&native::to_json(model).unwrap()).unwrap();
    for id in ids {
        let u = &mut json["model"]["curve2s"][id.index() as usize]["value"]["Line"]["origin"][0];
        *u = (u.as_f64().unwrap() + TAU).into();
    }
    native::from_json(&json.to_string()).unwrap()
}

pub(super) fn operations(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let cut_oracle = cut_oracle(&dir);
    let tolerance = fixture.recipe.tolerances.volume_rel;
    for variant in fixture.recipe.variant_names() {
        let inputs = corpus::inputs(&dir, &variant).unwrap();
        let (stock, tool) = inputs.operands().unwrap();
        let model = inputs.model;
        for body in [stock, tool] {
            assert_full(&model, body);
        }
        let volume = compare_common(&model, [stock, tool], &fixture, &variant);
        compare_cut(
            &fixture,
            &variant,
            cut_oracle.results[&variant].clone(),
            model.clone(),
            [stock, tool],
            volume,
        );
        if variant != "default" {
            continue;
        }
        let shifted = shifted_chart(&model, stock);
        assert_full(&shifted, stock);
        for (model, args) in [
            (&model, [stock, tool]),
            (&model, [tool, stock]),
            (&shifted, [stock, tool]),
        ] {
            let paves = interferences(model, args[0], args[1], CONTROL).unwrap();
            let [block] = paves.blocks.as_slice() else {
                panic!("{paves}")
            };
            let stock_join = (STOCK_JOIN, 0);
            let tool_corner = (TOOL_CORNER, 1);
            let expected = if args[0] == stock {
                [stock_join, tool_corner]
            } else {
                [tool_corner, stock_join]
            };
            assert_eq!([block.a, block.b], expected);
            let [image] = paves.images.as_slice() else {
                panic!("{paves}")
            };
            assert_eq!((image.edge, image.index), (EdgeId::new(5, 0), 0));
            let pair = &paves.pairs[image.pair];
            let on = if image.on == pair.operands[0] {
                pair.a
            } else {
                pair.b
            };
            assert_eq!(on.index(), 8);
        }
        let reversed = compare_common(&model, [tool, stock], &fixture, &variant);
        let recharted = compare_common(&shifted, [stock, tool], &fixture, &variant);
        for alternate in [reversed, recharted] {
            assert!((alternate / volume - 1.0).abs() <= tolerance);
        }
        compare_cut(
            &fixture,
            &variant,
            cut_oracle.results[&variant].clone(),
            shifted,
            [stock, tool],
            recharted,
        );
    }
}

#[test]
fn boolean_cad_recode_sketch_contact_394_retains_shared_stock_edge() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    let variant = "default";
    let inputs = corpus::inputs(&dir, variant).unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    assert_eq!(model.edge_uses(STOCK_JOIN).unwrap().len(), 2);
    let (notch, _) = primitive_box(
        &mut model,
        Point3::new(25.0, -6.0, -2.0),
        Point3::new(27.0, -2.0, 2.0),
        CONTROL,
    )
    .unwrap();
    let (notched, _) = cut(&mut model, stock, notch, CONTROL).unwrap();
    for body in [stock, tool, notched] {
        assert_full(&model, body);
    }
    assert!(
        model
            .edges(notched)
            .unwrap()
            .iter()
            .any(|e| e.id == STOCK_JOIN)
    );
    assert_eq!(model.edge_uses(STOCK_JOIN).unwrap().len(), 3);

    let args = [stock, tool];
    let volume = compare_common(&model, args, &fixture, variant);
    compare_cut(
        &fixture,
        variant,
        cut_oracle(&dir).results[variant].clone(),
        model,
        args,
        volume,
    );
}

#[test]
fn boolean_cad_recode_sketch_contact_394_resolves_gaps() {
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
    assert_full(&model, stock);
    let ulp = 24.0_f64.next_up() - 24.0;
    // Both signs of the small displacement are within rounding. The
    // larger displacements keep the supports distinct. In the negative
    // case the ordinary arrangement still sees a near-boundary tie.
    for (steps, expect_block, expect_overlap) in [
        (-256.0, false, false),
        (-4.0, true, true),
        (4.0, true, true),
        (256.0, false, true),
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
        let query = interference(&model, stock, shifted, CONTROL);
        let shared = common(&mut model, stock, shifted, CONTROL);
        if expect_overlap {
            let volume = overlap(query.unwrap());
            let (body, _) = shared.unwrap();
            assert_full(&model, body);
            let expected = fixture.expected.results["default"].volume.unwrap();
            assert!((volume / expected - 1.0).abs() <= recipe.tolerances.volume_rel);
            assert_eq!(
                volume.to_bits(),
                mass_properties(&model, body, CONTROL)
                    .unwrap()
                    .volume
                    .to_bits()
            );
        } else {
            let error = query.unwrap_err();
            assert!(
                matches!(
                    &error,
                    OpError::Degenerate {
                        reason: Reason::Boolean(BooleanReason::TangentContact),
                        entities,
                    } if entities.iter().any(|e| e.id == STOCK_JOIN.into())
                ),
                "{error}"
            );
            assert_eq!(shared.unwrap_err(), error);
        }
    }
}

#[test]
fn boolean_cad_recode_sketch_contact_394_rolls_back() {
    let dir = fixtures::corpus_root().join(NAME);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let model = inputs.model;
    assert_stops(&model, |m, c| common(m, a, b, c), None);
    assert_stops(&model, |m, c| cut(m, a, b, c), None);
    // The query gives each stage its own meter. Exhaust the distance
    // stage's budget and poll near the end of the entire query.
    let [a_shape, b_shape] = [a, b].map(|body| Operand::Shape(Shape::from(body)));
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

fn extrude_region(model: &mut Model, segments: Vec<ProfileSegment>) -> Body {
    let profile = Profile {
        plane: Frame::from_z(Point3::new(0.0, 0.0, -9.0), Vec3::z()).unwrap(),
        outer: ProfileLoop::Path {
            start: Point2::new(24.0, 17.0),
            segments,
        },
        holes: Vec::new(),
    };
    extrude(model, &profile, Vec3::z(), 26.0, CONTROL)
        .unwrap()
        .0
}

/// Build both boundary loops directly from the oracle's sectors.
#[test]
fn boolean_cad_recode_sketch_contact_394_lumps() {
    let mut model = Model::default();
    let start = Point2::new(24.0, 17.0);
    // The major arc has centre (24.5, 6.7). Its upper intersection
    // with x = 29 supplies the end of the surviving outer wall.
    let right = Point2::new(
        29.0,
        6.7 + (powi(0.5, 2) + powi(10.3, 2) - powi(4.5, 2)).sqrt(),
    );
    let lower = extrude_region(
        &mut model,
        vec![
            ProfileSegment::ArcTo {
                via: Point2::new(28.0, -3.0),
                to: right,
            },
            ProfileSegment::LineTo(Point2::new(29.0, -2.0)),
            ProfileSegment::LineTo(Point2::new(24.0, -2.0)),
            ProfileSegment::LineTo(start),
        ],
    );
    let upper = extrude_region(
        &mut model,
        vec![
            ProfileSegment::ArcTo {
                via: Point2::new(25.0, 18.0),
                to: Point2::new(25.0, 17.0),
            },
            ProfileSegment::LineTo(start),
        ],
    );
    let dir = fixtures::corpus_root().join(NAME);
    let oracle = cut_oracle(&dir);
    let expected = &oracle.results["default"];
    let tolerance = fixtures::load(&dir).unwrap().recipe.tolerances;
    let regions = [(lower, LUMP_VOLUMES[0]), (upper, LUMP_VOLUMES[1])];
    let shells = regions.map(|(body, volume)| {
        assert_full(&model, body);
        let actual = mass_properties(&model, body, CONTROL).unwrap().volume;
        assert!((actual / volume - 1.0).abs() <= tolerance.volume_rel);
        let [shell]: [_; 1] = model.shells(body).unwrap().try_into().unwrap();
        shell
    });
    let edge_at_contact = |body| {
        let on_ruling =
            |point: Point3| (point - Point3::new(24.0, 17.0, point.z)).norm() <= tolerance.probe;
        let contacts: Vec<_> = model
            .edges(body)
            .unwrap()
            .into_iter()
            .filter_map(|edge| {
                let entity = model.edge(edge.id).unwrap();
                let vertices = [entity.start(), entity.end()];
                let points = vertices.map(|id| model.vertex(id).unwrap().point());
                points
                    .into_iter()
                    .all(on_ruling)
                    .then_some((edge.id, vertices, points))
            })
            .collect();
        let [(edge, vertices, points)] = contacts.as_slice() else {
            panic!("expected one contact edge in {body}, got {contacts:?}")
        };
        assert_eq!(points.map(|point| point.z), [-9.0, 17.0]);
        // Full has already checked S2's opposite orientations in this shell.
        assert_eq!(model.edge_uses(*edge).unwrap().len(), 2);
        (*edge, *vertices)
    };
    let [(lower_edge, lower_vertices), (upper_edge, upper_vertices)] =
        [lower, upper].map(edge_at_contact);
    assert_ne!(lower_edge, upper_edge);
    assert!(lower_vertices.iter().all(|id| !upper_vertices.contains(id)));
    let body = Body::forward(model.raw().add_body(entity::Body::solid(shells.to_vec())));
    let mass = mass_properties(&model, body, CONTROL).unwrap();
    let volume = expected.volume.unwrap();
    let area = expected.area.unwrap();
    assert!((mass.volume / volume - 1.0).abs() <= tolerance.volume_rel);
    assert!((mass.area / area - 1.0).abs() <= tolerance.area_rel);
    let centroid = Point3::from(expected.centroid.unwrap());
    assert!((mass.centroid - centroid).norm() <= tolerance.centroid_abs);
    for model in [
        &model,
        &native::from_bytes(&native::to_bytes(&model).unwrap()).unwrap(),
    ] {
        assert_full(model, body);
        let partition = lumps(model, body).unwrap();
        assert_eq!(partition.len(), 2);
        assert!(partition.iter().all(|lump| lump.voids.is_empty()));
        for probe in &expected.probes {
            let point = Point3::from(probe.point);
            let found = match classify_point(model, body, point).unwrap() {
                Classification::Inside => fixtures::Class::In,
                Classification::Outside => fixtures::Class::Out,
                Classification::On(_) => fixtures::Class::On,
            };
            assert_eq!(found, probe.class, "{}", probe.label);
        }
    }
}
