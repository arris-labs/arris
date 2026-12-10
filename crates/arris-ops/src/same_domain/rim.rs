use core::f64::consts::TAU;

use arris_geom::{Curve, Curve2, Surface};
use arris_math::{Frame, Interval, Meter, RELATIVE_ROUNDING, Vec3};
use arris_topo::entity::EdgeGeometry;
use arris_topo::{EdgeId, FaceId, Model, VertexId};

use super::chart::{
    certified_cylinder, circle_basis, curve_span, near, oriented, phase, same_circle, sense,
    turn_shift,
};
use super::{ChartCurve, Draft, Incidence, Use};
use crate::error::OpError;

pub(super) struct Join {
    pub edges: [EdgeId; 2],
    pub geometry: EdgeGeometry,
    pub ends: [VertexId; 2],
    pub tolerance: f64,
    pub uses: [JoinedUse; 2],
}

pub(super) struct JoinedUse {
    pub face: FaceId,
    pub loop_index: usize,
    pub index: usize,
    pub image: Use,
}

pub(super) fn join(
    m: &Model,
    draft: &Draft,
    incidence: &Incidence,
    wall: FaceId,
    junction: VertexId,
    meter: &mut Meter<'_>,
) -> Result<Option<Join>, OpError> {
    let Some(edges) = incidence.edges.get(&junction) else {
        return Ok(None);
    };
    if edges.len() != 2 {
        return Ok(None);
    }
    let (Some(&a), Some(&b)) = (edges.first(), edges.last()) else {
        return Ok(None);
    };
    let [a_edge, b_edge] = [&draft.edges[&a], &draft.edges[&b]];
    let [a_faces, b_faces] = [&incidence.faces[&a], &incidence.faces[&b]];
    let &[f, g] = a_faces.as_slice() else {
        return Ok(None);
    };
    if a_faces != b_faces || f == g || !a_faces.contains(&wall) {
        return Ok(None);
    }
    let (
        Some((
            a_curve @ Curve::Circle {
                frame: af,
                radius: ar,
            },
            a_range,
        )),
        Some((
            b_curve @ Curve::Circle {
                frame: bf,
                radius: br,
            },
            b_range,
        )),
    ) = (curve_span(m, a_edge)?, curve_span(m, b_edge)?)
    else {
        return Ok(None);
    };
    if !same_circle(af, *ar, bf, *br)
        || a_edge.ends[0] == a_edge.ends[1]
        || b_edge.ends[0] == b_edge.ends[1]
    {
        return Ok(None);
    }
    let Some(a_junction) = a_edge.ends.iter().position(|v| *v == junction) else {
        return Ok(None);
    };
    let Some(b_junction) = b_edge.ends.iter().position(|v| *v == junction) else {
        return Ok(None);
    };
    let sign = sense(af, bf);
    let phase = phase(af, bf);
    let a_t = [a_range.lo(), a_range.hi()];
    let b_t = [b_range.lo(), b_range.hi()];
    let map = |t: f64| sign * t + phase;
    let lift = turn_shift(a_t[a_junction], map(b_t[b_junction]));
    let b_mapped = b_t.map(|t| map(t) + lift);
    let scale = a_t[a_junction].abs() + b_t[b_junction].abs() + phase.abs() + lift.abs();
    if !near(a_t[a_junction] - b_mapped[b_junction], scale)
        || (a_junction == b_junction) == (sign > 0.0)
    {
        return Ok(None);
    }
    let ends = if a_junction == 1 {
        [a_edge.ends[0], b_edge.ends[1 - b_junction]]
    } else {
        [b_edge.ends[1 - b_junction], a_edge.ends[1]]
    };
    let (lo, hi) = if a_junction == 1 {
        (a_range.lo(), b_mapped[1 - b_junction])
    } else {
        (b_mapped[1 - b_junction], a_range.hi())
    };
    let Ok(range) = Interval::new(lo, hi) else {
        return Ok(None);
    };
    if ends[0] == ends[1]
        || !range.is_bounded()
        || range.length() >= TAU - RELATIVE_ROUNDING * (lo.abs() + hi.abs() + TAU)
    {
        return Ok(None);
    }

    let mut uses = Vec::new();
    let mut tolerance = a_edge.tolerance.max(b_edge.tolerance);
    for id in [f, g] {
        let face = &draft.faces[&id];
        let surface = m.surface(face.surface)?;
        let Some((loop_index, index)) = adjacent(&face.loops, [a, b], meter)? else {
            return Ok(None);
        };
        let walk = &face.loops[loop_index];
        let pair = [&walk[index], &walk[(index + 1) % walk.len()]];
        let [a_use, b_use] = if pair[0].edge == a {
            pair
        } else {
            [pair[1], pair[0]]
        };
        if (a_use.orientation == b_use.orientation) != (sign > 0.0) {
            return Ok(None);
        }
        let from_a = a_use.pcurve.get(m)?;
        let from_b = b_use.pcurve.get(m)?;
        if certified(surface, b_curve, b_range, from_b).is_none() {
            return Ok(None);
        }
        let Some(gap) = certified(surface, a_curve, range, from_a) else {
            return Ok(None);
        };
        // On the cylinder, extending the representative must agree with the
        // old use in the same written chart, including its whole-turn lift.
        if !b_t.into_iter().zip(b_mapped).all(|(old, new)| {
            let p = from_b.point(old);
            let q = from_a.point(new);
            near(
                (p - q).norm(),
                p.coords.norm() + q.coords.norm() + old.abs() + new.abs(),
            )
        }) {
            return Ok(None);
        }
        let start = if pair[0].edge == a {
            a_edge.ends
        } else {
            b_edge.ends
        };
        if oriented(start, pair[0].orientation)[0] != oriented(ends, a_use.orientation)[0] {
            return Ok(None);
        }
        tolerance = tolerance.max(gap).max(face.tolerance);
        uses.push(JoinedUse {
            face: id,
            loop_index,
            index,
            image: Use {
                edge: a,
                orientation: a_use.orientation,
                pcurve: ChartCurve::Mapped {
                    curve: from_a.clone(),
                    gap,
                },
            },
        });
    }
    let Ok(uses) = uses.try_into() else {
        return Ok(None);
    };
    let EdgeGeometry::Curve { curve, .. } = a_edge.geometry else {
        return Ok(None);
    };
    Ok(Some(Join {
        edges: [a, b],
        geometry: EdgeGeometry::Curve { curve, range },
        ends,
        tolerance,
        uses,
    }))
}

fn adjacent(
    loops: &[Vec<Use>],
    edges: [EdgeId; 2],
    meter: &mut Meter<'_>,
) -> Result<Option<(usize, usize)>, OpError> {
    for (loop_index, walk) in loops.iter().enumerate() {
        for (i, a) in walk.iter().enumerate() {
            meter.tick()?;
            let b = &walk[(i + 1) % walk.len()];
            if [a.edge, b.edge] == edges || [b.edge, a.edge] == edges {
                return Ok(Some((loop_index, i)));
            }
        }
    }
    Ok(None)
}

fn certified(surface: &Surface, curve: &Curve, range: Interval, pcurve: &Curve2) -> Option<f64> {
    match surface {
        Surface::Cylinder { frame, radius } => {
            certified_cylinder(curve, range, frame, *radius, pcurve)
        }
        Surface::Plane { frame } => plane_circle(frame, curve, pcurve),
        Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Nurbs(_) => None,
    }
}

// A circle and its planar pcurve share the constant, sine and cosine
// basis, so the coefficient error bounds the residual over the whole arc.
fn plane_circle(plane: &Frame, curve: &Curve, pcurve: &Curve2) -> Option<f64> {
    let (
        Curve::Circle {
            frame: spatial,
            radius,
        },
        Curve2::Circle {
            frame: chart,
            radius: r,
        },
    ) = (curve, pcurve)
    else {
        return None;
    };
    let lift = |x, y| -> Vec3 { plane.x().into_inner() * x + plane.y().into_inner() * y };
    let [a, b] = circle_basis(spatial, *radius, 0.0);
    let p = chart.origin();
    let x = chart.x();
    let y = chart.y();
    let center = plane.origin() + lift(p.x, p.y);
    let gap = (center - spatial.origin()).norm()
        + (a - *r * lift(x.x, x.y)).norm()
        + (b - *r * lift(y.x, y.y)).norm();
    let scale = plane.origin().coords.norm()
        + spatial.origin().coords.norm()
        + p.coords.norm()
        + radius
        + r;
    near(gap, scale).then_some(gap + RELATIVE_ROUNDING * scale)
}
