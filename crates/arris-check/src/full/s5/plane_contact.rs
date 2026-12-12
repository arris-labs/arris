//! An outward enclosure of a refused plane–NURBS section at a shared vertex.

use arris_geom::{Curve2, NurbsSurface, Surface};
use arris_math::{Frame, Interval, Meter, Point2, Point3, real};
use arris_topo::{FaceId, Model};

use super::super::Checker;

/// Bound the work on a refused pair, including its initial span extraction.
const MAX_SPANS: usize = 256;
const MAX_CELLS: usize = 4096;
const MAX_DEPTH: usize = 64;

/// Closed interval with outward arithmetic on the stored binary input.
#[derive(Clone, Copy)]
struct Bound {
    lo: f64,
    hi: f64,
}

impl Bound {
    const ZERO: Self = Self::of(0.0);
    const ONE: Self = Self::of(1.0);

    const fn of(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    fn from_interval(range: Interval) -> Self {
        Self {
            lo: range.lo(),
            hi: range.hi(),
        }
    }

    fn rounded(lo: f64, hi: f64) -> Self {
        if lo.is_finite() && hi.is_finite() {
            Self {
                lo: real::next_down(lo),
                hi: -real::next_down(-hi),
            }
        } else {
            Self {
                lo: f64::NEG_INFINITY,
                hi: f64::INFINITY,
            }
        }
    }

    fn finite(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }

    fn add(self, b: Self) -> Self {
        Self::rounded(self.lo + b.lo, self.hi + b.hi)
    }

    fn sub(self, b: Self) -> Self {
        Self::rounded(self.lo - b.hi, self.hi - b.lo)
    }

    fn mul(self, b: Self) -> Self {
        let products = [
            self.lo * b.lo,
            self.lo * b.hi,
            self.hi * b.lo,
            self.hi * b.hi,
        ];
        if products.iter().any(|x| !x.is_finite()) {
            return Self::rounded(f64::NAN, f64::NAN);
        }
        Self::rounded(
            products.into_iter().fold(f64::INFINITY, f64::min),
            products.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }

    fn div(self, positive: Self) -> Option<Self> {
        if !(positive.finite() && positive.lo > 0.0) {
            return None;
        }
        let bound = self.mul(Self::rounded(1.0 / positive.hi, 1.0 / positive.lo));
        bound.finite().then_some(bound)
    }

    fn hull(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
}

type Vector = [Bound; 3];

fn point(p: Point3) -> Vector {
    [p.x, p.y, p.z].map(Bound::of)
}

fn uv(p: Point2) -> [Bound; 2] {
    [p.x, p.y].map(Bound::of)
}

fn line_ends(origin: [Bound; 2], dir: [Bound; 2], range: Interval) -> [[Bound; 2]; 2] {
    [range.lo(), range.hi()]
        .map(|t| std::array::from_fn(|i| origin[i].add(dir[i].mul(Bound::of(t)))))
}

fn difference(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i].sub(b[i]))
}

fn dot(a: Vector, b: Vector) -> Bound {
    a.into_iter()
        .zip(b)
        .fold(Bound::ZERO, |sum, (x, y)| sum.add(x.mul(y)))
}

fn cross(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j].mul(b[k]).sub(a[k].mul(b[j]))
    })
}

struct Line {
    origin: [Bound; 2],
    direction: [Bound; 2],
}

impl Line {
    fn side(&self, uv: [Bound; 2], scale: Bound) -> Bound {
        self.direction[0]
            .mul(uv[1].sub(self.origin[1].mul(scale)))
            .sub(self.direction[1].mul(uv[0].sub(self.origin[0].mul(scale))))
    }
}

/// A halfspace of each line enclosing all the planar boundary, with
/// rounding and the actual gaps between consecutive pcurve ends included.
struct PlaneTrim {
    lines: [Line; 4],
    minimum: [f64; 4],
}

impl PlaneTrim {
    fn new(model: &Model, checker: &Checker<'_>, face: FaceId) -> Option<Self> {
        let [boundary] = model.face(face).ok()?.loops() else {
            return None;
        };
        let [polygon] = checker.domains.get(&face)?.polygons() else {
            return None;
        };
        let mut endpoints = polygon.points().iter().copied().map(uv).collect::<Vec<_>>();
        let mut lines = Vec::new();
        for coedge in boundary.coedges() {
            let Curve2::Line { origin, direction } = model.curve2(coedge.pcurve()).ok()? else {
                return None;
            };
            let (_, range) = model.edge(coedge.edge()).ok()?.curve()?;
            let origin = uv(*origin);
            let dir = [direction.x, direction.y].map(Bound::of);
            let ends = line_ends(origin, dir, range);
            if !ends.iter().flatten().all(|b| b.finite()) {
                return None;
            }
            endpoints.extend(ends);
            lines.push(Line {
                origin,
                direction: [
                    coedge.orientation().sign() * direction.x,
                    coedge.orientation().sign() * direction.y,
                ]
                .map(Bound::of),
            });
        }
        let lines: [Line; 4] = lines.try_into().ok()?;
        let minimum = std::array::from_fn(|i| {
            endpoints.iter().fold(0.0_f64, |low, &uv| {
                low.min(lines[i].side(uv, Bound::ONE).lo)
            })
        });
        minimum
            .iter()
            .all(|m| m.is_finite())
            .then_some(Self { lines, minimum })
    }
}

/// Include the entire knot domain, extending its ends to cover the trim.
/// A rectangle containing each boundary and the checker polygons also
/// contains their interiors and any straight gaps between pcurve ends.
fn spline_extent(checker: &Checker<'_>, face: FaceId, spline: &NurbsSurface) -> Option<[Bound; 2]> {
    let loops = checker.model.face(face).ok()?.loops();
    let polygons = checker.domains.get(&face)?.polygons();
    if loops.is_empty() || polygons.len() != loops.len() {
        return None;
    }
    let mut extent = spline.domain().map(Bound::from_interval);
    let mut include = |p: [Bound; 2]| {
        if !p.iter().all(|b| b.finite()) {
            return None;
        }
        extent = std::array::from_fn(|i| extent[i].hull(p[i]));
        Some(())
    };
    for polygon in polygons {
        for &p in polygon.points() {
            include(uv(p))?;
        }
    }
    for coedge in loops.iter().flat_map(|l| l.coedges()) {
        let (_, range) = checker.model.edge(coedge.edge()).ok()?.curve()?;
        if !range.is_bounded() || range.length() <= 0.0 {
            return None;
        }
        match checker.model.curve2(coedge.pcurve()).ok()? {
            Curve2::Line { origin, direction } => {
                let dir = [direction.x, direction.y].map(Bound::of);
                for p in line_ends(uv(*origin), dir, range) {
                    include(p)?;
                }
            }
            Curve2::Nurbs(curve) => {
                let domain = curve.domain();
                if !domain.contains(range.lo()) || !domain.contains(range.hi()) {
                    return None;
                }
                // In the knot domain the rational basis is nonnegative,
                // so the positive-weight poles enclose the entire pcurve.
                for &p in curve.control_points() {
                    include(uv(p))?;
                }
            }
            Curve2::Circle { .. } | Curve2::Ellipse { .. } => return None,
        }
    }
    Some(extent)
}

/// Height above the plane, the four trim inequalities, the three
/// coordinates relative to the shared vertex and the positive weight.
type Coeff = [Bound; 9];

struct PlaneChart {
    origin: Vector,
    normal: Vector,
    dual: [Vector; 2],
    scale: Bound,
}

impl PlaneChart {
    fn new(frame: &Frame) -> Option<Self> {
        let x = [frame.x().x, frame.x().y, frame.x().z].map(Bound::of);
        let y = [frame.y().x, frame.y().y, frame.y().z].map(Bound::of);
        // Use the chart's exact spanning axes. Its stored z and the
        // rounded dot products of the frame need not be exactly dual.
        let normal = cross(x, y);
        let scale = dot(normal, normal);
        (scale.finite() && scale.lo > 0.0).then_some(Self {
            origin: point(frame.origin()),
            normal,
            dual: [cross(y, normal), cross(normal, x)],
            scale,
        })
    }

    fn coeff(&self, trim: &PlaneTrim, vertex: Vector, pole: Point3, weight: f64) -> Coeff {
        let pole = point(pole);
        let d = difference(pole, self.origin);
        let uv = self.dual.map(|axis| dot(d, axis));
        let [a, b, c, d_trim] = std::array::from_fn(|i| {
            trim.lines[i]
                .side(uv, self.scale)
                .sub(self.scale.mul(Bound::of(trim.minimum[i])))
        });
        let [x, y, z] = difference(pole, vertex);
        let w = Bound::of(weight);
        [dot(d, self.normal), a, b, c, d_trim, x, y, z, Bound::ONE].map(|x| x.mul(w))
    }
}

fn blend(a: Coeff, b: Coeff, t: Bound) -> Coeff {
    let complement = Bound::ONE.sub(t);
    std::array::from_fn(|i| a[i].mul(complement).add(b[i].mul(t)))
}

type Net = Vec<Vec<Coeff>>;

#[derive(Clone, Copy)]
struct Span {
    index: usize,
    ends: [f64; 2],
}

/// Bernstein coefficients on a single nonzero B-spline span. Replace
/// the de Boor parameter at successive levels by the blossom arguments:
/// p-j copies of the left end followed by j copies of the right. The
/// arguments may extrapolate the first or last span of an open surface.
fn bernstein(poles: &[Coeff], knots: &[f64], span: Span, degree: usize) -> Option<Vec<Coeff>> {
    let [lo, hi] = span.ends;
    let k = span.index.checked_sub(degree)?;
    (0..=degree)
        .map(|j| {
            let mut work = poles.to_vec();
            for level in 1..=degree {
                let t = if level <= degree - j { lo } else { hi };
                for i in (level..=degree).rev() {
                    let &a = knots.get(k + i)?;
                    let &b = knots.get(k + i + degree - level + 1)?;
                    let next = if t == a {
                        *work.get(i - 1)?
                    } else if t == b {
                        *work.get(i)?
                    } else {
                        let ratio = Bound::of(t)
                            .sub(Bound::of(a))
                            .div(Bound::of(b).sub(Bound::of(a)))?;
                        blend(*work.get(i - 1)?, *work.get(i)?, ratio)
                    };
                    *work.get_mut(i)? = next;
                }
            }
            work.pop()
        })
        .collect()
}

fn spans(knots: &[f64], degree: usize, extent: Bound) -> Option<Vec<Span>> {
    let lo = knots.get(degree)?;
    let high = knots.len().checked_sub(degree + 1)?;
    let hi = knots.get(high)?;
    if !knots.get(..degree)?.iter().all(|k| k == lo) || !knots.get(high..)?.iter().all(|k| k == hi)
    {
        return None;
    }
    Some(
        knots
            .windows(2)
            .enumerate()
            .skip(degree)
            .take(high - degree)
            .filter(|(_, pair)| pair[0] < pair[1])
            .map(|(index, pair)| Span {
                index,
                ends: [
                    if index == degree { extent.lo } else { pair[0] },
                    if index + 1 == high {
                        extent.hi
                    } else {
                        pair[1]
                    },
                ],
            })
            .collect(),
    )
}

fn transpose(net: &Net) -> Option<Net> {
    (0..net.first()?.len())
        .map(|i| net.iter().map(|row| row.get(i).copied()).collect())
        .collect()
}

fn patch(poles: &Net, knots: [&[f64]; 2], [u, v]: [Span; 2], [p, q]: [usize; 2]) -> Option<Net> {
    let by_v = poles
        .get(u.index.checked_sub(p)?..=u.index)?
        .iter()
        .map(|row| bernstein(row.get(v.index.checked_sub(q)?..=v.index)?, knots[1], v, q))
        .collect::<Option<Net>>()?;
    // Rows of the resulting patch follow v, columns follow u.
    transpose(&by_v)?
        .iter()
        .map(|col| bernstein(col, knots[0], u, p))
        .collect()
}

fn half(row: Vec<Coeff>) -> Option<[Vec<Coeff>; 2]> {
    let mut work = row;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for _ in 0..work.len() {
        left.push(*work.first()?);
        right.push(*work.last()?);
        work = work
            .windows(2)
            .map(|p| std::array::from_fn(|i| p[0][i].add(p[1][i]).mul(Bound::of(0.5))))
            .collect();
    }
    right.reverse();
    Some([left, right])
}

fn children(net: Net) -> Option<[Net; 2]> {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for row in net {
        let [a, b] = half(row)?;
        left.push(a);
        right.push(b);
    }
    // Alternate axes without carrying the chart coordinates. Every
    // subpatch in the full parameter rectangle is retained until proved.
    Some([transpose(&left)?, transpose(&right)?])
}

fn excludes_unshared_contact(net: &Net, tolerance_squared: Bound) -> Option<bool> {
    let mut hull = None;
    for coeff in net.iter().flatten() {
        let mut rational = [Bound::ZERO; 8];
        for (out, x) in rational.iter_mut().zip(coeff) {
            *out = x.div(coeff[8])?;
        }
        hull = Some(hull.map_or(rational, |h: [Bound; 8]| {
            std::array::from_fn(|i| h[i].hull(rational[i]))
        }));
    }
    let [height, a, b, c, d, x, y, z] = hull?;
    if height.lo > 0.0 || height.hi < 0.0 || [a, b, c, d].iter().any(|h| h.hi < 0.0) {
        return Some(true);
    }
    let distance_squared = [x, y, z].iter().fold(Bound::ZERO, |sum, axis| {
        let far = Bound::of(axis.lo.abs().max(axis.hi.abs()));
        sum.add(far.mul(far))
    });
    Some(distance_squared.finite() && distance_squared.hi <= tolerance_squared.lo)
}

pub(in crate::full) fn prove(
    checker: &Checker<'_>,
    pair: [(FaceId, &Surface); 2],
    meter: &mut Meter<'_>,
) -> Option<()> {
    let [(a, sa), (b, sb)] = pair;
    let (plane, frame, stripe, spline) = match (sa, sb) {
        (Surface::Plane { frame }, Surface::Nurbs(spline)) => (a, frame, b, spline),
        (Surface::Nurbs(spline), Surface::Plane { frame }) => (b, frame, a, spline),
        _ => return None,
    };
    if !checker.shared_edges(a, b).is_empty() {
        return None;
    }
    let [shared] = checker.shared_vertices(a, b)[..] else {
        return None;
    };
    let vertex = checker.model.vertex(shared).ok()?;
    let tolerance = Bound::of(vertex.tolerance());
    let squared = tolerance.mul(tolerance);
    if tolerance.lo <= 0.0 || !squared.finite() || squared.lo <= 0.0 {
        return None;
    }
    let trim = PlaneTrim::new(checker.model, checker, plane)?;
    let chart = PlaneChart::new(frame)?;
    enclose(
        spline,
        spline_extent(checker, stripe, spline)?,
        |pole, weight| chart.coeff(&trim, point(vertex.point()), pole, weight),
        squared,
        meter,
    )
}

fn enclose(
    spline: &NurbsSurface,
    [u_extent, v_extent]: [Bound; 2],
    coeff: impl Fn(Point3, f64) -> Coeff,
    tolerance_squared: Bound,
    meter: &mut Meter<'_>,
) -> Option<()> {
    let degree = spline.degree();
    if degree.iter().any(|&p| p > 3) || spline.closure() != [None; 2] {
        return None;
    }
    let knots = spline.knots();
    let u = spans(knots[0], degree[0], u_extent)?;
    let v = spans(knots[1], degree[1], v_extent)?;
    if u.is_empty() || v.is_empty() || u.len().checked_mul(v.len())? > MAX_SPANS {
        return None;
    }
    let [_, columns] = spline.counts();
    let poles = spline
        .control_points()
        .chunks_exact(columns)
        .zip(spline.weights().chunks_exact(columns))
        .map(|(row, weights)| {
            row.iter()
                .copied()
                .zip(weights.iter().copied())
                .map(|(p, w)| coeff(p, w))
                .collect()
        })
        .collect();
    let mut visited = 0;
    for &i in &u {
        for &j in &v {
            let mut pending = vec![(patch(&poles, knots, [i, j], degree)?, 0)];
            while let Some((net, depth)) = pending.pop() {
                if visited == MAX_CELLS {
                    return None;
                }
                visited += 1;
                meter.tick().ok()?;
                if excludes_unshared_contact(&net, tolerance_squared)? {
                    continue;
                }
                if depth == MAX_DEPTH {
                    return None;
                }
                pending.extend(children(net)?.map(|child| (child, depth + 1)));
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use arris_math::{Control, Stop};

    fn flat_patch() -> NurbsSurface {
        let knots = [vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]];
        let poles = [0.0, 1.0]
            .into_iter()
            .flat_map(|x| [0.0, 1.0].map(|y| Point3::new(x, y, 0.0)))
            .collect();
        NurbsSurface::new([1, 1], knots, poles, vec![1.0; 4]).unwrap()
    }

    #[test]
    fn depth_limit_leaves_a_contact_unresolved() {
        let spline = flat_patch();
        let mut meter = Meter::default();
        let result = enclose(
            &spline,
            spline.domain().map(Bound::from_interval),
            |point, weight| {
                // All cells are on the plane and inside the trim.
                // The shared vertex's ball cannot cover the full patch.
                let mut coeff = [Bound::ZERO; 9];
                coeff[5] = Bound::of(point.x);
                coeff[6] = Bound::of(point.y);
                coeff[8] = Bound::of(weight);
                coeff
            },
            Bound::of(0.25),
            &mut meter,
        );
        assert!(result.is_none());
        assert_eq!(meter.steps(), MAX_DEPTH as u64 + 1);
        assert!(meter.stopped().is_none());
    }

    #[test]
    fn cell_limit_leaves_a_long_contact_unresolved() {
        let spline = flat_patch();
        let extent = spline.domain().map(Bound::from_interval);
        let coeff = |point: Point3, weight| {
            let mut coeff = [Bound::ZERO; 9];
            let height = Bound::of(point.x - 0.25);
            coeff[0] = height;
            coeff[5] = Bound::of(point.x);
            coeff[6] = Bound::of(point.y / f64::from(1u32 << 20));
            coeff[7] = height;
            coeff[8] = Bound::of(weight);
            coeff
        };
        // The entire zero set lies on x=1/4. The enclosure can prove
        // that with working room in the radius, but a radius within
        // 2^-30 of the line exhausts the cell budget along its length.
        assert!(
            enclose(
                &spline,
                extent,
                coeff,
                Bound::of(0.25),
                &mut Meter::default()
            )
            .is_some()
        );
        let radius = 0.25 + 1.0 / f64::from(1u32 << 30);
        let mut meter = Meter::default();
        assert!(
            enclose(
                &spline,
                extent,
                coeff,
                Bound::of(radius * radius),
                &mut meter
            )
            .is_none()
        );
        assert_eq!(meter.steps(), MAX_CELLS as u64);
        assert!(meter.stopped().is_none());
    }

    #[test]
    fn span_limit_stops_before_visiting_any_cells() {
        let n = MAX_SPANS + 1;
        let mut knots: Vec<_> = (0..=n).map(|k| k as f64).collect();
        knots.insert(0, 0.0);
        knots.push(n as f64);
        let poles = (0..=n)
            .flat_map(|x| [0.0, 1.0].map(|y| Point3::new(x as f64, y, 1.0)))
            .collect();
        let spline = NurbsSurface::new(
            [1, 1],
            [knots, vec![0.0, 0.0, 1.0, 1.0]],
            poles,
            vec![1.0; (n + 1) * 2],
        )
        .unwrap();
        let mut meter = Meter::default();
        let result = enclose(
            &spline,
            spline.domain().map(Bound::from_interval),
            |_, _| panic!("the span limit precedes extraction"),
            Bound::ONE,
            &mut meter,
        );
        assert!(result.is_none());
        assert_eq!(meter.steps(), 0);
    }

    #[test]
    fn invalid_weight_bound_and_work_stop_preserve_uncertainty() {
        let spline = flat_patch();
        let extent = spline.domain().map(Bound::from_interval);
        for weight in [Bound::ZERO, Bound::of(f64::MIN_POSITIVE / 8.0)] {
            let mut meter = Meter::default();
            let result = enclose(
                &spline,
                extent,
                |_, _| {
                    let mut coeff = [Bound::ONE; 9];
                    coeff[8] = weight;
                    coeff
                },
                Bound::ONE,
                &mut meter,
            );
            assert!(result.is_none());
            assert_eq!(meter.steps(), 1);
        }

        let budget = Control::budget(0);
        let mut meter = Meter::new(&budget);
        assert!(
            enclose(
                &spline,
                extent,
                |_, _| [Bound::ONE; 9],
                Bound::ONE,
                &mut meter
            )
            .is_none()
        );
        assert_eq!(meter.stopped().unwrap().by, Stop::Budget);
        assert!(
            enclose(
                &spline,
                extent,
                |_, _| [Bound::ONE; 9],
                Bound::ONE,
                &mut Meter::default()
            )
            .is_some()
        );
    }
}
