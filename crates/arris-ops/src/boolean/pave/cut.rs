//! Rulings where a binary cut can expose two material sectors.

use std::collections::BTreeSet;

use arris_geom::region2::Side;
use arris_geom::{Curve, MeetKind, Surface};
use arris_math::{Point3, RELATIVE_ROUNDING, is_negligible, real};
use arris_topo::{EdgeId, FaceId};

use super::{Along, Block, Build, CutContacts, End};
use crate::boolean::faces::FaceInfo;
use crate::boolean::{Pave, SectionCurve};
use crate::error::OpError;
use crate::rebuild::ERef;

impl Build<'_, '_> {
    /// Add the split only when both ends already join the target wall and
    /// a crossing section of the tool wall. The existing paves then end
    /// the ruling and both wall arrangements at the same vertices.
    pub(super) fn split_cut_contacts(&mut self) -> Result<CutContacts, OpError> {
        let mut splits = CutContacts::new();
        for (index, contact) in self.contacts.iter().enumerate() {
            self.tick()?;
            let (plane, cylinder) = self.pair_infos(contact.pair);
            let (Surface::Plane { frame: p }, Surface::Cylinder { frame: c, radius }) =
                (plane.surface, cylinder.surface)
            else {
                continue;
            };
            let offset = c.origin() - p.origin();
            let normal = p.z().into_inner();
            let signed_distance = normal.dot(&offset);
            let distance_scale = normal.abs().dot(&offset.abs()) + radius;
            // A common translation can round each stored origin before
            // subtraction. Project those rounding errors along the normal
            // as well as allowing for the local distance arithmetic.
            let half_ulp = |x: f64| {
                let x = x.abs();
                (-real::next_down(-x) - x) * 0.5
            };
            let origin_rounding = p.origin().coords.map(half_ulp) + c.origin().coords.map(half_ulp);
            let distance_rounding =
                RELATIVE_ROUNDING * distance_scale + normal.abs().dot(&origin_rounding);
            // Both operand faces survive locally when the cylinder is the
            // tool's outer wall and its axis lies inside the target.
            if cylinder.orientation.is_reversed()
                || signed_distance * plane.orientation.sign() >= 0.0
                || !distance_rounding.is_finite()
                || !is_negligible(p.z().dot(&c.z()), 1.0)
                || (signed_distance.abs() - radius).abs() > distance_rounding
            {
                continue;
            }
            let curve = &self.pairs[contact.pair].intersection.curves()[contact.curve].curve;
            let Curve::Line { origin, .. } = curve else {
                continue;
            };
            let parameters = [contact.range.lo(), contact.range.hi()];
            let ends = parameters.map(|t| curve.point(t));
            let roundoff = parameters[0].abs().max(parameters[1].abs()) + origin.coords.norm();
            let Some([start, end]) = self.cut_contact_ends(plane, cylinder.id, ends, roundoff)?
            else {
                continue;
            };

            let edge = if cylinder.domain.side(contact.uv[1]).0 == Side::Inside {
                let section = self.section_edge(
                    [0, 1],
                    (plane, cylinder),
                    curve,
                    contact.range,
                    contact.uv,
                    self.curves.len(),
                    start,
                    end,
                )?;
                for v in [start, end] {
                    self.vertices[v].floor = self.vertices[v].floor.max(section.tolerance);
                }
                let k = self.sections.len();
                self.sections.push(section);
                self.curves.push(SectionCurve {
                    pair: contact.pair,
                    index: contact.curve,
                    curve: curve.clone(),
                    paves: vec![
                        Pave {
                            t: parameters[0],
                            vertex: start,
                        },
                        Pave {
                            t: parameters[1],
                            vertex: end,
                        },
                    ],
                    edges: vec![k],
                });
                ERef::Section(k)
            } else {
                let Some((edge, block)) =
                    self.cut_contact_seam(cylinder, [start, end], ends, roundoff)?
                else {
                    continue;
                };
                let index = block.index;
                self.along.push(Along {
                    pair: contact.pair,
                    operand: 1,
                    edge,
                    block,
                });
                ERef::Sub { edge, index }
            };
            splits.insert(edge, index);
        }
        Ok(splits)
    }

    /// Each endpoint is a unique existing section vertex on the target
    /// wall's boundary and on a crossing section of the tool wall.
    fn cut_contact_ends(
        &self,
        plane: &FaceInfo<'_>,
        cylinder: FaceId,
        ends: [Point3; 2],
        roundoff: f64,
    ) -> Result<Option<[usize; 2]>, OpError> {
        let mut vertices = [None, None];
        for section in &self.sections {
            self.tick()?;
            let curve = &self.curves[section.curve];
            let pair = &self.pairs[curve.pair];
            if pair.b != cylinder
                || pair.intersection.curves()[curve.index].kind != MeetKind::Crossing
            {
                continue;
            }
            for v in [section.start, section.end] {
                let point = self.vertices[v].point(self.m);
                for (k, &end) in ends.iter().enumerate() {
                    if same_point(end, point, roundoff) {
                        if vertices[k].is_some_and(|old| v != old) {
                            return Ok(None);
                        }
                        vertices[k] = Some(v);
                    }
                }
            }
        }
        let [Some(start), Some(end)] = vertices else {
            return Ok(None);
        };
        if start == end {
            return Ok(None);
        }
        let mut on_plane = [false, false];
        for &edge in plane.edges() {
            self.tick()?;
            let Some(info) = self.edge_info(0, edge) else {
                continue;
            };
            for (k, vertex) in [start, end].into_iter().enumerate() {
                on_plane[k] |= info
                    .ends
                    .iter()
                    .any(|(id, _, _)| self.at_section_vertex(End::Operand(*id), vertex));
            }
            for pave in self.paves.get(&edge).into_iter().flatten() {
                self.tick()?;
                on_plane[0] |= pave.vertex == start;
                on_plane[1] |= pave.vertex == end;
            }
            if on_plane == [true, true] {
                return Ok(Some([start, end]));
            }
        }
        Ok(None)
    }

    fn at_section_vertex(&self, end: End, vertex: usize) -> bool {
        match end {
            End::Section(k) => k == vertex,
            End::Operand(id) => self.vertices[vertex].existing.contains(&id),
        }
    }

    /// Locate the block of a written seam that is the entire ruling.
    /// The endpoints certify coincidence for two straight lines.
    fn cut_contact_seam(
        &self,
        face: &FaceInfo<'_>,
        [start, end]: [usize; 2],
        ends: [Point3; 2],
        roundoff: f64,
    ) -> Result<Option<(EdgeId, Block)>, OpError> {
        let mut seen = BTreeSet::new();
        for &(edge, _) in &face.uses {
            self.tick()?;
            if seen.insert(edge) {
                continue;
            }
            let Some(info) = self.edge_info(1, edge) else {
                continue;
            };
            if !matches!(info.curve, Curve::Line { .. }) {
                continue;
            }
            for block in self.blocks_of(info) {
                self.tick()?;
                let expected = if self.at_section_vertex(block.start, start)
                    && self.at_section_vertex(block.end, end)
                {
                    ends
                } else if self.at_section_vertex(block.start, end)
                    && self.at_section_vertex(block.end, start)
                {
                    [ends[1], ends[0]]
                } else {
                    continue;
                };
                let [lo, hi] = [block.range.lo(), block.range.hi()];
                if same_point(info.curve.point(lo), expected[0], roundoff)
                    && same_point(info.curve.point(hi), expected[1], roundoff)
                {
                    return Ok(Some((edge, block)));
                }
            }
        }
        Ok(None)
    }
}

fn same_point(a: Point3, b: Point3, scale: f64) -> bool {
    let scale = scale + a.coords.norm() + b.coords.norm();
    scale.is_finite() && is_negligible((a - b).norm(), scale)
}
