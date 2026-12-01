use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::FRAC_PI_3;
use std::sync::atomic::{AtomicU64, Ordering};

use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::Curve;
use arris::io::{body as body_bytes, native};
use arris::math::{Isometry, Point3, UnitVec3, Vec3, nalgebra::UnitQuaternion};
use arris::ops::measure::mass_properties;
use arris::ops::{Control, OpError, Stop, boolean::interferences_many, cut_many, transform};
use arris::topo::{Body, EntityId, FaceId, Model, Origin, Provenance, Shape, provenance::audit};
use arris_debug::{corpus, fixtures};

use super::cad_recode_edge_vertex_contact::translate_cylinder_charts;

pub(super) fn duplicate_curve(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tools) = inputs.cut_operands().unwrap();
    let tools: [Body; 2] = tools.try_into().unwrap();
    let [first, second] = tools;
    let measure = &fixture.expected.results["default"];

    check_interruption(&inputs.model, stock, tools);

    let mut model = inputs.model.clone();
    let record = cut_reused(&mut model, stock, tools, measure, Isometry::identity());
    let mut repeated = inputs.model.clone();
    let repeated_record = cut_reused(&mut repeated, stock, tools, measure, Isometry::identity());
    assert_eq!(record, repeated_record);
    assert_eq!(
        native::to_bytes(&model).unwrap(),
        native::to_bytes(&repeated).unwrap()
    );

    let mut reversed = inputs.model.clone();
    let reverse_record = cut_reused(
        &mut reversed,
        stock,
        [second, first],
        measure,
        Isometry::identity(),
    );
    assert_eq!(
        record.deleted().collect::<BTreeSet<_>>(),
        reverse_record.deleted().collect()
    );
    // Both calls start with the same source IDs. Compare the output
    // kinds for each source and the actual source faces of both rulings.
    let history = |p: &Provenance| {
        p.origins_recorded()
            .map(|origin| {
                let kinds = [p.modified_from(origin), p.generated_from(origin)].map(|shapes| {
                    let mut kinds: Vec<_> = shapes.iter().map(|s| s.id.kind()).collect();
                    kinds.sort_unstable();
                    kinds
                });
                (origin, kinds)
            })
            .collect::<BTreeMap<Origin, _>>()
    };
    assert_eq!(history(&record), history(&reverse_record));

    let axis = UnitVec3::new_normalize(Vec3::repeat(1.0));
    let rotation = UnitQuaternion::from_axis_angle(&axis, 0.2);
    // Move the negative-x ruling to the world origin, where its computed
    // line origins cancel despite rounding at the scale of the surfaces.
    let radius = fixture.recipe.params["radius"];
    let offset = fixture.recipe.params["offset"];
    let ruling_x = (radius * radius - offset * offset).sqrt();
    let poses = [
        Isometry::new(
            UnitQuaternion::from_axis_angle(&axis, FRAC_PI_3),
            Vec3::new(7.0, -4.0, 11.0),
        ),
        Isometry::new(rotation, rotation * Vec3::new(ruling_x, 0.0, 0.0)),
    ];
    for pose in poses {
        let [posed_stock, posed_first, posed_second] = [stock, first, second]
            .map(|b| transform(&mut model, b, &pose, &Control::NONE).unwrap().0);
        cut_reused(
            &mut model,
            posed_stock,
            [posed_first, posed_second],
            measure,
            pose,
        );
    }

    let chart_first = translate_cylinder_charts(&mut model, first);
    let chart_second = translate_cylinder_charts(&mut model, second);
    let chart_second = translate_cylinder_charts(&mut model, chart_second);
    cut_reused(
        &mut model,
        stock,
        [chart_first, chart_second],
        measure,
        Isometry::identity(),
    );

    let mut loose = fixture.recipe.clone();
    loose.precision.default_tolerance *= 4.0;
    let loose = corpus::inputs_for_step(name, &loose, "result").unwrap();
    let (_, loose_tools) = loose.cut_operands().unwrap();
    let loose_tools: [Body; 2] = loose_tools.try_into().unwrap();
    let [loose_first, loose_second] = loose_tools.map(|body| {
        let bytes = body_bytes::write(&loose.model, body, &Provenance::new()).unwrap();
        body_bytes::read(&mut model, &bytes, &Control::NONE)
            .unwrap()
            .body
    });
    for tools in [[loose_first, second], [first, loose_second]] {
        cut_reused(&mut model, stock, tools, measure, Isometry::identity());
    }

    // These are the same two blind pockets away from the stock end.
    // The overlap has two distinct wall sections; separation has none.
    for (variant, expected_sections) in [("interior-overlap", 2), ("separated", 0)] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (stock, tools) = inputs.cut_operands().unwrap();
        let tools: [Body; 2] = tools.try_into().unwrap();
        let mut model = inputs.model;
        let operands = [stock, tools[0], tools[1]];
        for body in operands {
            full(&model, body);
        }
        let i = interferences_many(&model, &operands, &Control::NONE).unwrap();
        let sections: Vec<_> = i
            .curves
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                i.pairs[c.pair].operands == [1, 2] && matches!(c.curve, Curve::Line { .. })
            })
            .flat_map(|(k, c)| c.edges.iter().map(move |&edge| (k, edge)))
            .collect();
        assert_eq!(sections.len(), expected_sections, "{variant}\n{i}");
        for (k, edge) in sections {
            assert_eq!(i.sections[edge].curve, k, "{variant}\n{i}");
        }
        let (result, record) = cut_many(&mut model, stock, &tools, &Control::NONE).unwrap();
        check_result(
            &model,
            operands,
            result,
            &record,
            &fixture.expected.results[variant],
            Isometry::identity(),
        );
    }
}

fn cut_reused(
    model: &mut Model,
    stock: Body,
    [first, second]: [Body; 2],
    expected: &fixtures::Measured,
    pose: Isometry,
) -> Provenance {
    let operands = [stock, first, second];
    for body in operands {
        full(model, body);
    }
    let wall = |body| {
        model
            .faces(body)
            .unwrap()
            .iter()
            .find(|f| {
                matches!(
                    model.surface(model.face(f.id).unwrap().surface()).unwrap(),
                    arris::geom::Surface::Cylinder { .. }
                )
            })
            .unwrap()
            .id
    };
    let walls = [wall(first), wall(second)];
    let i = interferences_many(model, &operands, &Control::NONE).unwrap();
    let mut triples = Vec::new();
    for (k, c) in i.curves.iter().enumerate() {
        let pair = &i.pairs[c.pair];
        for &edge in &c.edges {
            let s = &i.sections[edge];
            if s.curve == k {
                continue;
            }
            assert_eq!([pair.a, pair.b], walls, "{i}");
            let owner = &i.curves[s.curve];
            let owned = &i.pairs[owner.pair];
            assert_eq!(owned.operands, [0, 1], "{i}");
            assert_eq!(owned.b, walls[0], "{i}");
            let [added] = s.shared.as_slice() else {
                panic!("expected one additional chart incidence:\n{i}");
            };
            assert_eq!(added.face, walls[1]);
            assert_eq!(i.pairs[added.pair].a, owned.a);
            triples.push((
                owner.curve.point(s.range.midpoint()),
                [owned.a, pair.a, pair.b],
            ));
        }
    }
    assert_eq!(triples.len(), 2, "{i}");
    let (result, record) = cut_many(model, stock, &[first, second], &Control::NONE).unwrap();
    check_result(model, operands, result, &record, expected, pose);
    for (point, faces) in triples {
        let Classification::On(
            edge @ Shape {
                id: EntityId::Edge(_),
                ..
            },
        ) = classify_point(model, result, point).unwrap()
        else {
            panic!("expected a result edge at the shared section {point}");
        };
        let source_faces: BTreeSet<FaceId> = record
            .origins_recorded()
            .filter_map(|origin| {
                let Origin::Entity(Shape {
                    id: EntityId::Face(face),
                    ..
                }) = origin
                else {
                    return None;
                };
                record
                    .generated_from(origin)
                    .iter()
                    .any(|out| out.id == edge.id)
                    .then_some(face)
            })
            .collect();
        assert_eq!(source_faces, BTreeSet::from(faces));
    }
    record
}

fn check_result(
    model: &Model,
    operands: [Body; 3],
    result: Body,
    record: &Provenance,
    expected: &fixtures::Measured,
    pose: Isometry,
) {
    full(model, result);
    audit(model, &operands, result, record).unwrap();
    let bytes = body_bytes::write(model, result, record).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let imported = body_bytes::read(&mut read, &bytes, &Control::NONE).unwrap();
    assert_eq!(&imported.provenance, record);
    full(&read, imported.body);
    let measure = mass_properties(&read, imported.body, &Control::NONE).unwrap();
    let want_volume = expected.volume.unwrap();
    let want_area = expected.area.unwrap();
    let want_centroid = pose.apply(Point3::from(expected.centroid.unwrap()));
    assert!(
        (measure.volume - want_volume).abs() <= 1e-9 * want_volume,
        "volume {} against {want_volume}",
        measure.volume,
    );
    assert!(
        (measure.area - want_area).abs() <= 1e-9 * want_area,
        "area {} against {want_area}",
        measure.area,
    );
    assert!(
        (measure.centroid - want_centroid).norm() <= model.precision().default_tolerance,
        "centroid {} against {want_centroid}",
        measure.centroid,
    );
    for probe in &expected.probes {
        let point = pose.apply(Point3::from(probe.point));
        let class = match classify_point(&read, imported.body, point).unwrap() {
            Classification::Inside => fixtures::Class::In,
            Classification::Outside => fixtures::Class::Out,
            Classification::On(_) => fixtures::Class::On,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}

fn full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(model, body).unwrap().len(), 1);
}

fn check_interruption(input: &Model, stock: Body, tools: [Body; 2]) {
    let ticks = AtomicU64::new(0);
    let count = || {
        ticks.fetch_add(1, Ordering::Relaxed);
        false
    };
    let operands = [stock, tools[0], tools[1]];
    interferences_many(input, &operands, &Control::poll(&count)).unwrap();
    let mut model = input.clone();
    let before = native::to_bytes(&model).unwrap();
    // Exercise every preparation tick, including the two comparisons
    // of an incoming block with its already written chart incidences.
    for at in 0..ticks.load(Ordering::Relaxed) {
        let polls = AtomicU64::new(0);
        let stop = || polls.fetch_add(1, Ordering::Relaxed) >= at;
        for (control, cause) in [
            (Control::budget(at), Stop::Budget),
            (Control::poll(&stop), Stop::Poll),
        ] {
            let Err(OpError::Interrupted(interrupted)) =
                cut_many(&mut model, stock, &tools, &control)
            else {
                panic!("expected interruption at tick {at}");
            };
            assert_eq!(interrupted.by, cause);
            if cause == Stop::Budget {
                assert_eq!(interrupted.steps, at);
            }
            assert_eq!(native::to_bytes(&model).unwrap(), before);
        }
    }
}
