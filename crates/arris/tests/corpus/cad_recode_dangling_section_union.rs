use arris::Control;
use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::SurfaceKind;
use arris::io::step;
use arris::math::Point3;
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

        let text = step::write(&model, &[body]).unwrap();
        let mut read = Model::default();
        let options = step::ReadOptions {
            heal: step::Heal::Off,
            ..Default::default()
        };
        let back = step::read(&mut read, &text, &options, &Control::NONE).unwrap();
        let [solid] = &back.solids[..] else {
            panic!("{variant} must write one solid");
        };
        let body = solid.result.as_ref().unwrap().body;
        let report = check(&read, body, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{variant}: {report}"
        );
        assert_eq!(report.euler().unwrap().genus, 0);
        assert_eq!(lumps(&read, body).unwrap().len(), 1);
    }
}
