//! `arris-py` — the Python binding: the package `arris` on PyPI.
//!
//! A thin 1:1 layer over the `arris` facade, one layer above it
//! (ADR-0034). Nothing here is geometry; the guarantees are the kernel's.
//! The crate is `publish = false` on crates.io and empty on
//! `wasm32-unknown-unknown`, where pyo3 does not build.
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg(not(target_arch = "wasm32"))]

mod control;
pub mod error;
mod geometry;
mod handle;
mod io;
pub mod kernel_error;
mod mesh;
mod model;
mod path;
mod profile;
mod provenance;
mod query;
mod role;
mod world_trim;

pub use control::Cancel;
pub use error::{ArrisError, BindError, Class};
pub use geometry::{CurveInfo, SurfaceInfo};
pub use handle::{Body, Edge, Face, Shell, Vertex};
pub use io::{Healing, Imported, Occurrence, Refusal, StepRead, StepSolid};
pub use mesh::Mesh;
pub use model::Model;
pub use path::{FrameLaw, Path, PathSegment};
pub use profile::{Loop, Profile, Segment};
pub use provenance::Provenance;
pub use query::{
    Clash, Distance, EulerLine, Foot, Frame, Interference, MassProperties, RayHit, Report, Section,
    SurfaceProperties, UncheckedRow, Violation,
};
pub use role::Role;
pub use world_trim::{
    TrimArc, TrimDisc, TrimEvidence, TrimLine, TrimLoop, TrimPlanar, TrimPosition, TrimRegion,
    TrimUse, TrimVerticalPlanar, TrimWall,
};

use pyo3::prelude::*;

/// The package version in PEP 440 form: the workspace's `0.5.0-dev` is
/// `0.5.0.dev0` to Python, and a release is the same string with no suffix.
pub fn python_version(cargo: &str) -> String {
    match cargo.split_once("-dev") {
        Some((release, "")) => format!("{release}.dev0"),
        _ => cargo.to_owned(),
    }
}

/// The extension module, `arris._arris`; the package's `__init__` re-exports it.
#[pymodule]
#[pyo3(name = "_arris")]
fn arris_py(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", python_version(env!("CARGO_PKG_VERSION")))?;
    error::register(module)?;
    module.add_class::<Model>()?;
    module.add_class::<Body>()?;
    module.add_class::<Shell>()?;
    module.add_class::<Face>()?;
    module.add_class::<Edge>()?;
    module.add_class::<Vertex>()?;
    module.add_class::<Cancel>()?;
    module.add_class::<Role>()?;
    module.add_class::<Segment>()?;
    module.add_class::<Loop>()?;
    module.add_class::<Profile>()?;
    module.add_class::<PathSegment>()?;
    module.add_class::<Path>()?;
    module.add_class::<FrameLaw>()?;
    module.add_class::<Provenance>()?;
    module.add_class::<Mesh>()?;
    module.add_class::<Frame>()?;
    module.add_class::<CurveInfo>()?;
    module.add_class::<SurfaceInfo>()?;
    module.add_class::<RayHit>()?;
    module.add_class::<Distance>()?;
    module.add_class::<Section>()?;
    module.add_class::<Interference>()?;
    module.add_class::<Clash>()?;
    module.add_class::<Foot>()?;
    module.add_class::<MassProperties>()?;
    module.add_class::<SurfaceProperties>()?;
    module.add_class::<EulerLine>()?;
    module.add_class::<Violation>()?;
    module.add_class::<TrimArc>()?;
    module.add_class::<TrimDisc>()?;
    module.add_class::<TrimEvidence>()?;
    module.add_class::<TrimLine>()?;
    module.add_class::<TrimLoop>()?;
    module.add_class::<TrimPlanar>()?;
    module.add_class::<TrimVerticalPlanar>()?;
    module.add_class::<TrimPosition>()?;
    module.add_class::<TrimRegion>()?;
    module.add_class::<TrimUse>()?;
    module.add_class::<TrimWall>()?;
    module.add_class::<UncheckedRow>()?;
    module.add_class::<Report>()?;
    module.add_class::<Refusal>()?;
    module.add_class::<StepSolid>()?;
    module.add_class::<Healing>()?;
    module.add_class::<Occurrence>()?;
    module.add_class::<StepRead>()?;
    module.add_class::<Imported>()?;
    module.add_function(wrap_pyfunction!(mesh::weld, module)?)?;
    module.add_function(wrap_pyfunction!(io::stl_binary, module)?)?;
    module.add_function(wrap_pyfunction!(io::stl_ascii, module)?)?;
    module.add_function(wrap_pyfunction!(io::obj, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::python_version;

    #[test]
    fn a_dev_version_is_a_pep_440_dev_release() {
        assert_eq!(python_version("0.5.0-dev"), "0.5.0.dev0");
        assert_eq!(python_version("0.5.0"), "0.5.0");
    }

    #[test]
    fn the_facade_is_reachable() {
        let mut model = arris::topo::Model::default();
        let (body, _) =
            arris::ops::primitive_box(&mut model, [0.0; 3], [1.0; 3], &arris::Control::NONE)
                .unwrap();
        assert!(arris::check::check(&model, body, arris::check::Level::Full).is_ok());
    }
}
