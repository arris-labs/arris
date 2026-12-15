//! Trim-aware section tracing and polynomial NURBS covers for S5.

use arris_geom::{SectionTrace, Surface, trace_section};
use arris_math::roots::POLYNOMIAL_ROUNDING;
use arris_math::{Aabb, Interval, Meter, RELATIVE_ROUNDING, Tolerance, real};
use arris_topo::FaceId;

use super::Checker;
use crate::domain::FaceDomain;

pub(super) mod cylinder_contact;
mod patch_contact;
pub(super) mod plane_contact;

/// Retry a patch-flush refusal over rectangles enclosing both trims. An
/// open chart admits only in-domain projections. Intersect its trim
/// rectangle with that chart, and retain every such projection. The
/// caller tests the complete resulting section against the original trims.
pub(super) fn trace_retained_nurbs(
    checker: &Checker<'_>,
    [(a, sa), (b, sb)]: [(FaceId, &Surface); 2],
    within: &Aabb,
    query: Tolerance,
    meter: &mut Meter<'_>,
) -> Option<SectionTrace> {
    if checker.shared_edges(a, b).is_empty() {
        return None;
    }
    let restrict = |face, surface: &Surface, meter: &mut Meter<'_>| {
        let Surface::Nurbs(spline) = surface else {
            return None;
        };
        if spline.closure() != [None; 2] {
            return None;
        }
        let trim = patch_contact::trim_extent(checker, face)?;
        let domain = spline.domain();
        let retained = |i: usize| {
            Interval::new(
                trim[i].lo.max(domain[i].lo()),
                trim[i].hi.min(domain[i].hi()),
            )
            .ok()
        };
        let uv = [retained(0)?, retained(1)?];
        if uv == domain {
            return Some(None);
        }
        meter.tick().ok()?;
        let spline = spline.clipped(uv)?;
        (spline.closure() == [None; 2]).then_some(Some(Surface::Nurbs(spline)))
    };
    let clipped_a = restrict(a, sa, meter)?;
    let clipped_b = restrict(b, sb, meter)?;
    if clipped_a.is_none() && clipped_b.is_none() {
        return None;
    }
    let trace = trace_section(
        clipped_a.as_ref().unwrap_or(sa),
        clipped_b.as_ref().unwrap_or(sb),
        within,
        query,
        meter,
    )
    .ok()?;
    meter.stopped().is_none().then_some(trace)
}

/// Depth of a cover, split first along v and then along u. For a loft v
/// follows the rails, so it is the direction in which a narrow side can
/// travel far from its trim's box at another station.
const SPLITS_PER_AXIS: [usize; 2] = [1, 8];

/// A cover uses unit-domain Bézier patches of degree at most two in
/// each direction, so at most nine control points.
type Net = [Aabb; 9];

/// Outward interval arithmetic for the convex combinations in a
/// de Casteljau split at 1/2. The poles have ample overflow headroom.
fn midpoint(a: Aabb, b: Aabb) -> Aabb {
    let low = |x, y| real::next_down(0.5 * real::next_down(x + y));
    Aabb {
        min: core::array::from_fn(|k| low(a.min[k], b.min[k])),
        max: core::array::from_fn(|k| -low(-a.max[k], -b.max[k])),
    }
}

fn split(net: Net, counts: [usize; 2], axis: usize) -> [Net; 2] {
    let [n, m] = counts;
    let (lines, stride, step) = if axis == 0 { (m, 1, m) } else { (n, m, 1) };
    let (mut left, mut right) = (net, net);
    for line in 0..lines {
        let a = line * stride;
        let b = a + step;
        let ab = midpoint(net[a], net[b]);
        if counts[axis] == 2 {
            left[b] = ab;
            right[a] = ab;
        } else {
            let c = b + step;
            let bc = midpoint(net[b], net[c]);
            let mid = midpoint(ab, bc);
            left[b] = ab;
            left[c] = mid;
            right[a] = mid;
            right[b] = bc;
        }
    }
    [left, right]
}

fn grown(bounds: Aabb, margin: f64) -> Aabb {
    let lower = |x: f64| real::next_down((x - margin).max(-f64::MAX));
    Aabb {
        min: bounds.min.map(lower),
        max: bounds.max.map(|x| -lower(-x)),
    }
}

struct Cell {
    bounds: Aabb,
    halves: Option<Box<[Self; 2]>>,
}

impl Cell {
    fn new(
        net: Net,
        counts: [usize; 2],
        uv: [Interval; 2],
        trim: [Interval; 2],
        depth: usize,
        allowance: f64,
    ) -> Option<Self> {
        for (cell, range) in uv.into_iter().zip(trim) {
            if !cell.overlaps(&range) {
                return None;
            }
        }
        if depth == 0 {
            let [n, m] = counts;
            let hull = net.into_iter().take(n * m).reduce(Aabb::union)?;
            return Some(Self {
                bounds: grown(hull, allowance),
                halves: None,
            });
        }

        let axis = usize::from(depth > SPLITS_PER_AXIS[0]);
        let range = uv[axis];
        let mid = range.midpoint();
        let [a, b] = split(net, counts, axis);
        let child = |net, lo, hi| {
            let mut uv = uv;
            uv[axis] = Interval::new(lo, hi).ok()?;
            Self::new(net, counts, uv, trim, depth - 1, allowance)
        };
        match [child(a, range.lo(), mid), child(b, mid, range.hi())] {
            [Some(a), Some(b)] => Some(Self {
                bounds: a.bounds.union(b.bounds),
                halves: Some(Box::new([a, b])),
            }),
            [Some(cell), None] | [None, Some(cell)] => Some(cell),
            [None, None] => None,
        }
    }

    fn apart(&self, other: &Self, margin: f64) -> bool {
        if !grown(self.bounds, margin).intersects(&other.bounds) {
            return true;
        }
        match (&self.halves, &other.halves) {
            (None, None) => false,
            (Some(a), None) => a.iter().all(|a| a.apart(other, margin)),
            (None, Some(b)) => b.iter().all(|b| self.apart(b, margin)),
            (Some(a), Some(b)) => a.iter().all(|a| b.iter().all(|b| a.apart(b, margin))),
        }
    }
}

pub(super) struct Cover {
    root: Cell,
    tolerance: f64,
}

impl Cover {
    /// A unit-weight, clamped single-span patch of degree at most two in
    /// each direction admits certified de Casteljau half splits. Keep the
    /// cells that reach the nonperiodic trim rectangle. Expand their
    /// control hulls to cover the result of the floating-point evaluator.
    pub(super) fn new(domain: &FaceDomain<'_>, tolerance: f64) -> Option<Self> {
        // Below this floor a distance of order tolerance could be lost
        // when the projection squares it.
        if !tolerance.is_finite() || tolerance < f64::MIN_POSITIVE.sqrt() {
            return None;
        }
        let surface = domain.surface();
        let Surface::Nurbs(spline) = surface else {
            return None;
        };
        let counts = spline.counts();
        if surface.period().iter().any(Option::is_some)
            || spline.weights().iter().any(|&w| w != 1.0)
            || spline
                .degree()
                .into_iter()
                .zip(spline.knots())
                .any(|(degree, knots)| {
                    let n = degree + 1;
                    degree > 2
                        || knots.len() != 2 * n
                        || knots[..n].iter().any(|&x| x != 0.0)
                        || knots[n..].iter().any(|&x| x != 1.0)
                })
        {
            return None;
        }

        let points = spline.control_points();
        let scale = points
            .iter()
            .flat_map(|p| p.coords.iter())
            .try_fold(1.0_f64, |scale, x| {
                x.is_finite().then(|| scale.max(x.abs()))
            })?;
        // Keep differences of covered points and their squared norms finite.
        if scale > f64::MAX.sqrt() / 8.0 {
            return None;
        }
        let mut net = [Aabb {
            min: [0.0; 3],
            max: [0.0; 3],
        }; 9];
        for (slot, point) in net.iter_mut().zip(points) {
            let xyz = [point.x, point.y, point.z];
            *slot = Aabb { min: xyz, max: xyz };
        }

        // ADR-0105 bounds each coordinate's absolute evaluation error by
        // 256 epsilon times the largest input magnitude (at least one).
        let allowance = POLYNOMIAL_ROUNDING * scale;
        let trim = domain.uv_box()?;
        if trim.iter().any(|range| !range.is_bounded()) {
            return None;
        }
        let root = Cell::new(
            net,
            counts,
            [Interval::UNIT; 2],
            trim,
            SPLITS_PER_AXIS.iter().sum(),
            allowance,
        )?;
        Some(Self { root, tolerance })
    }

    /// A point admitted by S5 is within the larger face tolerance of both
    /// projections. Grow one cell by twice that distance, with allowance
    /// for rounding of the distance computation and outward rounding of
    /// the box. Shared topology can excuse a meeting during tracing.
    pub(super) fn apart(&self, other: &Self) -> bool {
        let tolerance = self.tolerance.max(other.tolerance);
        let margin = (2.0 * (1.0 + RELATIVE_ROUNDING)) * tolerance;
        margin.is_finite() && self.root.apart(&other.root, -real::next_down(-margin))
    }
}

#[cfg(test)]
mod tests {
    use arris_debug::sample;
    use arris_geom::NurbsSurface;
    use arris_math::{Frame, Point3, Vec3};
    use arris_topo::entity::{Body as BodyEntity, BodyKind, Coedge, Edge, Face, Loop, Shell};
    use arris_topo::{Body, Model, Shell as ShellUse, VertexId};

    use super::*;
    use crate::Report;

    fn bezier(degree: [usize; 2], points: Vec<Point3>, weights: Vec<f64>) -> Surface {
        let knots = degree.map(|d| {
            [0.0, 1.0]
                .into_iter()
                .flat_map(|k| core::iter::repeat_n(k, d + 1))
                .collect()
        });
        Surface::Nurbs(NurbsSurface::new(degree, knots, points, weights).unwrap())
    }

    fn sample_face(model: &mut Model, surface: Surface, uv: [Interval; 2]) -> FaceId {
        let body = sample::patch(model, surface, uv[0], uv[1]).unwrap();
        model.faces(body).unwrap()[0].id
    }

    fn patch(model: &mut Model, shift: Vec3, slope: f64, tolerance: f64) -> FaceId {
        let surface = bezier(
            [1, 1],
            [
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, slope),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 1.0, slope),
            ]
            .map(|p| p + shift)
            .to_vec(),
            vec![1.0; 4],
        );
        let face = sample_face(model, surface, [Interval::UNIT; 2]);
        let face = model.face(face).unwrap();
        let copy = Face::new(face.surface(), face.loops().to_vec(), tolerance);
        model.raw().add_face(copy)
    }

    fn report(c: Checker<'_>) -> Report {
        Report::new(c.violations).with_unchecked(c.unchecked)
    }

    fn shell_of(model: &mut Model, faces: [FaceId; 2]) -> Body {
        let uses = faces.map(arris_topo::Face::forward).into();
        let shell = model.raw().add_shell(Shell::new(uses));
        Body::forward(model.raw().add_body(BodyEntity::new(
            BodyKind::Sheet,
            vec![ShellUse::forward(shell)],
            Vec::new(),
            Vec::new(),
        )))
    }

    fn compared_reports(mut original: Checker<'_>, model: &Model, body: Body) -> Report {
        original.s5_pairs_with_covers(&Default::default());
        let mut optimized = Checker::new(model, body).unwrap();
        optimized.discretise_faces();
        optimized.s5_face_pairs();
        let original = report(original);
        assert_eq!(original, report(optimized));
        original
    }

    /// The same supports carry a branch beside their shared corner.
    /// Moving the plane trim across u=0 removes that branch from the pair.
    #[test]
    fn s5_bounds_a_shared_vertex_but_does_not_excuse_an_interior_branch() {
        for (crossing, plane_scale) in [(false, 1.0), (true, 1.0), (false, 4.0), (true, 4.0)] {
            let mut model = Model::default();
            let plane = Surface::Plane {
                frame: Frame::new(Point3::origin(), Vec3::z(), Vec3::x()).unwrap(),
            };
            let u = if crossing {
                Interval::UNIT
            } else {
                Interval::new(-1.0, 0.0).unwrap()
            };
            let a = sample_face(&mut model, plane, [u, Interval::UNIT]);
            let supplied = model.face(a).unwrap();
            let plane = Face::new(
                supplied.surface(),
                supplied.loops().to_vec(),
                plane_scale * supplied.tolerance(),
            );
            let a = model.raw().add_face(plane);
            // z = u*(u - 0.5) + v. The supports meet at the origin
            // and along v = u*(0.5-u) until u=0.5.
            let poles = [0.0, -0.25, 0.5]
                .into_iter()
                .enumerate()
                .flat_map(|(i, z)| [0.0, 1.0].map(|v| Point3::new(i as f64 / 2.0, v, z + v)))
                .collect();
            let surface = bezier([2, 1], poles, vec![2.0; 6]);
            let b = sample_face(&mut model, surface, [Interval::UNIT; 2]);
            let shared = [(origin_vertex(&model, b), origin_vertex(&model, a))];
            let b = attach(&mut model, b, None, &shared);
            let body = shell_of(&mut model, [a, b]);
            let mut checker = Checker::new(&model, body).unwrap();
            checker.discretise_faces();
            let pair = [a, b].map(|f| (f, checker.domains[&f].surface()));
            assert_eq!(checker.shared_vertices(a, b), [shared[0].1]);
            assert_eq!(
                plane_contact::prove(&checker, pair, &mut Default::default()).is_some(),
                !crossing
            );
            assert_eq!(
                plane_contact::prove(&checker, [pair[1], pair[0]], &mut Default::default())
                    .is_some(),
                !crossing
            );
            assert_eq!(
                checker.faces_meet(
                    a,
                    b,
                    &checker.face_boxes(),
                    super::super::Meeting::Any,
                    &mut Default::default(),
                ),
                Ok(crossing)
            );
            let report = compared_reports(checker, &model, body);
            assert!(report.unchecked().is_empty(), "{report}");
            assert_eq!(report.violations().len(), usize::from(crossing), "{report}");
            if crossing {
                assert!(matches!(
                    report.violations(),
                    [crate::Violation::FacesIntersect { .. }]
                ));
            }
        }
    }

    fn origin_vertex(model: &Model, face: FaceId) -> VertexId {
        model.face(face).unwrap().loops()[0]
            .coedges()
            .iter()
            .find_map(|c| {
                let edge = model.edge(c.edge()).unwrap();
                [edge.start(), edge.end()]
                    .into_iter()
                    .find(|&v| model.vertex(v).unwrap().point() == Point3::origin())
            })
            .unwrap()
    }

    /// x=u, y=v, z=u*(turn-u)+v. The trim can reach a second
    /// branch through the open end span past u=1.
    #[test]
    fn s5_plane_contact_covers_the_spline_trim_past_the_end_knot() {
        let step = 1.0 / f64::from(1u32 << 26);
        let turn = 1.0 + step;
        let stripe = |end: f64| {
            let heights = [0.0, end * turn / 2.0, end * (turn - end)];
            let poles = heights
                .into_iter()
                .enumerate()
                .flat_map(|(i, z)| [0.0, 1.0].map(|v| Point3::new(i as f64 * end / 2.0, v, z + v)))
                .collect();
            let knots = [vec![0.0, 0.0, 0.0, end, end, end], vec![0.0, 0.0, 1.0, 1.0]];
            Surface::Nurbs(NurbsSurface::new([2, 1], knots, poles, vec![1.0; 6]).unwrap())
        };
        for (end, admitted) in [
            (1.0, true),
            (1.0 + step / 2.0, true),
            (1.0 + 3.0 * step, false),
        ] {
            let mut model = Model::default();
            let a = sample_face(
                &mut model,
                Surface::Plane {
                    frame: Frame::world(),
                },
                [Interval::new(0.0, 2.0).unwrap(), Interval::UNIT],
            );
            let trim = Interval::new(0.0, end).unwrap();
            // Build exact boundary curves on the extended chart, then
            // store the very same polynomial using its shorter knots.
            let b = sample_face(&mut model, stripe(end), [trim, Interval::UNIT]);
            let surface = model.add_surface(stripe(1.0));
            let supplied = model.face(b).unwrap();
            let face = Face::new(surface, supplied.loops().to_vec(), supplied.tolerance());
            let b = model.raw().add_face(face);
            let shared = origin_vertex(&model, a);
            let old = origin_vertex(&model, b);
            let b = attach(&mut model, b, None, &[(old, shared)]);
            let body = shell_of(&mut model, [a, b]);
            // These two test sheets share only a vertex. The end-span
            // overhang itself is within F1's parameter band.
            let fast = crate::check(&model, body, crate::Level::Fast);
            assert!(
                matches!(
                    fast.violations(),
                    [crate::Violation::ShellDisconnected { components: 2, .. }]
                ),
                "{fast}"
            );
            let mut checker = Checker::new(&model, body).unwrap();
            checker.discretise_faces();
            let pair = [a, b].map(|f| (f, checker.domains[&f].surface()));
            assert_eq!(checker.shared_vertices(a, b), [shared]);
            let u = 1.0 + 2.0 * step;
            let witness = Point3::new(u, u * (u - turn), 0.0);
            let evaluated = pair[1].1.point(witness.x, witness.y);
            assert!((evaluated - witness).norm() <= f64::EPSILON);
            assert!(witness.x > model.vertex(shared).unwrap().tolerance());
            assert_eq!(trim.contains(witness.x), !admitted);
            assert_eq!(
                plane_contact::prove(&checker, pair, &mut Default::default()).is_some(),
                admitted,
                "trim end {end}"
            );
        }
    }

    /// The branch has v=u*(end-u) for 0 <= u <= end. Its largest
    /// distance to the shared origin is end, attained at (end, 0).
    #[test]
    fn s5_plane_contact_uses_the_shared_vertex_tolerance() {
        let end = 0.125;
        for (tolerance, admitted) in [
            (end * (1.0 + 1.0 / 128.0), true),
            (end * (1.0 - 1.0 / 128.0), false),
        ] {
            let mut model = Model::default();
            let plane = Surface::Plane {
                frame: Frame::new(Point3::origin(), Vec3::z(), Vec3::x()).unwrap(),
            };
            let a = sample_face(&mut model, plane, [Interval::UNIT; 2]);
            let poles = [0.0, -end / 2.0, 1.0 - end]
                .into_iter()
                .enumerate()
                .flat_map(|(i, z)| [0.0, 1.0].map(|v| Point3::new(i as f64 / 2.0, v, z + v)))
                .collect();
            let b = sample_face(
                &mut model,
                bezier([2, 1], poles, vec![2.0; 6]),
                [Interval::UNIT; 2],
            );
            let shared = model
                .raw()
                .add_vertex(arris_topo::entity::Vertex::new(Point3::origin(), tolerance));
            let original_a = origin_vertex(&model, a);
            let original_b = origin_vertex(&model, b);
            let a = attach(&mut model, a, None, &[(original_a, shared)]);
            let b = attach(&mut model, b, None, &[(original_b, shared)]);

            // Exercise the S5 pair predicates on this sheet. Give the
            // faces unequal, loose tolerances and keep the shared vertex
            // tolerance independent of both.
            let [a, b] = [(a, 64.0), (b, 16.0)].map(|(id, factor)| {
                let face = model.face(id).unwrap();
                let copy = Face::new(
                    face.surface(),
                    face.loops().to_vec(),
                    factor * face.tolerance(),
                );
                model.raw().add_face(copy)
            });
            let body = shell_of(&mut model, [a, b]);
            let mut checker = Checker::new(&model, body).unwrap();
            checker.discretise_faces();
            let pair = [a, b].map(|f| (f, checker.domains[&f].surface()));
            assert_eq!(checker.shared_vertices(a, b), [shared]);
            assert_eq!(
                plane_contact::prove(&checker, pair, &mut Default::default()).is_some(),
                admitted,
                "shared tolerance {tolerance}, branch endpoint {end}"
            );
            let u = end * (1.0 - 1.0 / 256.0);
            let v = u * (end - u);
            assert!(u > 0.0 && v > 0.0);
            assert_eq!(u * u + v * v <= tolerance * tolerance, admitted);

            // The ordinary trace succeeds here. Its branch test checks
            // common edges and their ends, and these faces share no edge.
            let report = compared_reports(checker, &model, body);
            assert!(report.unchecked().is_empty(), "{report}");
            if !admitted {
                assert!(
                    matches!(
                        report.violations(),
                        [crate::Violation::FacesIntersect { .. }]
                    ),
                    "{report}"
                );
            }
        }
    }

    #[test]
    fn s5_cover_encloses_the_rounded_evaluation_of_a_translated_plane() {
        // Partition of unity gives this exact z over the entire rectangle.
        // The rounded tensor sum and division can move an evaluated point.
        let z = 100_000_000_000.3;
        let points = (0..3)
            .flat_map(|i| (0..3).map(move |j| Point3::new(i as f64 / 2.0, j as f64 / 2.0, z)))
            .collect();
        let surface = bezier([2, 2], points, vec![1.0; 9]);
        let mut model = Model::default();
        let face = sample_face(&mut model, surface.clone(), [Interval::UNIT; 2]);
        let tolerance = model.precision().default_tolerance;
        let domain = FaceDomain::of(&model, face, tolerance).unwrap();
        let cover = Cover::new(&domain, tolerance).unwrap();

        let mut differs = false;
        for v_cell in 0..256 {
            for u_cell in 0..2 {
                let mut leaf = &cover.root;
                for bit in (0..8).rev() {
                    leaf = &leaf.halves.as_ref().unwrap()[(v_cell >> bit) & 1];
                }
                leaf = &leaf.halves.as_ref().unwrap()[u_cell];
                assert!(leaf.bounds.min[2] <= z && z <= leaf.bounds.max[2]);
                for (du, dv) in [(0.0, 0.0), (0.25, 0.75), (0.625, 0.375), (1.0, 1.0)] {
                    let u = (u_cell as f64 + du) / 2.0;
                    let v = (v_cell as f64 + dv) / 256.0;
                    let p = surface.point(u, v);
                    differs |= p.z != z;
                    for (axis, x) in p.coords.iter().enumerate() {
                        assert!(leaf.bounds.min[axis] <= *x && *x <= leaf.bounds.max[axis]);
                    }
                }
            }
        }
        assert!(differs);
    }

    #[test]
    fn s5_cover_defers_for_rational_weights() {
        let mut model = Model::default();
        let face = sample_face(
            &mut model,
            bezier(
                [1, 1],
                [
                    Point3::origin(),
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(0.0, 1.0, 0.0),
                    Point3::new(1.0, 1.0, 0.0),
                ]
                .to_vec(),
                vec![1.0, 2.0, 1.0, 1.0],
            ),
            [Interval::UNIT; 2],
        );
        let tolerance = model.precision().default_tolerance;
        let domain = FaceDomain::of(&model, face, tolerance).unwrap();
        assert!(Cover::new(&domain, tolerance).is_none());
    }

    /// A shallow slope gives overlapping whole-face boxes on both sides
    /// of the cover's two-tolerance cutoff, even with 256 bins across v.
    #[test]
    fn s5_covers_preserve_reports_with_unequal_face_tolerances() {
        let tolerance = Model::default().precision().default_tolerance;
        let shallow = 4.0 * tolerance;
        for (height, a_slope, b_slope, pruned) in [
            (0.25, 1.0, 1.0, true),
            (tolerance / 2.0, shallow, shallow, false),
            (1.875 * tolerance, shallow, shallow, false),
            (2.125 * tolerance, shallow, shallow, true),
            (-0.4, 1.0, 2.0, false),
        ] {
            let mut model = Model::default();
            let a = patch(&mut model, Vec3::zeros(), a_slope, tolerance / 2.0);
            let b = patch(&mut model, Vec3::new(0.0, 0.0, height), b_slope, tolerance);
            let body = shell_of(&mut model, [a, b]);
            let mut original = Checker::new(&model, body).unwrap();
            original.discretise_faces();
            let (da, db) = (&original.domains[&a], &original.domains[&b]);
            assert!(da.bounds().unwrap().intersects(&db.bounds().unwrap()));
            let ca = Cover::new(da, tolerance / 2.0).unwrap();
            let cb = Cover::new(db, tolerance).unwrap();
            assert_eq!(ca.apart(&cb), pruned, "height {height}, slope {b_slope}");
            assert_eq!(cb.apart(&ca), pruned, "height {height}, slope {b_slope}");
            let report = compared_reports(original, &model, body);
            if b_slope == 2.0 {
                assert!(
                    report
                        .violations()
                        .iter()
                        .any(|v| matches!(v, crate::Violation::FacesIntersect { .. }))
                );
            }
        }
    }

    fn attach(
        model: &mut Model,
        face: FaceId,
        shared_edge: Option<arris_topo::EdgeId>,
        shared_vertices: &[(VertexId, VertexId)],
    ) -> FaceId {
        let face = model.face(face).unwrap().clone();
        let vertex = |id| {
            shared_vertices
                .iter()
                .find_map(|&(from, to)| (id == from).then_some(to))
                .unwrap_or(id)
        };
        let coedges = face.loops()[0]
            .coedges()
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let id = if i == 0
                    && let Some(edge) = shared_edge
                {
                    edge
                } else {
                    let edge = *model.edge(c.edge()).unwrap();
                    model.raw().add_edge(Edge::new(
                        edge.geometry(),
                        vertex(edge.start()),
                        vertex(edge.end()),
                        edge.tolerance(),
                    ))
                };
                Coedge::new(id, c.orientation(), c.pcurve())
            })
            .collect();
        model.raw().add_face(Face::new(
            face.surface(),
            vec![Loop::new(coedges)],
            face.tolerance(),
        ))
    }

    #[test]
    fn s5_covers_leave_shared_nurbs_edges_and_vertices_to_the_tracer() {
        for with_edge in [true, false] {
            let mut model = Model::default();
            let tolerance = model.precision().default_tolerance;
            let a = patch(&mut model, Vec3::zeros(), 1.0, tolerance);
            let shift = Vec3::new(1.0, if with_edge { 0.0 } else { 1.0 }, 1.0);
            let b = patch(&mut model, shift, 1.0, tolerance);
            // The last v boundary of a is the first v boundary of b,
            // or meets it at its far endpoint when b is shifted along u.
            let a_edge_id = model.face(a).unwrap().loops()[0].coedges()[2].edge();
            let b_edge_id = model.face(b).unwrap().loops()[0].coedges()[0].edge();
            let a_edge = *model.edge(a_edge_id).unwrap();
            let b_edge = *model.edge(b_edge_id).unwrap();
            let b = if with_edge {
                attach(
                    &mut model,
                    b,
                    Some(a_edge_id),
                    &[
                        (b_edge.start(), a_edge.start()),
                        (b_edge.end(), a_edge.end()),
                    ],
                )
            } else {
                attach(&mut model, b, None, &[(b_edge.start(), a_edge.end())])
            };
            let body = shell_of(&mut model, [a, b]);
            let mut original = Checker::new(&model, body).unwrap();
            original.discretise_faces();
            assert_eq!(original.shared_edges(a, b).len(), usize::from(with_edge));
            assert_eq!(
                original.shared_vertices(a, b).len(),
                1 + usize::from(with_edge)
            );
            let ca = Cover::new(&original.domains[&a], tolerance).unwrap();
            let cb = Cover::new(&original.domains[&b], tolerance).unwrap();
            assert!(!ca.apart(&cb));
            assert!(!cb.apart(&ca));
            let report = compared_reports(original, &model, body);
            assert!(report.violations().is_empty(), "{report}");
        }
    }

    #[test]
    fn s5_reports_an_interior_crossing_beside_a_shared_nurbs_isocurve() {
        let surface = |heights: [[f64; 3]; 2]| {
            let points = [0.0, 1.0]
                .into_iter()
                .zip(heights)
                .flat_map(|(x, heights)| {
                    [0.0, 0.5, 1.0]
                        .into_iter()
                        .zip(heights)
                        .map(move |(y, z)| Point3::new(x, y, z))
                })
                .collect();
            bezier([1, 2], points, vec![1.0; 6])
        };
        // The graph z = y(y - 1/4 - x/2) meets the flat patch at the
        // shared boundary y = 0 and crosses it at y = 1/4 + x/2.
        let flat = surface([[0.0; 3]; 2]);
        let folded = surface([[0.0, -0.125, 0.75], [0.0, -0.375, 0.25]]);
        let branch = Point3::new(0.5, 0.5, 0.0);
        assert_eq!(flat.point(branch.x, branch.y), branch);
        assert_eq!(folded.point(branch.x, branch.y), branch);
        let tolerance = Model::default().precision().tolerance();
        let section = arris_geom::trace_section(
            &flat,
            &folded,
            &Aabb {
                min: [0.0, 0.0, -1.0],
                max: [1.0, 1.0, 1.0],
            },
            tolerance,
            &mut Default::default(),
        )
        .unwrap();
        assert_eq!(section.circles().len(), 1);
        assert_eq!(section.branches().len(), 1);
        let short = Interval::new(0.0, 0.125).unwrap();
        assert_nurbs_trim_crossings(
            [&flat, &folded],
            [
                (Interval::UNIT, short, Some(false)),
                (short, Interval::UNIT, Some(false)),
                (Interval::UNIT, Interval::UNIT, Some(true)),
            ],
        );
    }

    #[test]
    fn s5_retraces_a_patch_flush_pair_against_both_trims() {
        let surface = |folded| {
            let points = [0.0, 1.0]
                .into_iter()
                .flat_map(|x| {
                    // For y in [0, 1], the raised surface has
                    // z = y(1 − y)(y − (1/4 + x/2)). Beyond y = 1
                    // both surfaces share a whole flat patch.
                    let r = 0.25 + 0.5 * x;
                    let heights = if folded {
                        [0.0, -r / 3.0, (1.0 - r) / 3.0, 0.0, 0.0, 0.0, 0.0]
                    } else {
                        [0.0; 7]
                    };
                    [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 4.0 / 3.0, 5.0 / 3.0, 2.0]
                        .into_iter()
                        .zip(heights)
                        .map(move |(y, z)| Point3::new(x, y, z))
                })
                .collect();
            Surface::Nurbs(
                NurbsSurface::new(
                    [1, 3],
                    [
                        vec![0.0, 0.0, 1.0, 1.0],
                        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0],
                    ],
                    points,
                    vec![1.0; 14],
                )
                .unwrap(),
            )
        };
        let flat = surface(false);
        let folded = surface(true);
        assert!(matches!(
            trace_section(
                &flat,
                &folded,
                &Aabb {
                    min: [0.0, 0.0, -1.0],
                    max: [1.0, 2.0, 1.0],
                },
                Model::default().precision().tolerance(),
                &mut Meter::default(),
            ),
            Err(arris_geom::GeomError::Unsupported { .. })
        ));
        let short = Interval::new(0.0, 0.125).unwrap();
        let retained = Interval::new(0.0, 0.875).unwrap();
        let flush = Interval::new(0.0, 1.75).unwrap();
        assert_nurbs_trim_crossings(
            [&flat, &folded],
            [
                (retained, short, Some(false)),
                (short, retained, Some(false)),
                (retained, retained, Some(true)),
                (flush, flush, None),
            ],
        );
    }

    fn assert_nurbs_trim_crossings(
        [flat, folded]: [&Surface; 2],
        cases: impl IntoIterator<Item = (Interval, Interval, Option<bool>)>,
    ) {
        for (v_a, v_b, crossing) in cases {
            let mut model = Model::default();
            let [a, b] = [(flat, v_a), (folded, v_b)].map(|(surface, v)| {
                let Surface::Nurbs(spline) = surface else {
                    unreachable!()
                };
                let uv = [Interval::UNIT, v];
                let trim = Surface::Nurbs(spline.clipped(uv).unwrap());
                let face = sample_face(&mut model, trim, uv);
                let support = model.add_surface(surface.clone());
                let face = model.face(face).unwrap();
                let trimmed = Face::new(support, face.loops().to_vec(), face.tolerance());
                model.raw().add_face(trimmed)
            });
            let first = |f| model.face(f).unwrap().loops()[0].coedges()[0].edge();
            let id = first(a);
            let ea = *model.edge(id).unwrap();
            let eb = *model.edge(first(b)).unwrap();
            let b = attach(
                &mut model,
                b,
                Some(id),
                &[(eb.start(), ea.start()), (eb.end(), ea.end())],
            );
            let shell = model.raw().add_shell(Shell::new(vec![
                arris_topo::Face::forward(a),
                arris_topo::Face::forward(b).reversed(),
            ]));
            let body = Body::forward(model.raw().add_body(BodyEntity::new(
                BodyKind::Sheet,
                vec![ShellUse::forward(shell)],
                Vec::new(),
                Vec::new(),
            )));
            let full = crate::check(&model, body, crate::Level::Full);
            if crossing.is_none() {
                assert_eq!(full.unchecked().len(), 1, "{full}");
            } else {
                assert!(full.unchecked().is_empty(), "{full}");
            }
            if crossing == Some(true) {
                assert!(
                    matches!(
                        full.violations(),
                        [crate::Violation::FacesIntersect { face_a, face_b, .. }]
                            if (*face_a, *face_b) == (a, b)
                    ),
                    "{full}"
                );
            } else {
                assert!(full.violations().is_empty(), "{full}");
            }
            let mut unpruned = Checker::new(&model, body).unwrap();
            unpruned.discretise_faces();
            assert_eq!(unpruned.shared_edges(a, b), [id]);
            let pair = compared_reports(unpruned, &model, body);
            assert_eq!(pair.violations(), full.violations());
            assert_eq!(pair.unchecked(), full.unchecked());
        }
    }

    fn cylinder_seam_surfaces(u: Interval, height: f64, radius: f64) -> [Surface; 2] {
        use std::f64::consts::FRAC_1_SQRT_2;

        let cylinder = Surface::Cylinder {
            frame: Frame::world(),
            radius,
        };
        // The rational quarter arc is exact at v=0 and v=1/2.
        // Its first axial boundary stays on the cylinder throughout.
        let poles = [(radius, 0.0), (radius, radius), (0.0, radius)]
            .into_iter()
            .enumerate()
            .flat_map(|(i, (x, y))| {
                let radii = if i == 0 { [1.0; 3] } else { [1.0, 0.75, 1.5] };
                [0.0, 0.5, 1.0]
                    .into_iter()
                    .zip(radii)
                    .map(move |(v, r)| Point3::new(r * x, r * y, height * v))
            })
            .collect();
        let spline = Surface::Nurbs(
            NurbsSurface::new(
                [2; 2],
                [
                    vec![u.lo(), u.lo(), u.lo(), u.hi(), u.hi(), u.hi()],
                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                ],
                poles,
                [1.0, FRAC_1_SQRT_2, 1.0]
                    .into_iter()
                    .flat_map(|w| [w; 3])
                    .collect(),
            )
            .unwrap(),
        );
        [cylinder, spline]
    }

    #[test]
    fn s5_cylinder_seam_enclosure_keeps_the_axial_crossing_unchecked() {
        use arris_geom::{GeomError, SectionFault, trace_section};
        use arris_math::{Control, Meter, Point2, Stop};
        use std::f64::consts::{FRAC_PI_2, TAU};

        for (height, shift, admitted, face_scale) in [
            (-1.0, 0.0, true, [1.0, 4.0]),
            (-1.0, TAU, true, [4.0, 1.0]),
            (1.0, 0.0, false, [1.0, 4.0]),
        ] {
            let mut model = Model::default();
            let u = Interval::new(shift, shift + FRAC_PI_2).unwrap();
            let [cylinder, spline] = cylinder_seam_surfaces(u, height, 1.0);
            let tolerance = model.precision().tolerance();
            let mut check_section = Meter::default();
            assert!(matches!(
                trace_section(
                    &cylinder,
                    &spline,
                    &Aabb::of_points(&[[-2.0; 3], [2.0; 3]]).unwrap(),
                    tolerance,
                    &mut check_section
                ),
                Err(GeomError::DegenerateSection {
                    fault: SectionFault::TubeCircle,
                    ..
                })
            ));
            let point = spline.point(u.midpoint(), 0.5);
            let projection = cylinder.project(point).unwrap();
            assert!(projection.distance < tolerance.linear);
            assert!(spline.point(u.midpoint(), 0.25).coords.xy().norm() < 1.0);
            assert!(spline.point(u.midpoint(), 0.75).coords.xy().norm() > 1.0);
            assert_eq!(Interval::UNIT.contains(projection.uv.y), !admitted);

            let [a, b] = [cylinder, spline]
                .into_iter()
                .zip(face_scale)
                .map(|(surface, scale)| {
                    let id = sample_face(&mut model, surface, [u, Interval::UNIT]);
                    let face = model.face(id).unwrap();
                    let supplied = Face::new(
                        face.surface(),
                        face.loops().to_vec(),
                        scale * face.tolerance(),
                    );
                    model.raw().add_face(supplied)
                })
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let use_of = |f| model.face(f).unwrap().loops()[0].coedges()[0].edge();
            let id = use_of(a);
            let ea = *model.edge(id).unwrap();
            let eb = *model.edge(use_of(b)).unwrap();
            let b = attach(
                &mut model,
                b,
                Some(id),
                &[(eb.start(), ea.start()), (eb.end(), ea.end())],
            );
            let body = shell_of(&mut model, [a, b]);
            let mut checker = Checker::new(&model, body).unwrap();
            checker.discretise_faces();
            let pair = [a, b].map(|f| (f, checker.domains[&f].surface()));
            let inside = checker.domains[&a].side(Point2::new(u.midpoint(), projection.uv.y));
            assert_eq!(inside.0 == arris_geom::region2::Side::Inside, !admitted);
            assert_eq!(
                checker.domains[&b].side(Point2::new(u.midpoint(), 0.5)).0,
                arris_geom::region2::Side::Inside
            );
            assert_eq!(
                cylinder_contact::prove(&checker, pair, &mut Meter::default()).is_some(),
                admitted
            );
            assert_eq!(
                checker
                    .faces_meet(
                        a,
                        b,
                        &checker.face_boxes(),
                        super::super::Meeting::Any,
                        &mut Meter::default()
                    )
                    .ok(),
                admitted.then_some(false)
            );

            if admitted {
                let budget = Control::budget(0);
                let mut meter = Meter::new(&budget);
                assert!(cylinder_contact::prove(&checker, pair, &mut meter).is_none());
                assert_eq!(meter.stopped().unwrap().by, Stop::Budget);
            }
        }
    }

    #[test]
    fn s5_cylinder_seam_enclosure_uses_the_shared_edge_tolerance() {
        use arris_geom::{GeomError, SectionFault, SurfaceKind, region2::Side};
        use arris_math::{Point2, Precision, Tolerance};
        use arris_topo::entity::Vertex;
        use std::f64::consts::FRAC_PI_2;

        // The second arc lies inside both trims, just below the top of
        // the cylinder trim. The latter is the enclosure's axial bound.
        let branch_height = 1.0 / 256.0;
        let trim_height = branch_height * (1.0 + 1.0 / 256.0);
        let low = trim_height * (1.0 - 1.0 / 128.0);
        let high = trim_height * (1.0 + 1.0 / 128.0);
        // E5 keeps both face tolerances below the shared edge's. Either
        // one would be too small to enclose this branch in the passing case.
        let boundary_tolerance = branch_height / 32.0;
        let face_tolerances = [boundary_tolerance * 0.5, boundary_tolerance * 0.75];
        let u = Interval::new(0.0, FRAC_PI_2).unwrap();
        let axial = Interval::new(0.0, trim_height).unwrap();
        let radius = 0.125;
        let [cylinder, spline] = cylinder_seam_surfaces(u, 2.0 * branch_height, radius);
        let witness = spline.point(u.midpoint(), 0.5);
        let projection = cylinder.project(witness).unwrap();
        assert!(projection.distance <= f64::EPSILON);
        assert!(spline.point(u.midpoint(), 0.25).coords.xy().norm() < radius);
        assert!(spline.point(u.midpoint(), 0.75).coords.xy().norm() > radius);
        let query = Tolerance::new(face_tolerances[1], Precision::DEFAULT.angular_tolerance);
        assert!(matches!(
            trace_section(
                &cylinder,
                &spline,
                &Aabb::of_points(&[[-1.0; 3], [1.0; 3]]).unwrap(),
                query,
                &mut Meter::default(),
            ),
            Err(GeomError::DegenerateSection {
                fault: SectionFault::TubeCircle,
                ..
            })
        ));

        for (edge_tolerance, admitted) in [(high, true), (low, false)] {
            let mut model = Model::new(Precision {
                default_tolerance: boundary_tolerance,
                ..Precision::DEFAULT
            })
            .unwrap();
            let [a, b] = [
                (cylinder.clone(), axial, face_tolerances[0]),
                (spline.clone(), Interval::UNIT, face_tolerances[1]),
            ]
            .map(|(surface, v, tolerance)| {
                let id = sample_face(&mut model, surface, [u, v]);
                let face = model.face(id).unwrap();
                let copy = Face::new(face.surface(), face.loops().to_vec(), tolerance);
                model.raw().add_face(copy)
            });
            let first_edge = |f| model.face(f).unwrap().loops()[0].coedges()[0].edge();
            let ea = *model.edge(first_edge(a)).unwrap();
            let eb = *model.edge(first_edge(b)).unwrap();
            let [start, end] = [ea.start(), ea.end()].map(|id| {
                let point = model.vertex(id).unwrap().point();
                model.raw().add_vertex(Vertex::new(point, high))
            });
            let shared = model
                .raw()
                .add_edge(Edge::new(ea.geometry(), start, end, edge_tolerance));
            let a = attach(
                &mut model,
                a,
                Some(shared),
                &[(ea.start(), start), (ea.end(), end)],
            );
            let b = attach(
                &mut model,
                b,
                Some(shared),
                &[(eb.start(), start), (eb.end(), end)],
            );
            let shell = model.raw().add_shell(Shell::new(vec![
                arris_topo::Face::forward(a),
                arris_topo::Face::forward(b).reversed(),
            ]));
            let body = Body::forward(model.raw().add_body(BodyEntity::new(
                BodyKind::Sheet,
                vec![ShellUse::forward(shell)],
                Vec::new(),
                Vec::new(),
            )));

            let mut checker = Checker::new(&model, body).unwrap();
            checker.discretise_faces();
            assert_eq!(checker.shared_edges(a, b), [shared]);
            assert_eq!(checker.domains[&a].side(projection.uv).0, Side::Inside);
            assert_eq!(
                checker.domains[&b].side(Point2::new(u.midpoint(), 0.5)).0,
                Side::Inside
            );
            let (curve, range) = model.edge(shared).unwrap().curve().unwrap();
            let arc_hit = model.curve(curve).unwrap().project(witness).unwrap();
            assert!(range.contains(arc_hit.t));
            assert_eq!(arc_hit.distance <= edge_tolerance, admitted);
            assert!(face_tolerances.iter().all(|&tol| tol < arc_hit.distance));
            for id in checker.shared_vertices(a, b) {
                let vertex = model.vertex(id).unwrap();
                assert!((witness - vertex.point()).norm() > vertex.tolerance());
            }
            let full = crate::check(&model, body, crate::Level::Full);
            assert!(
                full.violations().is_empty(),
                "edge tolerance {edge_tolerance}: {full}"
            );
            let undecided = crate::Unchecked::FacePair {
                shell,
                face_a: a,
                face_b: b,
                kinds: (SurfaceKind::Cylinder, SurfaceKind::Nurbs),
            };
            let expected = (!admitted).then_some(undecided);
            assert_eq!(
                full.unchecked(),
                expected.as_slice(),
                "edge tolerance {edge_tolerance}: {full}"
            );
        }
    }

    #[test]
    fn s5_cover_leaves_equivalent_periodic_nurbs_charts_to_the_tracer() {
        let mut model = Model::default();
        let tolerance = model.precision().default_tolerance;
        let first = Point3::origin();
        let net = [
            first,
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
            first,
        ]
        .into_iter()
        .flat_map(|p| [p, p + Vec3::y()])
        .collect();
        let nurbs = NurbsSurface::new(
            [1, 1],
            [(0..6).map(f64::from).collect(), vec![0.0, 0.0, 1.0, 1.0]],
            net,
            vec![1.0; 8],
        )
        .unwrap();
        let period = nurbs.period()[0].unwrap();
        let surface = model.add_surface(Surface::Nurbs(nurbs));
        let crossing = patch(&mut model, Vec3::new(0.0, 0.0, -0.5), 1.0, tolerance);
        for shift in [0.0, period] {
            // The span [1, 2] of the spline is P(u, v) = (u-1, v, 0).
            // Its four straight trim edges also suit this periodic chart.
            let range = Interval::new(1.25 + shift, 1.75 + shift).unwrap();
            let plane = Surface::Plane {
                frame: Frame::world().with_origin(Point3::new(-1.0 - shift, 0.0, 0.0)),
            };
            let flat = sample_face(&mut model, plane, [range, Interval::UNIT]);
            let face = model.face(flat).unwrap();
            let copy = Face::new(surface, face.loops().to_vec(), tolerance);
            let flat = model.raw().add_face(copy);
            let body = shell_of(&mut model, [flat, crossing]);
            let mut original = Checker::new(&model, body).unwrap();
            original.discretise_faces();
            assert!(Cover::new(&original.domains[&flat], tolerance).is_none());
            assert!(Cover::new(&original.domains[&crossing], tolerance).is_some());
            let report = compared_reports(original, &model, body);
            assert!(
                report
                    .violations()
                    .iter()
                    .any(|v| matches!(v, crate::Violation::FacesIntersect { .. })),
                "{report}"
            );
        }
    }
}
