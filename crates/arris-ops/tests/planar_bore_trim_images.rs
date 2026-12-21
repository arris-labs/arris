//! Pin the source geometry and incidence independently of trim decoding.
use arris_check::{Classification, Level, check};
use arris_debug::unmetered::{
    cut_many, extrude, mass_properties, primitive_box, primitive_cylinder,
};
use arris_geom::{Profile, ProfileLoop, ProfileSegment};
use arris_io::body;
use arris_math::{Axis, Control, Frame, Point2, Point3, Vec3};
use arris_ops::query::classify_points;
use arris_topo::{Body, Model, Provenance};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const CASES: [(&str, &[f64]); 6] = [
    ("arris-bore-cap-trim-center", &[4.001]),
    ("adjacent", &[f64::from_bits(4.001_f64.to_bits() + 1)]),
    ("plate-4001", &[-4.001, 4.001]),
    ("plate-4002", &[-4.002, 4.002]),
    ("plate-split-bore", &[-4.001, 4.001]),
    ("reverse", &[4.001, -4.001]),
];

fn build(model: &mut Model, name: &str, centers: &[f64]) -> Body {
    let (plate, _) = primitive_box(
        model,
        Point3::new(-10., -10., -1.),
        Point3::new(10., 10., 1.),
    )
    .unwrap();
    let tools: Vec<_> = centers
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let origin = Point3::new(x, 0., -2.);
            if i == 0 && name == "plate-split-bore" {
                let start = Point2::new(1., 0.);
                let profile = Profile {
                    plane: Frame::new(origin, Vec3::z(), Vec3::x()).unwrap(),
                    outer: ProfileLoop::Path {
                        start,
                        segments: vec![
                            ProfileSegment::ArcTo {
                                via: Point2::new(0., 1.),
                                to: Point2::new(-1., 0.),
                            },
                            ProfileSegment::ArcTo {
                                via: Point2::new(0., -1.),
                                to: start,
                            },
                        ],
                    },
                    holes: vec![],
                };
                extrude(model, &profile, Vec3::z(), 4.).unwrap().0
            } else {
                primitive_cylinder(model, Axis::z_at(origin), 1., 4.)
                    .unwrap()
                    .0
            }
        })
        .collect();
    cut_many(model, plate, &tools).unwrap().0
}

fn rows(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn occurrence_table(doc: &Value) -> Value {
    let index = |id: &Value| id["index"].as_u64().unwrap() as usize;
    let get = |kind: &str, id: &Value| &doc["model"][kind][index(id)]["value"];
    let mut ranks = BTreeMap::new();
    let mut edges = Vec::new();
    let mut shells = Vec::new();
    for shell in rows(&get("bodies", &doc["body"]["id"])["shells"]) {
        let mut faces = Vec::new();
        for face in rows(&get("shells", &shell["id"])["faces"]) {
            let data = get("faces", &face["id"]);
            let mut loops = Vec::new();
            for loop_row in rows(&data["loops"]) {
                let mut uses = Vec::new();
                for coedge in rows(&loop_row["coedges"]) {
                    let id = &coedge["edge"];
                    let rank = ranks.entry(index(id)).or_insert_with(|| {
                        let edge = get("edges", id);
                        let geom = &edge["geometry"]["Curve"];
                        let rank = edges.len();
                        edges.push(json!([
                            get("curves", &geom["curve"]),
                            geom["range"],
                            get("vertices", &edge["start"])["point"],
                            get("vertices", &edge["end"])["point"],
                        ]));
                        rank
                    });
                    uses.push(json!([
                        rank,
                        coedge["orientation"],
                        get("curve2s", &coedge["pcurve"])
                    ]));
                }
                loops.push(uses);
            }
            faces.push(json!([
                face["orientation"],
                get("surfaces", &data["surface"]),
                loops
            ]));
        }
        shells.push(json!([shell["orientation"], faces]));
    }
    json!([doc["body"]["orientation"], edges, shells])
}

fn verify(model: &Model, body: Body, name: &str, table: &Value, oracle: &Value, holes: usize) {
    let report = check(model, body, Level::Full);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{name}: {report}"
    );
    let doc: Value =
        serde_json::from_str(&body::to_json(model, body, &Provenance::default()).unwrap()).unwrap();
    assert_eq!(occurrence_table(&doc), *table, "{name}: occurrence table");

    let mass = mass_properties(model, body).unwrap();
    let tol = model.precision().tolerance().linear;
    let close = |actual: f64, expected: f64| {
        assert!(
            (actual - expected).abs() <= tol,
            "{name}: {actual} vs {expected}"
        );
    };
    close(mass.volume, oracle["volume"].as_f64().unwrap());
    close(mass.area, oracle["area"].as_f64().unwrap());
    close(mass.volume, 800. - std::f64::consts::TAU * holes as f64);
    close(mass.area, 960. + std::f64::consts::TAU * holes as f64);
    for i in 0..3 {
        close(mass.centroid[i], oracle["centroid"][i].as_f64().unwrap());
    }

    let faces = model.faces(body).unwrap();
    let loops: usize = faces
        .iter()
        .map(|f| model.face(f.id).unwrap().loops().len())
        .sum();
    // Splitting the OCCT wall inserts one generator and bisects both rims.
    let split = usize::from(name == "plate-split-bore");
    for (key, actual, added) in [
        ("vertices", model.vertices(body).unwrap().len(), 2 * split),
        ("edges", model.edges(body).unwrap().len(), 3 * split),
        ("faces", faces.len(), split),
        ("loops", loops, split),
        ("shells", model.shells(body).unwrap().len(), 0),
    ] {
        assert_eq!(
            actual,
            oracle["counts"][key].as_u64().unwrap() as usize + added,
            "{name}: {key}"
        );
    }

    let probes = rows(&oracle["probes"]);
    let points: Vec<_> = probes
        .iter()
        .map(|probe| {
            let coordinate = |i: usize| probe[0][i].as_f64().unwrap();
            Point3::new(coordinate(0), coordinate(1), coordinate(2))
        })
        .collect();
    for (actual, probe) in classify_points(model, body, &points, &Control::NONE)
        .unwrap()
        .into_iter()
        .zip(probes)
    {
        let code = match actual {
            Some(Classification::Inside) => "in",
            Some(Classification::Outside) => "out",
            Some(Classification::On(_)) => "on",
            None => "unknown",
        };
        assert_eq!(code, probe[1].as_str().unwrap(), "{name}: {probe}");
    }
}

#[test]
fn planar_bore_native_occurrences_and_measures() {
    let tables: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/query/planar-bore-trim-images/occurrences.json"
    ))
    .unwrap();
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/query/planar-bore-trim-images/measures.json"
    ))
    .unwrap();
    for (name, centers) in CASES {
        let mut live = Model::default();
        let b = build(&mut live, name, centers);
        verify(&live, b, name, &tables[name], &oracle[name], centers.len());
        let bytes = body::write(&live, b, &Provenance::default()).unwrap();
        let mut fresh = Model::default();
        let imported = body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
        verify(
            &fresh,
            imported.body,
            name,
            &tables[name],
            &oracle[name],
            centers.len(),
        );
    }
}
