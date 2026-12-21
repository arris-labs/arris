//! Whole-loop and opposite-use proofs for ADR-0152.
mod decode;

use arris_geom::Surface;
use arris_math::{Point3, Vec2};
use arris_topo::{
    Body, Edge, EdgeId, EntityId, Face, Model, NotFound, Orientation, Shell, VertexId,
    entity::BodyKind,
};
use decode::{Chart, Failure, Image};
use std::collections::BTreeMap;

#[derive(Debug)]
enum Error {
    Invalid(NotFound),
    Uncertified(EntityId, Failure),
}

impl From<NotFound> for Error {
    fn from(value: NotFound) -> Self {
        Self::Invalid(value)
    }
}

type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Position {
    shell: usize,
    face: usize,
    loop_index: usize,
    coedge: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TrimUse {
    position: Position,
    edge: Edge,
    image: Image,
    opposite: Position,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Region {
    Disc {
        center: Point3,
        radius: f64,
        normal_z: i8,
    },
    Wall {
        axis: arris_math::Point2,
        radius: f64,
        low: f64,
        high: f64,
        start: Vec2,
        sweep: i8,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct TrimRegion {
    shell: Shell,
    face: Face,
    region: Region,
    outer: Vec<TrimUse>,
}

struct Side {
    chart: Chart,
    start: VertexId,
    end: VertexId,
    usage: TrimUse,
}

fn wall(sides: &[Side]) -> Option<Region> {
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
    let Image::Arc {
        center,
        radius,
        start,
        sweep,
        ..
    } = bottom.usage.image
    else {
        return None;
    };
    let Image::Arc { center: other, .. } = top.usage.image else {
        return None;
    };
    Some(Region::Wall {
        axis: center.xy(),
        radius,
        low: center.z.min(other.z),
        high: center.z.max(other.z),
        start,
        sweep,
    })
}

fn disc(sides: &[Side], orientation: Orientation) -> Option<Region> {
    let Image::Arc {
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
        let Image::Arc {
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
    (width == 2).then_some(Region::Disc {
        center,
        radius,
        normal_z: sweep.signum(),
    })
}

fn boundary(m: &Model, shell: Shell, face: Face, position: Position) -> Result<TrimRegion> {
    let f = m.face(face.id)?;
    let surface = m.surface(f.surface())?;
    let invalid = || Error::Uncertified(face.id.into(), Failure::Boundary);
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
            return Err(Error::Uncertified(face.id.into(), Failure::Unsupported));
        }
    }
    let mut sides = Vec::new();
    for (coedge, c) in outer.coedges().iter().enumerate() {
        let position = Position { coedge, ..position };
        let edge = c.edge_use().oriented_by(face.orientation);
        let e = m.edge(edge.id)?;
        let reject = |reason| Error::Uncertified(edge.id.into(), reason);
        let (curve, range) = e.curve().ok_or_else(|| reject(Failure::Unsupported))?;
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
        region,
        outer: sides.into_iter().map(|s| s.usage).collect(),
    })
}

fn pair(regions: &mut [TrimRegion]) -> Result<()> {
    let mut edges = BTreeMap::<EdgeId, Vec<TrimUse>>::new();
    for u in regions.iter().flat_map(|r| &r.outer) {
        let uses = edges.entry(u.edge.id).or_default();
        if uses.len() == 2 {
            return Err(Error::Uncertified(u.edge.id.into(), Failure::Pairing));
        }
        uses.push(*u);
    }
    for u in regions.iter_mut().flat_map(|r| &mut r.outer) {
        let invalid = || Error::Uncertified(u.edge.id.into(), Failure::Pairing);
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

fn regions(m: &Model, body: Body) -> Result<Vec<TrimRegion>> {
    let b = m.body(body.id)?;
    if b.kind() != BodyKind::Solid
        || b.shells().is_empty()
        || !b.free_edges().is_empty()
        || !b.free_vertices().is_empty()
    {
        return Err(Error::Uncertified(body.id.into(), Failure::Unsupported));
    }
    // The usual body walk deduplicates ids. Here a repeated occurrence
    // must reach pairing, even when it repeats an entire shell.
    let mut result = Vec::new();
    for (si, shell) in b.shells().iter().enumerate() {
        let shell = shell.oriented_by(body.orientation);
        let faces = m.shell(shell.id)?.faces();
        if faces.is_empty() {
            return Err(Error::Uncertified(shell.id.into(), Failure::Boundary));
        }
        for (fi, face) in faces.iter().enumerate() {
            let position = Position {
                shell: si,
                face: fi,
                loop_index: 0,
                coedge: 0,
            };
            result.push(boundary(
                m,
                shell,
                face.oriented_by(shell.orientation),
                position,
            )?);
        }
    }
    pair(&mut result)?;
    Ok(result)
}

#[cfg(test)]
mod tests;
