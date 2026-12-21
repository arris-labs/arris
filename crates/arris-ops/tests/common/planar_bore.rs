use arris_debug::unmetered::{cut_many, extrude, primitive_box, primitive_cylinder};
use arris_geom::{Profile, ProfileLoop, ProfileSegment};
use arris_math::{Axis, Frame, Point2, Point3, Vec3};
use arris_topo::{Body, Model};

pub const CASES: [(&str, &[f64]); 6] = [
    ("arris-bore-cap-trim-center", &[4.001]),
    ("adjacent", &[f64::from_bits(4.001_f64.to_bits() + 1)]),
    ("plate-4001", &[-4.001, 4.001]),
    ("plate-4002", &[-4.002, 4.002]),
    ("plate-split-bore", &[-4.001, 4.001]),
    ("reverse", &[4.001, -4.001]),
];

pub fn blank(model: &mut Model) -> Body {
    primitive_box(
        model,
        Point3::new(-10., -10., -1.),
        Point3::new(10., 10., 1.),
    )
    .unwrap()
    .0
}

pub fn build(model: &mut Model, name: &str, centers: &[f64]) -> Body {
    let plate = blank(model);
    let tools: Vec<_> = centers
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let origin = Point3::new(x, 0., -2.);
            if i == 0 && name == "plate-split-bore" {
                let start = Point2::new(1., 0.);
                let profile = Profile {
                    plane: Frame::new(origin, Vec3::z(), Vec3::x()).unwrap(),
                    outer: ProfileLoop::Path {
                        start,
                        segments: vec![
                            ProfileSegment::ArcTo {
                                via: Point2::new(0., 1.),
                                to: Point2::new(-1., 0.),
                            },
                            ProfileSegment::ArcTo {
                                via: Point2::new(0., -1.),
                                to: start,
                            },
                        ],
                    },
                    holes: vec![],
                };
                extrude(model, &profile, Vec3::z(), 4.).unwrap().0
            } else {
                primitive_cylinder(model, Axis::z_at(origin), 1., 4.)
                    .unwrap()
                    .0
            }
        })
        .collect();
    cut_many(model, plate, &tools).unwrap().0
}
