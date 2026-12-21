//! Whole-loop and opposite-use proofs for ADR-0152 and ADR-0153.
mod decode;
mod plate;

use crate::OpError;
use arris_geom::Surface;
use arris_math::{Control, Interrupted, Meter, Point2, Point3, Vec2};
use arris_topo::{
    Body, Edge, EdgeId, EntityId, Face, Model, NotFound, Orientation, Shell, VertexId,
    entity::BodyKind,
};
use decode::Chart;
use std::collections::BTreeMap;

#[derive(Debug)]
enum Error {
    Invalid(NotFound),
    Interrupted(Interrupted),
    Uncertified(EntityId, TrimReason),
}

impl From<NotFound> for Error {
    fn from(value: NotFound) -> Self {
        Self::Invalid(value)
    }
}

impl From<Interrupted> for Error {
    fn from(value: Interrupted) -> Self {
        Self::Interrupted(value)
    }
}

type Result<T> = core::result::Result<T, Error>;

/// Result of decoding all world-space trim images of a body.
#[derive(Debug, Clone, PartialEq)]
pub enum TrimEvidence {
    /// Every shell and face occurrence, in the body's stored order.
    Complete(Vec<TrimRegion>),
    /// The first occurrence that prevents a complete proof.
    Uncertified {
        /// Entity where the proof stopped.
        entity: EntityId,
        /// Why the proof stopped.
        reason: TrimReason,
    },
}

/// Why an exact region or use could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimReason {
    /// Body or geometry kind outside the certified subset.
    Unsupported,
    /// Required exact arithmetic exceeded the supported representation.
    Arithmetic,
    /// Spatial or planar supports do not meet the exact support rules.
    Support,
    /// A stored endpoint disagrees with the decoded interval.
    Endpoint,
    /// A stored range does not encode a supported interval.
    Range,
    /// Pcurve coefficients disagree with the required forward encoding.
    Chart,
    /// Face loops do not prove the required oriented boundary.
    Boundary,
    /// An edge lacks exactly two opposite uses of the same world interval
    /// in its shell.
    Pairing,
}

/// Zero-based indices locating one coedge in the input's stored order.
/// Indices refer to the topology before applying effective orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TrimPosition {
    /// Shell occurrence in the body.
    pub shell: usize,
    /// Face occurrence in the shell.
    pub face: usize,
    /// Loop in the face.
    pub loop_index: usize,
    /// Coedge in the loop.
    pub coedge: usize,
}

/// One oriented coedge and its bounded world-space trim image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrimUse {
    /// TrimPosition of this occurrence.
    pub position: TrimPosition,
    /// Edge handle with effective orientation composed through the body,
    /// shell, face and coedge.
    pub edge: Edge,
    /// World interval traversed in the effective direction.
    pub image: TrimImage,
    /// Other occurrence of this edge, which traverses the interval in
    /// reverse. A seam's opposite lies on the same face.
    pub opposite: TrimPosition,
}

/// A directed, bounded interval on an exact world-space support.
/// Spatial coordinates and radii are binary64 values interpreted as exact
/// dyadics, with signed zeros equal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrimImage {
    /// Bounded straight segment.
    Line {
        /// First endpoint in effective traversal order.
        start: Point3,
        /// Last endpoint in effective traversal order.
        end: Point3,
    },
    /// Circular arc on a horizontal plane.
    Arc {
        /// Center in world space, including its exact height.
        center: Point3,
        /// Exact radius.
        radius: f64,
        /// World XY unit ray from the center to the first endpoint.
        start: Vec2,
        /// World XY unit ray from the center to the last endpoint.
        end: Vec2,
        /// Signed count of half turns about world +Z. Positive is
        /// counterclockwise viewed from +Z. Magnitude two is one full turn.
        sweep: i8,
    },
}

/// Radial direction of the oriented cylinder normal.
/// The material lies on the side opposite that normal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimWallSide {
    /// Normal points away from the axis.
    Outward,
    /// Normal points toward the axis.
    Inward,
}

/// Exact support and oriented region described by a face occurrence.
/// The material lies on the negative side of the oriented normal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrimRegionKind {
    /// Disc on a horizontal plane.
    Disc {
        /// World center and exact height.
        center: Point3,
        /// Exact radius.
        radius: f64,
        /// Oriented normal, +1 for +Z and −1 for −Z.
        normal_z: i8,
    },
    /// Vertical cylinder region bounded by an angular and axial interval.
    Wall {
        /// World XY coordinates of the axis.
        axis: Point2,
        /// Exact radius.
        radius: f64,
        /// Lower world Z bound.
        low: f64,
        /// Upper world Z bound.
        high: f64,
        /// Initial world XY unit ray of the angular interval.
        start: Vec2,
        /// Signed count of half turns about +Z from `start`. Magnitude
        /// two covers the full circumference.
        sweep: i8,
        /// Direction of the oriented radial normal.
        side: TrimWallSide,
    },
    /// Horizontal plane region defined by its loops.
    Planar {
        /// World support origin, whose Z gives the exact plane height.
        origin: Point3,
        /// Oriented normal, +1 for +Z and −1 for −Z.
        normal_z: i8,
    },
    /// Vertical plane region defined by its loops.
    VerticalPlanar {
        /// Exact world support origin.
        origin: Point3,
        /// Oriented horizontal normal, one of ±X and ±Y in world XY.
        normal_xy: Vec2,
    },
}

/// Role of a boundary loop in its face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimLoopRole {
    /// Exterior boundary.
    Outer,
    /// Boundary of a hole.
    Inner,
}

/// One oriented loop of a face's trim region.
#[derive(Debug, Clone, PartialEq)]
pub struct TrimLoop {
    /// The loop's role in the face.
    pub role: TrimLoopRole,
    /// Coedge occurrences in effective traversal order.
    pub uses: Vec<TrimUse>,
}

/// Exact bounded region and trims for one oriented face occurrence.
#[derive(Debug, Clone, PartialEq)]
pub struct TrimRegion {
    /// Shell handle oriented by the input body.
    pub shell: Shell,
    /// Face handle oriented by the shell and body.
    pub face: Face,
    /// TrimRegionKind and oriented support.
    pub kind: TrimRegionKind,
    /// Boundary loops in stored order, with coedges in traversal order.
    pub loops: Vec<TrimLoop>,
}

struct Side {
    chart: Chart,
    start: VertexId,
    end: VertexId,
    usage: TrimUse,
}

fn wall(sides: &[Side]) -> Option<TrimRegionKind> {
    // Rotate the walk to the lower rim in chart coordinates. On a
    // negative axis this is the upper rim in world coordinates.
    let first = sides
        .iter()
        .position(|s| matches!(s.chart, Chart::Rim { v: 0., .. }))?;
    let mut walk = sides.iter().cycle().skip(first);
    let bottom = walk.next()?;
    let right_side = walk.next()?;
    let top = walk.next()?;
    let left_side = walk.next()?;
    let Chart::Rim { left, right, .. } = bottom.chart else {
        return None;
    };
    let Chart::Generator { height, column } = right_side.chart else {
        return None;
    };
    if sides.len() != 4
        || column != right
        || top.chart
            != (Chart::Rim {
                left,
                right,
                v: height,
            })
        || left_side.chart
            != (Chart::Generator {
                column: left,
                height,
            })
        || [bottom, right_side, top, left_side].map(|s| s.usage.edge.orientation)
            != [
                Orientation::Forward,
                Orientation::Forward,
                Orientation::Reversed,
                Orientation::Reversed,
            ]
    {
        return None;
    }
    let TrimImage::Arc {
        center,
        radius,
        start,
        sweep,
        ..
    } = bottom.usage.image
    else {
        return None;
    };
    let TrimImage::Arc { center: other, .. } = top.usage.image else {
        return None;
    };
    Some(TrimRegionKind::Wall {
        axis: center.xy(),
        radius,
        low: center.z.min(other.z),
        high: center.z.max(other.z),
        start,
        sweep,
        side: TrimWallSide::Outward,
    })
}

fn disc(sides: &[Side], orientation: Orientation) -> Option<TrimRegionKind> {
    let TrimImage::Arc {
        center,
        radius,
        sweep,
        ..
    } = sides.first()?.usage.image
    else {
        return None;
    };
    // Each decoded circle has the plane's center and oriented normal.
    // Forward travel plus vertex incidence therefore joins tangentially.
    let mut width = 0;
    for side in sides {
        let TrimImage::Arc {
            radius: r,
            sweep: turn,
            ..
        } = side.usage.image
        else {
            return None;
        };
        if side.chart != Chart::Cap || side.usage.edge.orientation != orientation || radius != r {
            return None;
        }
        width += turn.abs();
    }
    (width == 2).then_some(TrimRegionKind::Disc {
        center,
        radius,
        normal_z: sweep.signum(),
    })
}

fn boundary(
    m: &Model,
    shell: Shell,
    face: Face,
    position: TrimPosition,
    meter: &mut Meter<'_>,
) -> Result<TrimRegion> {
    let f = m.face(face.id)?;
    let surface = m.surface(f.surface())?;
    let invalid = || Error::Uncertified(face.id.into(), TrimReason::Boundary);
    let [outer] = f.loops() else {
        return Err(invalid());
    };
    let count = outer.coedges().len();
    match surface {
        Surface::Plane { .. } if (1..=2).contains(&count) => (),
        Surface::Cylinder { .. } if count == 4 && face.orientation == Orientation::Forward => (),
        Surface::Plane { .. } | Surface::Cylinder { .. } => return Err(invalid()),
        Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Nurbs(_) => {
            return Err(Error::Uncertified(face.id.into(), TrimReason::Unsupported));
        }
    }
    let mut sides = Vec::new();
    for (coedge, c) in outer.coedges().iter().enumerate() {
        meter.tick()?;
        let position = TrimPosition { coedge, ..position };
        let edge = c.edge_use().oriented_by(face.orientation);
        let e = m.edge(edge.id)?;
        let reject = |reason| Error::Uncertified(edge.id.into(), reason);
        let (curve, range) = e.curve().ok_or_else(|| reject(TrimReason::Unsupported))?;
        let (chart, image) = decode::decode(
            surface,
            m.curve(curve)?,
            m.curve2(c.pcurve())?,
            range,
            [m.vertex(e.start())?.point(), m.vertex(e.end())?.point()],
            edge.orientation,
        )
        .map_err(reject)?;
        let (start, end) = match c.orientation() {
            Orientation::Forward => (e.start(), e.end()),
            Orientation::Reversed => (e.end(), e.start()),
        };
        sides.push(Side {
            chart,
            start,
            end,
            usage: TrimUse {
                position,
                edge,
                image,
                opposite: position,
            },
        });
    }
    if sides
        .iter()
        .zip(sides.iter().cycle().skip(1))
        .any(|(a, b)| a.end != b.start)
    {
        return Err(invalid());
    }
    let region = if count == 4 {
        wall(&sides)
    } else {
        disc(&sides, face.orientation)
    }
    .ok_or_else(invalid)?;
    if face.orientation == Orientation::Reversed {
        sides.reverse();
    }
    Ok(TrimRegion {
        shell,
        face,
        kind: region,
        loops: vec![TrimLoop {
            role: TrimLoopRole::Outer,
            uses: sides.into_iter().map(|s| s.usage).collect(),
        }],
    })
}

fn pair(regions: &mut [TrimRegion], meter: &mut Meter<'_>) -> Result<()> {
    let mut edges = BTreeMap::<EdgeId, Vec<TrimUse>>::new();
    for u in regions.iter().flat_map(|r| &r.loops).flat_map(|l| &l.uses) {
        meter.tick()?;
        let uses = edges.entry(u.edge.id).or_default();
        if uses.len() == 2 {
            return Err(Error::Uncertified(u.edge.id.into(), TrimReason::Pairing));
        }
        uses.push(*u);
    }
    for u in regions
        .iter_mut()
        .flat_map(|r| &mut r.loops)
        .flat_map(|l| &mut l.uses)
    {
        meter.tick()?;
        let invalid = || Error::Uncertified(u.edge.id.into(), TrimReason::Pairing);
        let Some([a, b]) = edges.get(&u.edge.id).map(Vec::as_slice) else {
            return Err(invalid());
        };
        let other = if u.position == a.position { b } else { a };
        if u.position.shell != other.position.shell
            || u.position == other.position
            || u.edge != other.edge.reversed()
            || u.image != other.image.reversed()
        {
            return Err(invalid());
        }
        u.opposite = other.position;
    }
    Ok(())
}

/// Decodes exact oriented trim regions in signed cardinal frames for
/// vertical cylinders with disc caps (ADR-0152) and single-shell
/// rectangular plates with vertical through bores (ADR-0153).
/// Each region includes every loop occurrence, including both
/// uses of a periodic seam. Shapes outside this subset and coefficients
/// that fail the exact checks yield [`TrimEvidence::Uncertified`].
///
/// Check body validity and coverage across regions separately. The query
/// reads the model and recomputes evidence on each call.
///
/// An unresolved handle returns [`OpError::NotFound`]. The meter checks
/// control on entry, at each shell, face and coedge, and while pairing
/// occurrences. A stop returns [`OpError::Interrupted`].
///
/// ```
/// use arris_math::{Axis, Point3};
/// use arris_ops::{Control, primitive_cylinder};
/// use arris_ops::query::{TrimEvidence, TrimRegionKind, world_trim_images};
/// use arris_topo::Model;
///
/// let mut model = Model::default();
/// let (body, _) = primitive_cylinder(
///     &mut model, Axis::z_at(Point3::origin()), 2.0, 3.0, &Control::NONE,
/// )?;
/// let TrimEvidence::Complete(regions) = world_trim_images(&model, body, &Control::NONE)? else {
///     panic!("expected exact cylinder trims");
/// };
/// assert_eq!(regions.len(), 3);
/// assert!(regions.iter().any(|region| matches!(region.kind,
///     TrimRegionKind::Wall { radius: 2.0, low: 0.0, high: 3.0, sweep: 2, .. }
/// )));
/// # Ok::<(), arris_ops::OpError>(())
/// ```
pub fn world_trim_images(
    m: &Model,
    body: Body,
    control: &Control<'_>,
) -> core::result::Result<TrimEvidence, OpError> {
    let mut meter = Meter::new(control);
    meter.tick()?;
    match regions(m, body, &mut meter) {
        Ok(regions) => Ok(TrimEvidence::Complete(regions)),
        Err(Error::Uncertified(entity, reason)) => Ok(TrimEvidence::Uncertified { entity, reason }),
        Err(Error::Invalid(missing)) => Err(missing.into()),
        Err(Error::Interrupted(stop)) => Err(stop.into()),
    }
}

fn has_inward_wall(m: &Model, shell: Shell, faces: &[Face], meter: &mut Meter<'_>) -> Result<bool> {
    for face in faces {
        meter.tick()?;
        if face.oriented_by(shell.orientation).orientation == Orientation::Reversed
            && matches!(
                m.surface(m.face(face.id)?.surface())?,
                Surface::Cylinder { .. }
            )
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn plate_region(
    m: &Model,
    shell: Shell,
    face: Face,
    position: TrimPosition,
    meter: &mut Meter<'_>,
) -> Result<TrimRegion> {
    let (support, loops) = plate::boundary(m, face, position, meter)?;
    let kind = match support {
        plate::Support::Plane { origin, normal } if normal.z == 0. => {
            TrimRegionKind::VerticalPlanar {
                origin,
                normal_xy: Vec2::new(normal.x, normal.y),
            }
        }
        plate::Support::Plane { origin, normal } => TrimRegionKind::Planar {
            origin,
            normal_z: if normal.z > 0. { 1 } else { -1 },
        },
        plate::Support::Wall {
            center,
            radius,
            start,
            sweep,
            high,
        } => TrimRegionKind::Wall {
            axis: Point2::new(center.x, center.y),
            radius,
            low: center.z,
            high,
            start,
            sweep,
            side: TrimWallSide::Inward,
        },
    };
    Ok(TrimRegion {
        shell,
        face,
        kind,
        loops,
    })
}

fn regions(m: &Model, body: Body, meter: &mut Meter<'_>) -> Result<Vec<TrimRegion>> {
    let b = m.body(body.id)?;
    if b.kind() != BodyKind::Solid
        || b.shells().is_empty()
        || !b.free_edges().is_empty()
        || !b.free_vertices().is_empty()
    {
        return Err(Error::Uncertified(body.id.into(), TrimReason::Unsupported));
    }
    // The usual body walk deduplicates ids. Here a repeated occurrence
    // must reach pairing, even when it repeats an entire shell.
    let mut result = Vec::new();
    for (si, shell) in b.shells().iter().enumerate() {
        meter.tick()?;
        let shell = shell.oriented_by(body.orientation);
        let faces = m.shell(shell.id)?.faces();
        if faces.is_empty() {
            return Err(Error::Uncertified(shell.id.into(), TrimReason::Boundary));
        }
        // Disc caps, outward walls and other surface kinds cannot pass
        // the plate boundary proof. Additional shells keep the cylinder
        // contract and cannot introduce plate or cavity evidence.
        let decode_boundary = if b.shells().len() == 1 && has_inward_wall(m, shell, faces, meter)? {
            plate_region
        } else {
            boundary
        };
        for (fi, face) in faces.iter().enumerate() {
            meter.tick()?;
            let position = TrimPosition {
                shell: si,
                face: fi,
                loop_index: 0,
                coedge: 0,
            };
            result.push(decode_boundary(
                m,
                shell,
                face.oriented_by(shell.orientation),
                position,
                meter,
            )?);
        }
    }
    pair(&mut result, meter)?;
    Ok(result)
}

#[cfg(test)]
mod tests;
