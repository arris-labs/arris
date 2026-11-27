use arris_check::{Level, check};
use arris_debug::fixtures::{self, Step, geom::build_profile};
use arris_debug::unmetered::{extrude, planar_face, surface_properties};
use arris_geom::{Profile, ProfileError, ProfileLoop};
use arris_math::{Point2, Vec3};
use arris_ops::OpError;
use arris_topo::Model;

fn sketch(name: &str) -> Profile {
    let fixture = fixtures::load(&fixtures::corpus_root().join(name)).unwrap();
    let Step::Profile {
        name,
        plane,
        outer,
        holes,
    } = &fixture.recipe.steps[0]
    else {
        panic!("the first step defines the sketch");
    };
    build_profile(name, plane, outer, holes, &fixture.recipe.params).unwrap()
}

#[test]
fn sweep_notched_arc_orientation_builds_a_planar_face() {
    let profile = sketch("sweep/notched-arc-orientation");
    let mut model = Model::default();
    let (sheet, _) = planar_face(&mut model, &profile).unwrap();
    let report = check(&model, sheet, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let area = 25.0 * core::f64::consts::PI / 2.0 - 37.14;
    let (profile_area, _) = profile
        .area_and_centroid(model.precision().tolerance())
        .unwrap();
    assert!(arris_debug::testing::close(profile_area, area));
    assert!(arris_debug::testing::close(
        surface_properties(&model, sheet).unwrap().area,
        area
    ));
}

#[test]
fn sweep_notched_arc_hole_in_a_polygon_lobe_is_outside() {
    let mut profile = sketch("sweep/notched-arc-hole");
    // The entire circle is to the left of the return line x = 4.6.
    // The Open CASCADE probes record its centre and rightmost point outside.
    profile.holes = vec![ProfileLoop::Circle {
        center: Point2::new(4.4, 1.65),
        radius: 0.04,
    }];
    let mut model = Model::default();
    for result in [
        planar_face(&mut model, &profile),
        extrude(&mut model, &profile, Vec3::z(), 1.0),
    ] {
        match result {
            Err(OpError::Profile(e)) => assert_eq!(e, ProfileError::HoleOutside { hole: 1 }),
            other => panic!("{other:?}"),
        }
    }
}
