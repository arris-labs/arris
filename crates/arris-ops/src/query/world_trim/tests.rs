use super::*;
use arris_debug::unmetered::{extrude, fuse, primitive_cylinder};
use arris_geom::{Curve2, Profile, ProfileLoop, ProfileSegment};
use arris_math::{Axis, Frame, Point2, Vec3};
use arris_topo::{BodyId, entity};

fn cylinder(m: &mut Model, x: f64, z: f64, height: f64) -> Body {
    primitive_cylinder(m, Axis::z_at(Point3::new(x, 0., z)), 2., height)
        .unwrap()
        .0
}

fn verify_pairs(rows: &[TrimRegion]) {
    let uses: Vec<_> = rows.iter().flat_map(|r| &r.outer).collect();
    for u in &uses {
        let v = uses.iter().find(|v| v.position == u.opposite).unwrap();
        assert_ne!(u.position, v.position);
        assert_eq!(v.opposite, u.position);
        assert_eq!(u.edge, v.edge.reversed());
        assert_eq!(u.image, v.image.reversed());
    }
}

#[test]
fn primitive_seam_and_invalid_occurrences() {
    let mut m = Model::default();
    let b = cylinder(&mut m, 0., 0., 3.);
    let rows = regions(&m, b).unwrap();
    verify_pairs(&rows);
    let seam = rows[1].outer[1];
    assert_eq!(seam.opposite, rows[1].outer[3].position);
    assert_eq!(seam.position.face, 1);
    assert!(matches!(rows[0].region, Region::Disc { normal_z: -1, .. }));
    assert!(matches!(rows[2].region, Region::Disc { normal_z: 1, .. }));
    assert!(matches!(
        regions(&m, b.reversed()),
        Err(Error::Uncertified(_, Failure::Boundary))
    ));
    let absent = BodyId::new(999, 0);
    assert!(
        matches!(regions(&m,Body::forward(absent)), Err(Error::Invalid(e)) if e == NotFound::new(absent))
    );
    let shell = rows[0].shell;
    let faces = m.shell(shell.id).unwrap().faces();
    let missing = faces[1..].to_vec();
    let partial = Shell::forward(m.raw().add_shell(entity::Shell::new(missing)));
    for shells in [vec![partial], vec![shell, shell]] {
        let invalid = Body::forward(m.raw().add_body(entity::Body::solid(shells)));
        assert!(matches!(
            regions(&m, invalid),
            Err(Error::Uncertified(EntityId::Edge(_), Failure::Pairing))
        ));
    }
}

#[test]
fn angular_halves_and_reversed_cap_order() {
    let mut m = Model::default();
    let start = Point2::new(2., 0.);
    let outer = ProfileLoop::Path {
        start,
        segments: vec![
            ProfileSegment::ArcTo {
                via: Point2::new(0., 2.),
                to: Point2::new(-2., 0.),
            },
            ProfileSegment::ArcTo {
                via: Point2::new(0., -2.),
                to: start,
            },
        ],
    };
    let b = extrude(
        &mut m,
        &Profile {
            plane: Frame::world(),
            outer,
            holes: vec![],
        },
        Vec3::z(),
        3.,
    )
    .unwrap()
    .0;
    let rows = regions(&m, b).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 4);
    for (cap, order, signed) in [(&rows[0], [1, 0], -1), (&rows[1], [0, 1], 1)] {
        assert_eq!(
            cap.outer
                .iter()
                .map(|u| u.position.coedge)
                .collect::<Vec<_>>(),
            order
        );
        for u in &cap.outer {
            assert!(matches!(u.image,Image::Arc{sweep,..} if sweep == signed));
        }
    }
    for (wall, start) in rows[2..].iter().zip([Vec2::x(), -Vec2::x()]) {
        assert_eq!(
            wall.region,
            Region::Wall {
                axis: Point2::origin(),
                radius: 2.,
                low: 0.,
                high: 3.,
                start,
                sweep: 1
            }
        );
    }
}

#[test]
fn axial_rim_and_multiple_shells() {
    let mut m = Model::default();
    let a = cylinder(&mut m, 0., 0., 1.);
    let b = cylinder(&mut m, 0., 1., 2.);
    let c = cylinder(&mut m, 8., 0., 3.);
    let disjoint = fuse(&mut m, a, c).unwrap().0;
    let rows = regions(&m, disjoint).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 6);
    assert_ne!(rows[1].shell, rows[4].shell);
    let axial = fuse(&mut m, a, b).unwrap().0;
    let rows = regions(&m, axial).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 4);
    assert!(matches!(
        rows[1].region,
        Region::Wall {
            low: 0.,
            high: 1.,
            ..
        }
    ));
    assert!(matches!(
        rows[2].region,
        Region::Wall {
            low: 1.,
            high: 3.,
            ..
        }
    ));
    assert_eq!(rows[1].outer[2].opposite, rows[2].outer[3].position);
    let face = m.face(rows[2].face.id).unwrap().clone();
    let mut uses = face.loops()[0].coedges().to_vec();
    let rim = uses[3];
    for offset in [f64::EPSILON, -f64::EPSILON] {
        let mut p = m.curve2(rim.pcurve()).unwrap().clone();
        let Curve2::Line { origin, .. } = &mut p else {
            panic!()
        };
        origin.y = offset;
        uses[3] = entity::Coedge::new(rim.edge(), rim.orientation(), m.add_curve2(p));
        let altered = Face::forward(m.raw().add_face(entity::Face::new(
            face.surface(),
            vec![entity::Loop::new(uses.clone())],
            face.tolerance(),
        )));
        let mut faces = m.shell(rows[2].shell.id).unwrap().faces().to_vec();
        faces[2] = altered;
        let shell = Shell::forward(m.raw().add_shell(entity::Shell::new(faces)));
        let body = Body::forward(m.raw().add_body(entity::Body::solid(vec![shell])));
        assert!(
            matches!(regions(&m,body), Err(Error::Uncertified(id, Failure::Chart)) if id == rim.edge().into())
        );
    }
}

// An individually valid full rim translated by one period still has the
// same world endpoints, but no longer meets its generators in the chart.
#[test]
fn isolated_chart_translation_breaks_the_wall() {
    let mut m = Model::default();
    let b = cylinder(&mut m, 0., 0., 3.);
    let wall = regions(&m, b).unwrap()[1].clone();
    let face = m.face(wall.face.id).unwrap().clone();
    let mut uses = face.loops()[0].coedges().to_vec();
    let rim = uses[0];
    let mut p = m.curve2(rim.pcurve()).unwrap().clone();
    let Curve2::Line { origin, .. } = &mut p else {
        panic!()
    };
    origin.x += core::f64::consts::TAU;
    uses[0] = entity::Coedge::new(rim.edge(), rim.orientation(), m.add_curve2(p));
    let altered = Face::forward(m.raw().add_face(entity::Face::new(
        face.surface(),
        vec![entity::Loop::new(uses)],
        face.tolerance(),
    )));
    assert!(
        matches!(boundary(&m,wall.shell,altered,wall.outer[0].position), Err(Error::Uncertified(id,Failure::Boundary)) if id == altered.id.into())
    );
}
