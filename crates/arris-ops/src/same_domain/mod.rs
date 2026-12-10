//! Explicit removal of dividers between certified circular cylindrical trims.

mod chart;
mod rim;

use std::collections::{BTreeMap, BTreeSet};

use arris_check::{Level, check};
use arris_geom::Curve2;
use arris_math::{Control, Meter};
use arris_topo::builder::VertexKey;
use arris_topo::builder::{EdgeKey, EdgeSpec, VertexSpec, effective_uses};
use arris_topo::entity::EdgeGeometry;
use arris_topo::{
    Body, Curve2Id, EdgeId, FaceId, Model, Orientation, Provenance, SurfaceId, VertexId,
};

use crate::error::{Fault, OpError, Rejection};
use crate::rebuild::{Rewrite, StoredUse, forward, rewrite_unverified};

/// Removes certified dividers between adjacent trims of one circular cylinder
/// in a solid. Where the divider leaves two consecutive arcs of the same rim,
/// joins the arcs when both receiving faces can keep their boundary geometry.
/// True seams and separate shells are preserved. If no pair can be certified,
/// returns `body` and empty provenance.
///
/// Both source faces and both fragments of a joined rim are `Modified` into
/// their common image. A rewrite that would grow an entity's tolerance past
/// the model cap returns [`OpError::Tolerance`]. The operation checks its
/// rewritten body at Full. An error, including interruption, leaves the input
/// model and its next ids intact.
///
/// ```
/// use arris_math::{Axis, Point3};
/// use arris_ops::{Control, cut, primitive_box, primitive_cylinder, unify_same_domain};
/// use arris_topo::Model;
///
/// let mut m = Model::default();
/// let (stock, _) = primitive_cylinder(&mut m, Axis::z_at(Point3::origin()), 5.0, 4.0, &Control::NONE)?;
/// let (tool, _) = primitive_box(&mut m, [-11.0, -10.0, -1.0], [1.0, 10.0, 5.0], &Control::NONE)?;
/// let (split, _) = cut(&mut m, stock, tool, &Control::NONE)?;
/// let (clean, history) = unify_same_domain(&mut m, split, &Control::NONE)?;
/// assert_eq!(m.faces(split)?.len(), 5);
/// assert_eq!(m.faces(clean)?.len(), 4);
/// assert!(!history.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn unify_same_domain(
    m: &mut Model,
    body: Body,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    let mut meter = Meter::new(control);
    meter.tick()?;
    crate::verify_solid(m, body)?;
    let mut draft = Draft::read(m, body, &mut meter)?;
    let mut incidence = draft.incidence(&mut meter)?;
    let mut changed = false;
    loop {
        let mut next = None;
        for (&edge, faces) in &incidence.faces {
            meter.tick()?;
            if let Some(join) = chart::merge(m, &draft, edge, faces, &mut meter)? {
                next = Some(join);
                break;
            }
        }
        let Some(join) = next else { break };
        let wall = join.faces[0];
        let ends = draft.edges[&join.divider].ends;
        draft.apply_face(join)?;
        incidence = draft.incidence(&mut meter)?;
        for vertex in ends {
            meter.tick()?;
            if let Some(rim) = rim::join(m, &draft, &incidence, wall, vertex, &mut meter)? {
                draft.apply_rim(rim)?;
                incidence = draft.incidence(&mut meter)?;
            }
        }
        changed = true;
    }
    if !changed {
        return Ok((body, Provenance::new()));
    }
    m.transaction(|m| {
        let rewrite = draft.rewrite(m, &mut meter)?;
        let out = rewrite_unverified(m, body, rewrite, Some(&mut meter))?;
        meter.tick()?;
        let report = check(m, out.body, Level::Full);
        meter.tick()?;
        if !report.is_ok() || !report.unchecked().is_empty() {
            return Err(OpError::Rejected(Rejection::Checker(Box::new(report))));
        }
        Ok((out.body, out.provenance))
    })
}

#[derive(Clone)]
enum ChartCurve {
    Written(Curve2Id),
    Mapped { curve: Curve2, gap: f64 },
}

impl ChartCurve {
    fn get<'a>(&'a self, m: &'a Model) -> Result<&'a Curve2, OpError> {
        Ok(match self {
            Self::Written(id) => m.curve2(*id)?,
            Self::Mapped { curve, .. } => curve,
        })
    }
}

#[derive(Clone)]
struct Use {
    edge: EdgeId,
    orientation: Orientation,
    pcurve: ChartCurve,
}

struct Face {
    shell: usize,
    surface: SurfaceId,
    orientation: Orientation,
    tolerance: f64,
    // These are effective walks. The same walk can therefore be spliced
    // into another chart even if the two stored walks run oppositely.
    loops: Vec<Vec<Use>>,
    joined: Vec<FaceId>,
    changed: bool,
}

struct Edge {
    geometry: EdgeGeometry,
    ends: [VertexId; 2],
    tolerance: f64,
    joined: Vec<EdgeId>,
}

#[derive(Default)]
struct Draft {
    faces: BTreeMap<FaceId, Face>,
    edges: BTreeMap<EdgeId, Edge>,
}

#[derive(Default)]
struct Incidence {
    faces: BTreeMap<EdgeId, Vec<FaceId>>,
    edges: BTreeMap<VertexId, BTreeSet<EdgeId>>,
}

impl Draft {
    fn read(m: &Model, body: Body, meter: &mut Meter<'_>) -> Result<Self, OpError> {
        let mut draft = Self::default();
        for (shell, placement) in m.shells(body)?.into_iter().enumerate() {
            for handle in m.shell(placement.id)?.faces() {
                meter.tick()?;
                let handle = handle.oriented_by(placement.orientation);
                let face = m.face(handle.id)?;
                let mut loops = Vec::new();
                for l in face.loops() {
                    let mut walk = Vec::new();
                    for c in l.coedges() {
                        meter.tick()?;
                        let id = c.edge();
                        if let std::collections::btree_map::Entry::Vacant(slot) =
                            draft.edges.entry(id)
                        {
                            let e = m.edge(id)?;
                            slot.insert(Edge {
                                geometry: e.geometry(),
                                ends: [e.start(), e.end()],
                                tolerance: e.tolerance(),
                                joined: Vec::new(),
                            });
                        }
                        walk.push((id, c.orientation(), c.pcurve()));
                    }
                    loops.push(
                        effective_uses(handle.orientation, walk)
                            .into_iter()
                            .map(|(edge, orientation, pcurve)| Use {
                                edge,
                                orientation,
                                pcurve: ChartCurve::Written(pcurve),
                            })
                            .collect(),
                    );
                }
                draft.faces.insert(
                    handle.id,
                    Face {
                        shell,
                        surface: face.surface(),
                        orientation: handle.orientation,
                        tolerance: face.tolerance(),
                        loops,
                        joined: Vec::new(),
                        changed: false,
                    },
                );
            }
        }
        Ok(draft)
    }

    fn incidence(&self, meter: &mut Meter<'_>) -> Result<Incidence, OpError> {
        let mut incidence = Incidence::default();
        for (&face, data) in &self.faces {
            for u in data.loops.iter().flatten() {
                meter.tick()?;
                incidence.faces.entry(u.edge).or_default().push(face);
            }
        }
        for (&edge, data) in &self.edges {
            meter.tick()?;
            for v in data.ends {
                incidence.edges.entry(v).or_default().insert(edge);
            }
        }
        Ok(incidence)
    }

    fn apply_face(&mut self, join: chart::Merge) -> Result<(), OpError> {
        let [a, b] = join.faces;
        let b_data = self
            .faces
            .remove(&b)
            .ok_or_else(|| missing("the second cylinder face"))?;
        let a = self
            .faces
            .get_mut(&a)
            .ok_or_else(|| missing("the first cylinder face"))?;
        a.loops = vec![join.boundary];
        a.tolerance = a.tolerance.max(b_data.tolerance);
        a.joined.push(b);
        a.joined.extend(b_data.joined);
        a.changed = true;
        self.edges.remove(&join.divider);
        Ok(())
    }

    fn apply_rim(&mut self, join: rim::Join) -> Result<(), OpError> {
        let [a, b] = join.edges;
        let b_data = self
            .edges
            .remove(&b)
            .ok_or_else(|| missing("the second rim arc"))?;
        let a_data = self
            .edges
            .get_mut(&a)
            .ok_or_else(|| missing("the reference rim arc"))?;
        a_data.geometry = join.geometry;
        a_data.ends = join.ends;
        a_data.tolerance = join.tolerance;
        a_data.joined.push(b);
        a_data.joined.extend(b_data.joined);
        for item in join.uses {
            let face = self
                .faces
                .get_mut(&item.face)
                .ok_or_else(|| missing("a face using the joined rim"))?;
            let walk = face
                .loops
                .get_mut(item.loop_index)
                .filter(|walk| walk.len() >= 2 && item.index < walk.len())
                .ok_or_else(|| missing("the loop using the two rim arcs"))?;
            // Rotate the pair to consecutive slots even if it straddles the
            // loop's written start. Effective direction is kept in the join.
            walk.rotate_left(item.index);
            walk.splice(..2, [item.image]);
            face.changed = true;
        }
        Ok(())
    }

    fn rewrite(&self, m: &mut Model, meter: &mut Meter<'_>) -> Result<Rewrite, OpError> {
        let mut rewrite = Rewrite::default();
        let mut edge_tolerance = BTreeMap::new();
        let mut vertex_tolerance: BTreeMap<VertexId, f64> = BTreeMap::new();
        for face in self.faces.values() {
            for u in face.loops.iter().flatten() {
                meter.tick()?;
                let e = &self.edges[&u.edge];
                let tol = edge_tolerance.entry(u.edge).or_insert(e.tolerance);
                *tol = tol.max(face.tolerance);
                if let ChartCurve::Mapped { gap, .. } = u.pcurve {
                    *tol = tol.max(gap);
                }
            }
        }
        for (&id, edge) in &self.edges {
            meter.tick()?;
            let tolerance = edge_tolerance[&id];
            let mut source_floor = m.edge(id)?.tolerance();
            for &parent in &edge.joined {
                source_floor = source_floor.max(m.edge(parent)?.tolerance());
            }
            tolerance_growth(m, forward(id), source_floor, tolerance)?;
            for v in edge.ends {
                let floor = vertex_tolerance.entry(v).or_default();
                *floor = floor.max(tolerance);
            }
        }
        let mut new_vertices = BTreeMap::new();
        for (id, tolerance) in vertex_tolerance {
            meter.tick()?;
            let vertex = m.vertex(id)?;
            if tolerance > vertex.tolerance() {
                tolerance_growth(m, forward(id), vertex.tolerance(), tolerance)?;
                let slot = rewrite.vertex(VertexSpec::New {
                    point: vertex.point(),
                    tolerance,
                });
                rewrite.vertex_parents.insert(slot, id);
                new_vertices.insert(id, VertexKey::New(slot));
            }
        }
        let mut new_edges = BTreeMap::new();
        for (&id, edge) in &self.edges {
            meter.tick()?;
            let tolerance = edge_tolerance[&id];
            let [start, end] = edge
                .ends
                .map(|v| new_vertices.get(&v).copied().unwrap_or(VertexKey::Kept(v)));
            if !edge.joined.is_empty()
                || tolerance > m.edge(id)?.tolerance()
                || (start, end) != (VertexKey::Kept(edge.ends[0]), VertexKey::Kept(edge.ends[1]))
            {
                let slot = rewrite.edge(
                    EdgeSpec::New {
                        geometry: edge.geometry,
                        start,
                        end,
                        tolerance,
                    },
                    Some(id),
                );
                for &parent in &edge.joined {
                    rewrite.joined_edges.insert(parent, slot);
                }
                new_edges.insert(id, EdgeKey::New(slot));
            }
        }
        for (&id, face) in &self.faces {
            meter.tick()?;
            if !face.changed
                && !face
                    .loops
                    .iter()
                    .flatten()
                    .any(|u| new_edges.contains_key(&u.edge))
            {
                continue;
            }
            let mut loops = Vec::new();
            for l in &face.loops {
                let mut walk = Vec::new();
                for u in l {
                    meter.tick()?;
                    let pcurve = match &u.pcurve {
                        ChartCurve::Written(id) => *id,
                        ChartCurve::Mapped { curve, .. } => m.add_curve2(curve.clone()),
                    };
                    let edge = new_edges
                        .get(&u.edge)
                        .copied()
                        .unwrap_or(EdgeKey::Kept(u.edge));
                    walk.push((edge, u.orientation, pcurve));
                }
                loops.push(
                    effective_uses(face.orientation, walk)
                        .into_iter()
                        .map(|(edge, orientation, pcurve)| StoredUse {
                            edge,
                            orientation,
                            pcurve,
                        })
                        .collect(),
                );
            }
            let original = m.face(id)?.tolerance();
            if face.tolerance > original {
                // This floor is inherited from the joined faces.
                rewrite.face_tolerances.insert(id, face.tolerance);
            }
            rewrite.faces.insert(id, loops);
            for &parent in &face.joined {
                rewrite.joined_faces.insert(parent, id);
                rewrite.omitted_faces.insert(parent);
            }
        }
        Ok(rewrite)
    }
}

fn tolerance_growth(
    m: &Model,
    entity: arris_topo::Shape,
    before: f64,
    wanted: f64,
) -> Result<(), OpError> {
    if wanted > before && wanted > m.precision().max_tolerance {
        return Err(OpError::Tolerance { entity, wanted });
    }
    Ok(())
}

fn missing(what: &'static str) -> OpError {
    OpError::Internal(Fault::Invariant { what })
}
