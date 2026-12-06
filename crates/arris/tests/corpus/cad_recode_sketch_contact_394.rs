use arris::Control;
use arris::check::{Classification, Level, check, classify_point, lumps};
use arris::geom::profile::{Profile, ProfileLoop, ProfileSegment};
use arris::io::native;
use arris::math::{Frame, Point2, Point3, Vec3, real::powi};
use arris::ops::boolean::interferences;
use arris::ops::measure::mass_properties;
use arris::ops::query::{Interference, interference};
use arris::ops::{common, cut, extrude};
use arris::topo::{Body, Model, entity};
use arris_debug::{corpus, fixtures};

const NAME: &str = "regression/cad-recode-sketch-contact-394";
const CONTROL: &Control<'_> = &Control::NONE;

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

pub(super) fn operations(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (stock, tool) = inputs.operands().unwrap();
    let mut model = inputs.model;
    for body in [stock, tool] {
        assert_full(&model, body);
    }
    let paves = interferences(&model, stock, tool, CONTROL).unwrap();
    let before = native::to_bytes(&model).unwrap();
    let query = interference(&model, stock, tool, CONTROL);
    assert_eq!(native::to_bytes(&model).unwrap(), before);
    let shared = common(&mut model, stock, tool, CONTROL);
    let kept = cut(&mut model, stock, tool, CONTROL);
    assert!(
        query.is_ok() && shared.is_ok() && kept.is_ok(),
        "interference {query:?}\ncommon {shared:?}\ncut {kept:?}\n{paves}"
    );
    let query = query.unwrap();
    let Interference::Overlapping {
        volume,
        a_in_b: false,
        b_in_a: false,
    } = query
    else {
        panic!("expected overlap without containment, got {query:?}");
    };
    let (body, _) = shared.unwrap();
    assert_eq!(
        volume.to_bits(),
        mass_properties(&model, body, CONTROL)
            .unwrap()
            .volume
            .to_bits()
    );
    super::run(name);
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
fn cad_recode_sketch_contact_394_lumps() {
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
    let oracle: fixtures::Expected =
        serde_json::from_slice(&std::fs::read(dir.join("cut-expected.json")).unwrap()).unwrap();
    let expected = &oracle.results["default"];
    let tolerance = fixtures::load(&dir).unwrap().recipe.tolerances;
    // Per-solid measurements of the pinned Open CASCADE prefix STEP.
    let regions = [(lower, 6253.945035500779), (upper, 37.130528372545896)];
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
