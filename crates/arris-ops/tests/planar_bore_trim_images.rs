//! Pin the source geometry and incidence independently of trim decoding.
use arris_check::{Classification, Level, check};
use arris_debug::prop;
use arris_debug::unmetered::{cut_many, extrude, mass_properties, primitive_cylinder};
use arris_geom::{Profile, ProfileLoop};
use arris_io::body;
use arris_math::{Axis, Control, Frame, Interrupted, Point2, Point3, Stop, Vec2, Vec3};
use arris_ops::OpError;
use arris_ops::query::{
    TrimEvidence, TrimImage, TrimLoopRole, TrimReason, TrimRegion, TrimRegionKind, TrimWallSide,
    classify_points, world_trim_images,
};
use arris_topo::{Body, EntityId, Model, Provenance};
use proptest::prop_assert_eq;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};

#[path = "common/planar_bore.rs"]
mod planar_bore;
use planar_bore::{CASES, blank, build};
#[path = "common/trim_charts.rs"]
mod trim_charts;
use trim_charts::translate_wall_charts;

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

    // Frozen cap walks put the rectangular exterior last. All other
    // faces have just one loop. Check the original positions even when
    // effective orientation reverses coedge traversal.
    let regions = certify(model, body);
    let stored_faces = rows(&table[2][0][1]);
    assert_eq!(regions.len(), stored_faces.len());
    for (face, (region, stored)) in regions.iter().zip(stored_faces).enumerate() {
        let loops = rows(&stored[2]);
        assert_eq!(region.loops.len(), loops.len());
        for (i, (boundary, walk)) in region.loops.iter().zip(loops).enumerate() {
            let expected = if i + 1 == loops.len() {
                TrimLoopRole::Outer
            } else {
                TrimLoopRole::Inner
            };
            assert_eq!(boundary.role, expected, "{name}: face {face}, loop {i}");
            assert_eq!(boundary.uses.len(), rows(walk).len());
            for u in &boundary.uses {
                let pos = u.position;
                assert_eq!((pos.shell, pos.face, pos.loop_index), (0, face, i));
            }
        }
    }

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

type CapHole = (i8, u64);
type WallTile = (u64, i8);

fn coverage(regions: &[TrimRegion]) -> (Vec<CapHole>, Vec<WallTile>) {
    let uses: BTreeMap<_, _> = regions
        .iter()
        .flat_map(|r| &r.loops)
        .flat_map(|l| &l.uses)
        .map(|u| (u.position, u))
        .collect();
    let mut walls = Vec::new();
    let mut caps = Vec::new();
    let mut sides = Vec::new();
    for region in regions {
        let outer = region
            .loops
            .iter()
            .find(|l| l.role == TrimLoopRole::Outer)
            .unwrap();
        assert_eq!(outer.uses.len(), 4);
        for u in &outer.uses {
            let other = uses[&u.opposite];
            assert_eq!(other.opposite, u.position);
            assert_eq!(other.edge, u.edge.reversed());
        }
        match region.kind {
            TrimRegionKind::Disc { .. } => panic!("a plate has rectangular caps"),
            TrimRegionKind::VerticalPlanar { origin, normal_xy } => {
                let x = normal_xy.x as i8;
                let y = normal_xy.y as i8;
                assert_eq!(x.abs() + y.abs(), 1);
                assert_eq!(origin.x * normal_xy.x + origin.y * normal_xy.y, 10.);
                assert_eq!(region.loops.len(), 1);
                sides.push((x, y));
            }
            TrimRegionKind::Planar { origin, normal_z } => {
                assert_eq!(origin.z, f64::from(normal_z));
                for hole in region
                    .loops
                    .iter()
                    .filter(|l| l.role == TrimLoopRole::Inner)
                {
                    let mut center_x = None;
                    let mut turns = 0;
                    for u in &hole.uses {
                        let other = uses[&u.opposite];
                        assert_eq!(other.opposite, u.position);
                        assert_eq!(other.edge, u.edge.reversed());
                        assert!(matches!(
                            regions[other.position.face].kind,
                            TrimRegionKind::Wall {
                                side: TrimWallSide::Inward,
                                ..
                            }
                        ));
                        let TrimImage::Arc {
                            center,
                            radius,
                            start,
                            end,
                            sweep,
                        } = u.image
                        else {
                            panic!("expected a rim arc");
                        };
                        assert_eq!((center.y, center.z, radius), (0., origin.z, 1.));
                        assert_eq!(sweep.signum(), -normal_z);
                        assert_eq!(
                            other.image,
                            TrimImage::Arc {
                                center,
                                radius,
                                start: end,
                                end: start,
                                sweep: -sweep,
                            }
                        );
                        assert_eq!(
                            *center_x.get_or_insert(center.x.to_bits()),
                            center.x.to_bits()
                        );
                        turns += sweep;
                    }
                    assert_eq!(turns, -2 * normal_z);
                    caps.push((normal_z, center_x.unwrap()));
                }
            }
            TrimRegionKind::Wall {
                axis,
                radius,
                low,
                high,
                start,
                sweep,
                side,
            } => {
                assert_eq!(
                    (axis.y, radius, low, high, side),
                    (0., 1., -1., 1., TrimWallSide::Inward)
                );
                assert!([-1, -2].contains(&sweep));
                let rays = [Vec2::x(), Vec2::y(), -Vec2::x(), -Vec2::y()];
                let first = rays.iter().position(|&r| r == start).unwrap() as i8;
                for step in 1..=(-2 * sweep) {
                    walls.push((axis.x.to_bits(), (first - step).rem_euclid(4)));
                }
            }
        }
    }
    sides.sort();
    assert_eq!(sides, [(-1, 0), (0, -1), (0, 1), (1, 0)]);
    caps.sort();
    walls.sort();
    (caps, walls)
}

fn certify(model: &Model, body: Body) -> Vec<TrimRegion> {
    let evidence = world_trim_images(model, body, &Control::NONE).unwrap();
    let TrimEvidence::Complete(regions) = evidence else {
        panic!("{evidence:?}");
    };
    regions
}

#[test]
fn planar_bore_public_coverage_after_readback() {
    let mut actual = BTreeMap::new();
    for (name, centers) in CASES {
        let mut live = Model::default();
        let b = build(&mut live, name, centers);
        let mut fresh = Model::default();
        let serialized = body::write(&live, b, &Provenance::default()).unwrap();
        let imported = body::read(&mut fresh, &serialized, &Control::NONE).unwrap();
        let rows = certify(&live, b);
        assert_eq!(
            rows.len(),
            6 + centers.len() + usize::from(name == "plate-split-bore")
        );
        if name == "plate-split-bore" {
            let halves: Vec<_> = rows
                .iter()
                .filter_map(|row| match row.kind {
                    TrimRegionKind::Wall {
                        axis,
                        start,
                        sweep: -1,
                        ..
                    } => Some((axis.x, start)),
                    _ => None,
                })
                .collect();
            assert_eq!(halves.len(), 2);
            assert_eq!(halves[0].0, -4.001);
            assert_eq!(halves[1], (-4.001, -halves[0].1));
        }
        let decoded = coverage(&rows);
        assert_eq!(decoded, coverage(&certify(&fresh, imported.body)));
        let mut caps = Vec::new();
        let mut walls = Vec::new();
        for x in centers {
            caps.extend([(-1, x.to_bits()), (1, x.to_bits())]);
            walls.extend((0..4).map(|q| (x.to_bits(), q)));
        }
        caps.sort();
        walls.sort();
        assert_eq!(decoded, (caps, walls), "{name}");
        actual.insert(name, decoded);
    }
    assert_eq!(actual["plate-4001"], actual["reverse"]);
    assert_eq!(actual["plate-4001"], actual["plate-split-bore"]);
    assert_ne!(actual["plate-4001"], actual["plate-4002"]);
    assert_ne!(actual["arris-bore-cap-trim-center"], actual["adjacent"]);
}

#[test]
fn planar_bore_query_is_metered_and_retryable() {
    let mut model = Model::default();
    let b = build(&mut model, "plate-split-bore", &[-4.001, 4.001]);
    let provenance = Provenance::default();
    let bytes = body::write(&model, b, &provenance).unwrap();
    let expected = TrimEvidence::Complete(certify(&model, b));

    let stop = AtomicBool::new(true);
    let poll = || stop.load(Ordering::Relaxed);
    let control = Control::poll(&poll);
    assert_eq!(
        world_trim_images(&model, b, &control),
        Err(OpError::Interrupted(Interrupted {
            by: Stop::Poll,
            steps: 0
        }))
    );
    stop.store(false, Ordering::Relaxed);
    assert_eq!(world_trim_images(&model, b, &control).unwrap(), expected);

    let faces = model.faces(b).unwrap();
    let occurrences: usize = faces
        .iter()
        .map(|f| {
            model
                .face(f.id)
                .unwrap()
                .loops()
                .iter()
                .map(|l| l.coedges().len())
                .sum::<usize>()
        })
        .sum();
    let before_pairing = 2 + faces.len() as u64 + occurrences as u64;
    for steps in [0, 3, 15, before_pairing + faces.len() as u64] {
        assert_eq!(
            world_trim_images(&model, b, &Control::budget(steps)),
            Err(OpError::Interrupted(Interrupted {
                by: Stop::Budget,
                steps
            }))
        );
        assert_eq!(world_trim_images(&model, b, &control).unwrap(), expected);
        assert_eq!(body::write(&model, b, &provenance).unwrap(), bytes);
    }
}

#[test]
fn planar_bore_cardinal_frames_and_chart_shifts_preserve_world_intervals() {
    prop::check((-32..=32i32, -32..=32i32, 0..4usize), |(x, y, cardinal)| {
        let (x, y) = (f64::from(x) / 8., f64::from(y) / 8.);
        let mut m = Model::default();
        let plate = blank(&mut m);
        let x_axis = [Vec3::x(), Vec3::y(), -Vec3::x(), -Vec3::y()][cardinal];
        let tool = extrude(
            &mut m,
            &Profile {
                plane: Frame::new(Point3::new(x, y, -2.), Vec3::z(), x_axis).unwrap(),
                outer: ProfileLoop::Circle {
                    center: Point2::origin(),
                    radius: 1.,
                },
                holes: vec![],
            },
            Vec3::z(),
            4.,
        )
        .unwrap()
        .0;
        let plate = cut_many(&mut m, plate, &[tool]).unwrap().0;
        let baseline = certify(&m, plate);
        let walls: Vec<_> = baseline
            .iter()
            .filter_map(|row| match row.kind {
                TrimRegionKind::Wall {
                    axis,
                    radius,
                    low,
                    high,
                    start,
                    sweep,
                    side,
                } => Some((axis, radius, low, high, start, sweep, side)),
                _ => None,
            })
            .collect();
        prop_assert_eq!(
            walls,
            [(
                Point2::new(x, y),
                1.,
                -1.,
                1.,
                Vec2::new(x_axis.x, x_axis.y),
                -2,
                TrimWallSide::Inward
            )]
        );
        for shift in [-TAU, TAU] {
            let translated = translate_wall_charts(&mut m, plate, shift);
            let report = check(&m, translated, Level::Full);
            assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
            let shifted = certify(&m, translated);
            prop_assert_eq!(baseline.len(), shifted.len());
            for (before, after) in baseline.iter().zip(&shifted) {
                prop_assert_eq!(before.kind, after.kind);
                prop_assert_eq!(&before.loops, &after.loops);
            }
        }
        Ok(())
    });
}

#[test]
fn planar_bore_blind_hole_and_hidden_cavity_are_uncertified() {
    for z in [0., -0.5] {
        let mut m = Model::default();
        let plate = blank(&mut m);
        let through = primitive_cylinder(&mut m, Axis::z_at(Point3::new(4., 0., -2.)), 1., 4.)
            .unwrap()
            .0;
        // The first cutter reaches the top only. The second stops inside
        // the plate at both ends, creating a separate cavity shell.
        let height = if z == 0. { 2. } else { 1. };
        let tool = primitive_cylinder(&mut m, Axis::z_at(Point3::new(-4., 0., z)), 1., height)
            .unwrap()
            .0;
        let b = cut_many(&mut m, plate, &[through, tool]).unwrap().0;
        let report = check(&m, b, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        assert_eq!(m.shells(b).unwrap().len(), if z == 0. { 1 } else { 2 });
        assert!(matches!(
            world_trim_images(&m, b, &Control::NONE).unwrap(),
            TrimEvidence::Uncertified {
                entity: EntityId::Face(_),
                reason: TrimReason::Boundary
            }
        ));
    }
}

#[test]
fn planar_bore_query_refuses_arithmetic_outside_dyadic_bounds() {
    for (y, admissible) in [(0., true), (f64::EPSILON / 256., false)] {
        let mut m = Model::default();
        let plate = blank(&mut m);
        let tool = primitive_cylinder(&mut m, Axis::z_at(Point3::new(4., y, -2.)), 1., 4.)
            .unwrap()
            .0;
        let b = cut_many(&mut m, plate, &[tool]).unwrap().0;
        let report = check(&m, b, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        let evidence = world_trim_images(&m, b, &Control::NONE).unwrap();
        if admissible {
            assert!(matches!(evidence, TrimEvidence::Complete(_)));
        } else {
            assert!(
                matches!(
                    evidence,
                    TrimEvidence::Uncertified {
                        entity: EntityId::Face(_),
                        reason: TrimReason::Arithmetic,
                    }
                ),
                "{evidence:?}"
            );
        }
    }
}

#[test]
fn planar_bore_refuses_full_clean_chart_and_support_mismatches_with_unequal_tolerances() {
    let mut m = Model::default();
    let plate = build(&mut m, "arris-bore-cap-trim-center", &[4.001]);
    let mut doc: Value =
        serde_json::from_str(&body::to_json(&m, plate, &Provenance::default()).unwrap()).unwrap();
    let arena = &mut doc["model"];
    let tol = m.precision().tolerance().linear;
    for (kind, factor) in [("faces", 8.), ("edges", 16.), ("vertices", 32.)] {
        for row in arena[kind].as_array_mut().unwrap() {
            if let Some(value) = row["value"].as_object_mut() {
                value.insert("tolerance".into(), json!(tol * factor));
            }
        }
    }
    let mut fresh = Model::default();
    let loose = body::from_json(&mut fresh, &doc.to_string(), &Control::NONE)
        .unwrap()
        .body;
    assert_eq!(
        coverage(&certify(&m, plate)),
        coverage(&certify(&fresh, loose))
    );

    let assert_refusal = |changed: Value, expected: TrimReason| {
        let mut fresh = Model::default();
        let imported = body::from_json(&mut fresh, &changed.to_string(), &Control::NONE)
            .unwrap()
            .body;
        let report = check(&fresh, imported, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        let evidence = world_trim_images(&fresh, imported, &Control::NONE).unwrap();
        assert!(
            matches!(
                evidence,
                TrimEvidence::Uncertified {
                    entity: EntityId::Edge(_),
                    reason
                } if reason == expected
            ),
            "{evidence:?}"
        );
    };

    let pcurve = rows(&doc["model"]["curve2s"])
        .iter()
        .position(|row| row["value"].get("Circle").is_some())
        .unwrap();
    let mut shifted = doc.clone();
    let x = &mut shifted["model"]["curve2s"][pcurve]["value"]["Circle"]["frame"]["origin"][0];
    *x = json!(x.as_f64().unwrap().next_up());
    assert_refusal(shifted, TrimReason::Chart);

    let mut rotated = doc.clone();
    let frame = &mut rotated["model"]["curve2s"][pcurve]["value"]["Circle"]["frame"];
    for axis in ["x", "y"] {
        let x = frame[axis][0].as_f64().unwrap();
        let y = frame[axis][1].as_f64().unwrap();
        frame[axis] = json!([x - y * f64::EPSILON, y + x * f64::EPSILON]);
    }
    assert_refusal(rotated, TrimReason::Chart);

    let wall = doc["model"]["surfaces"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find_map(|row| row["value"].get_mut("Cylinder"))
        .unwrap();
    wall["radius"] = json!(wall["radius"].as_f64().unwrap().next_up());
    assert_refusal(doc, TrimReason::Support);
}
