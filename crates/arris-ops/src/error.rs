//! The typed errors of the operations (`docs/ARCHITECTURE.md` §Errors):
//! every variant names the entities involved.

use arris_check::{ClassifyError, LumpError, Report};
use arris_geom::{GeomError, GeomKind, LoftError, PathError, ProfileError};
use arris_math::{FrameError, Interrupted};
use arris_topo::builder::{BuildError, EdgeRef, FaceRef, VertexRef};
use arris_topo::{AnyId, Body, EdgeId, FaceId, NotFound, Shape};

/// A slot of the builder handed to [`build`](fn@crate::build), named in
/// its refusals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BuildSlot {
    /// A vertex slot.
    Vertex(VertexRef),
    /// An edge slot.
    Edge(EdgeRef),
    /// A face slot.
    Face(FaceRef),
    /// A shell, by the index its faces carry.
    Shell(usize),
}

impl core::fmt::Display for BuildSlot {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BuildSlot::Vertex(v) => write!(f, "{v}"),
            BuildSlot::Edge(e) => write!(f, "{e}"),
            BuildSlot::Face(x) => write!(f, "{x}"),
            BuildSlot::Shell(i) => write!(f, "shell {i}"),
        }
    }
}

/// Why [`build`](fn@crate::build) refused the consumer's topology as a
/// solid: the input's fault, not the kernel's, so none is
/// [`OpError::Internal`].
#[derive(Debug, Clone, PartialEq)]
pub enum Rejection {
    /// [`Builder::finish`](arris_topo::builder::Builder::finish) refused
    /// it: a loop with no uses, a missing pcurve, an edge not used exactly
    /// twice.
    Builder(Box<BuildError>),
    /// The slot is an entity already in the model, taken whole by a
    /// `Keep` spec of
    /// [`Builder::assemble`](arris_topo::builder::Builder::assemble):
    /// `build` makes a body from nothing, and a kept entity is another
    /// body's.
    Kept(BuildSlot),
    /// The finished body fails the checker at `Level::Full`.
    Checker(Box<Report>),
}

impl core::fmt::Display for Rejection {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Rejection::Builder(e) => write!(f, "the builder refused it: {e}"),
            Rejection::Kept(slot) => write!(f, "{slot} is an entity already in the model"),
            Rejection::Checker(report) => write!(f, "it fails the checker:\n{report}"),
        }
    }
}

/// Why a requested result has no valid representation, grouped by the
/// operation that raises it. [`Reason::name`] is the stable name of the
/// leaf reason — the one a histogram or a census counts a refusal under —
/// whatever the grouping; `Display` is each leaf's own message.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reason {
    /// An operand or a parameter no operation can use: the reasons more than one operation raises.
    Input(InputReason),
    /// A revolve, an extrude or a sweep refused its profile, axis, angle,
    /// direction or path.
    Sweep(SweepReason),
    /// A fuse, cut or common whose result a manifold solid cannot hold.
    Boolean(BooleanReason),
    /// A fillet or a chamfer refused an edge, a chain or a corner.
    Blend(BlendReason),
    /// An offset of faces refused its faces, or a move that would change
    /// the body's topology.
    Offset(OffsetReason),
    /// A shell refused its openings; what the offset of its walls refuses
    /// is the offset's reason.
    Shell(ShellReason),
    /// A query refused the shape or the point it was handed.
    Query(QueryReason),
    /// A split by a plane refused its body and plane.
    Split(SplitReason),
}

impl Reason {
    /// The leaf reason's name — `"BlendTooLarge"`, `"NonFinite"` — without
    /// its group, its entities or its numbers: stable across regroupings,
    /// so a refusal histogram keys on it.
    ///
    /// ```
    /// use arris_ops::{BlendReason, Reason};
    ///
    /// assert_eq!(Reason::Blend(BlendReason::TooLarge).name(), "BlendTooLarge");
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            Reason::Input(reason) => reason.name(),
            Reason::Sweep(reason) => reason.name(),
            Reason::Boolean(reason) => reason.name(),
            Reason::Blend(reason) => reason.name(),
            Reason::Offset(reason) => reason.name(),
            Reason::Shell(reason) => reason.name(),
            Reason::Query(reason) => reason.name(),
            Reason::Split(reason) => reason.name(),
        }
    }
}

impl core::fmt::Display for Reason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Reason::Input(reason) => reason.fmt(f),
            Reason::Sweep(reason) => reason.fmt(f),
            Reason::Boolean(reason) => reason.fmt(f),
            Reason::Blend(reason) => reason.fmt(f),
            Reason::Offset(reason) => reason.fmt(f),
            Reason::Shell(reason) => reason.fmt(f),
            Reason::Query(reason) => reason.fmt(f),
            Reason::Split(reason) => reason.fmt(f),
        }
    }
}

/// An operand or a parameter no operation can use: the reasons more than one operation raises.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputReason {
    /// A parameter is NaN or infinite.
    NonFinite {
        /// Which parameter.
        what: &'static str,
    },
    /// A length or a measure that must be positive is not: a radius, a
    /// height, an extent of a box whose `min` is not below its `max`, the
    /// volume a body's faces enclose.
    NotPositive {
        /// Which length.
        what: &'static str,
        /// What was given.
        value: f64,
    },
    /// The result has no thickness: a common of flush bodies, a sweep of
    /// zero length.
    ZeroThickness,
    /// A result shell or lump would touch itself at a shared edge or
    /// vertex (ADR-0090), or an edge contact has ambiguous radial order.
    /// Also raised when a full revolve's profile touches the axis at a
    /// vertex with no segment along it. The error names the contact's
    /// source entities. For a revolve it names no entities.
    NonManifold,
    /// The operation needs an enclosed volume and the body is not a solid:
    /// a sheet, a wire, a general body.
    NotSolid,
    /// Uniform scale would overflow, collapse a feature, or leave a trim
    /// that cannot be represented at the model's precision.
    UnrepresentableScale,
}

impl InputReason {
    /// The leaf reason's name: the name it had before the reasons were
    /// grouped, without its fields.
    pub fn name(&self) -> &'static str {
        match self {
            InputReason::NonFinite { .. } => "NonFinite",
            InputReason::NotPositive { .. } => "NotPositive",
            InputReason::ZeroThickness => "ZeroThickness",
            InputReason::NonManifold => "NonManifold",
            InputReason::NotSolid => "NotSolid",
            InputReason::UnrepresentableScale => "UnrepresentableScale",
        }
    }
}

impl core::fmt::Display for InputReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            InputReason::NonFinite { what } => write!(f, "{what} is not finite"),
            InputReason::NotPositive { what, value } => {
                write!(f, "{what} must be positive, not {value}")
            }
            InputReason::ZeroThickness => f.write_str("the result has no thickness"),
            InputReason::NonManifold => f.write_str(
                "a result shell or lump would touch itself, or the contact cannot be split into manifold shells",
            ),
            InputReason::NotSolid => f.write_str("the body is not a solid"),
            InputReason::UnrepresentableScale => {
                f.write_str("the scaled image cannot be represented at the model's precision")
            }
        }
    }
}

/// A revolve or an extrude refused its profile, axis, angle or direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SweepReason {
    /// A revolve profile crosses its axis: it has points on both sides of
    /// the axis line in its plane beyond the tolerance, or an arc would
    /// leave the supported outer sheet and its terminal poles.
    ProfileCrossesAxis,
    /// A revolve axis does not lie in the profile's plane within the
    /// tolerances: its direction is off the plane by more than the angular
    /// tolerance, or its origin is off it by more than the linear one.
    AxisNotInProfilePlane,
    /// A revolve angle is above a full turn, by more than the angular
    /// tolerance.
    AngleAboveTurn,
    /// The first arc that touches the revolve axis inside its range
    /// (ADR-0092), in the consumer's input order.
    ArcTouchesAxis {
        /// The loop: `0` the outer, the holes from `1`.
        loop_index: usize,
        /// The segment of that loop, as the consumer wrote it.
        segment: usize,
    },
    /// A revolve profile has an elliptic segment or a full-ellipse loop
    /// (ADR-0014): the surface it would sweep — a spheroid, an elliptic
    /// torus — has no variant in the data model, and the meridian
    /// intersections it would need have no arm. The reason names the
    /// first such segment in the consumer's own order, `0` the outer
    /// loop and `0` an ellipse loop's one segment. Radii that agree
    /// within the linear tolerance are a circle edge and revolve.
    EllipticRevolve {
        /// The loop: `0` the outer, the holes from `1`.
        loop_index: usize,
        /// The segment of that loop, as the consumer wrote it.
        segment: usize,
    },
    /// A sweep profile's plane holds the path's start tangent within the
    /// angular tolerance: the profile would be carried along its own
    /// plane and sweep no volume.
    ProfileAlongPath,
    /// A sweep profile folds on a curved span: its outer loop's farthest
    /// reach along the path's curvature normal is within the linear
    /// tolerance of the radius of curvature, so the face it sweeps has a
    /// vanishing speed along the path there. `span` is the path segment
    /// and `at` the arc length from the path's start where the test found
    /// it.
    SweepFolds {
        /// The path segment, as the consumer wrote it.
        span: usize,
        /// The arc length from the path's start.
        at: f64,
    },
    /// A closed path's rotation-minimising frame comes back turned by
    /// `angle` radians, above the angular tolerance: the sweep's last
    /// section would not meet its first. A fixed binormal law closes by
    /// construction.
    FrameDoesNotClose {
        /// The holonomy's absolute value, in radians.
        angle: f64,
    },
}

impl SweepReason {
    /// The leaf reason's name: the name it had before the reasons were
    /// grouped, without its fields.
    pub fn name(&self) -> &'static str {
        match self {
            SweepReason::ProfileCrossesAxis => "ProfileCrossesAxis",
            SweepReason::AxisNotInProfilePlane => "AxisNotInProfilePlane",
            SweepReason::AngleAboveTurn => "AngleAboveTurn",
            SweepReason::ArcTouchesAxis { .. } => "ArcTouchesAxis",
            SweepReason::EllipticRevolve { .. } => "EllipticRevolve",
            SweepReason::ProfileAlongPath => "ProfileAlongPath",
            SweepReason::SweepFolds { .. } => "SweepFolds",
            SweepReason::FrameDoesNotClose { .. } => "FrameDoesNotClose",
        }
    }
}

impl core::fmt::Display for SweepReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SweepReason::ProfileCrossesAxis => f.write_str("the profile crosses the revolve axis"),
            SweepReason::AxisNotInProfilePlane => {
                f.write_str("the revolve axis does not lie in the profile's plane")
            }
            SweepReason::AngleAboveTurn => f.write_str("the revolve angle is above a full turn"),
            SweepReason::ArcTouchesAxis {
                loop_index,
                segment,
            } => write!(
                f,
                "loop {loop_index}, segment {segment} touches the revolve axis inside its range"
            ),
            SweepReason::EllipticRevolve {
                loop_index,
                segment,
            } => write!(
                f,
                "loop {loop_index}, segment {segment} is elliptic, which a revolve does not sweep"
            ),
            SweepReason::ProfileAlongPath => {
                f.write_str("the profile's plane holds the path's start tangent")
            }
            SweepReason::SweepFolds { span, at } => write!(
                f,
                "the profile folds on span {span}, at arc length {at}: it reaches the radius of curvature"
            ),
            SweepReason::FrameDoesNotClose { angle } => write!(
                f,
                "the closed path's frame comes back turned by {angle} radians"
            ),
        }
    }
}

/// A fuse, cut or common whose result a manifold solid cannot hold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BooleanReason {
    /// A boolean selected no material: a `common` of disjoint operands,
    /// a target swallowed by its tool.
    Empty,
    /// Two faces of *one lump* would touch along a curve interior to both
    /// or at an isolated point away from shared topology, as with a
    /// cavity tangent to an outer wall or a join that leaves an operand's
    /// contact exposed. Also used when a section curve
    /// is tangent to a loop edge at a vertex, or the surviving pieces
    /// of a curve contact cannot be separated by lump. This includes a
    /// bounded tangent ruling whose two material sectors reconnect in
    /// one cut lump. Contacts between distinct lumps can build
    /// (ADR-0088, ADR-0089, ADR-0101).
    TangentContact,
    /// A section curve passes a face's singular point — a cone's apex, a
    /// sphere's pole — without running through it, nearer than the face's
    /// (u, v) can carry: its pcurve turns through up to half a turn of
    /// `u` over a stretch as long as the miss, which the face's polygons
    /// do not resolve at their finest, and by an apex the curve itself
    /// doubles back within a tolerance (ADR-0021). Through the point is
    /// built, and so is clear of it; the error's entities are the face,
    /// the other face of the pair and the singular vertex.
    BesideSingularity,
    /// A boolean over several tools was given none, or a fuse of several
    /// bodies fewer than two: there is nothing to combine. The error's
    /// entities are the target, or the one body.
    NoTools,
    /// One body is an operand of a boolean twice — a tool listed twice, or
    /// the target among its tools — so its faces would be cut by
    /// themselves. The error's entity is the body.
    RepeatedOperand,
}

impl BooleanReason {
    /// The leaf reason's name: the name it had before the reasons were
    /// grouped, without its fields.
    pub fn name(&self) -> &'static str {
        match self {
            BooleanReason::Empty => "Empty",
            BooleanReason::TangentContact => "TangentContact",
            BooleanReason::BesideSingularity => "BesideSingularity",
            BooleanReason::NoTools => "NoTools",
            BooleanReason::RepeatedOperand => "RepeatedOperand",
        }
    }
}

impl core::fmt::Display for BooleanReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BooleanReason::Empty => f.write_str("the result has no material"),
            BooleanReason::TangentContact => {
                f.write_str("two faces of one lump of the result meet at a tangent contact")
            }
            BooleanReason::BesideSingularity => f.write_str(
                "a section passes a face's apex or pole without running through it, nearer than the face's (u, v) resolves",
            ),
            BooleanReason::NoTools => {
                f.write_str("the boolean has no tool, or fewer than two bodies, to combine")
            }
            BooleanReason::RepeatedOperand => {
                f.write_str("a body is an operand of the boolean twice")
            }
        }
    }
}

/// A fillet or a chamfer refused an edge, a chain or a corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlendReason {
    /// A blend was asked for no edges at all; the error's entity is the
    /// body.
    NoEdges,
    /// An edge is listed twice in one blend call; the error's entity is
    /// the edge.
    RepeatedEdge,
    /// An edge id resolves in the model but is not an edge of the body a
    /// blend was asked to blend; the error's entities are the edge and
    /// the body.
    EdgeNotInBody,
    /// A blend does not fit its faces: a contact curve or an end arc
    /// leaves the face it lies on through an edge that is not one of the
    /// corner's own, a trim point misses its corner edge or leaves no
    /// length of it (ADR-0007); or two blends' contacts on one face cross or
    /// swap order, as two rims blended on a face too narrow for both. The
    /// error's entities are the blended edge and the face or edge the
    /// blend runs out of, or both edges and the face.
    /// When a split cap's contact or end section fails its geometric bounds,
    /// the error names one selected edge, the split vertex and the affected
    /// face (ADR-0132).
    TooLarge,
    /// The blended edge's two faces meet at a tangent dihedral — the arc
    /// and the line of a slot's wall, a blend face and its neighbour — so
    /// there is no corner to roll a ball into; or the edge ends at a
    /// vertex where a corner edge's faces are tangent — a blend's contact
    /// line, where a second blend reaches a first one's end — so the blend
    /// would run on along a chain, at a vertex the chain walk does not take. The
    /// error's entities are the edge and its two faces, or at an end the
    /// edge, the tangent corner edge and the vertex.
    TangentChain,
    /// A corner the closed forms do not cover (ADR-0007): a vertex of
    /// other than three edges; a miter whose two blends' far contacts miss
    /// each other on its third edge; or three blended edges at a vertex
    /// whose faces are not all planes, whose blends are not all convex or
    /// all concave, or — three fillets — none of whose faces is square to
    /// the other two. The error's entities are the blended edges and the
    /// vertex.
    VertexBlend,
}

impl BlendReason {
    /// The leaf reason's name: the name it had before the reasons were
    /// grouped, without its fields.
    pub fn name(&self) -> &'static str {
        match self {
            BlendReason::NoEdges => "NoEdges",
            BlendReason::RepeatedEdge => "RepeatedEdge",
            BlendReason::EdgeNotInBody => "EdgeNotInBody",
            BlendReason::TooLarge => "BlendTooLarge",
            BlendReason::TangentChain => "TangentChain",
            BlendReason::VertexBlend => "VertexBlend",
        }
    }
}

impl core::fmt::Display for BlendReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BlendReason::NoEdges => f.write_str("no edges were given to blend"),
            BlendReason::RepeatedEdge => f.write_str("an edge is listed twice"),
            BlendReason::EdgeNotInBody => f.write_str("the edge is not an edge of the body"),
            BlendReason::TooLarge => f.write_str(
                "the blend does not fit its faces: it leaves its face through an edge that is not the corner's own, a trim misses or consumes a corner edge, or two blends' contacts on one face cross or swap order",
            ),
            BlendReason::TangentChain => f.write_str(
                "the edge's faces meet at a tangent dihedral, which has no corner to blend",
            ),
            BlendReason::VertexBlend => f.write_str(
                "the corner at the edge's end is one the blend's closed forms do not cover",
            ),
        }
    }
}

/// An offset of faces refused its faces, or a move that would change the
/// body's topology (ADR-0048 §3): the result keeps every vertex, edge and
/// face of the body, or the offset is not made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OffsetReason {
    /// An offset was asked for no faces at all; the error's entity is the
    /// body.
    NoFaces,
    /// A face is listed twice in one offset call; the error's entity is
    /// the face.
    RepeatedFace,
    /// A face id resolves in the model but is not a face of the body the
    /// offset was asked to move; the error's entities are the face and
    /// the body.
    FaceNotInBody,
    /// The move would make an edge or a face vanish or reverse: an edge
    /// whose ends meet or cross, a face whose loop turns inside out. The
    /// error's entity is that edge or face.
    Vanishes,
    /// The faces around a vertex no longer meet in one point once moved —
    /// a vertex of four or more faces, a pyramid's apex with one side
    /// pushed — so the vertex would split into an edge. The error's
    /// entity is the vertex.
    VertexSplits,
    /// A face the offset moves, or must move with it, lies on a surface
    /// with no exact offset of its own kind: an elliptic cylinder (the
    /// parallel curve of an ellipse is no ellipse) or a free-form surface.
    /// The error's entity is the face.
    NoExactOffset,
    /// The offset removes a moved face's radius, carries a cone to its
    /// axis, or moves a torus face with a pole or off its regular band.
    /// The error's entity is the face.
    SurfaceCollapses,
    /// A face dragged along by a tangent neighbour no longer meets a face
    /// beside it that stays: its offset has pulled clear of the other's
    /// surface where their edge was. The error's entity is that edge.
    Gap,
    /// The offset is built and its faces run into each other away from
    /// their shared edges — a boss pushed through the body's side, a
    /// pocket floor pulled through the bottom — which the checker's global
    /// level reports and the local construction cannot see. The error's
    /// entities are the faces the report names (the edge, for one that
    /// crosses itself).
    SelfIntersects,
}

impl OffsetReason {
    /// The variant's name, as [`Reason::name`] gives it.
    pub fn name(&self) -> &'static str {
        match self {
            OffsetReason::NoFaces => "NoFaces",
            OffsetReason::RepeatedFace => "RepeatedFace",
            OffsetReason::FaceNotInBody => "FaceNotInBody",
            OffsetReason::Vanishes => "Vanishes",
            OffsetReason::VertexSplits => "VertexSplits",
            OffsetReason::NoExactOffset => "NoExactOffset",
            OffsetReason::SurfaceCollapses => "SurfaceCollapses",
            OffsetReason::Gap => "Gap",
            OffsetReason::SelfIntersects => "SelfIntersects",
        }
    }
}

impl core::fmt::Display for OffsetReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            OffsetReason::NoFaces => f.write_str("no faces were given to offset"),
            OffsetReason::RepeatedFace => f.write_str("a face is listed twice"),
            OffsetReason::FaceNotInBody => f.write_str("the face is not a face of the body"),
            OffsetReason::Vanishes => {
                f.write_str("the offset would make the edge or face vanish or turn inside out")
            }
            OffsetReason::VertexSplits => {
                f.write_str("the faces around the vertex no longer meet in one point once moved")
            }
            OffsetReason::NoExactOffset => {
                f.write_str("the face's surface has no exact offset of its own kind")
            }
            OffsetReason::SurfaceCollapses => {
                f.write_str("the offset drives the face's surface through zero")
            }
            OffsetReason::Gap => f.write_str(
                "a face dragged by a tangent neighbour no longer meets the face beside it that stays",
            ),
            OffsetReason::SelfIntersects => {
                f.write_str("the offset body's faces run into each other")
            }
        }
    }
}

/// A shell refused its openings (ADR-0049 §5). Everything the offset of
/// its walls refuses — a vanishing edge, a split vertex, a collapsing
/// surface, a skin running into the outer faces — is [`Reason::Offset`],
/// naming the entity, since it is the offset's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShellReason {
    /// Every face of the body is an opening, so there is no wall to
    /// thicken; the error's entity is the body.
    NoWalls,
    /// An opening is listed twice; the error's entity is the face.
    RepeatedOpening,
    /// An opening resolves in the model but is not a face of the body the
    /// shell was asked to hollow; the error's entities are the face and
    /// the body.
    OpeningNotInBody,
    /// An opening is tangent to a wall, which the wall's offset would
    /// drag along with it (ADR-0048 §6): an opening stays where it is, so
    /// the two cannot both hold. The error's entity is the opening.
    OpeningDragged,
}

impl ShellReason {
    /// The variant's name, as [`Reason::name`] gives it.
    pub fn name(&self) -> &'static str {
        match self {
            ShellReason::NoWalls => "NoWalls",
            ShellReason::RepeatedOpening => "RepeatedOpening",
            ShellReason::OpeningNotInBody => "OpeningNotInBody",
            ShellReason::OpeningDragged => "OpeningDragged",
        }
    }
}

impl core::fmt::Display for ShellReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ShellReason::NoWalls => f.write_str("every face is an opening, so no wall is left"),
            ShellReason::RepeatedOpening => f.write_str("an opening is listed twice"),
            ShellReason::OpeningNotInBody => f.write_str("the opening is not a face of the body"),
            ShellReason::OpeningDragged => {
                f.write_str("the opening is tangent to a wall whose offset would drag it")
            }
        }
    }
}

/// A query refused the shape or the point it was handed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QueryReason {
    /// A query that projects edges and vertices was handed a face, a
    /// shell or a body; the error's entity is that shape.
    NotProjectable,
    /// A query that needs an edge's 3D curve was handed a degenerate edge,
    /// which has none; the error's entity is the edge.
    DegenerateEdge,
    /// An edge's curve projects onto the plane as a point or a segment —
    /// a line perpendicular to it, a conic whose plane is — which no
    /// `Curve2` over a range represents; the error's entity is the edge.
    ProjectionCollapses,
    /// `face_frame` was asked for a face whose surface is not a plane: a
    /// plane's own frame stands for the whole face, a curved surface's
    /// varies with `(u, v)` and is `frame_at`'s to answer. The error's
    /// entity is the face.
    NotPlanar,
    /// `frame_at` was asked for a `(u, v)` outside the face's own domain
    /// (`arris_check::domain::FaceDomain`); the error's entity is the
    /// face.
    OutOfDomain,
    /// `frame_at` was asked for a `(u, v)` where the surface's
    /// parametrisation is singular — a sphere's pole, a cone's apex —
    /// so `Surface::normal` has none to give; the error's entity is the
    /// face.
    Singular,
    /// `ray_fire` was handed a ray that lies in a face — in a plane face,
    /// or along a cylinder's ruling: every point of it within the face is
    /// a hit, and a pair of boundary hits would be a guess about what the
    /// caller meant (ADR-0053 §4). The error's entity is the face.
    RayInFace,
    /// `ray_fire` was handed a ray whose direction has no length; the
    /// error's entity is the body.
    ZeroDirection,
    /// `distance` was handed a shell, or a body that is not a solid, or an
    /// operand with no point to measure to (ADR-0054); the error's
    /// entities are the operands it refused.
    NotMeasurable,
    /// `tight_bounds` could not certify a tight box within the model's
    /// linear tolerance. The error's entity is the edge or face.
    BoundsUncertified,
}

impl QueryReason {
    /// The leaf reason's name: the name it had before the reasons were
    /// grouped, without its fields.
    pub fn name(&self) -> &'static str {
        match self {
            QueryReason::NotProjectable => "NotProjectable",
            QueryReason::DegenerateEdge => "DegenerateEdge",
            QueryReason::ProjectionCollapses => "ProjectionCollapses",
            QueryReason::NotPlanar => "NotPlanar",
            QueryReason::OutOfDomain => "OutOfDomain",
            QueryReason::Singular => "Singular",
            QueryReason::RayInFace => "RayInFace",
            QueryReason::ZeroDirection => "ZeroDirection",
            QueryReason::NotMeasurable => "NotMeasurable",
            QueryReason::BoundsUncertified => "BoundsUncertified",
        }
    }
}

impl core::fmt::Display for QueryReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            QueryReason::NotProjectable => {
                f.write_str("only an edge or a vertex projects onto a plane")
            }
            QueryReason::DegenerateEdge => {
                f.write_str("the edge is degenerate: it has no 3D curve")
            }
            QueryReason::ProjectionCollapses => {
                f.write_str("the curve projects onto the plane as a point or a segment")
            }
            QueryReason::NotPlanar => f.write_str("the face's surface is not a plane"),
            QueryReason::OutOfDomain => f.write_str("the point is outside the face's own domain"),
            QueryReason::Singular => {
                f.write_str("the surface's parametrisation is singular there: it has no normal")
            }
            QueryReason::RayInFace => f.write_str("the ray lies in the face"),
            QueryReason::ZeroDirection => f.write_str("the ray's direction has no length"),
            QueryReason::NotMeasurable => {
                f.write_str("only a point, a vertex, an edge, a face or a solid has a distance")
            }
            QueryReason::BoundsUncertified => {
                f.write_str("the tight box could not be certified within the model's tolerance")
            }
        }
    }
}

/// A split by a plane refused its body and plane (ADR-0051 §7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SplitReason {
    /// The plane does not cross the body: it misses it, or only touches
    /// it along a face, an edge or a vertex, so one side would be empty.
    /// The error's entity is the body.
    NoCrossing,
}

impl SplitReason {
    /// The variant's name, as [`Reason::name`] gives it.
    pub fn name(&self) -> &'static str {
        match self {
            SplitReason::NoCrossing => "NoCrossing",
        }
    }
}

impl core::fmt::Display for SplitReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SplitReason::NoCrossing => {
                f.write_str("the plane does not cross the body, so one side would be empty")
            }
        }
    }
}

/// A kernel bug an operation caught in its own output or its own
/// sequence, rather than a fault of the input. `Checker` is returned only
/// in release builds with the `paranoid` feature on, a debug build
/// panicking with the same report; every other fault is returned in any
/// build.
#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    /// The checker rejected the operation's output.
    Checker(Box<Report>),
    /// The builder refused a step of the operation's fixed sequence.
    Builder(Box<BuildError>),
    /// A frame the operation placed could not be built from inputs it had
    /// already validated.
    Frame(FrameError),
    /// A point the operation had to classify against a body could not be:
    /// every ray direction grazed it, a surface has no closed form
    /// against a ray, or an id did not resolve (`arris_check::classify`).
    Classify(ClassifyError),
    /// A geometry query on inputs the operation had already validated
    /// failed for a reason other than a missing closed form: a
    /// projection with no unique answer, a degenerate operand, a pcurve
    /// fit that would not converge.
    Geometry(GeomError),
    /// A section edge of a face pair crosses a seam of `face` inside
    /// itself. The seam's own hit on `other` is the pave that should
    /// have split it there (ADR-0004), so the two decisions disagreed.
    Seam {
        /// The face whose seam is crossed.
        face: FaceId,
        /// The other face of the pair.
        other: FaceId,
    },
    /// The (u, v) arrangement of a face's loops and section edges is not
    /// the planar subdivision the pave model promised (ADR-0004): see
    /// [`SplitFault`].
    Split(SplitFault),
    /// A piece of `edge`, of one face of a coincident pair, lies along
    /// the boundary of `face`, the other, on the same curve as one of
    /// its edges, but matches no piece of that edge between its paves:
    /// the two edges were paved differently by the vertices they share
    /// (ADR-0004).
    CommonBlock {
        /// The edge whose piece has no match.
        edge: EdgeId,
        /// The face whose boundary it lies along.
        face: FaceId,
    },
    /// The shells of a result could not be ordered into lumps
    /// (`arris_check::lumps`, ADR-0006): the pieces an operation kept,
    /// which share no edge and no vertex between shells, did not nest, or
    /// their nesting could not be decided.
    Lumps(LumpError),
    /// An invariant the operation's own fixed sequence should have kept
    /// broke: an internal lookup by index or key, never a model id, found
    /// nothing. Never a property of the input.
    Invariant {
        /// What was missing.
        what: &'static str,
    },
    /// A sweep's fixed sequence did not make an entity for `segment` that
    /// its own later step needed: a kernel bug, never a property of the
    /// validated sketch.
    Unmade {
        /// The profile segment.
        segment: usize,
    },
    /// A surface has no normal at the point on `face` an operation needed
    /// one at: every partial derivative it tried was degenerate there,
    /// which the checker's own tolerances should have ruled out.
    NoNormal {
        /// The face.
        face: FaceId,
    },
    /// A profile edge's curve is not one of the kinds `Profile::edges`
    /// makes: a kernel bug in the fixed sequence, never a property of the
    /// validated sketch.
    ProfileCurve(GeomError),
}

/// How the arrangement a boolean splits a face by failed to be a planar
/// subdivision. Each is a disagreement between the pave model and the
/// face's own (u, v): a kernel bug, never a property of the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitFault {
    /// A pave lies within the tolerance of an end of `edge` without
    /// being at its vertex, so the piece between them has no length.
    EmptySubEdge {
        /// The edge.
        edge: EdgeId,
    },
    /// A node of `face`'s arrangement has a single half-edge: a section
    /// edge ends inside the face without meeting anything.
    Dangling {
        /// The face.
        face: FaceId,
    },
    /// The walk from a half-edge of `face` re-entered a half-edge
    /// already walked before closing its cycle, or a cycle turned by
    /// something other than one full turn: two edges cross without a
    /// vertex there.
    Turn {
        /// The face.
        face: FaceId,
    },
    /// A clockwise cycle of `face` — a hole — lies inside no region.
    Hole {
        /// The face.
        face: FaceId,
    },
    /// A region of `face` holds no point at the clearance its polygons
    /// need: a sliver thinner than its own chord deviation.
    NoInterior {
        /// The face.
        face: FaceId,
    },
}

impl core::fmt::Display for SplitFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SplitFault::EmptySubEdge { edge } => {
                write!(f, "a pave on {edge} is at its end without being its vertex")
            }
            SplitFault::Dangling { face } => {
                write!(
                    f,
                    "a section edge of {face} ends at a node nothing else reaches"
                )
            }
            SplitFault::Turn { face } => {
                write!(f, "a cycle of {face}'s arrangement does not turn once")
            }
            SplitFault::Hole { face } => write!(f, "a hole of {face} lies inside no region"),
            SplitFault::NoInterior { face } => {
                write!(
                    f,
                    "a piece of {face} holds no interior point at its clearance"
                )
            }
        }
    }
}

impl core::fmt::Display for Fault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Fault::Checker(report) => write!(f, "the output fails the checker:\n{report}"),
            Fault::Builder(e) => write!(f, "the builder refused: {e}"),
            Fault::Frame(e) => write!(f, "a frame could not be placed: {e}"),
            Fault::Classify(e) => write!(f, "a point could not be classified: {e}"),
            Fault::Geometry(e) => write!(f, "a geometry query failed: {e}"),
            Fault::Seam { face, other } => write!(
                f,
                "a section edge of {face} and {other} crosses a seam of {face} without a pave there"
            ),
            Fault::Split(e) => write!(f, "the face arrangement is not a subdivision: {e}"),
            Fault::CommonBlock { edge, face } => write!(
                f,
                "a piece of {edge} lies along the boundary of {face} but matches no piece of it"
            ),
            Fault::Lumps(e) => write!(f, "the result's shells are not lumps: {e}"),
            Fault::Invariant { what } => write!(f, "{what} was not found"),
            Fault::Unmade { segment } => {
                write!(f, "segment {segment} was not made")
            }
            Fault::NoNormal { face } => write!(f, "{face} has no normal there"),
            Fault::ProfileCurve(e) => write!(f, "a profile edge's curve is invalid: {e}"),
        }
    }
}

/// Why an operation failed. Every variant names what it is about, so the
/// message a consumer shows says *which* face pair, *which* parameter,
/// not "boolean failed"; the model is as it was before the call.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum OpError {
    /// An input body fails the checker (checked in debug builds before the
    /// operation starts, and in release with the `paranoid` feature).
    #[error("{body} fails the checker:\n{report}")]
    InvalidInput {
        /// The body.
        body: Body,
        /// What it fails.
        report: Box<Report>,
    },
    /// The exhaustive dispatch reached a surface or curve pair the kernel
    /// has no formula for yet.
    #[error("no closed form for {} ({}) against {} ({})", .a.1, .a.0, .b.1, .b.0)]
    Unsupported {
        /// The first kind and entity.
        a: (GeomKind, Shape),
        /// The second.
        b: (GeomKind, Shape),
    },
    /// The requested result has no valid representation: a parameter that
    /// makes no geometry, a zero-thickness intersection, a profile
    /// crossing its revolve axis. Never a silently empty body.
    #[error("degenerate result: {reason}{}", entities_suffix(.entities))]
    Degenerate {
        /// The entities involved; none for a primitive, which has no
        /// input.
        entities: Vec<Shape>,
        /// Why.
        reason: Reason,
    },
    /// The profile of a sweep is not a valid sketch: `Profile::edges`
    /// refused it, naming the loop and segment. An invalid profile has no
    /// entities to name, so it is neither `InvalidInput` nor `Degenerate`.
    #[error("the profile is not valid: {0}")]
    Profile(ProfileError),
    /// The path of a sweep is not one: `Path::frames` refused it, naming
    /// the segment — a gap, a corner, a degenerate segment, a fixed
    /// binormal along the tangent. Like an invalid profile it has no
    /// entities to name.
    #[error("the path is not valid: {0}")]
    Path(PathError),
    /// The sections of a loft cannot be matched: too few, unequal loop
    /// counts, an invalid section, a section equal to the one before it
    /// ([`LoftError`], naming the section). Like an invalid profile it has
    /// no entities to name.
    #[error("the loft sections are not valid: {0}")]
    Loft(LoftError),
    /// The result would need an entity tolerance above
    /// `Precision::max_tolerance`.
    #[error("{entity} would need tolerance {wanted}, above the model's maximum")]
    Tolerance {
        /// The entity.
        entity: Shape,
        /// The tolerance it wanted.
        wanted: f64,
    },
    /// An id does not resolve in this model: the wrong model, or
    /// compacted away. Names the id that failed to resolve itself, not an
    /// entity that holds it.
    #[error("{0} does not resolve in this model")]
    NotFound(AnyId),
    /// A kernel bug, caught: see [`Fault`].
    #[error("kernel bug: {0}")]
    Internal(Fault),
    /// [`build`](crate::build) was handed a live slot its keys name no
    /// key for: the record would have an output with no origin.
    #[error("{slot} has no key")]
    Unkeyed {
        /// The slot.
        slot: BuildSlot,
    },
    /// [`build`](crate::build) refused the consumer's topology as a
    /// solid: see [`Rejection`].
    #[error("the consumer's body is refused: {0}")]
    Rejected(Rejection),
    /// The caller stopped the operation, by its poll or its budget of
    /// steps (ADR-0030). Not a refusal of the input: the model is as it
    /// was before the call, ids included, and the same call with a
    /// larger budget or a poll that stays `false` can succeed.
    #[error("{0}")]
    Interrupted(Interrupted),
}

impl From<Interrupted> for OpError {
    fn from(stop: Interrupted) -> Self {
        OpError::Interrupted(stop)
    }
}

/// A geometry error the operation has no name for as its own: a stop is
/// the caller's [`OpError::Interrupted`], anything else a kernel fault.
pub(crate) fn fault_of(e: GeomError) -> OpError {
    match e {
        GeomError::Interrupted(stop) => OpError::Interrupted(stop),
        other => OpError::Internal(Fault::Geometry(other)),
    }
}

fn entities_suffix(entities: &[Shape]) -> String {
    if entities.is_empty() {
        String::new()
    } else {
        let names: Vec<String> = entities.iter().map(|s| s.to_string()).collect();
        format!(" ({})", names.join(", "))
    }
}

impl From<ProfileError> for OpError {
    fn from(e: ProfileError) -> Self {
        OpError::Profile(e)
    }
}

/// A path the caller stopped while its frames were being built is
/// [`OpError::Interrupted`]; any other refusal names the path.
impl From<PathError> for OpError {
    fn from(e: PathError) -> Self {
        match e {
            PathError::Interrupted(stop) => OpError::Interrupted(stop),
            e => OpError::Path(e),
        }
    }
}

impl From<LoftError> for OpError {
    fn from(e: LoftError) -> Self {
        OpError::Loft(e)
    }
}

impl From<BuildError> for OpError {
    fn from(e: BuildError) -> Self {
        OpError::Internal(Fault::Builder(Box::new(e)))
    }
}

impl From<FrameError> for OpError {
    fn from(e: FrameError) -> Self {
        OpError::Internal(Fault::Frame(e))
    }
}

impl From<NotFound> for OpError {
    fn from(e: NotFound) -> Self {
        OpError::NotFound(e.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every leaf reason prints the message it printed before the reasons
    /// were grouped, and names itself as it was named: the Python binding's
    /// `reason` text and every refusal histogram depend on both.
    #[test]
    fn every_leaf_reason_keeps_its_message_and_its_name() {
        let leaves: Vec<(Reason, &str, &str)> = vec![
            (
                Reason::Input(InputReason::NonFinite { what: "radius" }),
                "NonFinite",
                "radius is not finite",
            ),
            (
                Reason::Input(InputReason::NotPositive {
                    what: "radius",
                    value: 0.0,
                }),
                "NotPositive",
                "radius must be positive, not 0",
            ),
            (
                Reason::Sweep(SweepReason::EllipticRevolve {
                    loop_index: 1,
                    segment: 2,
                }),
                "EllipticRevolve",
                "loop 1, segment 2 is elliptic, which a revolve does not sweep",
            ),
            (
                Reason::Input(InputReason::ZeroThickness),
                "ZeroThickness",
                "the result has no thickness",
            ),
            (
                Reason::Input(InputReason::NonManifold),
                "NonManifold",
                "a result shell or lump would touch itself, or the contact cannot be split into manifold shells",
            ),
            (
                Reason::Input(InputReason::NotSolid),
                "NotSolid",
                "the body is not a solid",
            ),
            (
                Reason::Sweep(SweepReason::ProfileCrossesAxis),
                "ProfileCrossesAxis",
                "the profile crosses the revolve axis",
            ),
            (
                Reason::Sweep(SweepReason::AxisNotInProfilePlane),
                "AxisNotInProfilePlane",
                "the revolve axis does not lie in the profile's plane",
            ),
            (
                Reason::Sweep(SweepReason::AngleAboveTurn),
                "AngleAboveTurn",
                "the revolve angle is above a full turn",
            ),
            (
                Reason::Sweep(SweepReason::ArcTouchesAxis {
                    loop_index: 1,
                    segment: 2,
                }),
                "ArcTouchesAxis",
                "loop 1, segment 2 touches the revolve axis inside its range",
            ),
            (
                Reason::Boolean(BooleanReason::Empty),
                "Empty",
                "the result has no material",
            ),
            (
                Reason::Boolean(BooleanReason::TangentContact),
                "TangentContact",
                "two faces of one lump of the result meet at a tangent contact",
            ),
            (
                Reason::Boolean(BooleanReason::BesideSingularity),
                "BesideSingularity",
                "a section passes a face's apex or pole without running through it, nearer than the face's (u, v) resolves",
            ),
            (
                Reason::Boolean(BooleanReason::NoTools),
                "NoTools",
                "the boolean has no tool, or fewer than two bodies, to combine",
            ),
            (
                Reason::Boolean(BooleanReason::RepeatedOperand),
                "RepeatedOperand",
                "a body is an operand of the boolean twice",
            ),
            (
                Reason::Blend(BlendReason::NoEdges),
                "NoEdges",
                "no edges were given to blend",
            ),
            (
                Reason::Blend(BlendReason::RepeatedEdge),
                "RepeatedEdge",
                "an edge is listed twice",
            ),
            (
                Reason::Blend(BlendReason::EdgeNotInBody),
                "EdgeNotInBody",
                "the edge is not an edge of the body",
            ),
            (
                Reason::Blend(BlendReason::TooLarge),
                "BlendTooLarge",
                "the blend does not fit its faces: it leaves its face through an edge that is not the corner's own, a trim misses or consumes a corner edge, or two blends' contacts on one face cross or swap order",
            ),
            (
                Reason::Blend(BlendReason::TangentChain),
                "TangentChain",
                "the edge's faces meet at a tangent dihedral, which has no corner to blend",
            ),
            (
                Reason::Blend(BlendReason::VertexBlend),
                "VertexBlend",
                "the corner at the edge's end is one the blend's closed forms do not cover",
            ),
            (
                Reason::Query(QueryReason::NotProjectable),
                "NotProjectable",
                "only an edge or a vertex projects onto a plane",
            ),
            (
                Reason::Query(QueryReason::DegenerateEdge),
                "DegenerateEdge",
                "the edge is degenerate: it has no 3D curve",
            ),
            (
                Reason::Query(QueryReason::ProjectionCollapses),
                "ProjectionCollapses",
                "the curve projects onto the plane as a point or a segment",
            ),
            (
                Reason::Query(QueryReason::NotPlanar),
                "NotPlanar",
                "the face's surface is not a plane",
            ),
            (
                Reason::Query(QueryReason::OutOfDomain),
                "OutOfDomain",
                "the point is outside the face's own domain",
            ),
            (
                Reason::Query(QueryReason::Singular),
                "Singular",
                "the surface's parametrisation is singular there: it has no normal",
            ),
            (
                Reason::Query(QueryReason::RayInFace),
                "RayInFace",
                "the ray lies in the face",
            ),
            (
                Reason::Query(QueryReason::ZeroDirection),
                "ZeroDirection",
                "the ray's direction has no length",
            ),
            (
                Reason::Query(QueryReason::BoundsUncertified),
                "BoundsUncertified",
                "the tight box could not be certified within the model's tolerance",
            ),
            (
                Reason::Split(SplitReason::NoCrossing),
                "NoCrossing",
                "the plane does not cross the body, so one side would be empty",
            ),
        ];
        assert_eq!(leaves.len(), 31);
        for (reason, name, message) in leaves {
            assert_eq!(reason.name(), name);
            assert_eq!(reason.to_string(), message, "{name}");
        }
    }
}
