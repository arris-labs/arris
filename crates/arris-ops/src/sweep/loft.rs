//! `loft`: a solid through two or more placed profiles, its loft sections
//! (ADR-0065). The sections are matched into one compatible NURBS per loop
//! (`match_sections`); a **ruled** loft joins consecutive sections by a
//! degree-one surface in the direction between them, one face per matched
//! segment per span; a **smooth** one by one surface per matched segment
//! through every section (`interpolate_skin`), so its only rings are the
//! end sections'.
//!
//! Two neighbouring faces of a span end on the same *rail*, the straight
//! column of control points at their shared vertex, and two spans meet on
//! the section's own matched segment, the isoline both faces are built
//! from: nothing in a loft is fitted, so every pcurve of a side face is an
//! exact line in `(u, v)`, `u` the matched segment's own parameter and `v`
//! the span's, `[0, 1]`.

use arris_geom::{
    Curve, Curve2, GeomError, LoftError, LoftParameterError, MAX_SMOOTH_SECTIONS, MatchedSection,
    NurbsCurve, NurbsCurve2, NurbsSurface, Profile, Surface, interpolate_skin, match_sections,
    pcurve_on,
};
use arris_math::{Control, Interval, Meter, Point2, Tolerance, UnitVec3, Vec3};
use arris_topo::builder::FaceSpec;
use arris_topo::entity::EdgeGeometry;
use arris_topo::provenance::{PathPart, SweepPart};
use arris_topo::{Body, Model, Orientation, Provenance, Role};

use crate::error::{Fault, OpError, fault_of};

use super::loft_exact::{Kind, analytic_curve, exact_face, kind_of};
use super::skeleton::{
    Leg, Specs, all, finish_solid, present, rails, ring_edges, ring_vertices, side_cycle,
};
use super::{cap_face, side_face, side_orientation};

/// How a loft joins consecutive sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoftKind {
    /// Each span between consecutive sections is straight: a face of the
    /// span is ruled between the two sections' matched segments.
    Ruled,
    /// One surface through every section: per matched segment the
    /// polynomial of degree `n − 1` through the `n` sections' points at
    /// chord-length parameters ([`arris_geom::interpolate_skin`]), a
    /// closed loft counting its first section twice (ADR-0065 §7). Two
    /// sections are the ruled loft.
    Smooth,
}

/// The parameters of the sections along a smooth loft, `0` to `1`: each
/// span's share of the summed chord between consecutive sections' control
/// nets, every control point of every loop counted once, and the last
/// section back to the first when closed.
fn chord_parameters(matched: &[MatchedSection], closed: bool) -> Vec<f64> {
    let chord = |a: &MatchedSection, b: &MatchedSection| -> f64 {
        a.loops
            .iter()
            .zip(&b.loops)
            .flat_map(|(a, b)| {
                a.nurbs
                    .curve
                    .control_points()
                    .iter()
                    .zip(b.nurbs.curve.control_points())
            })
            .map(|(p, q)| (q - p).norm())
            .sum()
    };
    let mut chords: Vec<f64> = matched.windows(2).map(|w| chord(&w[0], &w[1])).collect();
    if let (true, Some(last), Some(first)) = (closed, matched.last(), matched.first()) {
        chords.push(chord(last, first));
    }
    let total: f64 = chords.iter().sum();
    let mut params = vec![0.0];
    let mut run = 0.0;
    for c in &chords {
        run += c;
        params.push(run / total);
    }
    if let Some(end) = params.last_mut() {
        *end = 1.0;
    }
    params
}

/// Infinity norm of the inverse Bernstein collocation matrix. Each column
/// consists of the Bernstein coefficients of one Lagrange cardinal polynomial.
fn parameter_amplification(params: &[f64]) -> f64 {
    let mut row_sums = [0.0; MAX_SMOOTH_SECTIONS];
    for (i, &t) in params.iter().enumerate() {
        let mut denominator = 1.0;
        let mut coefficients = [0.0; MAX_SMOOTH_SECTIONS];
        coefficients[0] = 1.0;
        let factors = params[..i].iter().chain(&params[i + 1..]);
        for (index, &other) in factors.enumerate() {
            denominator *= (t - other).abs();
            // Multiply by the linear factor (v - other). Its Bernstein
            // coefficients are [-other, 1 - other]. Signs alternate, so
            // the two terms in each product coefficient have the same sign.
            let degree = index + 1;
            coefficients[degree] = coefficients[degree - 1] * (1.0 - other);
            for k in (1..degree).rev() {
                let fraction = k as f64 / degree as f64;
                coefficients[k] = (1.0 - fraction) * other * coefficients[k]
                    + fraction * (1.0 - other) * coefficients[k - 1];
            }
            coefficients[0] *= other;
        }
        if denominator == 0.0 {
            return f64::INFINITY;
        }
        for (sum, coeff) in row_sums.iter_mut().zip(coefficients) {
            *sum += coeff / denominator;
        }
    }
    row_sums.into_iter().fold(0.0, f64::max)
}

/// Validate explicit parameters after checking the number of sections.
fn validate_parameters(params: &[f64], sections: usize) -> Result<(), LoftParameterError> {
    if params.len() != sections {
        return Err(LoftParameterError::Count {
            sections,
            parameters: params.len(),
        });
    }
    for (index, &value) in params.iter().enumerate() {
        if !value.is_finite() {
            return Err(LoftParameterError::NonFinite { index, value });
        }
    }
    for (index, expected) in [(0, 0.0), (sections - 1, 1.0)] {
        let value = params[index];
        if value != expected {
            return Err(LoftParameterError::Endpoint {
                index,
                expected,
                value,
            });
        }
    }
    let mut closest = (f64::INFINITY, 0);
    for (index, pair) in params.windows(2).enumerate() {
        let (first, second) = (pair[0], pair[1]);
        if first >= second {
            return Err(LoftParameterError::Order {
                index,
                first,
                second,
            });
        }
        let gap = second - first;
        if gap < closest.0 {
            closest = (gap, index);
        }
    }
    // The Bernstein matrix itself has infinity norm one. Reserve half the
    // floating-point precision against amplification of input rounding.
    let amplification = parameter_amplification(params);
    if amplification * amplification * f64::EPSILON > 1.0 {
        let (_, index) = closest;
        return Err(LoftParameterError::IllConditioned {
            index,
            first: params[index],
            second: params[index + 1],
        });
    }
    Ok(())
}

/// The ruled surface between two compatible segments, `u` the segments'
/// own parameter and `v` from `a` (`0`) to `b` (`1`).
fn ruled(a: &NurbsCurve, b: &NurbsCurve) -> Result<NurbsSurface, GeomError> {
    let points = a
        .control_points()
        .iter()
        .zip(b.control_points())
        .flat_map(|(p, q)| [*p, *q])
        .collect();
    let weights = a
        .weights()
        .iter()
        .zip(b.weights())
        .flat_map(|(w, x)| [*w, *x])
        .collect();
    NurbsSurface::new(
        [a.degree(), 1],
        [a.knots().to_vec(), vec![0.0, 0.0, 1.0, 1.0]],
        points,
        weights,
    )
}

/// The rail between control point `i` of the two segments: the degree-one
/// isoline of their ruled surface there, over `v` in `[0, 1]`.
fn rail(a: &NurbsCurve, b: &NurbsCurve, i: usize) -> Result<NurbsCurve, GeomError> {
    NurbsCurve::new(
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![a.control_points()[i], b.control_points()[i]],
        vec![a.weights()[i], b.weights()[i]],
    )
}

/// How far the loft moves the points of loop 0 between sections `from`
/// and `to`, on average, along `normal`: positive when the loft leaves
/// the section along its normal.
fn flow(a: &[NurbsCurve], b: &[NurbsCurve], normal: &arris_math::Vec3) -> f64 {
    let (mut sum, mut count) = (0.0, 0usize);
    for (a, b) in a.iter().zip(b) {
        for (p, q) in a.control_points().iter().zip(b.control_points()) {
            sum += (q - p).dot(normal);
            count += 1;
        }
    }
    sum / count.max(1) as f64
}

/// A loft through `sections`, one solid.
///
/// The sections are placed profiles taken where they stand; loop `k` of
/// every section goes with loop `k` of the others (the outer with the
/// outer, hole `i` with hole `i`), from each loop's start point, a section
/// with fewer segments cut by arc length ([`arris_geom::match_sections`]).
/// Each span between consecutive sections has a face per matched segment
/// per loop, ruled; a [`LoftKind::Smooth`] loft of three sections or
/// more is one span, a face per matched segment per loop through every
/// section, and has rings only at its ends. The ends are planar caps, the
/// first section's profile face and the last's. With `closed` the last
/// section joins the first through one more span (smooth: the one span
/// returns to the first section) and there are no caps: a hole in the
/// profile closes into a void of the one lump.
///
/// Entities are appended in one fixed order — vertices per section ring
/// per loop in walking order, edges (the rings' matched segments, then
/// each span's rails), faces (start cap, end cap, sides per span per loop
/// per segment) — so the ids are a function of the inputs alone; every
/// tolerance is `default_tolerance`. Provenance is one `Generated` per
/// entity from a [`Role::Loft`] naming the span (from section `k` to
/// `k + 1`) and the part of the sketch it came from: a side face is
/// `Side { loop_index, segment }` with `segment` the matched segment in
/// the loop's walk, a joint between spans `k − 1` and `k` is span `k`'s
/// `StartEdge`, and a `Rise` is the rail one vertex runs along.
///
/// Errors, the model untouched: [`OpError::Loft`] when the sections
/// cannot be matched (too few, unequal loop counts, an invalid profile, a
/// section equal to the one before it), naming the section, a smooth
/// loft has more than [`MAX_SMOOTH_SECTIONS`] (the first counted twice
/// when closed), or its surface through one matched segment cannot be
/// interpolated ([`LoftError::Smooth`]); [`OpError::Interrupted`] when `control` stops it.
///
/// ```
/// use arris_geom::{Profile, ProfileLoop, ProfileSegment};
/// use arris_math::{Frame, Point2, Point3, Vec3};
/// use arris_ops::{Control, LoftKind, loft};
/// use arris_topo::Model;
///
/// let square = |z: f64, h: f64| Profile {
///     plane: Frame::new(Point3::new(0.0, 0.0, z), Vec3::z(), Vec3::x()).unwrap(),
///     outer: ProfileLoop::Path {
///         start: Point2::new(h, h),
///         segments: vec![
///             ProfileSegment::LineTo(Point2::new(-h, h)),
///             ProfileSegment::LineTo(Point2::new(-h, -h)),
///             ProfileSegment::LineTo(Point2::new(h, -h)),
///             ProfileSegment::LineTo(Point2::new(h, h)),
///         ],
///     },
///     holes: vec![],
/// };
/// let mut m = Model::default();
/// let sections = [square(0.0, 2.0), square(3.0, 1.0)];
/// let (body, _) = loft(&mut m, &sections, LoftKind::Ruled, false, &Control::NONE).unwrap();
/// assert_eq!(m.faces(body).unwrap().len(), 6, "four sides and two caps");
/// ```
pub fn loft(
    m: &mut Model,
    sections: &[Profile],
    kind: LoftKind,
    closed: bool,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    loft_impl(m, sections, kind, closed, None, control)
}

/// An open smooth loft through 3 to 9 placed profiles at the supplied
/// section parameters, returning one solid and its provenance.
///
/// The parameters are the common `v` coordinates on all side surfaces.
/// Supply one finite value per section, strictly increasing from exactly
/// zero to exactly one. Section matching, caps and entity roles follow
/// [`loft`].
///
/// Returns [`OpError::Loft`] for an invalid section or section count, a
/// numerically unresolved skin, or an invalid list of section parameters
/// ([`LoftError::SectionParameters`]). [`OpError::Interrupted`] reports
/// when `control` stops the operation. On error the model is untouched.
///
/// ```
/// use arris_geom::{Profile, ProfileLoop};
/// use arris_math::{Frame, Point2, Point3, Vec3};
/// use arris_ops::{Control, loft_with_section_parameters};
/// use arris_topo::Model;
///
/// let disc = |z, radius| Profile {
///     plane: Frame::new(Point3::new(0.0, 0.0, z), Vec3::z(), Vec3::x()).unwrap(),
///     outer: ProfileLoop::Circle { center: Point2::origin(), radius },
///     holes: vec![],
/// };
/// let sections = [disc(0.0, 2.0), disc(1.0, 1.5), disc(3.0, 1.0)];
/// let parameters = [0.0, 0.3, 1.0];
/// let mut m = Model::default();
/// let (body, _) =
///     loft_with_section_parameters(&mut m, &sections, &parameters, &Control::NONE).unwrap();
/// assert_eq!(m.faces(body).unwrap().len(), 3, "one side and two caps");
/// ```
pub fn loft_with_section_parameters(
    m: &mut Model,
    sections: &[Profile],
    section_parameters: &[f64],
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    loft_impl(
        m,
        sections,
        LoftKind::Smooth,
        false,
        Some(section_parameters),
        control,
    )
}

fn loft_impl(
    m: &mut Model,
    sections: &[Profile],
    kind: LoftKind,
    closed: bool,
    section_parameters: Option<&[f64]>,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    let count = sections.len();
    if section_parameters.is_some() && count < 3 {
        return Err(LoftError::TooFewSections {
            given: count,
            needed: 3,
        }
        .into());
    }
    let smooth = match kind {
        LoftKind::Ruled => false,
        LoftKind::Smooth => count > 2,
    };
    let rows = count + usize::from(closed);
    if smooth && rows > MAX_SMOOTH_SECTIONS {
        return Err(LoftError::TooManySections {
            given: rows,
            max: MAX_SMOOTH_SECTIONS,
        }
        .into());
    }
    if let Some(params) = section_parameters {
        validate_parameters(params, count).map_err(LoftError::from)?;
    }
    let mut meter = Meter::new(control);
    let meter = &mut meter;
    let precision = m.precision();
    let tol = precision.tolerance();
    let tolerance = precision.default_tolerance;
    let matched = match_sections(sections, closed, tol)?;
    // The sections that carry a ring of edges: every one of a ruled loft,
    // the ends of a smooth one (only the first when it closes).
    let stations: Vec<usize> = match (smooth, closed) {
        (false, _) => (0..count).collect(),
        (true, false) => vec![0, count - 1],
        (true, true) => vec![0],
    };
    let rings = stations.len();
    let spans = if closed { rings } else { rings - 1 };
    let loop_count = matched[0].loops.len();
    let counts: Vec<usize> = matched[0]
        .loops
        .iter()
        .map(|l| l.nurbs.segments.len())
        .collect();

    // Which way the loft leaves each end section: the start cap faces
    // against the flow and the end cap with it.
    let loop_zero = |r: usize| -> &[NurbsCurve] { &matched[r].loops[0].nurbs.segments };
    let leaves_start = flow(
        loop_zero(0),
        loop_zero(1),
        &sections[0].plane.z().into_inner(),
    ) > 0.0;
    let leaves_end = flow(
        loop_zero(count - 2),
        loop_zero(count - 1),
        &sections[count - 1].plane.z().into_inner(),
    ) > 0.0;

    // What each matched segment is, and so which faces are known outright
    // (ADR-0065 §6).
    let kinds: Vec<Vec<Vec<Kind>>> = stations
        .iter()
        .map(|&r| {
            matched[r]
                .loops
                .iter()
                .map(|l| l.nurbs.segments.iter().map(|c| kind_of(c, tol)).collect())
                .collect()
        })
        .collect();
    let mut lofting = Lofting {
        sections,
        matched: &matched,
        stations: &stations,
        counts: &counts,
        kinds,
        exact: Vec::new(),
        skins: Vec::new(),
        smooth,
        closed,
        spans,
        rings,
        leaves_start,
        leaves_end,
        tol,
        tolerance,
    };
    lofting.exact = lofting.exact_faces();
    if smooth {
        lofting.skins = lofting.smooth_skins(meter, section_parameters)?;
    }

    m.transaction(|m| {
        let mut specs = Specs::default();

        let set = add_rings(m, &mut specs, meter, &lofting)?;
        if !closed {
            add_caps(m, &mut specs, meter, &lofting, &set)?;
        }
        let side_loop = add_sides(m, &mut specs, meter, &lofting, &set)?;

        // An open loft's caps join everything into one shell; a closed
        // one's sides close a shell per loop, the outer loop's the lump's
        // outer shell and each hole's a void of it.
        let shells = if closed {
            let key: Vec<Option<usize>> = side_loop.iter().copied().map(Some).collect();
            let order: Vec<usize> = (0..loop_count).collect();
            specs.shells(&key, &order, |li| {
                if li == 0 {
                    part(0, SweepPart::Shell)
                } else {
                    part(
                        0,
                        SweepPart::Cavity {
                            loop_index: li,
                            segment: 0,
                        },
                    )
                }
            })?
        } else {
            specs.one_shell(part(0, SweepPart::Shell))
        };
        finish_solid(m, tolerance, specs, shells, |p| part(0, p))
    })
}

fn part(span: usize, part: SweepPart) -> Role {
    Role::Loft(PathPart { span, part })
}

/// What the rings, caps and sides of one loft are built from.
struct Lofting<'a> {
    sections: &'a [Profile],
    matched: &'a [MatchedSection],
    /// The sections that carry a ring of edges.
    stations: &'a [usize],
    /// How many matched segments each loop has.
    counts: &'a [usize],
    /// What each station's matched segments are, by (ring, loop, segment).
    kinds: Vec<Vec<Vec<Kind>>>,
    /// Span `k`'s exact face on segment `j`, by (span, loop, segment).
    exact: Vec<Vec<Vec<Option<Surface>>>>,
    /// A smooth loft's one surface per matched segment, by (loop, segment).
    skins: Vec<Vec<NurbsSurface>>,
    smooth: bool,
    closed: bool,
    spans: usize,
    rings: usize,
    leaves_start: bool,
    leaves_end: bool,
    tol: Tolerance,
    tolerance: f64,
}

impl Lofting<'_> {
    /// The ring a span ends on.
    fn end_ring(&self, k: usize) -> usize {
        (k + 1) % self.rings
    }

    /// Matched segment `j` of loop `li` at ring `r`.
    fn segment(&self, r: usize, li: usize, j: usize) -> &NurbsCurve {
        &self.matched[self.stations[r]].loops[li].nurbs.segments[j]
    }

    /// The normal of the section ring `r` sits on.
    fn normal_of(&self, r: usize) -> Vec3 {
        self.sections[self.stations[r]].plane.z().into_inner()
    }

    /// A ring edge is the analytic line or circle only where every face it
    /// bounds is exact; beside a NURBS face it is the segment's own NURBS.
    fn ring_exact(&self, r: usize, li: usize, j: usize) -> bool {
        let before = if r == 0 {
            self.closed.then_some(self.spans - 1)
        } else {
            Some(r - 1)
        };
        let after = (r < self.spans).then_some(r);
        [before, after]
            .into_iter()
            .flatten()
            .all(|k| self.exact[k][li][j].is_some())
    }

    /// A rail is the straight line wherever a face it bounds is exact.
    fn rail_exact(&self, k: usize, li: usize, j: usize) -> bool {
        let n = self.counts[li];
        self.exact[k][li][j].is_some() || self.exact[k][li][(j + n - 1) % n].is_some()
    }

    /// The faces known outright, by (span, loop, segment); none of a
    /// smooth loft's.
    fn exact_faces(&self) -> Vec<Vec<Vec<Option<Surface>>>> {
        (0..self.spans)
            .map(|k| {
                self.counts
                    .iter()
                    .enumerate()
                    .map(|(li, &n)| {
                        (0..n)
                            .map(|j| {
                                if self.smooth {
                                    return None;
                                }
                                let end = self.end_ring(k);
                                exact_face(
                                    (self.segment(k, li, j), &self.kinds[k][li][j]),
                                    (self.segment(end, li, j), &self.kinds[end][li][j]),
                                    self.tol,
                                )
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect()
    }

    /// A smooth loft's one surface per matched segment, through every
    /// section at the given parameters, or at control-net chord parameters.
    fn smooth_skins(
        &self,
        meter: &mut Meter,
        section_parameters: Option<&[f64]>,
    ) -> Result<Vec<Vec<NurbsSurface>>, OpError> {
        let chord;
        let params = match section_parameters {
            Some(params) => params,
            None => {
                chord = chord_parameters(self.matched, self.closed);
                &chord
            }
        };
        self.counts
            .iter()
            .enumerate()
            .map(|(li, &n)| {
                (0..n)
                    .map(|j| {
                        meter.tick()?;
                        let column: Vec<NurbsCurve> = self
                            .matched
                            .iter()
                            .map(|s| s.loops[li].nurbs.segments[j].clone())
                            .collect();
                        interpolate_skin(&column, params, params.len() - 1, self.closed).map_err(
                            |source| {
                                OpError::Loft(LoftError::Smooth {
                                    loop_index: li,
                                    segment: j,
                                    source,
                                })
                            },
                        )
                    })
                    .collect::<Result<Vec<_>, OpError>>()
            })
            .collect()
    }
}

/// The edges of a loft's rings and rails with the curves the caps and
/// sides need pcurves of, by (ring or span, loop, segment).
struct RingSet {
    ring_edge: Vec<Vec<Vec<usize>>>,
    ring_curve: Vec<Vec<Vec<(Curve, Interval)>>>,
    rail_edge: Vec<Vec<Vec<usize>>>,
    rail_curve: Vec<Vec<Vec<(Curve, Interval)>>>,
}

/// The rings' vertices and edges, then each span's rails.
fn add_rings(
    m: &mut Model,
    specs: &mut Specs,
    meter: &mut Meter,
    b: &Lofting<'_>,
) -> Result<RingSet, OpError> {
    let counts = b.counts;
    let kinds = &b.kinds;
    let skins = &b.skins;
    let smooth = b.smooth;
    let closed = b.closed;
    let spans = b.spans;
    let rings = b.rings;
    let tolerance = b.tolerance;
    let last = b.spans - 1;
    let segment = |r: usize, li: usize, j: usize| b.segment(r, li, j);
    let end_ring = |k: usize| b.end_ring(k);
    let ring_exact = |r: usize, li: usize, j: usize| b.ring_exact(r, li, j);
    let rail_exact = |k: usize, li: usize, j: usize| b.rail_exact(k, li, j);
    // The rings' vertices, per section per loop in walking order.
    let mut ring_vertex: Vec<Vec<Vec<usize>>> = Vec::with_capacity(rings);
    for r in 0..rings {
        ring_vertex.push(all(ring_vertices(
            specs,
            counts,
            tolerance,
            |li, j| {
                meter.tick()?;
                let seg = segment(r, li, j);
                Ok(Some(seg.eval(seg.domain().lo()).point))
            },
            |li, vertex| {
                let loop_index = li;
                if closed || r < spans {
                    part(r, SweepPart::StartVertex { loop_index, vertex })
                } else {
                    part(last, SweepPart::EndVertex { loop_index, vertex })
                }
            },
        )?)?);
    }

    // The rings' edges: each section's matched segments, as the line or
    // circle they are where every face on them is exact.
    let mut ring_edge: Vec<Vec<Vec<usize>>> = Vec::with_capacity(rings);
    let mut ring_curve: Vec<Vec<Vec<(Curve, Interval)>>> = Vec::with_capacity(rings);
    for (r, ring_of) in ring_vertex.iter().enumerate() {
        let mut curves: Vec<Vec<(Curve, Interval)>> =
            counts.iter().map(|&n| Vec::with_capacity(n)).collect();
        let slots = all(ring_edges(specs, &present(ring_of), tolerance, |li, j| {
            meter.tick()?;
            let seg = segment(r, li, j);
            let (curve, range) = ring_exact(r, li, j)
                .then(|| analytic_curve(&kinds[r][li][j]))
                .flatten()
                .unwrap_or_else(|| (Curve::Nurbs(seg.clone()), seg.domain()));
            curves[li].push((curve.clone(), range));
            let geometry = EdgeGeometry::Curve {
                curve: m.add_curve(curve),
                range,
            };
            let (loop_index, segment) = (li, j);
            Ok(Some((
                geometry,
                if closed || r < spans {
                    part(
                        r,
                        SweepPart::StartEdge {
                            loop_index,
                            segment,
                        },
                    )
                } else {
                    part(
                        last,
                        SweepPart::EndEdge {
                            loop_index,
                            segment,
                        },
                    )
                },
            )))
        })?)?;
        ring_edge.push(slots);
        ring_curve.push(curves);
    }

    // Each span's rails: the straight column at a vertex.
    let mut rail_edge: Vec<Vec<Vec<usize>>> = Vec::with_capacity(spans);
    let mut rail_curve: Vec<Vec<Vec<(Curve, Interval)>>> = Vec::with_capacity(spans);
    for k in 0..spans {
        let mut curves: Vec<Vec<(Curve, Interval)>> =
            counts.iter().map(|&n| Vec::with_capacity(n)).collect();
        rail_edge.push(all(rails(
            specs,
            &present(&ring_vertex[k]),
            &present(&ring_vertex[end_ring(k)]),
            tolerance,
            |_, li, j| {
                meter.tick()?;
                let (a, b) = (segment(k, li, j), segment(end_ring(k), li, j));
                let (from, to) = (a.eval(a.domain().lo()).point, b.eval(b.domain().lo()).point);
                let straight = UnitVec3::try_new(to - from, 0.0)
                    .zip(Interval::new(0.0, (to - from).norm()).ok());
                let (curve, range) = match straight {
                    Some((direction, range)) if rail_exact(k, li, j) => (
                        Curve::Line {
                            origin: from,
                            direction,
                        },
                        range,
                    ),
                    _ if smooth => (
                        Curve::Nurbs(skins[li][j].control_column(0).map_err(fault_of)?),
                        Interval::UNIT,
                    ),
                    _ => (
                        Curve::Nurbs(rail(a, b, 0).map_err(fault_of)?),
                        Interval::UNIT,
                    ),
                };
                curves[li].push((curve.clone(), range));
                let geometry = EdgeGeometry::Curve {
                    curve: m.add_curve(curve),
                    range,
                };
                Ok(Some((
                    geometry,
                    part(
                        k,
                        SweepPart::Rise {
                            loop_index: li,
                            vertex: j,
                        },
                    ),
                )))
            },
        )?)?);
        rail_curve.push(curves);
    }
    Ok(RingSet {
        ring_edge,
        ring_curve,
        rail_edge,
        rail_curve,
    })
}

/// The caps of an open loft: each end section's profile face, its matched
/// segments' pcurves on the section's plane.
fn add_caps(
    m: &mut Model,
    specs: &mut Specs,
    meter: &mut Meter,
    b: &Lofting<'_>,
    set: &RingSet,
) -> Result<(), OpError> {
    let sections = b.sections;
    let closed = b.closed;
    let rings = b.rings;
    let tol = b.tol;
    let tolerance = b.tolerance;
    let last = b.spans - 1;
    let leaves_start = b.leaves_start;
    let leaves_end = b.leaves_end;
    let stations = b.stations;
    let loop_count = b.counts.len();
    let (ring_edge, ring_curve) = (&set.ring_edge, &set.ring_curve);
    // The caps of an open loft: each end section's profile face, its
    // matched segments' pcurves on the section's plane.
    if !closed {
        let mut cap =
            |m: &mut Model, r: usize, orientation: Orientation| -> Result<FaceSpec, OpError> {
                let plane = Surface::Plane {
                    frame: sections[stations[r]].plane,
                };
                let mut pcurves = Vec::with_capacity(loop_count);
                for curves in &ring_curve[r] {
                    let mut row = Vec::with_capacity(curves.len());
                    for (curve, range) in curves {
                        row.push(pcurve_on(curve, *range, &plane, tol, meter).map_err(fault_of)?);
                    }
                    pcurves.push(row);
                }
                let slots: Vec<Vec<Option<usize>>> = ring_edge[r]
                    .iter()
                    .map(|row| row.iter().copied().map(Some).collect())
                    .collect();
                Ok(cap_face(
                    m,
                    &pcurves,
                    sections[stations[r]].plane,
                    orientation,
                    &slots,
                    tolerance,
                ))
            };
        let (start_use, end_use) = (
            if leaves_start {
                Orientation::Reversed
            } else {
                Orientation::Forward
            },
            if leaves_end {
                Orientation::Forward
            } else {
                Orientation::Reversed
            },
        );
        let start_cap = cap(m, 0, start_use)?;
        specs.face(start_cap, part(0, SweepPart::StartCap));
        let end_cap = cap(m, rings - 1, end_use)?;
        specs.face(end_cap, part(last, SweepPart::EndCap));
    }
    Ok(())
}

/// The sides, whose loop each is returned in `faces` order.
fn add_sides(
    m: &mut Model,
    specs: &mut Specs,
    meter: &mut Meter,
    b: &Lofting<'_>,
    set: &RingSet,
) -> Result<Vec<usize>, OpError> {
    let counts = b.counts;
    let exact = &b.exact;
    let skins = &b.skins;
    let smooth = b.smooth;
    let spans = b.spans;
    let tol = b.tol;
    let tolerance = b.tolerance;
    let segment = |r: usize, li: usize, j: usize| b.segment(r, li, j);
    let normal_of = |r: usize| b.normal_of(r);
    let end_ring = |k: usize| b.end_ring(k);
    let RingSet {
        ring_edge,
        ring_curve,
        rail_edge,
        rail_curve,
    } = set;
    // The sides: the ring's edge, the rail up at the next vertex, the
    // next ring's edge back, the rail down — reversed when the face is,
    // so the material is on the walk's left seen from outside.
    let mut side_loop: Vec<usize> = Vec::new();
    for k in 0..spans {
        let carried_normal = normal_of(k);
        for (li, &n) in counts.iter().enumerate() {
            for j in 0..n {
                meter.tick()?;
                let cycle;
                let surface;
                let orientation;
                if let Some(exact_surface) = &exact[k][li][j] {
                    let mut on = |curve: &Curve, range: Interval| {
                        pcurve_on(curve, range, exact_surface, tol, meter).map_err(fault_of)
                    };
                    let next = (j + 1) % n;
                    let (start, end) = (&ring_curve[k][li][j], &ring_curve[end_ring(k)][li][j]);
                    let (up, down) = (&rail_curve[k][li][next], &rail_curve[k][li][j]);
                    let start_pcurve = on(&start.0, start.1)?;
                    orientation = side_orientation(
                        &start.0,
                        start.1,
                        carried_normal,
                        exact_surface,
                        &start_pcurve,
                    )?;
                    // The walk is counter-clockwise seen from outside
                    // when it goes round the flow's side of the
                    // tangent: whatever the plane's own normal says.
                    let (at, to) = (segment(k, li, j), segment(end_ring(k), li, j));
                    let t = at.domain().midpoint();
                    let (here, there) = (at.eval(t), to.eval(t));
                    let walk = here.d1.cross(&(there.point - here.point));
                    let walk_reversed = walk.dot(&here.d1.cross(&carried_normal)) < 0.0;
                    cycle = side_cycle(
                        [
                            Some(Leg {
                                edge: ring_edge[k][li][j],
                                pcurve: start_pcurve,
                                range: start.1,
                            }),
                            Some(Leg {
                                edge: rail_edge[k][li][next],
                                pcurve: on(&up.0, up.1)?,
                                range: up.1,
                            }),
                            Some(Leg {
                                edge: ring_edge[end_ring(k)][li][j],
                                pcurve: on(&end.0, end.1)?,
                                range: end.1,
                            }),
                            Some(Leg {
                                edge: rail_edge[k][li][j],
                                pcurve: on(&down.0, down.1)?,
                                range: down.1,
                            }),
                        ],
                        walk_reversed,
                    );
                    surface = exact_surface.clone();
                } else {
                    let (a, b) = (segment(k, li, j), segment(end_ring(k), li, j));
                    let sub = if smooth {
                        skins[li][j].clone()
                    } else {
                        ruled(a, b).map_err(fault_of)?
                    };
                    let [du, dv] = sub.domain();
                    // Outward is the section's tangent across its
                    // normal, as on the profile's own plane.
                    let at = sub.eval(du.midpoint(), dv.lo());
                    let outward = at.du.cross(&carried_normal);
                    let surface_normal = sub.normal(du.midpoint(), dv.lo()).ok_or(
                        OpError::Internal(Fault::Invariant {
                            what: "the ruled surface's normal at the segment's midpoint",
                        }),
                    )?;
                    orientation = if surface_normal.dot(&outward) > 0.0 {
                        Orientation::Forward
                    } else {
                        Orientation::Reversed
                    };
                    // A rail that is a straight line runs by arc length
                    // where the surface runs `v` from 0 to 1.
                    let rail_pcurve = |u: f64, range: Interval| -> Result<Curve2, OpError> {
                        if range == Interval::UNIT {
                            return Ok(Curve2::along_v(u));
                        }
                        NurbsCurve2::new(
                            1,
                            vec![range.lo(), range.lo(), range.hi(), range.hi()],
                            vec![Point2::new(u, 0.0), Point2::new(u, 1.0)],
                            vec![1.0, 1.0],
                        )
                        .map(Curve2::Nurbs)
                        .map_err(fault_of)
                    };
                    let next = (j + 1) % n;
                    let (up, down) = (&rail_curve[k][li][next], &rail_curve[k][li][j]);
                    cycle = side_cycle(
                        [
                            Some(Leg {
                                edge: ring_edge[k][li][j],
                                pcurve: Curve2::along_u(dv.lo()),
                                range: du,
                            }),
                            Some(Leg {
                                edge: rail_edge[k][li][next],
                                pcurve: rail_pcurve(du.hi(), up.1)?,
                                range: up.1,
                            }),
                            Some(Leg {
                                edge: ring_edge[end_ring(k)][li][j],
                                pcurve: Curve2::along_u(dv.hi()),
                                range: du,
                            }),
                            Some(Leg {
                                edge: rail_edge[k][li][j],
                                pcurve: rail_pcurve(du.lo(), down.1)?,
                                range: down.1,
                            }),
                        ],
                        orientation.is_reversed(),
                    );
                    surface = Surface::Nurbs(sub);
                }
                let side = side_face(m, &surface, orientation, cycle, false, tolerance);
                specs.face(
                    side,
                    part(
                        k,
                        SweepPart::Side {
                            loop_index: li,
                            segment: j,
                        },
                    ),
                );
                side_loop.push(li);
            }
        }
    }
    Ok(side_loop)
}
