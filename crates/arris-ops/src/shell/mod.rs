//! Shell (ADR-0049, ADR-0127, ADR-0128): a solid hollowed to a wall of
//! constant thickness. Assemble the body's walls, their offset skin and any
//! rim patches from `offset::pieces`. A supported inward shell can also
//! retain its exterior and assemble a sealed planar cavity. Check the
//! result at `Level::Full` in every profile.

use std::collections::BTreeSet;

use arris_math::{Control, Meter};
use arris_topo::{Body, Face, FaceId, Model, Provenance};

use crate::error::{InputReason, OffsetReason, OpError, Reason, ShellReason};
use crate::rebuild::forward;

mod assemble;
mod rim;
mod sealed;

/// The side of a body's faces a [`shell`]'s wall grows on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShellSide {
    /// The body's faces stay the outside; the cavity grows inside them,
    /// and the result fits within the body.
    Inward,
    /// The body's faces become the cavity; a skin grows outside them, and
    /// the result encloses the body.
    Outward,
}

/// Hollows the solid `body` to a wall of `thickness` and returns the result
/// with its provenance. The selected `openings` specify where the cavity can
/// meet the exterior (ADR-0049, ADR-0127, ADR-0128).
/// Each skin face lies on its source wall's surface offset by `thickness`
/// to `side`, with sharp joins. `Inward` keeps the body's walls on the
/// outside and puts the reversed skin inside them. `Outward` keeps the
/// body's walls reversed as the cavity and puts the skin outside them.
/// The body's loops and the skin's loops bound any rim faces on the
/// opening's own surface. Where two openings share an edge or one meets
/// itself across a seam, their rims share the surviving stretches at the
/// ends. The overlapping stretch lies in the mouth. Adjacent coplanar faces can open
/// a subdivided wall while retaining the surrounding wall faces and the
/// separate rim patches. With no openings the cavity is a closed void with
/// a second shell, nested inside the first. An inward shell on convex
/// planar stock also keeps its entire exterior when its one selected
/// opening clears a surviving cavity on the inside. In that case the
/// selected face stays as the cap and the cavity is a nested void. The
/// result passes the checker at `Level::Full` in every build profile.
///
/// Each kept wall face is `Modified` into itself. Each surviving skin
/// face and each copied edge or vertex is `Generated` from its source.
/// An opening is `Modified` into its surviving rim patches and `Deleted`
/// if none remains. Shared rim pieces on the original edge are `Modified`
/// from it. Pieces extending beyond it on the skin are `Generated` from
/// it. Each shell is `Modified` into the shell holding its kept faces,
/// a void's second shell is `Generated` from the body, and the body is
/// `Modified`. `arris_topo::provenance::audit` holds on every result.
/// When the exterior stays sealed, the selected face is `Modified` into
/// itself. New cavity intersections are `Generated` from the walls whose
/// offsets meet there.
///
/// Errors, the model untouched: [`OpError::Degenerate`] with
/// [`InputReason::NonFinite`] on a non-finite thickness and
/// [`InputReason::NotPositive`] on one at or below zero;
/// [`ShellReason::RepeatedOpening`] for a face listed twice,
/// [`ShellReason::OpeningNotInBody`] for one that is not the body's,
/// [`ShellReason::NoWalls`] when every face is an opening,
/// [`ShellReason::OpeningDragged`] naming an opening tangent to a wall;
/// refusals of the walls' offset as [`Reason::Offset`] naming the entity,
/// as [`crate::offset_faces`] documents them. An inward shell with one
/// opening can recover [`OffsetReason::Vanishes`] when it certifies a
/// sealed cavity. The skin running into the outer faces gives
/// [`OffsetReason::SelfIntersects`]. [`OpError::Unsupported`] is returned
/// naming two openings that share a closed edge whose vertex moves, or
/// whose skin copy leaves the edge's curve, and naming a nonplanar opening
/// whose merged rim falls into several loops. [`OpError::NotFound`] is
/// returned for a face id that does not resolve. [`OpError::Internal`]
/// carries the report when the result fails the checker.
///
/// ```
/// use arris_ops::measure::mass_properties;
/// use arris_ops::{Control, ShellSide, primitive_box, shell};
/// use arris_math::Point3;
/// use arris_topo::Model;
///
/// let mut m = Model::default();
/// let (cube, _) = primitive_box(&mut m, Point3::origin(), Point3::new(10.0, 10.0, 10.0), &Control::NONE).unwrap();
/// // The top face, at z = 10.
/// let top = m.faces(cube).unwrap().into_iter().find(|f| {
///     arris_check::classify::classify_point(&m, cube, Point3::new(5.0, 5.0, 10.0)).unwrap()
///         == arris_check::classify::Classification::On(f.shape())
/// }).unwrap();
/// let (cup, provenance) = shell(&mut m, cube, &[top], 1.0, ShellSide::Inward, &Control::NONE).unwrap();
/// let volume = mass_properties(&m, cup, &Control::NONE).unwrap().volume;
/// assert!((volume - (1000.0 - 8.0 * 8.0 * 9.0)).abs() < 1e-9);
/// // Five walls outside, five inside, and the rim.
/// assert_eq!(m.faces(cup).unwrap().len(), 11);
/// assert_eq!(provenance.modified_from(top.shape()).len(), 1);
/// ```
pub fn shell(
    m: &mut Model,
    body: Body,
    openings: &[Face],
    thickness: f64,
    side: ShellSide,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    crate::verify_solid(m, body)?;
    let b = body.shape();
    let refuse = |entities, reason| OpError::Degenerate { entities, reason };
    if !thickness.is_finite() {
        return Err(refuse(
            vec![b],
            Reason::Input(InputReason::NonFinite { what: "thickness" }),
        ));
    }
    if thickness <= 0.0 {
        return Err(refuse(
            vec![b],
            Reason::Input(InputReason::NotPositive {
                what: "thickness",
                value: thickness,
            }),
        ));
    }
    let closure = m.closure(body)?;
    let mut open: BTreeSet<FaceId> = BTreeSet::new();
    for face in openings {
        m.face(face.id)?;
        if !open.insert(face.id) {
            return Err(refuse(
                vec![forward(face.id)],
                Reason::Shell(ShellReason::RepeatedOpening),
            ));
        }
        if closure.faces.binary_search(&face.id).is_err() {
            return Err(refuse(
                vec![forward(face.id), b],
                Reason::Shell(ShellReason::OpeningNotInBody),
            ));
        }
    }
    let walls: BTreeSet<FaceId> = closure
        .faces
        .iter()
        .copied()
        .filter(|f| !open.contains(f))
        .collect();
    if walls.is_empty() {
        return Err(refuse(vec![b], Reason::Shell(ShellReason::NoWalls)));
    }
    let distance = match side {
        ShellSide::Inward => -thickness,
        ShellSide::Outward => thickness,
    };
    let mut meter = Meter::new(control);
    m.transaction(|m| {
        let result =
            m.transaction(|m| assemble::build(m, body, &open, &walls, distance, side, &mut meter));
        if let (
            ShellSide::Inward,
            [opening],
            Err(OpError::Degenerate {
                reason: Reason::Offset(OffsetReason::Vanishes),
                ..
            }),
        ) = (side, openings, &result)
            && let Some(sealed) = sealed::build(m, body, opening.id, thickness, &mut meter)?
        {
            return Ok(sealed);
        }
        result
    })
}
