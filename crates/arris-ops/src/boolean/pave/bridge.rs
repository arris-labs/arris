//! A wall section and an image at the same inherited cylinder contact.

use std::collections::BTreeMap;

use arris_geom::{Curve, Curve2, Surface, SurfaceIntersection};
use arris_math::{Interval, Meter, Point3, Vec3, is_negligible};
use arris_topo::{EdgeId, Face, FaceId, Model, ShellId};

use super::sections::{line_source_scale, pcurve_residual, same_line_block, same_written_line};
use crate::boolean::{EdgeImage, Interferences, SectionEdge};
use crate::error::OpError;

/// Keep the seam block as the ruling. The only fresh chart use is on
/// the old wall that supplied the section.
pub(in crate::boolean) struct BridgeRuling {
    pub image: usize,
    pub seam_wall: FaceId,
    pub section_side: usize,
    pub pcurve: Curve2,
    pub tolerance: f64,
}

/// Find the section/image combination at an externally tangent pair
/// of walls belonging to different shells of one operand.
pub(in crate::boolean) fn bridge_rulings(
    m: &Model,
    i: &Interferences,
    shell_of: &[BTreeMap<FaceId, ShellId>],
    faces: &[Vec<Face>],
    meter: &mut Meter<'_>,
) -> Result<BTreeMap<usize, BridgeRuling>, OpError> {
    let mut rulings = BTreeMap::new();
    let [a, b] = shell_of else {
        return Ok(rulings);
    };
    if [a, b].iter().all(|shells| {
        let mut ids = shells.values();
        let first = ids.next();
        ids.all(|id| Some(id) == first)
    }) {
        return Ok(rulings);
    }

    for (index, image) in i.images.iter().enumerate() {
        let pair = &i.pairs[image.pair];
        let receiving_side = usize::from(image.on == pair.operands[1]);
        let [seam_wall, bridge_wall] = if receiving_side == 0 {
            [pair.b, pair.a]
        } else {
            [pair.a, pair.b]
        };
        let seam = m.edge(image.edge)?;
        let Some((curve, range)) = seam.curve() else {
            continue;
        };
        let curve = m.curve(curve)?;
        if image.range != range
            || !matches!(curve, Curve::Line { .. })
            || i.blocks
                .iter()
                .any(|b| [b.a, b.b].contains(&(image.edge, image.index)))
            || !is_cylinder_seam(m, seam_wall, image.edge, range)?
        {
            continue;
        }
        let walls = &shell_of[image.operand];
        for (k, section) in i.sections.iter().enumerate() {
            let pair = &i.pairs[i.curves[section.curve].pair];
            let (section_side, section_wall) = match [pair.a, pair.b] {
                [a, b] if a == bridge_wall => (1, b),
                [a, b] if b == bridge_wall => (0, a),
                _ => continue,
            };
            if !section.shared.is_empty()
                || walls
                    .get(&section_wall)
                    .is_none_or(|id| Some(id) == walls.get(&seam_wall))
                || ![
                    (image.operand, seam_wall),
                    (image.operand, section_wall),
                    (image.on, bridge_wall),
                ]
                .into_iter()
                .all(|(side, id)| {
                    faces[side]
                        .iter()
                        .any(|f| f.id == id && !f.orientation.is_reversed())
                })
            {
                continue;
            }
            meter.tick()?;
            if let Some((pcurve, tolerance)) = certified(
                m,
                i,
                section,
                section_side,
                image,
                [seam_wall, section_wall, bridge_wall],
            )? {
                rulings.insert(
                    k,
                    BridgeRuling {
                        image: index,
                        seam_wall,
                        section_side,
                        pcurve,
                        tolerance,
                    },
                );
            }
        }
    }
    Ok(rulings)
}

fn is_cylinder_seam(
    m: &Model,
    face: FaceId,
    edge: EdgeId,
    range: Interval,
) -> Result<bool, OpError> {
    let face = m.face(face)?;
    let surface = m.surface(face.surface())?;
    let Surface::Cylinder { .. } = surface else {
        return Ok(false);
    };
    let mut uses = face
        .loops()
        .iter()
        .flat_map(|l| l.coedges())
        .filter(|u| u.edge() == edge);
    let (Some(a), Some(b), None) = (uses.next(), uses.next(), uses.next()) else {
        return Ok(false);
    };
    let (a_pc, b_pc) = (m.curve2(a.pcurve())?, m.curve2(b.pcurve())?);
    let (Curve2::Line { direction: da, .. }, Curve2::Line { direction: db, .. }) = (a_pc, b_pc)
    else {
        return Ok(false);
    };
    let d = a_pc.point(range.lo()) - b_pc.point(range.lo());
    Ok(a.orientation() != b.orientation()
        && is_negligible(da.x, 1.0)
        && da == db
        && is_negligible(d.y, range.lo().abs() + range.length())
        && is_negligible(d.x.abs() - core::f64::consts::TAU, core::f64::consts::TAU))
}

fn certified(
    m: &Model,
    i: &Interferences,
    section: &SectionEdge,
    section_side: usize,
    image: &EdgeImage,
    walls: [FaceId; 3],
) -> Result<Option<(Curve2, f64)>, OpError> {
    let seam = m.edge(image.edge)?;
    let Some((curve_id, range)) = seam.curve() else {
        return Ok(None);
    };
    let seam_curve = m.curve(curve_id)?;
    let Curve::Line { direction, .. } = seam_curve else {
        return Ok(None);
    };
    // Both endpoints are the same canonical paves, in either parameter order.
    let [start, end] = [section.start, section.end].map(|v| &i.vertices[v]);
    let (ta, reversed) =
        if start.existing.contains(&seam.start()) && end.existing.contains(&seam.end()) {
            ([section.range.lo(), section.range.hi()], false)
        } else if start.existing.contains(&seam.end()) && end.existing.contains(&seam.start()) {
            ([section.range.hi(), section.range.lo()], true)
        } else {
            return Ok(None);
        };
    if section.start == section.end {
        return Ok(None);
    }
    let [left, right, bridge] = walls.map(|f| m.face(f));
    let [left, right, bridge] = [left?, right?, bridge?];
    let [left_surface, right_surface, bridge_surface] =
        [left, right, bridge].map(|f| m.surface(f.surface()));
    let surfaces = [left_surface?, right_surface?, bridge_surface?];
    let [Some(a), Some(b), Some(c)] =
        surfaces.map(|s| radial(s, seam_curve.point(range.midpoint()), **direction))
    else {
        return Ok(None);
    };
    // Opposed old normals make the contact external. The transverse
    // bridge cuts opposite sides of its own wall into the two old
    // interiors. It also removes one side of each old wall.
    if !is_negligible((a + b).norm(), 1.0) || a.cross(&c).norm() <= m.precision().angular_tolerance
    {
        return Ok(None);
    }
    let [_, right_surface, bridge_surface] = surfaces;
    let tb = [range.lo(), range.hi()];
    let tolerance = section.tolerance.max(image.tolerance).max(seam.tolerance());
    if !same_line_block(
        &i.curves[section.curve].curve,
        ta,
        seam_curve,
        tb,
        surfaces.into_iter().map(line_source_scale).sum(),
        tolerance,
    ) || !same_written_line(
        bridge_surface,
        &section.pcurves[1 - section_side],
        ta,
        &image.pcurve,
        tb,
        bridge.tolerance().min(m.precision().parametric_tolerance),
    ) {
        return Ok(None);
    }
    // The coincident cap arrangements already share the two rim
    // crossings at each pave, one from each old wall to the bridge.
    for vertex in [start, end] {
        for wall in [left, right] {
            let uses = |f: &arris_topo::entity::Face, edge| {
                f.loops()
                    .iter()
                    .flat_map(|l| l.coedges())
                    .any(|u| u.edge() == edge)
            };
            if !vertex.crossings.iter().any(|&k| {
                let hit = &i.crossings[k];
                i.pairs[hit.pair].intersection == SurfaceIntersection::Coincident
                    && (uses(wall, hit.a) && uses(bridge, hit.b)
                        || uses(wall, hit.b) && uses(bridge, hit.a))
            }) {
                return Ok(None);
            }
        }
    }
    let old = &section.pcurves[section_side];
    let Curve2::Line { direction, .. } = old else {
        return Ok(None);
    };
    if !is_negligible(direction.x, 1.0) {
        return Ok(None);
    }
    let direction = if reversed { -*direction } else { *direction };
    let pcurve = Curve2::Line {
        origin: old.point(ta[0]) - direction.into_inner() * tb[0],
        direction,
    };
    if !same_written_line(
        right_surface,
        old,
        ta,
        &pcurve,
        tb,
        right.tolerance().min(m.precision().parametric_tolerance),
    ) || pcurve_residual(
        right_surface,
        seam_curve,
        range,
        &pcurve,
        m.precision().check_samples,
    ) > tolerance
    {
        return Ok(None);
    }
    Ok(Some((pcurve, tolerance)))
}

/// The outward radial direction is constant along an axial ruling.
fn radial(surface: &Surface, at: Point3, direction: Vec3) -> Option<Vec3> {
    let Surface::Cylinder { frame, radius } = surface else {
        return None;
    };
    let offset = at - frame.origin();
    let radial = offset - frame.z().into_inner() * frame.z().dot(&offset);
    let length = radial.norm();
    (is_negligible(frame.z().cross(&direction).norm(), 1.0)
        && is_negligible(
            length - radius,
            at.coords.norm() + line_source_scale(surface),
        ))
    .then_some(radial / *radius)
}
