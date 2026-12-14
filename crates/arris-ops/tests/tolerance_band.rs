//! The tolerance band (ADR-0022): every
//! designed contact the corpus holds — flush planes, coincident and
//! coaxial cylinders, tangent walls, a tube circle, an edge on an edge —
//! in a random pose, one operand moved off it by a fraction of the
//! tolerance to sixteen tolerances, along the contact's normal, tilted,
//! or grown ([`prop::body::band_pair`]), and `fuse`, `common` and `cut`
//! run over each. The outcome per perturbation is the body the contact
//! itself gives (**flush**), another clean body (**generic**), a named
//! refusal, an `Internal` fault, checker-red or a panic, and the volume
//! is compared with the contact's own.
//!
//! Two tests assert. `the_band_is_held_where_it_holds` holds the cells
//! of the band that are held in every pose ([`HELD`]) to the flush body,
//! a generic body or a designed refusal, and the volume to its bound.
//! `the_band_at_the_fixtures_numbers` runs each contact unposed at its
//! fixture's own numbers and holds it to its record,
//! `tests/tolerance_band.txt`, one way: nothing held may be lost. The
//! record's failures are the band's residue, each a `regression/` fixture
//! and a line of `docs/BACKLOG.md`. `the_band_survey` records the whole
//! band and asserts nothing. The default seed at 256 cases across 32
//! shards gave 10 752 booleans off their contact after enabling shared
//! point contacts (ADR-0090).
//!
//! ```text
//! outcome          booleans   per step     failed   per contact    failed
//! flush                3853   ±16          10–11%   CoaxialBore        0%
//! generic              3471   ±4               18%   EdgeOnEdge         5%
//! designed refusal      699   ±2           21–49%   FlushBoxes        13%
//!   TangentContact      492   ±1½          29–62%   PinInBore         16%
//!   Empty               153   ±1           27–48%   TangentCylinders   17%
//!   NonManifold          54   ±½           13–18%   TangentHole        21%
//! failed               2729   ±¼           14–17%   FlushBoss          24%
//!                                                   TangentOutside    32%
//!                                                   CoaxialRod        51%
//!                                                   PipeElbow         70%
//!
//! failures by the plan step whose mechanism the fault's name points at
//! (`mechanism`), which is not a diagnosis:
//!   step 2    two points a tolerance apart, one vertex             69
//!   step 2/4  a section edge ending where nothing else does       438
//!   step 4    two curves crossing with no vertex, a seam crossed  309
//!   step 5    a fit off its branch                                111
//!   none      other faults and unsupported pairs                 1802
//!
//! volume past its bound: 12, all posed EdgeOnEdge fuses, at offsets
//! up to one tolerance or tilted by 16 tolerances.
//! ```
//!
//! The earlier step 9 survey recorded 3600 failures and 27 volumes past
//! their bound. The generator divides its draws by shard, so the counts
//! depend on the machine's available threads.
//!
//! At step 1 the same survey failed 4248: 157 under step 2's mechanism,
//! 1356 under 2/4, 459 under 4, 56 under 5 and 2284 none. Each failure's
//! distinct kind is a `regression/` fixture, at its contact fixture's own
//! numbers where it reproduces there and at the survey's where it does
//! not; the report prints every failure as the recipe it came from.

use arris_check::{Level, check, lumps};
use arris_debug::prop::body::{BAND_STEPS, BandContact, BandMotion, BandPair};
use arris_debug::testing::{REL, close};
use arris_debug::unmetered::mass_properties;
use arris_debug::unmetered::{common, cut, fuse};
use arris_debug::{dump, prop};
use arris_ops::{Fault, OpError};
use arris_topo::{Body, Model, Provenance};

use proptest::prop_assert;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

/// A boolean of two bodies: `fuse`, `common` or `cut`.
type Boolean = fn(&mut Model, Body, Body) -> Result<(Body, Provenance), OpError>;

/// The three booleans, by name.
const OPS: [(&str, Boolean); 3] = [("fuse", fuse), ("common", common), ("cut", cut)];

/// What one boolean of one perturbation gave.
#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    /// A body clean at `Full` with nothing unchecked: its counts and
    /// volume.
    Body { counts: String, volume: f64 },
    /// A typed refusal that is not a kernel fault: its variant and
    /// reason.
    Refused(String),
    /// `OpError::Internal`: the fault's kind.
    Internal(String),
    /// A body the checker rejects, or leaves undecided.
    CheckerRed(String),
    /// A panic: the checker rows its message names, else its first line.
    /// In a debug build a checker-red result panics inside the
    /// operation.
    Panic(String),
}

/// The first line of `s`, cut to `n` characters.
fn head(s: &str, n: usize) -> String {
    s.lines().next().unwrap_or("").chars().take(n).collect()
}

/// The fault's kind: its variant and the split fault's, no ids.
fn fault_kind(fault: &Fault) -> String {
    let text = format!("{fault:?}");
    let kind: String = text
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '(')
        .collect();
    match fault {
        Fault::Split(s) => format!(
            "Split({})",
            head(&format!("{s:?}"), 40).split(' ').next().unwrap_or("")
        ),
        // The band names the refusal, not its group: `Closure(EdgeUses {..})`
        // is `EdgeUses`, as it was before `BuildError` nested.
        Fault::Builder(b) => format!(
            "Builder({})",
            head(&format!("{b:?}"), 60)
                .trim_start_matches(|c: char| c != '(')
                .trim_start_matches('(')
                .split([' ', '{', '('])
                .next()
                .unwrap_or("")
        ),
        Fault::Geometry(g) => {
            let text = g.to_string();
            let words: String = text.chars().take_while(|c| !c.is_ascii_digit()).collect();
            format!(
                "Geometry({})",
                head(words.trim_end_matches(['t', '=', ' ']), 48)
            )
        }
        _ => kind.trim_end_matches('(').to_string(),
    }
}

/// `op(a, b)` classified.
fn outcome(m: &mut Model, op: Boolean, a: Body, b: Body) -> Outcome {
    let result = catch_unwind(AssertUnwindSafe(|| op(m, a, b)));
    let result = match result {
        Ok(r) => r,
        Err(payload) => {
            let text = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            return Outcome::Panic(checker_rows(&text).unwrap_or_else(|| head(&text, 90)));
        }
    };
    match result {
        Ok((body, _)) => {
            let report = check(m, body, Level::Full);
            if !report.is_ok() || !report.unchecked().is_empty() {
                let text = report.to_string();
                return Outcome::CheckerRed(checker_rows(&text).unwrap_or_else(|| head(&text, 90)));
            }
            let counts = dump::euler_line(m, body).unwrap_or_default();
            match mass_properties(m, body) {
                Ok(p) => Outcome::Body {
                    counts,
                    volume: p.volume,
                },
                Err(e) => Outcome::Internal(format!("measure: {}", head(&e.to_string(), 60))),
            }
        }
        Err(OpError::Internal(fault)) => Outcome::Internal(fault_kind(&fault)),
        Err(OpError::Degenerate { reason, .. }) => Outcome::Refused(reason.name().to_string()),
        Err(e @ OpError::Unsupported { .. }) => {
            // The two kinds, from "no closed form for +f7 (plane surface)
            // against +e3 (circle curve)".
            let text = e.to_string();
            let kinds: Vec<&str> = text
                .split('(')
                .skip(1)
                .filter_map(|k| k.split(')').next())
                .collect();
            Outcome::Refused(format!("Unsupported({})", kinds.join(" against ")))
        }
        Err(e) => {
            let text = format!("{e:?}");
            Outcome::Refused(text.split([' ', '{', '(']).next().unwrap_or("").to_string())
        }
    }
}

/// The rows of a checker report — `S5`, `L4`, … — its text holds, one
/// each, in order: what a checker-red result, or a debug build's panic
/// on one, is filed under.
fn checker_rows(text: &str) -> Option<String> {
    let mut rows: Vec<&str> = Vec::new();
    for line in text.lines() {
        let Some(code) = line.split_whitespace().next() else {
            continue;
        };
        let is_row = code.len() == 2
            && code.starts_with(|c: char| c.is_ascii_uppercase())
            && code.ends_with(|c: char| c.is_ascii_digit());
        if is_row && !rows.contains(&code) {
            rows.push(code);
        }
    }
    (!rows.is_empty()).then(|| rows.join(" "))
}

/// The plan step whose mechanism a failure's class is attributed to
/// (ADR-0022's mechanisms), by what the fault says
/// the pave model got wrong:
///
/// - **2**, two points a tolerance apart that should be one vertex: a
///   pave at an edge's end that is not its vertex, a piece of an edge
///   paved differently from the coincident boundary it lies along, an
///   edge whose ends a tolerance apart were given one vertex (E2);
/// - **2/4**, a section edge ending where nothing else does — a vertex
///   a tolerance from the one it should share, or a crossing of two
///   curves within a tolerance of each other that was never paved;
/// - **4**, two curves crossing, or a section crossing a seam, with no
///   vertex there: a block along an operand edge;
/// - **5**, a fitted section off its branch: a fit that will not come
///   within the tolerance, or S5 finding two fits apart;
/// - **6**, two splines of one section compared (NURBS against NURBS);
/// - **none** of steps 2 to 6: no verdict for two surfaces, a curve
///   and a surface or a point and a surface a hair off parallel or
///   tangent, a section called degenerate at a tangency, sliver faces
///   the polygons cannot resolve, the builder or the checker refusing
///   the result, shells that meet.
fn mechanism(class: &str) -> &'static str {
    let has = |k: &str| class.contains(k);
    if has("EmptySubEdge") || has("CommonBlock") || has("E2") {
        "2"
    } else if has("Dangling") {
        "2/4"
    } else if has("Turn") || has("INTERNAL Seam") {
        "4"
    } else if has("fit: the fit") || has("S5") {
        "5"
    } else if has("NURBS CURVE AGAINST NURBS CURVE") {
        "6"
    } else {
        "none"
    }
}

/// The class a perturbed outcome falls in, against the contact's own.
fn class(at: &Outcome, contact: &Outcome) -> String {
    match (at, contact) {
        (Outcome::Body { counts, .. }, Outcome::Body { counts: c, .. }) if counts == c => {
            "flush".into()
        }
        (Outcome::Body { .. }, _) => "generic".into(),
        (Outcome::Refused(r), Outcome::Refused(c)) if r == c => "flush".into(),
        // No closed form is not one of the designed refusals: a failure.
        (Outcome::Refused(r), _) if r.starts_with("Unsupported") => r.to_uppercase(),
        (Outcome::Refused(r), _) => format!("refused {r}"),
        (Outcome::Internal(k), _) => format!("INTERNAL {k}"),
        (Outcome::CheckerRed(k), _) => format!("CHECKER {k}"),
        (Outcome::Panic(k), _) => format!("PANIC {k}"),
    }
}

/// The contact's own volume of a boolean, from the three at offset zero:
/// the body's where it built, else by the identities from the operands'
/// and the common's — zero where the common is refused, the operands
/// sharing no material at a touch. None where the contact's own boolean,
/// or the common the identity needs, failed rather than refused.
fn contact_volume(name: &str, own: &[Outcome], va: f64, vb: f64) -> Option<f64> {
    let volume = |o: &Outcome| match o {
        Outcome::Body { volume, .. } => Some(*volume),
        Outcome::Refused(_) => Some(0.0),
        _ => None,
    };
    let at = OPS.iter().position(|(n, _)| *n == name)?;
    if let Outcome::Body { volume, .. } = own.get(at)? {
        return Some(*volume);
    }
    volume(own.get(at)?)?;
    let common_v = volume(own.get(1)?)?;
    Some(match name {
        "fuse" => va + vb - common_v,
        "common" => common_v,
        _ => va - common_v,
    })
}

/// One record of the survey.
#[derive(Debug, Clone)]
struct Record {
    contact: BandContact,
    motion: BandMotion,
    step: f64,
    op: &'static str,
    class: String,
    /// `|ΔV|` over the pair's bound at the step plus `REL·V`, where both
    /// the body and a contact volume exist.
    ratio: Option<f64>,
    pair: BandPair,
}

/// The records of one pair: the three booleans at offset zero, then at
/// every step of [`BAND_STEPS`], both signs.
fn survey(pair: &BandPair) -> Vec<Record> {
    let tol = Model::default().precision().default_tolerance;
    let at = |delta: f64| -> Option<(Vec<Outcome>, f64, f64)> {
        let mut outs = Vec::new();
        let mut volumes = (0.0, 0.0);
        for (_, op) in OPS {
            let mut m = Model::default();
            let (a, b) = match catch_unwind(AssertUnwindSafe(|| pair.build(&mut m, delta))) {
                Ok(Ok(ab)) => ab,
                _ => return None,
            };
            volumes = (
                mass_properties(&m, a).map(|p| p.volume).unwrap_or(f64::NAN),
                mass_properties(&m, b).map(|p| p.volume).unwrap_or(f64::NAN),
            );
            outs.push(outcome(&mut m, op, a, b));
        }
        Some((outs, volumes.0, volumes.1))
    };
    let mut records = Vec::new();
    let Some((own, va, vb)) = at(0.0) else {
        records.push(Record {
            contact: pair.contact,
            motion: pair.motion,
            step: 0.0,
            op: "build",
            class: "OPERANDS".into(),
            ratio: None,
            pair: *pair,
        });
        return records;
    };
    for ((name, _), o) in OPS.iter().zip(&own) {
        let class = match o {
            Outcome::Body { .. } => "body".to_string(),
            other => class(other, &Outcome::Refused(String::new())),
        };
        records.push(Record {
            contact: pair.contact,
            motion: pair.motion,
            step: 0.0,
            op: name,
            class,
            ratio: None,
            pair: *pair,
        });
    }
    for &s in &BAND_STEPS {
        for step in [-s, s] {
            let delta = step * tol;
            let Some((outs, va_d, vb_d)) = at(delta) else {
                records.push(Record {
                    contact: pair.contact,
                    motion: pair.motion,
                    step,
                    op: "build",
                    class: "OPERANDS".into(),
                    ratio: None,
                    pair: *pair,
                });
                continue;
            };
            for (((name, _), o), own_o) in OPS.iter().zip(&outs).zip(&own) {
                let ratio = match o {
                    Outcome::Body { volume, .. } => {
                        contact_volume(name, &own, va, vb).map(|expected| {
                            let bound = pair.volume_bound(delta)
                                + (va_d - va).abs()
                                + (vb_d - vb).abs()
                                + REL * va.max(vb);
                            (volume - expected).abs() / bound
                        })
                    }
                    _ => None,
                };
                records.push(Record {
                    contact: pair.contact,
                    motion: pair.motion,
                    step,
                    op: name,
                    class: class(o, own_o),
                    ratio,
                    pair: *pair,
                });
            }
        }
    }
    records
}

/// The survey: [`prop::cases`] pairs from [`prop::seed`], spread over the
/// machine's threads as shards, every record kept; printed as a histogram
/// per contact, motion and boolean, then every distinct failure with the
/// first pair that shows it.
#[test]
#[ignore = "the survey records the whole band, the part not yet held as well, and asserts nothing: run by hand (ADR-0022)"]
fn the_band_survey() {
    std::panic::set_hook(Box::new(|_| {}));
    let shards = std::thread::available_parallelism().map_or(8, |n| n.get() as u32);
    let base = prop::seed();
    let records = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for shard in 0..shards {
            let records = &records;
            scope.spawn(move || {
                let _ =
                    prop::try_check_shard(&base, shard, shards, prop::body::band_pair(), |pair| {
                        let found = survey(&pair);
                        records.lock().expect("no poisoned survey").extend(found);
                        Ok(())
                    });
            });
        }
    });
    let _ = std::panic::take_hook();
    let records = records.into_inner().expect("no poisoned survey");
    print!("{}", report(&records));
}

/// The survey as text.
fn report(records: &[Record]) -> String {
    use core::fmt::Write;
    let mut out = String::new();
    // Per contact, motion and boolean: each class and how many steps
    // gave it, the offset-zero outcome first.
    let mut rows: BTreeMap<(BandContact, BandMotion, &str), BTreeMap<String, usize>> =
        BTreeMap::new();
    let mut own: BTreeMap<(BandContact, &str), BTreeMap<String, usize>> = BTreeMap::new();
    let mut totals: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_step: BTreeMap<i64, BTreeMap<String, usize>> = BTreeMap::new();
    let mut failures: BTreeMap<String, (usize, &Record)> = BTreeMap::new();
    let mut jumps: Vec<&Record> = Vec::new();
    let mut pairs = 0usize;
    for r in records {
        if r.step == 0.0 {
            if r.op == "fuse" || r.op == "build" {
                pairs += 1;
            }
            *own.entry((r.contact, r.op))
                .or_default()
                .entry(r.class.clone())
                .or_default() += 1;
            if r.class != "body" && r.class.chars().next().is_some_and(char::is_uppercase) {
                let e = failures
                    .entry(format!("{:?} {} at 0: {}", r.contact, r.op, r.class))
                    .or_insert((0, r));
                e.0 += 1;
            }
            continue;
        }
        let key = coarse(&r.class);
        *rows
            .entry((r.contact, r.motion, r.op))
            .or_default()
            .entry(key.clone())
            .or_default() += 1;
        *totals.entry(key.clone()).or_default() += 1;
        *by_step
            .entry((r.step * 4.0) as i64)
            .or_default()
            .entry(key)
            .or_default() += 1;
        if r.class.chars().next().is_some_and(char::is_uppercase) {
            let e = failures
                .entry(format!(
                    "{:?} {} {:?}: {}",
                    r.contact, r.op, r.motion, r.class
                ))
                .or_insert((0, r));
            e.0 += 1;
            if r.step.abs() < e.1.step.abs() {
                e.1 = r;
            }
        }
        if r.ratio.is_some_and(|x| x > 1.0) {
            jumps.push(r);
        }
    }
    let _ = writeln!(
        out,
        "pairs: {pairs}, booleans off the contact: {}",
        totals.values().sum::<usize>()
    );
    let _ = writeln!(out, "\ntotals:");
    for (k, n) in &totals {
        let _ = writeln!(out, "  {n:6}  {k}");
    }
    let _ = writeln!(out, "\nat offset zero, per contact and boolean:");
    for ((c, op), classes) in &own {
        let _ = writeln!(out, "  {c:?} {op}: {}", line(classes));
    }
    let _ = writeln!(out, "\noff the contact, per contact, motion and boolean:");
    for ((c, mo, op), classes) in &rows {
        let _ = writeln!(out, "  {c:?} {mo:?} {op}: {}", line(classes));
    }
    let _ = writeln!(out, "\nper step (in tolerances):");
    for (s, classes) in &by_step {
        let _ = writeln!(out, "  {:+6.2}: {}", *s as f64 / 4.0, line(classes));
    }
    let mut by_mechanism: BTreeMap<&str, usize> = BTreeMap::new();
    for r in records {
        if r.class.chars().next().is_some_and(char::is_uppercase) {
            *by_mechanism.entry(mechanism(&r.class)).or_default() += 1;
        }
    }
    let _ = writeln!(out, "\nfailures by the plan step whose mechanism they are:");
    for (k, n) in &by_mechanism {
        let _ = writeln!(out, "  {n:6}  {k}");
    }
    let _ = writeln!(
        out,
        "\nfailures, each with its count, its step's mechanism and the pair at the smallest offset as a recipe:"
    );
    for (k, (n, r)) in &failures {
        let _ = writeln!(
            out,
            "  {n:5}  [{}] {k}  (offset {})\n{}",
            mechanism(k),
            r.step,
            recipe("", &r.pair, r.op, &[("default", r.motion, r.step)])
        );
    }
    jumps.sort_by(|a, b| {
        b.ratio
            .partial_cmp(&a.ratio)
            .unwrap_or(core::cmp::Ordering::Equal)
    });
    let _ = writeln!(out, "\nvolume past its bound: {}", jumps.len());
    for r in jumps.iter().take(12) {
        let _ = writeln!(
            out,
            "  {:.3e}×  {:?} {:?} {} step {}: {}\n{}",
            r.ratio.unwrap_or(0.0),
            r.contact,
            r.motion,
            r.op,
            r.step,
            r.class,
            recipe("", &r.pair, r.op, &[("default", r.motion, r.step)])
        );
    }
    out
}

/// A class without its detail, for the tables: a failure's kind is kept,
/// its message is not.
fn coarse(class: &str) -> String {
    if class.starts_with("CHECKER") || class.starts_with("PANIC") {
        class
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        class.to_string()
    }
}

/// `classes` as `name ×n, …`.
fn line(classes: &BTreeMap<String, usize>) -> String {
    classes
        .iter()
        .map(|(k, n)| format!("{k} ×{n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Each contact at its fixture's own numbers, unposed, under every motion
/// that moves it: where a failure of the survey is shrunk to.
fn fixture_pairs() -> Vec<BandPair> {
    use arris_debug::prop::body::BandSolid;
    use arris_math::{Axis, Isometry, Point3, Vec3};
    let p = Point3::new;
    let rod = |at: Point3, d: Vec3, radius: f64, height: f64| BandSolid::Rod {
        axis: Axis::new(at, d).expect("a unit axis"),
        radius,
        height,
    };
    let block = |min: Point3, max: Point3| BandSolid::Block { min, max };
    let (x, y, z) = (Vec3::x(), Vec3::y(), Vec3::z());
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let pi = core::f64::consts::PI;
    let all = [BandMotion::Offset, BandMotion::Tilt, BandMotion::Radius];
    let pair = |contact, fixed, moving, normal, pivot, hinge, lever, area, line, sweep| BandPair {
        contact,
        motion: BandMotion::Offset,
        fixed,
        moving,
        normal,
        pivot,
        hinge,
        lever,
        area,
        line,
        sweep,
        pose: Isometry::identity(),
    };
    let plate = block(p(0.0, 0.0, 0.0), p(40.0, 30.0, 10.0));
    let bases = [
        pair(
            BandContact::FlushBoxes,
            plate,
            block(p(40.0, 0.0, 0.0), p(80.0, 30.0, 10.0)),
            -x,
            p(40.0, 15.0, 5.0),
            y,
            10.0,
            300.0,
            None,
            0.0,
        ),
        pair(
            BandContact::FlushBoss,
            plate,
            rod(p(20.0, 15.0, 10.0), z, 4.0, 10.0),
            -z,
            p(20.0, 15.0, 10.0),
            x,
            8.0,
            16.0 * pi,
            None,
            0.0,
        ),
        pair(
            BandContact::PinInBore,
            rod(p(0.0, 0.0, 0.0), z, 2.0, 4.0),
            rod(p(0.0, 1.0, 1.0), z, 1.0, 2.0),
            y,
            p(0.0, 2.0, 2.0),
            x,
            2.0,
            0.0,
            Some((2.0, 2.0)),
            0.0,
        ),
        pair(
            BandContact::CoaxialRod,
            BandSolid::Tube {
                axis: Axis::z_at(p(0.0, 0.0, 0.0)),
                outer: 2.0,
                bore: 1.0,
                height: 2.0,
            },
            rod(p(0.0, 0.0, 0.0), z, 1.0, 2.0),
            x,
            p(0.0, 0.0, 1.0),
            y,
            2.0,
            4.0 * pi,
            None,
            0.0,
        ),
        pair(
            BandContact::CoaxialBore,
            rod(p(0.0, 0.0, 0.0), z, 2.0, 2.0),
            rod(p(0.0, 0.0, -1.0), z, 1.0, 4.0),
            x,
            p(0.0, 0.0, 1.0),
            y,
            2.0,
            0.0,
            None,
            0.0,
        ),
        pair(
            BandContact::TangentCylinders,
            rod(p(0.0, 0.0, 0.0), z, 1.0, 2.0),
            rod(p(0.0, 2.0, -1.0), z, 1.0, 4.0),
            -y,
            p(0.0, 1.0, 1.0),
            x,
            2.0,
            0.0,
            Some((2.0, 0.5)),
            0.0,
        ),
        pair(
            BandContact::TangentHole,
            plate,
            rod(p(3.0, 15.0, 4.0), z, 3.0, 12.0),
            -x,
            p(0.0, 15.0, 7.0),
            y,
            6.0,
            0.0,
            Some((6.0, 3.0)),
            // The bottom cap, 3 off the hinge, sweeps π·3²·3 per radian.
            27.0 * pi,
        ),
        pair(
            BandContact::TangentOutside,
            plate,
            rod(p(44.0, 15.0, -1.0), z, 4.0, 12.0),
            -x,
            p(40.0, 15.0, 5.0),
            y,
            10.0,
            0.0,
            Some((10.0, 4.0)),
            0.0,
        ),
        pair(
            BandContact::PipeElbow,
            BandSolid::Bend {
                major: 3.0,
                minor: 1.0,
            },
            rod(p(3.0, 0.0, 0.0), -y, 1.0, 4.0),
            y,
            p(3.0, 0.0, 0.0),
            z,
            2.0,
            pi,
            None,
            0.0,
        ),
        pair(
            BandContact::EdgeOnEdge,
            block(p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
            block(p(10.0, 10.0, 0.0), p(20.0, 20.0, 10.0)),
            Vec3::new(-s, -s, 0.0),
            p(10.0, 10.0, 5.0),
            Vec3::new(s, -s, 0.0),
            10.0,
            0.0,
            Some((10.0, 0.0)),
            0.0,
        ),
    ];
    let mut out = Vec::new();
    for base in bases {
        let grows = !matches!(
            base.contact,
            BandContact::FlushBoxes
                | BandContact::FlushBoss
                | BandContact::CoaxialBore
                | BandContact::EdgeOnEdge
        );
        for motion in all {
            if motion != BandMotion::Radius || grows {
                out.push(BandPair { motion, ..base });
            }
        }
    }
    out
}

/// The refusals a contact is designed to give, and so what a boolean off
/// it may give too: a touch the result cannot hold (`TangentContact`, a
/// shell touching itself, a section beside a singular point), a common
/// of what only touches (`Empty`, `ZeroThickness`), two vertices of one
/// operand one point (`Tolerance`).
const DESIGNED: [&str; 6] = [
    "TangentContact",
    "NonManifold",
    "BesideSingularity",
    "Empty",
    "ZeroThickness",
    "Tolerance",
];

/// Whether a class is held: a clean body at or off the contact, or a
/// designed refusal.
fn is_held(class: &str) -> bool {
    matches!(class, "body" | "flush" | "generic")
        || class
            .strip_prefix("refused ")
            .is_some_and(|r| DESIGNED.contains(&r))
}

/// Where the band is held, measured at `ARRIS_PROPTEST_CASES=1000` over
/// every contact, motion and boolean ([`the_band_survey`]): a bore off its
/// cylinder's axis, moved or turned, under all three booleans, and two
/// boxes moved across their shared edge, the first cut by the second —
/// their fuse leaves a sliver face of zero signed area at four
/// tolerances in (L4) and their common a body B1 refuses, material a
/// tolerance or two thick. Everything else in the band is the survey's
/// and `docs/BACKLOG.md`'s.
const HELD: [(BandContact, BandMotion, &[&str]); 3] = [
    (
        BandContact::CoaxialBore,
        BandMotion::Offset,
        &["fuse", "common", "cut"],
    ),
    (
        BandContact::CoaxialBore,
        BandMotion::Tilt,
        &["fuse", "common", "cut"],
    ),
    (BandContact::EdgeOnEdge, BandMotion::Offset, &["cut"]),
];

/// [`HELD`]'s cells, for [`prop::body::band_pair_of`].
static HELD_CELLS: [(BandContact, BandMotion); 3] = [
    (BandContact::CoaxialBore, BandMotion::Offset),
    (BandContact::CoaxialBore, BandMotion::Tilt),
    (BandContact::EdgeOnEdge, BandMotion::Offset),
];

arris_debug::prop_shards! {
    /// The band where it is held ([`HELD`]): a pair in a random pose, off
    /// its contact by every step of [`BAND_STEPS`] both ways, gives the
    /// flush body, another clean body at `Full` or a designed refusal
    /// under every boolean the cell holds — never a kernel fault, a body
    /// the checker refuses or a panic — and every body's volume is the
    /// contact's own within the contact's area, or its line's lens, times
    /// the offset, and what a tilt sweeps (`BandPair::volume_bound`).
    the_band_is_held_where_it_holds
        [shard_0 shard_1 shard_2 shard_3 shard_4 shard_5 shard_6 shard_7]
        (pair) = prop::body::band_pair_of(&HELD_CELLS) => {
            let ops = HELD
                .iter()
                .find(|(c, m, _)| *c == pair.contact && *m == pair.motion)
                .map_or(&[][..], |cell| cell.2);
            for r in survey(&pair).iter().filter(|r| r.step != 0.0 && ops.contains(&r.op)) {
                prop_assert!(
                    is_held(&r.class),
                    "{:?} {:?} {} at {} tolerances: {}",
                    r.contact, r.motion, r.op, r.step, r.class
                );
                prop_assert!(
                    r.ratio.is_none_or(|x| x <= 1.0),
                    "{:?} {:?} {} at {} tolerances: the volume {}× its bound",
                    r.contact, r.motion, r.op, r.step, r.ratio.unwrap_or(0.0)
                );
            }
            Ok(())
        }
}

/// The band at the fixtures' own numbers, a record per pair, boolean and
/// step, the contact's own first: `pair op step: class`.
fn at_the_fixtures_numbers() -> Vec<(String, Record)> {
    let pairs = fixture_pairs();
    let lines = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for (i, pair) in pairs.iter().enumerate() {
            let lines = &lines;
            scope.spawn(move || {
                let records = survey(pair);
                let mut rows = Vec::new();
                for op in ["fuse", "common", "cut"] {
                    for r in records.iter().filter(|r| r.op == op) {
                        let key = format!("{:?} {:?} {op} {:+}", pair.contact, pair.motion, r.step);
                        rows.push((key, r.clone()));
                    }
                }
                lines.lock().expect("no poisoned survey").insert(i, rows);
            });
        }
    });
    lines
        .into_inner()
        .expect("no poisoned survey")
        .into_values()
        .flatten()
        .collect()
}

/// Where [`the_band_at_the_fixtures_numbers`] keeps its record.
fn record_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/tolerance_band.txt")
}

/// The two exact curve touches in the band fuse to touching lumps
/// (ADR-0088). At zero perturbation all three motions give the same pair.
fn assert_curve_touch_fuses() {
    for pair in fixture_pairs().into_iter().filter(|pair| {
        pair.motion == BandMotion::Offset
            && matches!(
                pair.contact,
                BandContact::TangentCylinders | BandContact::TangentOutside
            )
    }) {
        let mut m = Model::default();
        let (a, b) = pair.build(&mut m, 0.0).expect("the band operands");
        let pa = mass_properties(&m, a).expect("the fixed operand measures");
        let pb = mass_properties(&m, b).expect("the moving operand measures");
        let (body, _) = fuse(&mut m, a, b).unwrap_or_else(|e| panic!("{:?}: {e}", pair.contact));
        let report = check(&m, body, Level::Full);
        assert!(
            report.is_ok() && report.unchecked().is_empty(),
            "{:?}: {report}",
            pair.contact
        );
        assert_eq!(lumps(&m, body).expect("the result's lumps").len(), 2);
        let p = mass_properties(&m, body).expect("the result measures");
        let volume = pa.volume + pb.volume;
        let area = pa.area + pb.area;
        assert!(
            close(p.volume, volume),
            "{:?}: volume {} vs {volume}",
            pair.contact,
            p.volume
        );
        assert!(
            close(p.area, area),
            "{:?}: area {} vs {area}",
            pair.contact,
            p.area
        );
    }
}

/// Each contact at its fixture's own numbers, unposed, under every motion
/// that moves it ([`fixture_pairs`]), off it by every step both ways —
/// where the survey's failures were shrunk to — held to its record,
/// `tests/tolerance_band.txt`, one way: an outcome the record holds (the
/// flush body, another clean body, a designed refusal) stays exactly
/// that, and every body's volume is within its bound, unposed so that the
/// measurement's own drift with the distance from the origin
/// (`docs/BACKLOG.md`) is not in it. A failure the record keeps may turn
/// into a held outcome; the test then says so, and `ARRIS_BLESS=1`
/// writes the record again. The record's failures are the band's
/// residue, each a `regression/` fixture and a line of `docs/BACKLOG.md`
/// (ADR-0022).
#[test]
fn the_band_at_the_fixtures_numbers() {
    assert_curve_touch_fuses();
    std::panic::set_hook(Box::new(|_| {}));
    let rows = at_the_fixtures_numbers();
    let _ = std::panic::take_hook();
    let text: String = rows
        .iter()
        .map(|(key, r)| format!("{key}: {}\n", r.class))
        .collect();
    if std::env::var_os(arris_debug::corpus::BLESS_VAR).is_some() {
        std::fs::write(record_path(), &text).expect("the record is written");
        return;
    }
    let record = std::fs::read_to_string(record_path()).expect("the record is committed");
    let recorded: BTreeMap<&str, &str> =
        record.lines().filter_map(|l| l.split_once(": ")).collect();
    let mut lost = Vec::new();
    let mut gained = Vec::new();
    for (key, r) in &rows {
        match recorded.get(key.as_str()) {
            Some(&was) if is_held(was) && was != r.class => {
                lost.push(format!("{key}: {was} → {}", r.class));
            }
            Some(&was) if !is_held(was) && is_held(&r.class) => {
                gained.push(format!("{key}: {was} → {}", r.class));
            }
            None => lost.push(format!("{key}: not in the record")),
            _ => {}
        }
        if r.ratio.is_some_and(|x| x > 1.0) {
            lost.push(format!(
                "{key}: the volume {}× its bound",
                r.ratio.unwrap_or(0.0)
            ));
        }
    }
    assert!(
        lost.is_empty(),
        "the band at the fixtures' numbers lost what it held:\n{}",
        lost.join("\n")
    );
    assert!(
        gained.is_empty(),
        "the band at the fixtures' numbers holds more than its record; bless it with {}=1:\n{}",
        arris_debug::corpus::BLESS_VAR,
        gained.join("\n")
    );
}

#[test]
fn an_edge_on_edge_fuse_keeps_the_box_measures_at_half_a_tolerance() {
    use arris_math::{Matrix3, Point3, RELATIVE_ROUNDING, Vec3};
    use std::f64::consts::FRAC_1_SQRT_2;

    let pair = fixture_pairs()
        .into_iter()
        .find(|pair| pair.contact == BandContact::EdgeOnEdge && pair.motion == BandMotion::Offset)
        .unwrap();
    let side = 10.0;
    let box_volume = side * side * side;
    for step in [-0.5, 0.5] {
        let mut m = Model::default();
        let delta = step * m.precision().default_tolerance;
        let inset = delta * FRAC_1_SQRT_2;
        let (a, b) = pair.build(&mut m, delta).unwrap();
        let (body, _) = fuse(&mut m, a, b).unwrap();
        let report = check(&m, body, Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
        let props = mass_properties(&m, body).unwrap();

        // The union and any overlap have the same centroid by symmetry,
        // halfway between the box centroids. The overlap is a square column.
        let offset = (side - inset) / 2.0;
        let d = Vec3::new(offset, offset, 0.0);
        let centre = Point3::new(side - inset / 2.0, side - inset / 2.0, side / 2.0);
        let overlap_width = inset.max(0.0);
        let overlap_area = overlap_width * overlap_width;
        let overlap_volume = side * overlap_area;
        let overlap_diagonal = Vec3::new(
            side * side + overlap_area,
            side * side + overlap_area,
            2.0 * overlap_area,
        );
        let identity = Matrix3::identity();
        let inertia = 2.0
            * box_volume
            * ((side * side / 6.0 + d.norm_squared()) * identity - d * d.transpose())
            - overlap_volume / 12.0 * Matrix3::from_diagonal(&overlap_diagonal);
        let volume = 2.0 * box_volume - overlap_volume;
        assert!(
            (props.volume - volume).abs() <= RELATIVE_ROUNDING * volume,
            "{step}: volume {} vs {volume}",
            props.volume
        );
        assert!(
            (props.centroid - centre).norm() <= RELATIVE_ROUNDING * centre.coords.norm(),
            "{step}: centroid {} vs {centre}",
            props.centroid
        );
        assert!(
            (props.inertia - inertia).norm() <= RELATIVE_ROUNDING * inertia.norm(),
            "{step}: inertia {} vs {inertia}",
            props.inertia
        );
    }
}

/// A number as the recipe grammar reads it.
fn num(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    format!("{x}")
}

/// A point or a vector as a recipe array.
fn arr(v: [f64; 3]) -> String {
    format!("[{}, {}, {}]", num(v[0]), num(v[1]), num(v[2]))
}

/// The recipe steps that build `solid` under the name `name`, its radius
/// grown by the parameter `g` where `grow`.
fn solid_steps(name: &str, solid: &arris_debug::prop::body::BandSolid, grow: bool) -> Vec<String> {
    use arris_debug::prop::body::BandSolid;
    let radius = |r: f64| {
        if grow {
            format!("\"{} + g\"", num(r))
        } else {
            num(r)
        }
    };
    let cylinder = |name: &str, base: [f64; 3], axis: [f64; 3], r: String, h: f64| {
        format!(
            "{{\"name\": \"{name}\", \"op\": \"cylinder\", \"base\": {}, \"axis\": {}, \"radius\": {r}, \"height\": {}}}",
            arr(base),
            arr(axis),
            num(h)
        )
    };
    let v = |p: arris_math::Point3| [p.x, p.y, p.z];
    match *solid {
        BandSolid::Block { min, max } => vec![format!(
            "{{\"name\": \"{name}\", \"op\": \"box\", \"min\": {}, \"max\": {}}}",
            arr(v(min)),
            arr(v(max))
        )],
        BandSolid::Rod {
            axis,
            radius: r,
            height,
        } => {
            let d = axis.direction.into_inner();
            vec![cylinder(
                name,
                v(axis.origin),
                [d.x, d.y, d.z],
                radius(r),
                height,
            )]
        }
        BandSolid::Tube {
            axis,
            outer,
            bore,
            height,
        } => {
            let d = axis.direction.into_inner();
            vec![
                cylinder(
                    &format!("{name}_wall"),
                    v(axis.origin),
                    [d.x, d.y, d.z],
                    num(outer),
                    height,
                ),
                cylinder(
                    &format!("{name}_bore"),
                    v(axis.at(-1.0)),
                    [d.x, d.y, d.z],
                    radius(bore),
                    height + 2.0,
                ),
                format!(
                    "{{\"name\": \"{name}\", \"op\": \"cut\", \"target\": \"{name}_wall\", \"tool\": \"{name}_bore\"}}"
                ),
            ]
        }
        BandSolid::Bend { major, minor } => vec![
            format!(
                "{{\"name\": \"{name}_disc\", \"op\": \"profile\", \"plane\": {{\"origin\": [0, 0, 0], \"x\": [1, 0, 0], \"y\": [0, 0, 1]}}, \"outer\": {{\"circle\": {{\"center\": [{}, 0], \"radius\": {}}}}}}}",
                num(major),
                radius(minor)
            ),
            format!(
                "{{\"name\": \"{name}\", \"op\": \"revolve\", \"profile\": \"{name}_disc\", \"axis\": {{\"origin\": [0, 0, 0], \"direction\": [0, 0, 1]}}, \"angle_deg\": 90}}"
            ),
        ],
    }
}

/// `pair` as a fixture recipe of `op`, one variant per `(name, motion,
/// step)` — the first the default — its offset `d`, tilt reach `t` and
/// radius growth `g` the parameters, the pose baked in: how a failure of
/// the survey becomes a `regression/` fixture.
fn recipe(
    description: &str,
    pair: &BandPair,
    op: &str,
    variants: &[(&str, BandMotion, f64)],
) -> String {
    let tol = Model::default().precision().default_tolerance;
    let params = |motion: BandMotion, step: f64| {
        let at = |m: BandMotion| num(if m == motion { step * tol } else { 0.0 });
        format!(
            "{{\"d\": {}, \"t\": {}, \"g\": {}}}",
            at(BandMotion::Offset),
            at(BandMotion::Tilt),
            at(BandMotion::Radius)
        )
    };
    let grows = variants.iter().any(|v| v.1 == BandMotion::Radius);
    let mut steps = solid_steps("a", &pair.fixed, false);
    steps.extend(solid_steps("b0", &pair.moving, grows));
    let (n, h, c) = (pair.normal, pair.hinge, pair.pivot);
    steps.push(format!(
        "{{\"name\": \"b\", \"op\": \"transform\", \"of\": \"b0\", \"rotate\": {{\"axis\": {}, \"origin\": {}, \"angle_deg\": \"degrees(2 * t / {})\"}}, \"translate\": [\"{} * d\", \"{} * d\", \"{} * d\"]}}",
        arr([h.x, h.y, h.z]),
        arr([c.x, c.y, c.z]),
        num(pair.lever),
        num(n.x),
        num(n.y),
        num(n.z)
    ));
    let (mut first, mut second) = ("a".to_string(), "b".to_string());
    if pair.pose != arris_math::Isometry::identity() {
        let q = pair.pose.rotation();
        let (axis, angle) = q
            .axis_angle()
            .map_or(([0.0, 0.0, 1.0], 0.0), |(a, t)| ([a.x, a.y, a.z], t));
        let tr = pair.pose.translation();
        for (from, to) in [("a", "a_posed"), ("b", "b_posed")] {
            steps.push(format!(
                "{{\"name\": \"{to}\", \"op\": \"transform\", \"of\": \"{from}\", \"rotate\": {{\"axis\": {}, \"angle_deg\": {}}}, \"translate\": {}}}",
                arr(axis),
                num(angle.to_degrees()),
                arr([tr.x, tr.y, tr.z])
            ));
        }
        (first, second) = ("a_posed".into(), "b_posed".into());
    }
    steps.push(match op {
        "cut" => format!("{{\"name\": \"result\", \"op\": \"cut\", \"target\": \"{first}\", \"tool\": \"{second}\"}}"),
        _ => format!("{{\"name\": \"result\", \"op\": \"{op}\", \"a\": \"{first}\", \"b\": \"{second}\"}}"),
    });
    let (default, rest) = variants.split_first().expect("a variant at least");
    let rest: Vec<String> = rest
        .iter()
        .map(|(name, motion, step)| format!("\"{name}\": {}", params(*motion, *step)))
        .collect();
    let variants = if rest.is_empty() {
        String::new()
    } else {
        format!("  \"variants\": {{\n    {}\n  }},\n", rest.join(",\n    "))
    };
    format!(
        "{{\n  \"description\": {:?},\n  \"params\": {},\n{variants}  \"steps\": [\n    {}\n  ],\n  \"result\": \"result\",\n  \"analytic\": {{}}\n}}\n",
        description,
        params(default.1, default.2),
        steps.join(",\n    ")
    )
}
