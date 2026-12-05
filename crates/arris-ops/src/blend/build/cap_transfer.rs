//! Split the retained cap and move the middle contact into its neighbor.

use arris_topo::builder::{EdgeKey, EdgeSpec, VertexKey, VertexSpec};
use arris_topo::entity::EdgeGeometry;
use arris_topo::{EdgeId, FaceId, Model, Orientation};

use super::super::cap_transfer::RimCut;
use super::super::ends::Trim;
use super::super::run_over::crossed;
use super::super::{Blend, invariant};
use super::entities::add_contact;
use super::{Draft, FaceEdit, Rederived, Shortened};
use crate::body_view::UseAt;
use crate::error::OpError;
use crate::rebuild::StoredUse;

#[derive(Clone)]
pub(super) struct CapTransferMade {
    pub(super) vertices: [usize; 2],
    pub(super) contacts: [usize; 3],
}

/// One triangular cap piece at each wall. The wall edge is resolved after
/// the usual end cuts, when its shortened replacement is available.
struct Lobe {
    wall: (Trim, UseAt),
    rim_source: EdgeId,
    rim: StoredUse,
    contact: StoredUse,
    rim_after_contact: bool,
}

pub(super) struct CapLobes {
    source: EdgeId,
    neighbor: FaceId,
    sides: [Lobe; 2],
}

impl CapLobes {
    pub(super) fn loops(
        &self,
        draft: &Draft,
        edit: &FaceEdit,
        shortened: &Shortened,
        rederived: &Rederived,
    ) -> Result<[Vec<StoredUse>; 2], OpError> {
        let neighbor = draft
            .edits
            .get(&self.neighbor)
            .ok_or(invariant("the cap transfer's neighbor edit"))?;
        let lobe_loop = |lobe: &Lobe| {
            let (wall, on_cap) = lobe.wall;
            let rim = lobe.rim_source;
            let wall_cuts = draft.cuts.get(&wall.edge).copied().unwrap_or_default();
            // No other selected blend can cut these arcs or edit the cap's
            // loop, or create a second cut on the far end of either wall.
            if draft.cuts.contains_key(&rim)
                || (if wall.cuts_lo {
                    wall_cuts.hi
                } else {
                    wall_cuts.lo
                })
                .is_some()
                || !edit.replace.is_empty()
                || !edit.insert.is_empty()
                || !edit.path.is_empty()
                || !edit.rim_ends.is_empty()
                || !edit.split.is_empty()
                || draft.rw.omitted_faces.contains(&on_cap.face)
                || draft.rw.omitted_faces.contains(&self.neighbor)
                || neighbor.cap_lobes.is_some()
                || neighbor.replace.contains_key(&rim)
                || neighbor.split.contains_key(&rim)
                || neighbor.rim_ends.contains_key(&rim)
            {
                return Err(crossed(self.source, rim));
            }
            let edge = shortened
                .get(&wall.edge)
                .copied()
                .ok_or(invariant("the cap transfer's shortened wall edge"))?;
            let wall = StoredUse {
                edge,
                orientation: on_cap.orientation,
                pcurve: rederived
                    .get(&(wall.edge, on_cap.pcurve))
                    .copied()
                    .unwrap_or(on_cap.pcurve),
            };
            let [second, last] = if lobe.rim_after_contact {
                [lobe.rim, wall]
            } else {
                [wall, lobe.rim]
            };
            Ok(vec![lobe.contact, second, last])
        };
        let [first, second] = self.sides.each_ref().map(lobe_loop);
        Ok([first?, second?])
    }
}

pub(super) fn add_transfer(
    m: &mut Model,
    draft: &mut Draft,
    blend: &Blend,
    ends: [[usize; 2]; 2],
) -> Result<Option<CapTransferMade>, OpError> {
    let Some(cap) = &blend.cap_transfer else {
        return Ok(None);
    };
    let source = blend.stripe.edge;
    let contact = &blend.contacts[cap.contact];
    let tol = contact.tolerance;
    let vertex = |rw: &mut crate::rebuild::Rewrite, r: &RimCut, tolerance| {
        rw.vertex(VertexSpec::New {
            point: r.point,
            tolerance,
        })
    };
    let [low, high] = &cap.rims;
    let vertices = [
        vertex(&mut draft.rw, low, tol.max(m.edge(low.edge)?.tolerance())),
        vertex(&mut draft.rw, high, tol.max(m.edge(high.edge)?.tolerance())),
    ];
    let [lo, hi] = vertices;
    let spans = [
        [ends[0][cap.contact], lo],
        [lo, hi],
        [hi, ends[1][cap.contact]],
    ];
    let contacts =
        [0, 1, 2].map(|i| add_contact(m, &mut draft.rw, contact, spans[i], cap.ranges[i]));
    let outer_pc = m.add_curve2(contact.on_face.clone());
    let middle_pc = m.add_curve2(cap.on_neighbor.clone());
    let cap_forward = cap.cap_use.orientation == Orientation::Forward;
    let mut lobes = Vec::with_capacity(2);
    let mut neighbor_uses = Vec::with_capacity(2);
    for (i, rim) in cap.rims.iter().enumerate() {
        let entity = m.edge(rim.edge)?;
        let (curve, _) = entity.curve().ok_or(invariant("the cap rim's arc"))?;
        let wall_vertex = VertexKey::Kept(rim.wall_vertex);
        let cross = VertexKey::New(vertices[i]);
        let [start, end] = if rim.wall_at_lo {
            [wall_vertex, cross]
        } else {
            [cross, wall_vertex]
        };
        let key = EdgeKey::New(draft.rw.edge(
            EdgeSpec::New {
                geometry: EdgeGeometry::Curve {
                    curve,
                    range: rim.range,
                },
                start,
                end,
                tolerance: entity.tolerance(),
            },
            Some(rim.edge),
        ));
        let on = |face: UseAt| StoredUse {
            edge: key,
            orientation: face.orientation,
            pcurve: face.pcurve,
        };
        let [on_cap, on_neighbor] = rim.uses.map(on);
        neighbor_uses.push(on_neighbor);
        lobes.push(Lobe {
            wall: cap.walls[i],
            rim_source: rim.edge,
            rim: on_cap,
            contact: StoredUse {
                edge: EdgeKey::New(contacts[2 * i]),
                orientation: cap.cap_use.orientation,
                pcurve: outer_pc,
            },
            rim_after_contact: (i == 0) == cap_forward,
        });
    }
    let [first, second] = neighbor_uses
        .try_into()
        .map_err(|_| invariant("the two cap rim uses"))?;
    let first_then_middle = low.wall_at_lo == (low.uses[1].orientation == Orientation::Forward);
    let middle = StoredUse {
        edge: EdgeKey::New(contacts[1]),
        orientation: crate::rebuild::along(first_then_middle),
        pcurve: middle_pc,
    };
    let neighbor = draft.edits.entry(cap.neighbor).or_default();
    let mut path = |edge, uses| {
        if neighbor.path.insert(edge, uses).is_some() {
            return Err(crossed(source, edge));
        }
        Ok(())
    };
    match (low.edge == high.edge, first_then_middle) {
        (true, true) => path(low.edge, vec![first, middle, second])?,
        (true, false) => path(low.edge, vec![second, middle, first])?,
        (false, true) => {
            path(low.edge, vec![first, middle])?;
            path(high.edge, vec![second])?;
        }
        (false, false) => {
            path(low.edge, vec![middle, first])?;
            path(high.edge, vec![second])?;
        }
    }
    let sides = lobes
        .try_into()
        .map_err(|_| invariant("the two cap lobes"))?;
    let cap_lobes = CapLobes {
        source,
        neighbor: cap.neighbor,
        sides,
    };
    if draft
        .edits
        .entry(contact.face)
        .or_default()
        .cap_lobes
        .replace(cap_lobes)
        .is_some()
    {
        return Err(crossed(source, low.edge));
    }
    Ok(Some(CapTransferMade { vertices, contacts }))
}
