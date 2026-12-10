//! Gym's standalone cut, cleanup and downstream chamfer controls.

use arris::{
    Control,
    check::{Level, check, lumps},
    geom::{Profile, ProfileLoop, ProfileSegment, Surface},
    io::body,
    math::{Frame, Isometry, Point2, Point3, Vec3},
    ops::{
        BlendReason, OpError, Reason, chamfer, cut, extrude, measure::mass_properties,
        query::tight_bounds, transform,
    },
    topo::{Body, Edge, Model, Provenance, provenance::audit},
};
use arris_debug::dump_text;
use serde_json::Value;
use sha2::{Digest, Sha256};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/regression/gym-split-cylinder"
);

fn fixture_text(name: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(FIXTURE).join(name)).unwrap()
}

// Workplane("YZ").cylinder(4, 5) extrudes from X = -2 with u along
// world Y. The seam at Y = 5 lies in the retained section of the cut.
fn stock(model: &mut Model) -> Body {
    let plane = Frame::new(Point3::new(-2.0, 0.0, 0.0), Vec3::x(), Vec3::y()).unwrap();
    let profile = Profile {
        plane,
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius: 5.0,
        },
        holes: vec![],
    };
    extrude(model, &profile, Vec3::x(), 4.0, &Control::NONE)
        .unwrap()
        .0
}

// Gym builds each box by extruding the XY rectangle, then translates
// the solid. Keep both calls so the tools use the same charts as Gym.
fn translated_box(model: &mut Model, width: f64, depth: f64, height: f64, offset: Vec3) -> Body {
    let plane = Frame::new(Point3::new(0.0, 0.0, -height / 2.0), Vec3::z(), Vec3::x()).unwrap();
    let (u, v) = (width / 2.0, depth / 2.0);
    let start = Point2::new(-u, -v);
    let profile = Profile {
        plane,
        outer: ProfileLoop::Path {
            start,
            segments: [
                Point2::new(u, -v),
                Point2::new(u, v),
                Point2::new(-u, v),
                start,
            ]
            .into_iter()
            .map(ProfileSegment::LineTo)
            .collect(),
        },
        holes: vec![],
    };
    let (body, _) = extrude(model, &profile, Vec3::z(), height, &Control::NONE).unwrap();
    transform(
        model,
        body,
        &Isometry::from_translation(offset),
        &Control::NONE,
    )
    .unwrap()
    .0
}

fn cut_prefix(model: &mut Model) -> (Body, Provenance) {
    let stock = stock(model);
    let tool = translated_box(model, 6.0, 12.0, 20.0, Vec3::new(0.0, -5.0, 0.0));
    let (body, provenance) = cut(model, stock, tool, &Control::NONE).unwrap();
    audit(model, &[stock, tool], body, &provenance).unwrap();
    (body, provenance)
}

fn trim_prefix(model: &mut Model, base: Body) -> (Body, Provenance) {
    let trim = translated_box(model, 2.0, 12.0, 12.0, Vec3::new(2.0, 0.0, 0.0));
    let (body, provenance) = cut(model, base, trim, &Control::NONE).unwrap();
    audit(model, &[base, trim], body, &provenance).unwrap();
    (body, provenance)
}

fn assert_full(model: &Model, result: Body) {
    let report = check(model, result, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(model, result).unwrap().len(), 1);
    assert_eq!(model.shells(result).unwrap().len(), 1);
}

fn oracle_report(name: &str, program: &str) -> Value {
    let text = fixture_text(&format!("gym/{program}.py"));
    let report: Value =
        serde_json::from_str(&fixture_text(&format!("gym/{name}-oracle.json"))).unwrap();
    assert_eq!(report["status"], "ok");
    assert_eq!(report["versions"]["cadquery"], "2.3.0");
    assert_eq!(report["versions"]["ocp"], "7.9.3.0");
    assert_eq!(
        report["program_sha256"],
        format!("{:x}", Sha256::digest(text))
    );
    report["measures"].clone()
}

fn assert_measures(model: &Model, result: Body, expected: &Value) {
    fn close(label: &str, got: f64, want: &Value) {
        let want = want.as_f64().unwrap();
        assert!(
            (got - want).abs() <= 1e-6 * want.abs().max(1.0),
            "{label}: {got} versus {want}"
        );
    }

    assert_eq!(
        lumps(model, result).unwrap().len() as u64,
        expected["solids"].as_u64().unwrap()
    );
    let mass = mass_properties(model, result, &Control::NONE).unwrap();
    close("volume", mass.volume, &expected["volume"]);
    close("area", mass.area, &expected["area"]);
    let bounds = tight_bounds(model, result.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    for axis in 0..3 {
        close("centroid", mass.centroid[axis], &expected["centroid"][axis]);
        close(
            "lower bound",
            bounds.min[axis],
            &expected["bounds"][0][axis],
        );
        close(
            "upper bound",
            bounds.max[axis],
            &expected["bounds"][1][axis],
        );
    }
}

fn assert_native_prefix(model: &Model, result: Body, provenance: &Provenance, name: &str) {
    let expected = oracle_report(name, name);
    assert_full(model, result);
    assert_measures(model, result, &expected);

    let gym_bytes = body::write(model, result, &Provenance::default()).unwrap();
    let gym_report = fixture_text("gym/native-0.14.0.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|row| row["case"] == name)
        .unwrap();
    assert_eq!(
        gym_report["body_sha256"],
        format!("{:x}", Sha256::digest(gym_bytes))
    );
    assert_eq!(
        model.faces(result).unwrap().len() as u64,
        gym_report["measures"]["faces"].as_u64().unwrap()
    );
    let bytes = body::write(model, result, provenance).unwrap();
    let mut read_back = Model::default();
    let imported = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    assert_full(&read_back, imported.body);
    assert_measures(&read_back, imported.body, &expected);

    assert_eq!(
        dump_text(model, result).unwrap(),
        fixture_text(&format!("{name}-dump.txt"))
    );
}

fn divider(model: &Model, body: Body) -> Edge {
    let sides: Vec<_> = model
        .faces(body)
        .unwrap()
        .into_iter()
        .filter(|face| {
            let surface = model.face(face.id).unwrap().surface();
            matches!(model.surface(surface).unwrap(), Surface::Cylinder { .. })
        })
        .collect();
    assert_eq!(sides.len(), 2);
    let mut dividers = model.edges(body).unwrap().into_iter().filter(|edge| {
        let uses = model.edge_uses(edge.id).unwrap();
        sides
            .iter()
            .all(|side| uses.iter().any(|u| u.face == side.id))
    });
    let edge = dividers
        .next()
        .expect("a divider between the cylindrical faces");
    assert!(dividers.next().is_none(), "more than one divider");
    edge
}

#[test]
fn gym_cut_and_trim_prefixes_keep_the_baseline_geometry() {
    let mut model = Model::default();
    let (base, history) = cut_prefix(&mut model);
    assert_native_prefix(&model, base, &history, "cut-prefix");
    divider(&model, base);

    let (trimmed, history) = trim_prefix(&mut model, base);
    assert_native_prefix(&model, trimmed, &history, "trim-prefix");

    let divider = divider(&model, trimmed);
    let error = chamfer(&mut model, trimmed, &[divider], 0.25, &Control::NONE).unwrap_err();
    assert!(
        matches!(&error, OpError::Degenerate {
            reason: Reason::Blend(BlendReason::TangentChain),
            entities,
        } if entities.first().is_some_and(|entity| entity.id == divider.id.into())),
        "{error}"
    );
}

#[test]
fn gym_reference_reports_match_the_pinned_programs() {
    for case in ["split-topology", "joined-rim", "after-new-cut"] {
        let measures = oracle_report(case, &format!("{case}-program"));
        let expected: Value =
            serde_json::from_str(&fixture_text(&format!("gym/{case}-expected.json"))).unwrap();
        assert_eq!(expected["status"], "ok");
        for key in ["volume", "area", "centroid", "bounds", "solids"] {
            assert_eq!(expected["measures"][key], measures[key], "{case}: {key}");
        }
    }
}
