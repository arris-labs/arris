use arris::Control;
use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::{Surface, SurfaceKind};
use arris::io::step;
use arris::math::{Frame, Point3, Vec3};
use arris::ops::{common, cut, primitive_box, split};
use arris::topo::{Body, Edge, EntityId, Model, Orientation, Shape};
use arris_debug::{corpus, fixtures};

/// The two cylindrical section edges and the two rim pieces meet in one
/// vertex fan. The covered ruling is in the cap interior.
pub(super) fn tangent_rim(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        let inputs = corpus::inputs(&dir, &variant).unwrap();
        let (a, b) = inputs.operands().unwrap();
        let mut model = inputs.model.clone();
        let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
        let body = result.body;
        if variant == "default" {
            let wall = |body: Body| {
                let face = model
                    .faces(body)
                    .unwrap()
                    .into_iter()
                    .find(|f| {
                        let face = model.face(f.id).unwrap();
                        model.surface(face.surface()).unwrap().kind() == SurfaceKind::Cylinder
                    })
                    .unwrap();
                Shape::new(face.id, Orientation::Forward)
            };
            let contact = Point3::new(0.0, 0.0, 2.0);
            let Classification::On(Shape {
                id: EntityId::Edge(rim),
                ..
            }) = classify_point(&model, a, contact).unwrap()
            else {
                panic!("the contact must be on the target rim");
            };
            let Classification::On(Shape {
                id: EntityId::Vertex(pave),
                ..
            }) = classify_point(&model, body, contact).unwrap()
            else {
                panic!("the contact must be a result vertex");
            };
            let from_rim = result
                .provenance
                .modified_from(Shape::new(rim, Orientation::Forward));
            assert_eq!(from_rim.len(), 2);
            let from_walls = result.provenance.generated_pair(wall(a), wall(b));
            let from_walls: Vec<_> = from_walls
                .into_iter()
                .filter_map(|s| Edge::try_from(s).ok())
                .collect();
            assert_eq!(from_walls.len(), 2);
            for edge in from_rim
                .iter()
                .map(|&s| Edge::try_from(s).unwrap())
                .chain(from_walls)
            {
                let entity = model.edge(edge.id).unwrap();
                assert!([entity.start(), entity.end()].contains(&pave));
                assert_eq!(model.edge_uses(edge.id).unwrap().len(), 2);
            }
            assert!(matches!(
                classify_point(&model, body, Point3::new(0.0, 0.0, 0.5)).unwrap(),
                Classification::On(Shape {
                    id: EntityId::Face(_),
                    ..
                })
            ));
        }

        let (read, body) = read_solid(&model, body);
        assert_one_lump(&read, body, &variant);
    }
}

fn read_solid(model: &Model, body: Body) -> (Model, Body) {
    let text = step::write(model, &[body]).unwrap();
    let mut read = Model::default();
    let options = step::ReadOptions {
        heal: step::Heal::Off,
        ..Default::default()
    };
    let back = step::read(&mut read, &text, &options, &Control::NONE).unwrap();
    let [solid] = &back.solids[..] else {
        panic!("expected one STEP solid");
    };
    (read, solid.result.as_ref().unwrap().body)
}

fn assert_one_lump(model: &Model, body: Body, case: &str) {
    let report = check(model, body, Level::Full);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{case}: {report}"
    );
    assert_eq!(report.euler().unwrap().genus, 0, "{case}");
    assert_eq!(lumps(model, body).unwrap().len(), 1, "{case}");
}

/// A fuse with a tangent rim remains operable when a subsequent cut
/// misses the two wall pieces meeting at the cusp.
pub(super) fn retained_rim(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (union, cutter) = inputs.operands().unwrap();
    let mut model = inputs.model;
    let (result, provenance) = cut(&mut model, union, cutter, &Control::NONE).unwrap();
    assert_one_lump(&model, result, "cut");
    let retained = model.faces(result).unwrap();
    let receiving_walls: Vec<_> = model
        .faces(union)
        .unwrap()
        .into_iter()
        .filter(|f| {
            let face = model.face(f.id).unwrap();
            matches!(model.surface(face.surface()).unwrap(), Surface::Cylinder { frame, .. }
                if frame.z().into_inner() == -Vec3::y())
        })
        .collect();
    assert_eq!(receiving_walls.len(), 2);
    for wall in receiving_walls {
        assert!(retained.contains(&wall));
        let source = Shape::new(wall.id, Orientation::Forward);
        assert!(provenance.modified_from(source).is_empty());
        assert!(!provenance.is_deleted(source));
    }

    let (read, read_result) = read_solid(&model, result);
    assert_one_lump(&read, read_result, "STEP of cut");
    let (mut read, read_union) = read_solid(&model, union);
    let (read_cutter, _) = primitive_box(
        &mut read,
        Point3::new(-6.0, -11.0, 2.5),
        Point3::new(6.0, 1.0, 4.0),
        &Control::NONE,
    )
    .unwrap();
    let (read_result, _) = cut(&mut read, read_union, read_cutter, &Control::NONE).unwrap();
    assert_one_lump(&read, read_result, "cut after STEP");

    let (top, _) = common(&mut model, union, cutter, &Control::NONE).unwrap();
    assert_one_lump(&model, top, "common");
    let plane = Frame::from_z(Point3::new(0.0, 0.0, 2.5), Vec3::z()).unwrap();
    let halves = split(&mut model, union, &plane, &Control::NONE).unwrap();
    assert_one_lump(&model, halves.positive, "positive split");
    assert_one_lump(&model, halves.negative, "negative split");
    super::run(name);
}
