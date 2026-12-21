use super::*;

#[path = "../../../tests/common/planar_bore.rs"]
mod fixture;

#[test]
fn planar_bore_private_occurrences() {
    use super::super::{TrimRegion, TrimRegionKind, pair};
    use arris_io::body;
    use arris_math::Control;
    for (name, centers) in fixture::CASES {
        let mut live = Model::default();
        let original = fixture::build(&mut live, name, centers);
        let mut fresh = Model::default();
        let imported = body::read(
            &mut fresh,
            &body::write(&live, original, &arris_topo::Provenance::default()).unwrap(),
            &Control::NONE,
        )
        .unwrap()
        .body;
        for (m, b) in [(&live, original), (&fresh, imported)] {
            let shells = m.body(b.id).unwrap().shells();
            assert_eq!(shells.len(), 1);
            let shell = shells[0].oriented_by(b.orientation);
            let mut rows = Vec::new();
            for (i, f) in m.shell(shell.id).unwrap().faces().iter().enumerate() {
                let face = f.oriented_by(shell.orientation);
                let mut meter = Meter::default();
                let (support, loops) = boundary(
                    m,
                    face,
                    TrimPosition {
                        shell: 0,
                        face: i,
                        loop_index: 0,
                        coedge: 0,
                    },
                    &mut meter,
                )
                .unwrap_or_else(|e| panic!("{name} face {i}: {e:?}"));
                match support {
                    Support::Plane { origin, normal } => {
                        let coordinate = (origin.coords.dot(&normal)).abs();
                        assert_eq!(coordinate, if normal.z == 0. { 10. } else { 1. });
                    }
                    Support::Wall {
                        center,
                        radius,
                        start,
                        sweep,
                        high,
                    } => {
                        assert!(centers.contains(&center.x));
                        assert_eq!((center.y, center.z, radius, high), (0., -1., 1., 1.));
                        assert_eq!(start.norm_squared(), 1.);
                        assert!([-1, -2].contains(&sweep));
                    }
                }
                rows.push(TrimRegion {
                    shell,
                    face,
                    kind: TrimRegionKind::Planar {
                        origin: Point3::origin(),
                        normal_z: 1,
                    },
                    loops,
                });
            }
            pair(&mut rows, &mut Meter::default()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            if name == "plate-split-bore" {
                assert!(rows.iter().flat_map(|r| &r.loops).any(|l| {
                    let [a, b] = l.uses.as_slice() else {
                        return false;
                    };
                    match (a.image, b.image) {
                        (
                            TrimImage::Arc {
                                start: a,
                                end: b,
                                sweep: s,
                                ..
                            },
                            TrimImage::Arc {
                                start: c,
                                end: d,
                                sweep: t,
                                ..
                            },
                        ) => a == d && b == c && s == t && s.abs() == 1,
                        _ => false,
                    }
                }));
                for alter in [
                    Vec::pop as fn(&mut Vec<TrimUse>) -> Option<TrimUse>,
                    |uses| {
                        uses.push(uses[0]);
                        None
                    },
                    |uses| {
                        uses[0].edge = uses[0].edge.reversed();
                        None
                    },
                ] {
                    let mut bad = rows.clone();
                    alter(&mut bad[0].loops[0].uses);
                    assert!(matches!(
                        pair(&mut bad, &mut Meter::default()),
                        Err(Error::Uncertified(_, TrimReason::Pairing))
                    ));
                }
            }
        }
    }
}

#[test]
fn planar_bore_private_chart_mismatch() {
    use arris_check::{Level, check};
    use arris_io::body;
    use arris_math::Control;
    use arris_topo::Provenance;
    use serde_json::{Value, json};

    let mut model = Model::default();
    let plate = fixture::build(&mut model, "arris-bore-cap-trim-center", &[4.001]);
    let source: Value =
        serde_json::from_str(&body::to_json(&model, plate, &Provenance::default()).unwrap())
            .unwrap();
    let circles = source["model"]["curve2s"].as_array().unwrap();
    let pcurve = circles
        .iter()
        .position(|row| row["value"].get("Circle").is_some())
        .unwrap();
    for change_basis in [false, true] {
        let mut changed = source.clone();
        let data = &mut changed["model"]["curve2s"][pcurve]["value"]["Circle"]["frame"];
        if change_basis {
            for axis in ["x", "y"] {
                let x = data[axis][0].as_f64().unwrap();
                let y = data[axis][1].as_f64().unwrap();
                data[axis][0] = json!(x - y * f64::EPSILON);
                data[axis][1] = json!(y + x * f64::EPSILON);
            }
        } else {
            let x = data["origin"][0].as_f64().unwrap();
            data["origin"][0] = json!(f64::from_bits(x.to_bits() + 1));
        }
        let mut fresh = Model::default();
        let imported = body::from_json(&mut fresh, &changed.to_string(), &Control::NONE)
            .unwrap()
            .body;
        let report = check(&fresh, imported, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty());
        let shell = fresh.body(imported.id).unwrap().shells()[0];
        let faces = fresh.shell(shell.id).unwrap().faces();
        let refusals: Vec<_> = faces
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                boundary(
                    &fresh,
                    f.oriented_by(shell.orientation),
                    TrimPosition {
                        shell: 0,
                        face: i,
                        loop_index: 0,
                        coedge: 0,
                    },
                    &mut Meter::default(),
                )
                .err()
            })
            .collect();
        assert!(
            matches!(
                refusals.as_slice(),
                [Error::Uncertified(_, TrimReason::Chart)]
            ),
            "{refusals:?}"
        );
    }
}

#[test]
fn planar_bore_private_wall_support_mismatch() {
    let mut m = Model::default();
    let b = fixture::build(&mut m, "arris-bore-cap-trim-center", &[4.001]);
    let shell = m.body(b.id).unwrap().shells()[0];
    let (face, frame, radius) = m
        .shell(shell.id)
        .unwrap()
        .faces()
        .iter()
        .find_map(|f| {
            let face = m.face(f.id).unwrap();
            match *m.surface(face.surface()).unwrap() {
                Surface::Cylinder { frame, radius } => Some((face, frame, radius)),
                _ => None,
            }
        })
        .unwrap();
    let (use_, edge, curve, range) = face.loops()[0]
        .coedges()
        .iter()
        .find_map(|c| {
            let edge = m.edge(c.edge()).unwrap();
            let (id, range) = edge.curve().unwrap();
            let curve = m.curve(id).unwrap();
            matches!(curve, Curve::Circle { .. }).then_some((c, edge, curve, range))
        })
        .unwrap();
    for changed in [
        Surface::Cylinder {
            frame,
            radius: f64::from_bits(radius.to_bits() + 1),
        },
        Surface::Cylinder {
            frame: Frame::new(frame.origin() + Vec3::x(), *frame.z(), *frame.x()).unwrap(),
            radius,
        },
    ] {
        assert_eq!(
            curve_use(
                &changed,
                curve,
                m.curve2(use_.pcurve()).unwrap(),
                range,
                [
                    m.vertex(edge.start()).unwrap().point(),
                    m.vertex(edge.end()).unwrap().point()
                ],
                use_.orientation()
            )
            .unwrap_err(),
            TrimReason::Support
        );
    }
}
