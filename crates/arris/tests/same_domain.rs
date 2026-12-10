//! Gym's standalone cut, cleanup and downstream chamfer controls.

use arris::{
    Control,
    check::{Level, check, classify::Classification, lumps},
    geom::{Curve, Curve2, Profile, ProfileLoop, ProfileSegment, Surface},
    io::body,
    math::{
        Frame, Frame2, Handedness, Interval, Isometry, Point2, Point3, UnitVec2, Vec2, Vec3,
        nalgebra::UnitQuaternion, real,
    },
    ops::{
        BlendReason, OpError, Reason, chamfer, cut, extrude,
        measure::mass_properties,
        query::{classify_points, tight_bounds},
        transform, unify_same_domain,
    },
    topo::{
        Body, Edge, Face, Model, Orientation, Provenance, Shape,
        builder::{Assembly, Builder, EdgeKey, EdgeSpec, FaceSpec, KeepGeometry, VertexSpec},
        entity::{BodyKind, EdgeGeometry},
        provenance::audit,
    },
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

fn close_measure(label: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "{label}: {got} versus {want}"
    );
}

fn assert_measures(model: &Model, result: Body, expected: &Value) {
    let close = |label, got, want: &Value| close_measure(label, got, want.as_f64().unwrap());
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
    assert_read_back(model, result, provenance, &expected);

    assert_eq!(
        dump_text(model, result).unwrap(),
        fixture_text(&format!("{name}-dump.txt"))
    );
}

fn divider(model: &Model, body: Body) -> Edge {
    let sides = cylindrical_faces(model, body);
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

fn cylindrical_faces(model: &Model, body: Body) -> Vec<Face> {
    model
        .faces(body)
        .unwrap()
        .into_iter()
        .filter(|f| {
            matches!(
                model.surface(model.face(f.id).unwrap().surface()).unwrap(),
                Surface::Cylinder { .. }
            )
        })
        .collect()
}

fn assert_clean_topology(model: &Model, clean: Body) {
    assert_full(model, clean);
    let euler = check(model, clean, Level::Fast).euler().unwrap();
    assert_eq!(
        (
            euler.vertices,
            euler.edges,
            euler.faces,
            euler.genus,
            euler.residual()
        ),
        (4, 6, 4, 0, 0)
    );
    assert_eq!(cylindrical_faces(model, clean).len(), 1);
    let mut caps = 0;
    for face in model.faces(clean).unwrap() {
        let data = model.face(face.id).unwrap();
        let surface = model.surface(data.surface()).unwrap();
        if let Surface::Plane { frame } = surface
            && frame.z().x.abs() == 1.0
        {
            let [l] = data.loops() else {
                panic!("a cap has one loop")
            };
            let [a, b] = l.coedges() else {
                panic!("one arc and one chord")
            };
            let is_arc = |id| {
                let (curve, _) = model.edge(id).unwrap().curve().unwrap();
                matches!(model.curve(curve).unwrap(), Curve::Circle { .. })
            };
            assert_ne!(is_arc(a.edge()), is_arc(b.edge()));
            caps += 1;
        }
    }
    assert_eq!(caps, 2);
}

fn assert_clean_queries(model: &Model, clean: Body) {
    let z = 24.0_f64.sqrt();
    for face in model.faces(clean).unwrap() {
        let surface = model
            .surface(model.face(face.id).unwrap().surface())
            .unwrap();
        let (min, max) = match surface {
            Surface::Cylinder { .. } => ([-2.0, 1.0, -z], [2.0, 5.0, z]),
            Surface::Plane { frame } if frame.z().x.abs() == 1.0 => {
                let x = frame.origin().x;
                ([x, 1.0, -z], [x, 5.0, z])
            }
            Surface::Plane { .. } => ([-2.0, 1.0, -z], [2.0, 1.0, z]),
            other => panic!("unexpected trim on {other:?}"),
        };
        let actual = tight_bounds(model, face.id.into(), &Control::NONE)
            .unwrap()
            .unwrap();
        for axis in 0..3 {
            close_measure("face lower bound", actual.min[axis], min[axis]);
            close_measure("face upper bound", actual.max[axis], max[axis]);
        }
    }
    let on = [
        Point3::new(0.0, 5.0, 0.0),
        Point3::new(-2.0, 5.0, 0.0),
        Point3::new(2.0, 5.0, 0.0),
    ];
    let inside = [
        Point3::new(0.0, 4.99, 0.0),
        Point3::new(-1.99, 4.99, 0.0),
        Point3::new(1.99, 4.99, 0.0),
    ];
    let outside = [
        Point3::new(0.0, 5.01, 0.0),
        Point3::new(-2.01, 4.99, 0.0),
        Point3::new(2.01, 4.99, 0.0),
    ];
    assert!(
        classify_points(model, clean, &on, &Control::NONE)
            .unwrap()
            .into_iter()
            .all(|p| matches!(p, Some(Classification::On(_))))
    );
    assert_eq!(
        classify_points(model, clean, &inside, &Control::NONE).unwrap(),
        [Some(Classification::Inside); 3]
    );
    assert_eq!(
        classify_points(model, clean, &outside, &Control::NONE).unwrap(),
        [Some(Classification::Outside); 3]
    );
}

fn assert_read_back(model: &Model, result: Body, history: &Provenance, expected: &Value) {
    let bytes = body::write(model, result, history).unwrap();
    let mut read_back = Model::default();
    let imported = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
    assert_full(&read_back, imported.body);
    assert_measures(&read_back, imported.body, expected);
}

fn assert_many_to_one(model: &Model, base: Body, clean: Body, history: &Provenance) {
    let shape = |id: arris::topo::EntityId| Shape::new(id, Orientation::Forward);
    let [a, b]: [Face; 2] = cylindrical_faces(model, base).try_into().unwrap();
    let wall = cylindrical_faces(model, clean)[0];
    for f in [a, b] {
        assert_eq!(
            history.modified_from(shape(f.id.into())),
            &[shape(wall.id.into())]
        );
        assert!(!history.is_deleted(shape(f.id.into())));
    }
    assert_eq!(history.deleted().count(), 3);
    let divider = divider(model, base);
    assert!(history.is_deleted(shape(divider.id.into())));
    let edge = model.edge(divider.id).unwrap();
    for (x, v) in [(-2.0, edge.start()), (2.0, edge.end())] {
        assert!(history.is_deleted(shape(v.into())));
        let source_cap = model.faces(base).unwrap().into_iter().find(|f| {
            let surface = model.surface(model.face(f.id).unwrap().surface()).unwrap();
            matches!(surface, Surface::Plane { frame } if frame.z().x.abs() == 1.0 && frame.origin().x == x)
        }).unwrap();
        let [image] = history.modified_from(shape(source_cap.id.into())) else {
            panic!("a rewritten cap has one image")
        };
        let new_cap = Face::try_from(*image).unwrap();
        assert_eq!(
            model.face(source_cap.id).unwrap().surface(),
            model.face(new_cap.id).unwrap().surface()
        );
        let is_rim = |e: &Edge| {
            let (curve, _) = model.edge(e.id).unwrap().curve().unwrap();
            matches!(model.curve(curve).unwrap(), Curve::Circle { frame, .. } if frame.origin().x == x)
        };
        let fragments: Vec<_> = model
            .edges(base)
            .unwrap()
            .into_iter()
            .filter(is_rim)
            .collect();
        let joined: Vec<_> = model
            .edges(clean)
            .unwrap()
            .into_iter()
            .filter(is_rim)
            .collect();
        assert_eq!((fragments.len(), joined.len()), (2, 1));
        for e in fragments {
            assert_eq!(
                history.modified_from(shape(e.id.into())),
                &[shape(joined[0].id.into())]
            );
            assert!(!history.is_deleted(shape(e.id.into())));
        }
    }
}

#[test]
fn gym_unifies_the_split_wall_and_chamfers_the_joined_rim() {
    let mut model = Model::default();
    let (base, original_history) = cut_prefix(&mut model);
    let source_bytes = body::write(&model, base, &original_history).unwrap();
    let source_ids = model.closure(base).unwrap();
    let mut second_model = model.clone();
    let (clean, history) = unify_same_domain(&mut model, base, &Control::NONE).unwrap();
    assert_eq!(
        unify_same_domain(&mut second_model, base, &Control::NONE).unwrap(),
        (clean, history.clone())
    );
    assert_eq!(
        body::write(&model, clean, &history).unwrap(),
        body::write(&second_model, clean, &history).unwrap()
    );
    assert_eq!(
        body::write(&model, base, &original_history).unwrap(),
        source_bytes
    );
    let original = model.closure(base).unwrap();
    assert_eq!(
        (
            original.vertices,
            original.edges,
            original.faces,
            original.shells
        ),
        (
            source_ids.vertices,
            source_ids.edges,
            source_ids.faces,
            source_ids.shells
        )
    );
    audit(&model, &[base], clean, &history).unwrap();
    assert_many_to_one(&model, base, clean, &history);
    assert_eq!(
        unify_same_domain(&mut model, clean, &Control::NONE).unwrap(),
        (clean, Provenance::new())
    );
    assert_clean_topology(&model, clean);
    assert_clean_queries(&model, clean);
    let expected = oracle_report("split-topology", "split-topology-program");
    assert_measures(&model, clean, &expected);
    assert_read_back(&model, clean, &history, &expected);

    let dump = dump_text(&model, clean).unwrap();
    if std::env::var_os("ARRIS_BLESS").is_some() {
        std::fs::write(
            std::path::Path::new(FIXTURE).join("split-topology-dump.txt"),
            &dump,
        )
        .unwrap();
        arris_debug::render_body(
            &model,
            clean,
            arris_debug::View::Iso,
            None,
            "gym-split-cylinder-clean",
        )
        .unwrap();
    }
    assert_eq!(dump, fixture_text("split-topology-dump.txt"));

    // Gym's >X selects both the circle and the straight chord at X = 2.
    let rim: Vec<_> = model
        .edges(clean)
        .unwrap()
        .into_iter()
        .filter(|e| {
            let edge = model.edge(e.id).unwrap();
            [edge.start(), edge.end()]
                .into_iter()
                .all(|v| model.vertex(v).unwrap().point().x == 2.0)
        })
        .collect();
    assert_eq!(rim.len(), 2);
    let (chamfered, history) = chamfer(&mut model, clean, &rim, 0.25, &Control::NONE).unwrap();
    audit(&model, &[clean], chamfered, &history).unwrap();
    assert_full(&model, chamfered);
    let expected = oracle_report("joined-rim", "joined-rim-program");
    assert_eq!(
        model.faces(chamfered).unwrap().len() as u64,
        expected["faces"].as_u64().unwrap()
    );
    assert_measures(&model, chamfered, &expected);
    assert_read_back(&model, chamfered, &history, &expected);
    if std::env::var_os("ARRIS_BLESS").is_some() {
        arris_debug::render_body(
            &model,
            chamfered,
            arris_debug::View::Iso,
            None,
            "gym-split-cylinder-joined-rim",
        )
        .unwrap();
    }
}

#[test]
fn gym_cuts_and_chamfers_the_cleaned_wall() {
    let mut model = Model::default();
    let (base, _) = cut_prefix(&mut model);
    let (clean, _) = unify_same_domain(&mut model, base, &Control::NONE).unwrap();
    let (trimmed, history) = trim_prefix(&mut model, clean);
    let trim_dump = dump_text(&model, trimmed).unwrap();
    assert_eq!(cylindrical_faces(&model, trimmed).len(), 1, "{trim_dump}");
    assert_clean_topology(&model, trimmed);
    let expected = oracle_report("trim-prefix", "trim-prefix");
    assert_measures(&model, trimmed, &expected);
    assert_read_back(&model, trimmed, &history, &expected);
    assert_downstream_dump(&model, trimmed, "clean-trim", &trim_dump);

    // Gym's |X selects every line parallel to X, including a divider if
    // the cut reintroduces one. Select from the result's full edge list.
    let parallel: Vec<_> = model
        .edges(trimmed)
        .unwrap()
        .into_iter()
        .filter(|e| {
            let (curve, _) = model.edge(e.id).unwrap().curve().unwrap();
            matches!(model.curve(curve).unwrap(), Curve::Line { direction, .. } if direction.x.abs() == 1.0)
        })
        .collect();
    assert_eq!(parallel.len(), 2, "{trim_dump}");
    let (chamfered, history) =
        chamfer(&mut model, trimmed, &parallel, 0.25, &Control::NONE).unwrap();
    audit(&model, &[trimmed], chamfered, &history).unwrap();
    assert_full(&model, chamfered);
    assert_eq!(cylindrical_faces(&model, chamfered).len(), 1);
    let euler = check(&model, chamfered, Level::Fast).euler().unwrap();
    assert_eq!((euler.genus, euler.residual()), (0, 0));
    let expected = oracle_report("after-new-cut", "after-new-cut-program");
    assert_eq!(
        model.faces(chamfered).unwrap().len() as u64,
        expected["faces"].as_u64().unwrap()
    );
    assert_measures(&model, chamfered, &expected);
    assert_read_back(&model, chamfered, &history, &expected);
    let chamfer_dump = dump_text(&model, chamfered).unwrap();
    assert_downstream_dump(&model, chamfered, "after-new-cut", &chamfer_dump);
}

fn assert_downstream_dump(model: &Model, result: Body, name: &str, dump: &str) {
    let file = format!("{name}-dump.txt");
    if std::env::var_os("ARRIS_BLESS").is_some() {
        std::fs::write(std::path::Path::new(FIXTURE).join(&file), dump).unwrap();
        arris_debug::render_body(
            model,
            result,
            arris_debug::View::Iso,
            None,
            format!("gym-split-cylinder-{name}"),
        )
        .unwrap();
    }
    assert_eq!(dump, fixture_text(&file));
}

#[cfg(feature = "serde")]
#[test]
fn interrupted_unification_restores_native_bytes_and_next_ids() {
    let mut model = Model::default();
    let (base, history) = cut_prefix(&mut model);
    let source_bytes = body::write(&model, base, &history).unwrap();
    let before = serde_json::to_vec(&model).unwrap();
    let mut complete = model.clone();
    use arris::math::Stop;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    let polls = AtomicU64::new(0);
    let count = || {
        polls.fetch_add(1, Relaxed);
        false
    };
    let expected = unify_same_domain(&mut complete, base, &Control::poll(&count)).unwrap();
    // The last three ticks span the last rebuild sample, the start of Full
    // validation and its completion. Stops here exercise transaction rollback.
    let ticks = polls.load(Relaxed);
    for stop_after in [0, ticks / 2, ticks - 3, ticks - 2, ticks - 1] {
        let budget = unify_same_domain(&mut model, base, &Control::budget(stop_after)).unwrap_err();
        assert!(
            matches!(budget, OpError::Interrupted(stop) if stop.by == Stop::Budget && stop.steps == stop_after)
        );
        let seen = AtomicU64::new(0);
        let poll = || seen.fetch_add(1, Relaxed) == stop_after;
        let interrupted = unify_same_domain(&mut model, base, &Control::poll(&poll)).unwrap_err();
        assert!(
            matches!(interrupted, OpError::Interrupted(stop) if stop.by == Stop::Poll && stop.steps == stop_after)
        );
        assert_eq!(serde_json::to_vec(&model).unwrap(), before);
        assert_eq!(body::write(&model, base, &history).unwrap(), source_bytes);
    }
    let actual = unify_same_domain(&mut model, base, &Control::NONE).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(
        serde_json::to_vec(&model).unwrap(),
        serde_json::to_vec(&complete).unwrap()
    );
}

fn finish_assembly(model: &mut Model, assembly: Assembly) -> Body {
    let (builder, _) =
        Builder::assemble(model, model.precision().default_tolerance, assembly).unwrap();
    builder.finish(model, BodyKind::Solid).unwrap().body
}

fn reversed_parameter(pcurve: &Curve2) -> Curve2 {
    match pcurve {
        Curve2::Line { origin, direction } => Curve2::Line {
            origin: *origin,
            direction: UnitVec2::new_unchecked(-direction.into_inner()),
        },
        Curve2::Circle { frame, radius } => Curve2::Circle {
            frame: Frame2::new(
                frame.origin(),
                frame.x().into_inner(),
                if frame.is_right_handed() {
                    Handedness::Left
                } else {
                    Handedness::Right
                },
            )
            .unwrap(),
            radius: *radius,
        },
        other => panic!("expected a straight or circular pcurve, got {other:?}"),
    }
}

// Give the second cylindrical face its own angular and axial origin,
// chart lift, and tolerance. In the opposed case, the two rim fragments
// it supplied also reverse their edge parameter and spatial direction.
fn independent_charts(model: &mut Model, base: Body, reversed: bool) -> Body {
    use std::f64::consts::TAU;
    let wall = cylindrical_faces(model, base)[1].id;
    let old = model.face(wall).unwrap();
    let &Surface::Cylinder { frame, radius } = model.surface(old.surface()).unwrap() else {
        unreachable!()
    };
    let tol = 2.0 * old.tolerance();
    let (mut assembly, index) = Assembly::of_body(model, base, &mut KeepGeometry).unwrap();
    let (shell, face) = index.faces[&wall];
    let (sign, turn) = if reversed {
        (-1.0, -2.0 * TAU)
    } else {
        (1.0, 3.0 * TAU)
    };
    let angle = 0.37;
    let v_shift = 1.25;
    let (sin, cos) = real::sin_cos(angle);
    let chart = Frame::new(
        frame.origin() + v_shift * frame.z().into_inner(),
        sign * frame.z().into_inner(),
        cos * frame.x().into_inner() + sin * frame.y().into_inner(),
    )
    .unwrap();
    let FaceSpec::New {
        surface,
        tolerance,
        loops,
        ..
    } = &mut assembly.shells[shell][face]
    else {
        unreachable!()
    };
    *surface = model.add_surface(Surface::Cylinder {
        frame: chart,
        radius,
    });
    *tolerance = tol;
    let mut reversed_edges = Vec::new();
    for u in loops.iter_mut().flatten() {
        let Curve2::Line { origin, direction } = *model.curve2(u.pcurve).unwrap() else {
            unreachable!()
        };
        u.pcurve = model.add_curve2(Curve2::Line {
            origin: Point2::new(
                sign * (origin.x - angle) + turn,
                sign * (origin.y - v_shift),
            ),
            direction: UnitVec2::new_unchecked(sign * direction.into_inner()),
        });
        let EdgeKey::New(i) = u.edge else {
            unreachable!()
        };
        let EdgeSpec::New {
            geometry: EdgeGeometry::Curve { curve, range },
            tolerance,
            start,
            end,
        } = &mut assembly.edges[i]
        else {
            unreachable!()
        };
        *tolerance = tol;
        for key in [*start, *end] {
            let arris::topo::builder::VertexKey::New(i) = key else {
                unreachable!()
            };
            let VertexSpec::New { tolerance, .. } = &mut assembly.vertices[i] else {
                unreachable!()
            };
            *tolerance = tol;
        }
        if reversed && let Curve::Circle { frame, radius } = *model.curve(*curve).unwrap() {
            let opposite = Frame::new(
                frame.origin(),
                -frame.z().into_inner(),
                frame.x().into_inner(),
            )
            .unwrap();
            *curve = model.add_curve(Curve::Circle {
                frame: opposite,
                radius,
            });
            *range = Interval::new(-range.hi(), -range.lo()).unwrap();
            std::mem::swap(start, end);
            reversed_edges.push(u.edge);
        }
    }
    for face in assembly.shells.iter_mut().flatten() {
        let FaceSpec::New { loops, .. } = face else {
            unreachable!()
        };
        for u in loops
            .iter_mut()
            .flatten()
            .filter(|u| reversed_edges.contains(&u.edge))
        {
            u.orientation = u.orientation.flipped();
            u.pcurve = model.add_curve2(reversed_parameter(model.curve2(u.pcurve).unwrap()));
        }
    }
    finish_assembly(model, assembly)
}

#[test]
fn unification_accepts_periodic_charts_and_opposite_axes_in_a_pose() {
    let mut model = Model::default();
    let (base, _) = cut_prefix(&mut model);
    let expected = mass_properties(&model, base, &Control::NONE).unwrap();
    let pose = Isometry::new(
        UnitQuaternion::from_euler_angles(0.39, -0.75, 0.23),
        Vec3::new(3.0, -7.0, 22.0),
    );
    for reversed in [false, true] {
        let split = independent_charts(&mut model, base, reversed);
        assert_full(&model, split);
        let (posed, _) = transform(&mut model, split, &pose, &Control::NONE).unwrap();
        assert_full(&model, posed);
        let (clean, history) = unify_same_domain(&mut model, posed, &Control::NONE).unwrap();
        audit(&model, &[posed], clean, &history).unwrap();
        assert_full(&model, clean);
        assert_eq!(
            model.faces(clean).unwrap().len(),
            4,
            "{}",
            dump_text(&model, clean).unwrap()
        );
        assert_eq!(model.edges(clean).unwrap().len(), 6);
        let walls = cylindrical_faces(&model, posed);
        let wall = model.face(cylindrical_faces(&model, clean)[0].id).unwrap();
        assert_eq!(
            wall.tolerance(),
            model.face(walls[1].id).unwrap().tolerance()
        );
        let mass = mass_properties(&model, clean, &Control::NONE).unwrap();
        close_measure("posed volume", mass.volume, expected.volume);
        close_measure("posed area", mass.area, expected.area);
        for i in 0..3 {
            close_measure(
                "posed centroid",
                mass.centroid[i],
                pose.apply(expected.centroid)[i],
            );
        }
        let bytes = body::write(&model, clean, &history).unwrap();
        let mut read_back = Model::default();
        let imported = body::read(&mut read_back, &bytes, &Control::NONE).unwrap();
        assert_full(&read_back, imported.body);
    }
}

#[test]
fn unification_refuses_sampled_growth_past_the_cap() {
    use arris::math::Precision;
    use arris::topo::builder::VertexKey;

    let cap = Precision::DEFAULT.default_tolerance / 64.0;
    let mut model = Model::new(Precision {
        default_tolerance: cap / 2.0,
        max_tolerance: cap,
        ..Precision::DEFAULT
    })
    .unwrap();
    let (base, _) = cut_prefix(&mut model);
    let base = independent_charts(&mut model, base, false);
    let (mut assembly, index) = Assembly::of_body(&mut model, base, &mut KeepGeometry).unwrap();
    let cap_face = model.faces(base).unwrap().into_iter().find(|f| {
        let surface = model.face(f.id).unwrap().surface();
        matches!(model.surface(surface).unwrap(), Surface::Plane { frame } if frame.origin().x == -2.0)
    }).unwrap();
    let (shell, face) = index.faces[&cap_face.id];
    let FaceSpec::New { loops, .. } = &mut assembly.shells[shell][face] else {
        unreachable!()
    };
    let (chord_use, origin, direction) = loops
        .iter_mut()
        .flatten()
        .find_map(|u| match *model.curve2(u.pcurve).unwrap() {
            Curve2::Line { origin, direction } => Some((u, origin, direction)),
            _ => None,
        })
        .unwrap();
    // The displaced pcurve is still within the checker's rounding allowance.
    // The adjoining rim raises the other endpoint enough to copy this chord.
    let displaced = origin + Vec2::new(cap + f64::EPSILON, 0.0);
    assert!(displaced.x - origin.x > cap);
    chord_use.pcurve = model.add_curve2(Curve2::Line {
        origin: displaced,
        direction,
    });
    let EdgeKey::New(i) = chord_use.edge else {
        unreachable!()
    };
    let EdgeSpec::New {
        tolerance,
        start,
        end,
        ..
    } = &mut assembly.edges[i]
    else {
        unreachable!()
    };
    *tolerance = cap - f64::EPSILON;
    for key in [*start, *end] {
        let VertexKey::New(i) = key else {
            unreachable!()
        };
        let VertexSpec::New { tolerance, .. } = &mut assembly.vertices[i] else {
            unreachable!()
        };
        if *tolerance >= cap {
            *tolerance = cap + 4.0 * f64::EPSILON;
        } else {
            *tolerance = cap - f64::EPSILON;
        }
    }
    let base = finish_assembly(&mut model, assembly);
    assert_full(&model, base);
    assert_measures(
        &model,
        base,
        &oracle_report("split-topology", "split-topology-program"),
    );
    let chord = model
        .edges(base)
        .unwrap()
        .into_iter()
        .find(|e| model.edge(e.id).unwrap().tolerance() == cap - f64::EPSILON)
        .unwrap();
    let before = body::write(&model, base, &Provenance::new()).unwrap();
    #[cfg(feature = "serde")]
    let snapshot = serde_json::to_vec(&model).unwrap();
    let err = unify_same_domain(&mut model, base, &Control::NONE).unwrap_err();
    assert!(
        matches!(err, OpError::Tolerance { entity, wanted }
        if entity.id == chord.id.into() && wanted > cap),
        "{err:?}"
    );
    assert_eq!(
        body::write(&model, base, &Provenance::new()).unwrap(),
        before
    );
    #[cfg(feature = "serde")]
    assert_eq!(serde_json::to_vec(&model).unwrap(), snapshot);
}

#[test]
fn unification_inherits_joined_source_tolerances_past_the_cap() {
    use arris::math::Precision;

    let cap = Precision::DEFAULT.default_tolerance;
    let floor = 2.0 * cap;
    let mut model = Model::new(Precision {
        max_tolerance: cap,
        ..Precision::DEFAULT
    })
    .unwrap();
    let (base, _) = cut_prefix(&mut model);
    let base = independent_charts(&mut model, base, false);
    let (mut assembly, _) = Assembly::of_body(&mut model, base, &mut KeepGeometry).unwrap();
    // Give the unjoined edges and vertices the higher tolerance up front, so
    // the merged wall and rims can inherit it without growing their neighbours.
    for edge in &mut assembly.edges {
        if let EdgeSpec::New {
            geometry: EdgeGeometry::Curve { curve, .. },
            tolerance,
            ..
        } = edge
            && matches!(model.curve(*curve).unwrap(), Curve::Line { .. })
        {
            *tolerance = floor;
        }
    }
    for vertex in &mut assembly.vertices {
        if let VertexSpec::New { tolerance, .. } = vertex {
            *tolerance = floor;
        }
    }
    let base = finish_assembly(&mut model, assembly);
    assert_full(&model, base);
    let (clean, history) = unify_same_domain(&mut model, base, &Control::NONE).unwrap();
    audit(&model, &[base], clean, &history).unwrap();
    assert_many_to_one(&model, base, clean, &history);
    assert_clean_topology(&model, clean);
    let wall = cylindrical_faces(&model, clean)[0];
    assert_eq!(model.face(wall.id).unwrap().tolerance(), floor);
    for e in model.edges(clean).unwrap() {
        assert_eq!(model.edge(e.id).unwrap().tolerance(), floor);
    }
    let expected = oracle_report("split-topology", "split-topology-program");
    assert_measures(&model, clean, &expected);
    assert_read_back(&model, clean, &history, &expected);
}

fn distinct_cylinders(model: &mut Model, separation: f64) -> Body {
    let z = 24.0_f64.sqrt();
    let (y_mid, z_mid) = (15.0_f64.sqrt(), 10.0_f64.sqrt());
    let start = Point2::new(1.0, -z);
    let profile = Profile {
        plane: Frame::world(),
        outer: ProfileLoop::Path {
            start,
            segments: vec![
                ProfileSegment::ArcTo {
                    via: Point2::new(y_mid, -z_mid),
                    to: Point2::new(5.0, 0.0),
                },
                ProfileSegment::ArcTo {
                    via: Point2::new(y_mid + separation, z_mid),
                    to: Point2::new(1.0, z),
                },
                ProfileSegment::LineTo(start),
            ],
        },
        holes: vec![],
    };
    let body = extrude(model, &profile, Vec3::z(), 4.0, &Control::NONE)
        .unwrap()
        .0;
    independent_charts(model, body, false)
}

#[test]
fn unification_preserves_creases_and_nearby_distinct_supports() {
    let mut model = Model::default();
    let family = model.precision().default_tolerance;
    for separation in [family / 4.0, 4.0 * family, 0.25] {
        let body = distinct_cylinders(&mut model, separation);
        assert_full(&model, body);
        let walls = cylindrical_faces(&model, body);
        assert_eq!(walls.len(), 2);
        let first = model.face(walls[0].id).unwrap();
        let second = model.face(walls[1].id).unwrap();
        let (Surface::Cylinder { radius: a, .. }, Surface::Cylinder { radius: b, .. }) = (
            model.surface(first.surface()).unwrap(),
            model.surface(second.surface()).unwrap(),
        ) else {
            unreachable!()
        };
        assert_ne!(a, b);
        assert!(first.tolerance() < second.tolerance());
        for tolerance in [first.tolerance(), second.tolerance()] {
            assert_eq!((a - b).abs() < tolerance, separation < family);
        }
        let before = body::write(&model, body, &Provenance::new()).unwrap();
        assert_eq!(
            unify_same_domain(&mut model, body, &Control::NONE).unwrap(),
            (body, Provenance::new())
        );
        assert_eq!(
            body::write(&model, body, &Provenance::new()).unwrap(),
            before
        );
    }
}

#[test]
fn unification_preserves_true_seams_and_separate_shells() {
    let mut model = Model::default();
    let first = stock(&mut model);
    assert_full(&model, first);
    let wall = cylindrical_faces(&model, first)[0];
    let seam = model.edges(first).unwrap().into_iter().find(|e| {
        matches!(model.edge_uses(e.id).unwrap(), [a, b] if a.face == wall.id && b.face == wall.id && a.coedge_index != b.coedge_index)
    }).expect("ordinary cylinder's two seam uses");
    let seam_uses = model.edge_uses(seam.id).unwrap().to_vec();
    assert_eq!(
        unify_same_domain(&mut model, first, &Control::NONE).unwrap(),
        (first, Provenance::new())
    );
    assert_eq!(model.edge_uses(seam.id).unwrap(), seam_uses);
    let motion = Isometry::from_translation(6.0 * Vec3::x());
    let second = transform(&mut model, first, &motion, &Control::NONE)
        .unwrap()
        .0;
    let pair = two_shells(&mut model, [first, second]);
    let report = check(&model, pair, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(&model, pair).unwrap().len(), 2);
    assert_eq!(
        unify_same_domain(&mut model, pair, &Control::NONE).unwrap(),
        (pair, Provenance::new())
    );

    let (split, _) = cut_prefix(&mut model);
    let separate = two_shells(&mut model, [split, second]);
    let second_edges = model.edges(second).unwrap();
    let (clean, history) = unify_same_domain(&mut model, separate, &Control::NONE).unwrap();
    audit(&model, &[separate], clean, &history).unwrap();
    assert_eq!(lumps(&model, clean).unwrap().len(), 2);
    assert_eq!(model.faces(clean).unwrap().len(), 7);
    assert!(second_edges.iter().all(|edge| history.is_kept(
        Shape::new(edge.id, Orientation::Forward),
        &model,
        clean
    )));
}

fn two_shells(model: &mut Model, bodies: [Body; 2]) -> Body {
    let shells = bodies
        .into_iter()
        .map(|body| {
            model
                .faces(body)
                .unwrap()
                .into_iter()
                .map(FaceSpec::Keep)
                .collect()
        })
        .collect();
    finish_assembly(
        model,
        Assembly {
            shells,
            ..Assembly::default()
        },
    )
}
