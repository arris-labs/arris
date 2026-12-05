//! The flux of a field through a face (`docs/ARCHITECTURE.md` §The
//! checker): `∬ f(P, ∂P/∂u × ∂P/∂v) du dv` over the face's region in its
//! own (u, v), by Green's theorem through its loops.
//!
//! B2's enclosed volume, the lumps query's shell volumes and the mass
//! properties `arris-ops` measures are this one integral with different
//! fields, so the checker and a measurement cannot disagree about how a
//! region is integrated.

use core::fmt;

use arris_geom::integrate::{Grid, region_integral, region_integral_loop, surface_grid};
use arris_geom::{Surface, region2::Piece};
use arris_math::{Point3, Vec2, Vec3};
use arris_topo::{FaceId, Model, NotFound};

use crate::domain::{bounded_pieces, junction_turns};

/// Why a face's flux cannot be integrated.
#[derive(Debug, Clone, PartialEq)]
pub enum FluxError {
    /// The face, its surface, or an edge or pcurve of its loops does not
    /// resolve.
    NotFound(NotFound),
    /// A loop of the face has no coedge, or a coedge's range is not
    /// bounded and increasing: the checker's L1 and E1.
    Unintegrable {
        /// The face.
        face: FaceId,
    },
}

impl fmt::Display for FluxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FluxError::NotFound(e) => write!(f, "{e}"),
            FluxError::Unintegrable { face } => {
                write!(f, "{face}: a loop has no coedge or an unbounded range")
            }
        }
    }
}

impl std::error::Error for FluxError {}

impl From<NotFound> for FluxError {
    fn from(e: NotFound) -> Self {
        FluxError::NotFound(e)
    }
}

/// `∬ integrand(P, ∂P/∂u × ∂P/∂v) du dv` over `face`'s region in its own
/// (u, v): the flux through the face, with its surface's normal, of the
/// field whose divergence `integrand` is the matching term of.
///
/// Guarantees: each loop is integrated by [`surface_loop_integral`] on
/// the surface's [`surface_grid`]. The loops are summed in stored order,
/// so a counter-clockwise outer loop counts positively and a clockwise
/// hole subtracts itself. The sign is the face's; a caller integrating over a
/// shell multiplies by each face use's orientation. `integrand` receives
/// the surface point and the unnormalised normal, whose length is the area
/// element.
///
/// Errors: [`FluxError::NotFound`], [`FluxError::Unintegrable`].
///
/// ```
/// use arris_check::flux::face_flux;
/// use arris_debug::sample;
/// use arris_topo::Model;
/// use arris_math::Point3;
///
/// let mut m = Model::default();
/// let body = sample::cuboid(&mut m, Point3::origin(), Point3::new(4.0, 3.0, 2.0))?;
/// // `P / 3` has divergence one: its flux out of the box is the volume.
/// let mut volume = 0.0;
/// for f in m.faces(body)? {
///     volume += f.orientation.sign() * face_flux(&m, f.id, |p, n| p.coords.dot(&n) / 3.0)?;
/// }
/// assert!((volume - 24.0).abs() < 1e-12);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn face_flux(
    model: &Model,
    face: FaceId,
    integrand: impl Fn(Point3, Vec3) -> f64,
) -> Result<f64, FluxError> {
    let entity = model.face(face)?;
    let surface = model.surface(entity.surface())?;
    let grid = surface_grid(surface);
    let mut total = 0.0;
    for l in entity.loops() {
        let Some(pieces) = bounded_pieces(model, l)? else {
            return Err(FluxError::Unintegrable { face });
        };
        total += surface_loop_integral(
            &pieces,
            surface,
            &grid,
            model.precision().parametric_tolerance,
            &integrand,
        );
    }
    Ok(total)
}

/// The boundary integral of one loop for a field of the surface point
/// and its unnormalised normal. Pass the surface's [`surface_grid`] and
/// the model's parametric tolerance. Align consecutive pcurves across
/// L2's one-period junctions and join residual gaps next to spline
/// pcurves in the resulting chart. If the walk winds by a nonzero number
/// of periods or a step of more than half a period fails L2, integrate
/// the original pieces without joins.
pub fn surface_loop_integral(
    pieces: &[Piece<'_>],
    surface: &Surface,
    grid: &Grid,
    tolerance: f64,
    integrand: impl Fn(Point3, Vec3) -> f64,
) -> f64 {
    let f = |u, v| {
        let e = surface.eval(u, v);
        integrand(e.point, e.du.cross(&e.dv))
    };
    let periods = surface.period();
    if periods == [None; 2] {
        return region_integral_loop(pieces, grid, f);
    }
    let mut turns = [0; 2];
    let mut offsets = Vec::with_capacity(pieces.len());
    for (piece, next) in pieces.iter().zip(pieces.iter().cycle().skip(1)) {
        offsets.push(turns);
        let end = piece.last();
        let delta = next.first() - end;
        // Below half a period, a step accepted by L2 is a same-chart
        // junction. Only potential chart jumps need the surface speeds.
        if periods
            .iter()
            .enumerate()
            .any(|(axis, period)| period.is_some_and(|p| delta[axis].abs() > 0.5 * p))
        {
            let Some(jump) = junction_turns(surface, periods, end, delta, tolerance) else {
                return region_integral(pieces, grid, f);
            };
            for axis in 0..2 {
                turns[axis] -= jump[axis];
            }
        }
    }
    if turns != [0; 2] {
        return region_integral(pieces, grid, f);
    }
    if offsets.iter().all(|shift| *shift == [0; 2]) {
        return region_integral_loop(pieces, grid, f);
    }

    let translated: Vec<_> = pieces
        .iter()
        .zip(offsets)
        .map(|(piece, shift)| {
            (shift != [0; 2]).then(|| {
                let offset = Vec2::from(
                    [0, 1].map(|axis| shift[axis] as f64 * periods[axis].unwrap_or(0.0)),
                );
                piece.curve.translated(offset)
            })
        })
        .collect();
    let lifted: Vec<_> = pieces
        .iter()
        .zip(&translated)
        .map(|(piece, curve)| Piece {
            curve: curve.as_ref().unwrap_or(piece.curve),
            ..*piece
        })
        .collect();
    region_integral_loop(&lifted, grid, f)
}
