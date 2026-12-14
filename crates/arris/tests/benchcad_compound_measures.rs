//! Original BenchCAD STEP inputs, with an independent per-solid OCCT oracle
//! and closed forms for the chamfered plates and their controls.

#![cfg(feature = "serde")]

use std::{
    io::{Read, Write},
    path::Path,
};

use arris::{
    Control,
    check::{Level, check, lumps},
    io::{body, step},
    math::{Isometry, Matrix3, Point3, UnitVec3, Vec3, nalgebra::UnitQuaternion},
    ops::{
        fuse_many,
        measure::{MassProperties, mass_properties},
        primitive_box,
        query::interference_many,
        transform,
    },
    topo::{Body, Model, Provenance},
};
use arris_debug::{corpus::BLESS_VAR, dump::dump_text};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde::Deserialize;
use sha2::{Digest, Sha256};

// Gym ADR-0048's preservation and closed-form volume threshold.
const PRESERVATION_REL: f64 = 1e-12;

#[derive(Clone, Copy, Deserialize)]
struct Measures {
    volume: f64,
    area: f64,
    centroid: [f64; 3],
    first: [f64; 3],
    inertia: [[f64; 3]; 3],
}

impl Measures {
    fn posed(self, motion: &Isometry) -> Self {
        let centroid = motion.apply(Point3::from(self.centroid)).coords;
        let rotation = motion.rotation().to_rotation_matrix();
        let tensor = Matrix3::from_fn(|i, j| self.inertia[i][j]);
        let inertia = rotation.matrix() * tensor * rotation.matrix().transpose();
        Self {
            centroid: centroid.into(),
            first: (self.volume * centroid).into(),
            inertia: std::array::from_fn(|i| std::array::from_fn(|j| inertia[(i, j)])),
            ..self
        }
    }
}

#[derive(Deserialize)]
struct OracleSolid {
    #[serde(flatten)]
    measures: Measures,
    tolerance: f64,
    edge_length: f64,
    reach: f64,
    counts: Counts,
}

#[derive(Deserialize)]
struct Counts {
    solids: usize,
    shells: usize,
}

#[derive(Deserialize)]
struct Analytic {
    solids: Vec<Measures>,
    combined: Measures,
}

#[derive(Deserialize)]
struct Case {
    solids: Vec<OracleSolid>,
    combined: Measures,
    analytic: Option<Analytic>,
    archive_sha256: Option<String>,
    step_sha256: Option<String>,
}

#[derive(Clone, Copy)]
enum Input {
    Original(&'static str),
    Snapped,
    PlateAndBox,
}

impl Input {
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Original(name) => (name, name),
            Self::Snapped => ("hollow_tube_013566", "snapped"),
            Self::PlateAndBox => ("hollow_tube_013566", "plate_and_box"),
        }
    }
}

fn read(model: &mut Model, input: Input, directory: &Path, original: &Case) -> Vec<Body> {
    let (stem, _) = input.names();
    let archive = std::fs::read(directory.join(format!("{stem}_s20260505.step.gz"))).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&archive)),
        original.archive_sha256.as_deref().unwrap()
    );
    let mut text = String::new();
    GzDecoder::new(archive.as_slice())
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(text.as_bytes())),
        original.step_sha256.as_deref().unwrap()
    );
    if matches!(input, Input::Snapped) {
        assert_eq!(text.matches("-67.6300002").count(), 8);
        text = text.replace("-67.6300002", "-67.63");
    }

    let mut bodies: Vec<_> = step::read(model, &text, &Default::default(), &Control::NONE)
        .unwrap()
        .solids
        .into_iter()
        .map(|solid| solid.result.expect("STEP solid transfer").body)
        .collect();
    if matches!(input, Input::PlateAndBox) {
        assert_eq!(bodies.len(), 2);
        bodies.truncate(1);
        let (cube, _) = primitive_box(
            model,
            Point3::new(200.0, 200.0, 200.0),
            Point3::new(201.0, 201.0, 201.0),
            &Control::NONE,
        )
        .unwrap();
        bodies.push(cube);
    }
    bodies
}

fn checked_mass(model: &Model, body: Body, solids: usize, shells: usize) -> MassProperties {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    assert_eq!(lumps(model, body).unwrap().len(), solids, "material pieces");
    assert_eq!(model.shells(body).unwrap().len(), shells, "shells");
    mass_properties(model, body, &Control::NONE).expect("mass query")
}

fn check_dump(directory: &Path, variant: &str, model: &Model, body: Body) {
    let path = directory.join(format!("{variant}.dump.txt.gz"));
    let got = dump_text(model, body).unwrap();
    if std::env::var(BLESS_VAR).as_deref() == Ok("1") {
        let file = std::fs::File::create(path).unwrap();
        let mut archive = GzEncoder::new(file, Compression::default());
        archive.write_all(got.as_bytes()).unwrap();
        archive.finish().unwrap();
    } else {
        let mut expected = String::new();
        GzDecoder::new(std::fs::File::open(&path).unwrap())
            .read_to_string(&mut expected)
            .unwrap();
        assert!(
            got == expected,
            "{} differs from the checked compound's dump",
            path.display()
        );
    }
}

#[derive(Default)]
struct Allowance {
    volume: f64,
    area: f64,
    centroid: f64,
    first: f64,
    inertia: f64,
}

fn geometric_allowance(solids: &[OracleSolid], expected: Measures) -> Allowance {
    let centre = Vec3::from(expected.centroid);
    let mut bound = Allowance::default();
    for solid in solids {
        let local = Vec3::from(solid.measures.centroid);
        let local_reach = solid.reach;
        let reach = local_reach + (local - centre).norm();
        let layer = solid.measures.area * solid.tolerance;
        bound.volume += layer;
        bound.area += solid.edge_length * solid.tolerance;
        bound.centroid += layer * reach / expected.volume;
        bound.first += layer * (local_reach + local.norm());
        bound.inertia += layer * reach * reach;
    }
    bound
}

fn sum_components(components: &[MassProperties]) -> Measures {
    let volume = components.iter().map(|m| m.volume).sum();
    let area = components.iter().map(|m| m.area).sum();
    let first: Vec3 = components
        .iter()
        .map(|m| m.volume * m.centroid.coords)
        .sum();
    let centroid = Point3::from(first / volume);
    let inertia: Matrix3 = components.iter().map(|m| m.inertia_about(centroid)).sum();
    Measures {
        volume,
        area,
        centroid: centroid.coords.into(),
        first: first.into(),
        inertia: std::array::from_fn(|i| std::array::from_fn(|j| inertia[(i, j)])),
    }
}

// Report all measure failures together so a volume drift does not hide a
// first moment or readback failure.
#[derive(Default)]
struct Differences(Vec<String>);

impl Differences {
    fn check(&mut self, field: &str, actual: f64, expected: f64, tolerance: f64) {
        let error = (actual - expected).abs();
        if !actual.is_finite() || error > tolerance {
            self.0.push(format!(
                "{field}: {actual:.16e} vs {expected:.16e}, error {error:.6e} > {tolerance:.6e}"
            ));
        }
    }

    fn against(
        &mut self,
        subject: &str,
        actual: MassProperties,
        expected: Measures,
        bound: Allowance,
        exact_volume: bool,
    ) {
        let moment = actual.volume * actual.centroid.coords;
        let inertia_scale = expected
            .inertia
            .iter()
            .flatten()
            .map(|x| x.abs())
            .fold(1.0, f64::max);
        self.check(
            &format!("{subject} volume"),
            actual.volume,
            expected.volume,
            if exact_volume {
                PRESERVATION_REL * expected.volume
            } else {
                bound.volume
            },
        );
        self.check(
            &format!("{subject} area"),
            actual.area,
            expected.area,
            bound.area.max(PRESERVATION_REL * expected.area),
        );
        for i in 0..3 {
            let origin_floor = PRESERVATION_REL.max(PRESERVATION_REL * expected.centroid[i].abs());
            let first_floor = expected.volume * origin_floor
                + expected.centroid[i].abs() * PRESERVATION_REL * expected.volume;
            self.check(
                &format!("{subject} centroid[{i}]"),
                actual.centroid[i],
                expected.centroid[i],
                bound.centroid.max(origin_floor),
            );
            self.check(
                &format!("{subject} first[{i}]"),
                moment[i],
                expected.first[i],
                bound.first.max(first_floor),
            );
            for j in 0..3 {
                self.check(
                    &format!("{subject} inertia[{i}][{j}]"),
                    actual.inertia[(i, j)],
                    expected.inertia[i][j],
                    bound.inertia.max(PRESERVATION_REL * inertia_scale),
                );
            }
        }
    }
}

fn fixture_directory() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/query/benchcad-compound-measures")
}

fn cases(directory: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(directory.join("measures.json")).unwrap()).unwrap()
}

fn replay(input: Input) {
    let directory = fixture_directory();
    let report = cases(&directory);
    let (stem, variant) = input.names();
    let original = Case::deserialize(&report["cases"][stem]).unwrap();
    let reference = Case::deserialize(&report["cases"][variant]).unwrap();
    let mut model = Model::default();
    let bodies = read(&mut model, input, &directory, &original);
    assert_eq!(bodies.len(), reference.solids.len(), "STEP solid count");

    let mut differences = Differences::default();
    let mut parts = Vec::new();
    for (i, (&body, expected)) in bodies.iter().zip(&reference.solids).enumerate() {
        let part = checked_mass(&model, body, expected.counts.solids, expected.counts.shells);
        let solids = std::slice::from_ref(expected);
        differences.against(
            &format!("component {i} OCCT"),
            part,
            expected.measures,
            geometric_allowance(solids, expected.measures),
            false,
        );
        if let Some(analytic) = &reference.analytic {
            let form = analytic.solids[i];
            let allowance = if matches!(input, Input::PlateAndBox) && i == 1 {
                Allowance::default()
            } else {
                geometric_allowance(solids, form)
            };
            differences.against(
                &format!("component {i} closed form"),
                part,
                form,
                allowance,
                true,
            );
        }
        parts.push(part);
    }

    let clashes = interference_many(&model, &bodies, &Control::NONE).unwrap();
    assert!(clashes.is_empty(), "expected all pieces apart: {clashes:?}");
    let (combined, _) = fuse_many(&mut model, &bodies, &Control::NONE).unwrap();
    let solids = reference.solids.iter().map(|s| s.counts.solids).sum();
    let shells = reference.solids.iter().map(|s| s.counts.shells).sum();
    let live = checked_mass(&model, combined, solids, shells);
    let bytes = body::write(&model, combined, &Provenance::default()).unwrap();
    let mut fresh = Model::default();
    let readback = body::read(&mut fresh, &bytes, &Control::NONE).expect("native body read");
    let stored = checked_mass(&fresh, readback.body, solids, shells);
    let sum = sum_components(&parts);
    for (label, measured) in [("combined", live), ("native readback", stored)] {
        differences.against(
            &format!("{label} component sum"),
            measured,
            sum,
            Allowance::default(),
            true,
        );
        differences.against(
            &format!("{label} OCCT"),
            measured,
            reference.combined,
            geometric_allowance(&reference.solids, reference.combined),
            false,
        );
        if let Some(analytic) = &reference.analytic {
            let form = analytic.combined;
            differences.against(
                &format!("{label} closed form"),
                measured,
                form,
                geometric_allowance(&reference.solids, form),
                true,
            );
        }
    }
    assert!(
        differences.0.is_empty(),
        "{variant}\n{}",
        differences.0.join("\n")
    );
    check_dump(&directory, variant, &model, combined);
}

#[test]
fn regression_flat_link_preserves_component_measures() {
    replay(Input::Original("flat_link_009653"));
}

#[test]
fn regression_knob_preserves_component_measures() {
    replay(Input::Original("knob_008648"));
}

#[test]
fn regression_torus_link_preserves_component_measures() {
    replay(Input::Original("torus_link_017596"));
}

#[test]
fn regression_hollow_tube_preserves_measures_and_matches_closed_form() {
    replay(Input::Original("hollow_tube_013566"));
}

#[test]
fn regression_original_plate_and_box_match_closed_form() {
    replay(Input::PlateAndBox);
}

#[test]
fn snapped_plates_preserve_measures_and_match_closed_form() {
    replay(Input::Snapped);
}

#[test]
fn original_plates_measure_in_a_rigid_pose_and_reversed_component_order() {
    let directory = fixture_directory();
    let report = cases(&directory);
    let input = Input::Original("hollow_tube_013566");
    let original = Case::deserialize(&report["cases"][input.names().0]).unwrap();
    let mut model = Model::default();
    let bodies = read(&mut model, input, &directory, &original);
    let motion = Isometry::new(
        UnitQuaternion::from_axis_angle(&UnitVec3::new_normalize(Vec3::new(1.0, 3.0, -2.0)), 0.63),
        Vec3::new(260.0, -145.0, 73.0),
    );
    let analytic = original.analytic.unwrap();
    let mut differences = Differences::default();
    let mut bodies_and_parts = Vec::new();
    for (i, body) in bodies.into_iter().enumerate() {
        let (body, _) = transform(&mut model, body, &motion, &Control::NONE).unwrap();
        let part = checked_mass(&model, body, 1, 1);
        let form = analytic.solids[i];
        differences.against(
            &format!("posed plate {i}"),
            part,
            form.posed(&motion),
            geometric_allowance(&original.solids[i..=i], form),
            true,
        );
        bodies_and_parts.push((body, part));
    }
    bodies_and_parts.reverse();
    let (bodies, parts): (Vec<_>, Vec<_>) = bodies_and_parts.into_iter().unzip();
    let (compound, _) = fuse_many(&mut model, &bodies, &Control::NONE).unwrap();
    let measured = checked_mass(&model, compound, 2, 2);
    differences.against(
        "posed compound preservation",
        measured,
        sum_components(&parts),
        Allowance::default(),
        true,
    );
    differences.against(
        "posed compound closed form",
        measured,
        analytic.combined.posed(&motion),
        geometric_allowance(&original.solids, analytic.combined),
        true,
    );
    assert!(differences.0.is_empty(), "{}", differences.0.join("\n"));
}
