//! Exact Dec 4 and 5 Nightly minima. The printed units are already normalized.

use super::*;
use arris_debug::prop::body::MultiTool;
use arris_math::nalgebra::{Quaternion, Unit};
use arris_topo::Edge;

fn rotation([x, y, z, w]: [f64; 4]) -> UnitQuaternion<f64> {
    Unit::new_unchecked(Quaternion::new(w, x, y, z))
}

fn tool(through: (f64, f64, f64), direction: [f64; 3], radius: f64) -> MultiTool {
    MultiTool {
        through,
        direction: Unit::new_unchecked(Vec3::from(direction)),
        radius,
    }
}

#[test]
fn split_side_dec04_fillet_1_3() {
    let case = Case {
        cut: MultiCut {
            target: MultiTarget::Cylinder {
                radius: 6.163005236184316,
                height: 11.527933836474396,
            },
            tools: vec![
                tool(
                    (0.15932948778234124, 0.8809150287123071, 0.2697524131568776),
                    [
                        -0.9274871451173108,
                        0.07323899706433377,
                        -0.36661102677245133,
                    ],
                    0.263928421308806,
                ),
                tool(
                    (0.36457816950683436, 0.6481236988477083, 0.32061071279632286),
                    [
                        -0.15835653061787988,
                        -0.9392991577824663,
                        0.30436869319924814,
                    ],
                    0.17395272483197954,
                ),
            ],
            pose: Isometry::new(
                rotation([
                    0.8344570824758811,
                    -0.12313534229830148,
                    -0.489071942321651,
                    0.22209840210287074,
                ]),
                Vec3::new(-55.48989360209039, -79.258242955189, 13.782762786086854),
            ),
        },
        kind: Kind::Drilled(2),
        at: [
            0.0977009025573913,
            0.05913370971309036,
            -0.20904400591171257,
        ],
        turn: rotation([
            -0.9112062620614222,
            0.39610494848488215,
            -0.06757445424971498,
            -0.09076183613553092,
        ]),
    };
    replay(
        &case,
        Draw {
            label: "dec04-1-3",
            side: PlaneSide::Negative,
            stripes: [(79, 119), (80, 118)],
            supports: &[(41, 114), (43, 115), (44, 116), (47, 117)],
            nurbs_seam: Some(244),
        },
    );
}

#[test]
fn split_side_dec04_fillet_3_100() {
    let case = Case {
        cut: MultiCut {
            target: MultiTarget::Cylinder {
                radius: 3.0445040012948277,
                height: 16.28079875206859,
            },
            tools: vec![
                tool((0.1, 0.1, 0.1), [1.0, 0.0, 0.0], 0.1),
                tool((0.1, 0.1, 0.1), [1.0, 0.0, 0.0], 0.1),
            ],
            pose: Isometry::new(
                rotation([
                    -0.3436439719950598,
                    -0.4447846463777837,
                    -0.7761583913164729,
                    -0.285750923790411,
                ]),
                Vec3::new(0.0, -29.32367633130588, -94.92466207142941),
            ),
        },
        kind: Kind::Plain,
        at: [0.0, 0.0, 0.20953847135848694],
        turn: rotation([
            0.5230175065265749,
            0.10143710733303696,
            0.324071521885736,
            -0.7817549806846729,
        ]),
    };
    replay(
        &case,
        Draw {
            label: "dec04-3-100",
            side: PlaneSide::Negative,
            stripes: [(38, 83), (39, 84)],
            supports: &[(28, 80), (29, 81), (30, 82)],
            nurbs_seam: Some(150),
        },
    );
}

#[test]
fn split_side_dec05_fillet_0_135() {
    let case = Case {
        cut: MultiCut {
            target: MultiTarget::Rounded {
                extent: Vec3::new(19.214501754421924, 10.524405750999906, 18.605318858346063),
                corner: 3.088465642077191,
            },
            tools: vec![
                tool((0.1, 0.1, 0.1), [1.0, 0.0, 0.0], 0.1),
                tool((0.1, 0.1, 0.1), [1.0, 0.0, 0.0], 0.1),
            ],
            pose: Isometry::new(rotation([0.0, 1.0, 0.0, 0.0]), Vec3::new(0.0, 0.0, 0.0)),
        },
        kind: Kind::Plain,
        at: [
            -0.29334394790711205,
            -0.10466944894802042,
            0.2960673951263359,
        ],
        turn: rotation([
            0.7387439619319971,
            0.058948642614749545,
            0.6624102150719743,
            0.1095222498453869,
        ]),
    };
    replay(
        &case,
        Draw {
            label: "dec05-0-135",
            side: PlaneSide::Positive,
            stripes: [(82, 70), (81, 69)],
            supports: &[(38, 64), (39, 65), (41, 66), (42, 67), (44, 68)],
            nurbs_seam: None,
        },
    );
}

#[test]
fn split_side_dec05_fillet_2_131() {
    let case = Case {
        cut: MultiCut {
            target: MultiTarget::Cylinder {
                radius: 1.1200866578855597,
                height: 16.612551739452968,
            },
            tools: vec![
                tool(
                    (0.23699964984125435, 0.354817061478877, 0.8656912001851762),
                    [
                        0.09435630920283287,
                        0.27581344333029595,
                        -0.9565687802724407,
                    ],
                    0.14472896685916506,
                ),
                tool((0.1, 0.1, 0.1), [1.0, 0.0, 0.0], 0.1),
            ],
            pose: Isometry::new(rotation([0.0, 1.0, 0.0, 0.0]), Vec3::new(0.0, 0.0, 0.0)),
        },
        kind: Kind::Drilled(1),
        at: [0.0, 0.056941475153632105, 0.29998686784854206],
        turn: rotation([
            -0.5578301734000441,
            -0.11550166726653467,
            -0.5660597452311577,
            0.5958701430110126,
        ]),
    };
    replay(
        &case,
        Draw {
            label: "dec05-2-131",
            side: PlaneSide::Negative,
            stripes: [(46, 69), (47, 70)],
            supports: &[(31, 66), (32, 67), (33, 68)],
            nurbs_seam: Some(98),
        },
    );
}

struct Draw {
    label: &'static str,
    side: PlaneSide,
    stripes: [(u32, u32); 2],
    supports: &'static [(u32, u32)],
    nurbs_seam: Option<u32>,
}

fn replay(case: &Case, draw: Draw) {
    let mut model = Model::default();
    let (_, plane, halves) = split_of(&mut model, case).unwrap().unwrap();
    let (probe, _) = primitive_box(
        &mut model,
        Point3::new(-3.0, -3.0, -3.0),
        Point3::new(3.0, 3.0, 3.0),
    )
    .unwrap();
    let probe = transform(&mut model, probe, &case.cut.pose).unwrap().0;
    for (side_kind, side) in [
        (PlaneSide::Positive, halves.positive),
        (PlaneSide::Negative, halves.negative),
    ] {
        let made = cut(&mut model, side, probe);
        settle(&model, "cut preceding fillet", &[side, probe], made).unwrap();
        let made = fuse(&mut model, side, probe);
        settle(&model, "fuse preceding fillet", &[side, probe], made).unwrap();
        let cap = halves
            .provenance
            .generated_from(Role::Split(SplitPart::Cap(side_kind)))
            .iter()
            .find_map(|s| match s.id {
                EntityId::Face(id) => Some(Face::forward(id)),
                _ => None,
            })
            .unwrap();
        let rim = model.face(cap.id).unwrap().loops()[0].coedges()[0].edge_use();
        let made = fillet(&mut model, side, &[rim], 0.05);
        if side_kind == draw.side {
            assert_eq!(rim.id.index(), draw.stripes[0].0);
            assert_eq!(rim.orientation, arris_topo::Orientation::Forward);
            let directory = std::env::var_os("ARRIS_SPLIT_DEC4_5_CAPTURE")
                .map(|path| std::path::Path::new(&path).join(draw.label));
            if let Some(directory) = &directory {
                capture(directory, &model, &halves, &plane, rim, &made, &draw);
            }
            let (built, provenance) = made.unwrap();
            audit(&model, &[side], built, &provenance).unwrap();
            assert_fillet_provenance(&draw, &provenance);
            assert_clean(&model, "positive split side", halves.positive).unwrap();
            assert_clean(&model, "negative split side", halves.negative).unwrap();
            assert_back(
                &model,
                halves.positive,
                &halves.provenance,
                "positive split side",
            );
            assert_back(
                &model,
                halves.negative,
                &halves.provenance,
                "negative split side",
            );
            let live = check(&model, built, Level::Full);
            let native = back_report(&model, built, &provenance);
            assert!(
                live.is_ok()
                    && live.unchecked().is_empty()
                    && native.is_ok()
                    && native.unchecked().is_empty(),
                "fillet of the {side_kind:?} side\nlive Full\n{live}native read-back Full\n{native}"
            );
            if let Some(seam) = draw.nurbs_seam {
                let mut pair = draw.stripes.map(|(_, stripe)| stripe);
                pair.sort_unstable();
                let witness = nurbs_seam_record(&model, pair, seam, draw.label == "dec05-2-131");
                if let Some(directory) = directory {
                    std::fs::write(
                        directory.join("nurbs_seam.json"),
                        serde_json::to_string_pretty(&witness).unwrap() + "\n",
                    )
                    .unwrap();
                }
            }
            return;
        }

        // A negative draw follows the positive side's complete property
        // prefix, including calls whose result is a typed refusal.
        let chamfered = chamfer(&mut model, side, &[rim], 0.05);
        for (name, made) in [("preceding fillet", made), ("preceding chamfer", chamfered)] {
            if !matches!(made, Err(OpError::Internal(_))) {
                settle(&model, name, &[side], made).unwrap();
            }
        }
        let offset = offset_faces(&mut model, side, &[cap], 0.05);
        let shelled = shell(&mut model, side, &[cap], 0.05, ShellSide::Inward);
        for (name, made) in [("preceding offset", offset), ("preceding shell", shelled)] {
            if !matches!(made, Err(OpError::Internal(_))) {
                settle(&model, name, &[side], made).unwrap();
            }
        }
    }
    panic!("draw {} did not reach its selected side", draw.label);
}

fn assert_fillet_provenance(draw: &Draw, provenance: &Provenance) {
    for (rim, stripe) in draw.stripes {
        let rim = Edge::forward(arris_topo::EdgeId::new(rim, 0)).shape();
        assert!(provenance.is_deleted(rim));
        let faces = provenance
            .generated_from(rim)
            .iter()
            .copied()
            .filter(|shape| matches!(shape.id, EntityId::Face(_)))
            .collect::<Vec<_>>();
        assert_eq!(faces, [Face::forward(FaceId::new(stripe, 0)).shape()]);
    }
    for &(before, after) in draw.supports {
        let before = Face::forward(FaceId::new(before, 0)).shape();
        let after = Face::forward(FaceId::new(after, 0)).shape();
        assert_eq!(provenance.modified_from(before), [after]);
    }
}

fn back_report(model: &Model, body: Body, provenance: &Provenance) -> arris_check::Report {
    let bytes = arris_io::body::write(model, body, provenance).unwrap();
    let mut read_back = Model::default();
    let read = arris_io::body::read(&mut read_back, &bytes, &arris_ops::Control::NONE).unwrap();
    check(&read_back, read.body, Level::Full)
}

fn assert_back(model: &Model, body: Body, provenance: &Provenance, name: &str) {
    let report = back_report(model, body, provenance);
    assert!(
        report.is_ok() && report.unchecked().is_empty(),
        "{name} native read-back Full\n{report}"
    );
}

fn capture(
    directory: &std::path::Path,
    model: &Model,
    halves: &Split,
    plane: &Frame,
    rim: Edge,
    made: &Made,
    draw: &Draw,
) {
    use arris_io::{body, native, step};
    use serde_json::json;
    use std::fs;

    fs::create_dir_all(directory).unwrap();
    fs::write(
        directory.join("model.arris"),
        native::to_bytes(model).unwrap(),
    )
    .unwrap();
    let edge = model.edge(rim.id).unwrap();
    let (curve, range) = edge.curve().unwrap();
    let selector = model.curve(curve).unwrap().eval(range.midpoint()).point;
    let above = mass_properties(model, halves.positive).unwrap();
    let below = mass_properties(model, halves.negative).unwrap();
    let probes = [
        ("positive_center", above.centroid),
        ("negative_center", below.centroid),
        ("selected_rim", selector),
    ];
    let record = |name: &str, shape: Body, provenance: &Provenance| {
        let live = check(model, shape, Level::Full);
        let back = back_report(model, shape, provenance);
        fs::write(
            directory.join(format!("{name}.txt")),
            format!("live Full\n{live}native read-back Full\n{back}"),
        )
        .unwrap();
        fs::write(
            directory.join(format!("{name}.arris")),
            body::write(model, shape, provenance).unwrap(),
        )
        .unwrap();
        fs::write(
            directory.join(format!("{name}.dump")),
            dump_text(model, shape).unwrap(),
        )
        .unwrap();
        match step::write(model, &[shape]) {
            Ok(data) => fs::write(directory.join(format!("{name}.step")), data).unwrap(),
            Err(error) => fs::write(
                directory.join(format!("{name}.step-error.txt")),
                error.to_string(),
            )
            .unwrap(),
        }
        let measures = mass_properties(model, shape).unwrap();
        let classes = probes.map(|(label, point)| {
            let state = match classify_point(model, shape, point) {
                Ok(Classification::Inside) => "in",
                Ok(Classification::Outside) => "out",
                Ok(Classification::On(_)) => "on",
                Err(_) => "error",
            };
            (label, state)
        });
        json!({
            "shells_faces_edges_vertices": counts(model, shape).unwrap(),
            "classifications": classes.into_iter().collect::<std::collections::BTreeMap<_,_>>(),
            "centroid": measures.centroid.coords.as_slice(),
            "volume": measures.volume,
            "area": measures.area,
        })
    };
    let positive = record("positive", halves.positive, &halves.provenance);
    let negative = record("negative", halves.negative, &halves.provenance);
    let (side, operand) = match draw.side {
        PlaneSide::Positive => (halves.positive, &positive),
        PlaneSide::Negative => (halves.negative, &negative),
    };
    let blend = match made {
        Ok((built, provenance)) => {
            let result = record("result", *built, provenance);
            let audited = audit(model, &[side], *built, provenance);
            fs::write(
                directory.join("provenance.txt"),
                format!("{audited:?}\n{provenance:#?}\n"),
            )
            .unwrap();
            let mut pair = draw.stripes.map(|(_, stripe)| stripe);
            pair.sort_unstable();
            let section = section_record(model, pair);
            if draw.label == "dec05-0-135" {
                fs::write(
                    directory.join("cylinder.json"),
                    serde_json::to_string_pretty(&cylinder_record(model, pair)).unwrap() + "\n",
                )
                .unwrap();
            }
            json!({
                "result": result,
                "body": built.id.to_string(),
                "audit": format!("{audited:?}"),
                "section": section,
                "change": {
                    "area": result["area"].as_f64().unwrap() - operand["area"].as_f64().unwrap(),
                    "volume": result["volume"].as_f64().unwrap() - operand["volume"].as_f64().unwrap(),
                },
            })
        }
        Err(error) => json!({"error": format!("{error:?}")}),
    };
    let data = json!({
        "plane": {
            "origin": plane.origin().coords.as_slice(),
            "normal": plane.z().as_slice(),
            "x": plane.x().as_slice(),
        },
        "rim": format!("{:?} {}", rim.orientation, rim.id),
        "rim_range": [range.lo(), range.hi()],
        "rim_tolerance": edge.tolerance(),
        "selector": selector.coords.as_slice(),
        "probes": probes.map(|(label, point)| json!({"label": label, "point": point.coords.as_slice()})),
        "positive": positive,
        "negative": negative,
        "blend": blend,
    });
    fs::write(
        directory.join("arris.json"),
        serde_json::to_string_pretty(&data).unwrap() + "\n",
    )
    .unwrap();
}

fn section_record(model: &Model, pair: [u32; 2]) -> serde_json::Value {
    use arris_geom::trace_section;
    use arris_math::{Aabb, Meter};
    use serde_json::json;
    let [a, b] = pair.map(|index| model.face(FaceId::new(index, 0)).unwrap());
    let [sa, sb] = [a, b].map(|face| model.surface(face.surface()).unwrap());
    let tolerance = model.precision().tolerance();
    // A NURBS section uses the surface domains, independent of this box.
    let within = Aabb {
        min: [0.0; 3],
        max: [0.0; 3],
    };
    let trace = trace_section(sa, sb, &within, tolerance, &mut Meter::default());
    let outcome = match trace {
        Ok(trace) => json!({
            "branches": trace.branches().len(),
            "isocurves": trace.circles().len(),
            "points": trace.points().len(),
        }),
        Err(error) => json!({"error": format!("{error:?}")}),
    };
    let faces = [(a, sa), (b, sb)].map(|(face, surface)| {
        let domains = match surface {
            Surface::Nurbs(spline) => Some(spline.domain().map(|i| [i.lo(), i.hi()])),
            _ => None,
        };
        let coedges = face
            .loops()
            .iter()
            .map(|wire| {
                wire.coedges()
                    .iter()
                    .map(|c| {
                        let edge = model.edge(c.edge()).unwrap();
                        let (_, range) = edge.curve().unwrap();
                        let pcurve = model.curve2(c.pcurve()).unwrap();
                        let uv =
                            [range.lo(), range.hi()].map(|t| pcurve.eval(t).point.coords.into());
                        let uv: [[f64; 2]; 2] = uv;
                        json!({
                            "edge": c.edge().to_string(),
                            "orientation": format!("{:?}", c.orientation()),
                            "pcurve": c.pcurve().to_string(),
                            "pcurve_kind": format!("{:?}", pcurve.kind()),
                            "range": [range.lo(), range.hi()],
                            "tolerance": edge.tolerance(),
                            "uv_ends": uv,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        json!({
            "surface": face.surface().to_string(),
            "kind": format!("{:?}", surface.kind()),
            "domains": domains,
            "tolerance": face.tolerance(),
            "coedges": coedges,
        })
    });
    json!({ "faces": pair, "trims": faces, "outcome": outcome })
}

fn nurbs_seam_record(
    model: &Model,
    pair: [u32; 2],
    seam: u32,
    discarded_flush: bool,
) -> serde_json::Value {
    use arris_check::domain::{FaceDomain, shifts};
    use arris_geom::{Curve2, GeomError, trace_section};
    use arris_math::{Interval, Meter, real};
    use arris_topo::EdgeId;
    use serde_json::json;

    let seam = EdgeId::new(seam, 0);
    let edge = model.edge(seam).unwrap();
    let (arc, extent) = edge.curve().unwrap();
    let arc = model.curve(arc).unwrap();
    let faces = pair.map(|id| FaceId::new(id, 0));
    let [a, b] = faces.map(|id| model.face(id).unwrap());
    let [sa, sb] = [a, b].map(|face| model.surface(face.surface()).unwrap());
    let shared = a.loops()[0]
        .coedges()
        .iter()
        .filter_map(|left| {
            b.loops()[0]
                .coedges()
                .iter()
                .find(|right| left.edge() == right.edge())
                .map(|right| (left.edge(), left.orientation() != right.orientation()))
        })
        .collect::<Vec<_>>();
    assert_eq!(shared, [(seam, true)]);
    let within = arc.bounds(extent).unwrap();
    let precision = model.precision();
    let trace = |a, b| trace_section(a, b, &within, precision.tolerance(), &mut Meter::default());
    let whole = trace(sa, sb);
    let (section, tail) = if discarded_flush {
        assert!(matches!(whole, Err(GeomError::Unsupported { .. })));
        let [Surface::Nurbs(left), Surface::Nurbs(right)] = [sa, sb] else {
            panic!("both stripes must be NURBS");
        };
        let [left_trim, right_trim] = faces.map(|id| {
            let face = model.face(id).unwrap();
            let domain = FaceDomain::of(model, id, precision.parametric_tolerance).unwrap();
            let mut extent = [f64::INFINITY, f64::NEG_INFINITY];
            let mut include = |v: f64| {
                extent[0] = extent[0].min(v);
                extent[1] = extent[1].max(v);
            };
            for polygon in domain.polygons() {
                for p in polygon.points() {
                    include(p.y);
                }
            }
            for use_ in face.loops().iter().flat_map(|wire| wire.coedges()) {
                let (_, range) = model.edge(use_.edge()).unwrap().curve().unwrap();
                let pcurve = model.curve2(use_.pcurve()).unwrap();
                match pcurve {
                    Curve2::Line { .. } => {
                        for t in [range.lo(), range.hi()] {
                            include(pcurve.point(t).y);
                        }
                    }
                    Curve2::Nurbs(curve) => {
                        assert!(curve.domain().contains(range.lo()));
                        assert!(curve.domain().contains(range.hi()));
                        for p in curve.control_points() {
                            include(p.y);
                        }
                    }
                    _ => panic!("expected a line or NURBS pcurve"),
                }
            }
            extent
        });
        let clip = |spline: &arris_geom::NurbsSurface, [lo, hi]: [f64; 2]| {
            Surface::Nurbs(
                spline
                    .clipped([
                        spline.domain()[0],
                        Interval::new(real::next_down(lo), -real::next_down(-hi)).unwrap(),
                    ])
                    .unwrap(),
            )
        };
        let [u, v] = left.knots().map(|knots| {
            let [lo, hi] = *knots.windows(2).find(|span| span[0] < span[1]).unwrap() else {
                unreachable!()
            };
            Interval::new(lo, hi).unwrap()
        });
        let mut projected_v = [f64::INFINITY, f64::NEG_INFINITY];
        let mut max_gap = 0.0_f64;
        for u in u.samples(9) {
            for v in v.samples(9) {
                let point = left.eval(u, v).point;
                let projected = right.project(point).unwrap();
                max_gap = max_gap.max(projected.distance);
                projected_v[0] = projected_v[0].min(projected.uv.y);
                projected_v[1] = projected_v[1].max(projected.uv.y);
            }
        }
        assert!(max_gap <= precision.default_tolerance);
        assert!(v.hi() < left_trim[0]);
        assert!(projected_v[0] > right_trim[1]);
        let retained = trace(&clip(left, left_trim), &clip(right, right_trim)).unwrap();
        (
            retained,
            Some(json!({
                "left_patch": [[u.lo(), u.hi()], [v.lo(), v.hi()]],
                "right_projection_v": projected_v,
                "max_distance": max_gap,
                "trim_v": [left_trim, right_trim],
            })),
        )
    } else {
        (whole.unwrap(), None)
    };
    assert!(section.branches().is_empty());
    assert!(section.points().is_empty());
    let [isocurve] = section.circles() else {
        panic!("one section isocurve expected");
    };
    let curve = &isocurve.circle;
    let mut trace_to_edge = 0.0_f64;
    let mut edge_to_trace = 0.0_f64;
    for t in curve.domain().samples(64) {
        let point = curve.point(t);
        let t = arc.project(point).unwrap().t;
        let gap = shifts(arc.period())
            .map(|shift| (arc.point((t + shift).clamp(extent.lo(), extent.hi())) - point).norm())
            .fold(f64::INFINITY, f64::min);
        trace_to_edge = trace_to_edge.max(gap);
    }
    for t in extent.samples(64) {
        edge_to_trace = edge_to_trace.max(curve.project(arc.point(t)).unwrap().distance);
    }
    assert!(trace_to_edge <= edge.tolerance());
    assert!(edge_to_trace <= edge.tolerance());
    json!({
        "section": {"branches": 0, "isocurves": 1, "points": 0},
        "arc": {
            "id": seam.to_string(),
            "trace_to_edge_max": trace_to_edge,
            "edge_to_trace_max": edge_to_trace,
        },
        "discarded_flush_sample": tail,
    })
}

fn cylinder_record(model: &Model, pair: [u32; 2]) -> serde_json::Value {
    use arris_geom::{Curve2, Surface};
    use serde_json::json;

    let faces = pair.map(|index| model.face(FaceId::new(index, 0)).unwrap());
    let [Surface::Cylinder { frame, radius }, Surface::Nurbs(spline)] =
        faces.map(|face| model.surface(face.surface()).unwrap())
    else {
        panic!("the retained supports are a cylinder and a spline");
    };
    let trims = faces.map(|face| {
        face.loops()[0]
            .coedges()
            .iter()
            .map(|coedge| {
                let edge = model.edge(coedge.edge()).unwrap();
                let (_, range) = edge.curve().unwrap();
                match model.curve2(coedge.pcurve()).unwrap() {
                    Curve2::Line { origin, direction } => json!({
                        "line": [
                            [origin.x, origin.y],
                            [direction.x, direction.y],
                            [range.lo(), range.hi()],
                        ]
                    }),
                    Curve2::Nurbs(curve) => {
                        let poles: Vec<[f64; 2]> = curve
                            .control_points()
                            .iter()
                            .map(|p| p.coords.into())
                            .collect();
                        json!({"poles": poles})
                    }
                    other => panic!("unexpected trim kind: {:?}", other.kind()),
                }
            })
            .collect::<Vec<_>>()
    });
    let poles: Vec<[f64; 3]> = spline
        .control_points()
        .iter()
        .map(|p| p.coords.into())
        .collect();
    let axes = [frame.x(), frame.y(), frame.z()].map(|axis| <[f64; 3]>::from(axis.into_inner()));
    json!({
        "origin": frame.origin().coords.as_slice(),
        "axes": axes,
        "radius": radius,
        "degree": spline.degree(),
        "counts": spline.counts(),
        "knots": spline.knots(),
        "poles": poles,
        "weights": spline.weights(),
        "trims": trims,
    })
}
