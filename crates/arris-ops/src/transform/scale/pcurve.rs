use std::collections::BTreeSet;

use arris_geom::{
    Curve2, FitError, NurbsCurve2, PCURVE_FIT_DEGREE, SECTION_FIT_FRACTION, Surface, fit_curve2,
};
use arris_math::{Frame2, Interval, Meter, Point2, RELATIVE_ROUNDING, UnitVec2, Vec2, real};
use arris_topo::{EdgeId, Model, Shape, SurfaceId};

use super::unrepresentable;
use crate::OpError;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Chart {
    Identity,
    Plane,
    Axial,
}

impl Chart {
    pub(super) fn of(surface: &Surface) -> Self {
        match surface {
            Surface::Plane { .. } => Self::Plane,
            Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone { .. } => {
                Self::Axial
            }
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Nurbs(_) => Self::Identity,
        }
    }

    pub(super) fn factors(self, factor: f64) -> Vec2 {
        match self {
            Self::Identity => Vec2::new(1.0, 1.0),
            Self::Plane => Vec2::new(factor, factor),
            Self::Axial => Vec2::new(1.0, factor),
        }
    }
}

/// Uses of a source pcurve that agree on the chart and parameter maps.
/// Their union range lets a single image serve all of the uses.
pub(super) struct Uses {
    pub(super) old_range: Interval,
    pub(super) range: Interval,
    pub(super) surfaces: BTreeSet<SurfaceId>,
    pub(super) edges: BTreeSet<EdgeId>,
}

pub(super) struct Parameters {
    pub(super) chart: Vec2,
    pub(super) edge: f64,
}

impl Uses {
    pub(super) fn image(
        &self,
        model: &Model,
        old: &Curve2,
        parameters: Parameters,
        source: Shape,
        fit_precision: f64,
        meter: &mut Meter<'_>,
    ) -> Result<(Curve2, f64), OpError> {
        let Parameters {
            chart: factors,
            edge: parameter,
        } = parameters;
        let map = |p: Point2| Point2::from(p.coords.component_mul(&factors));
        let expected = |t| {
            let old_t = if t == self.range.lo() {
                self.old_range.lo()
            } else if t == self.range.hi() {
                self.old_range.hi()
            } else {
                t / parameter
            };
            map(old.point(old_t))
        };
        let finite = |p: Point2| {
            p.coords
                .iter()
                .all(|c| c.is_finite())
                .then_some(p)
                .ok_or_else(|| unrepresentable(source))
        };
        let exact = match old {
            Curve2::Line { origin, direction } => {
                let origin = finite(map(*origin))?;
                if factors.x == parameter && factors.y == parameter {
                    return Ok((
                        Curve2::Line {
                            origin,
                            direction: *direction,
                        },
                        0.0,
                    ));
                }
                let derivative = direction.component_mul(&(factors / parameter));
                let speed = real::hypot(derivative.x, derivative.y);
                if (speed - 1.0).abs() <= RELATIVE_ROUNDING {
                    Curve2::Line {
                        origin,
                        direction: UnitVec2::new_unchecked(derivative / speed),
                    }
                } else {
                    let lo = finite(map(old.point(self.old_range.lo())))?;
                    let hi = finite(map(old.point(self.old_range.hi())))?;
                    if lo == hi {
                        return Err(unrepresentable(source));
                    }
                    Curve2::Nurbs(
                        NurbsCurve2::new(
                            1,
                            vec![
                                self.range.lo(),
                                self.range.lo(),
                                self.range.hi(),
                                self.range.hi(),
                            ],
                            vec![lo, hi],
                            vec![1.0; 2],
                        )
                        .map_err(|_| unrepresentable(source))?,
                    )
                }
            }
            Curve2::Circle { frame, radius } => {
                if let Some(conic) = (parameter == 1.0)
                    .then(|| map_conic(*frame, *radius, *radius, factors))
                    .flatten()
                {
                    conic
                } else {
                    return self.fit(model, expected, source, fit_precision, meter);
                }
            }
            Curve2::Ellipse {
                frame,
                major_radius,
                minor_radius,
            } => {
                if let Some(conic) = (parameter == 1.0)
                    .then(|| map_conic(*frame, *major_radius, *minor_radius, factors))
                    .flatten()
                {
                    conic
                } else {
                    return self.fit(model, expected, source, fit_precision, meter);
                }
            }
            Curve2::Nurbs(curve) => {
                let points = curve
                    .control_points()
                    .iter()
                    .map(|&p| {
                        meter.tick()?;
                        finite(map(p))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let knots: Vec<_> = curve.knots().iter().map(|&k| k * parameter).collect();
                if curve
                    .knots()
                    .windows(2)
                    .zip(knots.windows(2))
                    .any(|(before, after)| before[0] < before[1] && after[0] >= after[1])
                {
                    return Err(unrepresentable(source));
                }
                let image =
                    NurbsCurve2::new(curve.degree(), knots, points, curve.weights().to_vec())
                        .map_err(|_| unrepresentable(source))?;
                // Detecting a periodic knot vector takes rounding into account.
                // Its period in the new units may differ by an ulp from a
                // single multiplication, but it must still wrap.
                if image.period().is_some() != curve.period().is_some() {
                    return Err(unrepresentable(source));
                }
                Curve2::Nurbs(image)
            }
        };
        Ok((exact, 0.0))
    }

    fn fit(
        &self,
        model: &Model,
        expected: impl Fn(f64) -> Point2,
        source: Shape,
        fit_precision: f64,
        meter: &mut Meter<'_>,
    ) -> Result<(Curve2, f64), OpError> {
        let surfaces = self
            .surfaces
            .iter()
            .map(|&id| model.surface(id))
            .collect::<Result<Vec<_>, _>>()?;
        // fit_curve2's deviation callback also sees unsuccessful refinements.
        // A refinement's final check is held to half the target, so the
        // target bounds the fit between check samples as well.
        let target = SECTION_FIT_FRACTION * fit_precision;
        let deviation = |t, q: Point2| {
            let p = expected(t);
            surfaces
                .iter()
                .map(|s| (s.point(q.x, q.y) - s.point(p.x, p.y)).norm())
                .try_fold(0.0_f64, |max, d| d.is_finite().then_some(max.max(d)))
                .unwrap_or(f64::INFINITY)
        };
        let spline = fit_curve2(
            &expected,
            self.range,
            PCURVE_FIT_DEGREE,
            deviation,
            target,
            meter,
        )
        .map_err(|err| match err {
            FitError::Interrupted(stop) => OpError::Interrupted(stop),
            FitError::Degenerate(_)
            | FitError::InvalidTolerance(_)
            | FitError::NonFinite { .. }
            | FitError::Diverged { .. } => unrepresentable(source),
        })?;

        // Read the successful fit at the checker's sample density. The fit
        // target also bounds the deviation between fit samples.
        let mut measured = 0.0_f64;
        let samples = model.precision().check_samples.max(2);
        for i in 0..samples {
            meter.tick()?;
            let t = self.range.lerp(i as f64 / (samples - 1) as f64);
            measured = measured.max(deviation(t, spline.eval(t).point));
        }
        let allowance = measured.max(target);
        if !allowance.is_finite() {
            return Err(unrepresentable(source));
        }
        Ok((Curve2::Nurbs(spline), allowance))
    }
}

/// A conic can keep its parameter only if the mapped cosine and sine
/// vectors are an orthogonal pair and the cosine vector is still the major
/// one. Rotating or swapping the axes would change the parameter.
fn map_conic(frame: Frame2, a: f64, b: f64, factors: Vec2) -> Option<Curve2> {
    let origin = Point2::from(frame.origin().coords.component_mul(&factors));
    let x = frame.x().component_mul(&factors);
    let y = frame.y().component_mul(&factors);
    let (x, y, a, b) = if factors.x == factors.y {
        (
            frame.x().into_inner(),
            frame.y().into_inner(),
            a * factors.x,
            b * factors.y,
        )
    } else {
        let (sx, sy) = (real::hypot(x.x, x.y), real::hypot(y.x, y.y));
        (x / sx, y / sy, a * sx, b * sy)
    };
    if !(a.is_finite() && b.is_finite() && a >= b && b > 0.0) {
        return None;
    }
    let frame = Frame2::from_orthonormal(origin, x, y).ok()?;
    Some(if a == b {
        Curve2::Circle { frame, radius: a }
    } else {
        Curve2::Ellipse {
            frame,
            major_radius: a,
            minor_radius: b,
        }
    })
}

#[cfg(test)]
mod tests {
    use arris_math::{Control, Frame, Handedness, Precision, Stop};
    use arris_topo::{Edge, EdgeId};

    use super::*;

    #[test]
    fn an_oblique_conic_on_an_axial_chart_fits_at_the_same_parameter() {
        let mut m = Model::default();
        let cylinder = Surface::Cylinder {
            frame: Frame::world(),
            radius: 3.0,
        };
        let surface = m.add_surface(cylinder.clone());
        let range = Interval::new(0.25, 4.0).unwrap();
        let uses = Uses {
            old_range: range,
            range,
            surfaces: BTreeSet::from([surface]),
            edges: BTreeSet::new(),
        };
        let trim = Curve2::Ellipse {
            frame: Frame2::new(
                Point2::new(3.0, -0.5),
                Vec2::new(1.0, 1.0),
                Handedness::Left,
            )
            .unwrap(),
            major_radius: 1.5,
            minor_radius: 0.75,
        };
        let factors = Vec2::new(1.0, 1.5);
        let source = Edge::forward(EdgeId::new(0, 0)).shape();
        let (image, allowance) = uses
            .image(
                &m,
                &trim,
                Parameters {
                    chart: factors,
                    edge: 1.0,
                },
                source,
                m.precision().default_tolerance,
                &mut Meter::default(),
            )
            .unwrap();
        assert!(matches!(image, Curve2::Nurbs(_)));
        let mapped = |t| Point2::from(trim.point(t).coords.component_mul(&factors));
        assert_eq!(image.point(range.lo()), mapped(range.lo()));
        assert_eq!(image.point(range.hi()), mapped(range.hi()));
        for i in 0..=128 {
            let t = range.lerp(f64::from(i) / 128.0);
            let (before, fitted) = (mapped(t), image.point(t));
            let delta = cylinder.point(before.x, before.y) - cylinder.point(fitted.x, fitted.y);
            assert!(
                delta.norm() <= allowance,
                "t={t}, deviation={}",
                delta.norm()
            );
        }
        let stopped = uses
            .image(
                &m,
                &trim,
                Parameters {
                    chart: factors,
                    edge: 1.0,
                },
                source,
                m.precision().default_tolerance,
                &mut Meter::new(&Control::budget(8)),
            )
            .unwrap_err();
        assert!(
            matches!(stopped, OpError::Interrupted(stop) if stop.by == Stop::Budget && stop.steps == 8)
        );
    }

    #[test]
    fn a_line_with_changed_chart_speed_maps_to_an_exact_linear_spline() {
        let factor = 2.0;
        let old_range = Interval::new(1.0, 3.0).unwrap();
        let range = Interval::new(2.0, 6.0).unwrap();
        let uses = Uses {
            old_range,
            range,
            surfaces: BTreeSet::new(),
            edges: BTreeSet::new(),
        };
        let trim = Curve2::along_u(1.0);
        let source = Edge::forward(EdgeId::new(0, 0)).shape();
        let (image, allowance) = uses
            .image(
                &Model::default(),
                &trim,
                Parameters {
                    chart: Vec2::new(1.0, factor),
                    edge: factor,
                },
                source,
                Precision::DEFAULT.default_tolerance,
                &mut Meter::default(),
            )
            .unwrap();
        assert_eq!(allowance, 0.0);
        let Curve2::Nurbs(spline) = image else {
            panic!("expected an exact spline");
        };
        assert_eq!(spline.degree(), 1);
        assert_eq!(spline.domain(), range);
        assert_eq!(spline.eval(4.0).point, Point2::new(2.0, 2.0));
    }
}
