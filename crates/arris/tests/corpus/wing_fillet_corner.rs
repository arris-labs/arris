use std::collections::{BTreeMap, BTreeSet};

use arris::check::{Classification, Level, check, classify_point};
use arris::geom::{Curve, Surface};
use arris::io::{body as native_body, native, step};
use arris::math::{Control, Isometry, Point3, Stop, Vec2, Vec3, nalgebra::UnitQuaternion, real};
use arris::ops::{BlendReason, OpError, Reason, fillet, query::tight_bounds, transform};
use arris::topo::{Body, Edge, Face, Model, Shell, Vertex, entity, provenance::audit};
use arris_debug::{corpus, dump_text, fixtures, oracle};

const RECIPE: &str = "blend/benchcad-wing-fillet-corner";

/// Both half-edges own the cylinder and its boundaries. Interruption
/// inside the wall-crossing bisection leaves the whole arena intact.
#[test]
fn blend_wing_fillet_corner_provenance_and_native() {
    let dir = fixtures::corpus_root().join(RECIPE);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let operand = inputs.bodies["operand"];
    let mut model = inputs.model.clone();
    let before = native::to_bytes(&model).unwrap();
    let original = dump_text(&model, operand).unwrap();
    let shape_at = |point| {
        let Classification::On(shape) =
            classify_point(&inputs.model, operand, Point3::from(point)).unwrap()
        else {
            panic!("expected a boundary at {point:?}");
        };
        shape
    };
    let roots = [shape_at([7.0, 0.2915, 0.0]), shape_at([7.0, -0.2915, 0.0])];
    let split = shape_at([7.0, 0.0, 0.0]);
    let cap_rim = shape_at([0.0, 7.0, 0.0]);
    let partition = shape_at([6.9, 0.583, 0.0]);
    let bore_seam = model
        .edges(operand)
        .unwrap()
        .into_iter()
        .find(|e| {
            let edge = model.edge(e.id).unwrap();
            [edge.start(), edge.end()].map(|v| model.vertex(v).unwrap().point())
                == [Point3::new(3.2, 0.0, 0.0), Point3::new(3.2, 0.0, 8.0)]
        })
        .unwrap();

    // Fifteen ticks read the edges and build the stripes, and the next
    // starts the join. This budget reaches its first wall root.
    let budget = 30;
    let Err(corpus::CorpusError::Op {
        source: OpError::Interrupted(stop),
        ..
    }) = inputs.run_result(&mut model, &Control::budget(budget))
    else {
        panic!("the cap join should stop at the wall crossing");
    };
    assert_eq!((stop.by, stop.steps), (Stop::Budget, budget));
    assert_eq!(native::to_bytes(&model).unwrap(), before);

    let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
    let record = &result.provenance;
    audit(&model, &[operand], result.body, record).unwrap();
    assert_eq!(dump_text(&model, operand).unwrap(), original);
    for shape in roots.into_iter().chain([split]) {
        assert!(record.deleted().any(|e| e == shape));
    }
    assert_eq!(
        record
            .deleted()
            .filter(|&e| Face::try_from(e).is_ok())
            .count(),
        2,
        "both sliver faces are consumed",
    );
    for shape in [cap_rim, partition] {
        assert_eq!(record.modified_from(shape).len(), 1);
    }
    assert!(record.modified_from(bore_seam.shape()).is_empty());
    assert!(
        model
            .edges(result.body)
            .unwrap()
            .iter()
            .any(|e| e.id == bore_seam.id)
    );
    let shared = record.generated_pair(roots[0], roots[1]);
    let [stripe] = shared
        .iter()
        .filter_map(|&e| Face::try_from(e).ok())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let face = model.face(stripe.id).unwrap();
    let Surface::Cylinder { radius, .. } = model.surface(face.surface()).unwrap() else {
        panic!("expected one analytic cylindrical face through the split");
    };
    assert_eq!(*radius, 0.443);
    assert_eq!(
        shared
            .iter()
            .filter(|&&e| Vertex::try_from(e).is_ok())
            .count(),
        8
    );
    assert_eq!(
        shared
            .iter()
            .filter(|&&e| Edge::try_from(e).is_ok())
            .count(),
        8
    );
    assert_eq!(face.loops()[0].coedges().len(), 8);
    assert_cone_sections(&model, stripe);
    let rim = Edge::try_from(record.modified_from(cap_rim)[0]).unwrap();
    let (curve, range) = model.edge(rim.id).unwrap().curve().unwrap();
    let Curve::Circle { radius, .. } = model.curve(curve).unwrap() else {
        panic!("the retained cone rim is circular");
    };
    assert!(
        (radius * range.length() - 40.76966252623454).abs()
            <= model.edge(rim.id).unwrap().tolerance()
    );
    assert_full_and_bounds(&model, result.body);

    let bytes = native_body::write(&model, result.body, record).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let back = native_body::read(&mut read, &bytes, &Control::NONE).unwrap();
    assert_eq!(&back.provenance, record);
    assert_full_and_bounds(&read, back.body);
}

fn assert_cone_sections(model: &Model, stripe: Face) {
    let uses = model.face(stripe.id).unwrap().loops()[0].coedges();
    let mut branches = 0;
    for coedge in uses {
        let edge = model.edge(coedge.edge()).unwrap();
        let (curve, range) = edge.curve().unwrap();
        let curve = model.curve(curve).unwrap();
        if !matches!(curve, Curve::Nurbs(_)) {
            continue;
        }
        branches += 1;
        let supports = model.edge_uses(coedge.edge()).unwrap();
        assert_eq!(supports.len(), 2);
        let tolerance = edge.tolerance();
        assert!((range.hi() - 0.36122646772336).abs() <= model.precision().angular_tolerance);
        let side = curve.point(range.midpoint()).y.signum();
        for theta in range.samples(257) {
            let (sin, cos) = arris::math::real::sin_cos(theta);
            let x =
                7.0 - 0.443 * arris::math::real::tan(core::f64::consts::FRAC_PI_8) + 0.443 * sin;
            let z = 0.443 * (1.0 - cos);
            let rho = 7.0 - 0.091 * z;
            let expected = Point3::new(x, side * (rho * rho - x * x).sqrt(), z);
            let p = curve.point(theta);
            assert!((p - expected).norm() <= tolerance);
            for use_ in supports {
                let owner = model.face(use_.face).unwrap();
                let surface = model.surface(owner.surface()).unwrap();
                let coedge = &owner.loops()[use_.loop_index].coedges()[use_.coedge_index];
                let uv = model.curve2(coedge.pcurve()).unwrap().point(theta);
                assert!((p - surface.point(uv.x, uv.y)).norm() <= tolerance);
            }
        }
    }
    assert_eq!(branches, 2);
}

fn assert_full_and_bounds(model: &Model, body: Body) {
    assert_full(model, body);
    let bounds = tight_bounds(model, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let oracle_min = [-7.0000001, -7.0000001, -1.0e-7];
    let oracle_max = [17.505685298777024, 7.0000001, 15.99575132110361];
    let reach = 3.0 * model.precision().default_tolerance;
    for (got, oracle) in bounds
        .min
        .into_iter()
        .zip(oracle_min)
        .chain(bounds.max.into_iter().zip(oracle_max))
    {
        assert!((got - oracle).abs() <= reach, "{bounds:?}");
    }
}

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

fn selected_edges(model: &Model, body: Body, pose: &Isometry) -> [Edge; 5] {
    // Both halves of the lower root, then the three unsplit lines.
    [
        [7.0, 0.2915, 0.0],
        [7.0, -0.2915, 0.0],
        [5.5, 0.0, 8.0],
        [17.5, 0.0, 10.5],
        [12.25, 0.0, 16.0],
    ]
    .map(|p| {
        let point = pose.apply(Point3::from(p));
        let Classification::On(shape) = classify_point(model, body, point).unwrap() else {
            panic!("expected a selected edge at {point:?}");
        };
        Edge::try_from(shape).unwrap()
    })
}

/// Reversing the input selection and moving the whole operand still produce
/// the same measured fillet in the original coordinates.
#[test]
fn blend_wing_fillet_corner_reversed_and_posed() {
    let inputs = corpus::inputs(&fixtures::corpus_root().join(RECIPE), "default").unwrap();
    let mut model = inputs.model;
    let operand = inputs.bodies["operand"];
    let pose = Isometry::new(
        UnitQuaternion::from_axis_angle(
            &arris::math::UnitVec3::new_normalize(Vec3::new(1.0, 2.0, 3.0)),
            0.71,
        ),
        Vec3::new(4.0, -3.0, 1.5),
    );
    let (placed, _) = transform(&mut model, operand, &pose, &Control::NONE).unwrap();
    let mut edges = selected_edges(&model, placed, &pose);
    edges.reverse();
    let (made, record) = fillet(&mut model, placed, &edges, 0.443, &Control::NONE).unwrap();
    audit(&model, &[placed], made, &record).unwrap();
    assert_full(&model, made);
    let (canonical, _) = transform(&mut model, made, &pose.inverse(), &Control::NONE).unwrap();
    assert_full_and_bounds(&model, canonical);
    let text = step::write(&model, &[canonical]).unwrap();
    oracle::compare(RECIPE, &text, None, "wing-fillet-reversed-and-posed").unwrap();
}

/// Shift the periodic pcurves by a whole period and widen one sliver's
/// tolerances along its incidence, preserving the 3D operand.
fn chart_and_tolerance(model: &mut Model, body: Body, edge: Edge) -> Body {
    let sliver = model
        .edge_uses(edge.id)
        .unwrap()
        .iter()
        .map(|use_| use_.face)
        .find(|&face| model.face(face).unwrap().loops()[0].coedges().len() == 3)
        .unwrap();
    let face = model.face(sliver).unwrap();
    let tolerance = 2.0 * face.tolerance();
    let boundary: BTreeSet<_> = face.loops()[0].coedges().iter().map(|e| e.edge()).collect();
    let ends: BTreeSet<_> = boundary
        .iter()
        .flat_map(|&id| {
            let e = model.edge(id).unwrap();
            [e.start(), e.end()]
        })
        .collect();
    let vertices: BTreeMap<_, _> = ends
        .into_iter()
        .map(|id| {
            let v = *model.vertex(id).unwrap();
            let new = model
                .raw()
                .add_vertex(entity::Vertex::new(v.point(), v.tolerance().max(tolerance)));
            (id, new)
        })
        .collect();
    let mut edges = BTreeMap::new();
    for e in model.edges(body).unwrap() {
        let old = *model.edge(e.id).unwrap();
        let start = vertices.get(&old.start()).copied().unwrap_or(old.start());
        let end = vertices.get(&old.end()).copied().unwrap_or(old.end());
        if start != old.start() || end != old.end() {
            let limit = if boundary.contains(&e.id) {
                old.tolerance().max(tolerance)
            } else {
                old.tolerance()
            };
            let new = model
                .raw()
                .add_edge(entity::Edge::new(old.geometry(), start, end, limit));
            edges.insert(e.id, new);
        }
    }
    let [shell] = model.body(body.id).unwrap().shells() else {
        panic!("one shell in the bored wing");
    };
    let shell = *shell;
    let faces = model.shell(shell.id).unwrap().faces().to_vec();
    let mut periodic = 0;
    let faces = faces
        .into_iter()
        .map(|face| {
            let old = model.face(face.id).unwrap().clone();
            let period = model.surface(old.surface()).unwrap().period()[0];
            periodic += usize::from(period.is_some());
            let loops = old
                .loops()
                .iter()
                .map(|ring| {
                    let coedges = ring
                        .coedges()
                        .iter()
                        .map(|coedge| {
                            let mut pc = coedge.pcurve();
                            if let Some(period) = period {
                                let curve = model.curve2(pc).unwrap();
                                pc = model.add_curve2(curve.translated(Vec2::new(period, 0.0)));
                            }
                            let id = edges.get(&coedge.edge()).copied().unwrap_or(coedge.edge());
                            entity::Coedge::new(id, coedge.orientation(), pc)
                        })
                        .collect();
                    entity::Loop::new(coedges)
                })
                .collect();
            let limit = if face.id == sliver {
                tolerance
            } else {
                old.tolerance()
            };
            let id = model
                .raw()
                .add_face(entity::Face::new(old.surface(), loops, limit));
            Face::new(id, face.orientation)
        })
        .collect();
    assert!(periodic >= 2, "the cone and bore are periodic");
    let shell = Shell::new(
        model.raw().add_shell(entity::Shell::new(faces)),
        shell.orientation,
    );
    Body::new(
        model.raw().add_body(entity::Body::solid(vec![shell])),
        body.orientation,
    )
}

#[test]
fn blend_wing_fillet_corner_periodic_chart_and_unequal_tolerances() {
    let inputs = corpus::inputs(&fixtures::corpus_root().join(RECIPE), "default").unwrap();
    let mut model = inputs.model;
    let operand = inputs.bodies["operand"];
    let pose = Isometry::identity();
    let first = selected_edges(&model, operand, &pose)[0];
    let operand = chart_and_tolerance(&mut model, operand, first);
    assert_full(&model, operand);
    let edges = selected_edges(&model, operand, &pose);
    let tol = |edge: Edge| model.edge(edge.id).unwrap().tolerance();
    assert!(tol(edges[0]) > tol(edges[1]));
    let (made, record) = fillet(&mut model, operand, &edges, 0.443, &Control::NONE).unwrap();
    audit(&model, &[operand], made, &record).unwrap();
    assert_full_and_bounds(&model, made);
    let text = step::write(&model, &[made]).unwrap();
    oracle::compare(RECIPE, &text, None, "wing-fillet-periodic-chart").unwrap();
}

#[test]
fn blend_wing_fillet_corner_short_reach_names_incidence() {
    let dir = fixtures::corpus_root().join("blend/benchcad-wing-fillet-corner-short-reach");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let mut model = inputs.model.clone();
    let operand = inputs.bodies["operand"];
    let before = native::to_bytes(&model).unwrap();
    let [lower_a, lower_b, ..] = selected_edges(&model, operand, &Isometry::identity());
    let split = classify_point(&model, operand, Point3::new(7.0, 0.0, 0.0)).unwrap();
    let cone = classify_point(&model, operand, Point3::new(0.0, 6.636, 4.0)).unwrap();
    let (Classification::On(split), Classification::On(cone)) = (split, cone) else {
        panic!("expected the split vertex and cone face");
    };
    let Err(corpus::CorpusError::Op {
        source:
            OpError::Degenerate {
                reason: Reason::Blend(BlendReason::TooLarge),
                entities,
            },
        ..
    }) = inputs.run_result(&mut model, &Control::NONE)
    else {
        panic!("the cap contact falls short of both walls");
    };
    assert_eq!(entities.len(), 3);
    assert!(entities.iter().any(|e| e.id == split.id));
    assert!(entities.iter().any(|e| e.id == cone.id));
    assert!(
        entities
            .iter()
            .any(|e| e.id == lower_a.id.into() || e.id == lower_b.id.into())
    );
    assert_eq!(native::to_bytes(&model).unwrap(), before);
}

#[test]
fn blend_wing_fillet_missing_trim_names_both_edges() {
    let dir = fixtures::corpus_root().join("blend/benchcad-wing-fillet-missing-trim");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let mut model = inputs.model.clone();
    let operand = inputs.bodies["operand"];
    assert_full(&model, operand);
    let before = native::to_bytes(&model).unwrap();
    let edge_at = |point| {
        let Classification::On(shape) = classify_point(&model, operand, point).unwrap() else {
            panic!("expected an edge at {point:?}");
        };
        Edge::try_from(shape).unwrap()
    };
    let rim_radius = 6.272;
    let cap_rim = edge_at(Point3::new(
        -(real::powi(rim_radius, 2) - real::powi(0.65, 2)).sqrt(),
        0.65,
        10.0,
    ));
    let upper_edge = edge_at(Point3::new(-6.25, 0.0, 10.0));
    let rim = model.edge(cap_rim.id).unwrap();
    let (curve, range) = rim.curve().unwrap();
    // The dihedral's half-angle tangent is 1/2 by the 3-4-5 section.
    // The cap contact shifts in X and the junction is at the source split.
    let contact_x = -6.25 + 0.61 / 2.0;
    let split_y = (real::powi(rim_radius, 2) - real::powi(6.25, 2)).sqrt();
    let trim_point = Point3::new(contact_x, split_y, 10.0);
    let projection = model.curve(curve).unwrap().project(trim_point).unwrap();
    assert!(range.lo() < projection.t && projection.t < range.hi());
    assert!(projection.distance > rim.tolerance());
    // Even sliding along the stripe cannot reach the arc inside the wing.
    let rim_gap = rim_radius - real::hypot(contact_x, 0.744);
    assert!(rim_gap > rim.tolerance());

    let error = inputs.run_result(&mut model, &Control::NONE).unwrap_err();
    let corpus::CorpusError::Op {
        source:
            OpError::Degenerate {
                reason: Reason::Blend(BlendReason::TooLarge),
                entities,
            },
        ..
    } = error
    else {
        panic!("expected the off-rim trim to be refused, got {error}");
    };
    assert_eq!(
        entities.iter().map(|shape| shape.id).collect::<Vec<_>>(),
        [upper_edge.id.into(), cap_rim.id.into()]
    );
    assert_eq!(native::to_bytes(&model).unwrap(), before);
}

#[test]
fn blend_wing_fillet_corner_follow_on_cut_native() {
    let dir = fixtures::corpus_root().join("blend/benchcad-wing-fillet-corner-drill");
    for variant in ["default", "larger"] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let mut model = inputs.model.clone();
        let wing = inputs.bodies["result"];
        let tool = inputs.bodies["wing_drill"];
        assert_full(&model, wing);
        let made = inputs.run_result(&mut model, &Control::NONE).unwrap();
        audit(&model, &[wing, tool], made.body, &made.provenance).unwrap();
        assert_full(&model, made.body);
        let bytes = native_body::write(&model, made.body, &made.provenance).unwrap();
        let mut fresh = Model::new(model.precision()).unwrap();
        let back = native_body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
        assert_eq!(back.provenance, made.provenance);
        assert_full(&fresh, back.body);
    }
}

#[test]
fn blend_wing_fillet_cap_transfer_provenance_and_native() {
    for (slug, root, rim_images) in [
        ("single-rim", [-3.0, 0.0, 4.0], &[2][..]),
        ("split-rim", [4.0, 0.0, 5.0], &[1, 1][..]),
    ] {
        let dir =
            fixtures::corpus_root().join(format!("blend/benchcad-wing-fillet-contact-{slug}"));
        let inputs = corpus::inputs(&dir, "default").unwrap();
        let operand = inputs.bodies["operand"];
        let mut model = inputs.model.clone();
        let Classification::On(source) =
            classify_point(&model, operand, Point3::from(root)).unwrap()
        else {
            panic!("expected a straight upper root in {slug}");
        };
        let source_edge = Edge::try_from(source).unwrap();
        let faces = model.closure(operand).unwrap().faces;
        let cap = model
            .edge_uses(source_edge.id)
            .unwrap()
            .iter()
            .filter(|u| faces.binary_search(&u.face).is_ok())
            .find_map(|u| {
                let face = model.face(u.face).unwrap();
                let Surface::Plane { frame } = model.surface(face.surface()).unwrap() else {
                    return None;
                };
                (frame.z().z.abs() == 1.0).then_some(u.face)
            })
            .unwrap();
        let rims: Vec<_> = model.face(cap).unwrap().loops()[0]
            .coedges()
            .iter()
            .filter_map(|u| {
                let edge = model.edge(u.edge()).unwrap();
                let (curve, _) = edge.curve().unwrap();
                matches!(model.curve(curve).unwrap(), Curve::Circle { .. }).then_some(u.edge())
            })
            .collect();
        let before = native::to_bytes(&model).unwrap();
        let budget = 5;
        let Err(corpus::CorpusError::Op {
            source: OpError::Interrupted(stop),
            ..
        }) = inputs.run_result(&mut model, &Control::budget(budget))
        else {
            panic!("the transferred cap should respect its budget")
        };
        assert_eq!((stop.by, stop.steps), (Stop::Budget, budget));
        assert_eq!(native::to_bytes(&model).unwrap(), before);

        let made = inputs.run_result(&mut model, &Control::NONE).unwrap();
        let p = &made.provenance;
        audit(&model, &[operand], made.body, p).unwrap();
        let cap = Face::new(cap, arris::topo::Orientation::Forward).shape();
        assert_eq!(p.modified_from(cap).len(), 2);
        for &piece in p.modified_from(cap) {
            let face = model.face(Face::try_from(piece).unwrap().id).unwrap();
            assert_eq!(face.loops()[0].coedges().len(), 3);
        }
        let pieces: Vec<_> = rims
            .iter()
            .map(|&e| {
                p.modified_from(Edge::new(e, arris::topo::Orientation::Forward).shape())
                    .len()
            })
            .collect();
        assert_eq!(pieces, rim_images);
        let generated = p.generated_from(source);
        let [stripe] = generated
            .iter()
            .filter_map(|&shape| Face::try_from(shape).ok())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let face = model.face(stripe.id).unwrap();
        assert!(matches!(
            model.surface(face.surface()).unwrap(),
            Surface::Cylinder { .. }
        ));
        assert_eq!(face.loops()[0].coedges().len(), 6);
        assert_full(&model, made.body);
        let bytes = native_body::write(&model, made.body, p).unwrap();
        let mut fresh = Model::new(model.precision()).unwrap();
        let back = native_body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
        assert_eq!(&back.provenance, p);
        assert_full(&fresh, back.body);
    }
}
