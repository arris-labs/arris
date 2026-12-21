//! ADR-0152. Chart coordinates follow the stored curve, world intervals
//! follow the effective traversal of this occurrence.

use arris_geom::{Curve, Curve2, Surface};
use arris_math::{Frame, Interval, Point2, Point3, Vec2, Vec3};
use arris_topo::Orientation;
use core::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    Unsupported,
    Arithmetic,
    Support,
    Endpoint,
    Range,
    Chart,
    Boundary,
    Pairing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Image {
    Line {
        start: Point3,
        end: Point3,
    },
    Arc {
        center: Point3,
        radius: f64,
        start: Vec2,
        end: Vec2,
        // Signed half turns about world +Z, including full turns.
        sweep: i8,
    },
}

impl Image {
    pub(super) fn reversed(self) -> Self {
        match self {
            Self::Line { start, end } => Self::Line {
                start: end,
                end: start,
            },
            Self::Arc {
                center,
                radius,
                start,
                end,
                sweep,
            } => Self::Arc {
                center,
                radius,
                start: end,
                end: start,
                sweep: -sweep,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Chart {
    Cap,
    Rim { left: i8, right: i8, v: f64 },
    Generator { column: i8, height: f64 },
}

type Result<T> = core::result::Result<T, Failure>;

// Knuth TwoSum. A rounded endpoint is insufficient even when both
// representations of the endpoint round to the same binary64 value.
fn add(a: f64, b: f64) -> Result<f64> {
    let s = a + b;
    let v = s - a;
    let residual = (a - (s - v)) + (b - v);
    if s.is_finite() && residual == 0. {
        Ok(s)
    } else {
        Err(Failure::Arithmetic)
    }
}

fn cardinal(f: Frame) -> Result<()> {
    let x = *f.x();
    let z = *f.z();
    if f.origin().coords.iter().all(|c| c.is_finite())
        && (z == Vec3::z() || z == -Vec3::z())
        && [Vec3::x(), -Vec3::x(), Vec3::y(), -Vec3::y()].contains(&x)
        && *f.y() == z.cross(&x)
    {
        Ok(())
    } else {
        Err(Failure::Support)
    }
}

fn radial(center: Point3, radius: f64, ray: Vec2) -> Result<Point3> {
    Ok(Point3::new(
        add(center.x, radius * ray.x)?,
        add(center.y, radius * ray.y)?,
        center.z,
    ))
}

// P has 50 significant bits. All nine products are distinct and exact.
fn column(p: &Curve2, tangent: Vec2, v: f64) -> Result<i8> {
    match p {
        Curve2::Line { origin, direction } if **direction == tangent && origin.y == v => (-4i8..=4)
            .find(|&k| f64::from(k) * PI == origin.x)
            .ok_or(Failure::Chart),
        Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Ellipse { .. } | Curve2::Nurbs(_) => {
            Err(Failure::Chart)
        }
    }
}

fn ray(f: Frame, k: i8) -> Vec2 {
    if k % 2 == 0 { f.x().xy() } else { -f.x().xy() }
}

fn rim_chart(surface: &Surface, p: &Curve2, circle: Frame, r: f64, width: i8) -> Result<Chart> {
    let c = circle.origin();
    match *surface {
        Surface::Plane { frame } => {
            cardinal(frame)?;
            if frame.origin() != c || frame.z() != circle.z() {
                return Err(Failure::Support);
            }
            match p {
                Curve2::Circle { frame: uv, radius }
                    if *radius == r
                        && uv.origin() == Point2::origin()
                        && *uv.x() == frame.vec_to_local(*circle.x()).xy()
                        && *uv.y() == frame.vec_to_local(*circle.y()).xy() =>
                {
                    Ok(Chart::Cap)
                }
                Curve2::Circle { .. }
                | Curve2::Line { .. }
                | Curve2::Ellipse { .. }
                | Curve2::Nurbs(_) => Err(Failure::Chart),
            }
        }
        Surface::Cylinder { frame, radius } => {
            cardinal(frame)?;
            if radius != r || frame.z() != circle.z() || frame.origin().xy() != c.xy() {
                return Err(Failure::Support);
            }
            let v = add(c.z, -frame.origin().z)? * frame.z().z;
            let left = column(p, Vec2::x(), v)?;
            let right = left + width;
            if right > 4 || ray(frame, left) != circle.x().xy() {
                return Err(Failure::Chart);
            }
            Ok(Chart::Rim { left, right, v })
        }
        Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Nurbs(_) => Err(Failure::Unsupported),
    }
}

pub(super) fn decode(
    surface: &Surface,
    curve: &Curve,
    p: &Curve2,
    range: Interval,
    [a, b]: [Point3; 2],
    direction: Orientation,
) -> Result<(Chart, Image)> {
    if range.lo() != 0. {
        return Err(Failure::Range);
    }
    let (chart, image) = match *curve {
        Curve::Circle { frame, radius } => {
            cardinal(frame)?;
            if !radius.is_finite() || radius <= 0. {
                return Err(Failure::Support);
            }
            let width = match range.hi() {
                PI => 1,
                TAU => 2,
                _ => return Err(Failure::Range),
            };
            let center = frame.origin();
            let start = frame.x().xy();
            let end = ray(frame, width);
            if radial(center, radius, start)? != a || radial(center, radius, end)? != b {
                return Err(Failure::Endpoint);
            }
            let chart = rim_chart(surface, p, frame, radius, width)?;
            let sweep = if frame.z().z > 0. { width } else { -width };
            (
                chart,
                Image::Arc {
                    center,
                    radius,
                    start,
                    end,
                    sweep,
                },
            )
        }
        Curve::Line { origin, direction } => {
            let (f, r) = match *surface {
                Surface::Cylinder { frame, radius } => (frame, radius),
                Surface::Plane { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Nurbs(_) => return Err(Failure::Unsupported),
            };
            cardinal(f)?;
            if !r.is_finite() || r <= 0. || direction != f.z() {
                return Err(Failure::Support);
            }
            let column = column(p, Vec2::y(), 0.)?;
            if origin != a || a != radial(f.origin(), r, ray(f, column))? || b.xy() != a.xy() {
                return Err(Failure::Endpoint);
            }
            let height = add(b.z, -a.z)? * f.z().z;
            if height <= 0. || height != range.hi() {
                return Err(Failure::Range);
            }
            (
                Chart::Generator { column, height },
                Image::Line { start: a, end: b },
            )
        }
        Curve::Ellipse { .. } | Curve::Nurbs(_) => return Err(Failure::Unsupported),
    };
    Ok((
        chart,
        match direction {
            Orientation::Forward => image,
            Orientation::Reversed => image.reversed(),
        },
    ))
}

#[cfg(test)]
mod tests;
