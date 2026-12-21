//! Exact occurrence checks for the cardinal plate encoding in ADR-0153.

use super::decode::{add, cardinal, radial, ray};
use super::{Error, Result, TrimImage, TrimLoop, TrimLoopRole, TrimPosition, TrimReason, TrimUse};
use arris_geom::{Curve, Curve2, Surface};
use arris_math::{Frame, Interval, Meter, Point2, Point3, Vec2, Vec3};
use arris_topo::{Face, Model, Orientation};
use core::f64::consts::PI;

type Proof<T> = core::result::Result<T, TrimReason>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Chart {
    Plane,
    Rim { left: i8, right: i8, height: f64 },
    Generator { column: i8, low: f64, high: f64 },
}

#[derive(Debug)]
pub(super) enum Support {
    Plane {
        origin: Point3,
        normal: Vec3,
    },
    Wall {
        center: Point3,
        radius: f64,
        start: Vec2,
        sweep: i8,
        high: f64,
    },
}

fn axis(v: Vec3) -> bool {
    [
        Vec3::x(),
        -Vec3::x(),
        Vec3::y(),
        -Vec3::y(),
        Vec3::z(),
        -Vec3::z(),
    ]
    .contains(&v)
}

fn plane_frame(f: Frame) -> Proof<()> {
    (f.origin().coords.iter().all(|c| c.is_finite())
        && axis(*f.x())
        && axis(*f.z())
        && *f.y() == f.z().cross(&f.x())
        && axis(*f.y()))
    .then_some(())
    .ok_or(TrimReason::Support)
}

fn project(f: Frame, origin: Point3) -> Proof<Point2> {
    let point = Point2::from(f.vec_to_local(origin - f.origin()).xy());
    point
        .coords
        .iter()
        .all(|x| x.is_finite())
        .then_some(point)
        .ok_or(TrimReason::Arithmetic)
}

fn column(value: f64) -> Proof<i8> {
    (-4..=4)
        .find(|&k| f64::from(k) * PI == value)
        .ok_or(TrimReason::Range)
}

fn curve_use(
    surface: &Surface,
    curve: &Curve,
    uv: &Curve2,
    range: Interval,
    [a, b]: [Point3; 2],
    orientation: Orientation,
) -> Proof<(Chart, TrimImage)> {
    let (chart, image) = match *curve {
        Curve::Line { origin, direction } => {
            if !axis(*direction)
                || !range.lo().is_finite()
                || !range.hi().is_finite()
                || range.lo() >= range.hi()
            {
                return Err(TrimReason::Range);
            }
            for (p, t) in [(a, range.lo()), (b, range.hi())] {
                for i in 0..3 {
                    if add(origin[i], direction[i] * t)? != p[i] {
                        return Err(TrimReason::Endpoint);
                    }
                }
            }
            let Curve2::Line {
                origin: local,
                direction: tangent,
            } = uv
            else {
                return Err(TrimReason::Chart);
            };
            let chart = match *surface {
                Surface::Plane { frame } => {
                    plane_frame(frame)?;
                    let normal = (0..3)
                        .find(|&i| frame.z()[i] != 0.)
                        .ok_or(TrimReason::Support)?;
                    if origin[normal] != frame.origin()[normal] || direction[normal] != 0. {
                        return Err(TrimReason::Support);
                    }
                    if project(frame, origin)? != *local
                        || frame.vec_to_local(*direction).xy() != **tangent
                    {
                        return Err(TrimReason::Chart);
                    }
                    Chart::Plane
                }
                Surface::Cylinder { frame, radius } => {
                    cardinal(frame)?;
                    if direction != frame.z() || !radius.is_finite() || radius <= 0. {
                        return Err(TrimReason::Support);
                    }
                    let k = column(local.x)?;
                    if origin.xy() != radial(frame.origin(), radius, ray(frame, k))?.xy() {
                        return Err(TrimReason::Support);
                    }
                    let v = add(origin.z, -frame.origin().z)? * frame.z().z;
                    if **tangent != Vec2::y() || local.y != v {
                        return Err(TrimReason::Chart);
                    }
                    Chart::Generator {
                        column: k,
                        low: add(v, range.lo())?,
                        high: add(v, range.hi())?,
                    }
                }
                Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_) => return Err(TrimReason::Unsupported),
            };
            (chart, TrimImage::Line { start: a, end: b })
        }
        Curve::Circle {
            frame: circle,
            radius,
        } => {
            cardinal(circle)?;
            if !radius.is_finite() || radius <= 0. {
                return Err(TrimReason::Support);
            }
            let lo = column(range.lo())?;
            let hi = column(range.hi())?;
            let width = hi - lo;
            if ![1, 2].contains(&width) {
                return Err(TrimReason::Range);
            }
            let center = circle.origin();
            let start = ray(circle, lo);
            let end = ray(circle, hi);
            if radial(center, radius, start)? != a || radial(center, radius, end)? != b {
                return Err(TrimReason::Endpoint);
            }
            let chart = match *surface {
                Surface::Plane { frame } => {
                    cardinal(frame)?;
                    if frame.origin().z != center.z {
                        return Err(TrimReason::Support);
                    }
                    match uv {
                        Curve2::Circle {
                            frame: local,
                            radius: r,
                        } if *r == radius
                            && local.origin() == project(frame, center)?
                            && *local.x() == frame.vec_to_local(*circle.x()).xy()
                            && *local.y() == frame.vec_to_local(*circle.y()).xy() => {}
                        Curve2::Circle { .. }
                        | Curve2::Line { .. }
                        | Curve2::Ellipse { .. }
                        | Curve2::Nurbs(_) => return Err(TrimReason::Chart),
                    }
                    Chart::Plane
                }
                Surface::Cylinder { frame, radius: r } => {
                    cardinal(frame)?;
                    if r != radius || frame.origin().xy() != center.xy() || frame.z() != circle.z()
                    {
                        return Err(TrimReason::Support);
                    }
                    let height = add(center.z, -frame.origin().z)? * frame.z().z;
                    let Curve2::Line { origin, direction } = uv else {
                        return Err(TrimReason::Chart);
                    };
                    let left = column(origin.x)? + lo;
                    let right = left + width;
                    if **direction != Vec2::x()
                        || origin.y != height
                        || left < -4
                        || right > 4
                        || ray(frame, left) != start
                    {
                        return Err(TrimReason::Chart);
                    }
                    Chart::Rim {
                        left,
                        right,
                        height,
                    }
                }
                Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_) => return Err(TrimReason::Unsupported),
            };
            let sweep = if circle.z().z > 0. { width } else { -width };
            (
                chart,
                TrimImage::Arc {
                    center,
                    radius,
                    start,
                    end,
                    sweep,
                },
            )
        }
        Curve::Ellipse { .. } | Curve::Nurbs(_) => return Err(TrimReason::Unsupported),
    };
    Ok((
        chart,
        if orientation == Orientation::Forward {
            image
        } else {
            image.reversed()
        },
    ))
}

// Normalize to a common dyadic unit. The bound leaves room for both
// squared distances and their sum in i128.
fn dyadics<const N: usize>(values: [f64; N]) -> Proof<[i128; N]> {
    let parts = values.map(|x| {
        let bits = x.to_bits();
        let exp = ((bits >> 52) & 2047) as i32;
        let mant = (bits & ((1 << 52) - 1)) | if exp == 0 { 0 } else { 1 << 52 };
        let zeros = mant.trailing_zeros();
        let m = if mant == 0 {
            0
        } else {
            (mant >> zeros) as i128
        };
        (
            if x.is_sign_negative() { -m } else { m },
            exp.max(1) - 1075 + zeros as i32,
        )
    });
    let exp = parts
        .iter()
        .filter(|(m, _)| *m != 0)
        .map(|(_, e)| *e)
        .min()
        .unwrap_or(0);
    let mut out = [0; N];
    for ((m, e), dest) in parts.into_iter().zip(&mut out) {
        if m != 0 {
            let shift = (e - exp) as u32;
            if shift + m.unsigned_abs().ilog2() >= 61 {
                return Err(TrimReason::Arithmetic);
            }
            *dest = m << shift;
        }
    }
    Ok(out)
}

fn rectangle(uses: &[TrimUse], normal: Vec3) -> Proof<[Point3; 4]> {
    let bad = TrimReason::Boundary;
    let [a, b, c, d] = uses else {
        return Err(bad);
    };
    let mut points = [Point3::origin(); 4];
    let mut axes = [Vec3::zeros(); 4];
    for (i, u) in [a, b, c, d].into_iter().enumerate() {
        let TrimImage::Line { start, end } = u.image else {
            return Err(bad);
        };
        points[i] = start;
        axes[i] = (end - start).map(|v| if v == 0. { 0. } else { v.signum() });
        if !axis(axes[i]) {
            return Err(bad);
        }
    }
    if axes[0] != -axes[2] || axes[1] != -axes[3] || axes[0].cross(&axes[1]) != normal {
        return Err(bad);
    }
    Ok(points)
}

fn hole(uses: &[TrimUse], normal: Vec3, points: [Point3; 4]) -> Proof<(Point3, f64)> {
    let bad = TrimReason::Boundary;
    let ([first] | [first, _]) = uses else {
        return Err(bad);
    };
    let TrimImage::Arc { center, radius, .. } = first.image else {
        return Err(bad);
    };
    for (a, b) in uses.iter().zip(uses.iter().cycle().skip(1)) {
        let TrimImage::Arc {
            center: c,
            radius: r,
            end,
            sweep,
            ..
        } = a.image
        else {
            return Err(bad);
        };
        let TrimImage::Arc { start, .. } = b.image else {
            return Err(bad);
        };
        if c != center
            || r != radius
            || end != start
            || f64::from(sweep) * normal.z != -((2 / uses.len()) as f64)
        {
            return Err(bad);
        }
    }
    for i in 0..2 {
        let lo = points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let hi = points
            .iter()
            .map(|p| p[i])
            .fold(f64::NEG_INFINITY, f64::max);
        let [lo, hi, c, r] = dyadics([lo, hi, center[i], radius])?;
        if c - r <= lo || c + r >= hi {
            return Err(bad);
        }
    }
    Ok((center, radius))
}

fn inward_wall(charts: &[Chart], uses: &[TrimUse]) -> Proof<Support> {
    let bad = TrimReason::Boundary;
    let mut charts = <[Chart; 4]>::try_from(charts).map_err(|_| bad)?;
    let mut uses = <[TrimUse; 4]>::try_from(uses).map_err(|_| bad)?;
    let first = charts
        .iter()
        .enumerate()
        .filter_map(|(i, c)| match c {
            Chart::Rim { height, .. } => Some((i, *height)),
            Chart::Plane | Chart::Generator { .. } => None,
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or(bad)?
        .0;
    charts.rotate_left(first);
    uses.rotate_left(first);
    let [bottom, right_side, top, left_side] = charts;
    let Chart::Rim {
        left,
        right,
        height: low,
    } = bottom
    else {
        return Err(bad);
    };
    let Chart::Rim { height: high, .. } = top else {
        return Err(bad);
    };
    if low >= high
        || top
            != (Chart::Rim {
                left,
                right,
                height: high,
            })
        || right_side
            != (Chart::Generator {
                column: right,
                low,
                high,
            })
        || left_side
            != (Chart::Generator {
                column: left,
                low,
                high,
            })
        || uses.map(|u| u.edge.orientation)
            != [
                Orientation::Reversed,
                Orientation::Reversed,
                Orientation::Forward,
                Orientation::Forward,
            ]
    {
        return Err(bad);
    }
    let TrimImage::Arc {
        center,
        radius,
        start,
        sweep,
        ..
    } = uses[0].image
    else {
        return Err(bad);
    };
    let TrimImage::Arc { center: top, .. } = uses[2].image else {
        return Err(bad);
    };
    Ok(Support::Wall {
        center: Point3::new(center.x, center.y, center.z.min(top.z)),
        radius,
        start,
        sweep,
        high: center.z.max(top.z),
    })
}

pub(super) fn boundary(
    m: &Model,
    face: Face,
    position: TrimPosition,
    meter: &mut Meter<'_>,
) -> Result<(Support, Vec<TrimLoop>)> {
    let f = m.face(face.id)?;
    let surface = m.surface(f.surface())?;
    let invalid = |reason| Error::Uncertified(face.id.into(), reason);
    let bad = || invalid(TrimReason::Boundary);
    // Loop order is retained in the evidence. A cap can store a hole first.
    let mut outer = f
        .loops()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.coedges().len() == 4);
    let outer_index = outer.next().ok_or_else(bad)?.0;
    if outer.next().is_some() || f.loops().len() > 3 {
        return Err(bad());
    }
    let mut loops = Vec::new();
    let mut outer_charts = Vec::new();
    for (loop_index, l) in f.loops().iter().enumerate() {
        if loop_index != outer_index && !(1..=2).contains(&l.coedges().len()) {
            return Err(bad());
        }
        let mut uses = Vec::new();
        let mut ends = Vec::new();
        for (coedge, c) in l.coedges().iter().enumerate() {
            meter.tick()?;
            let position = TrimPosition {
                loop_index,
                coedge,
                ..position
            };
            let edge = c.edge_use().oriented_by(face.orientation);
            let e = m.edge(edge.id)?;
            let reject = |r| Error::Uncertified(edge.id.into(), r);
            let (curve, range) = e.curve().ok_or_else(|| reject(TrimReason::Unsupported))?;
            let (chart, image) = curve_use(
                surface,
                m.curve(curve)?,
                m.curve2(c.pcurve())?,
                range,
                [m.vertex(e.start())?.point(), m.vertex(e.end())?.point()],
                edge.orientation,
            )
            .map_err(reject)?;
            if loop_index == outer_index {
                outer_charts.push(chart);
            }
            ends.push(if c.orientation() == Orientation::Forward {
                (e.start(), e.end())
            } else {
                (e.end(), e.start())
            });
            uses.push(TrimUse {
                position,
                edge,
                image,
                opposite: position,
            });
        }
        if ends
            .iter()
            .zip(ends.iter().cycle().skip(1))
            .any(|(a, b)| a.1 != b.0)
        {
            return Err(bad());
        }
        loops.push(TrimLoop {
            role: if loop_index == outer_index {
                TrimLoopRole::Outer
            } else {
                TrimLoopRole::Inner
            },
            uses,
        });
    }
    let support = match *surface {
        Surface::Plane { frame } => {
            let normal = if face.orientation == Orientation::Forward {
                *frame.z()
            } else {
                -*frame.z()
            };
            if face.orientation == Orientation::Reversed {
                for l in &mut loops {
                    l.uses.reverse();
                }
            }
            let outer = loops.get(outer_index).ok_or_else(bad)?;
            let corners = rectangle(&outer.uses, normal).map_err(invalid)?;
            if loops.len() > 1 && normal.z == 0. {
                return Err(bad());
            }
            let holes: Vec<_> = loops
                .iter()
                .filter(|l| l.role == TrimLoopRole::Inner)
                .map(|l| hole(&l.uses, normal, corners))
                .collect::<Proof<_>>()
                .map_err(invalid)?;
            if let [(a, r), (b, s)] = holes.as_slice() {
                let [ax, bx, ay, by, r, s] =
                    dyadics([a.x, b.x, a.y, b.y, *r, *s]).map_err(invalid)?;
                let (dx, dy, sum) = (ax - bx, ay - by, r + s);
                if dx * dx + dy * dy <= sum * sum {
                    return Err(bad());
                }
            }
            Support::Plane {
                origin: frame.origin(),
                normal,
            }
        }
        Surface::Cylinder { .. } if face.orientation == Orientation::Reversed => {
            let [outer] = loops.as_mut_slice() else {
                return Err(bad());
            };
            let result = inward_wall(&outer_charts, &outer.uses).map_err(invalid)?;
            outer.uses.reverse();
            result
        }
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
        | Surface::Nurbs(_) => return Err(bad()),
    };
    Ok((support, loops))
}

#[cfg(test)]
#[path = "plate_tests.rs"]
mod tests;
