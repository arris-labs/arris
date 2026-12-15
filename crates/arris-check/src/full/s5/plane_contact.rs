//! An outward enclosure of a refused plane–NURBS section at a shared vertex.

use arris_geom::{Curve2, Surface};
use arris_math::{Frame, Meter, Point3};
use arris_topo::{FaceId, Model};

use super::super::Checker;
use super::patch_contact::{
    Bound, Net, Vector, cross, difference, dot, enclose, line_ends, point, trim_extent, uv,
};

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

fn excludes_unshared_contact(net: &Net<9>, tolerance_squared: Bound) -> Option<bool> {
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
        {
            let extent = trim_extent(checker, stripe)?;
            let domains = spline.domain().map(Bound::from_interval);
            std::array::from_fn(|i| domains[i].hull(extent[i]))
        },
        |pole, weight| chart.coeff(&trim, point(vertex.point()), pole, weight),
        |net| excludes_unshared_contact(net, squared),
        meter,
    )
}

#[cfg(test)]
mod tests {
    use super::super::patch_contact::{MAX_CELLS, MAX_DEPTH, MAX_SPANS};
    use super::*;
    use arris_geom::NurbsSurface;
    use arris_math::{Control, Stop};

    fn enclose(
        spline: &NurbsSurface,
        extent: [Bound; 2],
        coeff: impl Fn(Point3, f64) -> Coeff,
        squared: Bound,
        meter: &mut Meter<'_>,
    ) -> Option<()> {
        super::enclose(
            spline,
            extent,
            coeff,
            |net| excludes_unshared_contact(net, squared),
            meter,
        )
    }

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
