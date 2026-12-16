//! Cancellation of the operations (ADR-0030): on every fixture of the
//! areas that end in an operation the steps an unbudgeted run takes are
//! the same with `parallel` on and off (one record,
//! `tests/cancel_counts.txt`, both builds are held to), a budget below
//! that count stops with `Interrupted` at exactly the budget and leaves
//! the model's bytes as they were, and a budget at the count gives the
//! unbudgeted body.
//!
//! The record names every fixture of those areas, a refusal as
//! `refused`, so a fixture added, moved or removed without a bless fails
//! the cheap name check in the pre-commit hook, not the slow count check
//! at a plan's retirement.

use std::sync::atomic::{AtomicU64, Ordering};

use arris_debug::fixtures;
use arris_debug::{corpus, dump, sample};
use arris_io::{body, native};
use arris_math::Point3;
use arris_ops::measure::mass_properties;
use arris_ops::{
    BlendReason, Control, InputReason, Interrupted, OpError, Reason, Stop, boolean, fuse,
    primitive_box,
};

fn stopped(e: OpError) -> Interrupted {
    match e {
        OpError::Interrupted(stop) => stop,
        other => panic!("expected Interrupted, got {other}"),
    }
}

/// The steps `f` takes under a poll that never stops it: the number of
/// times it was asked.
fn steps_of<T>(f: impl FnOnce(&Control<'_>) -> T) -> (T, u64) {
    let asked = AtomicU64::new(0);
    let poll = || {
        asked.fetch_add(1, Ordering::Relaxed);
        false
    };
    let out = f(&Control::poll(&poll));
    (out, asked.load(Ordering::Relaxed))
}

/// The budgets to try below `n`: the ends, the middle and a spread.
fn below(n: u64) -> Vec<u64> {
    let mut ks: Vec<u64> = [0, 1, n / 4, n / 2, 3 * n / 4, n.saturating_sub(1)]
        .into_iter()
        .filter(|&k| k < n)
        .collect();
    ks.sort_unstable();
    ks.dedup();
    ks
}

fn record_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cancel_counts.txt")
}

/// The areas whose fixtures end in an operation on a model, each
/// fixture's result step run under a budget.
const AREAS: [&str; 8] = [
    "boolean",
    "sweep",
    "blend",
    "build",
    "provenance",
    "transform",
    "primitive",
    "split",
];

/// The record's word for a fixture with no default run or one that
/// refuses by design: it has no count, only its name.
const REFUSED: &str = "refused";

/// The fixtures of [`AREAS`], `area/name`, sorted as the record is.
fn fixture_names() -> Vec<String> {
    let mut names = Vec::new();
    for area in AREAS {
        let root = fixtures::corpus_root().join(area);
        let mut dirs: Vec<_> = std::fs::read_dir(&root)
            .expect("the fixture area")
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("fixture.json").is_file())
            .collect();
        dirs.sort();
        names.extend(
            dirs.iter()
                .map(|d| format!("{area}/{}", d.file_name().unwrap().to_string_lossy())),
        );
    }
    names
}

#[test]
fn the_record_names_every_fixture_of_the_areas() {
    let record = std::fs::read_to_string(record_path()).expect("the record is committed");
    let recorded: Vec<&str> = record
        .lines()
        .map(|l| l.split_once(": ").map_or(l, |(name, _)| name))
        .collect();
    let names = fixture_names();
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| !recorded.contains(&n.as_str()))
        .collect();
    let stale: Vec<&&str> = recorded
        .iter()
        .filter(|r| !names.iter().any(|n| n == **r))
        .collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "the step-count record is out of date (fixtures without a line: {missing:?}; \
         lines without a fixture: {stale:?}); bless it with {}=1 cargo nextest run \
         -p arris-ops --test cancel -E 'test(a_budget_stops_every_operation)'",
        corpus::BLESS_VAR
    );
}

#[test]
fn a_budget_stops_every_operation_at_the_same_step_and_leaves_the_model_as_it_was() {
    let mut counts = String::new();
    let mut ran = 0;
    for area in AREAS {
        let root = fixtures::corpus_root().join(area);
        let mut dirs: Vec<_> = std::fs::read_dir(&root)
            .expect("the fixture area")
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("fixture.json").is_file())
            .collect();
        dirs.sort();
        let mut in_area = 0;
        for dir in dirs {
            let name = format!("{area}/{}", dir.file_name().unwrap().to_string_lossy());
            let Ok(inputs) = corpus::inputs(&dir, "default") else {
                counts.push_str(&format!("{name}: {REFUSED}\n"));
                continue;
            };
            let mut m = inputs.model.clone();
            let (whole, n) = steps_of(|c| inputs.run_result(&mut m, c));
            // A refusal by design is a fixture of its own.
            let Ok(whole) = whole else {
                counts.push_str(&format!("{name}: {REFUSED}\n"));
                continue;
            };
            let dumped = |m: &arris_topo::Model, made: &corpus::Made| -> Vec<String> {
                made.outputs
                    .iter()
                    .map(|&b| dump::dump_text(m, b).unwrap())
                    .collect()
            };
            let expected = dumped(&m, &whole);
            counts.push_str(&format!("{name}: {n}\n"));
            in_area += 1;

            let before = native::to_bytes(&inputs.model).unwrap();
            for k in below(n) {
                let mut m = inputs.model.clone();
                let stop = match inputs.run_result(&mut m, &Control::budget(k)) {
                    Err(corpus::CorpusError::Op { source, .. }) => stopped(source),
                    Err(other) => panic!("{name}: budget {k} of {n}: {other}"),
                    Ok(_) => panic!("{name}: budget {k} of {n} ran to the end"),
                };
                assert_eq!(
                    (stop.by, stop.steps),
                    (Stop::Budget, k),
                    "{name}: budget {k} of {n}"
                );
                assert_eq!(
                    native::to_bytes(&m).unwrap(),
                    before,
                    "{name}: budget {k} of {n} left the model changed"
                );
            }
            let mut m = inputs.model.clone();
            let made = inputs
                .run_result(&mut m, &Control::budget(n))
                .unwrap_or_else(|e| panic!("{name}: a budget of {n} steps, all it takes: {e}"));
            assert_eq!(
                dumped(&m, &made),
                expected,
                "{name}: a budget of {n} changed the result"
            );
        }
        assert!(in_area >= 2, "{area}: only {in_area} fixtures ran");
        ran += in_area;
    }
    assert!(ran > 100, "only {ran} fixtures ran");
    if corpus::blessing() {
        std::fs::write(record_path(), &counts).expect("the record is written");
        return;
    }
    let record = std::fs::read_to_string(record_path()).expect("the record is committed");
    assert_eq!(
        counts,
        record,
        "the step counts moved (they are the same with `parallel` on and off); bless with {}=1",
        corpus::BLESS_VAR
    );
}

#[test]
fn a_budget_interrupts_the_exposed_cylinder_bridge() {
    let dir =
        fixtures::corpus_root().join("regression/fuse-cylinder-bridge-over-tangent-pair-exposed");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let before = native::to_bytes(&inputs.model).unwrap();
    let mut m = inputs.model.clone();
    let (_, n) = steps_of(|c| inputs.run_result(&mut m, c));
    assert!(n >= 2, "exposed cylinder bridge: {n} steps");
    for k in below(n) {
        let mut m = inputs.model.clone();
        let Err(corpus::CorpusError::Op { source, .. }) =
            inputs.run_result(&mut m, &Control::budget(k))
        else {
            panic!("exposed cylinder bridge: budget {k} of {n}: expected interruption");
        };
        let stop = stopped(source);
        assert_eq!((stop.by, stop.steps), (Stop::Budget, k));
        assert_eq!(native::to_bytes(&m).unwrap(), before, "budget {k} of {n}");
    }
}

#[test]
fn split_side_dec11_fillet_interrupts_and_retries() {
    assert_split_side_interrupts_and_retries("blend/split-side-dec11-fillet-3-72", &[]);
}

#[test]
fn split_side_dec11_chamfer_interrupts_and_retries() {
    assert_split_side_interrupts_and_retries("blend/split-side-dec11-chamfer-0-96", &[]);
}

#[test]
fn split_side_dec11_seam_fillet_interrupts_and_retries() {
    assert_split_side_interrupts_and_retries("blend/split-side-dec11-fillet-2-12", &[]);
}

#[test]
fn split_side_dec05_mixed_seam_fillet_interrupts_and_retries() {
    assert_split_side_interrupts_and_retries("blend/split-side-dec05-0-135", &[]);
}

#[test]
fn split_side_dec05_nurbs_seam_fillet_interrupts_and_retries() {
    assert_split_side_interrupts_and_retries("blend/split-side-dec05-2-131", &[]);
}

#[test]
fn split_side_dec12_14_fillet_interrupts_and_retries() {
    for fixture in [
        "blend/split-side-dec12-1-17",
        "blend/split-side-dec13-2-35",
        "blend/split-side-dec13-0-91",
        "blend/split-side-dec13-1-110",
    ] {
        assert_split_side_interrupts_and_retries(fixture, &["nominal"]);
    }
    assert_split_side_interrupts_and_retries(
        "blend/split-side-dec14-1-52",
        &["default", "nominal"],
    );
}

fn assert_split_side_interrupts_and_retries(fixture: &str, refused_variants: &[&str]) {
    let dir = fixtures::corpus_root().join(fixture);
    let variants = fixtures::load(&dir).unwrap().recipe.variant_names();
    assert!(
        refused_variants
            .iter()
            .all(|variant| variants.iter().any(|name| name == variant))
    );
    for variant in variants {
        let label = format!("{fixture}/{variant}");
        let inputs = corpus::inputs(&dir, &variant).unwrap();
        let before = native::to_bytes(&inputs.model).unwrap();
        let mut baseline = inputs.model.clone();
        let (expected, total) = steps_of(|control| inputs.run_result(&mut baseline, control));
        if refused_variants.contains(&variant.as_str()) {
            assert!(
                matches!(&expected,
                    Err(corpus::CorpusError::Op {
                        source: OpError::Degenerate {
                            reason: Reason::Blend(BlendReason::TooLarge), entities,
                        }, ..
                    }) if entities.len() == 2
                ),
                "{label}: expected a named BlendTooLarge, got {expected:?}"
            );
            assert_eq!(native::to_bytes(&baseline).unwrap(), before, "{label}");
        } else {
            assert!(expected.is_ok(), "{label}: {expected:?}");
        }
        assert!(total > 2, "{label}");
        println!("{label}: {total} steps");

        let mut model = inputs.model.clone();
        for step in [total / 2, total - 1] {
            let asked = AtomicU64::new(0);
            let poll = || asked.fetch_add(1, Ordering::Relaxed) == step;
            for (control, cause) in [
                (Control::budget(step), Stop::Budget),
                (Control::poll(&poll), Stop::Poll),
            ] {
                let Err(corpus::CorpusError::Op { source, .. }) =
                    inputs.run_result(&mut model, &control)
                else {
                    panic!("{label}: expected {cause:?} interruption at {step} of {total}");
                };
                let stop = stopped(source);
                assert_eq!((stop.by, stop.steps), (cause, step), "{label}");
                assert_eq!(native::to_bytes(&model).unwrap(), before, "{label}");
            }
        }
        let repeated = inputs.run_result(&mut model, &Control::NONE);
        match (expected, repeated) {
            (Ok(expected), Ok(repeated)) => {
                assert_eq!(repeated.body, expected.body, "{label}");
                assert_eq!(repeated.provenance, expected.provenance, "{label}");
            }
            (
                Err(corpus::CorpusError::Op {
                    source: expected, ..
                }),
                Err(corpus::CorpusError::Op {
                    source: repeated, ..
                }),
            ) => assert_eq!(repeated, expected, "{label}"),
            (expected, repeated) => panic!("{label}: {expected:?} retried as {repeated:?}"),
        }
        assert_eq!(
            native::to_bytes(&model).unwrap(),
            native::to_bytes(&baseline).unwrap(),
            "{label}"
        );
    }
}

#[test]
fn sketch_contact_317_fuse_interrupts_and_retries() {
    let dir = fixtures::corpus_root().join("regression/cad-recode-sketch-contact-317");
    for variant in ["default", "clearance", "overlap"] {
        let inputs = corpus::inputs(&dir, variant).unwrap();
        let (a, b) = inputs.operands().unwrap();
        let mut model = inputs.model;
        let before = native::to_bytes(&model).unwrap();
        let input_bytes = |model: &arris_topo::Model| {
            [a, b].map(|operand| body::write(model, operand, &Default::default()).unwrap())
        };
        let bodies_before = input_bytes(&model);

        let mut baseline = model.clone();
        let (expected, n) = steps_of(|c| fuse(&mut baseline, a, b, c));
        if variant == "default" {
            assert!(
                matches!(
                    expected,
                    Err(OpError::Degenerate {
                        reason: Reason::Input(InputReason::NonManifold),
                        ..
                    })
                ),
                "{expected:?}"
            );
            assert_eq!(native::to_bytes(&baseline).unwrap(), before);
        } else {
            assert!(expected.is_ok(), "{variant}: {expected:?}");
        }
        assert!(n >= 2, "{variant}: {n} steps");
        let late = n - 1;
        let asked = AtomicU64::new(0);
        let poll = || asked.fetch_add(1, Ordering::Relaxed) >= late;
        for (control, cause) in [
            (Control::budget(late), Stop::Budget),
            (Control::poll(&poll), Stop::Poll),
        ] {
            let stop = stopped(fuse(&mut model, a, b, &control).unwrap_err());
            assert_eq!(stop.by, cause, "{variant}");
            if cause == Stop::Budget || !cfg!(feature = "parallel") {
                assert_eq!(stop.steps, late, "{variant}: {cause:?}");
            }
            assert_eq!(input_bytes(&model), bodies_before, "{variant}: {cause:?}");
            assert_eq!(
                native::to_bytes(&model).unwrap(),
                before,
                "{variant}: {cause:?}"
            );
        }
        assert_eq!(
            fuse(&mut model, a, b, &Control::NONE),
            expected,
            "{variant}"
        );
        assert_eq!(
            native::to_bytes(&model).unwrap(),
            native::to_bytes(&baseline).unwrap(),
            "{variant}: retry"
        );
    }
}

#[test]
fn interferences_stops_at_its_budget() {
    let root = fixtures::corpus_root().join("boolean");
    for name in [
        "boss",
        "through-hole",
        "coaxial-cut",
        "cad-recode-edge-vertex-contact-167",
        "cad-recode-edge-vertex-contact-670",
    ] {
        let inputs = corpus::inputs(&root.join(name), "default").unwrap();
        let (a, b) = inputs.operands().unwrap();
        let m = &inputs.model;
        let (whole, n) = steps_of(|c| boolean::interferences(m, a, b, c));
        let whole = whole.unwrap();
        assert!(n >= 2, "{name}: {n} steps");
        let stop = stopped(boolean::interferences(m, a, b, &Control::budget(n / 2)).unwrap_err());
        assert_eq!((stop.by, stop.steps), (Stop::Budget, n / 2), "{name}");
        let again = boolean::interferences(m, a, b, &Control::budget(n)).unwrap();
        assert_eq!(
            again, whole,
            "{name}: a budget of {n} changed the pave model"
        );
    }
}

#[test]
fn a_poll_stops_an_operation_and_rolls_the_model_back() {
    let root = fixtures::corpus_root().join("boolean");
    for name in [
        "boss",
        "fuse-cylinder-bridge-over-tangent-pair",
        "fuse-cylinder-bridge-over-tangent-pair-reversed",
    ] {
        let inputs = corpus::inputs(&root.join(name), "default").unwrap();
        let before = native::to_bytes(&inputs.model).unwrap();
        let mut m = inputs.model.clone();
        let (whole, n) = steps_of(|c| inputs.run_result(&mut m, c));
        whole.unwrap();
        for k in below(n) {
            let mut m = inputs.model.clone();
            let asked = AtomicU64::new(0);
            let poll = || asked.fetch_add(1, Ordering::Relaxed) >= k;
            let Err(corpus::CorpusError::Op { source, .. }) =
                inputs.run_result(&mut m, &Control::poll(&poll))
            else {
                panic!("{name}: poll at {k} of {n}: not an interrupt");
            };
            let stop = stopped(source);
            assert_eq!(stop.by, Stop::Poll, "{name}");
            // Where a poll lands is the schedule's under `parallel`; the
            // sequential build asks one question per step.
            if !cfg!(feature = "parallel") {
                assert_eq!(stop.steps, k, "{name}: poll at question {}", k + 1);
            }
            assert_eq!(
                native::to_bytes(&m).unwrap(),
                before,
                "{name}: poll at {k} of {n}"
            );
        }
    }
}

#[test]
fn mass_properties_stops_at_its_budget_or_poll() {
    let mut m = arris_topo::Model::default();
    let (body, _) = primitive_box(&mut m, [0.0; 3], [3.0, 2.0, 1.0], &Control::NONE).unwrap();
    let nurbs = sample::cuboid_nurbs(&mut m, Point3::origin(), Point3::new(3.0, 2.0, 1.0)).unwrap();
    let (apart, _) = primitive_box(&mut m, [10.0; 3], [11.0; 3], &Control::NONE).unwrap();
    let (compound, _) = arris_ops::fuse_many(&mut m, &[body, apart], &Control::NONE).unwrap();
    let before = native::to_bytes(&m).unwrap();
    for body in [body, nurbs, compound] {
        let (whole, n) = steps_of(|c| mass_properties(&m, body, c));
        let whole = whole.unwrap();
        assert!(n >= 6, "{n} steps for the faces of a box");
        for k in below(n) {
            let stop = stopped(mass_properties(&m, body, &Control::budget(k)).unwrap_err());
            assert_eq!((stop.by, stop.steps), (Stop::Budget, k));
            let asked = AtomicU64::new(0);
            let poll = || asked.fetch_add(1, Ordering::Relaxed) == k;
            let stop = stopped(mass_properties(&m, body, &Control::poll(&poll)).unwrap_err());
            assert_eq!((stop.by, stop.steps), (Stop::Poll, k));
            assert_eq!(native::to_bytes(&m).unwrap(), before);
        }
        let again = mass_properties(&m, body, &Control::budget(n)).unwrap();
        assert_eq!(again, whole);
    }
}
