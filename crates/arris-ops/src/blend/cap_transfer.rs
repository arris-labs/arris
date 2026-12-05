//! Transfer the middle of a concave cylinder's contact across a smooth cap rim.

use arris_check::domain::FaceDomain;
use arris_geom::region2::Side;
use arris_geom::{Curve, Curve2, GeomError, Surface, pcurve_on};
use arris_math::{Interval, Meter, Point2, Point3, Tolerance};
use arris_topo::{EdgeId, FaceId, Orientation, VertexId};

use super::build::Env;
use super::ends::{EndKind, Trim};
use super::run_over::{Hit, crossings};
use super::stripe::{Section, Stripe};
use crate::body_view::UseAt;
use crate::error::{OpError, fault_of};

/// The piece of a rim arc from its wall to the crossing. An arc crossed
/// twice gives one of these at each of its ends.
pub(super) struct RimCut {
    pub(super) edge: EdgeId,
    pub(super) uses: [UseAt; 2],
    pub(super) wall_vertex: VertexId,
    pub(super) wall_at_lo: bool,
    pub(super) range: Interval,
    pub(super) point: Point3,
}

/// How the original cap face splits and its neighbor takes the middle of
/// the cylinder's contact. The two cuts and walls are in contact order.
pub(super) struct CapTransfer {
    pub(super) contact: usize,
    pub(super) neighbor: FaceId,
    pub(super) cap_use: UseAt,
    pub(super) walls: [(Trim, UseAt); 2],
    pub(super) rims: [RimCut; 2],
    pub(super) ranges: [Interval; 3],
    pub(super) on_neighbor: Curve2,
}

struct RimHit {
    hit: Hit,
    edge: EdgeId,
    uses: [UseAt; 2],
    range: Interval,
}

/// An ordinary perpendicular wall end of the stripe, with the cap edge it
/// trims and the surviving end of that edge at the partition rim.
fn wall(
    env: &Env<'_>,
    stripe: &Stripe,
    cap: usize,
    end: &EndKind,
) -> Result<Option<(Trim, VertexId)>, OpError> {
    let EndKind::Face(end) = end else {
        return Ok(None);
    };
    let [piece] = end.pieces.as_slice() else {
        return Ok(None);
    };
    if end.flush.is_some() || !end.stays.is_empty() || !end.crossings.is_empty() {
        return Ok(None);
    }
    let m = env.m;
    let Surface::Plane { frame } = m.surface(m.face(piece.face)?.surface())? else {
        return Ok(None);
    };
    if frame.z().cross(&stripe.d).norm() > env.tol.angular {
        return Ok(None);
    }
    let trim = end.trims[cap];
    let edge = m.edge(trim.edge)?;
    let Some((curve, range)) = edge.curve() else {
        return Ok(None);
    };
    if !matches!(m.curve(curve)?, Curve::Line { .. })
        || trim.t - range.lo() <= edge.tolerance()
        || range.hi() - trim.t <= edge.tolerance()
    {
        return Ok(None);
    }
    Ok(Some((
        trim,
        if trim.cuts_lo {
            edge.end()
        } else {
            edge.start()
        },
    )))
}

/// Read the bounded cap incidence and certify the contact on its three
/// successive regions. The usual stripe refusal applies if a bound fails.
pub(super) fn transfer(
    env: &Env<'_>,
    stripe: &Stripe,
    cap: usize,
    range: Interval,
    ends: &[EndKind; 2],
    meter: &mut Meter<'_>,
) -> Result<Option<CapTransfer>, OpError> {
    if stripe.convex || !matches!(stripe.section, Section::Round { .. }) {
        return Ok(None);
    }
    let m = env.m;
    let f = stripe.faces[cap];
    let f_face = m.face(f)?;
    let f_surface = m.surface(f_face.surface())?;
    let Surface::Plane { frame } = f_surface else {
        return Ok(None);
    };
    let [cap_loop] = f_face.loops() else {
        return Ok(None);
    };
    if !matches!(
        m.surface(m.face(stripe.faces[1 - cap])?.surface())?,
        Surface::Plane { .. }
    ) {
        return Ok(None);
    }
    let Some((source_id, _)) = m.edge(stripe.edge)?.curve() else {
        return Ok(None);
    };
    let source = m.curve(source_id)?;
    if !matches!(source, Curve::Line { .. }) {
        return Ok(None);
    }
    let [Some(a), Some(b)] = [
        wall(env, stripe, cap, &ends[0])?,
        wall(env, stripe, cap, &ends[1])?,
    ] else {
        return Ok(None);
    };
    if a.0.edge == b.0.edge || a.1 == b.1 {
        return Ok(None);
    }
    let wall_use = |edge| {
        env.view
            .uses
            .get(&edge)?
            .iter()
            .copied()
            .find(|u| u.face == f)
    };
    let [Some(wa), Some(wb)] = [wall_use(a.0.edge), wall_use(b.0.edge)] else {
        return Ok(None);
    };
    let rim: Vec<_> = cap_loop
        .coedges()
        .iter()
        .map(|c| c.edge())
        .filter(|e| ![stripe.edge, a.0.edge, b.0.edge].contains(e))
        .collect();
    if !matches!(rim.len(), 1 | 2) || cap_loop.coedges().len() != 3 + rim.len() {
        return Ok(None);
    }
    let contact = &stripe.lines[cap];
    let tol = Tolerance::new(stripe.tolerance, env.tol.angular);
    let n = env.view.outward(m, f, Point2::origin())?;
    let mut support: Option<(Point3, f64)> = None;
    let mut neighbor = None;
    let mut hits = Vec::new();
    for &edge in &rim {
        meter.tick()?;
        let Some(&[one, two]) = env.view.uses.get(&edge).map(Vec::as_slice) else {
            return Ok(None);
        };
        let uses = if one.face == f {
            [one, two]
        } else {
            [two, one]
        };
        let g = uses[1].face;
        if uses[0].face != f
            || g == f
            || g == stripe.faces[1 - cap]
            || neighbor.is_some_and(|(face, l)| g != face || l != uses[1].loop_index)
        {
            return Ok(None);
        }
        let g_face = m.face(g)?;
        let g_surface = m.surface(g_face.surface())?;
        let Surface::Plane { frame: gf } = g_surface else {
            return Ok(None);
        };
        if (env.view.outward(m, g, Point2::origin())? - n).norm() > tol.angular
            || (gf.origin() - frame.origin()).dot(&n).abs()
                > f_face.tolerance().min(g_face.tolerance())
        {
            return Ok(None);
        }
        neighbor = Some((g, uses[1].loop_index));
        let entity = m.edge(edge)?;
        let Some((id, span)) = entity.curve() else {
            return Ok(None);
        };
        let curve = m.curve(id)?;
        let Curve::Circle {
            frame: circle,
            radius,
        } = curve
        else {
            return Ok(None);
        };
        if let Some((center, r)) = support {
            if (circle.origin() - center).norm() > tol.linear || (radius - r).abs() > tol.linear {
                return Ok(None);
            }
        }
        if (circle.origin() - frame.origin()).dot(&n).abs() > entity.tolerance()
            || circle.z().cross(&n).norm() > tol.angular
            || source.project(circle.origin()).map_err(fault_of)?.distance <= radius + tol.linear
        {
            return Ok(None);
        }
        support = Some((circle.origin(), *radius));
        let Some(found) = crossings(contact, range, curve, span, tol, meter).map_err(fault_of)?
        else {
            return Ok(None);
        };
        for hit in found {
            let endpoints = [curve.point(span.lo()), curve.point(span.hi())];
            if hit.tangent
                || endpoints
                    .iter()
                    .any(|p| (p - hit.point).norm() <= tol.linear.max(entity.tolerance()))
                || (contact.point(hit.t) - curve.point(hit.s)).norm()
                    > entity.tolerance().min(tol.linear)
            {
                return Ok(None);
            }
            hits.push(RimHit {
                hit,
                edge,
                uses,
                range: span,
            });
        }
    }
    hits.sort_by(|a, b| a.hit.t.total_cmp(&b.hit.t));
    let [low, high] = hits.as_slice() else {
        return Ok(None);
    };
    let Some((g, g_loop)) = neighbor else {
        return Ok(None);
    };
    if rim.len() == 2 {
        if low.edge == high.edge {
            return Ok(None);
        }
        let first = m.edge(low.edge)?;
        let second = m.edge(high.edge)?;
        let len = m
            .face(g)?
            .loops()
            .get(g_loop)
            .ok_or_else(|| super::invariant("the cap rim's loop"))?
            .coedges()
            .len();
        let x = low.uses[1].coedge_index;
        let y = high.uses[1].coedge_index;
        if (x + 1) % len != y && (y + 1) % len != x {
            return Ok(None);
        }
        let seam = [first.start(), first.end()]
            .into_iter()
            .find(|v| ![a.1, b.1].contains(v) && [second.start(), second.end()].contains(v));
        if !seam
            .and_then(|v| env.view.vertex_edges.get(&v))
            .is_some_and(|edges| edges.len() == 2)
        {
            return Ok(None);
        }
    }
    let mut rims = Vec::with_capacity(2);
    for (
        &RimHit {
            hit,
            edge,
            uses,
            range: span,
        },
        wall_vertex,
    ) in [(low, a.1), (high, b.1)]
    {
        let entity = m.edge(edge)?;
        let wall_at_lo = match (entity.start() == wall_vertex, entity.end() == wall_vertex) {
            (true, false) => true,
            (false, true) => false,
            _ => return Ok(None),
        };
        let kept = if wall_at_lo {
            Interval::new(span.lo(), hit.s)
        } else {
            Interval::new(hit.s, span.hi())
        };
        let Ok(kept) = kept else {
            return Ok(None);
        };
        rims.push(RimCut {
            edge,
            uses,
            wall_vertex,
            wall_at_lo,
            range: kept,
            point: contact.point(hit.t),
        });
    }
    let [Ok(before), Ok(middle), Ok(after)] = [
        Interval::new(range.lo(), low.hit.t),
        Interval::new(low.hit.t, high.hit.t),
        Interval::new(high.hit.t, range.hi()),
    ] else {
        return Ok(None);
    };
    let ranges = [before, middle, after];
    if ranges.iter().any(|r| r.length() <= tol.linear) {
        return Ok(None);
    }
    let fd = FaceDomain::of(m, f, f_face.tolerance())?;
    let g_face = m.face(g)?;
    let gd = FaceDomain::of(m, g, g_face.tolerance())?;
    let g_surface = m.surface(g_face.surface())?;
    let on_neighbor = match pcurve_on(contact, middle, g_surface, tol, meter) {
        Ok(on_neighbor) => on_neighbor,
        Err(GeomError::NotOnSurface { .. }) => return Ok(None),
        Err(e) => return Err(fault_of(e)),
    };
    for span in [before, after] {
        let uv = f_surface
            .project(contact.point(span.midpoint()))
            .map_err(fault_of)?
            .uv;
        if fd.side(uv).0 != Side::Inside {
            return Ok(None);
        }
    }
    if gd.side(on_neighbor.point(middle.midpoint())).0 != Side::Inside {
        return Ok(None);
    }
    for &edge in gd.edges().iter().filter(|e| !rim.contains(e)) {
        meter.tick()?;
        let Some((id, span)) = m.edge(edge)?.curve() else {
            return Ok(None);
        };
        match crossings(contact, middle, m.curve(id)?, span, tol, meter) {
            Ok(Some(hits)) if hits.is_empty() => {}
            Ok(_) | Err(GeomError::Unsupported { .. }) => return Ok(None),
            Err(e) => return Err(fault_of(e)),
        }
    }
    let [left, right] = rims
        .try_into()
        .map_err(|_| super::invariant("two cap rim cuts"))?;
    // The neighbor's rim path leaves its first retained piece along the
    // transferred contact, and arrives at the other in the same sense.
    let g_inward = |r: &RimCut| r.wall_at_lo == (r.uses[1].orientation == Orientation::Forward);
    if g_inward(&left) == g_inward(&right) {
        return Ok(None);
    }
    Ok(Some(CapTransfer {
        contact: cap,
        neighbor: g,
        cap_use: stripe.uses[cap],
        walls: [(a.0, wa), (b.0, wb)],
        rims: [left, right],
        ranges,
        on_neighbor,
    }))
}
