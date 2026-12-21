//! Read-only Python records for exact world-space trim evidence.

use arris::ops::query as kernel;
use arris::topo::{Orientation, Shape};
use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use crate::handle::{Edge, Face, Shell};
use crate::kernel_error::entity;
use crate::model::Model;

/// Zero-based location of a coedge in stored topology order.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// usage = evidence.regions[0].loops[0].uses[0]
/// p = usage.position
/// assert p.loop_index == 0
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimPosition {
    /// Shell occurrence in the body.
    shell: usize,
    /// Face occurrence in the shell.
    face: usize,
    /// Loop index in the face.
    loop_index: usize,
    /// Coedge index in the loop.
    coedge: usize,
}

/// Directed segment between exact world points.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// uses = [u for r in evidence.regions for loop in r.loops for u in loop.uses]
/// line = next(u.image for u in uses if isinstance(u.image, arris.TrimLine))
/// assert {line.start[2], line.end[2]} == {0.0, 3.0}
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimLine {
    /// World point at the start of traversal.
    start: (f64, f64, f64),
    /// World point at the end of traversal.
    end: (f64, f64, f64),
}

/// Directed circular arc on a horizontal plane.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// uses = [u for r in evidence.regions for loop in r.loops for u in loop.uses]
/// arc = next(u.image for u in uses if isinstance(u.image, arris.TrimArc))
/// assert arc.radius == 2.0 and abs(arc.sweep) == 2
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimArc {
    /// World center, including exact height.
    center: (f64, f64, f64),
    /// Exact radius.
    radius: f64,
    /// World XY ray at the start of traversal.
    start: (f64, f64),
    /// World XY ray at the end of traversal.
    end: (f64, f64),
    /// Signed number of half turns about world +Z.
    sweep: i8,
}

/// Disc with an oriented normal on a horizontal plane.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// disc = next(r.kind for r in evidence.regions if isinstance(r.kind, arris.TrimDisc))
/// assert disc.center == (0.0, 0.0, 0.0) and disc.normal_z == -1
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimDisc {
    /// World center of the disc.
    center: (f64, f64, f64),
    /// Exact radius.
    radius: f64,
    /// Oriented unit normal along world Z, +1 or −1.
    normal_z: i8,
}

/// Vertical cylinder region with exact angular and axial bounds.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// wall = next(r.kind for r in evidence.regions if isinstance(r.kind, arris.TrimWall))
/// assert (wall.low, wall.high, wall.side) == (0.0, 3.0, "outward")
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimWall {
    /// World XY position of the axis.
    axis: (f64, f64),
    /// Exact radius.
    radius: f64,
    /// Lower world Z bound.
    low: f64,
    /// Upper world Z bound.
    high: f64,
    /// Initial world XY ray of the angular interval.
    start: (f64, f64),
    /// Signed number of half turns about world +Z.
    sweep: i8,
    /// Radial direction of the normal, outward or inward.
    side: &'static str,
}

/// Oriented horizontal plane region whose boundary is given by its loops.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// assert all(not isinstance(r.kind, arris.TrimPlanar) for r in evidence.regions)
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimPlanar {
    /// World support origin, whose Z is the exact height.
    origin: (f64, f64, f64),
    /// Oriented unit normal along world Z, +1 or −1.
    normal_z: i8,
}

/// Oriented vertical plane region whose boundary is given by its loops.
///
/// ```python
/// import arris
/// from arris.build import Solid
///
/// plate = Solid.box((-10, -10, -1), (10, 10, 1))
/// bore = Solid.cylinder((4.001, 0, -2), (0, 0, 1), 1, 4)
/// result = plate.cut(bore)
/// fresh = arris.Model()
/// body = fresh.read_body(result.model.write_body(result.body)).body
/// check = fresh.check(body, "full")
/// assert check.ok and not check.unchecked
/// evidence = fresh.world_trim_images(body)
/// assert evidence.complete
/// sides = [r.kind for r in evidence.regions if isinstance(r.kind, arris.TrimVerticalPlanar)]
/// assert len(sides) == 4
/// assert {side.normal_xy for side in sides} == {(1, 0), (-1, 0), (0, 1), (0, -1)}
/// [right] = [side for side in sides if side.normal_xy == (1, 0)]
/// assert right.origin[0] == 10
/// ```
#[pyclass(frozen, get_all, eq, module = "arris")]
#[derive(Clone, Copy, PartialEq)]
pub struct TrimVerticalPlanar {
    /// Exact world support origin.
    origin: (f64, f64, f64),
    /// Signed cardinal horizontal unit normal in world XY.
    normal_xy: (f64, f64),
}

/// One coedge image in effective traversal order.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// usage = evidence.regions[0].loops[0].uses[0]
/// assert usage.edge.model == model
/// ```
#[pyclass(frozen, eq, module = "arris")]
#[derive(Clone, PartialEq)]
pub struct TrimUse {
    model: Model,
    kernel: kernel::TrimUse,
}

/// One oriented boundary loop and all its coedge occurrences.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// loop = evidence.regions[0].loops[0]
/// assert loop.role == "outer" and loop.uses
/// ```
#[pyclass(frozen, eq, module = "arris")]
#[derive(Clone, PartialEq)]
pub struct TrimLoop {
    model: Model,
    kernel: kernel::TrimLoop,
}

/// One oriented face occurrence, its support and its boundary loops.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// region = evidence.regions[0]
/// assert region.shell.model == region.face.model == model
/// ```
#[pyclass(frozen, eq, module = "arris")]
#[derive(Clone, PartialEq)]
pub struct TrimRegion {
    model: Model,
    kernel: kernel::TrimRegion,
}

/// Complete world-space trim regions or the entity and reason for refusal.
///
/// ```python
/// import arris
///
/// model = arris.Model()
/// body, _ = model.primitive_cylinder((0, 0, 0), (0, 0, 1), 2, 3)
/// evidence = model.world_trim_images(body)
/// assert evidence.complete and len(evidence.regions) == 3
/// ```
#[pyclass(frozen, eq, module = "arris")]
#[derive(Clone, PartialEq)]
pub struct TrimEvidence {
    model: Model,
    kernel: kernel::TrimEvidence,
}

impl From<kernel::TrimPosition> for TrimPosition {
    fn from(value: kernel::TrimPosition) -> Self {
        Self {
            shell: value.shell,
            face: value.face,
            loop_index: value.loop_index,
            coedge: value.coedge,
        }
    }
}

#[pymethods]
impl TrimUse {
    /// Location of this occurrence in the input's stored order.
    #[getter]
    fn position(&self) -> TrimPosition {
        self.kernel.position.into()
    }

    /// The model's edge handle in the effective orientation of the occurrence.
    #[getter]
    fn edge(&self) -> Edge {
        Edge::minted_by(&self.model, self.kernel.edge)
    }

    /// Directed world segment or arc traversed by this use.
    #[getter]
    fn image<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self.kernel.image {
            kernel::TrimImage::Line { start, end } => TrimLine {
                start: (start.x, start.y, start.z),
                end: (end.x, end.y, end.z),
            }
            .into_bound_py_any(py),
            kernel::TrimImage::Arc {
                center,
                radius,
                start,
                end,
                sweep,
            } => TrimArc {
                center: (center.x, center.y, center.z),
                radius,
                start: (start.x, start.y),
                end: (end.x, end.y),
                sweep,
            }
            .into_bound_py_any(py),
        }
    }

    /// Location of the opposite occurrence, on the same face for a seam.
    #[getter]
    fn opposite(&self) -> TrimPosition {
        self.kernel.opposite.into()
    }
}

#[pymethods]
impl TrimLoop {
    /// Whether this loop is the outer boundary or an inner boundary of a hole.
    #[getter]
    fn role(&self) -> &'static str {
        match self.kernel.role {
            kernel::TrimLoopRole::Outer => "outer",
            kernel::TrimLoopRole::Inner => "inner",
        }
    }

    /// The loop's coedges in effective traversal order.
    #[getter]
    fn uses<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            self.kernel.uses.iter().map(|&kernel| TrimUse {
                model: self.model.clone(),
                kernel,
            }),
        )
    }
}

#[pymethods]
impl TrimRegion {
    /// The model's shell handle, oriented by the input body.
    #[getter]
    fn shell(&self) -> Shell {
        Shell::minted_by(&self.model, self.kernel.shell)
    }

    /// The model's face handle, oriented by the shell and body.
    #[getter]
    fn face(&self) -> Face {
        Face::minted_by(&self.model, self.kernel.face)
    }

    /// Exact support and oriented region. Material lies opposite the normal.
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self.kernel.kind {
            kernel::TrimRegionKind::Disc {
                center,
                radius,
                normal_z,
            } => TrimDisc {
                center: (center.x, center.y, center.z),
                radius,
                normal_z,
            }
            .into_bound_py_any(py),
            kernel::TrimRegionKind::Wall {
                axis,
                radius,
                low,
                high,
                start,
                sweep,
                side,
            } => TrimWall {
                axis: (axis.x, axis.y),
                radius,
                low,
                high,
                start: (start.x, start.y),
                sweep,
                side: match side {
                    kernel::TrimWallSide::Outward => "outward",
                    kernel::TrimWallSide::Inward => "inward",
                },
            }
            .into_bound_py_any(py),
            kernel::TrimRegionKind::Planar { origin, normal_z } => TrimPlanar {
                origin: (origin.x, origin.y, origin.z),
                normal_z,
            }
            .into_bound_py_any(py),
            kernel::TrimRegionKind::VerticalPlanar { origin, normal_xy } => TrimVerticalPlanar {
                origin: (origin.x, origin.y, origin.z),
                normal_xy: (normal_xy.x, normal_xy.y),
            }
            .into_bound_py_any(py),
        }
    }

    /// Boundary loops in stored order.
    #[getter]
    fn loops<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            self.kernel.loops.iter().cloned().map(|kernel| TrimLoop {
                model: self.model.clone(),
                kernel,
            }),
        )
    }
}

impl TrimEvidence {
    pub(crate) fn new(model: &Model, kernel: kernel::TrimEvidence) -> Self {
        Self {
            model: model.clone(),
            kernel,
        }
    }
}

#[pymethods]
impl TrimEvidence {
    /// Whether the query proved all of the body's regions.
    #[getter]
    fn complete(&self) -> bool {
        matches!(self.kernel, kernel::TrimEvidence::Complete(_))
    }

    /// Regions in stored shell and face order. Empty on refusal.
    #[getter]
    fn regions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let regions = match &self.kernel {
            kernel::TrimEvidence::Complete(regions) => regions.as_slice(),
            kernel::TrimEvidence::Uncertified { .. } => &[],
        };
        PyTuple::new(
            py,
            regions.iter().cloned().map(|kernel| TrimRegion {
                model: self.model.clone(),
                kernel,
            }),
        )
    }

    /// The model's handle for the first entity that prevented certification.
    /// None when complete.
    #[getter]
    fn entity<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        match self.kernel {
            kernel::TrimEvidence::Complete(_) => Ok(None),
            kernel::TrimEvidence::Uncertified { entity: id, .. } => {
                entity(py, Some(&self.model), Shape::new(id, Orientation::Forward)).map(Some)
            }
        }
    }

    /// Why the first entity prevented certification. None when complete.
    #[getter]
    fn reason(&self) -> Option<&'static str> {
        let kernel::TrimEvidence::Uncertified { reason, .. } = self.kernel else {
            return None;
        };
        Some(match reason {
            kernel::TrimReason::Unsupported => "unsupported",
            kernel::TrimReason::Arithmetic => "arithmetic",
            kernel::TrimReason::Support => "support",
            kernel::TrimReason::Endpoint => "endpoint",
            kernel::TrimReason::Range => "range",
            kernel::TrimReason::Chart => "chart",
            kernel::TrimReason::Boundary => "boundary",
            kernel::TrimReason::Pairing => "pairing",
        })
    }
}
