//! Outward bounds over clamped rational spline spans and their face trims.

use arris_geom::{Curve2, NurbsSurface};
use arris_math::{Interval, Meter, Point2, Point3, real};
use arris_topo::FaceId;

use super::super::Checker;

/// Bound the work on a refused pair, including its initial span extraction.
pub(super) const MAX_SPANS: usize = 256;
pub(super) const MAX_CELLS: usize = 4096;
pub(super) const MAX_DEPTH: usize = 64;

/// Closed interval with outward arithmetic on the stored binary input.
#[derive(Clone, Copy)]
pub(super) struct Bound {
    pub(super) lo: f64,
    pub(super) hi: f64,
}

impl Bound {
    pub(super) const ZERO: Self = Self::of(0.0);
    pub(super) const ONE: Self = Self::of(1.0);

    pub(super) const fn of(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    pub(super) fn from_interval(range: Interval) -> Self {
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

    pub(super) fn finite(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }

    pub(super) fn add(self, b: Self) -> Self {
        Self::rounded(self.lo + b.lo, self.hi + b.hi)
    }

    pub(super) fn sub(self, b: Self) -> Self {
        Self::rounded(self.lo - b.hi, self.hi - b.lo)
    }

    pub(super) fn mul(self, b: Self) -> Self {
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

    pub(super) fn div(self, positive: Self) -> Option<Self> {
        if !(positive.finite() && positive.lo > 0.0) {
            return None;
        }
        let bound = self.mul(Self::rounded(1.0 / positive.hi, 1.0 / positive.lo));
        bound.finite().then_some(bound)
    }

    pub(super) fn hull(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }

    pub(super) fn intersection(self, b: Self) -> Option<Self> {
        let overlap = Self {
            lo: self.lo.max(b.lo),
            hi: self.hi.min(b.hi),
        };
        overlap.finite().then_some(overlap)
    }

    pub(super) fn magnitude(self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
}

pub(super) type Vector = [Bound; 3];

pub(super) fn point(p: Point3) -> Vector {
    [p.x, p.y, p.z].map(Bound::of)
}

pub(super) fn uv(p: Point2) -> [Bound; 2] {
    [p.x, p.y].map(Bound::of)
}

pub(super) fn line_ends(origin: [Bound; 2], dir: [Bound; 2], range: Interval) -> [[Bound; 2]; 2] {
    [range.lo(), range.hi()]
        .map(|t| std::array::from_fn(|i| origin[i].add(dir[i].mul(Bound::of(t)))))
}

pub(super) fn difference(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i].sub(b[i]))
}

pub(super) fn dot(a: Vector, b: Vector) -> Bound {
    a.into_iter()
        .zip(b)
        .fold(Bound::ZERO, |sum, (x, y)| sum.add(x.mul(y)))
}

pub(super) fn cross(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j].mul(b[k]).sub(a[k].mul(b[j]))
    })
}

/// Enclose every trim, including the checker polygons and pcurve endpoints.
/// A rectangle containing each boundary and the checker polygons also
/// contains their interiors and any straight gaps between pcurve ends.
pub(super) fn trim_extent(checker: &Checker<'_>, face: FaceId) -> Option<[Bound; 2]> {
    let loops = checker.model.face(face).ok()?.loops();
    let polygons = checker.domains.get(&face)?.polygons();
    if loops.is_empty() || polygons.len() != loops.len() {
        return None;
    }
    let mut extent: Option<[Bound; 2]> = None;
    let mut include = |p: [Bound; 2]| {
        if !p.iter().all(|b| b.finite()) {
            return None;
        }
        extent = Some(extent.map_or(p, |old| std::array::from_fn(|i| old[i].hull(p[i]))));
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
    extent
}

fn blend<const N: usize>(a: [Bound; N], b: [Bound; N], t: Bound) -> [Bound; N] {
    let complement = Bound::ONE.sub(t);
    std::array::from_fn(|i| a[i].mul(complement).add(b[i].mul(t)))
}

pub(super) type Net<const N: usize> = Vec<Vec<[Bound; N]>>;

#[derive(Clone, Copy)]
struct Span {
    index: usize,
    ends: [f64; 2],
}

/// Bernstein coefficients on a single nonzero B-spline span. Replace
/// the de Boor parameter at successive levels by the blossom arguments:
/// p-j copies of the left end followed by j copies of the right. The
/// arguments may extrapolate the first or last span of an open surface.
fn bernstein<const N: usize>(
    poles: &[[Bound; N]],
    knots: &[f64],
    span: Span,
    degree: usize,
) -> Option<Vec<[Bound; N]>> {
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

fn transpose<const N: usize>(net: &Net<N>) -> Option<Net<N>> {
    (0..net.first()?.len())
        .map(|i| net.iter().map(|row| row.get(i).copied()).collect())
        .collect()
}

fn patch<const N: usize>(
    poles: &Net<N>,
    knots: [&[f64]; 2],
    [u, v]: [Span; 2],
    [p, q]: [usize; 2],
) -> Option<Net<N>> {
    let by_v = poles
        .get(u.index.checked_sub(p)?..=u.index)?
        .iter()
        .map(|row| bernstein(row.get(v.index.checked_sub(q)?..=v.index)?, knots[1], v, q))
        .collect::<Option<Net<N>>>()?;
    // Rows of the resulting patch follow v, columns follow u.
    transpose(&by_v)?
        .iter()
        .map(|col| bernstein(col, knots[0], u, p))
        .collect()
}

fn half<const N: usize>(row: Vec<[Bound; N]>) -> Option<[Vec<[Bound; N]>; 2]> {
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

fn children<const N: usize>(net: Net<N>) -> Option<[Net<N>; 2]> {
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

pub(super) fn enclose<const N: usize>(
    spline: &NurbsSurface,
    [u_extent, v_extent]: [Bound; 2],
    coeff: impl Fn(Point3, f64) -> [Bound; N],
    excludes: impl Fn(&Net<N>) -> Option<bool>,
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
                if excludes(&net)? {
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
