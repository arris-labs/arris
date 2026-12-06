use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use arris::Control;
use arris::check::{
    Classification, EdgeUseFault, Level, Violation, check, classify_point, coincident_vertices,
    lumps,
};
use arris::geom::{Curve, Curve2, Surface, pcurve_on};
use arris::io::body;
use arris::math::{Frame, Interval, Meter, Point2, Point3, UnitVec2, UnitVec3, Vec2, Vec3};
use arris::ops::measure::{face_surface_properties, mass_properties};
use arris::ops::query::tight_bounds;
use arris::ops::{InputReason, OpError, Reason, fuse, primitive_box};
use arris::topo::{
    Body, Edge, EdgeId, Face, FaceId, Model, Orientation, Shape, Shell, SurfaceId, Vertex,
    VertexId, entity,
};
use arris_debug::{corpus, fixtures};

const NAME: &str = "regression/cad-recode-sketch-contact-317";
const CONTROL: &Control<'_> = &Control::NONE;
const FLOOR: i32 = -11;
const RIM: i32 = 3;
const TOP: i32 = 8;
const CONTACTS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

fn assert_full(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
}

const RESULT_EXTENTS: [f64; 6] = [-3.0, -3.0, -13.0, 3.0, 3.0, 8.0];

fn assert_extents(model: &Model, body: Body, expected: [f64; 6]) -> f64 {
    let b = tight_bounds(model, body.id.into(), CONTROL)
        .unwrap()
        .unwrap();
    for (got, want) in b.min.iter().chain(b.max.iter()).zip(expected) {
        assert!((got - want).abs() <= 1e-6, "bounds {b:?}");
    }
    b.diagonal()
}

fn assert_measures(model: &Model, body: Body, [volume, area, z]: [f64; 3], extents: [f64; 6]) {
    let mass = mass_properties(model, body, CONTROL).unwrap();
    let diagonal = assert_extents(model, body, extents);
    assert_relative(mass.volume, volume);
    assert_relative(mass.area, area);
    assert!(
        (mass.centroid - Point3::new(0.0, 0.0, z)).norm() <= 1e-9 * diagonal,
        "{mass:?}"
    );
}

fn assert_relative(actual: f64, expected: f64) {
    assert!(
        (actual / expected - 1.0).abs() <= 1e-9,
        "{actual} vs {expected}"
    );
}

fn assert_probes(model: &Model, body: Body, expected: &fixtures::Measured) {
    for probe in &expected.probes {
        let class = match classify_point(model, body, Point3::from(probe.point)).unwrap() {
            Classification::Inside => fixtures::Class::In,
            Classification::On(_) => fixtures::Class::On,
            Classification::Outside => fixtures::Class::Out,
        };
        assert_eq!(class, probe.class, "{}", probe.label);
    }
}

fn compare(model: &Model, body: Body, expected: &fixtures::Measured, counts: bool) {
    assert_measures(
        model,
        body,
        [
            expected.volume.unwrap(),
            expected.area.unwrap(),
            expected.centroid.unwrap()[2],
        ],
        RESULT_EXTENTS,
    );
    let grouped = lumps(model, body).unwrap();
    assert_eq!(grouped.len(), 1);
    assert!(grouped[0].voids.is_empty());
    if counts {
        let line = check(model, body, Level::Fast).euler().unwrap();
        assert_eq!(
            fixtures::Counts {
                vertices: line.vertices,
                edges: line.edges,
                faces: line.faces,
                loops: line.loops,
                shells: line.shells,
                solids: grouped.len(),
            },
            expected.counts
        );
    }
    assert_probes(model, body, expected);
}

pub(super) fn desired_fuse(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let mut m = inputs.model;
    let (united, p) = fuse(&mut m, a, b, CONTROL).unwrap();
    assert_full(&m, united);
    let expected = fixtures::load(&dir).unwrap().expected;
    compare(&m, united, &expected.results["default"], false);
    let mut back = Model::default();
    let imported = body::read(&mut back, &body::write(&m, united, &p).unwrap(), CONTROL).unwrap();
    assert_full(&back, imported.body);
    compare(&back, imported.body, &expected.results["default"], false);
}

type GridPoint = [i32; 3];

fn point(grid: GridPoint) -> Point3 {
    Point3::from(grid.map(f64::from))
}

fn at([x, y]: [i32; 2], z: i32) -> GridPoint {
    [x, y, z]
}

fn frame(p: Point3, normal: Vec3) -> Frame {
    Frame::from_z(p, normal).unwrap()
}

/// The exact boundary uses separate corner floors and cylindrical quarters
/// below the rim. It shares each of the four ruling edges explicitly.
struct Boundary<'a> {
    m: &'a mut Model,
    vertices: BTreeMap<GridPoint, VertexId>,
    lines: BTreeMap<[GridPoint; 2], EdgeId>,
    arcs: BTreeMap<(usize, i32), EdgeId>,
}

impl Boundary<'_> {
    fn add_edge(&mut self, a: GridPoint, b: GridPoint, curve: Curve, range: Interval) -> EdgeId {
        let tol = self.m.precision().default_tolerance;
        let [a, b] = [a, b].map(|p| {
            *self
                .vertices
                .entry(p)
                .or_insert_with(|| self.m.raw().add_vertex(entity::Vertex::new(point(p), tol)))
        });
        let curve = self.m.add_curve(curve);
        self.m.raw().add_edge(entity::Edge::new(
            entity::EdgeGeometry::Curve { curve, range },
            a,
            b,
            tol,
        ))
    }

    fn line(&mut self, a: GridPoint, b: GridPoint) -> Edge {
        let mut key = [a, b];
        key.sort_unstable();
        let id = self.lines.get(&key).copied().unwrap_or_else(|| {
            let start = point(key[0]);
            let dir = point(key[1]) - start;
            let id = self.add_edge(
                key[0],
                key[1],
                Curve::Line {
                    origin: start,
                    direction: UnitVec3::new_normalize(dir),
                },
                Interval::new(0.0, dir.norm()).unwrap(),
            );
            self.lines.insert(key, id);
            id
        });
        Edge::new(
            id,
            if a == key[0] {
                Orientation::Forward
            } else {
                Orientation::Reversed
            },
        )
    }

    fn arc(&mut self, i: usize, z: i32) -> Edge {
        let id = self.arcs.get(&(i, z)).copied().unwrap_or_else(|| {
            let (a, b) = (CONTACTS[i], CONTACTS[(i + 1) % 4]);
            let circle = Curve::Circle {
                frame: Frame::world().with_origin(point([0, 0, z])),
                radius: 1.0,
            };
            let t = (i as f64) * FRAC_PI_2;
            let id = self.add_edge(
                at(a, z),
                at(b, z),
                circle,
                Interval::new(t, t + FRAC_PI_2).unwrap(),
            );
            self.arcs.insert((i, z), id);
            id
        });
        Edge::forward(id)
    }

    fn loop_on(
        &mut self,
        surface: SurfaceId,
        edges: impl IntoIterator<Item = (Edge, Option<f64>)>,
    ) -> entity::Loop {
        let coedges = edges
            .into_iter()
            .map(|(edge, u)| {
                let (curve, range) = self.m.edge(edge.id).unwrap().curve().unwrap();
                let curve = self.m.curve(curve).unwrap();
                let pcurve = if let Some(u) = u {
                    // The given unwrapped angle also distinguishes the two E7
                    // uses of the same vertical line on the upper cylinder.
                    Curve2::Line {
                        origin: Point2::new(u, curve.point(0.0).z),
                        direction: UnitVec2::new_unchecked(Vec2::y()),
                    }
                } else {
                    pcurve_on(
                        curve,
                        range,
                        self.m.surface(surface).unwrap(),
                        self.m.precision().tolerance(),
                        &mut Meter::default(),
                    )
                    .unwrap()
                };
                entity::Coedge::new(edge.id, edge.orientation, self.m.add_curve2(pcurve))
            })
            .collect();
        entity::Loop::new(coedges)
    }

    fn planar(
        &mut self,
        normal: Vec3,
        origin: GridPoint,
        edges: impl IntoIterator<Item = Edge>,
    ) -> Face {
        let surface = self.m.add_surface(Surface::Plane {
            frame: frame(point(origin), normal),
        });
        let lp = self.loop_on(surface, edges.into_iter().map(|edge| (edge, None)));
        self.face(surface, vec![lp])
    }

    fn face(&mut self, surface: SurfaceId, loops: Vec<entity::Loop>) -> Face {
        let tol = self.m.precision().default_tolerance;
        Face::forward(
            self.m
                .raw()
                .add_face(entity::Face::new(surface, loops, tol)),
        )
    }
}

fn reconstructed(model: &mut Model, bridge: Body) -> (Body, [EdgeId; 4]) {
    let (stock, _) = primitive_box(model, [-3.0, -3.0, -12.0], [3.0, 3.0, 3.0], CONTROL).unwrap();
    let (hull, _) = fuse(model, stock, bridge, CONTROL).unwrap();
    let mut faces = model.faces(hull).unwrap();
    let top = faces.iter().position(|f| {
        let s = model.face(f.id).unwrap().surface();
        matches!(model.surface(s).unwrap(), Surface::Plane {frame} if frame.z().z == 1.0 && frame.origin().z == f64::from(RIM))
    }).unwrap();
    let face = model.face(faces.remove(top).id).unwrap();
    let cap_surface = face.surface();
    let mut cap_loops = face.loops().to_vec();
    let cylinder = model.add_surface(Surface::Cylinder {
        frame: Frame::world(),
        radius: 1.0,
    });
    let mut boundary = Boundary {
        m: model,
        vertices: BTreeMap::new(),
        lines: BTreeMap::new(),
        arcs: BTreeMap::new(),
    };
    let ruling = CONTACTS.map(|p| boundary.line(at(p, FLOOR), at(p, RIM)));
    let rim_arc = std::array::from_fn::<_, 4, _>(|i| boundary.arc(i, RIM));
    let top_arc = std::array::from_fn::<_, 4, _>(|i| boundary.arc(i, TOP));
    let mut cap_hole = Vec::new();
    for (i, a) in CONTACTS.into_iter().enumerate() {
        let j = (i + 1) % 4;
        let b = CONTACTS[j];
        let corner = [a[0] + b[0], a[1] + b[1]];
        let [a0, c0, b0] = [a, corner, b].map(|p| at(p, FLOOR));
        let [a1, c1, b1] = [a, corner, b].map(|p| at(p, RIM));
        let arc = boundary.arc(i, FLOOR);
        let floor = [boundary.line(a0, c0), boundary.line(c0, b0), arc.reversed()];
        faces.push(boundary.planar(Vec3::z(), a0, floor));
        for (u, v, u1, v1) in [(a0, c0, a1, c1), (c0, b0, c1, b1)] {
            let edges = [
                boundary.line(v, u),
                boundary.line(u, u1),
                boundary.line(u1, v1),
                boundary.line(v1, v),
            ];
            let normal = Vec3::z().cross(&(point(v) - point(u)));
            faces.push(boundary.planar(normal, u, edges));
            cap_hole.push(edges[2].reversed());
        }
        let u = (i as f64) * FRAC_PI_2;
        let lp = boundary.loop_on(
            cylinder,
            [
                (arc, None),
                (ruling[j], Some(u + FRAC_PI_2)),
                (rim_arc[i].reversed(), None),
                (ruling[i].reversed(), Some(u)),
            ],
        );
        faces.push(boundary.face(cylinder, vec![lp]));
    }
    cap_hole.reverse();
    cap_loops.push(boundary.loop_on(cap_surface, cap_hole.into_iter().map(|e| (e, None))));
    faces.push(boundary.face(cap_surface, cap_loops));
    let seam = boundary.line(at(CONTACTS[0], RIM), at(CONTACTS[0], TOP));
    let upper = rim_arc
        .into_iter()
        .map(|arc| (arc, None))
        .chain([(seam, Some(TAU))])
        .chain(top_arc.into_iter().rev().map(|arc| (arc.reversed(), None)))
        .chain([(seam.reversed(), Some(0.0))]);
    let lp = boundary.loop_on(cylinder, upper);
    faces.push(boundary.face(cylinder, vec![lp]));
    faces.push(boundary.planar(Vec3::z(), [0, 0, TOP], top_arc));
    let shell = Shell::forward(model.raw().add_shell(entity::Shell::new(faces)));
    let body = Body::forward(model.raw().add_body(entity::Body::solid(vec![shell])));
    (body, ruling.map(|edge| edge.id))
}

/// Every regular adjacency survives a putative split of the shared edges.
/// If it still reaches every piece, the two sectors belong to one shell.
fn assert_connected(model: &Model, body: Body, rulings: [EdgeId; 4]) {
    let mut uses = BTreeMap::<_, Vec<_>>::new();
    for face in model.faces(body).unwrap() {
        for coedge in model
            .face(face.id)
            .unwrap()
            .loops()
            .iter()
            .flat_map(|lp| lp.coedges())
        {
            uses.entry(coedge.edge())
                .or_default()
                .push((face.id, face.orientation.compose(coedge.orientation())));
        }
    }
    let mut neighbors = BTreeMap::<FaceId, Vec<FaceId>>::new();
    for (edge, uses) in uses {
        assert_eq!(
            uses.iter()
                .filter(|(_, o)| *o == Orientation::Forward)
                .count(),
            uses.len() / 2
        );
        if rulings.contains(&edge) {
            assert_eq!(uses.len(), 4);
        } else {
            let [(a, _), (b, _)] = uses.as_slice() else {
                panic!("{edge:?} {uses:?}")
            };
            neighbors.entry(*a).or_default().push(*b);
            neighbors.entry(*b).or_default().push(*a);
        }
    }
    let root = *neighbors.keys().next().unwrap();
    let mut seen = BTreeSet::from([root]);
    let mut pending = vec![root];
    while let Some(face) = pending.pop() {
        pending.extend(
            neighbors[&face]
                .iter()
                .copied()
                .filter(|face| seen.insert(*face)),
        );
    }
    assert_eq!(seen.len(), model.faces(body).unwrap().len());
}

/// A corner in the link joins the two edge germs that meet at the
/// endpoint of the ruling. Remove that ruling from the link and check
/// which of the four incident faces still connect around the endpoint.
fn assert_vertex_links(model: &Model, body: Body, rulings: [EdgeId; 4]) {
    for ruling in rulings {
        let edge = model.edge(ruling).unwrap();
        for (vertex, lower) in [(edge.start(), true), (edge.end(), false)] {
            let mut corners = BTreeMap::<_, Vec<_>>::new();
            let mut ruling_neighbors = BTreeMap::<_, Vec<_>>::new();
            for face in model.faces(body).unwrap() {
                let face = model.face(face.id).unwrap();
                let curved = matches!(
                    model.surface(face.surface()).unwrap(),
                    Surface::Cylinder { .. }
                );
                for lp in face.loops() {
                    let uses = lp.coedges();
                    for (left, right) in uses.iter().zip(uses.iter().cycle().skip(1)) {
                        let e = model.edge(left.edge()).unwrap();
                        let junction = if left.orientation().is_reversed() {
                            e.start()
                        } else {
                            e.end()
                        };
                        if junction != vertex {
                            continue;
                        }
                        match (left.edge(), right.edge()) {
                            (a, b) if a == ruling => {
                                ruling_neighbors.entry(b).or_default().push(curved)
                            }
                            (a, b) if b == ruling => {
                                ruling_neighbors.entry(a).or_default().push(curved)
                            }
                            (a, b) => {
                                corners.entry(a).or_default().push(b);
                                corners.entry(b).or_default().push(a);
                                continue;
                            }
                        };
                    }
                }
            }
            let mut seen = BTreeSet::new();
            let mut paths = Vec::new();
            for &start in ruling_neighbors.keys() {
                if !seen.insert(start) {
                    continue;
                }
                let mut pending = vec![start];
                let mut ends = Vec::new();
                while let Some(edge) = pending.pop() {
                    let adjacent = corners.get(&edge).map_or(&[][..], Vec::as_slice);
                    let germs = ruling_neighbors.get(&edge).map_or(&[][..], Vec::as_slice);
                    assert_eq!(adjacent.len() + germs.len(), 2);
                    ends.extend_from_slice(germs);
                    pending.extend(adjacent.iter().copied().filter(|edge| seen.insert(*edge)));
                }
                ends.sort_unstable();
                paths.push(ends);
            }
            assert_eq!(
                seen.len(),
                corners
                    .keys()
                    .chain(ruling_neighbors.keys())
                    .collect::<BTreeSet<_>>()
                    .len()
            );
            paths.sort_unstable();
            if lower {
                // Both paths go from a wall panel across a corner floor to
                // a cylinder quarter. Pairing across material gives one link
                // at this end and cannot assign independent endpoint copies.
                assert_eq!(paths, [vec![false, true], vec![false, true]]);
            } else {
                // The top cap joins the wall panels, and the cylinder above
                // the rim joins the quarters. The lower pairing cannot carry
                // independent endpoint copies through this end.
                assert_eq!(paths, [vec![false, false], vec![true, true]]);
            }
        }
    }
}

fn compare_exact_boundary(model: &Model, body: Body, expected: &fixtures::Measured) {
    let diagonal = assert_extents(model, body, RESULT_EXTENTS);
    // The box and bridge enclose 556. Remove the four gaps of total
    // section 4 − π over 14, then add the pin above the rim over 5.
    let volume = 500.0 + 19.0 * PI;
    let z_moment = -2630.0 + 56.0 * (4.0 - PI) + 27.5 * PI;
    assert_relative(volume, expected.volume.unwrap());
    assert!(
        (Point3::new(0.0, 0.0, z_moment / volume) - Point3::from(expected.centroid.unwrap()))
            .norm()
            <= 1e-9 * diagonal
    );
    let area: f64 = model
        .faces(body)
        .unwrap()
        .into_iter()
        .map(|f| face_surface_properties(model, f, CONTROL).unwrap().area)
        .sum();
    assert_relative(area, expected.area.unwrap());
    let grouped = lumps(model, body).unwrap();
    assert_eq!(grouped.len(), 1);
    assert!(grouped[0].voids.is_empty());
    assert_probes(model, body, expected);
}

pub(super) fn solid_probe() {
    let dir = fixtures::corpus_root().join(NAME);
    let fixture = fixtures::load(&dir).unwrap();
    // Independent Open CASCADE measurements of the recipe stopped at
    // `first`; the bridge is a 4 × 4 × 2 box in every run.
    for (variant, first_measures) in [
        (
            "default",
            [
                542.831_853_071_795_8,
                675.946_891_450_771_3,
                -4.210_629_301_153_567,
            ],
        ),
        (
            "clearance",
            [
                541.581_499_195_667_2,
                674.565_219_001_722_5,
                -4.215_733_000_078_818,
            ],
        ),
        (
            "overlap",
            [
                543.981_240_968_287_7,
                643.232_438_759_422_2,
                -4.205_436_656_214_236_5,
            ],
        ),
    ] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (a, b) = inputs.operands().unwrap();
        let mut m = inputs.model;
        for (operand, measures, extents) in [
            (a, first_measures, [-3.0, -3.0, -12.0, 3.0, 3.0, 8.0]),
            (b, [32.0, 64.0, -12.0], [-2.0, -2.0, -13.0, 2.0, 2.0, -11.0]),
        ] {
            assert_full(&m, operand);
            assert_measures(&m, operand, measures, extents);
            let bytes = body::write(&m, operand, &Default::default()).unwrap();
            let mut back = Model::default();
            let imported = body::read(&mut back, &bytes, CONTROL).unwrap();
            assert_full(&back, imported.body);
            assert_measures(&back, imported.body, measures, extents);
        }
        let expected = &fixture.expected.results[variant];
        if variant == "default" {
            assert_eq!(lumps(&m, a).unwrap().len(), 2);
            let contacts = [VertexId::new(26, 0), VertexId::new(27, 0)];
            assert_eq!(
                fuse(&mut m, a, b, CONTROL).unwrap_err(),
                OpError::Degenerate {
                    reason: Reason::Input(InputReason::NonManifold),
                    entities: contacts.map(|v| Shape::from(Vertex::forward(v))).to_vec(),
                }
            );
            let (boundary, rulings) = reconstructed(&mut m, b);
            let east_rim = m.edge(rulings[0]).unwrap().end();
            for contact in contacts {
                assert_eq!(
                    m.vertex(contact).unwrap().point(),
                    m.vertex(east_rim).unwrap().point()
                );
            }
            assert_connected(&m, boundary, rulings);
            assert_vertex_links(&m, boundary, rulings);
            assert!(coincident_vertices(&m, boundary).unwrap().is_empty());
            let [shell]: [Shell; 1] = m.shells(boundary).unwrap().try_into().unwrap();
            let report = check(&m, boundary, Level::Full);
            assert_eq!(
                report.violations(),
                rulings.map(|edge| Violation::EdgeUses {
                    shell: shell.id,
                    edge,
                    fault: EdgeUseFault::Count { coedges: 4 }
                }),
                "{report}"
            );
            assert!(report.unchecked().is_empty(), "{report}");
            let line = report.euler().unwrap();
            assert_eq!(
                [
                    line.vertices,
                    line.edges,
                    line.faces,
                    line.loops,
                    line.shells
                ],
                [36, 61, 29, 31, 1]
            );
            compare_exact_boundary(&m, boundary, expected);
        } else {
            let (out, p) = fuse(&mut m, a, b, CONTROL).unwrap();
            assert_full(&m, out);
            compare(&m, out, expected, true);
            let mut back = Model::default();
            let imported =
                body::read(&mut back, &body::write(&m, out, &p).unwrap(), CONTROL).unwrap();
            assert_full(&back, imported.body);
            compare(&back, imported.body, expected, true);
        }
    }
}
