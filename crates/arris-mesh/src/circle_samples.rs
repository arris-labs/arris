//! Keep the chords of internally tangent circular trims nested.

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use arris_check::domain::nested_circle_contact;
use arris_geom::region2::MAX_SEGMENTS_PER_PIECE;
use arris_geom::{Curve, Curve2};
use arris_math::predicates::orient2d;
use arris_math::roots::POLYNOMIAL_ROUNDING;
use arris_math::{Frame, Meter, shift_into_range};
use arris_topo::entity::{Coedge, Face};
use arris_topo::{EdgeId, Model, NotFound};

use crate::MeshError;

pub(super) struct CircleContact<'a> {
    inner: (EdgeId, &'a Curve2),
    outer: (EdgeId, &'a Curve2),
    outer_radius: f64,
}

pub(super) fn collect<'a>(
    model: &'a Model,
    face: &'a Face,
    plane: &Frame,
    contacts: &mut Vec<CircleContact<'a>>,
    meter: &mut Meter<'_>,
) -> Result<(), MeshError> {
    let mut incident = BTreeMap::<_, Vec<&Coedge>>::new();
    for coedge in face.loops().iter().flat_map(|l| l.coedges()) {
        if !matches!(model.curve2(coedge.pcurve())?, Curve2::Circle { .. }) {
            continue;
        }
        let edge = model.edge(coedge.edge())?;
        incident.entry(edge.start()).or_default().push(coedge);
        if edge.start() != edge.end() {
            incident.entry(edge.end()).or_default().push(coedge);
        }
    }
    for group in incident.values() {
        for (i, &a) in group.iter().enumerate() {
            for &b in group.iter().skip(i + 1) {
                meter.tick()?;
                let Some([inner, outer]) = nested_circle_contact(model, plane, [a, b])? else {
                    continue;
                };
                let radius = |coedge: &Coedge| -> Result<Option<f64>, NotFound> {
                    let Some((curve, _)) = model.edge(coedge.edge())?.curve() else {
                        return Ok(None);
                    };
                    Ok(match model.curve(curve)? {
                        Curve::Circle { radius, .. } => Some(*radius),
                        Curve::Line { .. } | Curve::Ellipse { .. } | Curve::Nurbs(_) => None,
                    })
                };
                let (Some(r), Some(outer_radius)) = (radius(inner)?, radius(outer)?) else {
                    continue;
                };
                // Order refinements by the 3D radii, which agree between
                // the planes that read a shared edge.
                if r < outer_radius {
                    contacts.push(CircleContact {
                        inner: (inner.edge(), model.curve2(inner.pcurve())?),
                        outer: (outer.edge(), model.curve2(outer.pcurve())?),
                        outer_radius,
                    });
                }
            }
        }
    }
    Ok(())
}

/// Retain the contacts that can affect the requested edges, including
/// smaller edges that supply samples to a retained contact indirectly.
pub(super) fn keep_sources(contacts: &mut Vec<CircleContact<'_>>, needed: &mut BTreeSet<EdgeId>) {
    contacts.sort_by(|a, b| a.outer_radius.total_cmp(&b.outer_radius));
    for contact in contacts.iter().rev() {
        if needed.contains(&contact.outer.0) {
            needed.insert(contact.inner.0);
        }
    }
    contacts.retain(|contact| needed.contains(&contact.outer.0));
}

/// An inner sample outside an outer chord calls for an outer sample on
/// the same ray from the outer centre. The added points stay on the edge
/// and push its inscribed polygon outward. Inner edges are complete by
/// the time their enclosing edges read them, since radii strictly grow.
pub(super) fn refine(
    model: &Model,
    contacts: &[CircleContact<'_>],
    mut base: impl FnMut(EdgeId) -> Result<Vec<f64>, MeshError>,
    mut inside_end: impl FnMut(EdgeId, f64) -> Result<bool, MeshError>,
    meter: &mut Meter<'_>,
) -> Result<BTreeMap<EdgeId, Vec<f64>>, MeshError> {
    let mut samples = BTreeMap::<_, Vec<f64>>::new();
    for contact in contacts {
        let (inner, inner_curve) = contact.inner;
        let (outer, outer_curve) = contact.outer;
        let Curve2::Circle { frame, radius } = outer_curve else {
            continue;
        };
        for edge in [inner, outer] {
            if let Entry::Vacant(entry) = samples.entry(edge) {
                entry.insert(base(edge)?);
            }
        }
        let range = model.edge(outer)?.range();
        let Some((inner_params, outer_params)) = samples.get(&inner).zip(samples.get(&outer))
        else {
            continue;
        };
        let mut add = Vec::new();
        for &s in inner_params {
            meter.tick()?;
            let p = inner_curve.point(s);
            let Ok(projected) = outer_curve.project(p) else {
                continue;
            };
            let Some(t) = shift_into_range(range, projected.t, outer_curve.period()) else {
                continue;
            };
            let next = outer_params.partition_point(|&u| u < t);
            let Some((&lo, &hi)) = next
                .checked_sub(1)
                .and_then(|prev| outer_params.get(prev))
                .zip(outer_params.get(next))
            else {
                continue;
            };
            let (a, b) = (outer_curve.point(lo), outer_curve.point(hi));
            let chord = b - a;
            let near = chord.perp(&(p - a)).abs() <= POLYNOMIAL_ROUNDING * radius * chord.norm();
            // A junction can use the other trim's endpoint in the final
            // ring. Leave roundoff clearance even on the inner side.
            if t - lo > POLYNOMIAL_ROUNDING
                && hi - t > POLYNOMIAL_ROUNDING
                && (near || orient2d(a, b, p) != orient2d(a, b, frame.origin()))
                && !inside_end(outer, t)?
            {
                add.push(t);
            }
        }
        if let Some(params) = samples.get_mut(&outer) {
            params.extend(
                add.into_iter()
                    .take((MAX_SEGMENTS_PER_PIECE + 1).saturating_sub(params.len())),
            );
            params.sort_by(f64::total_cmp);
            params.dedup();
        }
    }
    Ok(samples)
}
