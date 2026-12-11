use super::*;

#[test]
fn the_known_oracle_probe_requires_the_exact_record() {
    let dir = fixtures::corpus_root().join("boolean/differential-binary-cut-classification");
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let known = |fixture: &Fixture, expected: &Measured| {
        known_oracle_probe(fixture, &fixture.recipe, "default", expected)
    };
    let index = known(&fixture, expected).unwrap();
    let probe = &expected.probes[index];
    assert_eq!(probe.label, "m2-centre");
    assert_eq!(
        known_oracle_probe(&fixture, &fixture.recipe, "other", expected),
        None
    );

    let mut raw = serde_json::to_value(&fixture.recipe).unwrap();
    *raw.pointer_mut("/steps/0/plane/origin/0").unwrap() = serde_json::json!(-0.0);
    let other_recipe = serde_json::from_value(raw).unwrap();
    assert_eq!(fixture.recipe, other_recipe);
    assert_eq!(
        known_oracle_probe(&fixture, &other_recipe, "default", expected),
        None
    );

    let mut wrong = fixture.clone();
    wrong.expected.occt.push('1');
    assert_eq!(known(&wrong, expected), None);
    wrong.expected.occt.clone_from(&fixture.expected.occt);
    wrong.recipe_sha256.push('0');
    assert_eq!(known(&wrong, expected), None);
    wrong
        .expected
        .recipe_sha256
        .clone_from(&wrong.recipe_sha256);
    assert_eq!(known(&wrong, expected), None);

    let mut wrong = expected.clone();
    wrong.probes[index].label.push('x');
    assert_eq!(known(&fixture, &wrong), None);
    wrong.probes[index].clone_from(probe);
    wrong.probes[index].point[0] = probe.point[0].next_up();
    assert_eq!(known(&fixture, &wrong), None);
    wrong.probes[index].clone_from(probe);
    wrong.probes[index].class = Class::On;
    assert_eq!(known(&fixture, &wrong), None);

    let mut wrong = expected.clone();
    let control = wrong
        .probes
        .iter_mut()
        .find(|p| p.label == "o1-cap-inside")
        .unwrap();
    control.point[0] = control.point[0].next_up();
    assert_eq!(known(&fixture, &wrong), None);
    let mut wrong = expected.clone();
    wrong.probes[(index + 1) % expected.probes.len()].clone_from(probe);
    assert_eq!(known(&fixture, &wrong), None);
}
use crate::unmetered::primitive_box;

/// The recipe's `precision` is the model's, and an inconsistent one
/// is the fixture's own error rather than a panic.
#[test]
fn the_recipe_names_the_model_s_precision() {
    let metres = crate::fixtures::corpus_root().join("boolean/probe-through-hole-m");
    let metric = chain(&metres, "default").expect("the consumer's units");
    assert_eq!(metric.model.precision().default_tolerance, 1e-6);

    let millimetres = crate::fixtures::corpus_root().join("boolean/through-hole");
    let default = chain(&millimetres, "default").expect("the default units");
    assert_eq!(default.model.precision(), arris_math::Precision::DEFAULT);

    // A floor above the default tolerance is no precision at all, and
    // the runner says which fixture rather than unwrapping.
    let scratch =
        std::env::temp_dir().join(format!("arris-corpus-precision-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("a scratch directory");
    for file in ["fixture.json", "expected.json"] {
        std::fs::copy(millimetres.join(file), scratch.join(file)).expect("a copy");
    }
    let text = std::fs::read_to_string(scratch.join("fixture.json")).expect("the recipe");
    std::fs::write(
        scratch.join("fixture.json"),
        text.replace(
            "\"steps\"",
            "\"precision\": {\"min_tolerance\": 1.0}, \"steps\"",
        ),
    )
    .expect("the edited recipe");
    assert!(matches!(
        chain(&scratch, "default"),
        Err(CorpusError::Precision { .. })
    ));
    let _ = std::fs::remove_dir_all(&scratch);
}

/// A `step` operand reads only the file it hashes, names a solid the
/// file has, and carries the reader's refusal as its own.
#[test]
fn a_step_operand_is_the_solid_of_the_file_it_hashes() {
    let dir = crate::fixtures::corpus_root().join("boolean/step-operand-cut");
    let file = "operand.step";
    let bytes = std::fs::read(dir.join(file)).expect("the committed operand");
    let digest: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let probe = Tolerances::default().probe;
    let mut m = Model::default();
    let read = read_solid(&mut m, &dir, file, &digest, 22, None, probe)
        .unwrap_or_else(|_| panic!("#22 of {file}"));
    assert!(check(&m, read.body, Level::Full).is_ok());

    let fault = |r: Result<io_step::ReadBody, ReadFault>| match r {
        Ok(_) => panic!("read a solid it should not have"),
        Err(ReadFault::File(what)) => what,
        Err(ReadFault::Refused(r)) => format!("refused: {r}"),
    };
    let mut m = Model::default();
    let other = "0".repeat(64);
    let what = fault(read_solid(&mut m, &dir, file, &other, 22, None, probe));
    assert!(what.contains("not the recipe's"), "{what}");
    let what = fault(read_solid(&mut m, &dir, file, &digest, 23, None, probe));
    assert!(what.contains("has no solid #23"), "{what}");
    let what = fault(read_solid(
        &mut m,
        &dir,
        "absent.step",
        &digest,
        22,
        None,
        probe,
    ));
    assert!(what.contains("absent.step"), "{what}");

    // The same file with its context's length unit taken away: the
    // reader refuses the solid, and the operand is that refusal.
    let scratch =
        std::env::temp_dir().join(format!("arris-corpus-step-operand-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("a scratch directory");
    let text = String::from_utf8(bytes).expect("Arris writes ASCII");
    let unitless = text.replace(
        "GLOBAL_UNIT_ASSIGNED_CONTEXT((#10,",
        "GLOBAL_UNIT_ASSIGNED_CONTEXT((",
    );
    assert_ne!(unitless, text, "the operand declares a length unit");
    std::fs::write(scratch.join(file), &unitless).expect("the edited operand");
    let digest: String = Sha256::digest(unitless.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut m = Model::default();
    let what = fault(read_solid(&mut m, &scratch, file, &digest, 22, None, probe));
    assert!(what.starts_with("refused: "), "{what}");
    let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn one_recipe_in_two_directories_names_two_step_files() {
    // The corpus's own copy keeps the name the docs quote.
    let canonical = crate::fixtures::corpus_root().join("primitive/cylinder");
    assert_eq!(
        step_tag("primitive/cylinder", "default", &canonical),
        "primitive-cylinder-default"
    );
    // A scratch copy of the same recipe — what this module's own tests
    // build — does not, so the two never write one file while they run
    // at the same time.
    let scratch = Path::new("/tmp/arris-corpus-dump-diff-1");
    let other = Path::new("/tmp/arris-corpus-dump-diff-2");
    let a = step_tag("primitive/cylinder", "default", scratch);
    let b = step_tag("primitive/cylinder", "default", other);
    assert!(a.starts_with("primitive-cylinder-default-"), "{a}");
    assert_ne!(a, "primitive-cylinder-default");
    assert_ne!(a, b, "two scratch copies name two files");
    assert_eq!(a, step_tag("primitive/cylinder", "default", scratch));
}

#[test]
fn diff_names_the_lines_that_differ() {
    let d = diff("a\nb\nc\n", "a\nx\nc\nd\n");
    assert_eq!(
        d,
        "-    2 b\n+    2 x\n+    4 d\n(3 lines committed, 4 in this build)\n"
    );
    assert_eq!(diff("same\n", "same\n"), "");
}

#[test]
fn the_measure_stage_holds_the_box_to_the_oracle_and_names_what_differs() {
    let dir = fixtures::corpus_root().join("primitive/box");
    let fixture = fixtures::load(&dir).unwrap();
    let expected = fixture.expected.results["default"].clone();
    let tolerances = fixture.recipe.tolerances;
    let mut m = Model::default();
    let (body, _) = primitive_box(&mut m, Point3::origin(), Point3::new(40.0, 30.0, 10.0))
        .expect("the box of the recipe");
    compare_mass(&m, body, &expected, "the oracle's", &tolerances).expect("the oracle's numbers");
    // Every quantity is actually compared: move each one just past
    // its tolerance and the stage says which.
    let mut wrong = expected.clone();
    wrong.volume = Some(expected.volume.unwrap() * (1.0 + 1e-6));
    assert!(
        compare_mass(&m, body, &wrong, "the oracle's", &tolerances)
            .unwrap_err()
            .starts_with("volume ")
    );
    let mut wrong = expected.clone();
    wrong.area = Some(expected.area.unwrap() * (1.0 + 1e-6));
    assert!(
        compare_mass(&m, body, &wrong, "the oracle's", &tolerances)
            .unwrap_err()
            .starts_with("area ")
    );
    let mut wrong = expected.clone();
    let mut centroid = expected.centroid.unwrap();
    centroid[1] += 1e-3;
    wrong.centroid = Some(centroid);
    assert!(
        compare_mass(&m, body, &wrong, "the oracle's", &tolerances)
            .unwrap_err()
            .starts_with("centroid ")
    );
    let mut wrong = expected.clone();
    let mut inertia = expected.inertia.unwrap();
    inertia[0][1] += inertia[2][2] * 1e-6;
    wrong.inertia = Some(inertia);
    assert!(
        compare_mass(&m, body, &wrong, "the oracle's", &tolerances)
            .unwrap_err()
            .starts_with("inertia[0][1] ")
    );
}

/// A chain of no steps at `variant`'s params: all [`measure_target`]
/// reads of one.
fn bare_chain(fixture: &Fixture, variant: &str) -> Chain {
    Chain {
        model: Model::default(),
        steps: BTreeMap::new(),
        profiles: BTreeMap::new(),
        result: fixture.recipe.result.clone(),
        params: fixture.recipe.params_of(variant).unwrap(),
        variant: variant.into(),
    }
}

/// Under `measure_differs` the stage is held to the recipe's closed
/// forms, every one of which it needs (ADR-0015); without it, to the
/// oracle's measurements.
#[test]
fn measure_differs_holds_the_stage_to_the_closed_forms() {
    let dir = fixtures::corpus_root().join("boolean/cross-cylinders-fuse");
    let mut fixture = fixtures::load(&dir).unwrap();
    let chain = bare_chain(&fixture, "default");
    let expected = fixture.expected.results["default"].clone();
    let (target, by) = measure_target(&fixture, &chain, &expected).unwrap();
    assert_eq!((target, by), (expected.clone(), "the oracle's"));

    fixture.recipe.analytic.measure_differs = Some("a test".into());
    let Err(CorpusError::Measure { what, .. }) = measure_target(&fixture, &chain, &expected) else {
        panic!("a closed form missing is an error");
    };
    assert_eq!(what, "analytic.measure_differs needs analytic.inertia");

    let row = |r: [&str; 3]| r.map(|x| Num::Expr(x.into()));
    fixture.recipe.analytic.inertia = Some([
        row(["2", "0", "0"]),
        row(["0", "3", "0"]),
        row(["0", "0", "R + 3"]),
    ]);
    let (target, by) = measure_target(&fixture, &chain, &expected).unwrap();
    assert_eq!(by, "the closed form's");
    let volume = 2.0 * std::f64::consts::PI * 6.0 - 16.0 / 3.0;
    assert!((target.volume.unwrap() - volume).abs() < 1e-12);
    assert_eq!(target.centroid, Some([0.0; 3]));
    assert_eq!(target.inertia.unwrap()[2][2], 4.0);
    // What the oracle says of everything else is kept.
    assert_eq!(target.counts, expected.counts);
    assert_eq!(target.probes, expected.probes);
}

/// Under `measure_differs` a second oracle's record, where the fixture
/// carries one, is what the stage is held to, for the chain's variant
/// (ADR-0073): its four numbers, the oracle's everything else.
#[test]
fn measure_differs_holds_the_stage_to_a_second_oracle() {
    let dir = fixtures::corpus_root().join("boolean/cross-cylinders-fuse");
    let mut fixture = fixtures::load(&dir).unwrap();
    let chain = bare_chain(&fixture, "default");
    let expected = fixture.expected.results["default"].clone();
    let held = fixtures::SecondMeasured {
        source: "1.0".into(),
        run: "abc1234".into(),
        accuracy: 1.0,
        scale: 1.0,
        volume: 2.0,
        area: 3.0,
        centroid: [0.5, 0.0, 0.0],
        inertia: [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]],
        operand: None,
    };
    fixture.second_oracle = Some(fixtures::SecondOracle {
        recipe_sha256: fixture.recipe_sha256.clone(),
        results: BTreeMap::from([("default".to_string(), held.clone())]),
    });
    // Without the claim the record holds nothing.
    let (target, by) = measure_target(&fixture, &chain, &expected).unwrap();
    assert_eq!((target, by), (expected.clone(), "the oracle's"));

    fixture.recipe.analytic.measure_differs = Some("a test".into());
    let (target, by) = measure_target(&fixture, &chain, &expected).unwrap();
    assert_eq!(by, "the second oracle's");
    assert_eq!(target.volume, Some(held.volume));
    assert_eq!(target.area, Some(held.area));
    assert_eq!(target.centroid, Some(held.centroid));
    assert_eq!(target.inertia, Some(held.inertia));
    assert_eq!(target.counts, expected.counts);
    assert_eq!(target.probes, expected.probes);

    let mut other = chain;
    other.variant = "turned".into();
    let Err(CorpusError::Measure { what, .. }) = measure_target(&fixture, &other, &expected) else {
        panic!("a variant the record lacks is an error");
    };
    assert_eq!(
        what,
        "second_oracle.json has no result for variant \"turned\""
    );
}

/// A record of changes holds Arris's `result − operand` to the second
/// kernel's, each measured on its own bodies (ADR-0073 as amended): a
/// second kernel that reads the part 1e-3 larger in area still holds the
/// fillet's change, which an absolute record of the same run cannot, and
/// the change is held to a hundredth in area and a tenth in volume.
#[test]
fn a_record_of_changes_holds_the_result_minus_the_operand() {
    use std::f64::consts::PI;
    let dir = fixtures::corpus_root().join("blend/box-edge-fillet");
    let mut fixture = fixtures::load(&dir).unwrap();
    let chain = chain_of(&fixture, "default").unwrap();
    let expected = fixture.expected.results["default"].clone();
    fixture.recipe.analytic.measure_differs = Some("a test".into());
    // The fillet's closed-form change at r 0.2, on a part the second
    // kernel measures 1e-3 off in area and 2e-3 in volume.
    let r: f64 = 0.2;
    let (da, dv) = (
        -4.0 * r - 2.0 * (1.0 - PI / 4.0) * r * r + PI * r,
        -2.0 * (1.0 - PI / 4.0) * r * r,
    );
    let operand = fixtures::SecondOperand {
        volume: 8.002,
        area: 24.001,
        centroid: [1.0; 3],
        inertia: [
            [16.0 / 3.0, 0.0, 0.0],
            [0.0, 16.0 / 3.0, 0.0],
            [0.0, 0.0, 16.0 / 3.0],
        ],
    };
    let record =
        |area: f64, volume: f64, operand: Option<fixtures::SecondOperand>| fixtures::SecondOracle {
            recipe_sha256: fixture.recipe_sha256.clone(),
            results: BTreeMap::from([(
                "default".to_string(),
                fixtures::SecondMeasured {
                    source: "1.0".into(),
                    run: "abc1234".into(),
                    accuracy: 1.0,
                    scale: 1.0,
                    volume,
                    area,
                    centroid: [1.0; 3],
                    inertia: operand.as_ref().map_or([[0.0; 3]; 3], |o| o.inertia),
                    operand,
                },
            )]),
        };
    let held = |area: f64, volume: f64, operand: Option<fixtures::SecondOperand>| {
        let mut f = fixture.clone();
        f.second_oracle = Some(record(area, volume, operand));
        measure_stage(&f, &chain, &expected)
    };
    let (a, v) = (operand.area + da, operand.volume + dv);
    let target = held(a, v, Some(operand.clone())).expect("the change is the fillet's");
    assert_eq!(target.by, "the operand's plus the second oracle's change");
    assert!((target.measured.area.unwrap() - (24.0 + da)).abs() < 1e-12);
    assert_eq!(
        (target.measured.centroid, target.measured.inertia),
        (None, None)
    );
    // The same run's result alone carries its reading of the part.
    let Err(CorpusError::Measure { what, .. }) = held(a, v, None) else {
        panic!("an absolute record of a part read off holds the result off");
    };
    assert!(what.starts_with("volume "), "{what}");
    // A hundredth of the area's change, and a tenth of the volume's.
    assert!(held(a + 0.005 * da, v, Some(operand.clone())).is_ok());
    let Err(CorpusError::Measure { what, .. }) = held(a + 0.02 * da, v, Some(operand.clone()))
    else {
        panic!("a change 2% off in area is held");
    };
    assert!(what.starts_with("area "), "{what}");
    assert!(held(a, v + 0.05 * dv, Some(operand.clone())).is_ok());
    let Err(CorpusError::Measure { what, .. }) = held(a, v + 0.2 * dv, Some(operand.clone()))
    else {
        panic!("a change 20% off in volume is held");
    };
    assert!(what.starts_with("volume "), "{what}");
    // A result step of two operands has no one operand to change.
    let mut fuse =
        fixtures::load(&fixtures::corpus_root().join("boolean/cross-cylinders-fuse")).unwrap();
    let two = chain_of(&fuse, "default").unwrap();
    fuse.recipe.analytic.measure_differs = Some("a test".into());
    fuse.second_oracle = Some(fixtures::SecondOracle {
        recipe_sha256: fuse.recipe_sha256.clone(),
        ..record(a, v, Some(operand))
    });
    let expected = fuse.expected.results["default"].clone();
    let Err(CorpusError::Measure { what, .. }) = measure_target(&fuse, &two, &expected) else {
        panic!("a boolean's change has no one operand");
    };
    assert!(
        what.starts_with("a record of changes needs a result step of one operand"),
        "{what}"
    );
}

#[test]
fn dump_paths_and_blessing() {
    let dir = Path::new("x");
    assert_eq!(dump_path(dir, "default"), Path::new("x/dump.txt"));
    assert_eq!(dump_path(dir, "tighter"), Path::new("x/dump.tighter.txt"));
}
