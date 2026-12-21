//! ADR-0152. Freeze the source occurrences before decoding their world intervals.
//! The two Gym angular programs have the same construction.

use arris_check::{Level, check};
use arris_debug::unmetered::{extrude, fuse, mass_properties, primitive_cylinder};
use arris_geom::{Profile, ProfileLoop, ProfileSegment};
use arris_io::body;
use arris_math::{Axis, Control, Frame, Point2, Point3, Vec3};
use arris_topo::{Body, Model, Orientation, Provenance};
use serde_json::Value;

#[derive(Clone, Copy, Debug)]
enum Case {
    Primitive,
    Reversed,
    Turned,
    Shifted,
    Short,
    Next,
    Extra,
    Angular,
    Axial,
}

impl Case {
    fn build(self, m: &mut Model) -> Body {
        let cylinder = |m: &mut Model, x, y, z, r, h| {
            primitive_cylinder(m, Axis::z_at(Point3::new(x, y, z)), r, h)
                .unwrap()
                .0
        };
        match self {
            Self::Primitive => cylinder(m, 0., 0., 0., 2., 3.),
            Self::Shifted => cylinder(m, 1., -2., 0., 2., 3.),
            Self::Short => cylinder(m, 0., 0., 0., 2., 2.),
            Self::Next => cylinder(m, 0., 0., 0., f64::from_bits(2_f64.to_bits() + 1), 3.),
            Self::Reversed => {
                primitive_cylinder(
                    m,
                    Axis::new(Point3::new(0., -0., 3.), -Vec3::z()).unwrap(),
                    2.,
                    3.,
                )
                .unwrap()
                .0
            }
            Self::Extra | Self::Axial => {
                let (a, b) = if matches!(self, Self::Extra) {
                    (
                        cylinder(m, 0., 0., 0., 2., 3.),
                        cylinder(m, 8., 0., 0., 1., 3.),
                    )
                } else {
                    (
                        cylinder(m, 0., 0., 0., 2., 1.),
                        cylinder(m, 0., 0., 1., 2., 2.),
                    )
                };
                fuse(m, a, b).unwrap().0
            }
            Self::Turned | Self::Angular => {
                let (plane, outer) = if matches!(self, Self::Turned) {
                    (
                        Frame::new(Point3::origin(), Vec3::z(), Vec3::y()).unwrap(),
                        ProfileLoop::Circle {
                            center: Point2::origin(),
                            radius: 2.,
                        },
                    )
                } else {
                    let start = Point2::new(2., 0.);
                    (
                        Frame::world(),
                        ProfileLoop::Path {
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
                        },
                    )
                };
                extrude(
                    m,
                    &Profile {
                        plane,
                        outer,
                        holes: vec![],
                    },
                    Vec3::z(),
                    3.,
                )
                .unwrap()
                .0
            }
        }
    }

    fn verify(self, m: &Model, b: Body, oracle: &Value) {
        let report = check(m, b, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{self:?}: {report}"
        );
        let key = match self {
            Self::Short => "short",
            Self::Shifted => "shift",
            Self::Next => "next",
            Self::Extra => "extra",
            Self::Primitive | Self::Reversed | Self::Turned | Self::Angular | Self::Axial => {
                "standard"
            }
        };
        let expected = &oracle[key];
        let mass = mass_properties(m, b).unwrap();
        let tol = m.precision().tolerance().linear;
        for (actual, target) in [
            (mass.volume, &expected["volume"]),
            (mass.area, &expected["area"]),
        ] {
            let target = target.as_f64().unwrap();
            assert!(
                (actual - target).abs() <= tol * target,
                "{self:?}: {actual} vs {target}"
            );
        }
        for i in 0..3 {
            assert!((mass.centroid[i] - expected["centroid"][i].as_f64().unwrap()).abs() <= tol);
        }
        assert_eq!(
            m.shells(b).unwrap().len() as u64,
            expected["counts"]["shells"].as_u64().unwrap()
        );

        // Signed one-based edge ranks in stored loop order. A seam occurs twice.
        let rows: &[&[i32]] = match self {
            Self::Turned => &[&[-1], &[2], &[1, 3, -2, -3]],
            Self::Angular => &[&[-2, -1], &[3, 4], &[1, 6, -3, -5], &[2, 5, -4, -6]],
            Self::Axial => &[&[-1], &[1, 2, -3, -2], &[5, -4, -5, 3], &[4]],
            Self::Extra => &[&[-1], &[1, 2, -3, -2], &[3], &[-4], &[4, 5, -6, -5], &[6]],
            Self::Primitive | Self::Reversed | Self::Shifted | Self::Short | Self::Next => {
                &[&[-1], &[1, 2, -3, -2], &[3]]
            }
        };
        let mut ids: Vec<_> = m.edges(b).unwrap().iter().map(|edge| edge.id).collect();
        ids.sort();
        let faces = m.faces(b).unwrap();
        assert_eq!(faces.len(), rows.len());
        for (face, row) in faces.iter().zip(rows) {
            let loops = m.face(face.id).unwrap().loops();
            assert_eq!(loops.len(), 1);
            let actual: Vec<_> = loops[0]
                .coedges()
                .iter()
                .map(|c| {
                    let rank = i32::try_from(ids.binary_search(&c.edge()).unwrap() + 1).unwrap();
                    if c.orientation() == face.orientation {
                        rank
                    } else {
                        -rank
                    }
                })
                .collect();
            assert_eq!(actual, *row, "{self:?}");
        }
        assert_eq!(b.orientation, Orientation::Forward);
    }
}

#[test]
fn native_occurrences_and_measures() {
    use Case::*;
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/query/cylinder-trim-images/measures.json"
    ))
    .unwrap();
    for case in [
        Primitive, Reversed, Turned, Shifted, Short, Next, Extra, Angular, Axial,
    ] {
        let mut m = Model::default();
        let b = case.build(&mut m);
        case.verify(&m, b, &oracle);
        let bytes = body::write(&m, b, &Provenance::default()).unwrap();
        let mut fresh = Model::default();
        let imported = body::read(&mut fresh, &bytes, &Control::NONE).unwrap();
        case.verify(&fresh, imported.body, &oracle);
    }
}
