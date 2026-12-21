use super::*;
use arris_check::{Level, check};
use arris_debug::unmetered::{extrude, fuse, primitive_cylinder};
use arris_geom::{Curve2, Profile, ProfileLoop, ProfileSegment};
use arris_io::body;
use arris_math::{Axis, Frame, Point2, Precision, Vec3};
use arris_topo::{BodyId, Provenance, entity};

fn cylinder(m: &mut Model, x: f64, z: f64, height: f64) -> Body {
    primitive_cylinder(m, Axis::z_at(Point3::new(x, 0., z)), 2., height)
        .unwrap()
        .0
}

fn unmetered_regions(m: &Model, body: Body) -> Result<Vec<TrimRegion>> {
    regions(m, body, &mut Meter::default())
}

fn verify_pairs(rows: &[TrimRegion]) {
    let uses: Vec<_> = rows.iter().flat_map(|r| &r.loops[0].uses).collect();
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
    let rows = unmetered_regions(&m, b).unwrap();
    verify_pairs(&rows);
    let seam = rows[1].loops[0].uses[1];
    assert_eq!(seam.opposite, rows[1].loops[0].uses[3].position);
    assert_eq!(seam.position.face, 1);
    assert!(matches!(
        rows[0].kind,
        TrimRegionKind::Disc { normal_z: -1, .. }
    ));
    assert!(matches!(
        rows[2].kind,
        TrimRegionKind::Disc { normal_z: 1, .. }
    ));
    assert!(matches!(
        unmetered_regions(&m, b.reversed()),
        Err(Error::Uncertified(_, TrimReason::Boundary))
    ));
    let absent = BodyId::new(999, 0);
    assert!(
        matches!(unmetered_regions(&m,Body::forward(absent)), Err(Error::Invalid(e)) if e == NotFound::new(absent))
    );
    let shell = rows[0].shell;
    let faces = m.shell(shell.id).unwrap().faces();
    let missing = faces[1..].to_vec();
    let partial = Shell::forward(m.raw().add_shell(entity::Shell::new(missing)));
    for shells in [vec![partial], vec![shell, shell]] {
        let invalid = Body::forward(m.raw().add_body(entity::Body::solid(shells)));
        assert!(matches!(
            unmetered_regions(&m, invalid),
            Err(Error::Uncertified(EntityId::Edge(_), TrimReason::Pairing))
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
    let rows = unmetered_regions(&m, b).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 4);
    for (cap, order, signed) in [(&rows[0], [1, 0], -1), (&rows[1], [0, 1], 1)] {
        assert_eq!(
            cap.loops[0]
                .uses
                .iter()
                .map(|u| u.position.coedge)
                .collect::<Vec<_>>(),
            order
        );
        for u in &cap.loops[0].uses {
            assert!(matches!(u.image,TrimImage::Arc{sweep,..} if sweep == signed));
        }
    }
    for (wall, start) in rows[2..].iter().zip([Vec2::x(), -Vec2::x()]) {
        assert_eq!(
            wall.kind,
            TrimRegionKind::Wall {
                axis: Point2::origin(),
                radius: 2.,
                low: 0.,
                high: 3.,
                start,
                sweep: 1,
                side: TrimWallSide::Outward,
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
    let rows = unmetered_regions(&m, disjoint).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 6);
    assert_ne!(rows[1].shell, rows[4].shell);
    let axial = fuse(&mut m, a, b).unwrap().0;
    let rows = unmetered_regions(&m, axial).unwrap();
    verify_pairs(&rows);
    assert_eq!(rows.len(), 4);
    assert!(matches!(
        rows[1].kind,
        TrimRegionKind::Wall {
            low: 0.,
            high: 1.,
            ..
        }
    ));
    assert!(matches!(
        rows[2].kind,
        TrimRegionKind::Wall {
            low: 1.,
            high: 3.,
            ..
        }
    ));
    assert_eq!(
        rows[1].loops[0].uses[2].opposite,
        rows[2].loops[0].uses[3].position
    );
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
        assert_uncertified_chart(&m, body, rim.edge());
    }
}

// An individually valid full rim translated by one period still has the
// same world endpoints, but no longer meets its generators in the chart.
#[test]
fn isolated_chart_translation_breaks_the_wall() {
    let mut m = Model::default();
    let b = cylinder(&mut m, 0., 0., 3.);
    let wall = unmetered_regions(&m, b).unwrap()[1].clone();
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
        matches!(boundary(&m,wall.shell,altered,wall.loops[0].uses[0].position, &mut Meter::default()), Err(Error::Uncertified(id,TrimReason::Boundary)) if id == altered.id.into())
    );
}

#[test]
fn perturbed_seam_with_unequal_tolerances() {
    let baseline = Precision::default();
    let mut m = Model::new(Precision {
        default_tolerance: baseline.default_tolerance * 4.,
        ..baseline
    })
    .unwrap();
    let b = cylinder(&mut m, 0., 0., 3.);
    let rows = unmetered_regions(&m, b).unwrap();
    let wall = &rows[1];
    let face = m.face(wall.face.id).unwrap().clone();
    let mut uses = face.loops()[0].coedges().to_vec();
    let seam = uses[1];
    let mut pcurve = m.curve2(seam.pcurve()).unwrap().clone();
    let Curve2::Line { origin, .. } = &mut pcurve else {
        panic!("expected seam pcurve");
    };
    origin.x = origin.x.next_up();
    uses[1] = entity::Coedge::new(seam.edge(), seam.orientation(), m.add_curve2(pcurve));
    let tolerance = face.tolerance() / 2.;
    let altered = Face::forward(m.raw().add_face(entity::Face::new(
        face.surface(),
        vec![entity::Loop::new(uses)],
        tolerance,
    )));
    let mut faces = m.shell(wall.shell.id).unwrap().faces().to_vec();
    faces[1] = altered;
    let shell = Shell::forward(m.raw().add_shell(entity::Shell::new(faces)));
    let b = Body::forward(m.raw().add_body(entity::Body::solid(vec![shell])));
    assert_uncertified_chart(&m, b, seam.edge());
}

fn assert_uncertified_chart(m: &Model, b: Body, edge: EdgeId) {
    let certify = |m: &Model, b, edge: Option<EdgeId>| {
        let report = check(m, b, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        let TrimEvidence::Uncertified { entity, reason } =
            world_trim_images(m, b, &Control::NONE).unwrap()
        else {
            panic!("expected an exact chart refusal");
        };
        assert_eq!(reason, TrimReason::Chart);
        if let Some(edge) = edge {
            assert_eq!(entity, edge.into());
        } else {
            assert!(matches!(entity, EntityId::Edge(_)));
        }
    };
    certify(m, b, Some(edge));
    let bytes = body::write(m, b, &Provenance::default()).unwrap();
    let mut fresh = Model::default();
    let imported = body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
    certify(&fresh, imported.body, None);
}
