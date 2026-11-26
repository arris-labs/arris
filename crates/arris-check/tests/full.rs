//! Checker `Full` (`docs/DATA-MODEL.md` §Invariants): one violation
//! test per row of E8, L5, S5, B1 and B2, the sample bodies clean at
//! `Full`, and a pair the geometry kernel does not decide landing under
//! `Report::unchecked` rather than passing or failing. The rows over a
//! torus face are in `torus.rs`.

use arris_math::real;
use core::f64::consts::{PI, TAU};

use arris_check::classify::{Classification, classify_point};
use arris_check::{
    Level, Lump, LumpError, Report, ShellNestingFault, Violation, check, check_boolean_result,
    lumps,
};
use arris_debug::{sample, unmetered};
use arris_geom::{Curve, Curve2, NurbsCurve, NurbsSurface, Surface};
use arris_math::{
    Control, Frame, Frame2, Handedness, Interval, Point2, Point3, Precision, UnitVec2, UnitVec3,
    Vec2, Vec3,
};
use arris_mesh::{MeshRequest, TriMesh, tessellate_faces};
use arris_topo::entity::{
    Body as BodyEntity, BodyKind, Coedge, Edge, EdgeGeometry, Face, Loop, Shell, Vertex,
};
use arris_topo::{
    Body, Curve2Id, Edge as EdgeHandle, EdgeId, Face as FaceHandle, FaceId, Model, Orientation,
    Shell as ShellHandle, ShellId, SurfaceId, VertexId,
};

/// `(code, entity)` per line of the report.
fn lines(report: &Report) -> Vec<(String, String)> {
    report
        .violations()
        .iter()
        .map(|v| (v.code().to_string(), v.entity().to_string()))
        .collect()
}

fn assert_lines(report: &Report, expected: &[(&str, String)]) {
    let want: Vec<(String, String)> = expected
        .iter()
        .map(|(c, e)| (c.to_string(), e.clone()))
        .collect();
    assert_eq!(lines(report), want, "report:\n{report}");
}

fn p2(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

fn ground(m: &mut Model) -> SurfaceId {
    m.add_surface(Surface::Plane {
        frame: Frame::world(),
    })
}

/// A ring of the ground plane: a vertex per corner, a line edge per side
/// and a forward coedge whose pcurve is that side at the edge's own
/// parameter. The same helper `tests/fast/support.rs` builds its plates from.
struct Ring {
    edges: Vec<EdgeId>,
    coedges: Vec<Coedge>,
}

fn ring(m: &mut Model, corners: &[Point2]) -> Ring {
    let world: Vec<Point3> = corners.iter().map(|p| Point3::new(p.x, p.y, 0.0)).collect();
    ring_on(m, &Frame::world(), &world)
}

/// [`ring`] on any plane: the corners are world points on it and each
/// pcurve is the side in that plane's own (u, v), at the edge's own
/// parameter.
fn ring_on(m: &mut Model, frame: &Frame, corners: &[Point3]) -> Ring {
    let tol = m.precision().default_tolerance;
    ring_at(m, frame, corners, tol)
}

/// [`ring_on`] with every vertex and edge at `tol`.
fn ring_at(m: &mut Model, frame: &Frame, corners: &[Point3], tol: f64) -> Ring {
    let vertices: Vec<_> = corners
        .iter()
        .map(|&c| m.raw().add_vertex(Vertex::new(c, tol)))
        .collect();
    ring_through(m, frame, corners, tol, vertices)
}

/// [`ring_at`] through the given vertices, one per corner — some of them
/// vertices another face already reaches.
fn ring_through(
    m: &mut Model,
    frame: &Frame,
    corners: &[Point3],
    tol: f64,
    vertices: Vec<VertexId>,
) -> Ring {
    let n = corners.len();
    let at = |p: Point3| {
        let local = frame.to_local(p);
        Point2::new(local.x, local.y)
    };
    let mut edges = Vec::with_capacity(n);
    let mut coedges = Vec::with_capacity(n);
    for k in 0..n {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let d = b - a;
        let range = Interval::new(0.0, d.norm()).unwrap();
        let curve = m.add_curve(Curve::Line {
            origin: a,
            direction: UnitVec3::new_normalize(d),
        });
        let edge = m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            vertices[k],
            vertices[(k + 1) % n],
            tol,
        ));
        let pcurve = m.add_curve2(Curve2::Line {
            origin: at(a),
            direction: UnitVec2::new_normalize(at(b) - at(a)),
        });
        edges.push(edge);
        coedges.push(Coedge::new(edge, Orientation::Forward, pcurve));
    }
    Ring { edges, coedges }
}

fn body_of(m: &mut Model, uses: Vec<FaceHandle>, kind: BodyKind) -> (Body, ShellId) {
    let shell = m.raw().add_shell(Shell::new(uses));
    let body = m.raw().add_body(BodyEntity::new(
        kind,
        vec![ShellHandle::forward(shell)],
        Vec::new(),
        Vec::new(),
    ));
    (Body::forward(body), shell)
}

/// A sheet body of one planar face whose one loop walks `corners`.
fn plate(m: &mut Model, corners: &[Point2]) -> (Body, FaceId) {
    let tol = m.precision().default_tolerance;
    let surface = ground(m);
    let r = ring(m, corners);
    let face = m
        .raw()
        .add_face(Face::new(surface, vec![Loop::new(r.coedges)], tol));
    let (body, _) = body_of(m, vec![FaceHandle::forward(face)], BodyKind::Sheet);
    (body, face)
}

/// The shell of `body`, with every face use turned the other way: the
/// same surfaces with their normals into the material, so the volume it
/// encloses is the negative of the original's.
fn inverted_shell(m: &mut Model, body: Body) -> ShellId {
    let uses: Vec<FaceHandle> = m
        .faces(body)
        .unwrap()
        .iter()
        .map(|f| FaceHandle::new(f.id, f.orientation.flipped()))
        .collect();
    m.raw().add_shell(Shell::new(uses))
}

/// A solid body over `shells`, as they are.
fn solid_of(m: &mut Model, shells: Vec<ShellId>) -> Body {
    let uses = shells.into_iter().map(ShellHandle::forward).collect();
    Body::forward(m.raw().add_body(BodyEntity::solid(uses)))
}

#[test]
fn the_sample_bodies_are_clean_at_full_and_decide_every_row() {
    let mut m = Model::default();
    let bodies = [
        sample::unit_box(&mut m).unwrap(),
        sample::cuboid(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0)).unwrap(),
        sample::cylinder(&mut m, 4.0, 12.0).unwrap(),
    ];
    for body in bodies {
        let report = check(&m, body, Level::Full);
        assert!(report.is_ok(), "{body}:\n{report}");
        assert!(report.unchecked().is_empty(), "{body}:\n{report}");
    }
}

/// The B-spline probe box: its NURBS face against the four planes it
/// shares an edge with is decided, the plane meeting the face in a traced
/// section (ADR-0061) that S5 reads as it reads a plane's; the fifth
/// pair, with the opposite face, is decided by the boxes. Only a pair of
/// two NURBS faces is listed undecided, and the probe has one. `Fast`
/// neither runs the row nor claims it decided anything.
#[test]
fn a_nurbs_face_against_planes_is_decided_and_not_a_violation() {
    let mut m = Model::default();
    let body =
        sample::cuboid_nurbs(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0)).unwrap();
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
    assert!(check(&m, body, Level::Fast).unchecked().is_empty());
}

/// E8: a degree-1 NURBS whose control polygon crosses itself, on the one
/// free edge of a wire body. The crossing is off the sample grid, so one
/// pair of polyline segments meets and no neighbour of it does.
#[test]
fn e8_a_nurbs_edge_that_crosses_itself() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let corners = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(10.0, 10.0, 0.0),
        Point3::new(12.0, 0.0, 0.0),
        Point3::new(0.0, 7.0, 0.0),
    ];
    let curve = m.add_curve(Curve::Nurbs(
        NurbsCurve::new(
            1,
            vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0],
            corners.to_vec(),
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let start = m.raw().add_vertex(Vertex::new(corners[0], tol));
    let end = m.raw().add_vertex(Vertex::new(corners[3], tol));
    let edge = m.raw().add_edge(Edge::new(
        EdgeGeometry::Curve {
            curve,
            range: Interval::new(0.0, 3.0).unwrap(),
        },
        start,
        end,
        tol,
    ));
    let id = m.raw().add_body(BodyEntity::new(
        BodyKind::Wire,
        Vec::new(),
        vec![EdgeHandle::forward(edge)],
        Vec::new(),
    ));
    let body = Body::forward(id);
    // The row is `Full`: nothing is claimed at `Fast`.
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("E8", edge.to_string())]);
    let Violation::EdgeSelfIntersects { t0, t1, .. } = report.violations()[0] else {
        panic!("{report}")
    };
    // The crossing is at (84/19, 84/19): four fifths of the way along the
    // first leg, and two thirds back along the third.
    assert!(
        (0.4 < t0 && t0 < 0.5) && (2.6 < t1 && t1 < 2.7),
        "{t0} {t1}"
    );
}

/// L5: a loop that crosses itself in (u, v) but still turns positively,
/// so L4 is happy and L5 alone reports it.
#[test]
fn l5_a_loop_that_crosses_itself() {
    let mut m = Model::default();
    let (body, face) = plate(
        &mut m,
        &[p2(0.0, 0.0), p2(0.0, 8.0), p2(12.0, 0.0), p2(10.0, 10.0)],
    );
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("L5", face.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::LoopsIntersect {
            face,
            loop_a: 0,
            loop_b: 0,
        }
    );
}

/// The same crossing is a permitted vertex contact only while it lies
/// in the tolerance ball of a vertex of the face.
#[test]
fn l5_a_loop_that_crosses_itself_near_a_vertex() {
    for (fraction, permits_contact) in [(0.5, true), (2.0, false)] {
        let mut m = Model::default();
        let dx = fraction * m.precision().default_tolerance;
        // Split the descending line at a vertex on the far side of the
        // crossing at (4.8, 4.8).
        let (body, face) = plate(
            &mut m,
            &[
                p2(0.0, 0.0),
                p2(0.0, 8.0),
                p2(4.8 + dx, 4.8 - 2.0 * dx / 3.0),
                p2(12.0, 0.0),
                p2(10.0, 10.0),
            ],
        );
        let report = check(&m, body, Level::Full);
        if permits_contact {
            assert!(report.is_ok(), "{report}");
        } else {
            assert_lines(&report, &[("L5", face.to_string())]);
        }
    }
}

/// The dyadic circle data fixes the radical line independently of any
/// sampled polygon. A tiny radial overlap can move both crossings far
/// from the shared vertex when the circles are nearly concentric.
#[test]
fn l5_nearly_concentric_circular_loops_cross_away_from_their_vertex() {
    let outer = 32.0;
    let radius_gap = real::powi(2.0, -17);
    let inner = outer - radius_gap;
    let overlap = real::powi(2.0, -40);
    for (offset, crosses) in [(-overlap, false), (0.0, false), (overlap, true)] {
        let mut m = Model::default();
        let tol = m.precision().default_tolerance;
        let v = m
            .raw()
            .add_vertex(Vertex::new(Point3::new(outer, 0.0, 0.0), tol));
        let centre = radius_gap + offset;
        let mut circle = |x, radius, orientation| {
            let frame = Frame::new(Point3::new(x, 0.0, 0.0), Vec3::z(), Vec3::x()).unwrap();
            let curve = m.add_curve(Curve::Circle { frame, radius });
            let pcurve = m.add_curve2(Curve2::Circle {
                frame: Frame2::identity().translated(Vec2::new(x, 0.0)),
                radius,
            });
            let edge = m.raw().add_edge(Edge::new(
                EdgeGeometry::Curve {
                    curve,
                    range: Interval::TURN,
                },
                v,
                v,
                tol,
            ));
            Loop::new(vec![Coedge::new(edge, orientation, pcurve)])
        };
        let loops = vec![
            circle(0.0, outer, Orientation::Forward),
            circle(centre, inner, Orientation::Reversed),
        ];
        let plane = ground(&mut m);
        let face = m.raw().add_face(Face::new(plane, loops, tol));
        let (body, _) = body_of(&mut m, vec![FaceHandle::forward(face)], BodyKind::Sheet);
        assert!(check(&m, body, Level::Fast).is_ok());
        let report = check(&m, body, Level::Full);
        if crosses {
            // Subtract the circle equations to get the radical line at
            // x = R − drop, then use the outer circle to recover |y|.
            let drop = offset * (2.0 * inner - offset) / (2.0 * centre);
            let y_squared = drop * (2.0 * outer - drop);
            assert!(offset < tol && y_squared > tol * tol);
            assert_eq!(
                report.violations(),
                &[Violation::LoopsIntersect {
                    face,
                    loop_a: 0,
                    loop_b: 1,
                }],
                "{report}"
            );
        } else {
            assert!(report.is_ok(), "offset {offset:e}\n{report}");
        }
    }
}

/// Quarter-circle trims share a vertex yet cross again beyond its ball.
/// The circle data is dyadic, so the second meeting is present in the
/// stored geometry independently of sampling or STEP reconstruction.
#[test]
#[ignore = "L5 accepts a circular cusp crossing that fits the contact sagitta bound"]
fn l5_circular_cusp_crosses_away_from_its_vertex() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let outer = 32.0;
    let gap = real::powi(2.0, -11);
    let overlap = real::powi(2.0, -40);
    let inner = outer - gap;
    let centre = gap + overlap;
    let contact = m
        .raw()
        .add_vertex(Vertex::new(Point3::new(outer, 0.0, 0.0), tol));
    let a_point = Point3::new(0.0, outer, 0.0);
    let b_point = Point3::new(centre, inner, 0.0);
    let a = m.raw().add_vertex(Vertex::new(a_point, tol));
    let b = m.raw().add_vertex(Vertex::new(b_point, tol));
    let mut arc = |x, radius, end, orientation| {
        let frame = Frame::new(Point3::new(x, 0.0, 0.0), Vec3::z(), Vec3::x()).unwrap();
        let curve = m.add_curve(Curve::Circle { frame, radius });
        let pcurve = m.add_curve2(Curve2::Circle {
            frame: Frame2::identity().translated(Vec2::new(x, 0.0)),
            radius,
        });
        let range = Interval::new(0.0, PI / 2.0).unwrap();
        let edge = m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            contact,
            end,
            tol,
        ));
        Coedge::new(edge, orientation, pcurve)
    };
    let outer_arc = arc(0.0, outer, a, Orientation::Forward);
    let inner_arc = arc(centre, inner, b, Orientation::Reversed);
    let link = b_point - a_point;
    let curve = m.add_curve(Curve::Line {
        origin: a_point,
        direction: UnitVec3::new_normalize(link),
    });
    let pcurve = m.add_curve2(Curve2::Line {
        origin: p2(a_point.x, a_point.y),
        direction: UnitVec2::new_normalize(Vec2::new(link.x, link.y)),
    });
    let range = Interval::new(0.0, link.norm()).unwrap();
    let edge = m
        .raw()
        .add_edge(Edge::new(EdgeGeometry::Curve { curve, range }, a, b, tol));
    let loop_ = Loop::new(vec![
        outer_arc,
        Coedge::new(edge, Orientation::Forward, pcurve),
        inner_arc,
    ]);
    let plane = ground(&mut m);
    let face = m.raw().add_face(Face::new(plane, vec![loop_], tol));
    let (body, _) = body_of(&mut m, vec![FaceHandle::forward(face)], BodyKind::Sheet);

    // The positive root of the two support circles is in both trims
    // since its x is to the right of both centres and its y is positive.
    let drop = overlap * (2.0 * inner - overlap) / (2.0 * centre);
    let y_squared = drop * (2.0 * outer - drop);
    assert!(outer - drop > centre && y_squared > tol * tol);
    assert!(drop + overlap < tol, "crossing sagitta exceeds {tol}");
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert_eq!(
        report.violations(),
        &[Violation::LoopsIntersect {
            face,
            loop_a: 0,
            loop_b: 0,
        }],
        "{report}"
    );
}

/// S5: a zero-thickness sheet — the same square as two faces, one on the
/// plane seen from above and one from below, bounded by the same four
/// edges. Every row but S5 is satisfied, and the two faces coincide
/// everywhere rather than meeting along their shared edges.
#[test]
fn s5_two_coincident_faces_in_one_shell() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let up = ground(&mut m);
    let down = m.add_surface(Surface::Plane {
        frame: Frame::new(Point3::origin(), -Vec3::z(), Vec3::x()).unwrap(),
    });
    let corners = [p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0), p2(0.0, 10.0)];
    let r = ring(&mut m, &corners);
    // The same ring walked backwards, in the lower face's (u, v), which
    // is `(x, −y)`.
    let mut back = Vec::with_capacity(corners.len());
    for k in (0..corners.len()).rev() {
        let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
        let d = b - a;
        let pcurve = m.add_curve2(Curve2::Line {
            origin: p2(a.x, -a.y),
            direction: UnitVec2::new_normalize(Vec2::new(d.x, -d.y)),
        });
        back.push(Coedge::new(r.edges[k], Orientation::Reversed, pcurve));
    }
    let face_up = m
        .raw()
        .add_face(Face::new(up, vec![Loop::new(r.coedges)], tol));
    let face_down = m
        .raw()
        .add_face(Face::new(down, vec![Loop::new(back)], tol));
    let (body, shell) = body_of(
        &mut m,
        vec![FaceHandle::forward(face_up), FaceHandle::forward(face_down)],
        BodyKind::Sheet,
    );
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("S5", shell.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::FacesIntersect {
            shell,
            face_a: face_up,
            face_b: face_down,
        }
    );
}

/// S5 through the transversal arm: a vertical face standing through the
/// middle of a horizontal one. Their planes cross along a line interior
/// to both faces, and the two share no edge to excuse it — nor any edge
/// at all, which is what S3 says alongside.
#[test]
fn s5_two_faces_that_cross_along_the_line_of_their_planes() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let ground_surface = ground(&mut m);
    let flat = ring(
        &mut m,
        &[p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0), p2(0.0, 10.0)],
    );
    // The plane `y = 5`, its (u, v) the world's `x` and `z + 5`.
    let frame = Frame::new(Point3::new(0.0, 5.0, -5.0), -Vec3::y(), Vec3::x()).unwrap();
    let upright_surface = m.add_surface(Surface::Plane { frame });
    let upright = ring_on(
        &mut m,
        &frame,
        &[
            Point3::new(0.0, 5.0, -5.0),
            Point3::new(10.0, 5.0, -5.0),
            Point3::new(10.0, 5.0, 5.0),
            Point3::new(0.0, 5.0, 5.0),
        ],
    );
    let face_flat = m.raw().add_face(Face::new(
        ground_surface,
        vec![Loop::new(flat.coedges)],
        tol,
    ));
    let face_upright = m.raw().add_face(Face::new(
        upright_surface,
        vec![Loop::new(upright.coedges)],
        tol,
    ));
    let (body, shell) = body_of(
        &mut m,
        vec![
            FaceHandle::forward(face_flat),
            FaceHandle::forward(face_upright),
        ],
        BodyKind::Sheet,
    );
    let s = shell.to_string();
    // S3: two faces sharing no edge are two components, which is the
    // price of a pair that meets nowhere it is allowed to.
    assert_lines(
        &check(&m, body, Level::Full),
        &[("S3", s.clone()), ("S5", s)],
    );
    assert_eq!(
        check(&m, body, Level::Full).violations()[1],
        Violation::FacesIntersect {
            shell,
            face_a: face_flat,
            face_b: face_upright,
        }
    );
}

/// S5 through a meeting in points alone (ADR-0008): a plane face touching a sphere
/// face at one point interior to both — the sphere's equator at `u = π/2`,
/// off its seam and its poles — with nothing shared to excuse it. S3
/// says alongside that two faces sharing no edge are two components.
#[test]
fn s5_a_plane_touching_a_sphere_inside_both_faces() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let ball = sample::sphere(&mut m, Point3::origin(), 3.0).unwrap();
    let face_ball = m.faces(ball).unwrap()[0].id;
    // The plane `y = 3`, its (u, v) the world's `x` and `−z`.
    let frame = Frame::new(Point3::new(0.0, 3.0, 0.0), Vec3::y(), Vec3::x()).unwrap();
    let surface = m.add_surface(Surface::Plane { frame });
    let r = ring_on(
        &mut m,
        &frame,
        &[
            Point3::new(-2.0, 3.0, 2.0),
            Point3::new(2.0, 3.0, 2.0),
            Point3::new(2.0, 3.0, -2.0),
            Point3::new(-2.0, 3.0, -2.0),
        ],
    );
    let face_plane = m
        .raw()
        .add_face(Face::new(surface, vec![Loop::new(r.coedges)], tol));
    let (body, shell) = body_of(
        &mut m,
        vec![
            FaceHandle::forward(face_ball),
            FaceHandle::forward(face_plane),
        ],
        BodyKind::Sheet,
    );
    let report = check(&m, body, Level::Full);
    let s = shell.to_string();
    assert_lines(&report, &[("S3", s.clone()), ("S5", s)]);
    assert_eq!(
        report.violations()[1],
        Violation::FacesIntersect {
            shell,
            face_a: face_ball,
            face_b: face_plane,
        }
    );
    assert!(report.unchecked().is_empty(), "{report}");
}

/// The same touch at a vertex both faces reach: the plane `z = −3`
/// touches the sphere at its south pole, and the plane face's loop goes
/// through the pole's own vertex — shared through no edge, as two cones
/// closing on one apex share theirs — so S5 has nothing to report.
#[test]
fn s5_a_touch_at_a_vertex_both_faces_reach_passes() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let ball = sample::sphere(&mut m, Point3::origin(), 3.0).unwrap();
    let face_ball = m.faces(ball).unwrap()[0].id;
    let south = m
        .edges(ball)
        .unwrap()
        .iter()
        .map(|e| m.edge(e.id).unwrap().start())
        .find(|&v| m.vertex(v).unwrap().point().z < 0.0)
        .expect("the south pole");
    let pole = m.vertex(south).unwrap().point();
    let frame = Frame::new(pole, -Vec3::z(), Vec3::x()).unwrap();
    let surface = m.add_surface(Surface::Plane { frame });
    let corners = [
        pole,
        Point3::new(0.0, 4.0, -3.0),
        Point3::new(4.0, 4.0, -3.0),
        Point3::new(4.0, 0.0, -3.0),
    ];
    let mut vertices = vec![south];
    vertices.extend(
        corners[1..]
            .iter()
            .map(|&c| m.raw().add_vertex(Vertex::new(c, tol))),
    );
    let r = ring_through(&mut m, &frame, &corners, tol, vertices);
    let face_plane = m
        .raw()
        .add_face(Face::new(surface, vec![Loop::new(r.coedges)], tol));
    let (body, shell) = body_of(
        &mut m,
        vec![
            FaceHandle::forward(face_ball),
            FaceHandle::forward(face_plane),
        ],
        BodyKind::Sheet,
    );
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("S3", shell.to_string())]);
    assert!(report.unchecked().is_empty(), "{report}");
}

/// The tolerance the loose tests' entities are at: ten times the model's
/// default.
const LOOSE: f64 = 1e-6;

/// S5 by the faces' own tolerance: the zero-thickness sheet of
/// `s5_two_coincident_faces_in_one_shell` with the lower face's plane
/// lifted 5e-7 — five times the model's default tolerance, half the
/// faces'. Every entity is at `LOOSE`, so the lift is within the edges'
/// and vertices' tolerance and the faces coincide by theirs; by the
/// model's default the planes would be apart and S5 silent.
#[test]
fn s5_two_faces_that_coincide_within_their_own_tolerance() {
    let mut m = Model::default();
    let lift = 5e-7;
    let up = ground(&mut m);
    let down = m.add_surface(Surface::Plane {
        frame: Frame::new(Point3::new(0.0, 0.0, lift), -Vec3::z(), Vec3::x()).unwrap(),
    });
    let corners = [p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0), p2(0.0, 10.0)];
    let world: Vec<Point3> = corners.iter().map(|p| Point3::new(p.x, p.y, 0.0)).collect();
    let r = ring_at(&mut m, &Frame::world(), &world, LOOSE);
    // The same ring walked backwards, in the lower face's (u, v), which
    // is `(x, −y)`.
    let mut back = Vec::with_capacity(corners.len());
    for k in (0..corners.len()).rev() {
        let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
        let d = b - a;
        let pcurve = m.add_curve2(Curve2::Line {
            origin: p2(a.x, -a.y),
            direction: UnitVec2::new_normalize(Vec2::new(d.x, -d.y)),
        });
        back.push(Coedge::new(r.edges[k], Orientation::Reversed, pcurve));
    }
    let face_up = m
        .raw()
        .add_face(Face::new(up, vec![Loop::new(r.coedges)], LOOSE));
    let face_down = m
        .raw()
        .add_face(Face::new(down, vec![Loop::new(back)], LOOSE));
    let (body, shell) = body_of(
        &mut m,
        vec![FaceHandle::forward(face_up), FaceHandle::forward(face_down)],
        BodyKind::Sheet,
    );
    let fast = check(&m, body, Level::Fast);
    assert!(fast.is_ok(), "{fast}");
    assert_lines(&check(&m, body, Level::Full), &[("S5", shell.to_string())]);
}

/// B1 by the faces' own tolerance: a hollow box whose cavity's top is
/// 5e-7 under the outer top — a wall thinner than its faces' tolerance —
/// built in a model whose default is `LOOSE` and imported, tolerances
/// and all, into one whose default is ten times finer. By the faces'
/// tolerance the void's top meets the outer top, an overlap; by the
/// model's default the two planes are apart and the nesting passes.
/// `classify_point` decides the same body by the same tolerances: a
/// point in the wall is on the outer top, one in the cavity is outside
/// and one in the material inside.
#[test]
fn b1_a_wall_thinner_than_its_faces_tolerance_is_an_overlap() {
    let mut loose = Model::new(Precision {
        default_tolerance: LOOSE,
        ..Precision::DEFAULT
    })
    .unwrap();
    let outer =
        sample::cuboid(&mut loose, Point3::origin(), Point3::new(10.0, 10.0, 10.0)).unwrap();
    let cavity = sample::cuboid(
        &mut loose,
        Point3::new(2.0, 2.0, 2.0),
        Point3::new(8.0, 8.0, 10.0 - 5e-7),
    )
    .unwrap();
    let mut m = Model::default();
    let (outer, _) = m.import(&loose, outer).unwrap();
    let (cavity, _) = m.import(&loose, cavity).unwrap();
    let outer_shell = m.shells(outer).unwrap()[0].id;
    let void = inverted_shell(&mut m, cavity);
    let body = solid_of(&mut m, vec![outer_shell, void]);
    let fast = check(&m, body, Level::Fast);
    assert!(fast.is_ok(), "{fast}");
    let full = check(&m, body, Level::Full);
    assert_eq!(
        only_nesting_fault(&full),
        ShellNestingFault::Overlap {
            shells: [outer_shell, void]
        },
        "{full}"
    );
    let at = |x, y, z| classify_point(&m, body, Point3::new(x, y, z)).unwrap();
    assert!(matches!(at(5.0, 5.0, 10.0 - 2.5e-7), Classification::On(_)));
    assert_eq!(at(5.0, 5.0, 5.0), Classification::Outside);
    assert_eq!(at(1.0, 5.0, 5.0), Classification::Inside);
}

/// A (u, v) line through `(u, v)`, along `u` or along `v`, at unit speed.
fn uv_line(m: &mut Model, u: f64, v: f64, along_u: bool) -> Curve2Id {
    m.add_curve2(Curve2::Line {
        origin: p2(u, v),
        direction: if along_u {
            Vec2::x_axis()
        } else {
            Vec2::y_axis()
        },
    })
}

/// S5 on a periodic surface: two faces on one cylinder, the same patch
/// `[0.5, 1.5] × [0, 10]` written a period along, in `u + 2π`, the second
/// used the other way. A point of one face projected onto the surface
/// comes back in `[0, 2π)`, a period from the other face's loops, so only
/// a side test that tries the period sees the two coincide.
#[test]
fn s5_two_coincident_faces_whose_loops_are_a_period_along() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let (r, h, a, b) = (4.0, 10.0, 0.5, 1.5);
    let surface = m.add_surface(Surface::Cylinder {
        frame: Frame::world(),
        radius: r,
    });
    let at = |angle: f64, z: f64| Point3::new(r * real::cos(angle), r * real::sin(angle), z);
    let [v0, v1, v2, v3] = [at(a, 0.0), at(b, 0.0), at(b, h), at(a, h)]
        .map(|p| m.raw().add_vertex(Vertex::new(p, tol)));
    let arc = |m: &mut Model, z: f64, from, to| {
        let curve = m.add_curve(Curve::Circle {
            frame: Frame::world().with_origin(Point3::new(0.0, 0.0, z)),
            radius: r,
        });
        let range = Interval::new(a, b).unwrap();
        m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            from,
            to,
            tol,
        ))
    };
    let ruling = |m: &mut Model, angle: f64, from, to| {
        let curve = m.add_curve(Curve::Line {
            origin: at(angle, 0.0),
            direction: Vec3::z_axis(),
        });
        let range = Interval::new(0.0, h).unwrap();
        m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            from,
            to,
            tol,
        ))
    };
    let bottom = arc(&mut m, 0.0, v0, v1);
    let right = ruling(&mut m, b, v1, v2);
    let top = arc(&mut m, h, v3, v2);
    let left = ruling(&mut m, a, v0, v3);
    let coedges = vec![
        Coedge::new(
            bottom,
            Orientation::Forward,
            uv_line(&mut m, TAU, 0.0, true),
        ),
        Coedge::new(
            right,
            Orientation::Forward,
            uv_line(&mut m, TAU + b, 0.0, false),
        ),
        Coedge::new(top, Orientation::Reversed, uv_line(&mut m, TAU, h, true)),
        Coedge::new(
            left,
            Orientation::Reversed,
            uv_line(&mut m, TAU + a, 0.0, false),
        ),
    ];
    let face_a = m
        .raw()
        .add_face(Face::new(surface, vec![Loop::new(coedges.clone())], tol));
    let face_b = m
        .raw()
        .add_face(Face::new(surface, vec![Loop::new(coedges)], tol));
    let (body, shell) = body_of(
        &mut m,
        vec![
            FaceHandle::forward(face_a),
            FaceHandle::new(face_b, Orientation::Reversed),
        ],
        BodyKind::Sheet,
    );
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("S5", shell.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::FacesIntersect {
            shell,
            face_a,
            face_b,
        }
    );
}

/// The shell of a solid cylinder of radius 4 about the z axis from `z0`
/// to `z0 + height`, as `sample::cylinder` builds it but with the wall's
/// loop written a period along, in `u ∈ [2π, 4π]`.
fn cylinder_a_period_along(m: &mut Model, z0: f64, height: f64) -> ShellId {
    let tol = m.precision().default_tolerance;
    let r = 4.0;
    let base = Frame::world().with_origin(Point3::new(0.0, 0.0, z0));
    let top = Frame::world().with_origin(Point3::new(0.0, 0.0, z0 + height));
    let wall = m.add_surface(Surface::Cylinder {
        frame: Frame::world(),
        radius: r,
    });
    let bottom_plane = m.add_surface(Surface::Plane { frame: base });
    let top_plane = m.add_surface(Surface::Plane { frame: top });
    let v0 = m
        .raw()
        .add_vertex(Vertex::new(Point3::new(r, 0.0, z0), tol));
    let v1 = m
        .raw()
        .add_vertex(Vertex::new(Point3::new(r, 0.0, z0 + height), tol));
    let circle = |m: &mut Model, frame: Frame, v| {
        let curve = m.add_curve(Curve::Circle { frame, radius: r });
        let range = Interval::TURN;
        m.raw()
            .add_edge(Edge::new(EdgeGeometry::Curve { curve, range }, v, v, tol))
    };
    let e_bottom = circle(m, base, v0);
    let e_top = circle(m, top, v1);
    let seam_curve = m.add_curve(Curve::Line {
        origin: Point3::new(r, 0.0, z0),
        direction: Vec3::z_axis(),
    });
    let e_seam = m.raw().add_edge(Edge::new(
        EdgeGeometry::Curve {
            curve: seam_curve,
            range: Interval::new(0.0, height).unwrap(),
        },
        v0,
        v1,
        tol,
    ));
    let wall_loop = vec![
        Coedge::new(e_bottom, Orientation::Forward, uv_line(m, TAU, z0, true)),
        Coedge::new(
            e_seam,
            Orientation::Forward,
            uv_line(m, 2.0 * TAU, z0, false),
        ),
        Coedge::new(
            e_top,
            Orientation::Reversed,
            uv_line(m, TAU, z0 + height, true),
        ),
        Coedge::new(e_seam, Orientation::Reversed, uv_line(m, TAU, z0, false)),
    ];
    let wall_face = m
        .raw()
        .add_face(Face::new(wall, vec![Loop::new(wall_loop)], tol));
    let cap = |m: &mut Model, plane, edge| {
        let pcurve = m.add_curve2(Curve2::Circle {
            frame: Frame2::identity(),
            radius: r,
        });
        let coedge = Coedge::new(edge, Orientation::Forward, pcurve);
        m.raw()
            .add_face(Face::new(plane, vec![Loop::new(vec![coedge])], tol))
    };
    let bottom_face = cap(m, bottom_plane, e_bottom);
    let top_face = cap(m, top_plane, e_top);
    m.raw().add_shell(Shell::new(vec![
        FaceHandle::forward(wall_face),
        FaceHandle::new(bottom_face, Orientation::Reversed),
        FaceHandle::forward(top_face),
    ]))
}

/// B1 on a periodic surface: two solid cylinders of one radius on one
/// axis, overlapping over `z ∈ [6, 12]`, their walls' loops written a
/// period along. Only the two walls share interior — every other pair of
/// faces meets on a cap's boundary or not at all — so the overlap is seen
/// only by a side test that tries the period.
#[test]
fn b1_two_cylinders_overlapping_on_walls_written_a_period_along() {
    let mut m = Model::default();
    let a = cylinder_a_period_along(&mut m, 0.0, 12.0);
    let b = cylinder_a_period_along(&mut m, 6.0, 12.0);
    for shell in [a, b] {
        let one = solid_of(&mut m, vec![shell]);
        let report = check(&m, one, Level::Full);
        assert!(report.is_ok(), "{report}");
        assert!(report.unchecked().is_empty(), "{report}");
    }
    let body = solid_of(&mut m, vec![a, b]);
    let report = check(&m, body, Level::Full);
    assert_eq!(
        only_nesting_fault(&report),
        ShellNestingFault::Overlap { shells: [a, b] },
        "{report}"
    );
}

/// S5's shared-boundary excuse on a closed edge stored a period along. A
/// cup's wall and bottom share the rim, a circle turned a half turn and
/// stored over `[π, 3π]` at a tolerance of 1e-3; the bottom's plane is
/// 5e-4 above the rim, so it crosses the wall in a whole circle inside
/// both faces and within the rim's tolerance all round. A point of that
/// circle projects onto the rim's curve in `[0, 2π)`, and half of those
/// parameters are a period from the edge's range: they are on the edge
/// only when the period is tried.
#[test]
fn s5_a_rim_stored_a_period_along_excuses_the_faces_it_bounds() {
    let mut m = Model::default();
    let tol = m.precision().default_tolerance;
    let (r, h, lift, loose) = (4.0, 12.0, 5e-4, 1e-3);
    let half_turn = |z: f64| Frame::new(Point3::new(0.0, 0.0, z), Vec3::z(), -Vec3::x()).unwrap();
    let wall = m.add_surface(Surface::Cylinder {
        frame: Frame::world(),
        radius: r,
    });
    let bottom = m.add_surface(Surface::Plane {
        frame: Frame::world().with_origin(Point3::new(0.0, 0.0, lift)),
    });
    let v0 = m
        .raw()
        .add_vertex(Vertex::new(Point3::new(r, 0.0, 0.0), loose));
    let v1 = m.raw().add_vertex(Vertex::new(Point3::new(r, 0.0, h), tol));
    let range = Interval::new(PI, 3.0 * PI).unwrap();
    let rim_curve = m.add_curve(Curve::Circle {
        frame: half_turn(0.0),
        radius: r,
    });
    let top_curve = m.add_curve(Curve::Circle {
        frame: half_turn(h),
        radius: r,
    });
    let seam_curve = m.add_curve(Curve::Line {
        origin: Point3::new(r, 0.0, 0.0),
        direction: Vec3::z_axis(),
    });
    let rim = m.raw().add_edge(Edge::new(
        EdgeGeometry::Curve {
            curve: rim_curve,
            range,
        },
        v0,
        v0,
        loose,
    ));
    let seam = m.raw().add_edge(Edge::new(
        EdgeGeometry::Curve {
            curve: seam_curve,
            range: Interval::new(0.0, h).unwrap(),
        },
        v0,
        v1,
        tol,
    ));
    let top = m.raw().add_edge(Edge::new(
        EdgeGeometry::Curve {
            curve: top_curve,
            range,
        },
        v1,
        v1,
        tol,
    ));
    // The wall's loop is in `[0, 2π]`: the circles' parameter `t` is the
    // angle `t − π`.
    let wall_loop = vec![
        Coedge::new(rim, Orientation::Forward, uv_line(&mut m, -PI, 0.0, true)),
        Coedge::new(seam, Orientation::Forward, uv_line(&mut m, TAU, 0.0, false)),
        Coedge::new(top, Orientation::Reversed, uv_line(&mut m, -PI, h, true)),
        Coedge::new(
            seam,
            Orientation::Reversed,
            uv_line(&mut m, 0.0, 0.0, false),
        ),
    ];
    let wall_face = m
        .raw()
        .add_face(Face::new(wall, vec![Loop::new(wall_loop)], tol));
    // The bottom's loop is the rim widened by the lift, at the same
    // parameter.
    let widened = m.add_curve2(Curve2::Circle {
        frame: Frame2::new(Point2::origin(), -Vec2::x(), Handedness::Right).unwrap(),
        radius: r + lift,
    });
    let bottom_face = m.raw().add_face(Face::new(
        bottom,
        vec![Loop::new(vec![Coedge::new(
            rim,
            Orientation::Forward,
            widened,
        )])],
        tol,
    ));
    let (body, _) = body_of(
        &mut m,
        vec![
            FaceHandle::forward(wall_face),
            FaceHandle::new(bottom_face, Orientation::Reversed),
        ],
        BodyKind::Sheet,
    );
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
}

/// B2, and B1's `NoOuter` with it: a cylinder whose every face use is
/// turned inwards encloses the negative of its volume, so it is no
/// solid at all.
#[test]
fn b2_an_inside_out_cylinder_encloses_negative_volume() {
    let mut m = Model::default();
    let c = sample::cylinder(&mut m, 4.0, 12.0).unwrap();
    let shell = inverted_shell(&mut m, c);
    let body = solid_of(&mut m, vec![shell]);
    assert!(check(&m, body, Level::Fast).is_ok());
    let report = check(&m, body, Level::Full);
    let id = body.id.to_string();
    assert_lines(&report, &[("B1", id.clone()), ("B2", id)]);
    let Violation::NonPositiveVolume { volume, .. } = report.violations()[1] else {
        panic!("{report}")
    };
    let expected = -core::f64::consts::PI * 16.0 * 12.0;
    assert!(
        (volume - expected).abs() < 1e-9 * expected.abs(),
        "{volume} vs {expected}"
    );
    assert_eq!(
        report.violations()[0],
        Violation::ShellNesting {
            body: body.id,
            fault: ShellNestingFault::NoOuter,
        }
    );
}

/// B2's value is the Gauss volume the fixtures assert: the sample box's
/// is its extents, the cylinder's is `πr²h`.
#[test]
fn the_gauss_volume_of_a_clean_solid_is_its_volume() {
    let mut m = Model::default();
    for (body, expected) in [
        (
            sample::cuboid(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0)).unwrap(),
            12000.0,
        ),
        (
            sample::cylinder(&mut m, 4.0, 12.0).unwrap(),
            core::f64::consts::PI * 16.0 * 12.0,
        ),
    ] {
        // An inverted copy reports the value through B2, which is how the
        // sign test reads it back.
        let shell = inverted_shell(&mut m, body);
        let inverted = solid_of(&mut m, vec![shell]);
        let report = check(&m, inverted, Level::Full);
        let Some(Violation::NonPositiveVolume { volume, .. }) = report
            .violations()
            .iter()
            .find(|v| v.code() == "B2")
            .cloned()
        else {
            panic!("{report}")
        };
        assert!(
            (-volume - expected).abs() < 1e-9 * expected,
            "{volume} vs {expected}"
        );
    }
}

/// The shell of a sample cuboid from `min` to `max`, its normals out of
/// it (`void` false) or turned into it (`void` true).
fn cuboid_shell(m: &mut Model, min: [f64; 3], max: [f64; 3], void: bool) -> ShellId {
    let body = sample::cuboid(
        m,
        Point3::new(min[0], min[1], min[2]),
        Point3::new(max[0], max[1], max[2]),
    )
    .unwrap();
    if void {
        inverted_shell(m, body)
    } else {
        m.shells(body).unwrap()[0].id
    }
}

/// The B1 line of `report`, the only line it has.
fn only_nesting_fault(report: &Report) -> ShellNestingFault {
    let [Violation::ShellNesting { fault, .. }] = report.violations() else {
        panic!("{report}")
    };
    fault.clone()
}

/// B1: two shells enclosing positive volume apart from each other are two
/// lumps of one solid (ADR-0006), each with no void.
#[test]
fn b1_two_disjoint_outer_shells_are_two_lumps() {
    let mut m = Model::default();
    let near = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let far = cuboid_shell(&mut m, [100.0; 3], [110.0; 3], false);
    let body = solid_of(&mut m, vec![near, far]);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
    assert_eq!(
        lumps(&m, body).unwrap(),
        [
            Lump {
                outer: ShellHandle::forward(near),
                voids: Vec::new(),
            },
            Lump {
                outer: ShellHandle::forward(far),
                voids: Vec::new(),
            },
        ]
    );
}

/// B1: two outer shells that overlap — the faces of one cross the faces
/// of the other — are no lumps, whichever vertex each would be placed by.
#[test]
fn b1_two_overlapping_outer_shells_meet() {
    let mut m = Model::default();
    let a = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let b = cuboid_shell(&mut m, [5.0; 3], [15.0; 3], false);
    let body = solid_of(&mut m, vec![a, b]);
    let report = check(&m, body, Level::Full);
    assert_eq!(
        only_nesting_fault(&report),
        ShellNestingFault::Overlap { shells: [a, b] }
    );
    assert!(matches!(
        lumps(&m, body),
        Err(LumpError::Nesting {
            fault: ShellNestingFault::Overlap { .. },
            ..
        })
    ));
}

/// The outer shell of a cylinder of `radius` and `height` whose base
/// circle is centred at `centre`, its seam pointing along `seam`.
fn cylinder_shell(
    m: &mut Model,
    centre: [f64; 3],
    seam: Vec3,
    radius: f64,
    height: f64,
) -> ShellId {
    let frame = Frame::new(
        Point3::new(centre[0], centre[1], centre[2]),
        Vec3::z(),
        seam,
    )
    .unwrap();
    let body = sample::cylinder_in(m, frame, radius, height).unwrap();
    m.shells(body).unwrap()[0].id
}

/// B1 admits a touch between lumps (ADR-0088): two unit cylinders tangent
/// from outside along a ruling are two lumps, whether the seam of the
/// second is off the contact (the first's two vertices are on it) or both
/// seams are on it, every vertex of each on the line the other touches.
/// Every pair is decided: no row is left unchecked.
#[test]
fn b1_two_cylinders_tangent_from_outside_are_two_lumps() {
    for (name, seam) in [
        ("seam off the contact", Vec3::x()),
        ("both on it", -Vec3::x()),
    ] {
        let mut m = Model::default();
        let a = cylinder_shell(&mut m, [0.0; 3], Vec3::x(), 1.0, 4.0);
        let b = cylinder_shell(&mut m, [2.0, 0.0, 0.0], seam, 1.0, 4.0);
        let body = solid_of(&mut m, vec![a, b]);
        let report = check(&m, body, Level::Full);
        assert!(report.is_ok(), "{name}: {report}");
        assert!(report.unchecked().is_empty(), "{name}: {report}");
        let found = lumps(&m, body).unwrap();
        assert_eq!(found.len(), 2, "{name}");
        assert!(found.iter().all(|l| l.voids.is_empty()), "{name}");
    }
}

/// B1 admits a touch at a point: a ball resting on a box's face, its south
/// pole (a vertex of the ball) on the face's plane.
#[test]
fn b1_a_ball_on_a_box_face_is_two_lumps() {
    let mut m = Model::default();
    let block = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let ball = sample::sphere(&mut m, Point3::new(5.0, 5.0, 13.0), 3.0).unwrap();
    let ball = m.shells(ball).unwrap()[0].id;
    let body = solid_of(&mut m, vec![block, ball]);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(&m, body).unwrap().len(), 2);
}

/// ADR-0090: build the solid directly so the checker, measure and both
/// tessellation paths see the separate copies at the contact.
fn assert_touching_lumps(
    m: &mut Model,
    shells: [ShellId; 2],
    expected_volume: f64,
    contact_vertices: &[[f64; 3]],
) {
    let body = solid_of(m, shells.to_vec());
    let report = check(m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
    let report = check_boolean_result(m, body);
    assert!(report.is_ok(), "{report}");
    let found = lumps(m, body).unwrap();
    assert_eq!(
        found,
        shells.map(|id| Lump {
            outer: ShellHandle::forward(id),
            voids: Vec::new(),
        })
    );
    let volume = unmetered::mass_properties(m, body).unwrap().volume;
    assert!(
        (volume - expected_volume).abs() <= 1e-12 * expected_volume,
        "volume {volume}, expected {expected_volume}"
    );

    let chord = 0.05;
    let count =
        |mesh: &TriMesh, point: &[f64; 3]| mesh.positions().iter().filter(|&p| p == point).count();
    let mut position_total = 0;
    for shell in shells {
        let lump = solid_of(m, vec![shell]);
        let mesh = unmetered::tessellate(m, lump, chord).unwrap();
        assert!(mesh.is_closed(), "{shell}");
        for point in contact_vertices {
            assert_eq!(count(&mesh, point), 1, "{shell} at {point:?}");
        }
        position_total += mesh.positions().len();
    }

    let request = MeshRequest::new(chord);
    let parts: Vec<_> = m
        .faces(body)
        .unwrap()
        .iter()
        .map(|f| tessellate_faces(m, body, &[f.id], &request, &Control::NONE).unwrap())
        .collect();
    let welded = TriMesh::weld(&parts).unwrap();
    assert!(welded.is_closed());
    assert_eq!(welded.positions().len(), position_total);
    for point in contact_vertices {
        assert_eq!(count(&welded, point), 2, "at {point:?}");
    }
}

#[test]
fn b1_cuboids_touching_along_copies_of_one_edge_are_two_lumps() {
    let mut m = Model::default();
    let a = cuboid_shell(&mut m, [0.0; 3], [1.0; 3], false);
    let b = cuboid_shell(&mut m, [1.0, 1.0, 0.0], [2.0, 2.0, 1.0], false);
    assert_touching_lumps(&mut m, [a, b], 2.0, &[[1.0, 1.0, 0.0], [1.0; 3]]);
}

#[test]
fn b1_cuboids_touching_at_copies_of_one_vertex_are_two_lumps() {
    let mut m = Model::default();
    let a = cuboid_shell(&mut m, [0.0; 3], [1.0; 3], false);
    let b = cuboid_shell(&mut m, [1.0; 3], [3.0; 3], false);
    assert_touching_lumps(&mut m, [a, b], 9.0, &[[1.0; 3]]);
}

#[test]
fn b1_a_cuboid_touching_a_cylinders_top_rim_is_a_separate_lump() {
    let mut m = Model::default();
    let cylinder = cylinder_shell(&mut m, [0.0; 3], Vec3::x(), 1.0, 1.0);
    // The corner meets the top rim at the cylinder's seam vertex.
    let block = cuboid_shell(&mut m, [1.0, 0.0, 1.0], [2.0, 1.0, 2.0], false);
    assert_touching_lumps(&mut m, [cylinder, block], PI + 1.0, &[[1.0, 0.0, 1.0]]);
}

/// B1 still refuses a crossing: two cylinders whose walls cross along two
/// rulings, parallel axes a radius and a half apart.
#[test]
fn b1_two_cylinders_crossing_meet() {
    let mut m = Model::default();
    let a = cylinder_shell(&mut m, [0.0; 3], Vec3::x(), 1.0, 4.0);
    let b = cylinder_shell(&mut m, [1.5, 0.0, 0.0], Vec3::x(), 1.0, 4.0);
    let body = solid_of(&mut m, vec![a, b]);
    assert_eq!(
        only_nesting_fault(&check(&m, body, Level::Full)),
        ShellNestingFault::Overlap { shells: [a, b] }
    );
}

/// B1 still refuses touching from inside: a cylinder of radius 1 inside
/// one of radius 2, tangent to it along a ruling, is an outer shell inside
/// an outer shell — and its two vertices, on the contact, do not leave the
/// nesting undecided: it is placed by a point of its faces.
#[test]
fn b1_a_cylinder_tangent_inside_another_is_nested() {
    let mut m = Model::default();
    let big = cylinder_shell(&mut m, [0.0; 3], Vec3::x(), 2.0, 4.0);
    let small = cylinder_shell(&mut m, [1.0, 0.0, 1.0], Vec3::x(), 1.0, 2.0);
    let body = solid_of(&mut m, vec![big, small]);
    let report = check(&m, body, Level::Full);
    assert!(report.unchecked().is_empty(), "{report}");
    assert_eq!(
        only_nesting_fault(&report),
        ShellNestingFault::OuterInOuter {
            shell: small,
            container: big,
        }
    );
}

/// B1: a hollow box — an outer shell with a void inside it — and a box
/// sitting in the cavity, clear of its walls, are two lumps: the hollow
/// box with its void, and the box inside, whose innermost container is
/// the void.
#[test]
fn b1_a_box_in_the_cavity_of_a_hollow_box_is_two_lumps() {
    let mut m = Model::default();
    let outer = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let void = cuboid_shell(&mut m, [2.0; 3], [8.0; 3], true);
    let inside = cuboid_shell(&mut m, [4.0; 3], [6.0; 3], false);
    let body = solid_of(&mut m, vec![outer, void, inside]);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
    assert_eq!(
        lumps(&m, body).unwrap(),
        [
            Lump {
                outer: ShellHandle::forward(outer),
                voids: vec![ShellHandle::forward(void)],
            },
            Lump {
                outer: ShellHandle::forward(inside),
                voids: Vec::new(),
            },
        ]
    );
}

/// B1: a void whose innermost container is another void — a cavity
/// inside a cavity with no material between — is no lump's.
#[test]
fn b1_a_void_inside_a_void() {
    let mut m = Model::default();
    let outer = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let void = cuboid_shell(&mut m, [1.0; 3], [9.0; 3], true);
    let inner = cuboid_shell(&mut m, [3.0; 3], [7.0; 3], true);
    let body = solid_of(&mut m, vec![outer, void, inner]);
    assert_eq!(
        only_nesting_fault(&check(&m, body, Level::Full)),
        ShellNestingFault::VoidInVoid {
            shell: inner,
            container: void,
        }
    );
}

/// B1: an outer shell whose innermost container is another outer shell —
/// material inside material with no cavity between.
#[test]
fn b1_an_outer_shell_inside_another() {
    let mut m = Model::default();
    let big = cuboid_shell(&mut m, [0.0; 3], [10.0; 3], false);
    let small = cuboid_shell(&mut m, [3.0; 3], [7.0; 3], false);
    let body = solid_of(&mut m, vec![big, small]);
    assert_eq!(
        only_nesting_fault(&check(&m, body, Level::Full)),
        ShellNestingFault::OuterInOuter {
            shell: small,
            container: big,
        }
    );
}

/// B1: a void inside the B-spline probe box. A ray crosses its NURBS
/// face as it crosses a plane, so the void is placed inside the probe:
/// no B1 row is left unchecked, and `lumps` is the one lump.
#[test]
fn b1_a_void_in_a_nurbs_probe_is_placed_by_its_rays() {
    let mut m = Model::default();
    let probe =
        sample::cuboid_nurbs(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0)).unwrap();
    let outer = m.shells(probe).unwrap()[0].id;
    let void = cuboid_shell(&mut m, [10.0, 10.0, 2.0], [20.0, 20.0, 8.0], true);
    let body = solid_of(&mut m, vec![outer, void]);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(
        report.unchecked().iter().all(|u| u.code() == "S5"),
        "{report}"
    );
    let found = lumps(&m, body).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].outer.id, outer);
    assert_eq!(
        found[0].voids.iter().map(|s| s.id).collect::<Vec<_>>(),
        vec![void]
    );
}

/// `lumps` of what is not a solid, and of a solid B1 faults, is the
/// reason.
#[test]
fn lumps_of_a_sheet_and_of_a_hollow_solid_turned_inside_out() {
    let mut m = Model::default();
    let (sheet, _) = plate(&mut m, &[p2(0.0, 0.0), p2(1.0, 0.0), p2(1.0, 1.0)]);
    assert!(matches!(
        lumps(&m, sheet),
        Err(LumpError::NotSolid {
            kind: BodyKind::Sheet,
            ..
        })
    ));
    let c = sample::cylinder(&mut m, 4.0, 12.0).unwrap();
    let inverted = inverted_shell(&mut m, c);
    let body = solid_of(&mut m, vec![inverted]);
    assert!(matches!(
        lumps(&m, body),
        Err(LumpError::Nesting {
            fault: ShellNestingFault::NoOuter,
            ..
        })
    ));
}

/// B1: an inward-facing shell is a void, but only where it is inside the
/// outer shell. This one is nowhere near it, and the ray cast says so.
#[test]
fn b1_a_void_shell_outside_its_outer() {
    let mut m = Model::default();
    let outer = sample::cuboid(
        &mut m,
        Point3::new(100.0, 100.0, 100.0),
        Point3::new(140.0, 130.0, 110.0),
    )
    .unwrap();
    let cylinder = sample::cylinder(&mut m, 4.0, 12.0).unwrap();
    let void = inverted_shell(&mut m, cylinder);
    let outer_shell = m.shells(outer).unwrap()[0].id;
    let body = solid_of(&mut m, vec![outer_shell, void]);
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("B1", body.id.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::ShellNesting {
            body: body.id,
            fault: ShellNestingFault::VoidOutside { shell: void },
        }
    );
    assert!(report.unchecked().is_empty(), "{report}");
}

/// A solid with no shell at all is B1's first fault, and the volume it
/// does not enclose is B2's.
#[test]
fn b1_a_solid_without_shells() {
    let mut m = Model::default();
    let id = m.raw().add_body(BodyEntity::solid(Vec::new()));
    let body = Body::forward(id);
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("B1", id.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::ShellNesting {
            body: id,
            fault: ShellNestingFault::NoShells,
        }
    );
}

#[test]
fn the_report_is_the_same_on_two_builds_at_full() {
    let build = |m: &mut Model| {
        let c = sample::cylinder(m, 4.0, 12.0).unwrap();
        let shell = inverted_shell(m, c);
        let body = solid_of(m, vec![shell]);
        check(m, body, Level::Full).to_string()
    };
    let (mut a, mut b) = (Model::default(), Model::default());
    let text = build(&mut a);
    assert_eq!(text, build(&mut b));
    assert!(text.lines().count() >= 2, "{text}");
}

/// The plane `z = 0` and a cubic NURBS face standing in for a walked
/// blend (ADR-0062): `z = y²(1 − y)` over `[0, 2] ×
/// [0, 3/2]`, tangent to the plane along their shared edge `y = 0` as a
/// blend is to its neighbour along a contact, and back through the plane
/// along `y = 1`, as a blend whose radius is past a concave neighbour's
/// reach crosses it. The plane's face is `[0, 2] × [0, reach]` on the
/// cubic's side of the edge, which it walks reversed. Returns the body,
/// its shell and the two faces, the plane's first.
fn tangent_cubic_on_a_plane(m: &mut Model, reach: f64) -> (Body, ShellId, FaceId, FaceId) {
    let tol = m.precision().default_tolerance;
    let p = Point3::new;
    let (lo, hi) = (-1.125, 1.5);
    let ys = [0.0, 0.5, 1.0, hi];
    let zs = [0.0, 0.0, 0.75, lo];
    let cubic = NurbsSurface::new(
        [1, 3],
        [
            vec![0.0, 0.0, 2.0, 2.0],
            vec![0.0, 0.0, 0.0, 0.0, hi, hi, hi, hi],
        ],
        [0.0, 2.0]
            .iter()
            .flat_map(|&x| (0..4).map(move |j| p(x, ys[j], zs[j])))
            .collect(),
        vec![1.0; 8],
    )
    .unwrap();
    let side = |x: f64| {
        NurbsCurve::new(
            3,
            vec![0.0, 0.0, 0.0, 0.0, hi, hi, hi, hi],
            (0..4).map(|j| p(x, ys[j], zs[j])).collect(),
            vec![1.0; 4],
        )
        .unwrap()
    };
    let vertex = |m: &mut Model, at: Point3| m.raw().add_vertex(Vertex::new(at, tol));
    let [v0, v1, v2, v3] = [
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(2.0, hi, lo),
        p(0.0, hi, lo),
    ]
    .map(|at| vertex(m, at));
    let [w2, w3] = [p(2.0, reach, 0.0), p(0.0, reach, 0.0)].map(|at| vertex(m, at));
    let edge = |m: &mut Model, curve: Curve, length: f64, from: VertexId, to: VertexId| {
        let curve = m.add_curve(curve);
        let range = Interval::new(0.0, length).unwrap();
        m.raw().add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            from,
            to,
            tol,
        ))
    };
    let line = |from: Point3, to: Point3| Curve::Line {
        origin: from,
        direction: UnitVec3::new_normalize(to - from),
    };
    let shared = edge(m, line(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)), 2.0, v0, v1);
    let far = edge(m, Curve::Nurbs(side(2.0)), hi, v1, v2);
    let top = edge(m, line(p(2.0, hi, lo), p(0.0, hi, lo)), 2.0, v2, v3);
    let near = edge(m, Curve::Nurbs(side(0.0)), hi, v0, v3);
    let open = edge(m, line(p(0.0, 0.0, 0.0), p(0.0, reach, 0.0)), reach, v0, w3);
    let across = edge(m, line(p(0.0, reach, 0.0), p(2.0, reach, 0.0)), 2.0, w3, w2);
    let back = edge(m, line(p(2.0, reach, 0.0), p(2.0, 0.0, 0.0)), reach, w2, v1);
    let pcurve = |m: &mut Model, origin: Point2, direction: Vec2| {
        m.add_curve2(Curve2::Line {
            origin,
            direction: UnitVec2::new_normalize(direction),
        })
    };
    let use_ = |m: &mut Model, e: EdgeId, o: Orientation, origin: Point2, direction: Vec2| {
        let c = pcurve(m, origin, direction);
        Coedge::new(e, o, c)
    };
    let (fw, rv) = (Orientation::Forward, Orientation::Reversed);
    let blend_loop = vec![
        use_(m, shared, fw, p2(0.0, 0.0), Vec2::x()),
        use_(m, far, fw, p2(2.0, 0.0), Vec2::y()),
        use_(m, top, fw, p2(2.0, hi), -Vec2::x()),
        use_(m, near, rv, p2(0.0, 0.0), Vec2::y()),
    ];
    let blend_surface = m.add_surface(Surface::Nurbs(cubic));
    let blend = m
        .raw()
        .add_face(Face::new(blend_surface, vec![Loop::new(blend_loop)], tol));
    // The plane seen from below, its (u, v) `(x, −y)`, so that its loop
    // walks the shared edge the other way.
    let below = m.add_surface(Surface::Plane {
        frame: Frame::new(Point3::origin(), -Vec3::z(), Vec3::x()).unwrap(),
    });
    let plane_loop = vec![
        use_(m, shared, rv, p2(0.0, 0.0), Vec2::x()),
        use_(m, open, fw, p2(0.0, 0.0), -Vec2::y()),
        use_(m, across, fw, p2(0.0, -reach), Vec2::x()),
        use_(m, back, fw, p2(2.0, -reach), Vec2::y()),
    ];
    let plane = m
        .raw()
        .add_face(Face::new(below, vec![Loop::new(plane_loop)], tol));
    let (body, shell) = body_of(
        m,
        vec![FaceHandle::forward(plane), FaceHandle::forward(blend)],
        BodyKind::Sheet,
    );
    (body, shell, plane, blend)
}

/// S5 on a NURBS face against the analytic face it is tangent to along
/// their shared edge: the double zero along the edge is the isoline
/// ADR-0061 divides out, and the line where the cubic comes back through
/// the plane is interior to both faces — a violation, with nothing left
/// unchecked.
#[test]
fn s5_a_nurbs_face_back_through_its_tangent_neighbour_is_a_violation() {
    let mut m = Model::default();
    let (body, shell, plane, blend) = tangent_cubic_on_a_plane(&mut m, 2.0);
    let report = check(&m, body, Level::Full);
    assert_lines(&report, &[("S5", shell.to_string())]);
    assert_eq!(
        report.violations()[0],
        Violation::FacesIntersect {
            shell,
            face_a: plane.min(blend),
            face_b: plane.max(blend),
        }
    );
    assert!(report.unchecked().is_empty(), "{report}");
}

/// The same pair with the plane's face short of `y = 1`: they meet only
/// along the edge they share, and S5 decides so.
#[test]
fn s5_a_nurbs_face_tangent_to_its_neighbour_along_their_edge_passes() {
    let mut m = Model::default();
    let (body, _, _, _) = tangent_cubic_on_a_plane(&mut m, 0.5);
    let report = check(&m, body, Level::Full);
    assert!(report.is_ok(), "{report}");
    assert!(report.unchecked().is_empty(), "{report}");
}
