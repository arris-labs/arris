//! The fixture corpus: `tests/fixtures/<area>/<slug>/` with a recipe
//! (`fixture.json`) both sides evaluate and the oracle's answer
//! (`expected.json`). The format is `tests/fixtures/README.md`; this module
//! is its Rust reading, and [`lint`] is the corpus lint the facade's tests
//! run over every directory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use arris_math::Precision;
use arris_topo::euler::EulerLine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub mod expr;
pub mod geom;

pub use expr::{ExprError, eval};

/// The four fixture kinds: a solid built by a recipe and measured,
/// analytic geometry evaluated, projected onto and intersected, a part
/// read from a STEP file Arris did not write, or questions asked of a
/// solid (`tests/fixtures/README.md`).
/// `fixture.json` names it in `"kind"`; absent means solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A recipe of steps ending in a solid, with volume, area, counts and
    /// probes to compare.
    Solid,
    /// Named surfaces and curves with samples and pairs; [`geom`].
    Geometry,
    /// A STEP file beside the fixture, every solid of it read and held to
    /// the oracle's reading or to its recorded refusal
    /// (`crate::part`, ADR-0026).
    Part,
    /// A solid recipe and the questions asked of its result, each held to
    /// Open CASCADE's answer (`crate::query`, ADR-0053).
    Query,
}

/// The kind of the fixture in `dir`, from its `fixture.json`.
pub fn kind_of(dir: &Path) -> Result<Kind, FixtureError> {
    let raw: serde_json::Value = read_json(&dir.join("fixture.json"))?;
    kind_of_raw(&raw).map_err(|kind| FixtureError::UnknownKind {
        path: dir.join("fixture.json"),
        kind,
    })
}

/// `"kind"` absent or `"solid"` is [`Kind::Solid`], `"geometry"` is
/// [`Kind::Geometry`], `"part"` is [`Kind::Part`], `"query"` is
/// [`Kind::Query`]; anything else is `Err`
/// with the string found, as the oracle's `fixture_kind` also refuses it.
fn kind_of_raw(raw: &serde_json::Value) -> Result<Kind, String> {
    match raw.get("kind").and_then(|k| k.as_str()) {
        None | Some("solid") => Ok(Kind::Solid),
        Some("geometry") => Ok(Kind::Geometry),
        Some("part") => Ok(Kind::Part),
        Some("query") => Ok(Kind::Query),
        Some(other) => Err(other.to_string()),
    }
}

/// `<area>/<slug>`: the last two components of a fixture directory.
pub fn name_of(dir: &Path) -> String {
    dir.components()
        .rev()
        .take(2)
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("/")
}

/// A number in a recipe: a literal, or an expression over the recipe's
/// params (`"50 + R * cos(radians(45))"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Num {
    /// A JSON number.
    Literal(f64),
    /// An expression; see [`expr::eval`].
    Expr(String),
}

impl Num {
    /// The value under `params`.
    pub fn eval(&self, params: &BTreeMap<String, f64>) -> Result<f64, ExprError> {
        match self {
            Num::Literal(v) => Ok(*v),
            Num::Expr(text) => expr::eval(text, params),
        }
    }
}

impl From<f64> for Num {
    fn from(v: f64) -> Self {
        Num::Literal(v)
    }
}

/// Where a point lies relative to a solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    /// Strictly inside the material.
    In,
    /// Strictly outside.
    Out,
    /// On the boundary, within tolerance.
    On,
}

/// A point both sides classify.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Probe {
    /// A name for the report; unique within the fixture.
    pub label: String,
    /// The point.
    pub point: [Num; 3],
    /// The classification the fixture's author expects, if the answer is
    /// the same in every variant; `None` leaves it to the oracle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<Class>,
}

/// The plane of a profile, by origin and two orthogonal in-plane axes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    /// Origin.
    pub origin: [Num; 3],
    /// The u axis (normalised by the interpreter).
    pub x: [Num; 3],
    /// The v axis.
    pub y: [Num; 3],
}

/// One segment of a profile loop, from the previous point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Segment {
    /// A straight segment to a point.
    Line {
        /// The end point in (u, v).
        line_to: [Num; 2],
    },
    /// A circular arc through `via` to a point.
    Arc {
        /// The end point in (u, v).
        arc_to: [Num; 2],
        /// A point on the arc between the ends.
        via: [Num; 2],
    },
    /// An arc of the ellipse of `center`, `major` and `minor_radius` to a
    /// point, counter-clockwise in (u, v) when `ccw` (ADR-0014).
    Ellipse {
        /// The end point in (u, v).
        ellipse_to: [Num; 2],
        /// The ellipse's centre in (u, v).
        center: [Num; 2],
        /// From the centre to one end of the major axis.
        major: [Num; 2],
        /// The minor radius.
        minor_radius: Num,
        /// Counter-clockwise from the previous point to `ellipse_to`.
        ccw: bool,
    },
}

/// A closed loop of a profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Loop {
    /// A full circle.
    Circle {
        /// The circle.
        circle: Circle,
    },
    /// A full ellipse.
    Ellipse {
        /// The ellipse.
        ellipse: Ellipse,
    },
    /// A chain of segments starting at `start` and returning to it.
    Path {
        /// The first point in (u, v).
        start: [Num; 2],
        /// The segments; the last ends at `start`.
        segments: Vec<Segment>,
    },
}

/// A circle in a profile plane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Circle {
    /// Centre in (u, v).
    pub center: [Num; 2],
    /// Radius.
    pub radius: Num,
}

/// An ellipse in a profile plane (ADR-0014).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ellipse {
    /// Centre in (u, v).
    pub center: [Num; 2],
    /// From the centre to one end of the major axis.
    pub major: [Num; 2],
    /// The minor radius.
    pub minor_radius: Num,
}

/// A revolve axis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    /// A point on the axis.
    pub origin: [Num; 3],
    /// Its direction.
    pub direction: [Num; 3],
}

/// A helix arc of a [`SweepPath`], from the current point: its radius is
/// that point's distance from `axis`, `angle_deg` turns about the axis (its
/// sign is the sense) and the point advances `pitch * angle_deg / 360`
/// along it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Helix {
    /// The axis the helix winds about.
    pub axis: Axis,
    /// The advance along the axis per full turn.
    pub pitch: Num,
    /// The angle turned, in degrees.
    pub angle_deg: Num,
}

/// A NURBS curve of a [`SweepPath`], as [`geom::CurveSpec::Nurbs`] takes
/// it: flat knots, Cartesian control points and weights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathNurbs {
    /// `p`.
    pub degree: usize,
    /// The `n + p + 1` knots, each written as often as it repeats.
    pub knots: Vec<Num>,
    /// The `n` control points.
    pub control_points: Vec<[Num; 3]>,
    /// The `n` weights.
    pub weights: Vec<Num>,
}

/// One segment of a [`SweepPath`], from the previous point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PathSegment {
    /// A straight segment to a point.
    Line {
        /// The end point.
        line_to: [Num; 3],
    },
    /// A circular arc through `via` to a point.
    Arc {
        /// The end point.
        arc_to: [Num; 3],
        /// A point on the arc between the ends.
        via: [Num; 3],
    },
    /// A helix arc.
    Helix {
        /// The helix.
        helix: Helix,
    },
    /// A NURBS curve starting at the current point.
    Nurbs {
        /// The curve.
        nurbs: PathNurbs,
    },
}

/// The G1 chain a [`Step::Sweep`] carries its profile along.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepPath {
    /// Where the chain starts.
    pub start: [Num; 3],
    /// The segments, each from the end of the one before.
    pub segments: Vec<PathSegment>,
}

/// The frame law of a [`Step::Sweep`]: how the profile turns along the
/// path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SweepLaw {
    /// The frame that turns no more than the tangent makes it
    /// (double reflection); Open CASCADE's corrected Frenet.
    RotationMinimizing,
    /// The binormal stays this direction (a thread, a spring).
    Binormal(
        /// The fixed direction.
        [Num; 3],
    ),
}

/// How a [`Step::Loft`] joins consecutive sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoftKind {
    /// Each span between consecutive sections is straight.
    Ruled,
    /// One surface through all the sections.
    Smooth,
}

/// The rotation part of a transform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rotate {
    /// The axis direction.
    pub axis: [Num; 3],
    /// A point on the axis; the origin if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<[Num; 3]>,
    /// The angle in degrees, right-handed about `axis`.
    pub angle_deg: Num,
}

/// The plane of a mirror step: through `origin`, its normal along `normal`
/// (any length).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MirrorPlane {
    /// A point of the plane.
    pub origin: [Num; 3],
    /// The plane's normal.
    pub normal: [Num; 3],
}

/// The plane of a split step: through `origin`, its normal along `normal`
/// (any length), and the frame's `x` axis (`ops::split`'s plane is a
/// `Frame`), absent where the interpreter may pick any axis in the plane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitPlane {
    /// A point of the plane.
    pub origin: [Num; 3],
    /// The plane's normal: the positive side is where it points.
    pub normal: [Num; 3],
    /// The frame's x axis, which fixes the caps' parameterisation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<[Num; 3]>,
}

/// One step of a recipe. The `name` is what later steps refer to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Step {
    /// An axis-aligned box.
    Box {
        /// Step name.
        name: String,
        /// Minimum corner.
        min: [Num; 3],
        /// Maximum corner.
        max: [Num; 3],
    },
    /// A cylinder from `base` along `axis`.
    Cylinder {
        /// Step name.
        name: String,
        /// Centre of the base cap.
        base: [Num; 3],
        /// Axis direction.
        axis: [Num; 3],
        /// Radius.
        radius: Num,
        /// Height along the axis.
        height: Num,
    },
    /// A planar face from an outer loop and holes.
    Profile {
        /// Step name.
        name: String,
        /// The plane.
        plane: Plane,
        /// The outer loop.
        outer: Loop,
        /// Holes.
        #[serde(default)]
        holes: Vec<Loop>,
    },
    /// A profile as a one-face sheet body.
    #[serde(rename = "planar_face")]
    PlanarFace {
        /// Step name.
        name: String,
        /// The profile step.
        profile: String,
    },
    /// A profile swept along a direction.
    Extrude {
        /// Step name.
        name: String,
        /// The profile step.
        profile: String,
        /// Direction (normalised by the interpreter).
        direction: [Num; 3],
        /// Distance.
        length: Num,
    },
    /// A profile swept about an axis.
    Revolve {
        /// Step name.
        name: String,
        /// The profile step.
        profile: String,
        /// The axis.
        axis: Axis,
        /// Angle in degrees, 360 for a full turn.
        angle_deg: Num,
    },
    /// A profile carried along a path (`tools/oracle/oracle/sweep.py` is the
    /// oracle's side: `BRepOffsetAPI_MakePipeShell`). Arris has no
    /// `sweep` yet: the interpreter refuses the step as unsupported.
    Sweep {
        /// Step name.
        name: String,
        /// The profile step, taken where it stands.
        profile: String,
        /// The path.
        path: SweepPath,
        /// The frame law.
        law: SweepLaw,
    },
    /// Profiles lofted through, in order, as ruled spans or a smooth skin.
    Loft {
        /// Step name.
        name: String,
        /// The profile steps, taken where they stand: the loft sections.
        sections: Vec<String>,
        /// Ruled spans or one smooth surface.
        kind: LoftKind,
        /// Whether the last section joins the first, with no caps.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        closed: bool,
        /// Parameters from 0 to 1 for an open smooth loft. Omission uses
        /// the control-net chord default.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        section_parameters: Option<Vec<Num>>,
    },
    /// A rigid transform of a step's shape: rotate, then translate.
    Transform {
        /// Step name.
        name: String,
        /// The step transformed.
        of: String,
        /// Translation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        translate: Option<[Num; 3]>,
        /// Rotation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotate: Option<Rotate>,
    },
    /// A positive uniform scale about the world origin (`ops::scale_body`).
    #[serde(rename = "scale_body")]
    ScaleBody {
        /// Step name.
        name: String,
        /// The solid body to copy.
        of: String,
        /// The factor applied to all three coordinates.
        factor: Num,
    },
    /// The reflection of a step's shape in a plane (`ops::mirror`).
    Mirror {
        /// Step name.
        name: String,
        /// The step mirrored.
        of: String,
        /// The plane it is reflected in.
        plane: MirrorPlane,
    },
    /// A step's body cut by a plane into the solids on either side
    /// (`arris_ops::split`). The step's own name is the side `side`
    /// picks (positive where the expression is above zero, the default),
    /// and `<name>.positive` and `<name>.negative` are both, for a later
    /// step. A `side` over a param is how a variant names the other side.
    Split {
        /// Step name.
        name: String,
        /// The body split.
        of: String,
        /// The plane.
        plane: SplitPlane,
        /// Which side the step's own name is: positive above zero.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        side: Option<Num>,
    },
    /// Boolean union: of the two operands `a` and `b`, or of the
    /// `bodies` list (two or more, `arris_ops::fuse_many`), never both.
    Fuse {
        /// Step name.
        name: String,
        /// First operand; absent where `bodies` is given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        /// Second operand; absent where `bodies` is given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        b: Option<String>,
        /// The operands of a many-body fuse, by step name.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        bodies: Vec<String>,
    },
    /// Boolean intersection.
    Common {
        /// Step name.
        name: String,
        /// First operand.
        a: String,
        /// Second operand.
        b: String,
    },
    /// Boolean difference: of one `tool`, or of the `tools` list
    /// (`arris_ops::cut_many`), never both.
    Cut {
        /// Step name.
        name: String,
        /// The body cut from.
        target: String,
        /// The body cut away; absent where `tools` is given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool: Option<String>,
        /// The bodies cut away in one call, by step name.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tools: Vec<String>,
    },
    /// A constant-radius fillet of edges of a step's body, named by a
    /// point on each: Arris takes the edge `classify_point` answers
    /// `On(Edge)` for, the oracle the nearest edge by `BRepExtrema`, and
    /// both refuse a point within `probe` of two edges or on none
    /// (`tests/fixtures/README.md`).
    Fillet {
        /// Step name.
        name: String,
        /// The body blended.
        of: String,
        /// One point on each edge to blend.
        edges: Vec<[Num; 3]>,
        /// The ball's radius.
        radius: Num,
    },
    /// An equal-distance chamfer of edges of a step's body, each named by
    /// a point on it as a `Fillet`'s is.
    Chamfer {
        /// Step name.
        name: String,
        /// The body chamfered.
        of: String,
        /// One point on each edge to chamfer.
        edges: Vec<[Num; 3]>,
        /// The distance from the edge, measured on each of its faces.
        distance: Num,
    },
    /// The chosen faces of a step's body moved along their outward normals
    /// by a signed distance (`arris_ops::offset_faces`; positive adds
    /// material), each face named by a point on it as a `Fillet`'s edges
    /// are: Arris takes the face `classify_point` answers `On(Face)` for,
    /// the oracle the face the point lies on (`BRepExtrema`, within
    /// `probe`), and both refuse a point on no face or on an edge or vertex.
    Offset {
        /// Step name.
        name: String,
        /// The body offset.
        of: String,
        /// One point on each face to move.
        faces: Vec<[Num; 3]>,
        /// The signed distance along each face's outward normal.
        distance: Num,
    },
    /// A step's body hollowed to a wall of constant thickness
    /// (`arris_ops::shell`): every face but the openings offset by
    /// `thickness` to the `side`, each opening named by a point on it as an
    /// `Offset`'s faces are. No openings leaves a closed void, a second
    /// shell. The oracle is Open CASCADE's thick solid, and for a void the
    /// body less its inward offset, or its outward offset less the body
    /// (ADR-0049).
    Shell {
        /// Step name.
        name: String,
        /// The body hollowed.
        of: String,
        /// One point on each face to open; none for a closed void.
        #[serde(default)]
        openings: Vec<[Num; 3]>,
        /// The wall's thickness, positive.
        thickness: Num,
        /// Which side of the body's faces the wall grows on.
        side: ShellSide,
    },
    /// A solid bounded by planar faces over `points`, each face a list of
    /// loops of point indices — the outer loop counter-clockwise seen
    /// from outside, a hole's clockwise: a consumer's own topology. Arris
    /// builds it through `Builder::assemble` and `ops::build`, keyed by
    /// [`crate::polyhedron`]'s convention in `namespace`; the oracle sews
    /// polygon faces into a solid.
    Polyhedron {
        /// Step name.
        name: String,
        /// The points.
        points: Vec<[Num; 3]>,
        /// The faces, each its loops of indices into `points`.
        faces: Vec<Vec<Vec<usize>>>,
        /// The namespace the keys are in.
        namespace: u32,
    },
    /// A solid read from a STEP file beside the fixture (`"op": "step"`):
    /// Arris through `arris_io::step::read`, the oracle through Open
    /// CASCADE's reader, healed (ADR-0026 §3). The solid is named by its
    /// file entity and, where an assembly places it more than once, by a
    /// point its placement's centroid is nearest, so that neither side
    /// depends on the other's order of instances.
    #[serde(rename = "step")]
    Read {
        /// Step name.
        name: String,
        /// The file, relative to the fixture's directory.
        file: String,
        /// The file's SHA-256, lower-case hex: both sides refuse a file
        /// that does not match, and the recipe hash moves with it.
        sha256: String,
        /// The `#id` of the `MANIFOLD_SOLID_BREP` or `BREP_WITH_VOIDS`.
        id: u64,
        /// Which placement of it, where the file has several: the one
        /// whose centroid is nearest this point. Required then; a tie
        /// within `probe` is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        near: Option<[Num; 3]>,
    },
}

/// The side of a body's faces a [`Step::Shell`]'s wall grows on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShellSide {
    /// The body's faces kept as the outside, the cavity grown inside them.
    Inward,
    /// The body's faces become the cavity, a skin grown outside them.
    Outward,
}

impl Step {
    /// The step's name.
    pub fn name(&self) -> &str {
        match self {
            Step::Box { name, .. }
            | Step::Cylinder { name, .. }
            | Step::Profile { name, .. }
            | Step::PlanarFace { name, .. }
            | Step::Extrude { name, .. }
            | Step::Revolve { name, .. }
            | Step::Sweep { name, .. }
            | Step::Loft { name, .. }
            | Step::Transform { name, .. }
            | Step::ScaleBody { name, .. }
            | Step::Mirror { name, .. }
            | Step::Split { name, .. }
            | Step::Fuse { name, .. }
            | Step::Common { name, .. }
            | Step::Cut { name, .. }
            | Step::Fillet { name, .. }
            | Step::Chamfer { name, .. }
            | Step::Offset { name, .. }
            | Step::Shell { name, .. }
            | Step::Polyhedron { name, .. }
            | Step::Read { name, .. } => name,
        }
    }

    /// The `op` tag of every variant, in declaration order: what a recipe
    /// file spells and what the oracle's `recipe.py` dispatches on.
    pub const TAGS: [&'static str; 21] = [
        "box",
        "cylinder",
        "profile",
        "planar_face",
        "extrude",
        "revolve",
        "sweep",
        "loft",
        "transform",
        "scale_body",
        "mirror",
        "split",
        "fuse",
        "common",
        "cut",
        "fillet",
        "chamfer",
        "offset",
        "shell",
        "polyhedron",
        "step",
    ];

    /// The step's `op` tag, as serde writes it. Matched without a wildcard:
    /// a new variant fails to compile here until it is named, and the test
    /// holds the name to `recipe.py`.
    pub fn tag(&self) -> &'static str {
        match self {
            Step::Box { .. } => "box",
            Step::Cylinder { .. } => "cylinder",
            Step::Profile { .. } => "profile",
            Step::PlanarFace { .. } => "planar_face",
            Step::Extrude { .. } => "extrude",
            Step::Revolve { .. } => "revolve",
            Step::Sweep { .. } => "sweep",
            Step::Loft { .. } => "loft",
            Step::Transform { .. } => "transform",
            Step::ScaleBody { .. } => "scale_body",
            Step::Mirror { .. } => "mirror",
            Step::Split { .. } => "split",
            Step::Fuse { .. } => "fuse",
            Step::Common { .. } => "common",
            Step::Cut { .. } => "cut",
            Step::Fillet { .. } => "fillet",
            Step::Chamfer { .. } => "chamfer",
            Step::Offset { .. } => "offset",
            Step::Shell { .. } => "shell",
            Step::Polyhedron { .. } => "polyhedron",
            Step::Read { .. } => "step",
        }
    }
}

/// The model's tolerance configuration a fixture builds under: every
/// field of [`Precision`] the recipe names, the rest
/// `Precision::DEFAULT`. Arris carries no unit, so this is what makes a
/// fixture's numbers mean metres rather than millimetres: a consumer in
/// metres sets `default_tolerance` at the micrometre scale
/// (`docs/ARCHITECTURE.md` §Units), and the corpus's `*-m` fixtures are
/// the proof that the operations hold there.
///
/// It is Arris's alone and never reaches the oracle — Open CASCADE's
/// `Precision::Confusion` is a constant of its build — so it is outside
/// the recipe hash ([`SOLID_KEYS`]), like `tolerances`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrecisionSpec {
    /// The tolerance a primitive's entities are created with.
    pub default_tolerance: f64,
    /// The floor no entity's tolerance goes below.
    pub min_tolerance: f64,
    /// The ceiling above which an operation errors instead of widening.
    pub max_tolerance: f64,
    /// Angle in radians below which two directions are parallel.
    pub angular_tolerance: f64,
    /// A pcurve's allowed deviation in (u, v) at unit parametric speed.
    pub parametric_tolerance: f64,
    /// How many parameters the checker samples along an edge.
    pub check_samples: usize,
}

impl Default for PrecisionSpec {
    /// [`Precision::DEFAULT`], field for field.
    fn default() -> Self {
        let p = Precision::DEFAULT;
        PrecisionSpec {
            default_tolerance: p.default_tolerance,
            min_tolerance: p.min_tolerance,
            max_tolerance: p.max_tolerance,
            angular_tolerance: p.angular_tolerance,
            parametric_tolerance: p.parametric_tolerance,
            check_samples: p.check_samples,
        }
    }
}

impl PrecisionSpec {
    /// The [`Precision`] a model is created with. It is not checked here:
    /// `Model::new` refuses an inconsistent one, and the corpus runner
    /// reports that refusal as the fixture's own error.
    pub fn precision(&self) -> Precision {
        Precision {
            default_tolerance: self.default_tolerance,
            min_tolerance: self.min_tolerance,
            max_tolerance: self.max_tolerance,
            angular_tolerance: self.angular_tolerance,
            parametric_tolerance: self.parametric_tolerance,
            check_samples: self.check_samples,
        }
    }
}

/// Comparison tolerances of a fixture. Counts and classifications are
/// always exact.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tolerances {
    /// Relative, on volume.
    pub volume_rel: f64,
    /// Relative, on area.
    pub area_rel: f64,
    /// Absolute, on the centroid's distance.
    pub centroid_abs: f64,
    /// The distance within which a probe is "on" the boundary.
    pub probe: f64,
    /// The chord tolerance the corpus runner tessellates the result at
    /// (Arris only; the oracle does not mesh).
    pub mesh_chord: f64,
    /// Relative, on the mesh's signed volume against the oracle's volume
    /// (Arris only). The default is sized by the closed form of an
    /// inscribed prism, `4δ / (3r)` at `mesh_chord` on the corpus's
    /// smallest radius (ADR-0003).
    pub mesh_volume_rel: f64,
    /// Relative, on each component of the inertia tensor, once `measure`
    /// records one.
    pub inertia_rel: f64,
}

impl Default for Tolerances {
    /// The oracle's `DEFAULT_TOLERANCES`, and the runner's own for the
    /// mesh and `measure` stages.
    fn default() -> Self {
        Tolerances {
            volume_rel: 1e-9,
            area_rel: 1e-9,
            centroid_abs: 1e-7,
            probe: 1e-7,
            mesh_chord: 1e-3,
            mesh_volume_rel: 2e-3,
            inertia_rel: 1e-9,
        }
    }
}

impl Tolerances {
    /// These tolerances widened to what a boundary known only to within
    /// `t` supports — the first-order bound of the oracle's
    /// `within_own_tolerance`, over the sizes `measured.own` records: `A·t`
    /// of volume, `L·t` of area, `A·t·R / V` of centroid and `A·t·R²` of
    /// each inertia component, for area `A`, volume `V`, edge length `L`
    /// and reach `R`; and `A·(δ + t)` of the mesh's volume, its
    /// tessellation lying within `mesh_chord` `δ` of a boundary itself
    /// known to `t`. Never narrower than `self`; `self` unchanged when
    /// `measured` records no `own` or no volume and area. The differential
    /// passes the sum of both shapes' tolerances: each kernel vouches for
    /// its boundary to within its own, so no comparison of the two is
    /// finer than that.
    ///
    /// ```
    /// use arris_debug::fixtures::{Counts, Measured, Own, Tolerances};
    ///
    /// let measured = Measured {
    ///     sheet: false,
    ///     degenerate: false,
    ///     counts: Counts { vertices: 8, edges: 12, faces: 6, loops: 6, shells: 1, solids: 1 },
    ///     volume: Some(1.0),
    ///     area: Some(6.0),
    ///     centroid: Some([0.5; 3]),
    ///     inertia: None,
    ///     euler_characteristic: Some(2),
    ///     genus: Some(0),
    ///     probes: Vec::new(),
    ///     nurbs_counts: None,
    ///     nurbs_fails: None,
    ///     dropped_edges: Vec::new(),
    ///     half_space: None,
    ///     own: Some(Own { tolerance: 1e-7, edge_length: 12.0, reach: 0.87, removable_vertices: 0 }),
    /// };
    /// let held = Tolerances::default().within(&measured, 1e-7);
    /// assert!((held.volume_rel - 6e-7).abs() < 1e-20);
    /// assert_eq!(held.probe, Tolerances::default().probe);
    /// ```
    pub fn within(&self, measured: &Measured, t: f64) -> Tolerances {
        let (Some(own), Some(volume), Some(area)) = (measured.own, measured.volume, measured.area)
        else {
            return *self;
        };
        let volume = volume.abs();
        if !(volume > 0.0 && area > 0.0 && t.is_finite()) {
            return *self;
        }
        let scale = measured
            .inertia
            .iter()
            .flatten()
            .flatten()
            .fold(0.0f64, |m, x| m.max(x.abs()));
        let scale = if scale > 0.0 { scale } else { 1.0 };
        Tolerances {
            volume_rel: self.volume_rel.max(area * t / volume),
            area_rel: self.area_rel.max(own.edge_length * t / area),
            centroid_abs: self.centroid_abs.max(area * t * own.reach / volume),
            inertia_rel: self
                .inertia_rel
                .max(area * t * own.reach * own.reach / scale),
            mesh_volume_rel: self
                .mesh_volume_rel
                .max(area * (self.mesh_chord + t) / volume),
            ..*self
        }
    }
}

/// Entity counts of a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Unique vertices.
    pub vertices: usize,
    /// Unique edges; a seam counts once.
    pub edges: usize,
    /// Faces.
    pub faces: usize,
    /// Loops (wires).
    pub loops: usize,
    /// Shells.
    #[serde(default = "one")]
    pub shells: usize,
    /// Solids.
    #[serde(default = "one")]
    pub solids: usize,
}

fn one() -> usize {
    1
}

/// A result Arris refuses by design: the typed
/// error the corpus runner asserts instead of comparing the result
/// (ADR-0004). The oracle's numbers are recorded in `expected.json` as the
/// record of what Open CASCADE makes, and not compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExpectError {
    /// `OpError::Degenerate` with `BooleanReason::Empty`: neither operand
    /// contributes material to the common, and the oracle records no solid.
    Empty,
    /// `OpError::Degenerate` with `BooleanReason::TangentContact`: two faces
    /// of one lump touch along a curve or at a point. Where the oracle's
    /// contact makes its Euler characteristic odd it records no genus.
    TangentContact,
    /// `OpError::Degenerate` with `InputReason::NonManifold`: two shells of the
    /// result would share an edge or a vertex (ADR-0006). The oracle's
    /// compound of solids sharing it has an odd Euler characteristic, so
    /// it records no genus and the recipe states none.
    NonManifold,
    /// `OpError::Degenerate` with `InputReason::UnrepresentableScale`:
    /// a scaled solid would lose a feature at the model's precision.
    UnrepresentableScale,
    /// `OpError::Degenerate` with `BlendReason::TooLarge`: a blend's
    /// contact or end arc leaves its face (ADR-0007).
    BlendTooLarge,
    /// `OpError::Degenerate` with `BlendReason::TangentChain`: a blended edge's
    /// faces meet at a tangent dihedral, or the edge runs into a blend
    /// face (ADR-0007).
    TangentChain,
    /// `OpError::Degenerate` with `BlendReason::VertexBlend`: a corner the
    /// blend's closed forms do not cover (ADR-0007).
    VertexBlend,
    /// `OpError::Degenerate` with `SweepReason::EllipticRevolve`: a revolve of
    /// a profile with an elliptic segment, whose swept surface has no
    /// variant (ADR-0014).
    EllipticRevolve,
    /// `OpError::Degenerate` with `SweepReason::ArcTouchesAxis`: an arc
    /// touches the revolve axis at an interior point (ADR-0092).
    ArcTouchesAxis {
        /// Zero-based index of the profile loop.
        loop_index: usize,
        /// Zero-based index of the arc in the loop.
        segment: usize,
    },
    /// `OpError::Path` with `PathError::Corner`: a sweep along a path
    /// whose joint turns by more than the angular tolerance, which Open
    /// CASCADE's pipe carries through under a transition mode (ADR-0063).
    PathCorner,
    /// `OpError::Degenerate` with `SweepReason::ProfileAlongPath`: a sweep
    /// whose profile's plane holds the path's start tangent (ADR-0063).
    ProfileAlongPath,
    /// `OpError::Degenerate` with `SweepReason::SweepFolds`: a sweep whose
    /// profile reaches the radius of curvature of a curved span, where
    /// Open CASCADE's pipe builds a face that folds (ADR-0063).
    SweepFolds,
    /// `OpError::Degenerate` with `SweepReason::FrameDoesNotClose`: a
    /// closed path whose rotation-minimising frame comes back turned
    /// (ADR-0063).
    FrameDoesNotClose,
    /// `OpError::Loft` with `LoftError::TooFewSections`: one section, or
    /// two when closed. Open CASCADE is not asked, and the oracle records
    /// the empty result (ADR-0065).
    LoftTooFewSections,
    /// `OpError::Loft` with `LoftError::LoopCount`: sections with unequal
    /// loop counts, which Open CASCADE cannot loft either (ADR-0065).
    LoftLoopCount,
    /// `OpError::Loft` with `LoftError::Coincident`: two consecutive
    /// sections the same, loop for loop, so the span has no extent
    /// (ADR-0065).
    LoftCoincident,
    /// `OpError::Degenerate` with `OffsetReason::Vanishes`: an offset that
    /// would make an edge or a face vanish or turn inside out (ADR-0048
    /// §3).
    Vanishes,
    /// `OpError::Degenerate` with `OffsetReason::VertexSplits`: an offset
    /// whose faces around a vertex no longer meet in one point (ADR-0048
    /// §3).
    VertexSplits,
    /// `OpError::Degenerate` with `OffsetReason::NoExactOffset`: an offset
    /// of a face on an elliptic cylinder or a free-form surface (ADR-0048
    /// §3).
    NoExactOffset,
    /// `OpError::Degenerate` with `OffsetReason::SurfaceCollapses`: an
    /// offset that drives a moved face's surface through zero (ADR-0048
    /// §3).
    SurfaceCollapses,
    /// `OpError::Degenerate` with `OffsetReason::Gap`: an offset whose
    /// face dragged by a tangent neighbour no longer meets a face that
    /// stays (ADR-0048 §6).
    Gap,
    /// `OpError::Degenerate` with `OffsetReason::SelfIntersects`: an
    /// offset whose built result has faces running into each other, found
    /// by the checker's global level (ADR-0048 §7).
    SelfIntersects,
    /// `OpError::Degenerate` with `ShellReason::OpeningDragged`: a shell
    /// opening tangent to a wall, which the wall's move would drag
    /// (ADR-0049).
    OpeningDragged,
    /// `OpError::Degenerate` with `SplitReason::NoCrossing`: a split whose
    /// plane misses the body or only touches it, so one side would be
    /// empty (ADR-0051 §7).
    NoCrossing,
    /// `OpError::Unsupported` with a NURBS surface or curve in the pair:
    /// an operation on a free-form face the kernel has no closed form
    /// for, the NURBS cycle's (ADR-0026 §5).
    Nurbs,
    /// `OpError::Unsupported`, whatever the pair: an operation on faces
    /// whose pair has no closed form yet, or an end the closed forms do not
    /// cover (a blend's chain through a cone, sphere or torus, an open arc
    /// ending on an oblique plane — ADR-0035 §6).
    Unsupported,
}

/// A refusal the STEP reader is expected to return for Open CASCADE's own
/// file of a result (`analytic.occt_step_refused`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadRefused {
    /// The refusal's kind, as `arris_io::step::RefusalKind` prints it
    /// (`"not a closed shell"`, `"open loop"`).
    pub kind: String,
    /// Why the file is refused: what in it describes no solid.
    pub why: String,
}

/// The closed forms a fixture's author states, cross-checking the oracle.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Analytic {
    /// The result has no volume (Arris: `OpError::Degenerate`).
    pub degenerate: bool,
    /// Arris refuses the result the oracle builds, with this error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expect_error: Option<ExpectError>,
    /// The step whose refusal `degenerate` or `expect_error` is, where it is
    /// not the result step: a program a consumer runs stops at the first
    /// step that fails, so a recipe whose earlier step is the one refused
    /// names it. Unset, the result step is the one, and a refusal at any
    /// other step fails the fixture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refuses_at: Option<String>,
    /// Volume.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<Num>,
    /// Surface area.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<Num>,
    /// Centroid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centroid: Option<[Num; 3]>,
    /// Entity counts: the oracle's, cross-checked by the lint — or, with
    /// `counts_differ`, Arris's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<Counts>,
    /// Why Arris's counts differ from the oracle's by a stated convention
    /// (`boolean/tangent-outside-cut`: Open CASCADE imprints the tangent
    /// ruling on the touched face, Arris keeps the face whole). Then
    /// `counts` is required, is Arris's, and is what the runner and the
    /// oracle's `compare.py` hold the result to; the oracle's counts stay
    /// in `expected.json` as the record, and the lint holds both to the
    /// Euler line with `genus`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts_differ: Option<String>,
    /// Why Open CASCADE's shape of a result Arris builds has an odd Euler
    /// characteristic (a touching ruling carried as an edge of four faces,
    /// as for a tangent contact, where Arris keeps a manifold body): the
    /// oracle then records no genus for it, and the lint asks none.
    /// `analytic.genus` is Arris's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_odd_euler: Option<String>,
    /// The inertia tensor about the centroid at unit density, as rows, in
    /// `expected.json`'s convention (the products of inertia negated).
    /// Cross-checked against the oracle's like the other closed forms;
    /// required under `measure_differs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inertia: Option<[[Num; 3]; 3]>,
    /// Why the oracle's measurements of this result are wrong, and the
    /// closed forms right (ADR-0015: a motion that is the identity on the
    /// solid moves Open CASCADE's volume). Then `volume`, `area`,
    /// `centroid` and `inertia` are required and are what the runner and
    /// the oracle's `compare.py` hold the result to; the oracle's values
    /// stay in `expected.json` as the record, and the lint requires at
    /// least one of them to differ from its closed form in every variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measure_differs: Option<String>,
    /// Why Open CASCADE's measurement of its *own* shape is wrong where the
    /// shape is right (`sweep/sweep-oblique-circle`: its pipe's lateral
    /// area is the circle's perimeter times the length, 5.6% high, while
    /// the surface in its file is the oblique cylinder's). Needs
    /// `measure_differs`, which holds Arris's result to the closed forms;
    /// the read-back stages of Open CASCADE's own file are then held to
    /// them too, where they are otherwise held to the oracle's
    /// measurements because every other `measure_differs` blames a shape
    /// the file carries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_file_measure_differs: Option<String>,
    /// Why Open CASCADE's own STEP of this result does not read back as
    /// the result (ADR-0023: its reader hands back other counts or
    /// another solid for its own file). Only the oracle's self-test reads
    /// it, and skips that round trip; the runner and `compare.py` still
    /// read Arris's STEP of the result back through Open CASCADE and hold
    /// it to `expected.json`, so nothing Arris is held to changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_differs: Option<String>,
    /// Why Open CASCADE loses a trim when reading its own native STEP,
    /// where its B-spline export does read back as the result. The oracle
    /// self-test round-trips that export; Arris still reads both files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_step_self_read_differs: Option<String>,
    /// Why a query fixture's ray hits differ from Open CASCADE's: it
    /// reports a ray through an edge or a vertex once per face there, and
    /// Arris reports one hit naming the edge or the vertex (ADR-0053 §1,
    /// §8). The runner then merges the oracle's hits that share a `t`
    /// into one before comparing; the lint requires that at least one
    /// query's answer has such a pair, so the entry is lifted with the
    /// oracle's change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_differs: Option<String>,
    /// Why Arris's STEP reader refuses Open CASCADE's own STEP of this
    /// result, and with which refusal (ADR-0025): a file that describes no
    /// solid by the standard — Open CASCADE's writer turning a face's
    /// bounds, or its own boolean leaving a face that does not close. The
    /// runner's read-back stage then asserts that refusal instead of
    /// comparing, and fails once the file reads, so the entry is lifted
    /// with the change that reads it. The file converted to B-splines is
    /// passed on the same refusal where it has it, and read as any other
    /// where it does not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_step_refused: Option<ReadRefused>,
    /// Why Arris's STEP reader refuses Open CASCADE's STEP of this result
    /// converted to B-splines, with which refusal, where the plain file is
    /// read or refused otherwise: a gap of the reader's on the converted
    /// file alone (`blend/dome-rim-fillet`: a sphere cap's pole, which the
    /// conversion leaves with no singular row the reader finds). The
    /// converted file's read-back stage then asserts that refusal instead
    /// of comparing, and fails once the file reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_nurbs_refused: Option<ReadRefused>,
    /// Why Arris's reader is not run on Open CASCADE's own STEP of this
    /// result, plain or converted: reading it measures the reader on Open
    /// CASCADE's walked blend, not the operation, and a regression fixture
    /// holds that reading (`regression/bead-root-fillet-occt-step`: minutes
    /// of fitting a contact's pcurve on a walked B-spline, then refused).
    /// The runner skips both read-back stages; Arris's own STEP is still
    /// read back by Open CASCADE and compared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_step_unread: Option<String>,
    /// Why Arris's reading of Open CASCADE's own STEP of this result has
    /// other counts than the oracle's shape, where the reading is valid
    /// and measures as the shape does: the file carries topology its
    /// shape does not (`boolean/fuse-cylinder-tangent-inside`: two
    /// `VERTEX_POINT`s at each point where a crescent's bounds touch,
    /// one in its shape, which Open CASCADE's own reader heals into one).
    /// Both read-back stages then hold the reading to the checker and
    /// the measures, not to the oracle's counts and genus.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_step_counts_differ: Option<String>,
    /// Why Open CASCADE's own STEP of this result carries a B-spline face
    /// where Arris's result has an exact one: its blend there is a walked
    /// surface (`blend/turned-shoulder-fillet`). The runner's plain
    /// read-back stage then leaves the checker's rows that a NURBS face
    /// makes undecidable (S5's and B1's, ADR-0025) unchecked in that file
    /// as it does in the converted one; Arris's own result is held to
    /// `Full` with nothing unchecked as always.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occt_walked: Option<String>,
    /// Why the checker cannot decide Arris's own result's pairs of a
    /// walked blend against the faces beside it: the blend narrows toward
    /// a vanishing end to a sliver within the tolerance of its tangent
    /// neighbour over a whole patch, which the intersector has no form for
    /// (ADR-0074, `blend/nist-ctc-05-ap203-nurbs-torus-fillet`). The
    /// runner's checker stage then leaves the pairs with a NURBS face in
    /// them undecided, as for an operand read from a file of B-splines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checker_undecided: Option<String>,
    /// The fixture, `<area>/<slug>`, this recipe poses: its operation on
    /// the same part under a rigid motion (a `transform` step), which
    /// changes neither the result's volume and area nor the operand's.
    /// Under `measure_differs` that fixture's second-oracle record of
    /// changes then holds this one, the change being the motion's
    /// invariant (ADR-0073 as amended): where no kernel builds the posed
    /// result valid but the posed body is Arris's own result moved
    /// (`blend/nist-ctc-05-ap203-nurbs-torus-fillet` half a turn about
    /// y). The directory has no `second_oracle.json` of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pose_of: Option<String>,
    /// Genus.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genus: Option<i64>,
}

/// A `fixture.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    /// What the fixture is for.
    #[serde(default)]
    pub description: String,
    /// Named numbers the steps may use in expressions.
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    /// Param overrides, each a variant with its own `expected` result.
    #[serde(default)]
    pub variants: BTreeMap<String, BTreeMap<String, f64>>,
    /// The steps, in order.
    pub steps: Vec<Step>,
    /// The step whose shape is the fixture's result.
    pub result: String,
    /// Probe points.
    #[serde(default)]
    pub probes: Vec<Probe>,
    /// The precision the model is created with; `Precision::DEFAULT`
    /// where the recipe names none.
    #[serde(default)]
    pub precision: PrecisionSpec,
    /// Comparison tolerances.
    #[serde(default)]
    pub tolerances: Tolerances,
    /// Closed forms.
    #[serde(default)]
    pub analytic: Analytic,
    /// Steps whose bodies the result keeps edges of by id. At `mesh_chord`
    /// every edge in both a named step's body and the result has the same
    /// polyline in the mesh of each, bit for bit: an edge's discretisation
    /// is a function of the edge, not of how much of its neighbours is
    /// left, so a face kept by an operation keeps its cached mesh
    /// (ADR-0010).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mesh_keeps: Vec<String>,
}

impl Recipe {
    /// The variant names, `default` first.
    pub fn variant_names(&self) -> Vec<String> {
        let mut v = vec![String::from("default")];
        v.extend(self.variants.keys().cloned());
        v
    }

    /// The params of a variant, or `None` for an unknown one.
    pub fn params_of(&self, variant: &str) -> Option<BTreeMap<String, f64>> {
        let mut p = self.params.clone();
        if variant != "default" {
            p.extend(
                self.variants
                    .get(variant)?
                    .iter()
                    .map(|(k, v)| (k.clone(), *v)),
            );
        }
        Some(p)
    }
}

/// A probe's classification by the oracle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeResult {
    /// The probe's label.
    pub label: String,
    /// The point.
    pub point: [f64; 3],
    /// The oracle's answer.
    pub class: Class,
}

/// The oracle's measurements of one variant's result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    /// The result is a sheet body (`planar_face`): no volume, no Euler
    /// line, its area, centroid and inertia are the surface properties.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub sheet: bool,
    /// No solid in the result.
    pub degenerate: bool,
    /// Entity counts.
    pub counts: Counts,
    /// Volume; absent when degenerate.
    #[serde(default)]
    pub volume: Option<f64>,
    /// Area.
    #[serde(default)]
    pub area: Option<f64>,
    /// Centroid.
    #[serde(default)]
    pub centroid: Option<[f64; 3]>,
    /// The inertia tensor about the centroid at unit density, as rows,
    /// in the physical convention (the products of inertia negated):
    /// OCCT's `MatrixOfInertia`, and `arris_ops::measure`'s.
    #[serde(default)]
    pub inertia: Option<[[f64; 3]; 3]>,
    /// `V − E + 2F − L`.
    #[serde(default)]
    pub euler_characteristic: Option<i64>,
    /// `S − χ / 2`.
    #[serde(default)]
    pub genus: Option<i64>,
    /// Probe classifications.
    #[serde(default)]
    pub probes: Vec<ProbeResult>,
    /// The counts of the result converted to B-splines by
    /// `BRepBuilderAPI_NurbsConvert`, which may gain seams: what Arris's
    /// reader of Open CASCADE's STEP of the converted result is held to
    /// (ADR-0025). Absent for a degenerate
    /// result and one the oracle builds as a non-manifold compound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nurbs_counts: Option<Counts>,
    /// Why Open CASCADE could not convert the result to B-splines, where
    /// it could not: then there are no `nurbs_counts`, and the runner
    /// reads no converted file back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nurbs_fails: Option<String>,
    /// The points of the edges a `fillet` or `chamfer` step asked that Open
    /// CASCADE left out without a word, because it reads their faces as
    /// tangent (ADR-0070); the result is the rest. Empty for nearly every
    /// fixture, and then not written. A fixture whose oracle dropped an edge
    /// must expect Arris's refusal (`analytic.expect_error`): the lint
    /// refuses a comparison against a body missing a blend.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped_edges: Vec<[f64; 3]>,
    /// For the result of a `split` step: the same side as Open CASCADE
    /// builds it by a half-space box (the common of the body with it for the
    /// positive side, the cut for the negative), what its splitter is held
    /// to agree with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub half_space: Option<HalfSpace>,
    /// The oracle shape's own tolerance and the sizes a boundary moved
    /// within it is measured over: written by `expected.py --own`, which
    /// only the differential runs, and for a part's battery, which is held
    /// as the differential holds a draw (`crate::battery`); absent from
    /// every solid fixture of the corpus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<Own>,
}

/// A split's side as Open CASCADE's boolean with a half-space box makes it
/// (`oracle.fixture.compute_expected`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HalfSpace {
    /// No solid on that side.
    pub degenerate: bool,
    /// Entity counts.
    pub counts: Counts,
    /// Volume; absent when degenerate.
    #[serde(default)]
    pub volume: Option<f64>,
    /// Area.
    #[serde(default)]
    pub area: Option<f64>,
}

/// What the oracle's shape declares of itself (`oracle.measure.own_measures`):
/// the first-order bound a boundary moved within `tolerance` puts on each
/// mass property is taken over these ([`Tolerances::within`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Own {
    /// The shape's largest vertex tolerance.
    pub tolerance: f64,
    /// The total length of its edges.
    pub edge_length: f64,
    /// The farthest corner of its bounding box from its centroid.
    pub reach: f64,
    /// Its vertices that only split an edge between two faces in two
    /// (`oracle.measure.removable_vertices`): the differential compares
    /// counts net of them.
    #[serde(default)]
    pub removable_vertices: usize,
}

/// An `expected.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expected {
    /// The `cadquery-ocp` version that wrote it.
    pub occt: String,
    /// The recipe hash it was computed from; see [`recipe_hash`].
    pub recipe_sha256: String,
    /// One result per variant, `default` always present.
    pub results: BTreeMap<String, Measured>,
}

/// The file a second oracle's record is in, beside `expected.json`
/// (ADR-0073).
pub const SECOND_ORACLE: &str = "second_oracle.json";

/// A `second_oracle.json`: a second kernel's measurements of the
/// recipe's result, run as a black box and imported by
/// `tools/oracle/second_oracle.py`, never typed by hand. Under
/// `analytic.measure_differs` a fixture is held to it in place of closed
/// forms (ADR-0073).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondOracle {
    /// The recipe hash the run's operand was built from; see
    /// [`recipe_hash`].
    pub recipe_sha256: String,
    /// One result per variant it ran.
    pub results: BTreeMap<String, SecondMeasured>,
}

/// One variant's result in a [`SecondOracle`], in the fixture's units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondMeasured {
    /// The second kernel's version and build.
    pub source: String,
    /// The commit of the script that ran it.
    pub run: String,
    /// The mass-property accuracy it was asked for.
    pub accuracy: f64,
    /// The run's length over the fixture's, which the import divided out.
    pub scale: f64,
    /// Volume.
    pub volume: f64,
    /// Area.
    pub area: f64,
    /// Centroid.
    pub centroid: [f64; 3],
    /// The inertia tensor about the centroid at unit density, products
    /// negated as `expected.json` writes them.
    pub inertia: [[f64; 3]; 3],
    /// The second kernel's measures of the operand it was given, where
    /// the run recorded them. With them the record is a record of
    /// changes: Arris's `result − operand` is held to the record's, each
    /// kernel measuring its own exact bodies (ADR-0073 as amended).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operand: Option<SecondOperand>,
}

/// A second kernel's measures of the operand of a [`SecondMeasured`]'s
/// run, in the fixture's units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondOperand {
    /// Volume.
    pub volume: f64,
    /// Area.
    pub area: f64,
    /// Centroid.
    pub centroid: [f64; 3],
    /// The inertia tensor about the centroid at unit density, products
    /// negated as `expected.json` writes them.
    pub inertia: [[f64; 3]; 3],
}

/// A loaded fixture directory.
#[derive(Debug, Clone, PartialEq)]
pub struct Fixture {
    /// The directory.
    pub dir: PathBuf,
    /// `<area>/<slug>`.
    pub name: String,
    /// The recipe.
    pub recipe: Recipe,
    /// The hash of the recipe as loaded, to check against `expected`.
    pub recipe_sha256: String,
    /// The oracle's answer.
    pub expected: Expected,
    /// A second oracle's record ([`SECOND_ORACLE`]), where the directory
    /// has one, or the record of the fixture `analytic.pose_of` names.
    pub second_oracle: Option<SecondOracle>,
    /// The fixture `analytic.pose_of` names, where the record is its.
    pub pose_of: Option<PoseOf>,
}

/// The fixture a posed recipe's record is borrowed from
/// (`analytic.pose_of`).
#[derive(Debug, Clone, PartialEq)]
pub struct PoseOf {
    /// `<area>/<slug>`.
    pub name: String,
    /// Its recipe's hash, which its record is stamped with.
    pub recipe_sha256: String,
    /// Whether the directory has a `second_oracle.json` of its own too.
    pub own_record: bool,
}

/// Why a fixture could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    /// A file is missing or unreadable.
    #[error("{path}: {source}")]
    Io {
        /// The file.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
    /// A file is not valid for its schema.
    #[error("{path}: {source}")]
    Json {
        /// The file.
        path: PathBuf,
        /// The cause.
        source: serde_json::Error,
    },
    /// `"kind"` is neither absent, `"solid"` nor `"geometry"`.
    #[error("{path}: unknown fixture kind {kind:?}")]
    UnknownKind {
        /// The file.
        path: PathBuf,
        /// The value found.
        kind: String,
    },
    /// A `pattern` step is malformed.
    #[error("{path}: step {step:?}: pattern: {why}")]
    Pattern {
        /// The file.
        path: PathBuf,
        /// The step's name.
        step: String,
        /// What is wrong.
        why: String,
    },
}

/// The corpus root: `tests/fixtures/` at the workspace root.
pub fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

/// Every fixture directory under [`corpus_root`] (a directory holding a
/// `fixture.json`), sorted by path.
pub fn corpus() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                if p.join("fixture.json").is_file() {
                    out.push(p);
                } else {
                    walk(&p, out);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&corpus_root(), &mut out);
    out
}

/// A JSON file read and parsed; the error names the path.
pub(crate) fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, FixtureError> {
    let text = std::fs::read_to_string(path).map_err(|source| FixtureError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| FixtureError::Json {
        path: path.to_path_buf(),
        source,
    })
}

/// The keys of a solid recipe the oracle evaluates and hashes.
pub const SOLID_KEYS: [&str; 5] = ["params", "variants", "steps", "result", "probes"];
/// The keys of a geometry recipe the oracle evaluates and hashes.
pub const GEOMETRY_KEYS: [&str; 6] = ["kind", "params", "surfaces", "curves", "samples", "pairs"];
/// The keys of a part fixture the oracle reads and hashes: the file, by
/// name and by content, and the battery's operands it builds. The
/// solids' outcomes and the battery's recorded classes are Arris's, not
/// the oracle's.
pub const PART_KEYS: [&str; 4] = ["kind", "file", "sha256", "battery"];
/// The keys of a query fixture the oracle evaluates and hashes: the solid
/// recipe's and the questions asked of its result.
pub const QUERY_KEYS: [&str; 6] = ["kind", "params", "variants", "steps", "result", "queries"];

/// The SHA-256 the oracle records: over the recipe's evaluated keys as
/// parsed — [`SOLID_KEYS`], [`GEOMETRY_KEYS`], [`PART_KEYS`] or [`QUERY_KEYS`] by
/// [`Kind`] — encoded
/// with sorted keys and no whitespace (serde_json's float formatting; the
/// oracle matches it). Editing `analytic` or `description` does not
/// change it. `Err` is the unknown `"kind"` string, when there is one.
pub fn recipe_hash(raw: &serde_json::Value) -> Result<String, String> {
    let keys: &[&str] = match kind_of_raw(raw)? {
        Kind::Solid => &SOLID_KEYS,
        Kind::Geometry => &GEOMETRY_KEYS,
        Kind::Part => &PART_KEYS,
        Kind::Query => &QUERY_KEYS,
    };
    let mut evaluated = serde_json::Map::new();
    for key in keys {
        evaluated.insert(
            key.to_string(),
            raw.get(key).cloned().unwrap_or(serde_json::Value::Null),
        );
    }
    let text = serde_json::Value::Object(evaluated).to_string();
    let digest = Sha256::digest(text.as_bytes());
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

/// Loads a fixture directory: both files, and the recipe's hash.
pub fn load(dir: &Path) -> Result<Fixture, FixtureError> {
    let raw: serde_json::Value = read_json(&dir.join("fixture.json"))?;
    let mut expanded = raw.clone();
    expand_patterns(&mut expanded).map_err(|(step, why)| FixtureError::Pattern {
        path: dir.join("fixture.json"),
        step,
        why,
    })?;
    let recipe: Recipe = serde_json::from_value(expanded).map_err(|source| FixtureError::Json {
        path: dir.join("fixture.json"),
        source,
    })?;
    let expected: Expected = read_json(&dir.join("expected.json"))?;
    let second = dir.join(SECOND_ORACLE);
    let mut second_oracle = if second.is_file() {
        Some(read_json(&second)?)
    } else {
        None
    };
    let recipe_sha256 = recipe_hash(&raw).map_err(|kind| FixtureError::UnknownKind {
        path: dir.join("fixture.json"),
        kind,
    })?;
    // A posed recipe borrows the record of the fixture it poses: two
    // levels up is the corpus root, as `name_of` reads a directory.
    let pose_of = match &recipe.analytic.pose_of {
        Some(name) => {
            let root = dir.parent().and_then(Path::parent).unwrap_or(dir);
            let posed = root.join(name);
            let raw: serde_json::Value = read_json(&posed.join("fixture.json"))?;
            let own_record = second_oracle.is_some();
            let borrowed = posed.join(SECOND_ORACLE);
            second_oracle = if borrowed.is_file() {
                Some(read_json(&borrowed)?)
            } else {
                None
            };
            Some(PoseOf {
                name: name.clone(),
                recipe_sha256: recipe_hash(&raw).map_err(|kind| FixtureError::UnknownKind {
                    path: posed.join("fixture.json"),
                    kind,
                })?,
                own_record,
            })
        }
        None => None,
    };
    Ok(Fixture {
        dir: dir.to_path_buf(),
        name: name_of(dir),
        recipe_sha256,
        recipe,
        expected,
        second_oracle,
        pose_of,
    })
}

/// Replaces every `pattern` step of a recipe's raw JSON by the
/// `transform` steps it stands for, and each mention of the pattern in a
/// later step's `tools` or `bodies` list by their names: the copies of the
/// step `of`, translated by `i * step` (and `+ j * step2` for a grid),
/// `i` in `0..count`, `j` in `0..count2`, named `name[i]` or `name[i,j]`
/// in that order. The translations are expressions over the recipe's
/// params, so the expansion does not depend on the variant; `count` and
/// `count2` are plain integers. The oracle's interpreter
/// (`tools/oracle/oracle/recipe.py`) expands the same way, and the recipe
/// hash is of the unexpanded JSON. Errors: the offending step's name and
/// what is wrong with it.
pub fn expand_patterns(raw: &mut serde_json::Value) -> Result<(), (String, String)> {
    use serde_json::{Value, json};

    let Some(steps) = raw.get_mut("steps").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let mut patterns: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut out: Vec<Value> = Vec::with_capacity(steps.len());
    for mut step in std::mem::take(steps) {
        let name = step
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if step.get("op").and_then(Value::as_str) != Some("pattern") {
            for key in ["tools", "bodies"] {
                let Some(list) = step.get_mut(key).and_then(Value::as_array_mut) else {
                    continue;
                };
                let mut names: Vec<Value> = Vec::new();
                for item in std::mem::take(list) {
                    match item.as_str().and_then(|n| patterns.get(n)) {
                        Some(copies) => names.extend(copies.iter().map(|c| json!(c))),
                        None => names.push(item),
                    }
                }
                *list = names;
            }
            out.push(step);
            continue;
        }
        let bad = |why: &str| (name.clone(), why.to_string());
        let of = step
            .get("of")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("needs `of`, a step name"))?
            .to_string();
        let count = |key: &str| -> Result<Option<u64>, (String, String)> {
            match step.get(key) {
                None => Ok(None),
                Some(v) => match v.as_u64() {
                    Some(n) if n >= 1 => Ok(Some(n)),
                    _ => Err(bad(&format!("`{key}` must be a positive integer"))),
                },
            }
        };
        let vector = |key: &str| -> Result<Option<Vec<String>>, (String, String)> {
            let Some(v) = step.get(key) else {
                return Ok(None);
            };
            let items = v
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or_else(|| bad(&format!("`{key}` must be [x, y, z]")))?;
            items
                .iter()
                .map(|c| match c {
                    Value::Number(n) => Ok(n.to_string()),
                    Value::String(e) => Ok(e.clone()),
                    _ => Err(bad(&format!("`{key}` must be [x, y, z]"))),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Some)
        };
        let n = count("count")?.ok_or_else(|| bad("needs `count`"))?;
        let first = vector("step")?.ok_or_else(|| bad("needs `step`"))?;
        let grid = match (count("count2")?, vector("step2")?) {
            (Some(m), Some(v)) => Some((m, v)),
            (None, None) => None,
            _ => return Err(bad("`step2` and `count2` come together")),
        };
        let mut copies = Vec::new();
        for i in 0..n {
            for j in 0..grid.as_ref().map_or(1, |(m, _)| *m) {
                let (copy, shift): (String, Vec<String>) = match &grid {
                    None => (
                        format!("{name}[{i}]"),
                        first.iter().map(|a| format!("({a}) * {i}")).collect(),
                    ),
                    Some((_, second)) => (
                        format!("{name}[{i},{j}]"),
                        first
                            .iter()
                            .zip(second)
                            .map(|(a, b)| format!("({a}) * {i} + ({b}) * {j}"))
                            .collect(),
                    ),
                };
                out.push(json!({
                    "name": copy,
                    "op": "transform",
                    "of": of,
                    "translate": shift,
                }));
                copies.push(copy);
            }
        }
        patterns.insert(name, copies);
    }
    *steps = out;
    Ok(())
}

/// The areas of the corpus whose comparable solid fixtures must carry a
/// committed dump per variant: every area a corpus test runs, so a
/// fixture there has passed and been blessed, and none is `#[ignore]`d.
/// `real/` holds parts, whose lint holds their dumps the same way
/// (`crate::part::lint`).
pub const DUMPED_AREAS: [&str; 12] = [
    "primitive",
    "sheet",
    "build",
    "transform",
    "boolean",
    "sweep",
    "loft",
    "provenance",
    "blend",
    "offset",
    "shell",
    "split",
];

/// The area a failure shrunk to a fixture waits in until it passes
/// (`.agents/rules/kernel.md` §Testing): outside [`DUMPED_AREAS`], so it
/// needs no dump, and holding none, since a fixture with a blessed dump
/// passes and belongs in its own area.
pub const REGRESSION_AREA: &str = "regression";

/// Relative tolerance the corpus lint holds `analytic` to the oracle at.
/// Looser than the fixture's comparison tolerance on purpose: a closed form
/// typed by hand is a cross-check of conventions, not a second oracle.
pub const ANALYTIC_REL: f64 = 1e-6;

/// The corpus lint for one directory, by its [`Kind`]. A solid: both
/// files present and parseable, the recipe hash matches `expected.json`,
/// every variant has a result, the Euler line is zero (`χ = 2(S − G)`
/// with the oracle's counts and the fixture's `analytic.genus`, or under
/// `counts_differ` the oracle's own genus, `analytic.genus` then closing
/// Arris's counts), and
/// every `analytic` value matches the oracle within [`ANALYTIC_REL`]
/// (counts, degeneracy and probe expectations exactly) — except the
/// counts under `counts_differ`, which must differ, and the volume, area,
/// centroid and inertia under `measure_differs`, which must all be stated
/// and of which at least one must differ (ADR-0015), or held to a
/// second oracle's record, its own or under `pose_of` the record of
/// changes of the fixture it poses; and a solid in
/// one of [`DUMPED_AREAS`] that the runner compares — the oracle built a
/// solid and the recipe expects no refusal — has its dump committed for
/// every variant (`corpus::dump_path`), which a fixture only has once it
/// passed and was blessed; while a fixture in [`REGRESSION_AREA`] has
/// no committed dump for any variant. A geometry
/// fixture: [`geom::lint`] — presence, hash and shape, the values being
/// the geometry oracle test's to compare. Returns every problem found,
/// empty when clean.
pub fn lint(dir: &Path) -> Vec<String> {
    match kind_of(dir) {
        Ok(Kind::Geometry) => return geom::lint(dir),
        Ok(Kind::Part) => return crate::part::lint(dir),
        Ok(Kind::Query) => return crate::query::lint(dir),
        Ok(Kind::Solid) => {}
        Err(e) => return vec![format!("{}: {e}", dir.display())],
    }
    let mut problems = Vec::new();
    let fixture = match load(dir) {
        Ok(f) => f,
        Err(e) => return vec![format!("{}: {e}", dir.display())],
    };
    let name = &fixture.name;
    let mut problem = |text: String| problems.push(format!("{name}: {text}"));
    for text in lint_header(&fixture)
        .into_iter()
        .chain(lint_recipe_names(&fixture.recipe))
    {
        problem(text);
    }
    let r = &fixture.recipe;
    for variant in r.variant_names() {
        let Some(m) = fixture.expected.results.get(&variant) else {
            problem(format!(
                "variant {variant:?} has no result in expected.json"
            ));
            continue;
        };
        let Some(params) = r.params_of(&variant) else {
            continue;
        };
        for text in lint_flags(&fixture, &variant, m) {
            problem(text);
        }
        let a = &r.analytic;
        let nothing_to_refuse = a.expect_error.is_some() && m.degenerate;
        if (a.degenerate != m.degenerate && !nothing_to_refuse) || m.degenerate {
            continue;
        }
        for text in lint_dump_presence(&fixture, &variant) {
            problem(text);
        }
        let mut complete = true;
        for text in lint_euler(a, &variant, m, &mut complete) {
            problem(text);
        }
        if !complete {
            continue;
        }
        let mut differs = Vec::new();
        for text in lint_closed_forms(&fixture, &variant, m, &params, &mut differs) {
            problem(text);
        }
        let second = fixture
            .second_oracle
            .as_ref()
            .and_then(|s| s.results.get(&variant));
        differs.extend(lint_second_oracle(r, m, second));
        for text in lint_measure_difference(&fixture, &variant, differs)
            .into_iter()
            .chain(lint_counts(a, &variant, m.counts))
            .chain(lint_probes(r, &variant, m))
        {
            problem(text);
        }
    }
    problems
}

fn lint_header(fixture: &Fixture) -> Vec<String> {
    let mut problems = Vec::new();
    let r = &fixture.recipe;
    let x = &fixture.expected;
    if x.recipe_sha256 != fixture.recipe_sha256 {
        problems.push(format!(
            "expected.json is stale: recipe hash {} but the recipe hashes to {} — rerun tools/oracle/expected.py",
            x.recipe_sha256, fixture.recipe_sha256
        ));
    }
    if let Some(posed) = &fixture.pose_of {
        if posed.own_record {
            problems.push(format!(
                "analytic.pose_of borrows {}'s {SECOND_ORACLE}, so this directory's own would be a second source",
                posed.name
            ));
        }
        if r.analytic.measure_differs.is_none() {
            problems.push("analytic.pose_of needs analytic.measure_differs: it names the record that holds the measures".into());
        }
        if !r.steps.iter().any(|s| matches!(s, Step::Transform { .. })) {
            problems.push("analytic.pose_of needs a transform step, the pose".into());
        }
        match &fixture.second_oracle {
            None => problems.push(format!(
                "analytic.pose_of names {}, which has no {SECOND_ORACLE}",
                posed.name
            )),
            Some(second) => {
                if second.recipe_sha256 != posed.recipe_sha256 {
                    problems.push(format!("{}'s {SECOND_ORACLE} is stale", posed.name));
                }
                if second.results.values().any(|m| m.operand.is_none()) {
                    problems.push(format!(
                        "analytic.pose_of needs {}'s {SECOND_ORACLE} to be a record of changes: a motion moves a centroid and an inertia",
                        posed.name
                    ));
                }
            }
        }
    } else if let Some(second) = &fixture.second_oracle {
        if second.recipe_sha256 != fixture.recipe_sha256 {
            problems.push(format!(
                "{SECOND_ORACLE} is stale: recipe hash {} but the recipe hashes to {} — rerun the second oracle and tools/oracle/second_oracle.py",
                second.recipe_sha256, fixture.recipe_sha256
            ));
        }
        if r.analytic.measure_differs.is_none() {
            problems.push(format!(
                "{SECOND_ORACLE} holds nothing without analytic.measure_differs (ADR-0073)"
            ));
        }
    }

    problems
}

fn lint_recipe_names(r: &Recipe) -> Vec<String> {
    let mut problems = Vec::new();
    let names: std::collections::BTreeSet<&str> = r.steps.iter().map(Step::name).collect();
    if names.len() != r.steps.len() {
        problems.push("duplicate step names".into());
    }
    if !names.contains(r.result.as_str()) {
        problems.push(format!("result {:?} is not a step", r.result));
    }
    if let Some(at) = &r.analytic.refuses_at {
        if !names.contains(at.as_str()) {
            problems.push(format!("analytic.refuses_at {at:?} is not a step"));
        }
        if !r.analytic.degenerate && r.analytic.expect_error.is_none() {
            problems.push(
                "analytic.refuses_at needs analytic.degenerate or analytic.expect_error".into(),
            );
        }
    }

    problems
}

fn lint_flags(fixture: &Fixture, variant: &str, m: &Measured) -> Vec<String> {
    let mut problems = Vec::new();
    let r = &fixture.recipe;
    let a = &r.analytic;
    let area = fixture.name.split('/').next().unwrap_or_default();
    if !m.dropped_edges.is_empty() && a.expect_error.is_none() {
        problems.push(format!(
            "[{variant}] the oracle dropped {} asked edge(s) (dropped_edges), so it blended less than the recipe asks: the recipe names the edge Open CASCADE took, or expects Arris's refusal with analytic.expect_error (ADR-0070)",
            m.dropped_edges.len()
        ));
    }
    // Keep this before the remaining flags to preserve diagnostic order.
    let dump = crate::corpus::dump_path(&fixture.dir, variant);
    if area == REGRESSION_AREA && dump.is_file() {
        problems.push(format!(
            "[{variant}] {} is committed under {REGRESSION_AREA}/: the fixture passes, so it moves into its area with its test renamed",
            dump.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    if a.degenerate && a.expect_error.is_some() {
        problems.push("analytic.degenerate and analytic.expect_error are both set".into());
    }
    if a.counts_differ.is_some() {
        if a.counts.is_none() {
            problems.push("analytic.counts_differ needs analytic.counts, Arris's".into());
        }
        if a.degenerate || a.expect_error.is_some() {
            problems.push("analytic.counts_differ needs a result Arris builds".into());
        }
    }
    let second = (fixture.second_oracle.as_ref()).and_then(|s| s.results.get(variant));
    if a.measure_differs.is_some() && fixture.second_oracle.is_some() {
        let stated: Vec<&str> = [
            ("volume", a.volume.is_some()),
            ("area", a.area.is_some()),
            ("centroid", a.centroid.is_some()),
            ("inertia", a.inertia.is_some()),
        ]
        .into_iter()
        .filter_map(|(field, stated)| stated.then_some(field))
        .collect();
        if !stated.is_empty() {
            problems.push(format!(
                "analytic.measure_differs is held to {SECOND_ORACLE}, so analytic.{} would be a second source (ADR-0073)",
                stated.join(", analytic.")
            ));
        }
        if second.is_none() {
            problems.push(format!("[{variant}] {SECOND_ORACLE} has no result"));
        }
        if a.degenerate || a.expect_error.is_some() {
            problems.push("analytic.measure_differs needs a result Arris builds".into());
        }
    } else if a.measure_differs.is_some() && fixture.pose_of.is_none() {
        let missing: Vec<&str> = [
            ("volume", a.volume.is_none()),
            ("area", a.area.is_none()),
            ("centroid", a.centroid.is_none()),
            ("inertia", a.inertia.is_none()),
        ]
        .into_iter()
        .filter_map(|(field, absent)| absent.then_some(field))
        .collect();
        if !missing.is_empty() {
            problems.push(format!(
                "analytic.measure_differs needs the closed forms it is held to: analytic.{} missing",
                missing.join(", analytic.")
            ));
        }
        if a.degenerate || a.expect_error.is_some() {
            problems.push("analytic.measure_differs needs a result Arris builds".into());
        }
    }
    if a.checker_undecided.is_some() && (a.degenerate || a.expect_error.is_some()) {
        problems.push("analytic.checker_undecided needs a result Arris builds".into());
    }
    if a.occt_file_measure_differs.is_some() && a.measure_differs.is_none() {
        problems.push("analytic.occt_file_measure_differs needs analytic.measure_differs".into());
    }
    if a.step_differs.is_some() && (a.degenerate || a.expect_error.is_some()) {
        problems.push("analytic.step_differs needs a result Arris builds".into());
    }
    if a.occt_step_self_read_differs.is_some() && m.nurbs_counts.is_none() {
        problems.push("analytic.occt_step_self_read_differs needs a B-spline oracle export".into());
    }
    for (key, refused) in [
        (
            "occt_step_self_read_differs",
            a.occt_step_self_read_differs.is_some(),
        ),
        ("occt_step_refused", a.occt_step_refused.is_some()),
        ("occt_nurbs_refused", a.occt_nurbs_refused.is_some()),
        ("occt_step_unread", a.occt_step_unread.is_some()),
        (
            "occt_step_counts_differ",
            a.occt_step_counts_differ.is_some(),
        ),
    ] {
        if refused && (a.degenerate || a.expect_error.is_some() || a.step_differs.is_some()) {
            problems.push(format!(
                "analytic.{key} needs a result Arris builds whose Open CASCADE STEP is read back"
            ));
        }
    }
    // A refusal Arris owes where Open CASCADE makes nothing — no
    // solid, or a crash recorded as the empty result (ADR-0048 §6) — is
    // asserted, and the oracle's degenerate record is all there is.
    let nothing_to_refuse = a.expect_error.is_some() && m.degenerate;
    if a.degenerate != m.degenerate && !nothing_to_refuse {
        problems.push(format!(
            "[{variant}] analytic.degenerate {} but the oracle says {}",
            a.degenerate, m.degenerate
        ));
    }

    problems
}

fn lint_dump_presence(fixture: &Fixture, variant: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let r = &fixture.recipe;
    let a = &r.analytic;
    let area = fixture.name.split('/').next().unwrap_or_default();
    let dumped = DUMPED_AREAS.contains(&area);
    let dump = crate::corpus::dump_path(&fixture.dir, variant);
    if dumped && a.expect_error.is_none() && !dump.is_file() {
        problems.push(format!(
            "[{variant}] {} is not committed: a fixture the runner compares carries its blessed dump (ARRIS_BLESS=1), so an #[ignore]d one fails here",
            dump.file_name().unwrap_or_default().to_string_lossy()
        ));
    }

    problems
}

// Missing Euler data stops the remaining checks for this variant, as in
// the original lint loop; a mismatch still allows its measurements to run.
fn lint_euler(a: &Analytic, variant: &str, m: &Measured, complete: &mut bool) -> Vec<String> {
    let mut problems = Vec::new();
    // A sheet closes no Euler line: it is an open surface, and the
    // builder's own line over its boundary cycles is the checker's.
    let c = m.counts;
    if !m.sheet {
        let Some(chi) = m.euler_characteristic else {
            problems.push(format!(
                "[{variant}] expected.json lacks euler_characteristic"
            ));
            *complete = false;
            return problems;
        };
        let counted = EulerLine::new(c.vertices, c.edges, c.faces, c.loops, c.shells);
        let chi_from_counts = counted.characteristic();
        if chi != chi_from_counts {
            problems.push(format!(
                "[{variant}] euler_characteristic {chi} does not match the counts ({chi_from_counts})"
            ));
        }
        let non_manifold = matches!(
            a.expect_error,
            Some(
                ExpectError::NonManifold
                    | ExpectError::TangentContact
                    | ExpectError::FrameDoesNotClose
            )
        );
        let odd_euler = a.occt_odd_euler.is_some();
        let genus = match (m.genus, non_manifold) {
            (Some(genus), _) => Some(genus),
            // Solids sharing an edge or a vertex, or faces sharing a
            // tangent contact as an edge of four, close no Euler line.
            (None, _) if odd_euler => None,
            (None, true) => {
                if a.genus.is_some() {
                    problems.push(format!(
                        "[{variant}] analytic.genus is set for a non-manifold result, which has none"
                    ));
                }
                None
            }
            (None, false) => {
                problems.push(format!("[{variant}] expected.json lacks genus"));
                *complete = false;
                return problems;
            }
        };
        if let (Some(g), Some(genus)) = (a.genus, genus) {
            // The Euler line: V − E + F − (L − F) − 2(S − G) = 0. Under
            // `counts_differ` the analytic genus is Arris's, and the
            // oracle's counts close at the oracle's own.
            let at = if a.counts_differ.is_some() { genus } else { g };
            let line = counted.at_genus(at);
            if line != 0 {
                problems.push(format!(
                    "[{variant}] Euler line is {line}, not 0: counts {c:?} with analytic genus {g} (oracle genus {genus})"
                ));
            }
            if let (Some(_), Some(ac)) = (&a.counts_differ, a.counts) {
                let line = EulerLine::new(ac.vertices, ac.edges, ac.faces, ac.loops, ac.shells)
                    .at_genus(g);
                if line != 0 {
                    problems.push(format!(
                        "[{variant}] Euler line of Arris's counts is {line}, not 0: {ac:?} with analytic genus {g}"
                    ));
                }
            }
        }
    }

    problems
}

fn lint_closed_forms(
    fixture: &Fixture,
    variant: &str,
    m: &Measured,
    params: &BTreeMap<String, f64>,
    differs: &mut Vec<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let r = &fixture.recipe;
    let a = &r.analytic;
    // The measurements that differ from their closed forms: a problem
    // each, or under `measure_differs` the claim that at least one
    // does (ADR-0015).
    if let Some(v) = &a.volume {
        match (v.eval(params), m.volume) {
            (Ok(av), Some(ov)) if !rel(av, ov, ANALYTIC_REL) => {
                differs.push(format!("analytic volume {av} vs oracle {ov}"))
            }
            (Err(e), _) => problems.push(format!("[{variant}] analytic volume: {e}")),
            _ => {}
        }
    }
    if let Some(v) = &a.area {
        match (v.eval(params), m.area) {
            (Ok(av), Some(ov)) if !rel(av, ov, ANALYTIC_REL) => {
                differs.push(format!("analytic area {av} vs oracle {ov}"))
            }
            (Err(e), _) => problems.push(format!("[{variant}] analytic area: {e}")),
            _ => {}
        }
    }
    if let (Some(cent), Some(oc)) = (&a.centroid, m.centroid) {
        for (i, n) in cent.iter().enumerate() {
            match n.eval(params) {
                Ok(av) if (av - oc[i]).abs() > r.tolerances.centroid_abs.max(ANALYTIC_REL) => {
                    differs.push(format!("analytic centroid[{i}] {av} vs oracle {}", oc[i]));
                }
                Err(e) => problems.push(format!("[{variant}] analytic centroid: {e}")),
                _ => {}
            }
        }
    }
    if let (Some(tensor), Some(oi)) = (&a.inertia, m.inertia) {
        // Relative to the tensor's largest component, as the runner
        // compares it: a product of inertia that cancels to zero is
        // not compared against itself.
        let scale = oi
            .iter()
            .flatten()
            .fold(0.0f64, |s, x| s.max(x.abs()))
            .max(f64::MIN_POSITIVE);
        // A declared override can be needed sooner than the convention
        // cross-check. Use the executable tensor comparison in that case.
        let tolerance = if a.measure_differs.is_some() {
            ANALYTIC_REL.min(r.tolerances.inertia_rel)
        } else {
            ANALYTIC_REL
        };
        for (i, row) in tensor.iter().enumerate() {
            for (j, n) in row.iter().enumerate() {
                match n.eval(params) {
                    Ok(av) if (av - oi[i][j]).abs() > tolerance * scale => {
                        differs.push(format!(
                            "analytic inertia[{i}][{j}] {av} vs oracle {}",
                            oi[i][j]
                        ));
                    }
                    Err(e) => problems.push(format!("[{variant}] analytic inertia: {e}")),
                    _ => {}
                }
            }
        }
    }

    problems
}

fn lint_second_oracle(r: &Recipe, m: &Measured, second: Option<&SecondMeasured>) -> Vec<String> {
    let a = &r.analytic;
    let mut differs = Vec::new();
    // A record no claim holds is a problem already, its numbers none.
    if let Some(s) = second.filter(|_| a.measure_differs.is_some()) {
        // A record of changes can justify its claim with a disagreement
        // between whole results at the fixture's comparison tolerance.
        let (volume_tol, area_tol) = if s.operand.is_some() {
            (
                ANALYTIC_REL.min(r.tolerances.volume_rel),
                ANALYTIC_REL.min(r.tolerances.area_rel),
            )
        } else {
            (ANALYTIC_REL, ANALYTIC_REL)
        };
        if let Some(ov) = m.volume.filter(|&ov| !rel(s.volume, ov, volume_tol)) {
            differs.push(format!("second oracle volume {} vs oracle {ov}", s.volume));
        }
        if let Some(ov) = m.area.filter(|&ov| !rel(s.area, ov, area_tol)) {
            differs.push(format!("second oracle area {} vs oracle {ov}", s.area));
        }
        if let Some(oc) = m.centroid {
            let far = |i: usize| {
                (s.centroid[i] - oc[i]).abs() > r.tolerances.centroid_abs.max(ANALYTIC_REL)
            };
            if (0..3).any(far) {
                differs.push(format!(
                    "second oracle centroid {:?} vs oracle {oc:?}",
                    s.centroid
                ));
            }
        }
        if let Some(oi) = m.inertia {
            let scale = (oi.iter().flatten()).fold(0.0f64, |s, x| s.max(x.abs()));
            let far = (s.inertia.iter().flatten().zip(oi.iter().flatten()))
                .any(|(x, y)| (x - y).abs() > ANALYTIC_REL * scale.max(f64::MIN_POSITIVE));
            if far {
                differs.push("second oracle inertia vs oracle".into());
            }
        }
    }

    differs
}

fn lint_measure_difference(fixture: &Fixture, variant: &str, differs: Vec<String>) -> Vec<String> {
    let mut problems = Vec::new();
    let r = &fixture.recipe;
    let a = &r.analytic;
    let second = fixture
        .second_oracle
        .as_ref()
        .and_then(|s| s.results.get(variant));
    if a.measure_differs.is_none() {
        for d in differs {
            problems.push(format!("[{variant}] {d}"));
        }
    } else if differs.is_empty()
        && (second.is_some() || (fixture.second_oracle.is_none() && fixture.pose_of.is_none()))
    {
        // A variant the record lacks is a problem already.
        let held = if second.is_some() {
            "the second oracle's record is"
        } else {
            "every closed form is"
        };
        problems.push(format!(
            "[{variant}] analytic.measure_differs is set but {held} the oracle's measurement"
        ));
    }

    problems
}

fn lint_counts(a: &Analytic, variant: &str, c: Counts) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(ac) = a.counts {
        if a.counts_differ.is_none() && ac != c {
            problems.push(format!(
                "[{variant}] analytic counts {ac:?} vs oracle {c:?}"
            ));
        }
        if a.counts_differ.is_some() && ac == c {
            problems.push(format!(
                "[{variant}] analytic.counts_differ is set but the counts {ac:?} are the oracle's"
            ));
        }
    }

    problems
}

fn lint_probes(r: &Recipe, variant: &str, m: &Measured) -> Vec<String> {
    let mut problems = Vec::new();
    let by_label: BTreeMap<&str, Class> = m
        .probes
        .iter()
        .map(|p| (p.label.as_str(), p.class))
        .collect();
    for p in &r.probes {
        match (p.expect, by_label.get(p.label.as_str())) {
            (_, None) => problems.push(format!(
                "[{variant}] probe {:?} has no oracle result",
                p.label
            )),
            (Some(e), Some(o)) if e != *o => {
                problems.push(format!(
                    "[{variant}] probe {:?} expected {e:?}, oracle says {o:?}",
                    p.label
                ));
            }
            _ => {}
        }
    }

    problems
}

fn rel(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance * a.abs().max(b.abs()).max(1e-300)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One real step per variant, copied from the corpus's recipes.
    const STEP_SAMPLES: [&str; Step::TAGS.len()] = [
        r#"{"name": "a", "op": "box", "min": [1, 2, 3], "max": [4, 7, 5]}"#,
        r#"{"name": "a", "op": "cylinder", "base": [0, 0, 0], "axis": [0, 0, 1], "radius": 2, "height": 2}"#,
        r#"{"name": "ring", "op": "profile", "plane": {"origin": [25, 0, 0], "x": [1, 0, 0], "y": [0, 0, 1]}, "outer": {"circle": {"center": [5, 0], "radius": 2}}}"#,
        r#"{"name": "r", "op": "planar_face", "profile": "sketch"}"#,
        r#"{"name": "d", "op": "extrude", "profile": "sketch", "direction": [0, 0, 1], "length": 2}"#,
        r#"{"name": "a", "op": "revolve", "profile": "p", "axis": {"origin": [0, 0, 0], "direction": [0, 0, 1]}, "angle_deg": 90}"#,
        r#"{"name": "r", "op": "sweep", "profile": "sketch", "path": {"start": [0, 0, 0], "segments": [{"line_to": [0, 0, 10]}]}, "law": "rotation_minimizing"}"#,
        r#"{"name": "r", "op": "loft", "sections": ["a"], "kind": "ruled"}"#,
        r#"{"name": "o", "op": "transform", "of": "b"}"#,
        r#"{"name": "b", "op": "scale_body", "of": "a", "factor": 2}"#,
        r#"{"name": "b", "op": "mirror", "of": "a", "plane": {"origin": [0, 0, 0], "normal": [1, 0, 0]}}"#,
        r#"{"name": "h", "op": "split", "of": "p", "plane": {"origin": [0, 0, 100], "normal": [0.3, 0.2, 1]}}"#,
        r#"{"name": "t", "op": "fuse", "a": "a", "b": "b"}"#,
        r#"{"name": "r", "op": "common", "a": "o0", "b": "o1"}"#,
        r#"{"name": "r", "op": "cut", "target": "r1", "tool": "o2"}"#,
        r#"{"name": "b", "op": "fillet", "of": "c", "edges": [[2, 2, 1]], "radius": 1}"#,
        r#"{"name": "r", "op": "chamfer", "of": "d", "edges": [[1.5, 0, 1]], "distance": 1}"#,
        r#"{"name": "r", "op": "offset", "of": "p", "faces": [[0, 5, 1]], "distance": 1}"#,
        r#"{"name": "r", "op": "shell", "of": "b", "openings": [], "thickness": 1, "side": "inward"}"#,
        r#"{"name": "p", "op": "polyhedron", "namespace": 1, "points": [[0, 0, 0]], "faces": [[[0]]]}"#,
        r#"{"name": "p", "op": "step", "file": "dome.step", "sha256": "00", "id": 15}"#,
    ];

    #[test]
    fn step_tags_are_the_op_serde_writes() {
        for (text, tag) in STEP_SAMPLES.iter().zip(Step::TAGS) {
            let step: Step = serde_json::from_str(text).unwrap();
            assert_eq!(step.tag(), tag, "{text}");
            let written = serde_json::to_value(&step).unwrap();
            assert_eq!(written["op"], tag, "{text}");
        }
    }

    #[test]
    fn the_oracle_recipe_dispatches_on_every_step_tag() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/oracle/oracle/recipe.py");
        let text = std::fs::read_to_string(&path).unwrap();
        for tag in Step::TAGS {
            assert!(
                text.contains(&format!("op == \"{tag}\"")),
                "tools/oracle/oracle/recipe.py has no `op == \"{tag}\"` branch"
            );
        }
    }

    #[test]
    fn recipe_types_round_trip_the_grammar() {
        let text = r#"{
            "params": {"r": 4},
            "steps": [
                {"name": "sk", "op": "profile", "plane": {"origin": [0,0,0], "x": [1,0,0], "y": [0,1,0]},
                 "outer": {"start": [0,0], "segments": [{"line_to": [4,0]}, {"arc_to": [0,0], "via": [2,2]}]},
                 "holes": [{"circle": {"center": [2,1], "radius": "r / 8"}}]},
                {"name": "body", "op": "extrude", "profile": "sk", "direction": [0,0,1], "length": 3},
                {"name": "moved", "op": "transform", "of": "body", "translate": [1,0,0]}
            ],
            "result": "moved",
            "probes": [{"label": "p", "point": [1, 1, 1]}]
        }"#;
        let r: Recipe = serde_json::from_str(text).unwrap();
        assert_eq!(r.steps.len(), 3);
        assert_eq!(r.steps[0].name(), "sk");
        assert!(matches!(&r.steps[0], Step::Profile { holes, .. } if holes.len() == 1));
        assert!(matches!(&r.steps[2], Step::Transform { rotate: None, .. }));
        assert_eq!(r.probes[0].expect, None);
        assert_eq!(r.tolerances, Tolerances::default());
        assert_eq!(r.precision, PrecisionSpec::default());
        assert_eq!(r.variant_names(), ["default"]);
        let params = r.params_of("default").unwrap();
        if let Step::Profile { holes, .. } = &r.steps[0] {
            if let Loop::Circle { circle } = &holes[0] {
                assert_eq!(circle.radius.eval(&params), Ok(0.5));
            }
        }
        assert!(r.params_of("nope").is_none());
    }

    #[test]
    fn a_pattern_expands_to_transforms_a_list_names_in_order() {
        let mut raw: serde_json::Value = serde_json::from_str(
            r#"{"steps": [
                {"name": "h", "op": "cylinder", "base": [0,0,0], "axis": [0,0,1], "radius": 1, "height": 2},
                {"name": "g", "op": "pattern", "of": "h", "step": ["d", 0, 0], "count": 2, "step2": [0, 5, 0], "count2": 2},
                {"name": "p", "op": "box", "min": [0,0,0], "max": [9,9,9]},
                {"name": "r", "op": "cut", "target": "p", "tools": ["g"]}
            ], "result": "r"}"#,
        )
        .unwrap();
        expand_patterns(&mut raw).unwrap();
        let r: Recipe = serde_json::from_value(raw).unwrap();
        let names: Vec<_> = r.steps.iter().map(Step::name).collect();
        assert_eq!(
            names,
            ["h", "g[0,0]", "g[0,1]", "g[1,0]", "g[1,1]", "p", "r"]
        );
        let Step::Cut {
            tools, tool: None, ..
        } = &r.steps[6]
        else {
            panic!("not a many-tool cut");
        };
        assert_eq!(tools, &["g[0,0]", "g[0,1]", "g[1,0]", "g[1,1]"]);
        let params = BTreeMap::from([("d".to_string(), 3.0)]);
        let Step::Transform {
            translate: Some(t), ..
        } = &r.steps[4]
        else {
            panic!("not a transform");
        };
        let at: Vec<f64> = t.iter().map(|n| n.eval(&params).unwrap()).collect();
        assert_eq!(at, [3.0, 5.0, 0.0]);
    }

    #[test]
    fn a_malformed_pattern_names_its_step() {
        let mut raw: serde_json::Value = serde_json::from_str(
            r#"{"steps": [{"name": "g", "op": "pattern", "of": "h", "step": [1,0,0], "count": 0}]}"#,
        )
        .unwrap();
        let (step, why) = expand_patterns(&mut raw).unwrap_err();
        assert_eq!(step, "g");
        assert!(why.contains("count"), "{why}");
    }

    #[test]
    fn a_recipe_names_only_the_precision_fields_it_changes() {
        let text = r#"{
            "steps": [], "result": "x",
            "precision": {"default_tolerance": 1e-6}
        }"#;
        let r: Recipe = serde_json::from_str(text).unwrap();
        let p = r.precision.precision();
        assert_eq!(p.default_tolerance, 1e-6);
        assert_eq!(p.min_tolerance, Precision::DEFAULT.min_tolerance);
        assert_eq!(p.check_samples, Precision::DEFAULT.check_samples);
        assert!(p.is_consistent());
        // And it is outside the hash: the oracle never reads it.
        let with: serde_json::Value = serde_json::from_str(text).unwrap();
        let without: serde_json::Value =
            serde_json::from_str(r#"{"steps": [], "result": "x"}"#).unwrap();
        assert_eq!(recipe_hash(&with).unwrap(), recipe_hash(&without).unwrap());
    }

    #[test]
    fn a_split_step_reads_its_plane_and_side() {
        let text = r#"{"steps": [
            {"op": "box", "name": "b", "min": [0, 0, 0], "max": [1, 1, 1]},
            {"op": "split", "name": "s", "of": "b", "side": "side",
             "plane": {"origin": [0, 0, 0.5], "normal": [0, 0, 1]}}
        ], "result": "s", "params": {"side": 1}, "variants": {"negative": {"side": -1}}}"#;
        let r: Recipe = serde_json::from_str(text).unwrap();
        assert_eq!(r.variant_names(), ["default", "negative"]);
        let Step::Split {
            name,
            of,
            plane,
            side,
        } = &r.steps[1]
        else {
            panic!("not a split: {:?}", r.steps[1]);
        };
        assert_eq!((name.as_str(), of.as_str()), ("s", "b"));
        assert!(plane.x.is_none() && side.is_some());
        assert_eq!(r.steps[1].name(), "s");
    }

    #[test]
    fn hash_ignores_analytic_and_description() {
        let a: serde_json::Value = serde_json::from_str(
            r#"{"steps": [], "result": "x", "analytic": {"volume": 1}, "description": "a"}"#,
        )
        .unwrap();
        let b: serde_json::Value = serde_json::from_str(
            r#"{"description": "b", "result": "x", "steps": [], "analytic": {"volume": 2}}"#,
        )
        .unwrap();
        let c: serde_json::Value =
            serde_json::from_str(r#"{"steps": [1], "result": "x"}"#).unwrap();
        assert_eq!(recipe_hash(&a).unwrap(), recipe_hash(&b).unwrap());
        assert_ne!(recipe_hash(&a).unwrap(), recipe_hash(&c).unwrap());
        assert_eq!(recipe_hash(&a).unwrap().len(), 64);
    }

    #[test]
    fn hash_matches_the_oracle_on_a_known_input() {
        // sha256 of {"params":null,"probes":null,"result":"x","steps":[],"variants":null},
        // the canonical text the oracle's canonical_json produces.
        let v: serde_json::Value = serde_json::from_str(r#"{"steps": [], "result": "x"}"#).unwrap();
        let text = r#"{"params":null,"probes":null,"result":"x","steps":[],"variants":null}"#;
        let expected = Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        assert_eq!(recipe_hash(&v).unwrap(), expected);
    }

    /// serde_json writes a float down to 1e-5 with a decimal point and
    /// below it with an exponent, and a positive exponent with its sign;
    /// the oracle's `canonical_json` follows those rules, where Python's
    /// `repr` switches below 1e-4.
    #[test]
    fn floats_are_hashed_as_serde_json_writes_them() {
        let near = |x: f64| serde_json::Value::from(x).to_string();
        assert_eq!(near(5.166967270501008e-5), "0.00005166967270501008");
        assert_eq!(near(-1.5e-5), "-0.000015");
        assert_eq!(near(1e-6), "1e-6");
        assert_eq!(near(1e16), "1e+16");
        assert_eq!(near(1e-4), "0.0001");
    }

    #[test]
    fn an_unknown_kind_is_an_error_as_it_is_in_python() {
        let v: serde_json::Value =
            serde_json::from_str(r#"{"kind": "wire", "steps": [], "result": "x"}"#).unwrap();
        assert_eq!(kind_of_raw(&v), Err("wire".to_string()));
        assert_eq!(recipe_hash(&v), Err("wire".to_string()));
    }
}
