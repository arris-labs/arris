use core::f64::consts::TAU;

use arris::check::{Level, check};
use arris::geom::{NurbsCurve, NurbsCurve2, Profile, ProfileLoop, ProfileSegment};
use arris::io::body;
use arris::math::{
    Axis, Frame, Interval, Point2, Point3, Stop, UnitVec2, UnitVec3, Vec2, Vec3, real,
};
use arris::ops::{LoftKind, cut, loft, primitive_cylinder, revolve};
use arris::topo::Orientation;
use arris::topo::entity::{Body, BodyKind, Coedge, Edge, EdgeGeometry, Face, Loop, Shell, Vertex};

use super::*;

fn sheet(model: &mut topo::Model, face: Face) -> topo::Body {
    let mut raw = model.raw();
    let face = raw.add_face(face);
    let shell = raw.add_shell(Shell::new(vec![topo::Face::forward(face)]));
    topo::Body::forward(raw.add_body(Body::new(
        BodyKind::Sheet,
        vec![topo::Shell::forward(shell)],
        vec![],
        vec![],
    )))
}

fn before_and_after_readback(
    model: &topo::Model,
    body: topo::Body,
    assert_bounds: impl Fn(&topo::Model, topo::Body, FaceId),
) {
    let bytes = body::write(model, body, &Default::default()).unwrap();
    let mut fresh = topo::Model::default();
    let imported = body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
    for (model, body) in [(model, body), (&fresh, imported.body)] {
        let report = check(model, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        let [face] = model.faces(body).unwrap()[..] else {
            panic!("expected a one-face sheet");
        };
        assert_bounds(model, body, face.id);
        let [shell] = model.shells(body).unwrap()[..] else {
            panic!("expected a one-shell sheet");
        };
        let padded = bounds(model, face.id.into()).unwrap().unwrap();
        assert_eq!(bounds(model, shell.id.into()).unwrap(), Some(padded));
        assert_eq!(bounds(model, body.id.into()).unwrap(), Some(padded));
    }
}

#[test]
fn planar_trim_uses_padded_boundary_or_the_conservative_envelope() {
    for (midpoint_offset, eligible) in [(None, true), (Some(0.99), true), (Some(1.01), false)] {
        let mut model = topo::Model::default();
        let tol = model.precision().default_tolerance;
        let face_tol = tol;
        let edge_tol = 3.0 * tol;
        let vertex_tols = [4.0 * tol, 5.0 * tol, 6.0 * tol];
        let frame = Frame::new(Point3::origin(), Vec3::z(), Vec3::new(0.6, 0.8, 0.0)).unwrap();
        let uv = [
            Point2::origin(),
            Point2::new(2.0, 0.0),
            Point2::new(0.0, 1.0),
        ];
        let plane = Surface::Plane { frame };
        let points = uv.map(|p| plane.point(p.x, p.y));
        let vertex_boxes =
            std::array::from_fn::<_, 3, _>(|i| Aabb::of_point(points[i]).inflated(vertex_tols[i]));
        let vertices = std::array::from_fn::<_, 3, _>(|i| {
            model
                .raw()
                .add_vertex(Vertex::new(points[i], vertex_tols[i]))
        });
        let surface = model.add_surface(plane);
        let offset = Vec2::new(tol, 0.0);
        let mut coedges = Vec::new();
        let mut edge_boxes = Vec::new();
        for i in 0..uv.len() {
            let j = (i + 1) % uv.len();
            let duv = uv[j] - uv[i];
            let range = Interval::new(0.0, duv.norm()).unwrap();
            let curve = model.add_curve(Curve::Line {
                origin: points[i],
                direction: UnitVec3::new_normalize(points[j] - points[i]),
            });
            let trim = if let Some(midpoint_offset) = midpoint_offset.filter(|_| i == 0) {
                // Both quadratic trims stay within the edge tolerance.
                // Their middle controls fall on either side of the selection threshold.
                let (lo, hi) = (range.lo(), range.hi());
                Curve2::Nurbs(
                    NurbsCurve2::new(
                        2,
                        vec![lo, lo, lo, hi, hi, hi],
                        vec![
                            uv[i] + offset,
                            uv[i] + offset + 0.5 * duv + Vec2::new(0.0, midpoint_offset * tol),
                            uv[j] + offset,
                        ],
                        vec![1.0; 3],
                    )
                    .unwrap(),
                )
            } else {
                Curve2::Line {
                    origin: uv[i] + offset,
                    direction: UnitVec2::new_normalize(duv),
                }
            };
            let pcurve = model.add_curve2(trim);
            let edge = model.raw().add_edge(Edge::new(
                EdgeGeometry::Curve { curve, range },
                vertices[i],
                vertices[j],
                edge_tol,
            ));
            coedges.push(Coedge::new(edge, Orientation::Forward, pcurve));
            edge_boxes.push(
                Aabb::of_point(points[i])
                    .union(Aabb::of_point(points[j]))
                    .inflated(edge_tol)
                    .union(vertex_boxes[i])
                    .union(vertex_boxes[j]),
            );
        }
        let body = sheet(
            &mut model,
            Face::new(surface, vec![Loop::new(coedges)], face_tol),
        );
        let mut exact = Aabb::of_point(points[0]);
        for p in points {
            exact = exact.union(Aabb::of_point(p + tol * frame.x().into_inner()));
        }
        let padded = edge_boxes
            .iter()
            .copied()
            .fold(exact, Aabb::union)
            .inflated(face_tol);
        before_and_after_readback(&model, body, |model, body, face| {
            for (vertex, expected) in model.vertices(body).unwrap().iter().zip(vertex_boxes) {
                assert_eq!(bounds(model, vertex.id.into()).unwrap(), Some(expected));
            }
            for (edge, expected) in model.edges(body).unwrap().iter().zip(&edge_boxes) {
                assert_eq!(bounds(model, edge.id.into()).unwrap(), Some(*expected));
            }
            let fallback = Bounds {
                model,
                control: Control::budget(0),
                cylinder_control: Control::budget(0),
                torus_control: Control::budget(0),
            };
            let entity = model.face(face).unwrap();
            let surface = model.surface(entity.surface()).unwrap();
            assert_eq!(fallback.refines_face(entity, surface).unwrap(), eligible);
            let envelope = FaceDomain::of(model, face, model.precision().parametric_tolerance)
                .unwrap()
                .bounds()
                .unwrap();
            assert_eq!(fallback.entity_box(face.into()).unwrap(), Some(envelope));
            assert!(envelope.max[1] > padded.max[1] + tol);
            let expected = if eligible { padded } else { envelope };
            assert_eq!(bounds(model, face.into()).unwrap(), Some(expected));
        });
    }
}

#[test]
fn cone_face_refines_in_equivalent_periodic_charts() {
    let mut model = topo::Model::default();
    let tol = model.precision().default_tolerance;
    let (sin, cos) = real::sin_cos(TAU / 360.0);
    let axis = Vec3::new(0.0, -sin, cos);
    let sections = [1.0, 2.0].map(|radius| Profile {
        plane: Frame::new(Point3::origin() + (radius - 1.0) * axis, axis, Vec3::x()).unwrap(),
        outer: ProfileLoop::Circle {
            center: Point2::origin(),
            radius,
        },
        holes: vec![],
    });
    let (loft, _) = loft(
        &mut model,
        &sections,
        LoftKind::Smooth,
        false,
        &Control::NONE,
    )
    .unwrap();
    let source = model
        .faces(loft)
        .unwrap()
        .into_iter()
        .find_map(|f| {
            let face = model.face(f.id).unwrap();
            matches!(model.surface(face.surface()).unwrap(), Surface::Cone { .. })
                .then(|| face.clone())
        })
        .unwrap();
    let exact = Aabb {
        min: [-2.0, -2.0 * cos - sin, -sin],
        max: [2.0, 2.0 * cos - sin, cos + 2.0 * sin],
    }
    .inflated(2.0 * tol);
    for shift in [0.0, TAU] {
        let loops = source
            .loops()
            .iter()
            .map(|trim| {
                Loop::new(
                    trim.coedges()
                        .iter()
                        .map(|coedge| {
                            let shifted = model
                                .curve2(coedge.pcurve())
                                .unwrap()
                                .translated(Vec2::new(shift, 0.0));
                            let pcurve = model.add_curve2(shifted);
                            Coedge::new(coedge.edge(), coedge.orientation(), pcurve)
                        })
                        .collect(),
                )
            })
            .collect();
        let body = sheet(
            &mut model,
            Face::new(source.surface(), loops, source.tolerance()),
        );
        before_and_after_readback(&model, body, |model, _, face| {
            let got = bounds(model, face.into()).unwrap().unwrap();
            for (actual, expected) in got
                .min
                .into_iter()
                .chain(got.max)
                .zip(exact.min.into_iter().chain(exact.max))
            {
                assert!(
                    (actual - expected).abs() <= tol * 0.25,
                    "{got:?} vs {exact:?}"
                );
            }
        });
    }
}

#[test]
fn fitted_torus_refines_an_interior_extremum_in_equivalent_charts() {
    let mut model = topo::Model::default();
    let tol = model.precision().default_tolerance;
    let angle = 0.3;
    let (sin, cos) = real::sin_cos(angle);
    let radial = Vec3::new(cos, -sin, 0.0);
    let origin = Point3::origin();
    let centre = Point2::new(3.0, 0.0);
    let profile = Profile {
        plane: Frame::from_orthonormal(origin, radial, Vec3::z(), radial.cross(&Vec3::z()))
            .unwrap(),
        outer: ProfileLoop::Path {
            start: centre,
            segments: vec![
                ProfileSegment::LineTo(Point2::new(3.0 + cos, -sin)),
                ProfileSegment::ArcTo {
                    via: Point2::new(4.0, 0.0),
                    to: Point2::new(3.0 + cos, sin),
                },
                ProfileSegment::LineTo(centre),
            ],
        },
        holes: vec![],
    };
    let (sector, _) = revolve(
        &mut model,
        &profile,
        Axis::z_at(origin),
        2.0 * angle,
        &Control::NONE,
    )
    .unwrap();
    let source = model
        .faces(sector)
        .unwrap()
        .into_iter()
        .find_map(|f| {
            let face = model.face(f.id).unwrap();
            matches!(
                model.surface(face.surface()).unwrap(),
                Surface::Torus { .. }
            )
            .then(|| face.clone())
        })
        .unwrap();
    // The full support reaches X = 4 and Y = 4. Only the X stationary
    // point is retained, and no lifted trim or edge reaches it.
    let exact = Aabb {
        min: [(3.0 + cos) * cos, -4.0 * sin, -sin],
        max: [4.0, 4.0 * sin, sin],
    };
    let padded = Aabb {
        min: exact.min.map(|x| x - 2.0 * tol),
        max: [4.0 + tol, 4.0 * sin + 2.0 * tol, sin + 2.0 * tol],
    };
    for shift in [Vec2::zeros(), Vec2::new(TAU, -2.0 * TAU)] {
        let coedges = source.loops()[0]
            .coedges()
            .iter()
            .enumerate()
            .map(|(i, coedge)| {
                let mut pcurve = model.curve2(coedge.pcurve()).unwrap().translated(shift);
                if i == 0 {
                    let (_, range) = model.edge(coedge.edge()).unwrap().curve().unwrap();
                    // Shift this trim's endpoints along the support to
                    // leave joins within the edge tolerance.
                    let offset = 0.125 * tol;
                    pcurve = Curve2::Nurbs(
                        NurbsCurve2::new(
                            5,
                            [[range.lo(); 6], [range.hi(); 6]].concat(),
                            (0..=5)
                                .map(|i| pcurve.point(range.lerp(f64::from(i) / 5.0) + offset))
                                .collect(),
                            vec![1.0; 6],
                        )
                        .unwrap(),
                    );
                }
                Coedge::new(
                    coedge.edge(),
                    coedge.orientation(),
                    model.add_curve2(pcurve),
                )
            })
            .collect();
        let body = sheet(
            &mut model,
            Face::new(source.surface(), vec![Loop::new(coedges)], tol),
        );
        before_and_after_readback(&model, body, |model, _, face| {
            let fallback = Bounds {
                model,
                control: Control::budget(REFINEMENT_STEPS),
                cylinder_control: Control::budget(CYLINDER_REFINEMENT_STEPS),
                torus_control: Control::budget(4),
            };
            assert!(matches!(
                tight_bounds(model, face.into(), &fallback.torus_control),
                Err(OpError::Interrupted(stop)) if stop.by == Stop::Budget && stop.steps == 4
            ));
            let envelope = FaceDomain::of(model, face, model.precision().parametric_tolerance)
                .unwrap()
                .bounds()
                .unwrap();
            assert_eq!(fallback.entity_box(face.into()).unwrap(), Some(envelope));
            let tight = tight_bounds(model, face.into(), &Control::NONE)
                .unwrap()
                .unwrap();
            let got = bounds(model, face.into()).unwrap().unwrap();
            for (actual, expected) in [(tight, exact), (got, padded)] {
                for (a, b) in actual
                    .min
                    .into_iter()
                    .chain(actual.max)
                    .zip(expected.min.into_iter().chain(expected.max))
                {
                    assert!((a - b).abs() <= 0.5 * tol, "{actual:?} vs {expected:?}");
                }
            }
        });
    }
}

#[test]
fn rational_ruled_face_refines_with_unequal_positive_weights() {
    let mut model = topo::Model::default();
    let tol = model.precision().default_tolerance;
    let points = [
        Point3::origin(),
        Point3::new(3.0, 0.0, 0.0),
        Point3::new(4.0, 2.0, 1.0),
        Point3::new(-1.0, 2.0, 0.0),
    ];
    let weights = [1.0, 2.0, 4.0, 3.0];
    let knots = vec![0.0, 0.0, 1.0, 1.0];
    // The control net has v varying fastest. The trim walks (u, v) CCW.
    let order = [0, 3, 1, 2];
    let patch = NurbsSurface::new(
        [1; 2],
        [knots.clone(), knots.clone()],
        order.map(|i| points[i]).to_vec(),
        order.map(|i| weights[i]).to_vec(),
    )
    .unwrap();
    let surface = model.add_surface(Surface::Nurbs(patch));
    // Keep the lifted trim above the unpadded edge box so the tight query
    // must certify the surface boundary.
    let points = points.map(|p| p - (0.5 * tol) * Vec3::z());
    let vertices = points.map(|p| model.raw().add_vertex(Vertex::new(p, tol)));
    let uv = [
        Point2::origin(),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ];
    let mut coedges = Vec::new();
    for i in 0..uv.len() {
        let j = (i + 1) % uv.len();
        let curve = model.add_curve(Curve::Nurbs(
            NurbsCurve::new(
                1,
                knots.clone(),
                vec![points[i], points[j]],
                vec![weights[i], weights[j]],
            )
            .unwrap(),
        ));
        let pcurve = model.add_curve2(Curve2::Line {
            origin: uv[i],
            direction: UnitVec2::new_unchecked(uv[j] - uv[i]),
        });
        let edge = model.raw().add_edge(Edge::new(
            EdgeGeometry::Curve {
                curve,
                range: Interval::UNIT,
            },
            vertices[i],
            vertices[j],
            tol,
        ));
        coedges.push(Coedge::new(edge, Orientation::Forward, pcurve));
    }
    let body = sheet(
        &mut model,
        Face::new(surface, vec![Loop::new(coedges)], tol),
    );
    let exact = Aabb {
        min: [-1.0, 0.0, -0.5 * tol],
        max: [4.0, 2.0, 1.0 - 0.5 * tol],
    }
    .inflated(tol)
    .inflated(tol);
    before_and_after_readback(&model, body, |model, _, face| {
        let query = Bounds {
            model,
            control: Control::budget(REFINEMENT_STEPS),
            cylinder_control: Control::budget(CYLINDER_REFINEMENT_STEPS),
            torus_control: Control::budget(TORUS_REFINEMENT_STEPS),
        };
        let entity = model.face(face).unwrap();
        let surface = model.surface(entity.surface()).unwrap();
        assert!(query.refines_face(entity, surface).unwrap());
        let tight = tight_bounds(model, face.into(), &query.control)
            .unwrap()
            .unwrap();
        assert!(tight.max[2] >= 1.0);
        assert_eq!(bounds(model, face.into()).unwrap(), Some(exact));
    });
}

#[test]
fn transverse_bore_falls_back_when_its_certificates_spend_the_budget() {
    let mut model = topo::Model::default();
    let profile = Profile {
        plane: Frame::world(),
        outer: ProfileLoop::Path {
            start: Point2::origin(),
            segments: [[6.0, 0.0], [6.0, 12.0], [0.0, 12.0], [0.0, 0.0]]
                .map(|p| ProfileSegment::LineTo(Point2::from(p)))
                .to_vec(),
        },
        holes: vec![],
    };
    let axis = Axis::new(Point3::origin(), Vec3::y()).unwrap();
    let (blank, _) = revolve(&mut model, &profile, axis, TAU, &Control::NONE).unwrap();
    let axis = Axis::z_at(Point3::new(0.0, 5.0, -8.0));
    let (bore, _) = primitive_cylinder(&mut model, axis, 2.0, 16.0, &Control::NONE).unwrap();
    let (body, _) = cut(&mut model, blank, bore, &Control::NONE).unwrap();
    let report = check(&model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let face = model
        .faces(body)
        .unwrap()
        .into_iter()
        .find(|f| {
            let f = model.face(f.id).unwrap();
            matches!(
                model.surface(f.surface()).unwrap(),
                Surface::Cylinder { radius: 2.0, .. }
            )
        })
        .unwrap();
    let domain = FaceDomain::of(&model, face.id, model.precision().parametric_tolerance).unwrap();
    let envelope = domain.bounds().unwrap();
    let fallback = Bounds {
        model: &model,
        control: Control::budget(0),
        cylinder_control: Control::budget(REFINEMENT_STEPS),
        torus_control: Control::budget(0),
    };
    let face = face.id.into();
    let Err(OpError::Interrupted(stop)) = tight_bounds(&model, face, &fallback.cylinder_control)
    else {
        panic!("expected the bore wall certificate to spend the 64-step budget");
    };
    assert_eq!((stop.by, stop.steps), (Stop::Budget, REFINEMENT_STEPS));
    assert_eq!(fallback.entity_box(face).unwrap(), Some(envelope));
    let certified = bounds(&model, face).unwrap().unwrap();
    assert!(envelope.union(certified) == envelope && certified != envelope);

    let tol = model.precision().default_tolerance;
    let mut rims = 0;
    for edge in model.edges(body).unwrap() {
        let entity = model.edge(edge.id).unwrap();
        let (curve, range) = entity.curve().unwrap();
        let curve = model.curve(curve).unwrap();
        if !matches!(curve, Curve::Nurbs(n) if n.degree() == 5 && n.period().is_some()) {
            continue;
        }
        rims += 1;
        let start = model.vertex(entity.start()).unwrap();
        let end = model.vertex(entity.end()).unwrap();
        let hull = curve
            .bounds(range)
            .unwrap()
            .inflated(entity.tolerance())
            .union(Aabb::of_point(start.point()).inflated(start.tolerance()))
            .union(Aabb::of_point(end.point()).inflated(end.tolerance()));
        assert_eq!(fallback.entity_box(edge.id.into()).unwrap(), Some(hull));
        let certified = bounds(&model, edge.id.into()).unwrap().unwrap();
        assert!(certified.max[1] + tol < hull.max[1]);
    }
    assert_eq!(rims, 2);
}
