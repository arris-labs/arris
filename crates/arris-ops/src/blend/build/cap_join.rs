//! Draft the shared cylinder and splice its boundary into the retained faces.

use arris_topo::builder::{EdgeKey, EdgeSpec, VertexKey, VertexSpec};
use arris_topo::entity::EdgeGeometry;
use arris_topo::{EdgeId, FaceId, Model, Orientation, VertexId};

use super::super::cap_join::{Boundary, CapJoin};
use super::super::{degenerate, invariant};
use super::{BlendCtx, Draft, cut_once};
use crate::body_view::BodyView;
use crate::error::{BlendReason, OpError, Reason};
use crate::rebuild::{AddedFace, Rewrite, StoredUse, forward};

pub(super) struct CapJoinMade {
    pub(super) added: usize,
    pub(super) vertices: [[usize; 4]; 2],
    pub(super) edges: [usize; 8],
}

pub(super) fn add_cap_joins(
    ctx: &mut BlendCtx<'_, '_>,
    draft: &mut Draft,
    joins: &[CapJoin],
) -> Result<Vec<CapJoinMade>, OpError> {
    joins
        .iter()
        .map(|join| draft_join(ctx, draft, join))
        .collect()
}

fn draft_join(
    ctx: &mut BlendCtx<'_, '_>,
    draft: &mut Draft,
    join: &CapJoin,
) -> Result<CapJoinMade, OpError> {
    let (m, view, _, _, _, meter) = ctx.parts();
    meter.tick()?;
    let contested = |edge| {
        degenerate(
            vec![
                forward(join.sources[0]),
                forward(join.sources[1]),
                forward(edge),
            ],
            Reason::Blend(BlendReason::VertexBlend),
        )
    };
    let mut vertices = [[0; 4]; 2];
    let mut end_edges = [[0; 2]; 2];
    for (i, end) in join.ends.iter().enumerate() {
        for (j, (&point, trim)) in end.points.iter().zip(&end.cuts).enumerate() {
            if draft.cuts.get(&trim.edge).is_some_and(|cuts| {
                if trim.cuts_lo {
                    cuts.lo.is_some()
                } else {
                    cuts.hi.is_some()
                }
            }) {
                return Err(contested(trim.edge));
            }
            let tolerance = join.tolerance.max(m.edge(trim.edge)?.tolerance());
            let vertex = draft.rw.vertex(VertexSpec::New { point, tolerance });
            vertices[i][j] = vertex;
            cut_once(&mut draft.cuts, trim, vertex)?;
        }
        let [rim, wall, incline, _] = vertices[i];
        let by_u = |a, b| if join.cap_first { [a, b] } else { [b, a] };
        end_edges[i] = [
            edge(
                m,
                &mut draft.rw,
                &end.cone_trim,
                by_u(rim, wall),
                join.tolerance,
            ),
            edge(
                m,
                &mut draft.rw,
                &end.wall_trim,
                by_u(wall, incline),
                join.tolerance,
            ),
        ];
        draft.rw.omitted_faces.insert(end.wing.sliver);
    }

    let [low, high] = vertices;
    let cap_vertices = [[low[0], low[3]], [low[3], high[3]], [high[3], high[0]]];
    let cap_edges = [0, 1, 2].map(|i| {
        edge(
            m,
            &mut draft.rw,
            &join.cap_contacts[i],
            cap_vertices[i],
            join.tolerance,
        )
    });
    let incline_edge = edge(
        m,
        &mut draft.rw,
        &join.incline_contact,
        [low[2], high[2]],
        join.tolerance,
    );

    let mut end_uses = [Vec::new(), Vec::new()];
    for (i, end) in join.ends.iter().enumerate() {
        let w = &end.wing;
        let [cone, wall] = end_edges[i];
        let lo_side = i == 0;
        let face_arc = StoredUse::new(
            m,
            EdgeKey::New(wall),
            join.cap_first == walks_from(m, view, w.wall, w.flat_edge, w.flank)?,
            &end.wall_trim.on_face,
        );
        splice(draft, w.wall, w.flat_edge, Some(face_arc))?;
        // At the two retained uses of the rim, put the new edge that leads
        // in from the shortened partition or cone–wall edge.
        let cap_side = if lo_side { 0 } else { 2 };
        let face_cap = StoredUse::new(
            m,
            EdgeKey::New(cap_edges[cap_side]),
            !lo_side,
            &join.cap_contacts[cap_side].on_face,
        );
        let face_cone = StoredUse::new(
            m,
            EdgeKey::New(cone),
            !join.cap_first,
            &end.cone_trim.on_face,
        );
        let rim_end = usize::from(!end.cuts[0].cuts_lo);
        for (face, use_) in [(w.cap_flank, face_cap), (w.cone, face_cone)] {
            let edit = draft.edits.entry(face).or_default();
            if edit.path.contains_key(&w.rim)
                || edit.replace.contains_key(&w.rim)
                || edit.split.contains_key(&w.rim)
            {
                return Err(contested(w.rim));
            }
            let ends = edit.rim_ends.entry(w.rim).or_default();
            if ends[rim_end].replace(use_).is_some() {
                return Err(contested(w.rim));
            }
        }

        // At a split, the coedge that arrives at the consumed vertex takes
        // the full contact. The departing coedge is consumed.
        for (face, old_edge, from, new_edge, boundary) in [
            (
                join.cap,
                w.arc,
                w.flank,
                cap_edges[1],
                &join.cap_contacts[1],
            ),
            (
                join.incline,
                w.source,
                w.outer,
                incline_edge,
                &join.incline_contact,
            ),
        ] {
            let path = if walks_from(m, view, face, old_edge, from)? {
                Some(StoredUse::new(
                    m,
                    EdgeKey::New(new_edge),
                    lo_side,
                    &boundary.on_face,
                ))
            } else {
                None
            };
            splice(draft, face, old_edge, path)?;
        }

        end_uses[i] = [
            StoredUse::new(m, EdgeKey::New(cone), lo_side, &end.cone_trim.on_stripe),
            StoredUse::new(m, EdgeKey::New(wall), lo_side, &end.wall_trim.on_stripe),
        ]
        .into();
        if join.cap_first != lo_side {
            end_uses[i].reverse();
        }
    }
    let [mut loop_uses, other_end] = end_uses;
    let cap_band = cap_edges.into_iter().zip(&join.cap_contacts);
    if join.cap_first {
        loop_uses.push(StoredUse::new(
            m,
            EdgeKey::New(incline_edge),
            true,
            &join.incline_contact.on_stripe,
        ));
        loop_uses.extend(other_end);
        loop_uses.extend(
            cap_band
                .rev()
                .map(|(edge, b)| StoredUse::new(m, EdgeKey::New(edge), false, &b.on_stripe)),
        );
    } else {
        loop_uses.extend(
            cap_band.map(|(edge, b)| StoredUse::new(m, EdgeKey::New(edge), true, &b.on_stripe)),
        );
        loop_uses.extend(other_end);
        loop_uses.push(StoredUse::new(
            m,
            EdgeKey::New(incline_edge),
            false,
            &join.incline_contact.on_stripe,
        ));
    }
    let surface = m.add_surface(join.surface.clone());
    let added = draft.rw.face(AddedFace {
        shell: view.shell_of[&join.incline],
        surface,
        orientation: Orientation::Forward,
        loops: vec![loop_uses],
        tolerance: join.tolerance,
    });
    let [[cone_lo, wall_lo], [cone_hi, wall_hi]] = end_edges;
    let [cap_lo, cap_mid, cap_hi] = cap_edges;
    Ok(CapJoinMade {
        added,
        vertices,
        edges: [
            cone_lo,
            wall_lo,
            cone_hi,
            wall_hi,
            cap_lo,
            cap_mid,
            cap_hi,
            incline_edge,
        ],
    })
}

fn edge(
    m: &mut Model,
    rw: &mut Rewrite,
    boundary: &Boundary,
    [start, end]: [usize; 2],
    tolerance: f64,
) -> usize {
    rw.edge(
        EdgeSpec::New {
            geometry: EdgeGeometry::Curve {
                curve: m.add_curve(boundary.curve.clone()),
                range: boundary.range,
            },
            start: VertexKey::New(start),
            end: VertexKey::New(end),
            tolerance,
        },
        None,
    )
}

fn splice(
    draft: &mut Draft,
    face: FaceId,
    edge: EdgeId,
    path: Option<StoredUse>,
) -> Result<(), OpError> {
    let edit = draft.edits.entry(face).or_default();
    if edit.replace.contains_key(&edge)
        || edit.split.contains_key(&edge)
        || edit.path.insert(edge, path.into_iter().collect()).is_some()
    {
        return Err(degenerate(
            vec![forward(edge), forward(face)],
            Reason::Blend(BlendReason::VertexBlend),
        ));
    }
    Ok(())
}

fn walks_from(
    m: &Model,
    view: &BodyView,
    face: FaceId,
    edge: EdgeId,
    vertex: VertexId,
) -> Result<bool, OpError> {
    let use_ = view
        .uses
        .get(&edge)
        .into_iter()
        .flatten()
        .find(|u| u.face == face)
        .ok_or(invariant("the cap split's coedge in its owner loop"))?;
    let e = m.edge(edge)?;
    let first = if use_.orientation == Orientation::Forward {
        e.start()
    } else {
        e.end()
    };
    Ok(first == vertex)
}
