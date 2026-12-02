use arris_geom::{Curve, NurbsCurve, NurbsSurface, Surface};
use arris_math::{Frame, Meter, Point3, RELATIVE_ROUNDING};
use arris_topo::Shape;

use super::unrepresentable;
use crate::OpError;

/// World-space scale and the largest image coordinate or length involved
/// in evaluating its curves and surfaces.
pub(super) struct Geometry {
    pub(super) factor: f64,
    magnitude: f64,
}

impl Geometry {
    pub(super) fn new(factor: f64) -> Self {
        Self {
            factor,
            magnitude: 0.0,
        }
    }

    pub(super) fn rounding(&self) -> f64 {
        RELATIVE_ROUNDING * self.magnitude
    }

    pub(super) fn observe(&mut self, quantity: f64, source: Shape) -> Result<(), OpError> {
        if !quantity.is_finite() {
            return Err(unrepresentable(source));
        }
        self.magnitude = self.magnitude.max(quantity.abs());
        Ok(())
    }

    pub(super) fn point(&mut self, point: Point3, source: Shape) -> Result<Point3, OpError> {
        let image = Point3::from(point.coords * self.factor);
        for &coord in &image.coords {
            self.observe(coord, source)?;
        }
        Ok(image)
    }

    fn length(&mut self, length: f64, source: Shape) -> Result<f64, OpError> {
        let image = length * self.factor;
        self.observe(image, source)?;
        if image == 0.0 && length != 0.0 {
            return Err(unrepresentable(source));
        }
        Ok(image)
    }

    fn frame(&mut self, frame: Frame, source: Shape) -> Result<Frame, OpError> {
        Ok(frame.with_origin(self.point(frame.origin(), source)?))
    }

    pub(super) fn curve(
        &mut self,
        old: &Curve,
        source: Shape,
        meter: &mut Meter<'_>,
    ) -> Result<Curve, OpError> {
        Ok(match *old {
            Curve::Line { origin, direction } => Curve::Line {
                origin: self.point(origin, source)?,
                direction,
            },
            Curve::Circle { frame, radius } => Curve::Circle {
                frame: self.frame(frame, source)?,
                radius: self.length(radius, source)?,
            },
            Curve::Ellipse {
                frame,
                major_radius,
                minor_radius,
            } => Curve::Ellipse {
                frame: self.frame(frame, source)?,
                major_radius: self.length(major_radius, source)?,
                minor_radius: self.length(minor_radius, source)?,
            },
            Curve::Nurbs(ref curve) => {
                let points = curve
                    .control_points()
                    .iter()
                    .map(|&p| {
                        meter.tick()?;
                        self.point(p, source)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let image = NurbsCurve::new(
                    curve.degree(),
                    curve.knots().to_vec(),
                    points,
                    curve.weights().to_vec(),
                )
                .map_err(|_| unrepresentable(source))?;
                if image.period() != curve.period() {
                    return Err(unrepresentable(source));
                }
                Curve::Nurbs(image)
            }
        })
    }

    pub(super) fn surface(
        &mut self,
        old: &Surface,
        source: Shape,
        meter: &mut Meter<'_>,
    ) -> Result<Surface, OpError> {
        Ok(match *old {
            Surface::Plane { frame } => Surface::Plane {
                frame: self.frame(frame, source)?,
            },
            Surface::Cylinder { frame, radius } => Surface::Cylinder {
                frame: self.frame(frame, source)?,
                radius: self.length(radius, source)?,
            },
            Surface::EllipticCylinder {
                frame,
                major_radius,
                minor_radius,
            } => Surface::EllipticCylinder {
                frame: self.frame(frame, source)?,
                major_radius: self.length(major_radius, source)?,
                minor_radius: self.length(minor_radius, source)?,
            },
            Surface::Cone {
                frame,
                radius,
                half_angle,
            } => Surface::Cone {
                frame: self.frame(frame, source)?,
                radius: self.length(radius, source)?,
                half_angle,
            },
            Surface::Sphere { frame, radius } => Surface::Sphere {
                frame: self.frame(frame, source)?,
                radius: self.length(radius, source)?,
            },
            Surface::Torus {
                frame,
                major_radius,
                minor_radius,
            } => Surface::Torus {
                frame: self.frame(frame, source)?,
                major_radius: self.length(major_radius, source)?,
                minor_radius: self.length(minor_radius, source)?,
            },
            Surface::Nurbs(ref surface) => {
                let points = surface
                    .control_points()
                    .iter()
                    .map(|&p| {
                        meter.tick()?;
                        self.point(p, source)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let image = NurbsSurface::new(
                    surface.degree(),
                    surface.knots().map(<[f64]>::to_vec),
                    points,
                    surface.weights().to_vec(),
                )
                .map_err(|_| unrepresentable(source))?;
                if image.period() != surface.period() || image.closure() != surface.closure() {
                    return Err(unrepresentable(source));
                }
                Surface::Nurbs(image)
            }
        })
    }
}
