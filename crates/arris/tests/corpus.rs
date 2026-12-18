//! The fixture corpus, one test per fixture and every variant of it
//! (`docs/ROADMAP.md` §Fixtures): the recipe built in Arris, the checker
//! at `Full`, counts and genus against the oracle, STEP read back by the
//! oracle, provenance accounting, the dump diffed against `dump.txt`.
//! Every fixture is live.

use arris_debug::corpus::{self, CorpusError};
use arris_debug::fixtures;

#[path = "corpus/benchcad_bore_wall_keyway.rs"]
mod benchcad_bore_wall_keyway;
#[path = "corpus/benchcad_bucket.rs"]
mod benchcad_bucket;
#[path = "corpus/benchcad_dovetail.rs"]
mod benchcad_dovetail;
#[path = "corpus/benchcad_i_beam.rs"]
mod benchcad_i_beam;
#[path = "corpus/benchcad_shaft_collar.rs"]
mod benchcad_shaft_collar;
#[path = "corpus/benchcad_sprocket.rs"]
mod benchcad_sprocket;
#[path = "corpus/box_checker_thin_face_area.rs"]
mod box_checker_thin_face_area;
#[path = "corpus/box_upright.rs"]
mod box_upright;
#[path = "corpus/cad_recode_dangling_section_union.rs"]
mod cad_recode_dangling_section_union;
#[path = "corpus/cad_recode_edge_vertex_contact.rs"]
mod cad_recode_edge_vertex_contact;
#[path = "corpus/cad_recode_sketch_contact_317.rs"]
mod cad_recode_sketch_contact_317;
#[path = "corpus/cad_recode_sketch_contact_366.rs"]
mod cad_recode_sketch_contact_366;
#[path = "corpus/cad_recode_sketch_contact_394.rs"]
mod cad_recode_sketch_contact_394;
#[path = "corpus/cad_recode_sketch_contact_71.rs"]
mod cad_recode_sketch_contact_71;
#[path = "corpus/cylinder_bridge.rs"]
mod cylinder_bridge;
#[path = "corpus/differential_binary_cut.rs"]
mod differential_binary_cut;
#[path = "corpus/explicit_loft.rs"]
mod explicit_loft;
#[path = "corpus/meridian_twin.rs"]
mod meridian_twin;
#[path = "corpus/notched_arc.rs"]
mod notched_arc;
#[path = "corpus/pull_handle_cylinder.rs"]
mod pull_handle_cylinder;
#[path = "corpus/retainer_plate_arc_union.rs"]
mod retainer_plate_arc_union;
#[path = "corpus/shell.rs"]
mod shell;
#[path = "corpus/sketch_left_edge_cut.rs"]
mod sketch_left_edge_cut;
#[path = "corpus/split_side_blend_residual.rs"]
mod split_side_blend_residual;
#[path = "corpus/split_side_chamfer.rs"]
mod split_side_chamfer;
#[path = "corpus/split_side_fillet.rs"]
mod split_side_fillet;
#[path = "corpus/step_hinge_tangency.rs"]
mod step_hinge_tangency;
#[path = "corpus/tangent_bore_column.rs"]
mod tangent_bore_column;
#[path = "corpus/tangent_boss_corner.rs"]
mod tangent_boss_corner;
#[path = "corpus/tangent_boss_end.rs"]
mod tangent_boss_end;
#[path = "corpus/tangent_boss_past_cap.rs"]
mod tangent_boss_past_cap;
#[path = "corpus/tangent_sketch_cut.rs"]
mod tangent_sketch_cut;
#[path = "corpus/tight_bounds.rs"]
mod tight_bounds;
#[path = "corpus/wing_fillet_corner.rs"]
mod wing_fillet_corner;

#[test]
fn cad_recode_sketch_contact_317_solid_probe() {
    cad_recode_sketch_contact_317::solid_probe();
}

#[test]
fn cad_recode_sketch_contact_71_solid_probe() {
    cad_recode_sketch_contact_71::solid_probe();
}

fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    for variant in fixture.recipe.variant_names() {
        if let Err(e) = corpus::run(&dir, &variant) {
            panic!("{name} [{variant}]: {e}");
        }
    }
}

/// The Dec 4 1/3 fillet must also tessellate into a closed mesh at the corpus chord.
#[test]
#[ignore = "the Dec 4 1/3 fillet yields an open mesh at chord 0.001"]
fn regression_split_side_dec04_1_3_mesh() {
    run("blend/split-side-dec04-1-3");
}

/// Read Arris's own analytic STEP for the notched prism and compare the
/// reconstructed solid at Full against the fixture's oracle and counts.
#[test]
fn sweep_assemble_notched_arc_round_trips_analytic_step() {
    let dir = fixtures::corpus_root().join("sweep/assemble-notched-arc");
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let text = arris_io::step::write(&chain.model, &[chain.result().unwrap()]).unwrap();
    corpus::read_back_stage(
        &fixture,
        "default",
        &text,
        &fixture.expected.results["default"],
    )
    .unwrap();
}

/// A part fixture (ADR-0026): every solid of its file read and held to
/// its recorded outcome.
fn run_part(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    if let Err(e) = arris_debug::part::run(&dir) {
        panic!("{name}: {e}");
    }
}

/// A query fixture (ADR-0053): the recipe's result built and checked, its
/// questions held to the oracle's answers.
fn run_query(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    if let Err(e) = arris_debug::query::run(&dir) {
        panic!("{name}: {e}");
    }
}

/// One variant of a fixture, for a recipe whose variants are worth
/// failing apart.
fn run_variant(name: &str, variant: &str) {
    let dir = fixtures::corpus_root().join(name);
    if let Err(e) = corpus::run(&dir, variant) {
        panic!("{name} [{variant}]: {e}");
    }
}

/// The corpus as a table: one row per test, `name => how "area/dir"`.
/// `run` runs every variant of the recipe, `variant` one of them, `part`
/// a part fixture, `query` a query fixture, and `custom` passes the fixture
/// name to a supplied test function. Doc comments and `#[ignore = …]` on a
/// row carry to its test, whose name stays the row's (`tools/gate.sh` and
/// the nextest profiles select by name prefix). `TABLE` lists every row's
/// directory for `every_fixture_directory_has_a_corpus_test`.
macro_rules! corpus_tests {
    ($($(#[$meta:meta])* $name:ident => $how:ident $dir:literal $(, $arg:expr)*;)*) => {
        $(
            #[test]
            $(#[$meta])*
            fn $name() {
                corpus_tests!(@call $how $dir $(, $arg)*);
            }
        )*

        /// The directory of every row, in table order.
        const TABLE: &[&str] = &[$($dir),*];
    };
    (@call left_edge_cut $dir:literal, $volume:expr, $bounds:expr) => {
        sketch_left_edge_cut::run($dir, $volume, $bounds)
    };
    (@call tangent_lumps $dir:literal, $rulings:expr, $bounds:expr, $seam:expr) => {
        sketch_left_edge_cut::tangent_lumps($dir, $rulings, $bounds, $seam)
    };
    (@call custom $dir:literal, $check:expr) => { ($check)($dir) };
    (@call run $dir:literal) => { run($dir) };
    (@call part $dir:literal) => { run_part($dir) };
    (@call query $dir:literal) => { run_query($dir) };
    (@call variant $dir:literal, $variant:literal) => { run_variant($dir, $variant) };
}

corpus_tests! {
    /// The shaft collar's transverse hole leaves fitted edges on the cylinder wall.
    query_tight_bounds_cross_hole => query "query/tight-bounds-cross-hole";
    /// The spacer ring's slot removes the positive x extremum of the disc.
    query_tight_bounds_chamfer_slot => query "query/tight-bounds-chamfer-slot";
    /// A clevis pin with chamfered rims and a transverse hole.
    query_tight_bounds_clevis_pin => query "query/tight-bounds-clevis-pin";
    /// The cross-drilled piston retains all six extents of the revolved blank.
    query_tight_bounds_transverse_bore => query "query/cq-through-side-bore-cylinder-bounds";
    /// The cut ball keeps its south pole and replaces its north pole with a cap.
    query_tight_bounds_ball_pole => query "query/tight-bounds-ball-pole";
    /// A quarter torus about z and x reaches its outermost radius mid-turn.
    query_tight_bounds_quarter_torus => query "query/tight-bounds-quarter-torus";
    /// The bicubic dome reaches its maximum height in the face interior.
    query_tight_bounds_bicubic_dome => query "query/tight-bounds-bicubic-dome";
    /// The clipped dome reaches its maximum height on the cut wall.
    query_tight_bounds_bicubic_dome_cut => query "query/tight-bounds-bicubic-dome-cut";
    /// A ray through two faces of a box, from inside it, away from it and
    /// beside it (ADR-0053).
    query_ray_box_through => query "query/ray-box-through";
    /// A ray through an edge and through a corner is one hit naming it,
    /// where Open CASCADE reports one per face (ADR-0053 §1).
    query_ray_box_edge_vertex => query "query/ray-box-edge-vertex";
    /// A ray at a cylinder: across, down its axis, through a rim, grazing.
    query_ray_cylinder => query "query/ray-cylinder";
    /// A ray at a ball, across it and grazing its equator.
    query_ray_sphere => query "query/ray-sphere";
    /// A ray at a frustum: across the cone, down the axis, from inside.
    query_ray_cone => query "query/ray-cone";
    /// A ray at a torus: through the tube four times and through the hole.
    query_ray_torus => query "query/ray-torus";
    /// A ray at a plate with a hole through it.
    query_ray_drilled_plate => query "query/ray-drilled-plate";
    /// A ray at a pocket with a hole through its floor.
    query_ray_pocket_and_hole => query "query/ray-pocket-and-hole";
    /// A ray at a block whose vertical edge is filleted, onto the blend.
    query_ray_filleted_block => query "query/ray-filleted-block";
    /// A ray at a cylinder read from a STEP file of B-splines: every face
    /// a NURBS surface, crossed through its Bézier patches.
    query_ray_nurbs_cylinder => query "query/ray-nurbs-cylinder";
    /// A ray at a body a long way from the origin.
    query_ray_far_from_origin => query "query/ray-far-from-origin";
    /// A point against a box: over a face, beside an edge, past a corner,
    /// inside it, and against one narrowed face, edge and vertex
    /// (ADR-0054).
    query_distance_point_box => query "query/distance-point-box";
    /// Faces and edges against each other: plates offset in two axes, a
    /// cylinder wall over a plate, a plate edge against a torus.
    query_distance_faces => query "query/distance-faces";
    /// Whole bodies: apart, touching, crossing, one inside the other, and a
    /// body against one face of another.
    query_distance_bodies => query "query/distance-bodies";
    /// Sphere–cylinder, skew cylinders, cone–torus and plane–torus, each
    /// in an axis-aligned and a turned pose.
    query_distance_primitives => query "query/distance-primitives";
    /// A pin in a drilled hole, a ball on a blend, a countersink against a
    /// tilted plane, a B-spline cylinder from STEP, a pair far from the origin.
    query_distance_parts => query "query/distance-parts";
    /// Cubes against a cube: apart, on a face, on an edge, at a corner,
    /// crossing and inside, both orders, and two cylinders along a ruling
    /// (ADR-0055).
    query_interference_primitives => query "query/interference-primitives";
    /// Both operand orders for the hinge, the ball knob, a ball on a plate
    /// and two balls meeting at their seams.
    query_interference_analytic_touches => query "query/interference-analytic-touches";
    /// The torus link and box touch at a point in either order, at or away
    /// from the torus's seams.
    query_interference_torus_box_point => query "query/interference-torus-box-point";
    /// A drilled plate against a pin with clearance, line to line and pressed
    /// in; an L bracket against its bolt, the head resting on the foot
    /// (ADR-0055).
    query_interference_parts => query "query/interference-parts";
    /// A B-spline cylinder from STEP: a box crossing its wall overlaps it
    /// (ADR-0061), a box far from it is apart in Open CASCADE's answer and
    /// refused here (ADR-0055).
    query_interference_nurbs_cylinder => query "query/interference-nurbs-cylinder";
    /// A box against the same box split another way, its halves and its
    /// thirds fused from pieces: overlap 4, each inside the other. A seam
    /// of one body crossing a seam of the other is not one curve.
    query_interference_box_against_its_halves => query "query/interference-box-against-its-halves";
    /// A box against itself split by a plane and fused back, a body that
    /// shares the box's untouched faces by id: overlap 4, each inside the
    /// other.
    query_interference_box_against_its_split_and_fused_sides => query "query/interference-box-against-its-split-and-fused-sides";
    /// A block, cylinder, tube, ball, cone, torus and U-bracket cut by planes
    /// across, along and through their seams and apex (ADR-0056).
    query_section_primitives => query "query/section-primitives";
    /// A cylinder cut aslant, an ellipse whose length the oracle gets 1.7e-4
    /// off: held to the closed form (ADR-0056).
    query_section_oblique => query "query/section-oblique";
    /// Planes flush with a face: the stepped block at the step, an overhang's
    /// underside, a box's top and bottom — Open CASCADE keeps the flush
    /// region, a section does not (ADR-0056).
    query_section_flush => query "query/section-flush";
    /// A drilled plate across and along its hole, a filleted block across the
    /// blend, a shelled box across its walls (ADR-0056).
    query_section_parts => query "query/section-parts";
    /// A plane tangent to a post along a ruling where it crosses the block
    /// it is fused to: refused where Open CASCADE answers (ADR-0056).
    query_section_refused => query "query/section-refused";
    /// A B-spline cylinder from STEP cut across its wall: the section of a
    /// NURBS face against a plane (ADR-0061).
    query_section_nurbs_cylinder => query "query/section-nurbs-cylinder";
    /// The same through a free-form bicubic dome: a plane across a patch of
    /// 2 × 2 spans (ADR-0061).
    query_section_nurbs_bicubic_dome => query "query/section-nurbs-bicubic-dome";
    /// The rounded slot of `sweep-spline-handle` (fitted NURBS faces)
    /// sectioned by a plane across the handle.
    query_section_sweep_spline_handle => query "query/section-sweep-spline-handle";
    /// Two bodies with off-axis cones that pruning skips: the bars' distance.
    query_distance_cones_pruned => query "query/distance-cones-pruned";
    primitive_box => run "primitive/box";
    /// The public box at Gym's first CadQuery-admitted width passes Full
    /// live and after native read-back, with its measures and box roles.
    primitive_box_checker_thin_face_area => custom "primitive/box-checker-thin-face-area",
        box_checker_thin_face_area::run;
    primitive_cylinder => run "primitive/cylinder";
    /// A consumer's own topology through `ops::build` (ADR-0028): a
    /// tetrahedron, straight and skewed.
    build_tetrahedron => run "build/tetrahedron";
    /// A concave edge.
    build_l_prism => run "build/l-prism";
    /// Faces with an inner loop, genus 1.
    build_frame => run "build/frame";
    transform_posed_cylinder => run "transform/posed-cylinder";
    /// The unit-axis placement shared by the Python extreme-axis cases.
    transform_rigid_motion_axis_norm_overflow => run "transform/rigid-motion-axis-norm-overflow";
    transform_scale_boolean_tool => run "transform/scale-boolean-tool";
    transform_scale_cavity => run "transform/scale-cavity";
    transform_scale_cone_apex => run "transform/scale-cone-apex";
    transform_scale_disjoint_lumps => run "transform/scale-disjoint-lumps";
    transform_scale_lobed_knob => run "transform/scale-lobed-knob";
    transform_scale_nurbs_solid => run "transform/scale-nurbs-solid";
    transform_scale_oblique_cylinder => run "transform/scale-oblique-cylinder";
    transform_scale_parallel_shells_refusal => run "transform/scale-parallel-shells-refusal";
    transform_scale_placed_box => run "transform/scale-placed-box";
    transform_scale_thin_annulus_refusal => run "transform/scale-thin-annulus-refusal";
    transform_scale_through_bore => run "transform/scale-through-bore";
    /// The hollow ring moved: two shells carried whole, the cavity still the
    /// one lump's void.
    transform_moved_hollow_ring => run "transform/moved-hollow-ring";
    /// The mirror of a body in a plane beside it, through it and across it
    /// (ADR-0031), each against Open CASCADE's mirror.
    transform_mirror_box => run "transform/mirror-box";
    transform_mirror_posed_cylinder => run "transform/mirror-posed-cylinder";
    transform_mirror_hollow_ring => run "transform/mirror-hollow-ring";
    transform_mirror_ball_corner_cut => run "transform/mirror-ball-corner-cut";
    transform_mirror_frustum => run "transform/mirror-frustum";
    transform_mirror_elliptic_cylinder => run "transform/mirror-elliptic-cylinder";
    transform_mirror_filleted_box => run "transform/mirror-filleted-box";
    /// A box with a cylinder boss, fused, mirrored: the mirror of a boolean's
    /// result (ADR-0031).
    transform_mirror_fused_boss => run "transform/mirror-fused-boss";
    boolean_through_hole => run "boolean/through-hole";
    boolean_blind_hole => run "boolean/blind-hole";
    /// A solid read from a STEP file as an operand — Arris's own STEP of
    /// `boolean/through-hole`'s result — cut by a box through its hole: the
    /// `step` op read by both kernels' readers (ADR-0026).
    boolean_step_operand_cut => run "boolean/step-operand-cut";
    /// The consumer's through-hole probe in its own units: a 0.1 m plate less
    /// a r 0.02 cylinder, in a model whose default tolerance is a micrometre
    /// — `w²t − πr²t = 8.7434e-5`.
    boolean_probe_through_hole_m => run "boolean/probe-through-hole-m";
    /// The consumer's blind-hole probe in the same units: the floor kept,
    /// `w²t − πr²d = 1.8743e-4`.
    boolean_probe_blind_hole_m => run "boolean/probe-blind-hole-m";
    /// The consumer's flush-union probe in the same units: two 1 m cubes
    /// sharing a face, volume 2.0.
    boolean_probe_flush_union_m => run "boolean/probe-flush-union-m";
    boolean_bolt_pattern_8 => run "boolean/bolt-pattern-8";
    /// Two boxes sharing a face: the flush case. The shared face vanishes
    /// and the four edges around it are held once, from the first operand.
    boolean_flush_union => custom "boolean/flush-union", tangent_boss_end::shared_edge;
    boolean_corner_union => run "boolean/corner-union";
    boolean_corner_common => run "boolean/corner-common";
    /// A body united with, minus and intersected with its own mirror image
    /// (ADR-0031): a mirrored operand is an operand like any other.
    boolean_mirror_ball_corner_cut_fuse => run "boolean/mirror-ball-corner-cut-fuse";
    boolean_mirror_box_fuse => run "boolean/mirror-box-fuse";
    boolean_mirror_box_cut => run "boolean/mirror-box-cut";
    boolean_mirror_box_common => run "boolean/mirror-box-common";
    boolean_mirror_cylinders_fuse => run "boolean/mirror-cylinders-fuse";
    /// The oblique mirror of a cylinder, united: Open CASCADE cuts one more section arc
    /// at an ellipse's parameter origin (`analytic.counts_differ`).
    boolean_mirror_cylinders_oblique_fuse => run "boolean/mirror-cylinders-oblique-fuse";
    /// The oblique mirror of a cylinder, intersected: Open CASCADE cuts one more section arc
    /// at an ellipse's parameter origin (`analytic.counts_differ`).
    boolean_mirror_cylinders_oblique_common => run "boolean/mirror-cylinders-oblique-common";
    /// Touching images have no material in common: a typed refusal, as the
    /// oracle's empty result.
    boolean_mirror_box_touching_common => run "boolean/mirror-box-touching-common";
    boolean_mirror_cylinders_touching_common => run "boolean/mirror-cylinders-touching-common";
    boolean_mirror_cylinders_cut => run "boolean/mirror-cylinders-cut";
    boolean_mirror_cylinders_common => run "boolean/mirror-cylinders-common";
    boolean_corner_cut => run "boolean/corner-cut";
    /// The two flush boxes' common is the shared face alone: nothing with
    /// thickness, the runner's degenerate path.
    boolean_flush_common => run "boolean/flush-common";
    boolean_disjoint_cut => run "boolean/disjoint-cut";
    boolean_frame_cut => run "boolean/frame-cut";
    /// The target inside the tool: nothing survives, and the oracle records
    /// no solid — the runner's degenerate path.
    boolean_swallow_cut => run "boolean/swallow-cut";
    /// A slab through the plate: two boxes, two lumps of one solid — Open
    /// CASCADE's two solids (ADR-0006).
    boolean_split_cut => run "boolean/split-cut";
    /// A conical boss with its wide end cut away: the cone face's largest
    /// radius drops, so its edges' chord steps change, and the base circle the
    /// cut keeps by id is meshed differently before and after. The desired
    /// polyline is the same one.
    boolean_cone_boss_cut_kept_edge_mesh => run "boolean/cone-boss-cut-kept-edge-mesh";
    /// The consumer's hollow box in its own units: one lump, its cavity a
    /// void shell made of the tool's faces turned inward.
    boolean_enclosed_cavity => run "boolean/enclosed-cavity";
    /// Operands apart: two lumps, every face of both kept by id.
    boolean_disjoint_fuse => run "boolean/disjoint-fuse";
    /// A ball and a cylinder end disc touch at the ball's pole, with the
    /// disc centred or offset. The fuse has two lumps.
    boolean_ball_on_disc_fuse => run "boolean/ball-on-disc-fuse";
    /// A bridge joins the ball and stem away from the pole, leaving a pinch.
    boolean_ball_on_disc_exposed_join => run "boolean/ball-on-disc-exposed-join";
    /// A bridge covering the contact puts the pole inside the joined lump.
    boolean_ball_on_disc_covered_join => run "boolean/ball-on-disc-covered-join";
    /// Cutting the disc's stem with the ball leaves the stem whole.
    boolean_ball_on_disc_cut_stem => run "boolean/ball-on-disc-cut-stem";
    /// Cutting the ball with the disc's stem leaves the ball whole.
    boolean_ball_on_disc_cut_ball => run "boolean/ball-on-disc-cut-ball";
    /// A point of contact encloses no material. The common is Empty.
    boolean_ball_on_disc_common => run "boolean/ball-on-disc-common";
    /// A small gap leaves two disjoint lumps.
    boolean_ball_on_disc_gap => run "boolean/ball-on-disc-gap";
    /// A shallow overlap gives one spherical cap in common.
    boolean_ball_on_disc_overlap => run "boolean/ball-on-disc-overlap";
    /// Cutting a spherical cavity that touches its own outer wall is refused.
    boolean_ball_on_disc_cavity => run "boolean/ball-on-disc-cavity";
    /// A torus and a box fuse at one point, at the torus's seam vertex
    /// or off both seams.
    boolean_torus_box_point_fuse => run "boolean/torus-box-point-fuse";
    /// The fuse keeps the torus whole when the touch is on its equator seam.
    boolean_torus_box_point_fuse_equator_seam => run "boolean/torus-box-point-fuse-equator-seam";
    /// The tangent box leaves the torus whole with the touch at the torus's
    /// seam vertex or off both seams.
    boolean_torus_box_point_cut_torus => run "boolean/torus-box-point-cut-torus";
    /// Cutting at the equator seam keeps the torus's seam whole.
    boolean_torus_box_point_cut_torus_equator_seam => run "boolean/torus-box-point-cut-torus-equator-seam";
    /// The tangent torus leaves the box whole in all three poses.
    boolean_torus_box_point_cut_box => run "boolean/torus-box-point-cut-box";
    /// A point of contact yields Empty with or without a seam there.
    boolean_torus_box_point_common => run "boolean/torus-box-point-common";
    /// A cylinder wholly inside a box: a void of three faces, the seam
    /// carried with them.
    boolean_cavity_cylinder => run "boolean/cavity-cylinder";
    /// A box inside the cavity of a hollow box: three shells, two lumps, one
    /// of them in the other's void.
    boolean_lump_in_cavity => run "boolean/lump-in-cavity";
    /// Two boxes touching along an edge, copied once per result shell.
    boolean_edge_touching_fuse => custom "boolean/edge-touching-fuse",
        box_upright::edge_touching;
    /// Drilling one lump leaves two lumps with separate contact edges.
    boolean_edge_touching_drill => run "boolean/edge-touching-drill";
    /// A bridge that covers the whole edge joins the touching lumps.
    boolean_edge_touching_covered_join => run "boolean/edge-touching-covered-join";
    /// A bridge leaving part of the edge exposed would make one lump touch itself.
    boolean_edge_touching_exposed_join => custom "boolean/edge-touching-exposed-join",
        box_upright::exposed_join;
    /// The stock bottom and upright wall share the bottom rear edge of one lump.
    boolean_fuse_box_upright_rear_edge => custom "boolean/fuse-box-upright-rear-edge",
        box_upright::rear_edge;
    /// Two rear insets keep one bottom face where Open CASCADE keeps a split.
    boolean_fuse_box_upright_rear_inset => custom "boolean/fuse-box-upright-rear-inset",
        box_upright::variants;
    /// Endpoint changes, clearance and overlap, and a joint rigid pose.
    boolean_fuse_box_upright_variants => custom "boolean/fuse-box-upright-variants",
        box_upright::variants;
    /// Coplanar cone and box caps meet at the unsplit circular rim's midpoint.
    boolean_benchcad_bucket_rim_midpoint => custom "boolean/benchcad-bucket-rim-midpoint",
        benchcad_bucket::rim_midpoint;
    /// The rim midpoint stays in the box's trim band on both sides of the hit tolerance.
    boolean_benchcad_bucket_rim_offset => custom "boolean/benchcad-bucket-rim-offset",
        benchcad_bucket::rim_offset;
    /// Chained rim contacts with different cone seams and a common rigid pose.
    boolean_benchcad_bucket_frustum => custom "boolean/benchcad-bucket-frustum",
        benchcad_bucket::frustum;
    /// Rim clearance on both sides of the incident tolerance.
    boolean_benchcad_bucket_clearance => custom "boolean/benchcad-bucket-clearance",
        benchcad_bucket::frustum;
    /// A circular boss rim meets the side trim within the bar corner's tolerance.
    boolean_fuse_tangent_boss_coplanar_cap_corner => custom
        "boolean/fuse-tangent-boss-coplanar-cap-corner", tangent_boss_corner::corner;
    /// A rim crossing just inside the merge limit and a crossing exactly at the corner.
    boolean_fuse_tangent_boss_coplanar_cap_corner_boundary => custom
        "boolean/fuse-tangent-boss-coplanar-cap-corner-boundary", tangent_boss_corner::corner;
    /// A circular rim crosses the side trim and touches the end trim at separate vertices.
    boolean_fuse_tangent_boss_coplanar_cap_corner_separate => custom
        "boolean/fuse-tangent-boss-coplanar-cap-corner-separate",
        |name| tangent_boss_corner::fixture(name, false);
    /// A circular rim and the nearby plane section have the same canonical ends.
    boolean_fuse_tangent_boss_near_bar_edge => custom
        "boolean/fuse-tangent-boss-near-bar-edge", tangent_boss_end::near;
    /// A resolved gap keeps the bar's corner ruling and the side crossing separate.
    boolean_fuse_tangent_boss_near_bar_edge_clearance => custom
        "boolean/fuse-tangent-boss-near-bar-edge-clearance", tangent_boss_end::clearance;
    /// The short cap arc gives its cylinder chart to the end trim below L4.
    boolean_fuse_tangent_boss_past_bar_cap => custom
        "boolean/fuse-tangent-boss-past-bar-cap", tangent_boss_past_cap::past_cap;
    /// The same cap wedge clears L4 and keeps both circular twin uses.
    boolean_fuse_tangent_boss_past_bar_cap_clearance => custom
        "boolean/fuse-tangent-boss-past-bar-cap-clearance", tangent_boss_past_cap::resolved;
    /// The seam outside the bar does not supply an interior cap block.
    boolean_fuse_tangent_boss_past_bar_cap_outside => custom
        "boolean/fuse-tangent-boss-past-bar-cap-outside", tangent_boss_past_cap::resolved;
    /// The two fuses of Nightly chunk 280 in the recorded pose.
    boolean_fuse_tangent_boss_second_union => run
        "boolean/fuse-tangent-boss-second-union";
    /// A bare bar and one boss retain the missing cap block opposite the seam.
    boolean_fuse_tangent_boss_second_union_reduced => run
        "boolean/fuse-tangent-boss-second-union-reduced";
    /// An earlier boss leaves a circular trim clear of the second boss's corner.
    boolean_fuse_tangent_boss_second_union_imprinted => run
        "boolean/fuse-tangent-boss-second-union-imprinted";
    /// The near cap ends its bounded tangent ruling on the upright's rim.
    boolean_fuse_pull_handle_cylinder_tangency => custom
        "boolean/fuse-pull-handle-cylinder-tangency", pull_handle_cylinder::fixture;
    /// The same near cap clears or crosses the upright wall, past its tolerance band.
    boolean_fuse_pull_handle_cylinder_tangency_offsets => custom
        "boolean/fuse-pull-handle-cylinder-tangency-offsets", pull_handle_cylinder::offsets;
    /// Overlap with the second box joins it to the frustum.
    boolean_benchcad_bucket_overlap => custom "boolean/benchcad-bucket-overlap",
        benchcad_bucket::frustum;
    /// A bore at the end of a filleted block touches the drill seam at the fillet.
    boolean_benchcad_i_beam_fillet_seam => custom "boolean/benchcad-i-beam-fillet-seam",
        benchcad_i_beam::fillet_seam;
    /// The exact tangent cut with a higher positional tolerance on the drill.
    boolean_benchcad_i_beam_fillet_seam_loose_drill => custom
        "boolean/benchcad-i-beam-fillet-seam-unequal",
        |name| benchcad_i_beam::unequal_tolerances(name, false);
    /// An imaged drill seam inherits the higher positional tolerance of the stock face.
    boolean_benchcad_i_beam_fillet_seam_loose_stock => custom
        "boolean/benchcad-i-beam-fillet-seam-unequal",
        |name| benchcad_i_beam::unequal_tolerances(name, true);
    /// Both chamfered and filleted I-beams cut with all three drills.
    boolean_benchcad_i_beam_three_bores => custom "boolean/benchcad-i-beam-three-bores",
        benchcad_i_beam::three_bores;
    /// The drill seam clears the front plane by ten face tolerances in either direction.
    boolean_benchcad_i_beam_fillet_seam_clearance => run "boolean/benchcad-i-beam-fillet-seam-clearance";
    /// The front-plane section remains distinct from a drill seam in its tolerance band.
    boolean_benchcad_i_beam_fillet_seam_near_plane => custom
        "boolean/benchcad-i-beam-fillet-seam-near-plane", benchcad_i_beam::near_plane;
    /// A selected seam strip below the chart's clearance has a typed refusal.
    boolean_benchcad_i_beam_fillet_seam_narrow_chart_refusal => custom
        "regression/benchcad-i-beam-fillet-seam-narrow-chart", benchcad_i_beam::narrow_chart;
    /// The drill seam meets the rim section tangentially on a collar rounded at both ends.
    boolean_benchcad_shaft_collar_two_rims => custom "boolean/benchcad-shaft-collar-two-rims",
        benchcad_shaft_collar::two_rims;
    /// The tangent seam on a collar whose drill also reaches the straight walls.
    boolean_benchcad_shaft_collar_one_rim => custom "boolean/benchcad-shaft-collar-one-rim",
        benchcad_shaft_collar::one_rim;
    /// Both operands in a common tilted and translated pose.
    boolean_benchcad_shaft_collar_one_rim_posed => variant "boolean/benchcad-shaft-collar-one-rim", "posed";
    /// The same drill with its seam on the exposed side of the tool.
    boolean_benchcad_shaft_collar_one_rim_seam_above => variant "boolean/benchcad-shaft-collar-one-rim", "seam-above";
    /// The drill seam clears the cap by ten incident face tolerances.
    boolean_benchcad_shaft_collar_one_rim_above => custom "boolean/benchcad-shaft-collar-one-rim",
        |name| benchcad_shaft_collar::one_rim_offset(name, "above", 10.0);
    /// The drill seam crosses the fillets below the cap by ten incident face tolerances.
    boolean_benchcad_shaft_collar_one_rim_below => custom "boolean/benchcad-shaft-collar-one-rim",
        |name| benchcad_shaft_collar::one_rim_offset(name, "below", -10.0);
    /// A bore-made rim supplies a fillet tangent to the cap along the drill seam.
    boolean_benchcad_shaft_collar_bored_rim => custom "boolean/benchcad-shaft-collar-bored-rim",
        benchcad_shaft_collar::bored_rim;
    /// The fitted rim edges still order against the seam when imaged by a repeated cut.
    boolean_benchcad_shaft_collar_repeated_drill => custom "boolean/benchcad-shaft-collar-repeated-drill",
        benchcad_shaft_collar::repeated_drill;
    /// One ordinary cap and one vertex fan at the tangent rim of a cylinder crossing.
    boolean_cad_recode_dangling_section_union_614 => custom "boolean/cad-recode-dangling-section-union-614",
        cad_recode_dangling_section_union::tangent_rim;
    /// A follow-on cut preserves the fitted rim cusp of the prior fuse.
    boolean_cad_recode_dangling_section_union_614_cut => custom "boolean/cad-recode-dangling-section-union-614-cut",
        cad_recode_dangling_section_union::retained_rim;
    /// Direct Open CASCADE reference for the final crossed-prism fuse in stem 337.
    boolean_cad_recode_edge_vertex_contact_337 => run "boolean/cad-recode-edge-vertex-contact-337";
    /// The through-rhombus cut names the tool ruling where one lump touches itself.
    boolean_cad_recode_edge_vertex_contact_337_prefix => custom "boolean/cad-recode-edge-vertex-contact-337-prefix",
        |name| cad_recode_edge_vertex_contact::same_lump_ruling(name, [[-6.0, -22.0, 15.0], [-6.0, -22.0, -42.0]]);
    /// The fused cap has no dangling coedge from the two arc walls' ruling.
    boolean_cad_recode_edge_vertex_contact_670 => custom "boolean/cad-recode-edge-vertex-contact-670",
        cad_recode_edge_vertex_contact::covered_ruling;
    /// The first diamond in stem 670 pinches the thin prism along a wall ruling.
    boolean_cad_recode_edge_vertex_contact_670_prefix => custom "boolean/cad-recode-edge-vertex-contact-670-prefix",
        |name| cad_recode_edge_vertex_contact::same_lump_ruling(name, [[10.0, 15.0, 0.0], [10.0, 15.0, 1.0]]);
    /// A through-cut in a triangular prism leaves two lumps with an edge contact.
    boolean_cad_recode_edge_vertex_contact_167 => custom "boolean/cad-recode-edge-vertex-contact-167",
        cad_recode_edge_vertex_contact::planar_corner_cut;
    /// A far translation preserves both signed offsets from the planar wall.
    boolean_cad_recode_edge_vertex_contact_167_far_wall => custom "boolean/cad-recode-edge-vertex-contact-167-far-wall",
        cad_recode_edge_vertex_contact::far_planar_corner_offsets;
    /// A third operand owns the crossing sections shared by both wall attachments.
    boolean_cad_recode_edge_vertex_contact_167_shared_sections => custom "boolean/cad-recode-edge-vertex-contact-167-shared-sections",
        cad_recode_edge_vertex_contact::shared_corner_sections;
    /// A slanted through-cut leaves two lumps touching on opposite side walls.
    boolean_cad_recode_edge_vertex_contact_565 => custom "boolean/cad-recode-edge-vertex-contact-565",
        |name| cad_recode_edge_vertex_contact::separate_lumps(name, 80.0, [[-5.0, 0.0, -10.0], [5.0, 2.0, 10.0]], [180.0, 140.0]);
    /// A tangent bore rim is pinched by the flush join of a box and a curved prism.
    boolean_cad_recode_edge_vertex_contact_14 => custom "boolean/cad-recode-edge-vertex-contact-14",
        |name| cad_recode_edge_vertex_contact::same_lump_vertex(name, "pierced", [5.0, 11.0, -2.0]);
    /// A strip across a drilled plate pinches its bore rim.
    boolean_cad_recode_edge_vertex_contact_384 => custom "boolean/cad-recode-edge-vertex-contact-384",
        |name| cad_recode_edge_vertex_contact::same_lump_vertex(name, "plate", [15.0, 15.0, 12.0]);
    /// Opposite sides of a box each touch the rim of the bore they partly cap.
    boolean_cad_recode_edge_vertex_contact_447 => custom "boolean/cad-recode-edge-vertex-contact-447",
        |name| cad_recode_edge_vertex_contact::same_lump_vertex(name, "plate", [19.0, 28.0, 1.0]);
    /// An earlier through-triangle cut names the tool ruling in one lump.
    boolean_cad_recode_edge_vertex_contact_447_prefix => custom "boolean/cad-recode-edge-vertex-contact-447-prefix",
        |name| cad_recode_edge_vertex_contact::same_lump_ruling(name, [[20.0, 50.0, 1.0], [20.0, 50.0, 13.0]]);
    /// A box meeting a lens across its cap leaves a pinched corner.
    boolean_cad_recode_edge_vertex_contact_691 => custom "boolean/cad-recode-edge-vertex-contact-691",
        |name| cad_recode_edge_vertex_contact::same_lump_vertex(name, "cap", [-7.0, 25.0, -8.0]);
    /// An exposed edge survives the face-area join of the two prisms.
    boolean_cad_recode_edge_vertex_contact_918 => custom "boolean/cad-recode-edge-vertex-contact-918",
        cad_recode_edge_vertex_contact::flush_prong_contact;
    /// A rectangular notch in a ring ends at an edge of four uses.
    boolean_cad_recode_edge_vertex_contact_987 => custom "boolean/cad-recode-edge-vertex-contact-987",
        cad_recode_edge_vertex_contact::annulus_notch_contact;
    /// The desired fuse preserves the joined material with all four contacts.
    #[ignore = "four-use rulings remain exposed within one lump (ADR-0090)"]
    regression_cad_recode_sketch_contact_317 => custom "regression/cad-recode-sketch-contact-317",
        cad_recode_sketch_contact_317::desired_fuse;
    /// The cylinder seam and polygon corner share a bounded axial ruling.
    boolean_cad_recode_sketch_contact_366 => custom "boolean/cad-recode-sketch-contact-366",
        cad_recode_sketch_contact_366::fixture;
    /// Two cylinder trims and a rectangular tool share the arc join, and
    /// the cut gives each touching lump its own copy of the contact ruling.
    boolean_cad_recode_sketch_contact_394 => custom "boolean/cad-recode-sketch-contact-394",
        cad_recode_sketch_contact_394::operations;
    /// The desired cut retains both material sectors and the exact contact.
    #[ignore = "the four ordinary coedge uses in one shell violate S2 (ADR-0090)"]
    regression_cad_recode_sketch_contact_71 => custom "regression/cad-recode-sketch-contact-71",
        cad_recode_sketch_contact_71::desired_cut;
    /// A slanted prism overlaps a box. Its ruling meets one wall without
    /// splitting it, and its faces cut the wall that it extends past.
    boolean_fuse_at_profile_vertex => run "boolean/fuse-at-profile-vertex";
    /// Both operands move together, keeping the ruling on the oblique outer wall.
    boolean_fuse_at_profile_vertex_posed => run "boolean/fuse-at-profile-vertex-posed";
    /// Putting the box first preserves the cut on its crossed wall.
    boolean_fuse_at_profile_vertex_reversed => run "boolean/fuse-at-profile-vertex-reversed";
    /// A wall inside the ruling cuts both prism trims. An outward wall clears it.
    boolean_fuse_at_profile_vertex_offset => run "boolean/fuse-at-profile-vertex-offset";
    /// Three alternating 60-degree wedges, with six face uses around one edge.
    boolean_three_wedges_one_edge_fuse_many => run "boolean/three-wedges-one-edge-fuse-many";
    /// Two lumps with separate vertices where the box touches the frustum's top rim at its seam.
    boolean_fuse_frustum_box_rim_point => run "boolean/fuse-frustum-box-rim-point";
    /// The same opposite the seam. The contact splits the rim edge as well as the box edge.
    boolean_fuse_frustum_box_rim_point_far_side => run "boolean/fuse-frustum-box-rim-point-far-side";
    /// A unit cylinder fused with a radius-2 slab cylinder it is tangent
    /// inside along x = 0, y = 1: V = 5 pi, A = 14 pi. Each outer cap is a
    /// crescent, one loop through the vertex where its rim touches the
    /// section circle, twice.
    boolean_fuse_cylinder_tangent_inside => run "boolean/fuse-cylinder-tangent-inside";
    /// A radius-1.5 cylinder fused with a radius-0.3 one tangent inside it
    /// along a ruling 1e-4 rad off both seams: V = 2.43 pi, A = 8.7 pi. The
    /// inner seam's crossing of each cap lies on the rim within its
    /// tolerance, beside the touch, and is a vertex of the rim too.
    boolean_fuse_cylinder_tangent_inside_near_seam => run "boolean/fuse-cylinder-tangent-inside-near-seam";
    /// A 30 x 5 x 1 bar with a radius-3 boss tangent to each end face,
    /// fused one boss then the other: V = 154.50155561268. Each rim
    /// touches the end edges from inside the bar's top and bottom, a
    /// vertex of both, at the boss's seam at x = 15 and inside both edges
    /// at x = -15.
    boolean_fuse_bar_end_bosses_tangent => run "boolean/fuse-bar-end-bosses-tangent";
    /// A plate whose arc is tangent inside a unit cylinder's wall, fused
    /// with the cylinder: V = 2 pi + (1/2 + pi/8)/4. The touching ruling
    /// has the cylinder's material on both its sides on the arc and the
    /// plate's on both on the wall, so it is no section on either face.
    boolean_fuse_arc_plate_tangent_inside_cylinder => run "boolean/fuse-arc-plate-tangent-inside-cylinder";
    /// The bearing retainer's plate arc and the cylinder rim touch on two upper plate faces.
    boolean_retainer_plate_arc_union => run "boolean/retainer-plate-arc-union";
    /// The independent CadQuery/Open CASCADE STEP of the same union.
    boolean_retainer_plate_arc_union_occt_step => run "boolean/retainer-plate-arc-union-occt-step";
    /// Beyond the vertex tolerance, the upper rims separate or meet at two crossings.
    boolean_retainer_plate_arc_union_offset => run "boolean/retainer-plate-arc-union-offset";
    /// The same tangent union in a translated and rotated pose.
    boolean_retainer_plate_arc_union_posed => run "boolean/retainer-plate-arc-union-posed";
    /// An equivalent cylinder chart with the seam beyond the contact.
    boolean_retainer_plate_arc_union_seam => run "boolean/retainer-plate-arc-union-seam";
    /// A bored box with a 1 x 1 column cut through the bore it is tangent
    /// to along four lines: V = 184, genus 1, each column wall whole.
    boolean_cut_bore_tangent_column => custom
        "boolean/cut-bore-tangent-column", |name| tangent_bore_column::fixture(name, true);
    /// A column turned just below a quarter turn leaves a square through-hole.
    boolean_cut_bore_tangent_column_below_quarter => custom
        "boolean/cut-bore-tangent-column-below-quarter", |name| tangent_bore_column::fixture(name, false);
    /// A column turned just above three quarters of a turn leaves the same square through-hole.
    boolean_cut_bore_tangent_column_above_three_quarters => custom
        "boolean/cut-bore-tangent-column-above-three-quarters", |name| tangent_bore_column::fixture(name, false);
    /// A through keyway ending at the bore's tangent ruling leaves one
    /// through-hole, including after moving the bore and chamfer seams.
    boolean_benchcad_bore_wall_keyway => run "boolean/benchcad-bore-wall-keyway";
    /// The crossing and clearance at either side of the bore-wall contact.
    boolean_benchcad_bore_wall_keyway_controls => run "boolean/benchcad-bore-wall-keyway-controls";
    /// A horizontal cylinder whose end disc is tangent to a vertical
    /// cylinder's wall along a line: V = 15 pi - 8/3, the horizontal wall
    /// a crescent through the touch on its end rim, the end disc whole.
    boolean_fuse_end_disc_tangent_to_wall => run "boolean/fuse-end-disc-tangent-to-wall";
    boolean_boss => run "boolean/boss";
    /// A plate cut by a 2×2 grid of four disjoint holes in one call.
    boolean_plate_2x2_holes_cut_many => run "boolean/plate-2x2-holes-cut-many";
    /// A plate cut by a 10×10 grid of a hundred disjoint holes in one call: the multi-tool boolean's cost case; its corpus run is dominated by the B-spline read-back, about a second and a half a hole, so it is in the slow set.
    boolean_plate_10x10_holes_cut_many => run "boolean/plate-10x10-holes-cut-many";
    /// A plate fused with three bosses in one call.
    boolean_plate_three_bosses_fuse_many => run "boolean/plate-three-bosses-fuse-many";
    /// A cylinder cut by two square pockets in its wall in one call: the tools' planes meet the target's wall in rulings and arcs.
    boolean_radial_pockets_cut_many => run "boolean/radial-pockets-cut-many";
    /// A plate cut by two tools that miss it: both deleted whole, every id of the plate kept.
    boolean_cut_many_tools_miss_target => run "boolean/cut-many-tools-miss-target";
    /// A plate cut by three overlapping holes in a row in one call: one slot, the holes' own overlaps sections of the one decomposition and the triple points on the plate's faces where two holes' circles cross.
    boolean_slot_three_overlapping_holes_cut_many => run "boolean/slot-three-overlapping-holes-cut-many";
    /// A plate cut by two crossing rectangular pockets in one call: a triple point where the pockets' walls cross on the plate's top, the pockets' floors coincident with each other.
    boolean_crossing_pockets_cut_many => run "boolean/crossing-pockets-cut-many";
    /// A cube cut by three orthogonal bores through one common point in one call: the eight triple points of the three walls.
    boolean_three_bores_one_point_cut_many => run "boolean/three-bores-one-point-cut-many";
    /// A counterbore cut as two coaxial cylinders of different radii in one call: the hole's wall inside the bore dropped, the bore's floor cut by the hole.
    boolean_counterbore_cut_many => run "boolean/counterbore-cut-many";
    /// Three orthogonal cylinders through one point fused in one call: a tripod, every operand against every other and the eight triple points.
    boolean_tripod_fuse_many => run "boolean/tripod-fuse-many";
    /// Two boxes stacked one on the other cut in one call: two tools flush on a face, the face between them dropped from both.
    boolean_stacked_pockets_cut_many => run "boolean/stacked-pockets-cut-many";
    /// Two boxes stacked on a plate fused in one call: three operands flush on two faces.
    boolean_stacked_bosses_fuse_many => run "boolean/stacked-bosses-fuse-many";
    /// Two pockets open on a plate's top, their tops flush with it and their walls flush with each other over part of their width: the tools' top edges along one line of the plate's top, held once.
    boolean_adjacent_pockets_cut_many => run "boolean/adjacent-pockets-cut-many";
    /// Two closed cavities whose walls lie against each other inside the plate: one L-shaped void.
    boolean_adjoining_cavities_cut_many => run "boolean/adjoining-cavities-cut-many";
    /// One hole repeated by value: two tools of one geometry, their circles on the plate's faces one section edge.
    boolean_repeated_hole_cut_many => run "boolean/repeated-hole-cut-many";
    /// Two pockets overlapping on a plate's top, flush with it: a piece of the top on both tools' tops at once, decided on the face's two sides.
    boolean_overlapping_pockets_cut_many => run "boolean/overlapping-pockets-cut-many";
    /// Two overlapping blind cylindrical pockets of the BenchCAD dovetail
    /// slide, cut from one side of a rectangular extrusion in one call.
    boolean_benchcad_dovetail_duplicate_curve => custom "boolean/benchcad-dovetail-duplicate-curve",
        benchcad_dovetail::duplicate_curve;
    /// Two bosses overlapping on a plate's top fused in one call: the top flush with both bosses' bottoms at once.
    boolean_overlapping_bosses_fuse_many => run "boolean/overlapping-bosses-fuse-many";
    /// Both material sectors at the pockets’ shared edge remain in one lump: `NonManifold`.
    boolean_pockets_touching_edge_cut_many => run "boolean/pockets-touching-edge-cut-many";
    /// Two holes whose walls touch along a ruling inside the plate: Arris refuses with `BooleanReason::TangentContact`.
    boolean_tangent_holes_cut_many => run "boolean/tangent-holes-cut-many";
    /// The boss's bottom cap coincident with the plate's top: the cap
    /// vanishes, the plate's top is split by the cap's rim and keeps the
    /// outside, and the rim is the wall's own edge.
    boolean_boss_flush => run "boolean/boss-flush";
    /// A rod filling a tube's bore: the coincident cylinder walls vanish,
    /// the rod's discs sit beside the tube's annuli sharing the inner
    /// circles — the cylinder–cylinder coincident arm, and the common
    /// blocks of a periodic edge.
    boolean_coaxial_fuse => run "boolean/coaxial-fuse";
    /// A hole drilled at 30°: two ellipse sections, NURBS pcurves on the
    /// wall, and a wall whose (u, v) region is a strip oblique to the
    /// ruling — the case the tessellator flattens the ruled direction for
    /// (ADR-0005).
    boolean_oblique_hole => run "boolean/oblique-hole";
    /// A cylinder touching the plate's side face from outside: the tangent
    /// pair contributes no section edge and no split, and the result is
    /// the plate with every id kept. Open CASCADE imprints the ruling; the
    /// fixture states that convention in `analytic.counts_differ`.
    boolean_tangent_outside_cut => run "boolean/tangent-outside-cut";
    /// A cylinder along x lying on a plate by its seam, cut from the plate:
    /// the touch along the seam a contact as one off it is, and the cut the
    /// plate with every id kept (boolean_prop's tangent pair at 5000 cases,
    /// shrunk; ADR-0024).
    boolean_tangent_seam_on_face_cut => run "boolean/tangent-seam-on-face-cut";
    /// A blind hole whose wall touches a side face from inside along a
    /// ruling interior to both: the slit no manifold `Solid` can carry,
    /// `BooleanReason::TangentContact` through the runner's expected-error path.
    boolean_tangent_hole => run "boolean/tangent-hole";
    /// A through-hole with flush caps whose wall touches the plate's side in one lump.
    boolean_tangent_sketch_cut_from_bottom => run "boolean/tangent-sketch-cut-from-bottom";
    /// The inboard offset leaves an enclosed through-hole. The outboard
    /// offset opens a notch. Each result has one lump.
    boolean_tangent_sketch_cut_from_bottom_offsets => run "boolean/tangent-sketch-cut-from-bottom-offsets";
    /// The tangent ruling would have four uses within a single lump. The
    /// refusal names the source faces whether the bore seam is on or off it.
    boolean_sketch_left_edge_cut_refuses_at_the_source_faces => custom "boolean/tangent-sketch-cut-from-left",
        tangent_sketch_cut::assert_left_cut_refusal;
    /// Both signed offsets match their own oracle. The surviving left strip
    /// distinguishes the one-lump through-hole from the one-lump open notch.
    boolean_sketch_left_edge_cut_signed_offsets => custom "boolean/tangent-sketch-cut-from-left-offsets",
        sketch_left_edge_cut::assert_signed_offsets;
    /// A quadrilateral through-cut of a prism with a major-arc wall.
    boolean_sketch_left_edge_cut_229 => left_edge_cut "boolean/sketch-left-edge-cut-229",
        6.0, [[-34.69843424456918, -51.271121469239034, 13.0], [34.63235494941507, 36.0, 15.0]];
    /// A major-arc tool for a through-cut of a rectangular prism.
    boolean_sketch_left_edge_cut_272 => left_edge_cut "boolean/sketch-left-edge-cut-272",
        147.04962081609756, [[-39.0, 23.0, 25.0], [-12.0, 25.0, 44.0]];
    /// A rectangular through-cut reached by rays through a major-arc wall.
    boolean_sketch_left_edge_cut_629 => left_edge_cut "boolean/sketch-left-edge-cut-629",
        19880.0, [[-50.44236016870565, -36.0, -38.1156556232511], [50.0, 35.0, 38.34292835052384]];
    /// A two-arc through-cut with the tool inside both cap outlines.
    boolean_sketch_left_edge_cut_637 => left_edge_cut "boolean/sketch-left-edge-cut-637",
        112491.06193096496, [[-50.0, -40.0, -41.0], [50.0, 40.0, 41.0]];
    /// Two adjacent plate walls meeting the tool at its corner cut.
    boolean_sketch_left_edge_cut_87 => tangent_lumps "boolean/sketch-left-edge-cut-87",
        [[[10.0, -25.0, 20.0], [50.0, -25.0, 20.0]], [[10.0, -24.0, 21.0], [50.0, -24.0, 21.0]]],
        [[10.0, -25.0, 14.0], [50.0, -20.0, 21.0]], None;
    /// Two opposite plate walls meeting the tool, one along its seam.
    boolean_sketch_left_edge_cut_205 => tangent_lumps "boolean/sketch-left-edge-cut-205",
        [[[-29.0, 46.0, -9.0], [-3.0, 46.0, -9.0]], [[-29.0, 50.0, -9.0], [-3.0, 50.0, -9.0]]],
        [[-29.0, 46.0, -33.0], [-3.0, 50.0, 14.0]], Some(1);
    /// Two opposite plate walls meeting the tool on a different sweep axis.
    boolean_sketch_left_edge_cut_645 => tangent_lumps "boolean/sketch-left-edge-cut-645",
        [[[-50.0, 12.0, -39.0], [-50.0, 12.0, -17.0]], [[-48.0, 12.0, -39.0], [-48.0, 12.0, -17.0]]],
        [[-50.0, 6.0, -39.0], [-48.0, 19.0, -17.0]], Some(1);
    /// Exact opposite contacts before and after translating both rotated operands.
    boolean_sketch_left_edge_cut_posed => custom "boolean/sketch-left-edge-cut-posed",
        sketch_left_edge_cut::assert_posed_tangent_lumps;
    /// The same solid as `through-hole` in another pose: both operands moved
    /// by one rigid motion before the cut.
    boolean_posed_through_hole => run "boolean/posed-through-hole";
    /// Two coaxial cylinders: the pair has no section curve, and the bore is
    /// the tool's wall reversed.
    boolean_coaxial_cut => run "boolean/coaxial-cut";
    /// Operands that share no material: the runner's degenerate path through
    /// `common`.
    boolean_disjoint_common => run "boolean/disjoint-common";
    /// A sliver: the top and bottom faces are a D of one straight edge and
    /// one arc under an eighth of a turn, which the checker's minimum
    /// discretisation once flattened to a chord (plan step 9).
    boolean_sliver_common => run "boolean/sliver-common";
    /// Two equal cylinders crossing at 90°: the Steinmetz solid. The two
    /// section ellipses cross each other at (0, ±R, 0), a section vertex no
    /// operand edge made, and each wall's lens through the seam is two
    /// faces. Open CASCADE also cuts an arc at the ellipse's parameter
    /// origin; the fixture states that convention in `analytic.counts_differ`.
    boolean_cross_cylinders_common => run "boolean/cross-cylinders-common";
    /// The same cylinders fused: each wall keeps its two pieces outside the
    /// other, meeting at the crossing vertices.
    boolean_cross_cylinders_fuse => run "boolean/cross-cylinders-fuse";
    /// The target minus the tool that is as wide as it: two lumps whose
    /// closures touch at the crossing vertices, copied per lump (ADR-0090).
    boolean_cross_cylinders_cut => run "boolean/cross-cylinders-cut";
    /// The common at ψ = 60°: ellipses of two different major radii still
    /// crossing at (0, ±R, 0), `16R³/(3 sin ψ)`.
    boolean_oblique_cross_common => run "boolean/oblique-cross-common";
    /// The Steinmetz solid with the tool's seam through a crossing vertex:
    /// the seam touches the target's wall there, and the touch landing on
    /// the section vertex cuts the seam. Open CASCADE's extra arc vertex is
    /// stated in `analytic.counts_differ`.
    boolean_seam_through_crossing_common => run "boolean/seam-through-crossing-common";
    /// The crossing-cylinder fuse with the second cylinder's seam turned to
    /// just beside a crossing vertex rather than through it: the same solid
    /// as at any turn, so the result is held to cross-cylinders-fuse's
    /// closed forms — which Open CASCADE misses in this band, stated in
    /// `analytic.measure_differs` (ADR-0015). The seam's touch is resolved
    /// into its crossings (ADR-0016) and the sliver between the seam and the
    /// two ellipses is decided by the transversal rule.
    boolean_seam_beside_crossing_fuse => run "boolean/seam-beside-crossing-fuse";
    /// The same fuse with the seam between one and two tolerances from the
    /// crossing vertex: its two crossings and that vertex are three points
    /// one vertex by closure, whose balls meet though no two lie within one
    /// tolerance, and its point is the seam's. The section edges' pcurves
    /// end on that vertex's own (u, v) on each face — the seam's pave on the
    /// turned wall — and the body is the one at −90°.
    boolean_seam_a_tolerance_from_crossing_fuse => run "boolean/seam-a-tolerance-from-crossing-fuse";
    /// flush-union's boxes a quarter of a tolerance into and away from each other, and four apart, fused: the flush union within the tolerance, two lumps beyond (ADR-0022).
    boolean_flush_union_band_ends => run "boolean/flush-union-band-ends";
    /// boss-flush's boss a quarter of a tolerance into and off its plate, and four off, fused (ADR-0022).
    boolean_boss_flush_band_ends => run "boolean/boss-flush-band-ends";
    /// pin-in-bore-fuse's pin a quarter of a tolerance out through and in off the bore's wall, and four in, fused (ADR-0022).
    boolean_pin_in_bore_fuse_band_ends => run "boolean/pin-in-bore-fuse-band-ends";
    /// coaxial-fuse's rod a quarter of a tolerance off the tube's axis either way, fused: the flush union (ADR-0022).
    boolean_coaxial_fuse_band_ends => run "boolean/coaxial-fuse-band-ends";
    /// coaxial-cut's tool a quarter of a tolerance and four off the shared axis (ADR-0022).
    boolean_coaxial_cut_band_ends => run "boolean/coaxial-cut-band-ends";
    /// tangent-cylinders-cut's tool four tolerances into and away from the target (ADR-0022).
    boolean_tangent_cylinders_cut_band_ends => run "boolean/tangent-cylinders-cut-band-ends";
    /// tangent-hole's hole four tolerances out through and in off the side face: a clean cut either way (ADR-0022).
    boolean_tangent_hole_band_ends => run "boolean/tangent-hole-band-ends";
    /// tangent-hole's hole a quarter of a tolerance out through and in off the side face: the contact's own refusal, BooleanReason::TangentContact (ADR-0022).
    boolean_tangent_hole_a_quarter_off => run "boolean/tangent-hole-a-quarter-off";
    /// tangent-outside-cut's tool four tolerances into and away from the plate, and turned half a tolerance about the contact's middle (ADR-0022).
    boolean_tangent_outside_cut_band_ends => run "boolean/tangent-outside-cut-band-ends";
    /// pipe-elbow-fuse's pipe a quarter of a tolerance into and away from the bend, a whole one in, and grown by half of one, fused (ADR-0022).
    boolean_pipe_elbow_fuse_band_ends => run "boolean/pipe-elbow-fuse-band-ends";
    /// edge-touching-fuse's boxes a quarter of a tolerance into each other and apart across their shared edge, and four apart, the first cut by the second (ADR-0022).
    boolean_edge_touching_band_ends => run "boolean/edge-touching-band-ends";
    /// flush-union's boxes four tolerances into each other, fused: one box with the 4e-7 strip where their side faces overlap kept as a face (ADR-0022).
    boolean_flush_union_four_into => run "boolean/flush-union-four-into";
    /// boss-flush's boss four tolerances into its plate, fused, held to its closed forms where Open CASCADE's own fuse is the far side (ADR-0022).
    boolean_boss_flush_four_into => run "boolean/boss-flush-four-into";
    /// pin-in-bore-fuse's pin four tolerances out through the bore's wall, fused: a lens 4e-7 proud of the wall (ADR-0022).
    boolean_pin_in_bore_four_out => run "boolean/pin-in-bore-four-out";
    /// coaxial-fuse's rod four tolerances off the tube's axis along +x, fused: a crescent hole 4e-7 wide, genus 1 (ADR-0022).
    boolean_coaxial_fuse_four_off => run "boolean/coaxial-fuse-four-off";
    /// coaxial-fuse's rod four tolerances off the tube's axis along −x, fused: the same crescent hole the other way (ADR-0022).
    boolean_coaxial_fuse_four_off_back => run "boolean/coaxial-fuse-four-off-back";
    /// tangent-cylinders-cut's tool a quarter of a tolerance into and away from the target: the target whole, as at the contact (ADR-0022).
    boolean_tangent_cylinders_a_quarter_off => run "boolean/tangent-cylinders-a-quarter-off";
    /// tangent-outside-cut's tool a quarter of a tolerance into and away from the plate: the plate whole, as at the contact (ADR-0022).
    boolean_tangent_outside_a_quarter_off => run "boolean/tangent-outside-a-quarter-off";
    /// edge-touching-fuse's boxes four tolerances into each other across their shared edge, the first cut by the second: a notch 4e-7 deep (ADR-0022).
    boolean_edge_touching_four_into => run "boolean/edge-touching-four-into";
    /// edge-touching-fuse's boxes, the second turned a tolerance about the shared edge's middle, cut: the tool's edge crosses the box's there, the section block along both edges at once is each face's boundary (ADR-0022).
    boolean_edge_touching_tilted_cut => run "boolean/edge-touching-tilted-cut";
    /// The common of the same cylinders with the seam just past two
    /// tolerances from the crossing vertex: its two crossings are vertices
    /// of their own, 3.1e-7 from that vertex, and the piece of the turned
    /// wall between them and the two ellipses is a sliver face a few
    /// tolerances across. The desired body is the Steinmetz solid at a
    /// generic turn.
    /// The ring torus mirrored in a plane beside it, through it and across it:
    /// Arris's mirror is clean and matches the oracle in every stage but the
    /// last, where its own reader refuses Open CASCADE's STEP of the mirrored
    /// A ball united with itself turned half a turn: one sphere under two
    /// frames, which the split leaves with a dangling face. A body mirrored
    /// through its centre is this case.
    #[ignore = "kernel bug: the face arrangement is not a subdivision, a section edge of f0 ends at a node nothing else reaches: coincident spheres under frames a half turn apart are not one surface to the split (docs/BACKLOG.md, coincident quadrics under different frames)"]
    regression_coincident_spheres_rotated_frame => run "regression/coincident-spheres-rotated-frame";
    /// ring.
    #[ignore = "L4 f0 no outer loop: the reader builds no outer loop for the torus face of Open CASCADE's STEP of a mirrored ring, whose torus frame is left-handed (docs/BACKLOG.md, a reader of left-handed surface frames)"]
    regression_mirror_torus_ring => run "regression/mirror-torus-ring";
    #[ignore = "L4, a loop of zero signed area: the sliver face between the seam's two crossings and the crossing vertex, three vertices a few tolerances apart, is kept and its (u, v) polygon does not resolve it (docs/BACKLOG.md, material a tolerance or two thick)"]
    regression_seam_two_tolerances_from_crossing_common => run "regression/seam-two-tolerances-from-crossing-common";
    /// A drill touching the main wall from inside, at a singular point of the
    /// traced section: the pave model makes the point one section vertex
    /// that ends both branches, and the main wall is left two pieces meeting
    /// only there — one shell touching itself at a point.
    #[ignore = "OpError::Degenerate, Reason::NonManifold naming the singular vertex: the main wall's two pieces meet only there, pinched between the drill's exits, a shell touching itself at a point that a manifold Solid does not hold; the desired body is a General one (docs/BACKLOG.md, a shell touching itself at a vertex)"]
    regression_singular_bore_cut => run "regression/singular-bore-cut";
    /// Case 216 of the differential's turned draw: a cylinder under a
    /// toroidal dome, revolved a full turn, its three circular edges filleted
    /// in one call. Arris builds one exact face per fillet (6/11/7, measures
    /// matching); Open CASCADE walks the dome's rim with fitted B-spline strips
    /// and a corner patch (12/23/13), held as `counts_differ`. What fails is the
    /// read-back of Open CASCADE's own STEP of it.
    #[ignore = "read-back: #773 on face #769: the pcurve fit still deviates by 2.4 with 3673 spans, the most it may use, on a strip of Open CASCADE's STEP of the blend (the seam edge of #139 reads since the 2026-10-04 reader fix; the differential's counts disagreement on this recipe is Open CASCADE's convention, not Arris's)"]
    regression_turned_dome_three_rim_fillet => run "regression/turned-dome-three-rim-fillet";
    /// A ball sliced by a face 3.7e-7 from its pole: not through the singular
    /// point and nearer than the sphere's (u, v) polygons resolve, refused by
    /// name rather than built.
    #[ignore = "Reason::BesideSingularity, a section passes the sphere's pole without running through it, nearer than the face's (u, v) resolves (docs/BACKLOG.md, polygons by span and chords in length)"]
    regression_ball_beside_pole_slice_cut => run "regression/ball-beside-pole-slice-cut";
    /// Two new arc-wall crossings lie near the ruling when the cap is just below it.
    #[ignore = "the near-cap crossing arrangement reports TangentContact"]
    regression_cad_recode_edge_vertex_contact_670_near_cap => run "regression/cad-recode-edge-vertex-contact-670-near-cap";
    /// A nonzero offset leaves material clearance or opens a gap at the tool corner.
    #[ignore = "the half-tolerance offsets leave selection on the plane and tool ruling"]
    regression_cad_recode_edge_vertex_contact_167_near_wall => custom "regression/cad-recode-edge-vertex-contact-167-near-wall",
        cad_recode_edge_vertex_contact::near_planar_corner_cut;
    /// A cube split by a plane that touches it along one vertical edge
    /// only: refused as no crossing, as a plane that misses is.
    #[ignore = "kernel bug: Fault::Split Dangling on the half-space's near face, the edge contact leaves a section edge nothing else reaches; the planar section faults with it (docs/BACKLOG.md, a plane touching a body along an edge)"]
    regression_box_edge_touching_split => run "regression/box-edge-touching-split";
    /// A cylinder split by an oblique plane that crosses it and touches its
    /// top circle at one point.
    #[ignore = "kernel bug: Internal, the face arrangement is not a subdivision, a section edge ends at a node nothing else reaches where the plane touches the rim at a point; the planar section faults with it (docs/BACKLOG.md, a plane touching a body's rim at a point)"]
    regression_cylinder_rim_touching_split => run "regression/cylinder-rim-touching-split";
    /// The script corpus's bottle-cap thread alone: a triangle 2.5 turns
    /// along a helix of pitch 3. The sweep builds in a fraction of a
    /// second; the checker at `Full` takes minutes on its NURBS faces
    /// against each other. The desired run checks it green in seconds.
    #[ignore = "slow: the checker's Full S5 marches the swept thread's NURBS x NURBS face pairs for minutes (spline_nurbs::isolate under Marcher::boundary_seeds), past the fast profile's 8 min on a shared machine (docs/BACKLOG.md, check-full-of-a-swept-thread-takes-minutes)"]
    regression_swept_thread_full_check_slow => run "regression/swept-thread-full-check-slow";

    /// flush-union's second box a tolerance off the shared face: moved away, into the first, or turned about the face's middle line.
    #[ignore = "Fault::Split EmptySubEdge, Fault::CommonBlock, Fault::Split Turn, and plane against plane Unsupported a hair off parallel (docs/BACKLOG.md, ADR-0022)"]
    regression_flush_union_a_tolerance_off => run "regression/flush-union-a-tolerance-off";
    /// boss-flush's boss turned about a diameter of its cap by a quarter of a tolerance, or two.
    #[ignore = "plane against plane Unsupported a hair off parallel; beyond it Fault::Split, a section edge ends at a node nothing else reaches (docs/BACKLOG.md, ADR-0022)"]
    regression_boss_flush_tilted => run "regression/boss-flush-tilted";
    /// A boss lifted a tolerance off its plate, posed: the union fails the checker.
    #[ignore = "plane against plane Unsupported a hair off parallel once posed; the survey built the same pair into a union that fails the checker (docs/BACKLOG.md, ADR-0022)"]
    regression_boss_flush_posed_gap_fuse => run "regression/boss-flush-posed-gap-fuse";
    /// pin-in-bore-fuse's pin a tolerance or two out through the bore's wall, turned, or grown.
    #[ignore = "Fault::Split Dangling and NoInterior, and a union that fails the checker (docs/BACKLOG.md, ADR-0022)"]
    regression_pin_in_bore_a_tolerance_off => run "regression/pin-in-bore-a-tolerance-off";
    /// coaxial-fuse's rod a tolerance or two off the tube's axis, turned about its middle, or grown.
    #[ignore = "Fault::CommonBlock, Fault::Split NoInterior and Dangling, Fault::Builder EdgeUses, circle against plane Unsupported (docs/BACKLOG.md, ADR-0022)"]
    regression_coaxial_fuse_a_tolerance_off => run "regression/coaxial-fuse-a-tolerance-off";
    /// A rod filling a tube's bore, turned a quarter of a tolerance: a section edge crosses a seam.
    #[ignore = "Fault::Seam, a section edge crosses a seam without a pave there (docs/BACKLOG.md, ADR-0022)"]
    regression_coaxial_fuse_tilted_seam => run "regression/coaxial-fuse-tilted-seam";
    /// A rod filling a tube's bore, turned a quarter of a tolerance: a cylinder is placed with no frame.
    #[ignore = "Fault::Geometry, a degenerate cylinder surface with a non-finite frame (docs/BACKLOG.md, ADR-0022)"]
    regression_coaxial_fuse_tilted_frame => run "regression/coaxial-fuse-tilted-frame";
    /// tangent-cylinders-cut's tool a tolerance into the target, or turned two about the contact's middle.
    #[ignore = "Fault::Split, a section edge ends at a node nothing else reaches (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_cylinders_a_tolerance_in => run "regression/tangent-cylinders-a-tolerance-in";
    /// tangent-cylinders-cut's operands two tolerances into each other, intersected: a sliver the oracle builds no solid of.
    #[ignore = "the common fails the checker, a panic in a debug build: L4, sliver loops of zero signed area, where the desired is a refusal (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_cylinders_overlap_common => run "regression/tangent-cylinders-overlap-common";
    /// tangent-cylinders-fuse's tool turned a tolerance and a half about the contact's middle.
    #[ignore = "Fault::Lumps, two shells of the result meet, where the desired is TangentContact (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_cylinders_tilted_fuse => run "regression/tangent-cylinders-tilted-fuse";
    /// The bridge joins both lumps while the old walls still touch along the ruling.
    #[ignore = "the fuse builds with the ruling retained in one lump, where ADR-0088 requires TangentContact"]
    regression_fuse_cylinder_bridge_over_tangent_pair_exposed => run "regression/fuse-cylinder-bridge-over-tangent-pair-exposed";
    /// tangent-hole's operands fused, at the contact and a tolerance out: the section circle is tangent to the top face's edge.
    #[ignore = "Fault::Builder EdgeUses, where the desired is TangentContact (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_hole_fuse => run "regression/tangent-hole-fuse";
    /// tangent-hole's hole a tolerance and a half out through the side face, or turned about the contact's middle.
    #[ignore = "Fault::Split NoInterior and Dangling, plane against cylinder Unsupported, where the desired is TangentContact (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_hole_a_tolerance_out => run "regression/tangent-hole-a-tolerance-out";
    /// A blind hole touching a side face, turned a tolerance, posed: a body the checker refuses.
    #[ignore = "a body where TangentContact is desired, which S5 refuses: two faces intersect away from their shared edges (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_hole_tilted_posed_cut => run "regression/tangent-hole-tilted-posed-cut";
    /// tangent-outside-cut's tool a tolerance into the plate, or turned a quarter or a half about the contact's middle.
    #[ignore = "Fault::Split NoInterior and Dangling, and a section fit that still deviates at its most spans (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_outside_a_tolerance_in => run "regression/tangent-outside-a-tolerance-in";
    /// A cylinder touching a box face from outside, grown a tolerance, intersected: a hole of the arrangement in no region.
    #[ignore = "Fault::Split Hole, where the desired is a refusal (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_outside_grown_common => run "regression/tangent-outside-grown-common";
    /// A cylinder touching a box face from outside, turned four tolerances, posed, intersected: a sliver the checker refuses.
    #[ignore = "a body where a refusal is desired, which B1 refuses: no outer shell (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_outside_tilted_posed_common => run "regression/tangent-outside-tilted-posed-common";
    /// A cylinder touching a box face from outside, turned a quarter of a tolerance, posed, fused.
    #[ignore = "Fault::Geometry, the section fit still deviates by 1.7e-7 (at step 1 the ellipse section off its surfaces by 1.2e-7), where the desired is TangentContact (docs/BACKLOG.md, ADR-0022)"]
    regression_tangent_outside_tilted_posed_fuse => run "regression/tangent-outside-tilted-posed-fuse";
    /// pipe-elbow-fuse's pipe a tolerance or so into the bend, turned about its cap's middle, or grown.
    #[ignore = "Fault::CommonBlock, Fault::Split Turn, torus sections called degenerate (Fault::Geometry), plane against plane and circle against plane Unsupported (docs/BACKLOG.md, ADR-0022)"]
    regression_pipe_elbow_a_tolerance_off => run "regression/pipe-elbow-a-tolerance-off";
    /// A pipe pushed a tolerance into its bend, posed: a fit's normal equations are singular.
    #[ignore = "Fault::Split, a cycle does not turn once; the survey built the same pair into a fit whose normal equations are singular (docs/BACKLOG.md, ADR-0022)"]
    regression_pipe_elbow_posed_fuse => run "regression/pipe-elbow-posed-fuse";
    /// Two boxes touching along an edge, the second turned half a tolerance, posed, cut.
    #[ignore = "one vertex too many (10/14): the edges cross at a grazing angle and the crossing's hits, scattered along the edge by the rounding over it, are two vertices (docs/BACKLOG.md, a hair off parallel; ADR-0022)"]
    regression_edge_touching_tilted_posed_cut => run "regression/edge-touching-tilted-posed-cut";
    /// A tilted cylinder less a slab whose rectangle crosses its section on
    /// all four sides (prop::recipe's draw, shrunk).
    boolean_tilted_cylinder_slot_cut => run "boolean/tilted-cylinder-slot-cut";
    /// A disc in common with a pin crossing its wall, fused with a parallel
    /// thinner disc (prop::recipe's draw, shrunk).
    boolean_pin_at_disc_rim_common_fuse => run "boolean/pin-at-disc-rim-common-fuse";
    /// A cylinder fused with a revolved profile, less a posed extrusion (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "the cut's result fails the checker's L5 (a loop intersects itself) (docs/BACKLOG.md, the differential's findings)"]
    regression_revolve_fuse_extrude_cut_loop_crosses_itself => run "regression/revolve-fuse-extrude-cut-loop-crosses-itself";
    /// A revolved profile fused with a posed cylinder and then an extrusion (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "one shell and three faces fewer than Open CASCADE's: a cavity is missing (docs/BACKLOG.md, the differential's findings)"]
    regression_revolve_cylinder_extrude_fuse_misses_a_shell => run "regression/revolve-cylinder-extrude-fuse-misses-a-shell";
    /// A revolved sketch fused with an extrusion and cut by a second one,
    /// drawn by the differential on a nightly seed (`e4bc2ddf…`, case 757)
    /// and shrunk: its section curves carry knots a rounding apart, which a
    /// knot rule refusing them turned into the checker's S5 on a cone face
    /// against a cylinder face.
    boolean_revolve_extrude_fuse_cut_rounding_knots => run "boolean/revolve-extrude-fuse-cut-rounding-knots";
    /// A full revolve less an elliptic extrusion (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "more faces, edges and vertices than Open CASCADE's (docs/BACKLOG.md, the differential's findings)"]
    regression_revolve_cut_by_extrusion_extra_faces => run "regression/revolve-cut-by-extrusion-extra-faces";
    /// A revolved profile fused with a posed box (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "the tessellation at chord 1e-3 is not closed (docs/BACKLOG.md, the differential's findings)"]
    regression_revolve_box_fuse_mesh_not_closed => run "regression/revolve-box-fuse-mesh-not-closed";
    /// Three posed cylinders fused in turn (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "the second fuse returns OpError::Internal(Split) (docs/BACKLOG.md, the differential's findings)"]
    regression_three_cylinders_fuse_split_fault => run "regression/three-cylinders-fuse-split-fault";
    /// A plate with a through hole intersected with a box whose face is tangent to the hole's wall off its seam, the box away from the hole.
    #[ignore = "Fault::Split Dangling, the section line tangent to the hole's rim at its block's midpoint dropped, where the desired common is the 7 by 20 by 5 block (docs/BACKLOG.md, a section block touching a face's boundary at its midpoint)"]
    regression_tangent_hole_rim_midpoint_common => run "regression/tangent-hole-rim-midpoint-common";
    /// A mirrored revolve and a mirrored extrusion intersected with a posed cylinder in turn (the differential's draw, shrunk; CI run 36786571173).
    #[ignore = "the second common returns OpError::Internal(Seam) (docs/BACKLOG.md, the differential's findings)"]
    regression_mirrored_revolve_common_seam_fault => run "regression/mirrored-revolve-common-seam-fault";
    /// A box, a revolved profile and a chamfered cylinder fused in turn (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "a fuse returns OpError::Internal(Geometry) (docs/BACKLOG.md, the differential's findings)"]
    regression_box_revolve_cylinder_chamfer_fuse_geometry_fault => run "regression/box-revolve-cylinder-chamfer-fuse-geometry-fault";
    /// A box, a revolved profile and a cylinder fused in turn (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "a fuse returns OpError::Internal(Lumps) (docs/BACKLOG.md, the differential's findings)"]
    regression_box_revolve_cylinder_fuse_lumps_fault => run "regression/box-revolve-cylinder-fuse-lumps-fault";
    /// A box in common with a revolved profile, fused with a cylinder (the differential's draw, shrunk; ADR-0024 step
    /// 5b).
    #[ignore = "a boolean returns OpError::Internal(Builder) (docs/BACKLOG.md, the differential's findings)"]
    regression_box_revolve_cylinder_common_fuse_builder_fault => run "regression/box-revolve-cylinder-common-fuse-builder-fault";
    /// Three revolves and extrusions fused in one call (the multi-tool
    /// differential's case 46, shrunk): Arris's result has three shells
    /// and 46 faces where Open CASCADE's has two and 55.
    #[ignore = "counts differ from Open CASCADE's multi-tool fuse: 3 shells and 46 faces against 2 and 55 (docs/BACKLOG.md)"]
    regression_multi_tool_fuse_counts_differ => run "regression/multi-tool-fuse-counts-differ";
    /// A cylinder, a box and three revolves fused in one call (the multi-tool
    /// differential's case 46 of the fixed seed at 1000 recipes, shrunk):
    /// the shells agree at three and Arris's result has 54 faces where Open
    /// CASCADE's has 84.
    #[ignore = "counts differ from Open CASCADE's multi-tool fuse: 54 faces against 84, the shells agreeing (docs/BACKLOG.md, a multi-tool fuse with fewer faces than Open CASCADE's)"]
    regression_multi_tool_fuse_fewer_faces => run "regression/multi-tool-fuse-fewer-faces";
    /// A full revolve cut in one call by a box and an extrusion (the
    /// multi-tool differential's case 230 of the fixed seed at 256 recipes,
    /// shrunk): the faces agree at 26 and Arris's result has one vertex,
    /// one edge and two loops more than Open CASCADE's.
    #[ignore = "counts differ from Open CASCADE's multi-tool cut: 45/73/26/32 against 44/72/26/30 (docs/BACKLOG.md, a revolve cut by a box and an extrusion)"]
    regression_revolve_cut_many_box_extrusion_counts_differ => run "regression/revolve-cut-many-box-extrusion-counts-differ";
    /// A pentagonal prism cut in one call by a cylinder through it that
    /// crosses a side face and a box overlapping the cylinder (the multi-tool
    /// differential's case 428 of the fixed seed at 1000 recipes, shrunk): the
    /// cut returns `OpError::Internal(Builder)`, where the chain of the two
    /// cuts builds.
    #[ignore = "a multi-tool cut of a prism by an overlapping cylinder and box returns OpError::Internal(Builder), an edge with one coedge; the chain of the two cuts builds (docs/BACKLOG.md, a multi-tool cut of a prism by an overlapping cylinder and box)"]
    regression_cut_many_prism_cylinder_box_builder_fault => run "regression/cut-many-prism-cylinder-box-builder-fault";
    /// A cylinder cut in one call by a skew cylinder and a thin one along x,
    /// its bottom rim filleted at 0.05 (the multi-tool result property's
    /// shards 2 and 3 at the fixed seed and 1000 cases, shrunk): the body
    /// fails the checker at L5, a face's two loops crossing, and the
    /// chamfer of the same edge fails the same way.
    #[ignore = "kernel bug: a fillet and a chamfer of a rim of a multi-tool cut fail the checker at L5 (docs/BACKLOG.md, a blend of a multi-tool cut's rim)"]
    regression_cut_many_cylinder_rim_fillet_not_clean => run "regression/cut-many-cylinder-rim-fillet-not-clean";
    /// A cylinder in a skew pose cut in one call by two thin skew cylinders,
    /// the ellipse one tool leaves on its side filleted at 0.05 (the
    /// multi-tool result property's shard 3 at the fixed seed and 1000
    /// cases, shrunk): the counts agree, the volume is 2.0e-4 above Open
    /// CASCADE's, 0.34% of what the blend removes, and the area 3.9e-3.
    #[ignore = "a fillet of an ellipse edge of a multi-tool cut measures 5.1e-8 relative above Open CASCADE's volume, not yet known which walked blend is nearer (docs/BACKLOG.md, a fillet of a multi-tool cut's ellipse edge)"]
    regression_cut_many_cylinder_ellipse_fillet_measure_differs => run "regression/cut-many-cylinder-ellipse-fillet-measure-differs";
    /// A box cut in one call by two skew cylinders that meet inside it, its
    /// first face pressed out by 0.05 (the multi-tool result property's shard
    /// 1 at the fixed seed and 1000 cases, shrunk): `offset_faces` returns a
    /// body that fails the checker at V2, V3 and L2.
    #[ignore = "kernel bug: offset_faces of a multi-tool cut's face fails the checker at V2, V3 and L2, 3.8e-2 and 8.6e-3 (docs/BACKLOG.md, an offset of a multi-tool cut's face)"]
    regression_cut_many_two_skew_cylinders_offset_checker_fault => run "regression/cut-many-two-skew-cylinders-offset-checker-fault";
    /// A square less a quarter disc, extruded and cut by a box inside it:
    /// the arc is tangent to both lines it meets, so each cap's loop has two
    /// cusps, each a turn of +π round its spike (ADR-0026 §4, the battery's
    /// CTC-04 and FTC-06).
    boolean_spandrel_cavity_cut => run "boolean/spandrel-cavity-cut";
    /// NIST's CTC-04 cut by a speck of a box: its plane f393, bounded by
    /// B-spline edges that leave a line tangent to it, has two cusps, and
    /// splits into one piece that turns once (ADR-0026 §4).
    boolean_nist_ctc_04_face_arrangement_turn => run "boolean/nist-ctc-04-face-arrangement-turn";
    /// NIST's FTC-06 cut by a speck of a box: its plane f0, whose loop runs
    /// between small blends tangent to its lines, has ten cusps, and splits
    /// into one piece that turns once; its counts are its own reading's,
    /// Open CASCADE's healed (ADR-0026 §3, §4).
    boolean_nist_ftc_06_face_arrangement_turn => run "boolean/nist-ftc-06-face-arrangement-turn";
    /// An all-NURBS box cut by a box inside it: the tool's faces are
    /// classified by a ray against NURBS faces, which has no closed form, and
    /// the boolean refuses the pair by name, the NURBS cycle's count
    /// (ADR-0026 §5) — the battery's every cut and drill of FTC-07 and
    /// FTC-10.
    boolean_nurbs_box_cavity_cut => run "boolean/nurbs-box-cavity-cut";
    /// NIST's CTC-05 AP203 solid cut by its battery's box: a plane across
    /// a rational B-spline face of degree (3, 2), traced in the face's own
    /// (u, v) (ADR-0061).
    boolean_nist_ctc_05_ap203_box_cut_nurbs_plane => run "boolean/nist-ctc-05-ap203-box-cut-nurbs-plane";
    /// Its AP242 e1 edition: the same face as one rational Bézier patch.
    boolean_nist_ctc_05_ap242_box_cut_nurbs_plane => run "boolean/nist-ctc-05-ap242-box-cut-nurbs-plane";
    /// A box less the B-spline twin of a cylinder: the top and bottom
    /// planes meet a NURBS wall (ADR-0061).
    boolean_nurbs_cylinder_tool_through_hole_cut => run "boolean/nurbs-cylinder-tool-through-hole-cut";
    /// The B-spline twin of a box drilled by an analytic cylinder: NURBS
    /// planes meet a cylinder.
    boolean_nurbs_plate_drilled_cut => run "boolean/nurbs-plate-drilled-cut";
    /// A free-form bicubic dome fused with a box: planes across a patch
    /// of 2 × 2 spans.
    boolean_nurbs_bicubic_dome_fuse => run "boolean/nurbs-bicubic-dome-fuse";
    /// The B-spline twin of a plate bored by three cylinders in one call.
    boolean_nurbs_plate_three_bores_cut_many => run "boolean/nurbs-plate-three-bores-cut-many";
    /// A tee of equal radii: the branch's rim circle touches the main wall
    /// exactly at the two crossing vertices, and each touch cuts the rim
    /// there.
    boolean_tee_fuse => run "boolean/tee-fuse";
    /// A tee of unequal radii: the branch's wall meets the main wall in one
    /// traced loop, one periodic fitted curve paved once where the branch's
    /// seam pierces the main wall (ADR-0018).
    boolean_tee_unequal_fuse => run "boolean/tee-unequal-fuse";
    /// The same operands' cut: a pocket opening through the main wall along
    /// the loop.
    boolean_tee_unequal_cut => run "boolean/tee-unequal-cut";
    /// The same operands' common: the branch inside the main.
    boolean_tee_unequal_common => run "boolean/tee-unequal-common";
    /// A drill on a skew axis breaking out of the main cylinder's side: one
    /// traced loop, a notch.
    boolean_skew_hole_cut => run "boolean/skew-hole-cut";
    /// A drill on a skew axis inside the main cylinder: two traced loops, a
    /// bore, genus 1.
    boolean_skew_bore_cut => run "boolean/skew-bore-cut";
    /// A slot across the fused tee's junction: the box's planes cross the
    /// tee's fitted edge (ADR-0018) in four section vertices, found by the
    /// NURBS curve against a plane, and every edge stays at its faces'
    /// tolerance.
    boolean_tee_unequal_slot_cut => run "boolean/tee-unequal-slot-cut";
    /// A drill through the fused tee's junction: its wall meets both walls in
    /// traced loops that cross the tee's fitted edge, found by the NURBS
    /// curve against a cylinder.
    boolean_tee_unequal_drill_cut => run "boolean/tee-unequal-drill-cut";
    /// The consumer's cylinder − cylinder transversal probe in its own units:
    /// two parallel walls meeting in two rulings, `(πr² − lens)·h =
    /// 2.2079e-5`.
    boolean_parallel_cylinders_cut => run "boolean/parallel-cylinders-cut";
    /// The same operands' common: the lens prism.
    boolean_parallel_cylinders_common => run "boolean/parallel-cylinders-common";
    /// The same operands fused, and flush: the rim circles crossing on the
    /// coincident caps at the rulings' ends.
    boolean_parallel_cylinders_fuse => run "boolean/parallel-cylinders-fuse";
    /// A ruling on the target's seam: that block is the seam edge, not a
    /// section edge.
    boolean_parallel_cylinders_seam => run "boolean/parallel-cylinders-seam";
    /// Two walls touching from outside along a ruling: the curvature rule puts
    /// each outside the other, and the cut is the target with every id kept.
    /// Open CASCADE imprints the ruling (`analytic.counts_differ`).
    boolean_tangent_cylinders_cut => run "boolean/tangent-cylinders-cut";
    /// The same operands fused: both walls survive through the contact
    /// in two lumps of one solid (ADR-0088).
    boolean_tangent_cylinders_fuse => run "boolean/tangent-cylinders-fuse";
    /// A bridge between two touching lumps leaves a short slit above it.
    boolean_touching_cylinders_short_slit => run "boolean/touching-cylinders-short-slit";
    /// The same short slit from a single fuse of the three solids.
    boolean_touching_cylinders_short_slit_many => run "boolean/touching-cylinders-short-slit-many";
    /// Two tangent cylinders with flush caps, whose rims touch at both ends.
    boolean_fuse_cylinders_tangent_equal_height => run "boolean/fuse-cylinders-tangent-equal-height";
    /// The bridge overlaps both touching cylinders and meets their contact ruling.
    boolean_fuse_cylinder_bridge_over_tangent_pair => custom "boolean/fuse-cylinder-bridge-over-tangent-pair",
        cylinder_bridge::contact_ruling;
    /// A joint rigid motion preserves the inherited seam at the ruling.
    boolean_fuse_cylinder_bridge_over_tangent_pair_posed => custom "boolean/fuse-cylinder-bridge-over-tangent-pair-posed",
        cylinder_bridge::shared_ruling;
    /// Independent seam rotations leave the two wall sections to share an edge.
    boolean_fuse_cylinder_bridge_over_tangent_pair_moved_seams => custom "boolean/fuse-cylinder-bridge-over-tangent-pair-moved-seams",
        cylinder_bridge::shared_ruling;
    /// The bridge as the first operand still reuses the inherited seam.
    boolean_fuse_cylinder_bridge_over_tangent_pair_reversed => custom "boolean/fuse-cylinder-bridge-over-tangent-pair-reversed",
        cylinder_bridge::shared_ruling;
    /// The bridge contains the ruling in its interior at mid-height.
    boolean_fuse_cylinder_bridge_over_tangent_pair_covered => custom "boolean/fuse-cylinder-bridge-over-tangent-pair-covered",
        cylinder_bridge::covered;
    /// A centred box whose side touches a cylinder between two box edges.
    boolean_fuse_box_cylinder_tangent_side => run "boolean/fuse-box-cylinder-tangent-side";
    /// Cutting the hinge barrel from the plate keeps the plate whole.
    boolean_cut_box_cylinder_tangent_side => run "boolean/cut-box-cylinder-tangent-side";
    /// Cutting the hinge plate from the barrel keeps the barrel whole.
    boolean_cut_cylinder_box_tangent_side => run "boolean/cut-cylinder-box-tangent-side";
    /// The hinge's common is Empty even though the parts touch along a ruling.
    boolean_common_box_cylinder_tangent_side => run "boolean/common-box-cylinder-tangent-side";
    /// A pin touching a bore's wall from inside: the pin's wall is inside the
    /// bore, and the fuse is the bore with every id kept.
    boolean_pin_in_bore_fuse => run "boolean/pin-in-bore-fuse";
    /// The pin cut from the bore: both walls survive through the contact,
    /// `BooleanReason::TangentContact`.
    boolean_pin_in_bore_cut => run "boolean/pin-in-bore-cut";
    /// Two short cylinders crossing at 30°: each of the tool's cap planes cuts
    /// the target's wall in an ellipse coplanar with the tool's rim circle, and
    /// whether that rim lies along the ellipse is decided without the quartic.
    boolean_short_cross_cylinders_fuse => run "boolean/short-cross-cylinders-fuse";
    /// A box with an elliptic cylinder cut through it: an elliptic-cylinder
    /// operand face (ADR-0014).
    boolean_elliptic_operand_cut => run "boolean/elliptic-operand-cut";
    /// Two elliptic prisms crossing at right angles, fused: an elliptic
    /// cylinder on both operands, meeting in the two conics the unit
    /// Steinmetz solid's planes pull back to.
    boolean_elliptic_cross_fuse => run "boolean/elliptic-cross-fuse";
    /// A bored frustum cut by a tilted half-space: a whole ellipse on the
    /// cone, its pcurve fitted over the cone's own projection (ADR-0021).
    boolean_frustum_oblique_cut => run "boolean/frustum-oblique-cut";
    /// A slot cut past the same frustum: three planes parallel to the cone's
    /// axis, each meeting it in an exact hyperbola (ADR-0018).
    boolean_frustum_slot_cut => run "boolean/frustum-slot-cut";
    /// A drill across the same frustum's wall: a cone and a cylinder on skew
    /// axes, two traced and fitted quartic loops (ADR-0018, ADR-0019).
    boolean_frustum_cross_drill_cut => run "boolean/frustum-cross-drill-cut";
    /// A boss chamfered and then slotted: the cone Arris made taken back as
    /// a boolean operand, which is the closure ADR-0020 is about.
    boolean_chamfered_boss_slot_cut => run "boolean/chamfered-boss-slot-cut";
    /// A ball with a box's corner cut out of it: three small circles on a
    /// whole sphere face, each pcurve fitted over the sphere's own projection.
    boolean_ball_corner_cut => run "boolean/ball-corner-cut";
    /// A drill through a ball beside its axis: a sphere and a cylinder on
    /// skew axes, two traced loops.
    boolean_ball_offset_drill_cut => run "boolean/ball-offset-drill-cut";
    /// A bar through a ball that swallows one of its poles: the section loop
    /// winds once round `u`, from the seam back to the seam, and ends there
    /// at a latitude where a tolerance is a wide step in `u`.
    boolean_ball_polar_drill_cut => run "boolean/ball-polar-drill-cut";
    /// Two balls revolved about different axes, in common: a lens between
    /// two sphere faces meeting in one circle.
    boolean_ball_ball_common => run "boolean/ball-ball-common";
    /// A ring and a slab parallel to its axis, in common: two spiric ovals,
    /// each across both of the torus's seams.
    boolean_ring_slab_common => run "boolean/ring-slab-common";
    /// A ring in common with a block at a general pose: closed toric
    /// sections cut by the block's edges into blocks, one of which wraps
    /// past the end of its periodic knots — on a plane, whose exact pcurve
    /// carries those knots.
    boolean_ring_corner_common => run "boolean/ring-corner-common";
    /// A pin drilled through a ring's tube: a torus and a cylinder, two
    /// traced loops in the torus's own parameter plane (ADR-0019).
    boolean_ring_pin_cut => run "boolean/ring-pin-cut";
    /// A boss filleted at its base and then drilled through the blend: the
    /// torus Arris made taken back as a boolean operand (ADR-0020).
    boolean_filleted_boss_drill_cut => run "boolean/filleted-boss-drill-cut";
    /// A cube's corner filleted and then notched: a fillet's cylinders and
    /// its corner sphere cut after they were made (ADR-0020).
    boolean_filleted_corner_notch_cut => run "boolean/filleted-corner-notch-cut";
    /// A cone sliced by a plane through its apex: two rulings ending at the
    /// operand's singular vertex, which paves them (ADR-0021).
    boolean_cone_apex_slice_cut => run "boolean/cone-apex-slice-cut";
    /// A ball sliced by an oblique plane through a pole: a small circle
    /// through the sphere's singular vertex, split there (ADR-0021).
    boolean_ball_pole_slice_cut => run "boolean/ball-pole-slice-cut";
    /// The same slice turned 2e-4 of a radian off the seam's meridian: the
    /// circle crosses the seam again 1.8e-4 from the pole, found at the
    /// model's smallest distance, and its block between the two crossings is
    /// the seam's piece, not a section edge.
    boolean_pole_slice_beside_seam_cut => run "boolean/pole-slice-beside-seam-cut";
    /// A stub leaving a frustum through its cone wall, cut and then fused
    /// back: the restoring fuse traces the cone and the stub's wall over
    /// another region than the cut did, and the cut's section edge, on the
    /// cone and the bore, is along the fuse's own section by the surfaces,
    /// never by comparing two splines.
    boolean_frustum_stub_cut_then_fuse => run "boolean/frustum-stub-cut-then-fuse";
    /// A ball cut from a bar whose wall it meets at about 5° where the
    /// section leaves the cap: the checker's own fit of that grazing section,
    /// traced over the faces' boxes, and the edge's are each held to the one
    /// exact branch, so they lie within half a tolerance of each other and
    /// S5 finds every sample of its curve on the shared edge.
    boolean_grazing_ball_bar_cut => run "boolean/grazing-ball-bar-cut";
    /// A drill whose wall runs through both of a ball's poles: two traced
    /// loops, each through a singular vertex of the sphere.
    boolean_ball_pole_drill_cut => run "boolean/ball-pole-drill-cut";
    /// The rivet keeps the spindle's pole when its shank meets the flat base.
    boolean_torus_pole_rivet_fuse => run "boolean/torus-pole-rivet-fuse";
    /// A box's cutting plane crosses the spindle pole at an oblique angle.
    boolean_torus_pole_box_cut => run "boolean/torus-pole-box-cut";
    /// The common with a ball centred at the spindle pole keeps both poles.
    boolean_torus_pole_ball_common => run "boolean/torus-pole-ball-common";
    /// A ball and a cylinder whose flat end lies inside it, tilted off the
    /// ball's equator, the ball's frame turned half a turn: a bullet whose
    /// sphere face has two loops, the hole listed first, which STEP written
    /// and read back must keep inside its outer loop.
    boolean_ball_tilted_cylinder_common => run "boolean/ball-tilted-cylinder-common";
    /// A quarter bend fused with the straight pipe it runs into: the torus
    /// and the wall touch along the tube circle and cross in a quartic
    /// beside it, one `Meets` of both kinds.
    boolean_pipe_elbow_fuse => run "boolean/pipe-elbow-fuse";
    /// A ball cut from a bore of its radius: a contact along a closed curve
    /// interior to both faces, refused as a tangent contact.
    boolean_ball_in_bore_cut => run "boolean/ball-in-bore-cut";
    /// A cone in common with a ball through its apex on its axis: a circle
    /// and a point in one `Meets`.
    boolean_ball_on_apex_common => run "boolean/ball-on-apex-common";
    /// A notched circular profile whose sampled arc chord crosses the sloped
    /// notch. The analytic prism keeps the notch and has eight faces.
    sweep_assemble_notched_arc => run "sweep/assemble-notched-arc";
    /// The coarse polygon turns opposite to the curves of this thin prism.
    sweep_notched_arc_orientation => run "sweep/notched-arc-orientation";
    /// The valid hole lies entirely beyond the sampled arc chords.
    sweep_notched_arc_hole => run "sweep/notched-arc-hole";
    /// A rectangle with a circular hole extruded: `boolean/through-hole`'s
    /// solid and numbers by the other path.
    sweep_extrude_plate_with_hole => run "sweep/extrude-plate-with-hole";
    /// A stadium with a hole: two half-cylinder faces with no seam beside the
    /// seamed bore, their boxes apart so the checker decides every pair.
    sweep_extrude_slot => run "sweep/extrude-slot";
    /// The plate-with-hole profile on `z = 10` extruded down: the same solid
    /// again, the profile face on top keeping its frame.
    sweep_extrude_downward => run "sweep/extrude-downward";
    /// A full ellipse with a turned major axis extruded: one seamed elliptic
    /// cylinder between two planes, volume `π a b h` (ADR-0014).
    sweep_extrude_ellipse => run "sweep/extrude-ellipse";
    /// Two half-ellipses joined by lines: two elliptic-cylinder faces with no
    /// seam, their full sections crossing off the faces.
    sweep_extrude_elliptic_slot => run "sweep/extrude-elliptic-slot";
    /// A rectangle with an elliptic hole: the seamed elliptic bore inside
    /// four walls, `boolean/through-hole`'s counts.
    sweep_extrude_plate_elliptic_hole => run "sweep/extrude-plate-elliptic-hole";
    /// A slot with a hole extruded obliquely: elliptic-cylinder faces and bore.
    sweep_extrude_oblique_slot => run "sweep/extrude-oblique-slot";
    /// A rectangle revolved a full turn about z: two seamed walls and two
    /// annuli of two closed rises each — `boolean/coaxial-cut`'s solid by the
    /// other path.
    sweep_revolve_tube => run "sweep/revolve-tube";
    /// The same rectangle a quarter turn: two flat ends, every rise an arc.
    sweep_revolve_quarter => run "sweep/revolve-quarter";
    /// An L revolved 270°: the walls' (u, v) regions run past `π` with no
    /// seam, two annular sectors of one notch face each other.
    sweep_revolve_l_profile => run "sweep/revolve-l-profile";
    /// A full turn of a rectangle with a rectangular hole: the hole closes
    /// into a ring-shaped cavity, one lump of two shells.
    sweep_revolve_hollow_ring => run "sweep/revolve-hollow-ring";
    /// The consumer's rectangle with a side on the axis: a solid cylinder in
    /// a full turn, and in a quarter and three-quarter turn a sector whose
    /// flat ends share the edge on the axis — reflex there past half a turn.
    sweep_revolve_onto_axis => run "sweep/revolve-onto-axis";
    /// The same profile in the consumer's units: a full turn at a micrometre
    /// default tolerance, volume 2π.
    sweep_probe_revolve_onto_axis_m => run "sweep/probe-revolve-onto-axis-m";
    /// A rectangle on the axis with a notch cut in from it: in a full turn
    /// the notch closes into a void of the one lump, two shells from one
    /// loop; a quarter turn opens it onto the flat ends.
    sweep_revolve_notch_to_axis => run "sweep/revolve-notch-to-axis";
    /// A trapezoid revolved about z: a frustum less its bore, its cone
    /// narrowing along the axis and, in `widening`, widening; a quarter turn's
    /// flat ends meet the cone along a ruling (ADR-0008).
    sweep_revolve_frustum => run "sweep/revolve-frustum";
    /// An arc about the origin revolved a full turn: a spherical zone less
    /// its bore, S5 deciding the sphere against the annuli and the bore by the
    /// meridian arm (ADR-0008).
    sweep_revolve_barrel => run "sweep/revolve-barrel";
    /// A circle revolved about z: `sample::torus` as a revolve builds it, one
    /// face and one vertex; a quarter turn's discs cut the torus in its tube
    /// circles (ADR-0008).
    sweep_revolve_ring => run "sweep/revolve-ring";
    /// An ellipse revolved about z: Open CASCADE builds the elliptic torus
    /// and Arris refuses it, `SweepReason::EllipticRevolve` naming the segment,
    /// since the surface it would sweep has no variant (ADR-0014).
    sweep_revolve_ellipse => run "sweep/revolve-ellipse";
    /// The spindle arc starts on the axis and sweeps a torus face with a pole.
    sweep_revolve_spindle_arc_from_axis => run "sweep/revolve-spindle-arc-from-axis";
    /// The arc ends on the axis, including a circle almost centred on it.
    sweep_revolve_spindle_arc_to_axis => run "sweep/revolve-spindle-arc-to-axis";
    /// A shallow spindle meets the axis at a simple root close to the horn's double root.
    sweep_revolve_spindle_arc_near_horn => run "sweep/revolve-spindle-arc-near-horn";
    /// The arc's swept band stays away from the axis that its circle crosses.
    sweep_revolve_spindle_arc_clear_of_axis => run "sweep/revolve-spindle-arc-clear-of-axis";
    /// A path arc's terminal tangency closes at the horn pole.
    sweep_revolve_horn_arc_to_axis => run "sweep/revolve-horn-arc-to-axis";
    /// A slightly offset horn meridian still shares the pole and axis leg between the caps.
    sweep_revolve_horn_arc_near_axis => run "sweep/revolve-horn-arc-near-axis";
    /// The half-turn of a tangent circle has one axis pole and two flat caps.
    sweep_revolve_horn_torus_half_turn => run "sweep/revolve-horn-torus-half-turn";
    /// A quarter turn of a circle within tolerance of the axis seats one pole.
    sweep_revolve_horn_circle_near_axis => run "sweep/revolve-horn-circle-near-axis";
    /// The interior tangency names the second segment of the first loop.
    sweep_revolve_horn_arc_touches_axis_inside => run "sweep/revolve-horn-arc-touches-axis-inside";
    /// A square whose plane misses the arc's axis, along a quarter arc: no
    /// kind holds the faces, so they are fitted (ADR-0063).
    sweep_sweep_arc_tilted_profile => run "sweep/sweep-arc-tilted-profile";
    /// A circle along five helix turns under the axis as binormal: one
    /// fitted face, the screw's volume to the closed form.
    sweep_sweep_spring => run "sweep/sweep-spring";
    /// The helical spring cut by a box and split by a plane: NURBS × plane in cut and split.
    sweep_sweep_spring_cut_split => run "sweep/sweep-spring-cut-split";
    /// A triangle along three helix turns under the axis as binormal.
    sweep_sweep_thread => run "sweep/sweep-thread";
    /// The triangular thread of `sweep-thread` with its crest rail chamfered:
    /// an edge between two NURBS faces, a walked chamfer (ADR-0062).
    sweep_sweep_thread_chamfer => run "sweep/sweep-thread-chamfer";
    /// A rounded slot along a planar cubic under the rotation-minimising
    /// law: a NURBS span's frames by arc length.
    sweep_sweep_spline_handle => run "sweep/sweep-spline-handle";
    /// A circle centred on a non-planar cubic under the rotation-minimising
    /// law: the volume and area to the closed forms whatever the twist.
    sweep_sweep_spline_3d => run "sweep/sweep-spline-3d";
    /// A spline sweep bored through by a thinner spline sweep crossing it:
    /// two NURBS walls, the marched section paved on both.
    sweep_sweep_spline_cut_by_spline_sweep => run "sweep/sweep-spline-cut-by-spline-sweep";
    /// A circle along line, quarter arc, line in one plane: cylinder, torus, cylinder.
    sweep_sweep_pipe_l_bend => run "sweep/sweep-pipe-l-bend";
    /// Two perpendicular crossing L-bend pipes fused: cylinder × cylinder quartic.
    sweep_sweep_pipe_l_bend_cross_fuse => run "sweep/sweep-pipe-l-bend-cross-fuse";
    /// A rectangle with a hole along line, arc, arc, line: planes, cylinders, tori.
    sweep_sweep_rect_s_bend => run "sweep/sweep-rect-s-bend";
    /// The same with its four outer rail edges filleted: all analytic faces.
    sweep_sweep_rect_s_bend_fillet => run "sweep/sweep-rect-s-bend-fillet";
    /// A circle tilted 30 degrees off the path's normal along a line: the elliptic cylinder.
    /// Open CASCADE's area, 90 pi, is the circle's perimeter times the
    /// length; the oblique cylinder's is its projected ellipse's,
    /// 267.86322590949, which the exact build matches to 1e-15
    /// (`analytic.measure_differs`).
    sweep_sweep_oblique_circle => run "sweep/sweep-oblique-circle";
    /// A circle along a closed path of four arcs: a torus with no caps.
    sweep_sweep_ring => run "sweep/sweep-ring";
    /// A circle against a square lofted ruled: the circle split, degree-1 NURBS spans.
    loft_loft_circle_to_square => run "loft/loft-circle-to-square";
    /// The first BenchCAD bevel gear loft, with the original XY sections.
    loft_benchcad_bevel_gear_012513 => run "loft/benchcad-bevel-gear-012513";
    /// Two drawn helical gear sections on XZ planes, connected by ruled sides.
    loft_benchcad_helical_gear_009003 => run "loft/benchcad-helical-gear-009003";
    /// Three drawn helical gear sections through one quadratic loft span.
    loft_benchcad_helical_gear_004294 => run "loft/benchcad-helical-gear-004294";
    /// Three placed rectangles held to the pinned Gym measures and native replay.
    loft_gym_three_rectangles => custom "loft/gym-three-rectangles", explicit_loft::rectangles;
    /// Three placed concave tooth outlines held to the pinned Gym measures and native replay.
    loft_gym_three_tooth_outlines => custom "loft/gym-three-tooth-outlines", explicit_loft::tooth_outlines;
    /// A square lofted ruled to one turned 30 degrees: four twisted quads.
    loft_loft_twisted_square => run "loft/loft-twisted-square";
    /// The twisted loft with a slanted edge filleted: a walked stripe between
    /// two bilinear NURBS faces, its spine the marched section of their
    /// offsets (ADR-0062, ADR-0068).
    loft_loft_twisted_square_edge_fillet => run "loft/loft-twisted-square-edge-fillet";
    /// A hole in every section lofted ruled: planes outside, a cone in the bore.
    loft_loft_ring_to_ring => run "loft/loft-ring-to-ring";
    /// A rectangle, a circle started at its corners' angle and a wider rectangle
    /// lofted ruled: every side face NURBS, neighbours meeting along their shared edge only.
    loft_loft_rect_circle_rect_ruled => run "loft/loft-rect-circle-rect-ruled";
    /// A square lofted ruled to a smaller one: four planes.
    loft_loft_square_frustum => run "loft/loft-square-frustum";
    /// Coaxial circles lofted ruled: a cone.
    loft_loft_cone_frustum => run "loft/loft-cone-frustum";
    /// A circle, a rounded rectangle and a circle lofted smooth: one quadratic through three sections.
    loft_loft_duct => run "loft/loft-duct";
    /// Four circles round an axis lofted smooth and closed: a ring with no caps.
    loft_loft_closed_torus_like => run "loft/loft-closed-torus-like";
    /// One section: a loft needs two, refused as `LoftError::TooFewSections`.
    loft_loft_one_section => run "loft/loft-one-section";
    /// Two sections closed: a closed loft needs three, `TooFewSections`.
    loft_loft_closed_two_sections => run "loft/loft-closed-two-sections";
    /// A section with a hole against one without: `LoftError::LoopCount`.
    loft_loft_loop_count => run "loft/loft-loop-count";
    /// Two consecutive sections the same: `LoftError::Coincident`.
    loft_loft_coincident => run "loft/loft-coincident";
    /// The cone frustum drilled by a cylinder on its axis: the loft's exact cone as a cut's target.
    loft_loft_cone_frustum_drilled => run "loft/loft-cone-frustum-drilled";
    /// The smooth duct cut by a box: a NURBS wall against a plane.
    loft_loft_duct_cut_by_box => run "loft/loft-duct-cut-by-box";
    /// A smooth loft of circles fused with a spline sweep across it: two
    /// NURBS walls, the marched section paved on both.
    loft_loft_smooth_fuse_spline_sweep => run "loft/loft-smooth-fuse-spline-sweep";
    /// The common of two smooth lofts crossing at right angles: the marched
    /// section crosses both walls' seams.
    loft_loft_common_loft_across_seams => run "loft/loft-common-loft-across-seams";
    /// A slanted edge of the square frustum filleted: a blend between two exact planes.
    loft_loft_frustum_edge_fillet => run "loft/loft-frustum-edge-fillet";
    /// The square frustum fused with a box across its slant and top.
    loft_loft_frustum_fuse_box => run "loft/loft-frustum-fuse-box";
    /// A circle along a line then a line at a right angle: the path is not
    /// G1, so `OpError::Path` names the corner where Open CASCADE's pipe
    /// carries the profile through it (ADR-0063).
    sweep_sweep_path_corner => run "sweep/sweep-path-corner";
    /// A rectangle in a plane that holds the path's tangent:
    /// `SweepReason::ProfileAlongPath`, where Open CASCADE sweeps a flat
    /// body of no volume.
    sweep_sweep_profile_along_path => run "sweep/sweep-profile-along-path";
    /// A circle that reaches past a quarter arc's radius of curvature:
    /// `SweepReason::SweepFolds`, where Open CASCADE builds the self-crossing
    /// body.
    sweep_sweep_fold => run "sweep/sweep-fold";
    /// The same circle 0.05 inside the radius of curvature: it builds, a
    /// quarter turn of the disc about the arc's axis, to Pappus.
    sweep_sweep_fold_near_limit => run "sweep/sweep-fold-near-limit";
    /// A closed path of five tangent arcs whose frame comes back turned by
    /// its holonomy under the rotation-minimising law:
    /// `SweepReason::FrameDoesNotClose`.
    sweep_sweep_frame_does_not_close => run "sweep/sweep-frame-does-not-close";
    /// The consumer's 2-cube with one vertical edge filleted: a plane–plane
    /// blend, a cylinder between two circle ends (ADR-0007), at `r = 0.2`
    /// and at `r = 0.5`.
    blend_box_edge_fillet => run "blend/box-edge-fillet";
    /// The same solid rotated: a cap edge of the cube, the blend's ends on
    /// two side faces.
    blend_box_cap_edge_fillet => run "blend/box-cap-edge-fillet";
    /// The cube rotated about (1, 1, 1) and moved before the fillet: the
    /// same blend in an oblique pose, the edge and every probe named by the
    /// rotation's closed form.
    blend_box_posed_edge_fillet => run "blend/box-posed-edge-fillet";
    /// An extruded parallelogram's slanted top edge: the end faces are
    /// oblique to the edge, so each end trim is an ellipse arc with a fitted
    /// pcurve on the blend (the oblique-section rule).
    blend_box_oblique_end => run "blend/box-oblique-end";
    /// An extruded L's inner vertical edge: a concave plane–plane blend that
    /// adds material, its cylinder's axis in the notch and the blend face
    /// reversed against it.
    blend_l_inner_edge => run "blend/l-inner-edge";
    /// The L of `l-inner-edge` made by fusing two boxes, so each cap is two flush faces: the concave fillet ends at a vertex of four edges, one of them smooth (a flush fan). The first piece takes the region the end arc bounds, the corner edge's part from the vertex to its trim stays between the two, and the vertex survives.
    blend_flush_l_inner_fillet => run "blend/flush-l-inner-fillet";
    /// The same fused L, its inner edge chamfered.
    blend_flush_l_inner_chamfer => run "blend/flush-l-inner-chamfer";
    /// A convex edge of the fused L ending at its inner corner, where the cap's seam is smooth: a convex blend whose corner is a smooth edge is refused by name as VertexBlend, where Open CASCADE builds it.
    blend_convex_end_at_a_seam_vertex_blend => run "blend/convex-end-at-a-seam-vertex-blend";
    /// A box fused on the side of a cylinder made of two stacked coaxial cylinders: the concave edge ends on the flush cylinder pieces' circle, a fan on one cylinder, refused by name as VertexBlend, where Open CASCADE builds it.
    blend_flush_cylinder_pieces_vertex_blend => run "blend/flush-cylinder-pieces-vertex-blend";
    /// The L of two fused boxes with a short back leg: a fillet whose arc at r 0.5 runs past the leg's far vertex is refused by name as BlendTooLarge on the flush fan's first piece.
    blend_flush_fan_arc_past_its_wall => run "blend/flush-fan-arc-past-its-wall";
    /// A slab and a block on it, fused, the concave edge between the block's wall and the slab's top filleted into the front plane, which is two flush faces: the end is a flush fan of two pieces, as the fused L's.
    blend_flush_step_concave_fillet => run "blend/flush-step-concave-fillet";
    /// The same step, the concave edge chamfered.
    blend_flush_step_concave_chamfer => run "blend/flush-step-concave-chamfer";
    /// The hinge leaf shrunk: a plate fused with a half-buried cylinder, one join edge filleted, its end in the plane the plate's face and the cylinder's cap share, three flush pieces with a middle one left untouched.
    blend_knuckle_join_flush_end_fillet => run "blend/knuckle-join-flush-end-fillet";
    /// The cube's four vertical edges in one call: four disjoint blends, each
    /// cap edge cut at both its ends by two of them.
    blend_box_four_verticals => run "blend/box-four-verticals";
    /// The consumer's 2-cube with one vertical edge chamfered: a plane–plane
    /// chamfer, a plane between two segments on the caps, at `d = 0.2` and
    /// at `d = 0.5`.
    blend_box_edge_chamfer => run "blend/box-edge-chamfer";
    /// The cube's four vertical edges chamfered in one call.
    blend_box_four_vertical_chamfers => run "blend/box-four-vertical-chamfers";
    /// The miter's chamfer twin: a vertical and a cap edge at one corner, two
    /// chamfer planes meeting in a line, every face pair checked at `Full`.
    blend_box_corner_chamfers => run "blend/box-corner-chamfers";
    /// A second fillet on a filleted body: the extruded square's side edge
    /// 0–1, then 1–2 of that result, the two blends sharing the side face
    /// the first modified.
    blend_second_fillet => run "blend/second-fillet";
    /// The consumer's second-blend probe in its own units: the same two
    /// disjoint blends on a 0.1 m cube at a micrometre default tolerance.
    blend_probe_second_fillet_m => run "blend/probe-second-fillet-m";
    /// The consumer's probe of a vertical and a cap edge blended in one call,
    /// in the same units: the two blends share the side face x = 0 without
    /// meeting on it.
    blend_probe_cap_and_vertical_fillet_m => run "blend/probe-cap-and-vertical-fillet-m";
    /// A rise ending at a vertex of five edges, where a box stands on its
    /// corner on another's top edge: `BlendReason::VertexBlend`.
    blend_five_edge_vertex => run "blend/five-edge-vertex";
    /// Three fillets at one box corner: the sphere corner, an octant about
    /// the ball's centre tangent to the three cylinders, its pole a degenerate
    /// edge (ADR-0007). S5 decides the sphere against each cylinder and each
    /// plane by the meridian arm, so nothing is unchecked.
    blend_box_corner_three_fillets => run "blend/box-corner-three-fillets";
    /// Every edge of the cube filleted in one call: twelve cylinders and eight
    /// sphere corners, no face keeping a vertex of the box.
    blend_box_all_edges_fillet => run "blend/box-all-edges-fillet";
    /// Three chamfers at one box corner, meeting in a triangle.
    blend_box_corner_three_chamfers => run "blend/box-corner-three-chamfers";
    /// The miter: the vertical and the cap edge at one corner blended in one
    /// call, two cylinders meeting in the ellipse of their bisecting plane
    /// (ADR-0007). S5 decides the two blend cylinders by the equal-radius
    /// crossing arm, so the checker stage has nothing unchecked.
    blend_fillet_miter => run "blend/fillet-miter";
    /// Two fillets of a slanted prism's corner, the vertical edge at the
    /// parallelogram's acute vertex and its cap edge, whose dihedrals differ
    /// (ADR-0044): the ellipse of the two cylinders up to the cap's far
    /// contact, then the vertical's cylinder trimmed by the top face in a
    /// circle the top face takes, the third edge cut at its end — 12
    /// vertices, 18 edges and 8 faces, Open CASCADE's counts.
    blend_miter_unequal_dihedrals_fillet => run "blend/miter-unequal-dihedrals-fillet";
    /// The chamfer twin: the edges make unequal angles with the third edge, so
    /// the chamfers' line stops at `m` on the vertical's far contact and the
    /// cap chamfer, the wider, runs on in a chord across the slanted face, which
    /// takes it; the third edge is cut at its end (ADR-0044) — Open CASCADE's 12
    /// vertices, 18 edges and 8 faces.
    blend_miter_unequal_dihedrals_chamfer => run "blend/miter-unequal-dihedrals-chamfer";
    /// Two nearly parallel sprocket tooth chamfers whose cap contacts meet
    /// within both runs.
    blend_benchcad_sprocket_point_contact => custom "blend/benchcad-sprocket-point-contact",
        benchcad_sprocket::point_contact;
    /// A half disc's chord edge: a plane against a cylinder along a ruling,
    /// convex, the blend cylinder tangent to the arc face along a ruling —
    /// S5 decides the pair by the parallel-axis arm's inside tangency.
    blend_d_chord_edge => run "blend/d-chord-edge";
    /// A half-round rib's root on a plate: the ruling arm concave, the blend
    /// adding material, tangent to the rib from outside.
    blend_rib_root_edge => run "blend/rib-root-edge";
    /// A plate with a D-shaped notch in one side, its top rim filleted: an
    /// open half circle between the top plane and the notch's cylinder, the
    /// blend half a torus trimmed at each end on its meridian in the plane
    /// through the cylinder's axis (ADR-0035).
    blend_d_notch_rim_fillet => run "blend/d-notch-rim-fillet";
    /// The D-notch's open arc chamfered: half a cone coaxial with the notch,
    /// trimmed on the plane through its axis (ADR-0035).
    blend_d_notch_rim_chamfer => run "blend/d-notch-rim-chamfer";
    /// The stadium's whole outline chamfered in one call: strips and half
    /// cones meeting in straight chords at the tangent vertices (ADR-0035).
    blend_stadium_outline_chamfer => run "blend/stadium-outline-chamfer";
    /// A disc's rim split in two half circles, chamfered: one half cone per
    /// edge (ADR-0035).
    blend_split_rim_disc_chamfer => run "blend/split-rim-disc-chamfer";
    /// A flat running tangentially into a quarter-round of a revolved bend, the
    /// edge along the flat filleted: the chain runs on into the arc between the
    /// end plane and the torus, a walked stripe whose junction with the flat's
    /// leans along a circle (ADR-0072 as amended), as Open CASCADE builds it.
    blend_chain_through_torus_fillet => run "blend/chain-through-torus-fillet";
    /// A cylinder's top rim filleted past its radius: the ball's centre circle
    /// is narrower than its tube, a spindle torus,
    /// held to its regular band and built as Open CASCADE builds it
    /// (ADR-0080).
    blend_cylinder_rim_spindle_fillet => run "blend/cylinder-rim-spindle-fillet";
    /// A cone cut by an oblique plane, the ellipse between them filleted: a
    /// centre locus that is no circle, `Unsupported` where Open CASCADE builds
    /// it (ADR-0036 §4).
    blend_oblique_cut_cone_fillet => run "blend/oblique-cut-cone-fillet";
    /// A half cone's ruling on the end plane through its apex, filleted: the
    /// pair outside the table, a walked stripe.
    blend_half_cone_ruling_fillet => run "blend/half-cone-ruling-fillet";
    /// The branch of a tee of two cylinders with crossing axes filleted along
    /// the quartic they meet in: two walked stripes meeting at two
    /// junctions.
    blend_tee_cylinders_fillet => run "blend/tee-cylinders-fillet";
    blend_sphere_cylinder_fillet => run "blend/sphere-cylinder-fillet";
    /// The ball and cylinder of `blend/sphere-cylinder-fillet` with the
    /// cylinder's axis off the plane of the ball's seam, so the loop crosses
    /// the seam at a slant: the junction slides along the spine to the ball
    /// whose contact is on the seam (ADR-0083).
    blend_sphere_cylinder_oblique_seam_fillet => run "blend/sphere-cylinder-oblique-seam-fillet";
    /// The ball with its seam turned away from the loop and the pin's axis
    /// off the plane of the pin's seam: the loop crosses the pin's seam
    /// alone, at a slant: the junction slides to the ball whose contact is on
    /// the pin's seam (ADR-0083).
    blend_sphere_cylinder_pin_seam_slant_fillet => run "blend/sphere-cylinder-pin-seam-slant-fillet";
    /// The same ball and pin chamfered: the chord of the walked junction's
    /// ball at a vertex on the ball's seam the loop crosses at a slant
    /// (ADR-0083).
    blend_sphere_cylinder_oblique_seam_chamfer => run "blend/sphere-cylinder-oblique-seam-chamfer";
    /// The oblique-seam ball and pin with the pin's axis at y = 0.58, a slant so shallow that the ball whose contact on the sphere is on the seam lies past the spine's reach: refused by name as BlendTooLarge, where Open CASCADE builds it (ADR-0083).
    blend_sphere_cylinder_shallow_seam_fillet => run "blend/sphere-cylinder-shallow-seam-fillet";
    blend_bspline_rim_fillet => run "blend/bspline-rim-fillet";
    /// A torus drilled parallel to its axis and off it, the bore's edge
    /// filleted: a torus against a cylinder off its axis, two walked stripes
    /// meeting at two junctions.
    blend_drilled_torus_fillet => run "blend/drilled-torus-fillet";
    /// A box whose top is a bicubic B-spline, one top edge filleted: a
    /// walked stripe on a NURBS face, a plane across each end.
    blend_bicubic_top_box_edge_fillet => run "blend/bicubic-top-box-edge-fillet";
    /// That fillet cut by a spline sweep diving across it: the sweep's wall
    /// against the walked blend face and the bicubic top.
    blend_bicubic_top_fillet_cut_by_spline_sweep => run "blend/bicubic-top-fillet-cut-by-spline-sweep";
    /// The same fillet fused with that sweep.
    blend_bicubic_top_fillet_fuse_spline_sweep => run "blend/bicubic-top-fillet-fuse-spline-sweep";
    /// The same fillet's common with that sweep: the sweep's piece inside the box.
    blend_bicubic_top_fillet_common_spline_sweep => run "blend/bicubic-top-fillet-common-spline-sweep";
    /// The closed cone–cylinder fillet after both incident faces become exact NURBS twins.
    blend_meridian_twin_blend_invalid_edge_ranges => custom
        "blend/meridian-twin-blend-invalid-edge-ranges", meridian_twin::fillet_both;
    /// A cylinder capped by a NURBS sphere, its rim filleted: a walked ring.
    blend_nurbs_cap_cylinder_rim_fillet => run "blend/nurbs-cap-cylinder-rim-fillet";
    /// A plate's U slot whose round end is NURBS, its rim filleted: a table
    /// stripe, a walked stripe and a table stripe meeting at two junctions.
    blend_nurbs_slot_plate_rim_fillet => run "blend/nurbs-slot-plate-rim-fillet";
    /// The same box, the same edge, chamfered: a walked chamfer's ruled
    /// surface between its contact curves (ADR-0062).
    blend_bicubic_top_box_edge_chamfer => run "blend/bicubic-top-box-edge-chamfer";
    /// The same cylinder and cap, the rim chamfered: a walked ring.
    blend_nurbs_cap_cylinder_rim_chamfer => run "blend/nurbs-cap-cylinder-rim-chamfer";
    /// The same plate, the slot's rim chamfered: a table stripe, a walked
    /// stripe and a table stripe meeting at two junctions.
    blend_nurbs_slot_plate_rim_chamfer => run "blend/nurbs-slot-plate-rim-chamfer";
    /// A half disc's chord edge chamfered: a plane against a cylinder along a
    /// ruling, which the table holds for a fillet only: a walked chamfer.
    blend_d_chord_edge_chamfer => run "blend/d-chord-edge-chamfer";
    /// An edge between two NURBS faces of an all-B-spline box: walked, but
    /// each end meets a NURBS face across, `Unsupported` naming it.
    blend_nurbs_box_edge_fillet_unsupported => run "blend/nurbs-box-edge-fillet-unsupported";
    /// The D-notch with its circle's centre off the side face's plane: the open
    /// arc ends on a plane parallel to the cylinder's axis and off it, which
    /// cuts the torus in a spiric section, traced and fitted between the two
    /// contacts' trim points, each contact trimmed at its own angle (ADR-0037).
    blend_d_notch_off_axis_rim_fillet => run "blend/d-notch-off-axis-rim-fillet";
    /// Two overlapping bosses on a plate, the first's foot filleted: an open
    /// arc whose ends lie on the second boss's wall, a cylinder about a
    /// parallel axis off the arc's, which each contact meets at its own angle
    /// and the torus in a section traced and fitted (ADR-0037).
    blend_twin_boss_foot_fillet => run "blend/twin-boss-foot-fillet";
    /// The same foot chamfered: the cone's end on the second boss's wall,
    /// traced along its rulings and fitted (ADR-0037).
    blend_twin_boss_foot_chamfer => run "blend/twin-boss-foot-chamfer";
    /// A rib running into a round boss, its top edge filleted: the ruling
    /// stripe's cylinder ends on the boss's cylinder square across it in a
    /// quartic, traced along the rulings and fitted between where each
    /// contact line pierces the boss (ADR-0037).
    blend_rib_into_boss_fillet => run "blend/rib-into-boss-fillet";
    /// The same edge chamfered: the chamfer's plane ends on the boss in an
    /// ellipse, exact.
    blend_rib_into_boss_chamfer => run "blend/rib-into-boss-chamfer";
    /// The rib running into a conical boss, filleted: the stripe's cylinder
    /// ends on the cone in a quartic, traced and fitted (ADR-0037).
    blend_rib_into_cone_fillet => run "blend/rib-into-cone-fillet";
    /// The rib into the conical boss chamfered: the chamfer's plane ends on
    /// the cone in an ellipse the intersector writes exactly (`plane_cone`).
    blend_rib_into_cone_chamfer => run "blend/rib-into-cone-chamfer";
    /// A bar's wall running tangentially into a quarter cylinder, its top edge
    /// filleted: the fillet runs on from the line into the arc at the tangent
    /// vertex, a cylinder stripe and a torus section meeting on the ball's
    /// great circle (ADR-0035), an open chain trimmed at each end.
    blend_line_into_arc_fillet => run "blend/line-into-arc-fillet";
    /// The cap edge of a face a first blend trimmed, ending where that
    /// blend's contact meets its arc: the fillet runs on through the arc's
    /// torus into the next cap edge, an open chain of three Open CASCADE
    /// builds as one spine.
    blend_tangent_chain_cap_edge => run "blend/tangent-chain-cap-edge";
    /// The cap-edge chain with the first radius at twice the second: the
    /// arc's torus is a horn torus, its major radius equal to its minor,
    /// built on its regular band (ADR-0080) as Open CASCADE builds it.
    blend_tangent_chain_horn_torus => run "blend/tangent-chain-horn-torus";
    /// The horn blend cut by a box whose planes are off its axis: a boolean
    /// operand on the regular band (ADR-0080).
    blend_horn_blend_box_cut => run "blend/horn-blend-box-cut";
    /// The spindle blend with a cylinder fused across it: a boolean operand
    /// on the regular band (ADR-0080).
    blend_spindle_blend_cylinder_fuse => run "blend/spindle-blend-cylinder-fuse";
    /// A crease and a tangent edge asked of one fillet: Open CASCADE leaves
    /// the tangent edge out without a word (ADR-0070) and rounds the crease
    /// alone; Arris refuses the tangent edge as `TangentChain`.
    blend_tangent_edge_beside_a_crease_fillet => run "blend/tangent-edge-beside-a-crease-fillet";
    /// A hole's top rim: a plane against a cylinder along a circle, convex,
    /// the blend a quarter of a torus coaxial with the hole with no ends
    /// (ADR-0007), S5 deciding it against the top face and the wall by the
    /// meridian arm (ADR-0008).
    blend_hole_rim_fillet => run "blend/hole-rim-fillet";
    /// The same rim chamfered: a 45° cone coaxial with the hole.
    blend_hole_rim_chamfer => run "blend/hole-rim-chamfer";
    /// A hole's rim read from NIST FTC-06, one half of its split circle
    /// filleted: the chain runs on through the seam's vertex and through the
    /// vertex of only the two arcs, where they continue one another (ADR-0041),
    /// and closes as a ring of two half tori. Open CASCADE's two faces each
    /// span a whole turn, so the fixture is held to its own counts and closed
    /// forms.
    blend_split_rim_two_edge_vertex_fillet => run "blend/split-rim-two-edge-vertex-fillet";
    /// The same rim chamfered: two half cones meeting on the chord at each
    /// vertex.
    blend_split_rim_two_edge_vertex_chamfer => run "blend/split-rim-two-edge-vertex-chamfer";
    /// A boss's base split in two half circles, the wall's seam at one vertex
    /// and nothing but the arcs at the other, one half filleted: concave, a
    /// ring of two half tori (ADR-0041).
    blend_split_boss_base_fillet => run "blend/split-boss-base-fillet";
    /// The same base chamfered.
    blend_split_boss_base_chamfer => run "blend/split-boss-base-chamfer";
    /// A conical hole's rim split in two half circles, one half filleted: a
    /// plane against a cone, convex, the ring of two half tori (ADR-0041).
    blend_split_cone_hole_rim_fillet => run "blend/split-cone-hole-rim-fillet";
    /// The same rim chamfered: two half cones meeting on the chord.
    blend_split_cone_hole_rim_chamfer => run "blend/split-cone-hole-rim-chamfer";
    /// A split drilled cylinder's rim chamfered where the drill comes out
    /// within the distance of it: the contact would run through the hole,
    /// between the fit test's samples, and is refused as too large.
    blend_split_cylinder_rim_chamfer_past_a_hole => run "blend/split-cylinder-rim-chamfer-past-a-hole";
    /// The split-side rim's axial clearance controls whether its chamfer fits.
    blend_split_side_chamfer_full => custom "blend/split-side-chamfer-full",
        split_side_chamfer::run;
    /// The equal-chord contact of an oblique rim folds on its cylindrical wall.
    blend_split_side_bore_chamfer_fold => custom "blend/split-side-bore-chamfer-fold",
        |name| split_side_blend_residual::run(name, split_side_blend_residual::Case::BoreChamfer);
    /// The bore contact clears its fold limit at the admitted Dec 11 size.
    blend_split_side_dec11_chamfer_0_96 => run "blend/split-side-dec11-chamfer-0-96";
    /// The rolling-ball contact clears the far cap only within the axial reach.
    blend_split_side_fillet_full => custom "blend/split-side-fillet-full",
        split_side_fillet::run;
    /// The split-plane contact of the 0.05 fillet crosses the second bore.
    blend_split_side_bore_fillet_crossing => custom "blend/split-side-bore-fillet-crossing",
        |name| split_side_blend_residual::run(name, split_side_blend_residual::Case::SplitCapFillet);
    /// Two walked stripes clear the first bore below the cap contact limit.
    blend_split_side_dec11_fillet_3_72 => run "blend/split-side-dec11-fillet-3-72";
    /// Two walked stripes round the positive cap's bore rim and share one seam arc.
    blend_split_side_dec11_fillet_2_12 => run "blend/split-side-dec11-fillet-2-12";
    /// The split rim reaches a bore on the December 13-2-35 draw.
    blend_split_side_dec13_2_35 => custom "blend/split-side-dec13-2-35",
        split_side_fillet::run_rim;
    /// The split rim reaches a bore on the December 12-1-17 draw.
    blend_split_side_dec12_1_17 => custom "blend/split-side-dec12-1-17",
        split_side_fillet::run_rim;
    /// The split rim reaches a bore on the December 13-0-91 draw.
    blend_split_side_dec13_0_91 => custom "blend/split-side-dec13-0-91",
        split_side_fillet::run_rim;
    /// The split rim reaches a bore on the December 13-1-110 draw.
    blend_split_side_dec13_1_110 => custom "blend/split-side-dec13-1-110",
        split_side_fillet::run_rim;
    /// The split rim reaches a bore on the December 14-1-52 draw.
    blend_split_side_dec14_1_52 => custom "blend/split-side-dec14-1-52",
        split_side_fillet::run_rim;
    /// Two walked stripes round the negative cap rim of a cylinder with two bores.
    blend_split_side_dec04_1_3 => custom "blend/split-side-dec04-1-3",
        split_side_fillet::run_native_oracle;
    /// Two walked stripes round the negative cap rim of a plain cylinder.
    blend_split_side_dec04_3_100 => run "blend/split-side-dec04-3-100";
    /// A table stripe and a walked stripe share an arc at the rounded block's split rim junction.
    blend_split_side_dec05_0_135 => custom "blend/split-side-dec05-0-135",
        split_side_fillet::run_native_oracle;
    /// Two walked stripes share one arc on the negative cap of a drilled cylinder.
    blend_split_side_dec05_2_131 => custom "blend/split-side-dec05-2-131",
        split_side_fillet::run_native_oracle;
    /// The tangent mate's rolling-ball contact overruns the cylinder's far cap.
    blend_split_side_far_cap_fillet => custom "blend/split-side-far-cap-fillet",
        |name| split_side_blend_residual::run(name, split_side_blend_residual::Case::FarCapFillet);
    /// The rounded box's walked stripe and planar side share just a vertex.
    blend_split_side_s5_contacts => run "blend/split-side-s5-contacts";
    /// Both walked stripes meet only along the seam arc of the posed split cap.
    blend_split_cap_fillet_seam => custom "blend/split-cap-fillet-seam",
        split_side_fillet::run_seam;
    /// A spherical dimple's rim split in two, one half filleted: a plane
    /// against a sphere, convex; Open CASCADE builds the ring as one face.
    blend_split_dimple_rim_fillet => run "blend/split-dimple-rim-fillet";
    /// A ring torus on a plate, its outer circle split in two, one half
    /// filleted: a plane against a torus, concave.
    blend_split_torus_ring_fillet => run "blend/split-torus-ring-fillet";
    /// A pin's shoulder split in two, one half filleted: a cylinder against a
    /// cone, both faces carrying their seam at the one vertex, so a vertex of
    /// four edges with two seams, each cut at its own contact (ADR-0041).
    blend_split_pin_shoulder_fillet => run "blend/split-pin-shoulder-fillet";
    /// A cylinder with a torus collar, the circle where they meet split in
    /// two, one half filleted: a cylinder against a torus, concave, two seams.
    blend_split_torus_collar_fillet => run "blend/split-torus-collar-fillet";
    /// A hole's rim of three arcs, two of its vertices carrying nothing but
    /// two arcs, one arc filleted: the chain runs on through all three and
    /// closes as a ring of three pieces of one torus (ADR-0041).
    blend_three_arc_hole_rim_fillet => run "blend/three-arc-hole-rim-fillet";
    /// A boss's base on a revolved disc: the circle arm concave, the torus
    /// adding material, every face on the one axis.
    blend_boss_base_fillet => run "blend/boss-base-fillet";
    /// A consumer's polyhedron bitten and filleted, in three variants
    /// (ADR-0028): `provenance.rs` holds its chain to consumer keys.
    provenance_consumer_rebuild => run "provenance/consumer-rebuild";
    /// The same recipe under three parameter sets, one test each so a
    /// variant that drifts says which: the eight bolt holes' chain is
    /// `crates/arris/tests/provenance.rs`'s subject, and these hold each
    /// variant's solid to the oracle and to its own `dump.<variant>.txt`.
    provenance_bolt_pattern_rebuild => variant "provenance/bolt-pattern-rebuild", "default";
    provenance_bolt_pattern_rebuild_thicker_wider => variant "provenance/bolt-pattern-rebuild", "thicker-wider";
    provenance_bolt_pattern_rebuild_tighter => variant "provenance/bolt-pattern-rebuild", "tighter";
    /// The split-order fixtures (ADR-0009), one test per variant as above:
    /// `provenance.rs` holds piece `k` of every split face to the same
    /// neighbours in every variant; these hold each variant's solid.
    provenance_split_bar_cut => variant "provenance/split-bar-cut", "default";
    provenance_split_bar_cut_left => variant "provenance/split-bar-cut", "left";
    provenance_split_bar_cut_right => variant "provenance/split-bar-cut", "right";
    provenance_split_bar_cut_narrow => variant "provenance/split-bar-cut", "narrow";
    provenance_split_frame_cut => variant "provenance/split-frame-cut", "default";
    provenance_split_frame_cut_left => variant "provenance/split-frame-cut", "left";
    provenance_split_frame_cut_right => variant "provenance/split-frame-cut", "right";
    provenance_split_frame_cut_narrow => variant "provenance/split-frame-cut", "narrow";
    provenance_split_cylinder_seam => variant "provenance/split-cylinder-seam", "default";
    provenance_split_cylinder_seam_turned_back => variant "provenance/split-cylinder-seam", "turned-back";
    provenance_split_cylinder_seam_turned_on => variant "provenance/split-cylinder-seam", "turned-on";
    provenance_split_cylinder_seam_narrow => variant "provenance/split-cylinder-seam", "narrow";
    provenance_split_cross_common => variant "provenance/split-cross-common", "default";
    provenance_split_cross_common_larger => variant "provenance/split-cross-common", "larger";
    provenance_split_cross_common_longer => variant "provenance/split-cross-common", "longer";
    provenance_split_cross_common_turned => variant "provenance/split-cross-common", "turned";
    /// The edge split-order fixture (ADR-0009, step 2): two notches into one
    /// box edge, the second splitting the piece the first left.
    provenance_split_edge_notch => variant "provenance/split-edge-notch", "default";
    provenance_split_edge_notch_slid => variant "provenance/split-edge-notch", "slid";
    provenance_split_edge_notch_apart => variant "provenance/split-edge-notch", "apart";
    provenance_split_edge_notch_narrow => variant "provenance/split-edge-notch", "narrow";
    /// NIST's CTC-02 AP242 solid alone, from the fetched tier: mitred
    /// cylinders of radius 10 that the checker at `Full` finds meeting away
    /// from their shared edges.
    /// Passes since a read edge's tolerance holds where its faces meet
    /// (ADR-0059).
    real_nist_ctc_02_ap242_mitred_pipes_s5 => part "real/nist-ctc-02-ap242-mitred-pipes-s5";
    /// NIST's FTC-06 AP242 solid alone, from the fetched tier: cylinders at
    /// 45° that the checker at `Full` finds meeting away from their shared
    /// edges.
    /// Passes since a read edge's tolerance holds where its faces meet
    /// (ADR-0059).
    real_nist_ftc_06_ap242_mitred_pipes_s5 => part "real/nist-ftc-06-ap242-mitred-pipes-s5";
    /// NIST's CTC-05 AP203-with-PMI solid alone, from the fetched tier: a
    /// torus elbow and the cylinders of its minor radius it joins, which the
    /// checker at `Full` finds meeting away from their shared edges.
    /// Passes since a read edge's tolerance holds where its faces meet
    /// (ADR-0059).
    real_nist_ctc_05_ap203_torus_elbow_s5 => part "real/nist-ctc-05-ap203-torus-elbow-s5";
    /// NIST's STC-10 AP242 solid alone, from the fetched tier: three holes
    /// into a bore, their axes crossing, which the checker at `Full` finds
    /// meeting the bore away from their shared edges.
    /// Passes since a read edge's tolerance holds where its faces meet
    /// (ADR-0059).
    real_nist_stc_10_ap242_holes_into_bore_s5 => part "real/nist-stc-10-ap242-holes-into-bore-s5";
    /// NIST's FTC-10 AP242 solid alone, from the fetched tier: a mesh point of
    /// face f95 1.4e-4 from where its (u, v) evaluates.
    #[ignore = "mesh: a point of f95 stands 1.4e-4 from where its (u, v) evaluates, past the face's and its boundary's 4.6e-6 (docs/BACKLOG.md, a mesh point off its face on the fetched tier)"]
    regression_nist_ftc_10_ap242_mesh_off_face => part "regression/nist-ftc-10-ap242-mesh-off-face";
    /// NIST's CTC-04 AP203-with-PMI solid alone, from the fetched tier: its
    /// battery's drill along the second principal axis is a kernel fault.
    #[ignore = "drill_y: OpError::Internal(Fault::Geometry) where Open CASCADE builds the drilled part (docs/BACKLOG.md, a drill's geometry fault on the fetched tier)"]
    regression_nist_ctc_04_ap203_drill_geometry_fault => part "regression/nist-ctc-04-ap203-drill-geometry-fault";
    /// NIST's CTC-02 AP203-with-PMI solid alone, from the fetched tier:
    /// healed past its gap, its read reaches its subset refusal in 176 s.
    #[ignore = "read: two pcurve fits on B-spline faces take 72 s and 84 s, past the 60 s budget (docs/BACKLOG.md, slow B-spline fits on CTC-02 AP203)"]
    regression_nist_ctc_02_ap203_slow_band_fits => part "regression/nist-ctc-02-ap203-slow-band-fits";
    /// NIST's CTC-04 AP242 solid alone, from the fetched tier, read healed:
    /// a mesh point of face f410 6.5e-4 from where its (u, v) evaluates.
    #[ignore = "mesh: a point of f410 stands 6.5e-4 from where its (u, v) evaluates, past the face's and its boundary's 1.5e-4 (docs/BACKLOG.md, a mesh point off its face on the fetched tier)"]
    regression_nist_ctc_04_ap242_mesh_off_face => part "regression/nist-ctc-04-ap242-mesh-off-face";
    /// NIST's FTC-07 AP242 solid alone, from the fetched tier, read healed:
    /// its box cut and drills are a kernel fault.
    #[ignore = "box_cut, drill_x, drill_y, drill_z: OpError::Internal(Fault::Split) where Open CASCADE builds each (docs/BACKLOG.md, a split fault on the healed parts' battery)"]
    regression_nist_ftc_07_ap242_box_cut_split_fault => part "regression/nist-ftc-07-ap242-box-cut-split-fault";
    /// NIST's FTC-11 AP242 solid alone, from the fetched tier, read healed:
    /// its box cut is a kernel fault.
    #[ignore = "box_cut: OpError::Internal(Fault::Split) where Open CASCADE builds it (docs/BACKLOG.md, a split fault on the healed parts' battery)"]
    regression_nist_ftc_11_ap242_box_cut_split_fault => part "regression/nist-ftc-11-ap242-box-cut-split-fault";
    /// NIST's STC-07 AP242 e3 solid #210 alone, from the fetched tier: the
    /// battery's fillet, over a sample that leaves out the tangent edges
    /// (ADR-0070), builds and fails the checker.
    #[ignore = "fillet: the result fails the checker at Full on cylinder against cylinder pairs (f344/f352, f346/f354, f348/f356, f350/f358) the S5 cannot decide (docs/BACKLOG.md, an undecided S5 pair on a fillet of STC-07)"]
    regression_nist_stc_07_ap242_fillet_checker_undecided => part "regression/nist-stc-07-ap242-fillet-checker-undecided";
    /// NIST CTC-05 AP242's plane-and-torus edge at (-140.35, 69.85, 44.85),
    /// filleted alone at the battery's radius: a chain through a kink whose
    /// walked blend's fit stops at the span cap.
    #[ignore = "OpError::Internal, a geometry query failed: the walked blend's fit still deviates by 6.6e-8 with 3363 spans, the most it may use; Open CASCADE builds the edge valid (docs/BACKLOG.md, a chain's walked blend past the fit's span cap)"]
    regression_nist_ctc_05_ap242_chain_fit_span_cap => run "regression/nist-ctc-05-ap242-chain-fit-span-cap";
    /// NIST STC-08 AP242's solid #9306, a plane-and-torus edge filleted
    /// alone: a chain through a vertex tangent within its tolerance.
    #[ignore = "OpError::Internal, a kink's junction of two runs was not found; Open CASCADE builds the edge valid (docs/BACKLOG.md, a kink's junction that is not found)"]
    regression_nist_stc_08_ap242_kink_junction_not_found => run "regression/nist-stc-08-ap242-kink-junction-not-found";
    /// NIST's CTC-02 AP242 e2 solid cut by its battery's box: a plane
    /// across a bicubic B-spline face (ADR-0061).
    #[ignore = "read-back: Open CASCADE's own STEP of the result is refused by the reader, #17219: the edge's end is at 0.3598 on its curve, not past its start at 0.4185; Arris's result is checker green and matches the oracle (docs/BACKLOG.md, a reversed-parameter edge in Open CASCADE's STEP of a NURBS part; ADR-0061)"]
    regression_nist_ctc_02_ap242_box_cut_nurbs_plane => run "regression/nist-ctc-02-ap242-box-cut-nurbs-plane";
    /// The same solid drilled along its first principal axis: a cylinder
    /// across a bicubic B-spline face.
    #[ignore = "the oracle is wrong: Open CASCADE removes 69 676 of the drill's volume where its own solid classifier finds 145 600 ± 2 900 of the part inside the cylinder (40 000 samples) and Arris removes 143 792, so counts (643 faces to 649) and the measures differ; no closed form holds the real part (ADR-0061, docs/BACKLOG.md)"]
    regression_nist_ctc_02_ap242_drill_x_nurbs_cylinder => run "regression/nist-ctc-02-ap242-drill-x-nurbs-cylinder";
    /// NIST FTC-10's solid #6434, the closed edge where two cylinders whose
    /// axes cross off each other meet in a quartic, written as a B-spline,
    /// filleted alone.
    blend_nist_ftc_10_cylinder_pair_bspline_fillet => run "blend/nist-ftc-10-cylinder-pair-bspline-fillet";
    /// NIST FTC-11's AP242 edition 2 solid #1299, a plane-against-cylinder
    /// edge written as a B-spline that hides a circle, filleted alone: its
    /// chain's end arc runs inside the band the file's pcurves stand off by.
    blend_nist_ftc_11_ap242_bspline_circle_fillet => run "blend/nist-ftc-11-ap242-bspline-circle-fillet";
    /// FTC-11's slot chain (`blend/nist-ftc-11-ap242-bspline-circle-fillet`'s
    /// part) in the pose the nightly's property shrank to, at the battery's
    /// radius: the healed tolerances of the plane's rim vertices are their
    /// gaps to the file's rounding, and the moved part keeps them only
    /// because a transform grows them by the moved coordinates' own.
    blend_slot_chain_posed_pcurve_end => run "blend/slot-chain-posed-pcurve-end";
    /// FTC-11's line edge e24 filleted alone: a tangent chain of a line, a
    /// B-spline edge that hides a circle, and a line, around a slot's end,
    /// run on through a kink of 3.9° the vertex's tolerance writes as
    /// tangent, its junction the two runs' mean ball's arc (ADR-0075).
    blend_nist_ftc_11_ap242_slot_chain_fillet => run "blend/nist-ftc-11-ap242-slot-chain-fillet";
    /// CTC-02's line edge e283 filleted alone: a tangent chain of 13 edges,
    /// lines alternating with B-spline edges that hide the ellipses where a
    /// plane meets oblique cylinders.
    blend_nist_ctc_02_ap242_ellipse_chain_fillet => run "blend/nist-ctc-02-ap242-ellipse-chain-fillet";
    /// The same as a pocket under an oblique floor, filleted concave.
        blend_rounded_pocket_oblique_floor_fillet => run "blend/rounded-pocket-oblique-floor-fillet";
    /// A rounded box split by a steep plane, the cap's rim filleted: the
    /// rim's walls turn into the corner cylinders along rulings that lean
    /// out of the ball's normal plane at all four corners.
        blend_rounded_box_steep_split_cap_rim_fillet => run "blend/rounded-box-steep-split-cap-rim-fillet";
    /// The same box split by a plane tilted the other way, the cap's rim
    /// filleted: each walked stripe's surface ends at the shared ball, its
    /// corner touching the wall on the leaning ruling.
        blend_rounded_box_tilted_split_cap_rim_fillet => run "blend/rounded-box-tilted-split-cap-rim-fillet";
    /// A narrower slab under the same plane: the skin's edges out of its
    /// corner touch the wall to below rounding.
        blend_rounded_slab_tilted_split_cap_rim_fillet => run "blend/rounded-slab-tilted-split-cap-rim-fillet";
    /// A square column split through its middle, the cap's rim filleted.
        blend_rounded_column_split_cap_rim_fillet => run "blend/rounded-column-split-cap-rim-fillet";
    /// An S-shaped wall of two tangent arcs under an oblique top, one top arc filleted: the two walked stripes meet at a leaning ruling.
    blend_s_bend_oblique_top_fillet => run "blend/s-bend-oblique-top-fillet";
    /// A plate with a crescent hole tessellated at a coarse chord: the hole's
    /// two tangent arcs' polygons cross at the cusp, and the mesher refuses a
    /// valid face. The desired mesh is closed and within the inscribed bound.
    #[ignore = "MeshError::Face: at the fewest segments per turn the polygons of the hole's two tangent arcs cross near the cusp (docs/BACKLOG.md, a loop with a cusp at a coarse chord)"]
    regression_crescent_hole_coarse_mesh => run "regression/crescent-hole-coarse-mesh";
    /// A disc with an open bore where two circular chords in one cap loop cross.
    #[ignore = "MeshError::Face: coarse circular chords cross in one cap loop"]
    regression_coarse_mesh_open_ring => run "regression/coarse-mesh-open-ring";
    /// A disc with a deep slot where a circular chord crosses its straight wall.
    #[ignore = "MeshError::Face: a coarse circular chord crosses a straight cap constraint"]
    regression_coarse_mesh_deep_slot => run "regression/coarse-mesh-deep-slot";
    /// A disc with an offset bore where circular chords in separate cap loops cross.
    #[ignore = "MeshError::Face: coarse circular chords cross between the outer loop and hole"]
    regression_coarse_mesh_offset_hole => run "regression/coarse-mesh-offset-hole";
    /// A crescent profile whose small radius is not half the big one: its
    /// minimal polygon's chords from the cusp cross, and the profile is refused
    /// as self-intersecting. The desired body is Open CASCADE's prism.
    #[ignore = "ProfileError::SelfIntersecting: at the fewest segments per turn the chords of the loop's two tangent arcs cross at the cusp (docs/BACKLOG.md, a loop with a cusp at a coarse chord)"]
    regression_cusp_profile_off_half => run "regression/cusp-profile-off-half";
    /// A crescent's small arc filleted at 0.74 of its height in one pose: the
    /// trace's branch ends at the node `Q` a hair past `tol.linear` from the
    /// closed-form `Q`, and the cut is refused. The desired body is Open
    /// CASCADE's, as it is at rest.
    #[ignore = "OpError::Unsupported: the torus's branch ends at the node Q a hair past tol.linear from the closed-form Q, so no stretch holds both trim points (docs/BACKLOG.md, a cusp's node Q matched within tol.linear)"]
    regression_cusp_small_arc_wide_fillet => run "regression/cusp-small-arc-wide-fillet";
    /// A rib standing on a plate, its vertical corner edge filleted down to the
    /// plate: a convex blend ending on a face that surrounds the rib, the edge's
    /// corner with it concave, so the end arc lies in the rib's footprint and the
    /// plate's top gains the corner.
    blend_rib_corner_fillet_to_plate => run "blend/rib-corner-fillet-to-plate";
    /// The same rib's corner chamfered: the chamfer's end a segment in the
    /// footprint, the plate's top gaining the corner.
    blend_rib_corner_chamfer_to_plate => run "blend/rib-corner-chamfer-to-plate";
    /// A rib with a 45° sloped end, the sloped corner filleted: concave at the
    /// plate below it, convex at the rib's top above.
    blend_rib_sloped_end_fillet => run "blend/rib-sloped-end-fillet";
    /// A crescent prism's big arc filleted to the cusp where it is tangent to
    /// the small arc, both leaving the vertex the same way and both convex: the
    /// stripe is cut by the small wall, its traced cut ending at the node where
    /// the torus touches it on the spine (ADR-0042).
    blend_cusp_crescent_fillet => run "blend/cusp-crescent-fillet";
    /// The crescent's big arc chamfered to the cusp: the cone cut by the small
    /// wall, transverse at the spine (ADR-0042).
    blend_cusp_crescent_chamfer => run "blend/cusp-crescent-chamfer";
    /// The crescent's small arc filleted to the cusp: the stripe about the
    /// small axis cut by the big wall (ADR-0042).
    blend_cusp_crescent_small_arc_fillet => run "blend/cusp-crescent-small-arc-fillet";
    /// The crescent cut as a pocket, its big arc's floor edge filleted to the
    /// cusp: a concave stripe adding material, cut by the small wall (ADR-0042).
    blend_cusp_pocket_fillet => run "blend/cusp-pocket-fillet";
    /// A spandrel prism's bottom edge, a line between two planes, filleted to
    /// the cusp where the arc leaves it tangent: the stripe's cylinder cut by
    /// the arc's, ending at the node on the spine (ADR-0042).
    blend_cusp_spandrel_fillet => run "blend/cusp-spandrel-fillet";
    /// Both of the crescent's top arcs filleted: the stripes' mutual trim, each
    /// cut by the other along their section from `T*` to the spine (ADR-0084
    /// §4′), held to the second oracle's measures and counts (ADR-0073).
    blend_cusp_crescent_both_arcs_fillet => run "blend/cusp-crescent-both-arcs-fillet";
    /// The crescent cut as a pocket, both floor arcs filleted: concave stripes
    /// adding material and cut by each other, the spine cut where they meet it
    /// (ADR-0084 §4′), held to the second oracle's record (ADR-0073).
    blend_cusp_pocket_both_arcs_fillet => run "blend/cusp-pocket-both-arcs-fillet";
    /// A spandrel's line and arc both filleted at their cusp: the cylinder
    /// stripe and the torus stripe cut by each other (ADR-0084 §4′), held to
    /// the second oracle's record (ADR-0073).
    blend_cusp_spandrel_both_arcs_fillet => run "blend/cusp-spandrel-both-arcs-fillet";
    /// The crescent's two top arcs filleted at the prism's whole height: the
    /// contacts on the top no longer cross, and both kernels refuse (ADR-0084
    /// §2′).
    blend_cusp_crescent_both_arcs_too_large_fillet => run "blend/cusp-crescent-both-arcs-too-large-fillet";
    /// Two collinear halves of the lower wing edge share a fillet cylinder
    /// whose bottom contact extends beyond the wing into the hub cap.
    blend_benchcad_wing_fillet_corner => run "blend/benchcad-wing-fillet-corner";
    /// A concave wing contact crosses one smooth cap rim arc twice.
    blend_benchcad_wing_fillet_contact_single_rim => run "blend/benchcad-wing-fillet-contact-single-rim";
    /// The same contact transfer through two cap rim arcs divided at a seam.
    blend_benchcad_wing_fillet_contact_split_rim => run "blend/benchcad-wing-fillet-contact-split-rim";
    /// Two radii leave enough trim for the split-cap fillet and a second through bore.
    blend_benchcad_wing_fillet_corner_drill => run "blend/benchcad-wing-fillet-corner-drill";
    /// A radius too small for the cone branches to reach either wing wall.
    blend_benchcad_wing_fillet_corner_short_reach => run "blend/benchcad-wing-fillet-corner-short-reach";
    /// The upper wing stripe's cap contact misses the bounded cone rim.
    blend_benchcad_wing_fillet_missing_trim => run "blend/benchcad-wing-fillet-missing-trim";
    /// The acceptance fixture's twin, kept for the cusp corner records beside
    /// it and the oracle scripts that read its recipe; the recipe builds, and
    /// is run, as `blend/cusp-crescent-both-arcs-fillet`.
    #[ignore = "built as blend/cusp-crescent-both-arcs-fillet, the same recipe and records; this directory holds the cusp corner evidence"]
    regression_cusp_corner_crescent_fillet => run "regression/cusp-corner-crescent-fillet";
    /// The crescent prism's two top arcs chamfered together: the two cones run on and meet on their own section from the top's contact to the spine, which is cut there; the cusp vertex goes and no face is added (ADR-0084 §3, §4′), held to Open CASCADE's counts and measures.
    blend_cusp_crescent_both_arcs_chamfer => run "blend/cusp-crescent-both-arcs-chamfer";
    /// The fillet twin, kept for the cusp corner records beside the crescent's;
    /// the recipe builds, and is run, as `blend/cusp-pocket-both-arcs-fillet`.
    #[ignore = "built as blend/cusp-pocket-both-arcs-fillet, the same recipe and records"]
    regression_cusp_corner_pocket_fillet => run "regression/cusp-corner-pocket-fillet";
    /// The pocket's two floor arcs chamfered together: concave cones meeting on their own section, the spine cut where they meet it (ADR-0084 §3, §4′), held to Open CASCADE.
    blend_cusp_pocket_both_arcs_chamfer => run "blend/cusp-pocket-both-arcs-chamfer";
    /// The fillet twin, kept for the cusp corner records beside the crescent's;
    /// the recipe builds, and is run, as `blend/cusp-spandrel-both-arcs-fillet`.
    #[ignore = "built as blend/cusp-spandrel-both-arcs-fillet, the same recipe and records"]
    regression_cusp_corner_spandrel_fillet => run "regression/cusp-corner-spandrel-fillet";
    /// A spandrel's line and arc chamfered together: the chamfer's plane and the cone meet on their section (ADR-0084 §3, §4′), held to Open CASCADE.
    blend_cusp_spandrel_both_arcs_chamfer => run "blend/cusp-spandrel-both-arcs-chamfer";
    /// A box cut from the chamfered crescent across the section edge: its planes cross both cones and the section, which the cut shortens (ADR-0084 §4′), held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_box_cut => run "blend/cusp-corner-crescent-chamfer-box-cut";
    /// A box fused to the chamfered crescent across the section edge and over the cusp, held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_fuse => run "blend/cusp-corner-crescent-chamfer-fuse";
    /// The chamfered crescent's common with a box whose plane crosses both cones and the section edge, held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_common => run "blend/cusp-corner-crescent-chamfer-common";
    /// The chamfered crescent split by a plane across both cones and the section edge; the lower side (side -1, volume 4.466), held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_split_top => run "blend/cusp-corner-crescent-chamfer-split-top";
    /// The chamfered crescent split by the plane y = -0.3 across both cones and the section edge; the side away from the cusp (y < -0.3), held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_split_oblique => run "blend/cusp-corner-crescent-chamfer-split-oblique";
    /// A second chamfer, on a bottom line edge the cusp join leaves alone, of the chamfered crescent, held to Open CASCADE.
    blend_cusp_corner_crescent_chamfer_second_blend => run "blend/cusp-corner-crescent-chamfer-second-blend";
    /// A box cut from the filleted crescent across the section edge: its planes cross both tori and the section, which the cut shortens (ADR-0084 §4′), held to the mutual trim of Open CASCADE's single-edge fillets (ADR-0073).
    blend_cusp_corner_crescent_fillet_box_cut => run "blend/cusp-corner-crescent-fillet-box-cut";
    /// A box fused to the filleted crescent across the section edge and over the cusp, held to the mutual-trim reference (ADR-0073).
    blend_cusp_corner_crescent_fillet_fuse => run "blend/cusp-corner-crescent-fillet-fuse";
    /// The filleted crescent's common with a box whose plane crosses both tori and the section edge, held to the mutual-trim reference (ADR-0073).
    blend_cusp_corner_crescent_fillet_common => run "blend/cusp-corner-crescent-fillet-common";
    /// The filleted crescent split by a plane across both tori and the section edge; the lower side, held to the mutual-trim reference (ADR-0073).
    blend_cusp_corner_crescent_fillet_split_top => run "blend/cusp-corner-crescent-fillet-split-top";
    /// The filleted crescent split by the plane y = -0.3 across both tori and the section edge; the side away from the cusp, held to the mutual-trim reference (ADR-0073).
    blend_cusp_corner_crescent_fillet_split_oblique => run "blend/cusp-corner-crescent-fillet-split-oblique";
    /// A second fillet, on a bottom line edge the cusp join leaves alone, of the filleted crescent, held to the mutual-trim reference (ADR-0073).
    blend_cusp_corner_crescent_fillet_second_blend => run "blend/cusp-corner-crescent-fillet-second-blend";

    /// A lip's underside arc filleted to an overhang tip, the cusp of FTC-06,
    /// its edges of opposite senses: the pillar wall cuts the exact stripe,
    /// kept as one face rather than Open CASCADE's two patches. Both hands at
    /// radii 0.05, 0.1 and 0.3 match Open CASCADE's measures (ADR-0079).
    blend_cusp_overhang_tip_fillet => run "blend/cusp-overhang-tip-fillet";
    /// The lip's underside arc chamfered to the overhang tip: the exact cone
    /// cut by the pillar, transverse at the spine. Both hands at distances
    /// 0.05, 0.1 and 0.3 match Open CASCADE's measures (ADR-0079).
    blend_cusp_overhang_tip_chamfer => run "blend/cusp-overhang-tip-chamfer";
    /// The pillar's concave underside arc at the same overhang tip: both
    /// kernels refuse it, Arris as `TangentChain` (ADR-0079).
    blend_cusp_overhang_tip_pillar_fillet => run "blend/cusp-overhang-tip-pillar-fillet";
    /// FTC-06's eight concave requests need fitted caps distinct from the
    /// torus; the convex exact cut cannot build them (ADR-0079).
    #[ignore = "concave overhang ends are refused as TangentChain; Open CASCADE builds them with fitted caps (ADR-0079)"]
    regression_nist_ftc_06_concave_overhang_fillet => run "regression/nist-ftc-06-concave-overhang-fillet";
    /// A pocket's vertical corner filleted: a concave blend adding material, at
    /// a concave corner with the floor and a convex one with the block's top.
    blend_pocket_corner_fillet => run "blend/pocket-corner-fillet";
    /// A square boss's vertical corner filleted down to its plate.
    blend_boss_corner_fillet => run "blend/boss-corner-fillet";
    /// A disc whose outline is two half circles, both filleted in one call:
    /// a closed chain of two open arcs at tangent vertices, the shape a rim has
    /// in the real parts where the file splits it at its seam.
    blend_split_rim_disc_fillet => run "blend/split-rim-disc-fillet";
    /// The shrunk CTC-04 corner: a chamfered stadium's chamfer foot filleted,
    /// the chain running on at a vertex of four edges where both its faces
    /// turn tangentially, each junction the ball's great circle between the two
    /// tangent edges, both cut (ADR-0039). Open CASCADE's cylinder-against-cone
    /// blend is walked, so the measures are held to the closed forms' band.
    blend_chamfered_stadium_foot_fillet => run "blend/chamfered-stadium-foot-fillet";
    /// The chamfer twin of `blend_chamfered_stadium_foot_fillet`: each junction
    /// a chord between the two tangent edges, both cut (ADR-0039).
    blend_chamfered_stadium_foot_chamfer => run "blend/chamfered-stadium-foot-chamfer";
    /// The concave twin: a stadium pocket's floor outline chamfered, the
    /// chamfer's root against the wall filleted, adding material round the
    /// whole outline through four vertices of four edges (ADR-0039).
    blend_stadium_pocket_chamfer_root_fillet => run "blend/stadium-pocket-chamfer-root-fillet";
    /// A hexagonal prism with its top edges chamfered, the foot of one facet
    /// filleted: each end reaches a vertex of four edges whose faces across are
    /// two, the next side face and the next facet, a fan. The end is an arc on
    /// each, and the extra edge between them is cut where the blend crosses it
    /// (ADR-0043; CTC-01's 12 plane × plane edges).
    blend_hex_chamfer_foot_fan_fillet => run "blend/hex-chamfer-foot-fan-fillet";
    /// The chamfer twin of `blend_hex_chamfer_foot_fan_fillet`: a chord on
    /// each piece across (ADR-0043).
    blend_hex_chamfer_foot_fan_chamfer => run "blend/hex-chamfer-foot-fan-chamfer";
    /// The shrunk CTC-04 and FTC-09 pin: a split disc's rim chamfered into two
    /// half cones, one half of the chamfer's foot filleted, the chain running on
    /// into the other half where both its faces turn at the split. Two rings
    /// meet at both ends, each junction the ball's meridian between the two
    /// split rulings, both cut (ADR-0039 §2).
    blend_split_pin_foot_fillet => run "blend/split-pin-foot-fillet";
    /// CTC-04's chamfered wall, read from STEP, its foot filleted: the walls
    /// turn round their rounded corners at faces tangent only to 9e-10 as
    /// read, which the blend's own tolerance takes as tangent (ADR-0040).
    blend_nist_ctc_04_chamfered_wall_fillet => run "blend/nist-ctc-04-chamfered-wall-fillet";
    /// CTC-01's elliptic crease where two equal cylinders whose axes meet
    /// cross, read from STEP and filleted: a walked stripe that narrows to a
    /// pole at the vertex where the cylinders turn tangent, and runs on down
    /// the tangent corner at its other end (ADR-0062 §5).
    blend_nist_ctc_01_crossing_cylinders_crease_fillet => run "blend/nist-ctc-01-crossing-cylinders-crease-fillet";
    /// NIST CTC-05's AP203 solid #249, the convex edge between its rational
    /// B-spline face and a torus filleted alone: a vanishing end at v84
    /// whose ball misses the vertex, where the stripe stops short and the
    /// edge's remnant runs on (ADR-0074), and a chain on through v115, a
    /// kink tangent within the vertex's tolerance (ADR-0075), refused as
    /// `VertexBlend` at the chain's tangent vertex v31, whose walked runs'
    /// balls stand apart; Open CASCADE builds an invalid body (ADR-0062,
    /// steps 9b and 10a).
    blend_nist_ctc_05_ap203_nurbs_torus_fillet => run "blend/nist-ctc-05-ap203-nurbs-torus-fillet";
    /// The same elbow turned half a turn about y and moved, the pose the
    /// nightly's elbow property shrank to: toward the vanishing end the
    /// faces meet 3.6e-4 rad off tangent, and a ball's centre is polished
    /// past a residual within rounding of its coordinates, or its section
    /// stands off the root by more than the fit's share and the walked
    /// surface's fit runs out of spans. Held to the unposed fixture's
    /// record of changes (`analytic.pose_of`).
    blend_elbow_posed_fit_span_limit => run "blend/elbow-posed-fit-span-limit";
    /// The same edge in CTC-05's AP242 edition 1, solid #1205, its B-spline
    /// face one rational Bézier patch and its vertices' tolerance wider
    /// than the edge's: the stripe stops short at v80 inside the vertex's
    /// own tolerance, past `max_tolerance`, and the chain through the kink
    /// builds as the AP203 edition's, held to that edition's second-oracle
    /// change (ADR-0074, ADR-0060 as amended).
    blend_nist_ctc_05_ap242_nurbs_torus_fillet => run "blend/nist-ctc-05-ap242-nurbs-torus-fillet";
    /// CTC-05 AP242's battery edge e258 at r 0.978 (the e256 fixture's edge
    /// mirrored): the same vanishing end and chain, built and held to the
    /// second oracle's change (ADR-0074, ADR-0075).
    blend_nist_ctc_05_ap242_battery_edge_fillet => run "blend/nist-ctc-05-ap242-battery-edge-fillet";
    /// A stadium's whole top outline filleted in one call: line, arc, line, arc,
    /// a closed chain through four tangent vertices.
    blend_stadium_outline_fillet => run "blend/stadium-outline-fillet";
    /// A stadium turned in space, its outline filleted through one named edge:
    /// the two half tori of one torus are a pair the checker's S5 leaves
    /// undecided at `Full`, where the same body unturned has nothing unchecked.
    #[ignore = "S5 leaves two faces of one torus undecided in a turned pose: f19 (torus) against f20 (torus) is not decided, so Full has an unchecked pair (docs/BACKLOG.md, coincident tori in S5; found by the C6 outline property)"]
    regression_turned_stadium_fillet_torus_pair => run "regression/turned-stadium-fillet-torus-pair";
    /// A frustum's top rim filleted: a plane against a cone along a coaxial
    /// circle, convex, the blend a ring torus (ADR-0036).
    blend_frustum_rim_fillet => run "blend/frustum-rim-fillet";
    /// The same rim chamfered: a cone coaxial with the frustum.
    blend_frustum_rim_chamfer => run "blend/frustum-rim-chamfer";
    /// A conical boss's base on its disc filleted: the cone row concave, the
    /// torus adding material.
    blend_cone_boss_base_fillet => run "blend/cone-boss-base-fillet";
    /// The same base chamfered, concave.
    blend_cone_boss_base_chamfer => run "blend/cone-boss-base-chamfer";
    /// A frustum revolved a half turn, its rim's half circle filleted: the cone
    /// row's open arc, ended on the two planes through the axis.
    blend_half_frustum_rim_fillet => run "blend/half-frustum-rim-fillet";
    /// The same half frustum's rim arc chamfered: a cone over the arc's range.
    blend_half_frustum_rim_chamfer => run "blend/half-frustum-rim-chamfer";
    /// A turned part's shoulder, a cylinder into a coaxial cone, chamfered: a
    /// cone through the two contacts, both faces' seams shortened.
    blend_turned_shoulder_chamfer => run "blend/turned-shoulder-chamfer";
    /// A turned part's shoulder, a cylinder into a coaxial cone, filleted: the
    /// blend a ring torus coaxial with both. Open CASCADE's blend is a B-spline
    /// off the torus, so the fixture's closed forms come with the pair.
    blend_turned_shoulder_fillet => run "blend/turned-shoulder-fillet";
    /// A cylinder capped by a coaxial spherical dome, its rim filleted: a
    /// circle meridian against a line, the blend a ring torus coaxial with
    /// both, both faces' seams shortened.
    blend_dome_rim_fillet => run "blend/dome-rim-fillet";
    /// The dome's rim chamfered: the cone through the cylinder's contact and
    /// the sphere's at the chord.
    blend_dome_rim_chamfer => run "blend/dome-rim-chamfer";
    /// A torus ring cut square to its axis, both rims filleted: a plane against
    /// a coaxial torus along two parallels, convex.
    blend_cut_torus_rims_fillet => run "blend/cut-torus-rims-fillet";
    /// The cut ring's rims chamfered: a cone through the floor's contact and
    /// the tube's at the chord.
    blend_cut_torus_rims_chamfer => run "blend/cut-torus-rims-chamfer";
    /// A toroidal bead on a disc, both roots filleted: a plane against a
    /// coaxial torus along two parallels, concave, the blend adding material.
    blend_bead_root_fillet => run "blend/bead-root-fillet";
    /// The bead's roots chamfered, concave.
    blend_bead_root_chamfer => run "blend/bead-root-chamfer";
    /// A convex fillet running into a step, as NIST CTC-03's and FTC-08's
    /// sampled edges do: the end is a mixed corner, whose convex corner edge
    /// the trim lengthens past the vertex and whose face across takes the
    /// spandrel (ADR-0038).
    blend_fillet_into_a_step => run "blend/fillet-into-a-step";
    /// The chamfer twin: the step's face takes the triangle between the chord
    /// and the corner.
    blend_chamfer_into_a_step => run "blend/chamfer-into-a-step";
    /// The step's face leaning back and overhanging: an ellipse across, the
    /// slanted corner edge lengthened along its own line.
    blend_fillet_into_a_leaning_step => run "blend/fillet-into-a-leaning-step";
    /// A concave fillet at a mixed corner at both ends, the mirror image of
    /// a convex one into a step: the concave corner edges lengthen.
    blend_concave_fillet_into_a_step => run "blend/concave-fillet-into-a-step";
    /// A fillet on a half-turned part's end face running into its riser, a
    /// cone (and a cylinder in the variant): the mixed corner on a curved
    /// face across, the ruling lengthened down the end face and the end traced
    /// on the riser (ADR-0037, ADR-0038).
    blend_fillet_into_a_turned_step => run "blend/fillet-into-a-turned-step";
    /// The chamfer twin: the chamfer's plane meets the riser in a conic,
    /// exact, and the riser takes the end from outside.
    blend_chamfer_into_a_turned_step => run "blend/chamfer-into-a-turned-step";
    /// A ring's open arc running into a step at both ends, the planes through
    /// its axis: each vertical edge lengthened down the cylinder, the step
    /// taking the torus's section (ADR-0038).
    blend_rim_fillet_into_a_step => run "blend/rim-fillet-into-a-step";
    /// The chamfer twin: a quarter cone, the steps taking its triangle.
    blend_rim_chamfer_into_a_step => run "blend/rim-chamfer-into-a-step";
    /// The step moved off the axis at one end: a plane parallel to it, which
    /// takes the torus's section traced and fitted (ADR-0037, ADR-0038).
    blend_rim_fillet_into_an_off_axis_step => run "blend/rim-fillet-into-an-off-axis-step";
    /// A plate with two round bosses nearly on each other, the first's foot
    /// chamfered, the body turned 45° about y: the chamfer's cone against the
    /// second wall's cylinder (parallel axes, 0.3 apart) is refused in this
    /// pose and built at rest (found by `blend_prop`'s end families).
    #[ignore = "Unsupported, a cone against a cylinder: the quartic's trace does not decide in this pose (found by the end families' property in `blend_prop`)"]
    regression_twin_boss_foot_turned_chamfer_cone_cylinder => run "regression/twin-boss-foot-turned-chamfer-cone-cylinder";
    /// An ogive bar end, two arcs meeting at a corner, its ruling filleted: two
    /// cylinders with parallel axes, convex, the blend a cylinder.
    blend_ogive_bar_ruling_fillet => run "blend/ogive-bar-ruling-fillet";
    /// A figure eight's waist filleted: two cylinders with parallel axes,
    /// concave, the blend a cylinder adding material.
    blend_figure_eight_waist_fillet => run "blend/figure-eight-waist-fillet";
    /// The ogive bar's corner chamfered at a chord `d` on each arc: a plane
    /// through the two contact rulings, where Open CASCADE writes a B-spline.
    blend_ogive_bar_ruling_chamfer => run "blend/ogive-bar-ruling-chamfer";
    /// A figure eight's waist chamfered at a chord `d` on each disc: a plane
    /// adding material.
    blend_figure_eight_waist_chamfer => run "blend/figure-eight-waist-chamfer";
    /// The ogive bar's tip ruling ending on an oblique plane: the ball's cylinder
    /// cut in an ellipse, no cap across.
    blend_ogive_bar_oblique_end_fillet => run "blend/ogive-bar-oblique-end-fillet";
    /// The ogive bar's tip ruling ending on a cylinder across, the end traced.
    blend_ogive_bar_cylinder_end_fillet => run "blend/ogive-bar-cylinder-end-fillet";
    /// The tip's ruling and a cap arc both filleted: a ruling stripe at a
    /// vertex of two blends is refused by name.
    blend_ogive_bar_ruling_and_cap_fillet => run "blend/ogive-bar-ruling-and-cap-fillet";
    /// A cube whose filleted edge lies 1.3e-7 off one of its faces in the file,
    /// as two of NIST FTC-06's edges do: within the edge's tolerance, outside
    /// the face's.
    #[ignore = "kernel bug: Internal(Geometry(NotOnSurface)), a blend curve 1.3e-7 off the plane it is drawn on, held to the faces' tolerance where the edge's covers it (docs/BACKLOG.md, a blend of an edge off its face)"]
    regression_edge_off_its_plane_fillet => run "regression/edge-off-its-plane-fillet";
    /// NIST CTC-03's solid #101, one of two plane-against-plane edges filleted
    /// at the battery's radius: the blend's output fails the checker at L2 (a
    /// loop's pcurves jump 4.6e-7 in (u, v)) where Open CASCADE builds the
    /// body. A release build does not check, so the battery's census counted the
    /// edge as built.
    #[ignore = "kernel bug: the blend's output fails the checker at L2, pcurves 4.6e-7 apart where the file's faces are 1e-7 tolerant (docs/BACKLOG.md, a blend's output at a loosely written corner)"]
    regression_nist_ctc_03_two_plane_edges_fillet_checker_fault => run "regression/nist-ctc-03-two-plane-edges-fillet-checker-fault";
    /// A boss's root filleted where its contact on the plate's top runs into
    /// a slanted hole's elliptical rim: Open CASCADE rolls the ball on the
    /// ellipse between the two crossings.
    #[ignore = "BlendTooLarge: the contact runs over an elliptical rim, and a run-over's E is a line or a circle (ADR-0071 §3)"]
    regression_standoff_root_fillet_runs_into_a_slanted_hole => run "regression/standoff-root-fillet-runs-into-a-slanted-hole";
    /// A box cut to a barrel and a plane beside the corner, the vertical edge
    /// at the origin blended: its end reaches a vertex of four edges whose faces
    /// across are a plane and a cylinder, a fan of two with a curved piece,
    /// where Open CASCADE cuts the end on each and puts a vertex on the ridge
    /// (ADR-0043).
    blend_barrel_ridge_fan_fillet => run "blend/barrel-ridge-fan-fillet";
    /// The chamfer twin of `blend_barrel_ridge_fan_fillet`.
    blend_barrel_ridge_fan_chamfer => run "blend/barrel-ridge-fan-chamfer";
    /// A slab's top edge filleted at 2 over a cross hole whose top is 0.5
    /// below it: the contact on the end face runs through the hole's rim,
    /// and the ball rolls on the rim between the two crossings, the rolled
    /// face walked from the top's contact to the rim (ADR-0071).
    blend_lip_fillet_runs_into_a_hole => run "blend/lip-fillet-runs-into-a-hole";
    /// A boss 0.3 inside a plate's edge, its root filleted at 0.6: the ring's
    /// contact on the plate's top runs over the plate's front edge, and the
    /// ball rolls on that edge between the two crossings, the torus left in
    /// one face open at the rolled face (ADR-0071).
    blend_standoff_root_fillet_runs_off_the_plate => run "blend/standoff-root-fillet-runs-off-the-plate";
    /// The pi mount plate's front standoffs, shrunk: the ring's contact runs
    /// off the plate's edge 14 degrees off the edge's tangent, where the
    /// rolled face's foot on the boss stays within the tolerance of the
    /// torus far from the crossing, and the tracer holds that stretch as one
    /// touch (ADR-0061).
    blend_standoff_root_fillet_runs_off_at_a_shallow_angle => run "blend/standoff-root-fillet-runs-off-at-a-shallow-angle";
    /// A boss's root filleted where its contact on the plate's top runs into
    /// a hole's rim: the ball rolls on the rim between the two crossings.
    blend_standoff_root_fillet_runs_into_a_hole => run "blend/standoff-root-fillet-runs-into-a-hole";
    /// A hole's rim filleted where its contact on the top runs off the
    /// plate's front edge: the convex ring rolls on that edge.
    blend_hole_rim_fillet_runs_off_the_plate => run "blend/hole-rim-fillet-runs-off-the-plate";
    /// A block under a convex roof of three planes, the rise at the origin
    /// blended: its end reaches a vertex of five edges whose faces across are a
    /// fan of three, one arc on each and a vertex on each of the two ridges, as
    /// Open CASCADE builds it (ADR-0043).
    blend_roof_fan_three_fillet => run "blend/roof-fan-three-fillet";
    /// The chamfer twin of `blend_roof_fan_three_fillet`.
    blend_roof_fan_three_chamfer => run "blend/roof-fan-three-chamfer";
    /// A rounded block under an oblique top, one top line filleted: the
    /// chain's walls turn into the corner cylinders along rulings that lean
    /// out of the ball's normal plane at four vertices, where the stripes
    /// meet on one ball off the vertex (ADR-0072). Held to a second
    /// oracle's measurements, Open CASCADE's corner blends missing the
    /// rolling ball (ADR-0073).
    blend_rounded_block_oblique_top_fillet => run "blend/rounded-block-oblique-top-fillet";
    /// A ring whose two top rims are both chamfered 2.5 on a face 4 wide: the contacts swap order, refused `BlendTooLarge`.
    blend_chamfer_two_rims_use_up_face => run "blend/chamfer-two-rims-use-up-face";
    /// The same ring chamfered on both rims and cut across by a cylinder: the chamfer's refusal ends the run, the cut never reached.
    blend_chamfer_two_rims_use_up_face_then_cut => run "blend/chamfer-two-rims-use-up-face-then-cut";
    /// A 10-cube's top face pushed out by 2: a 10 × 10 × 12 block.
    offset_box_top_pushed => run "offset/box-top-pushed";
    /// A 10-cube's top face pulled in by 2: a 10 × 10 × 8 block.
    offset_box_top_pulled => run "offset/box-top-pulled";
    /// A 10-cube with every face pushed out by 1: a 12-cube, sharp joins.
    offset_box_whole_out => run "offset/box-whole-out";
    /// A 10-cube with every face pulled in by 1: an 8-cube.
    offset_box_whole_in => run "offset/box-whole-in";
    /// An extruded L's inner face pushed and pulled: the short arm's top
    /// trimmed or extended to meet it, two concave edges among the four
    /// recomputed.
    offset_l_inner_face => run "offset/l-inner-face";
    /// A blind pocket's floor pushed (shallower) and pulled (deeper): the
    /// four walls trimmed or extended. Open CASCADE returns the bare closed
    /// shell, made the solid it bounds (ADR-0048 §4).
    offset_pocket_floor => run "offset/pocket-floor";
    /// A trapezoid prism's top pushed past where its sloped sides meet: the
    /// top's edges would end before they start, refused as `Vanishes`
    /// where Open CASCADE drops the face.
    offset_wedge_top_past_ridge => run "offset/wedge-top-past-ridge";
    /// A square pyramid with one side pushed: the four sides no longer meet
    /// at the apex, refused as `VertexSplits` where Open CASCADE splits it
    /// into an edge.
    offset_pyramid_side_pushed => run "offset/pyramid-side-pushed";
    /// A cylinder's top cap pushed out by 3 and pulled in by 3: the wall
    /// extended along its rulings or trimmed, the cap's circle its section.
    offset_cylinder_top_pushed => run "offset/cylinder-top-pushed";
    /// A plate's through-hole wall pushed (the hole narrows to radius 2)
    /// and pulled (it widens to 4): the wall a coaxial cylinder, its seam
    /// kept in the seam's plane.
    offset_hole_wall_pushed => run "offset/hole-wall-pushed";
    /// A cylinder with all three faces moved out and in: sharp rims where
    /// the offset cap meets the offset wall.
    offset_cylinder_whole => run "offset/cylinder-whole";
    /// A frustum's cone side pushed and pulled: the coaxial cone d·√2
    /// wider, the rims its sections at the fixed planes.
    offset_frustum_side => run "offset/frustum-side";
    /// A boss capped by a hemisphere with the dome moved: the concentric
    /// sphere, the pole kept on the axis.
    offset_boss_dome => run "offset/boss-dome";
    /// A ring torus offset whole, out and in: the same major radius, the
    /// tube radius moved.
    offset_torus_ring => run "offset/torus-ring";
    /// A half horn's torus face moved in or out would lose its pole.
    offset_horn_torus_pole => run "offset/horn-torus-pole";
    /// A hole's wall moved past its own radius: the cylinder collapses,
    /// refused as `SurfaceCollapses` where Open CASCADE builds an
    /// inverted one.
    offset_hole_wall_collapses => run "offset/hole-wall-collapses";
    /// An elliptic cylinder's wall moved: the parallel curve of an ellipse
    /// is no ellipse, refused as `NoExactOffset`.
    offset_ellipse_wall_pushed => run "offset/ellipse-wall-pushed";
    /// A rounded cube's top face moved out and in: every face tangent to
    /// the next, the whole body dragged — planes moved, blend cylinders and
    /// corner spheres re-radiused, each tangent edge carried.
    offset_rounded_box_whole => run "offset/rounded-box-whole";
    /// The rounded cube moved in past its blends' radius: the dragged
    /// cylinders and spheres collapse, refused as `SurfaceCollapses`.
    offset_rounded_box_in_past_radius => run "offset/rounded-box-in-past-radius";
    /// A block's top face pushed and pulled with its filleted edge: the
    /// blend and the front face beyond it dragged along the tangent chain.
    offset_fillet_dragged => run "offset/fillet-dragged";
    /// A pocket's wall pushed and pulled with its floor fillet: the
    /// concave blend and the floor beyond it dragged, the blend tightened
    /// or widened about its own axis.
    offset_pocket_wall_dragged => run "offset/pocket-wall-dragged";
    /// A fillet sliced by an oblique flat, the top pulled: the dragged
    /// strip of blend shrinks clear of the fixed flat, refused as `Gap`.
    offset_fillet_cut_gap => run "offset/fillet-cut-gap";
    /// The same sliced block's top pushed: the dragged strip meets the
    /// fixed flat further up it, their section a new line.
    offset_fillet_cut_pushed => run "offset/fillet-cut-pushed";
    /// A pocket's floor pulled below the block's bottom face: the walls
    /// run through a face no moved face touches, refused as
    /// `SelfIntersects` from the `Full` report.
    offset_pocket_floor_through => run "offset/pocket-floor-through";
    /// A boss's side pushed past the plate's own side: the boss hangs
    /// through the plate's edge, refused as `SelfIntersects`.
    offset_boss_through_side => run "offset/boss-through-side";
    /// A 10-cube hollowed inward to a wall of 2, open on top.
    shell_box_top_in => run "shell/box-top-in";
    /// An inward shell through the three coplanar top faces of a fuse.
    shell_fused_box => custom "shell/fused-box", |dir| shell::run(dir, 3);
    /// The small cap remains above a sealed cavity at thickness 1.
    shell_vanishing_rim => custom "shell/vanishing-rim", |dir| shell::run(dir, 1);
    /// At thickness 0.05 the chamfered stock still has an open rim.
    shell_chamfer_rim_open => run "shell/chamfer-rim-open";
    /// A 10-cube hollowed outward to a wall of 2, open on top: the skin runs up to the opening's plane.
    shell_box_top_out => run "shell/box-top-out";
    /// A 10-cube hollowed inward with no opening: a closed void, the second shell reversed.
    shell_box_closed_in => run "shell/box-closed-in";
    /// A 10-cube hollowed outward with no opening: the cube's faces the void inside a 14-cube.
    shell_box_closed_out => run "shell/box-closed-out";
    /// A 10-cube hollowed inward, open on top and bottom: a square tube, genus 1.
    shell_box_tube => run "shell/box-tube";
    /// An extruded L hollowed inward to a wall of 1, open at its long arm's end.
    shell_l_bracket => run "shell/l-bracket";
    /// A 10-cube hollowed inward, open on top and front, which share an edge: each rim face one loop.
    shell_box_top_side_in => run "shell/box-top-side-in";
    /// A 10-cube hollowed outward, open on top and front, which share an edge.
    shell_box_top_side_out => run "shell/box-top-side-out";
    /// A 10-cube hollowed inward, open on three faces meeting at a corner: the corner in no face.
    shell_box_three_in => run "shell/box-three-in";
    /// A 10-cube hollowed outward, open on three faces meeting at a corner.
    shell_box_three_out => run "shell/box-three-out";
    /// A wedge hollowed inward, open on both slanted faces, which share the ridge.
    shell_wedge_in => run "shell/wedge-in";
    /// A wedge hollowed outward, open on both slanted faces: the skin runs to the ridge extended.
    shell_wedge_out => run "shell/wedge-out";
    /// A cylinder hollowed inward, open at both ends: a tube, genus 1.
    shell_tube_in => run "shell/tube-in";
    /// A cylinder hollowed outward, open at both ends: the side the bore.
    shell_tube_out => run "shell/tube-out";
    /// A revolved cup (floor, torus fillet, cone) hollowed inward, open at the top.
    shell_cup_in => run "shell/cup-in";
    /// A revolved cup (floor, torus fillet, cone) hollowed outward, open at the top.
    shell_cup_out => run "shell/cup-out";
    /// A hemisphere hollowed inward, open on its flat: the skin through the pole.
    shell_bowl_in => run "shell/bowl-in";
    /// A hemisphere hollowed outward, open on its flat.
    shell_bowl_out => run "shell/bowl-out";
    /// A ball hollowed inward with no opening: a spherical void.
    shell_sphere_closed_in => run "shell/sphere-closed-in";
    /// A ball hollowed outward with no opening: the ball the void.
    shell_sphere_closed_out => run "shell/sphere-closed-out";
    /// A torus ring hollowed inward with no opening: a toroidal void.
    shell_torus_closed_in => run "shell/torus-closed-in";
    /// A torus ring hollowed outward with no opening: the ring the void.
    shell_torus_closed_out => run "shell/torus-closed-out";
    /// A pin hollowed inward past its radius: `SurfaceCollapses`, refused.
    shell_pin_collapses => run "shell/pin-collapses";
    /// An elliptic prism hollowed inward: `NoExactOffset`, refused.
    shell_ellipse_wall => run "shell/ellipse-wall";
    /// A 10-cube with its vertical edges filleted, hollowed inward open on
    /// top: each blend moves with its tangent sides, re-radiused to r - t.
    shell_rounded_box_in => run "shell/rounded-box-in";
    /// The same rounded cube shelled outward: each blend re-radiused to r + t.
    shell_rounded_box_out => run "shell/rounded-box-out";
    /// A block filleted along its top-front edge, its top opened: the blend
    /// would drag the opening, refused as `OpeningDragged`.
    shell_fillet_neighbour_open => run "shell/fillet-neighbour-open";
    /// A closed plate hollowed past its half-thickness: refused.
    shell_plate_past_half => run "shell/plate-past-half";
    /// A block with a boss hollowed past the boss's radius: refused.
    shell_boss_past_radius => run "shell/boss-past-radius";
    /// A pyramid on an oblong base hollowed: its apex splits, `VertexSplits`.
    shell_pyramid_apex => run "shell/pyramid-apex";
    /// A pocket whose floor is thinner than two walls, hollowed: the floor's
    /// skin runs through the bottom's, `SelfIntersects` from the `Full` report.
    shell_pocket_floor_thin => run "shell/pocket-floor-thin";
    /// A cube split mid-height: a box on either side.
    split_box_mid => run "split/box-mid";
    /// A cube split obliquely across a corner: a tetrahedron and the cube less it.
    split_box_corner => run "split/box-corner";
    /// A plane above the body: the positive side is empty and the split is refused naming the body.
    split_box_plane_misses => run "split/box-plane-misses";
    /// A cylinder split across its axis.
    split_cylinder_across => run "split/cylinder-across";
    /// The B-spline twin of a cylinder split by an oblique plane across its
    /// wall (ADR-0061).
    split_nurbs_cylinder_oblique => run "split/nurbs-cylinder-oblique";
    /// A tube split across its axis: annulus caps.
    split_tube_across => run "split/tube-across";
    /// A sphere split off-centre.
    split_sphere_off_centre => run "split/sphere-off-centre";
    /// A plate with a row of three holes split by a plane through the row, off the holes' axes.
    split_plate_holes_through_row => run "split/plate-holes-through-row";
    /// A U-bracket split across both arms: the positive side is two lumps.
    split_u_bracket_across_arms => run "split/u-bracket-across-arms";
    /// A box with filleted verticals split across the fillets.
    split_rounded_box_through_fillets => run "split/rounded-box-through-fillets";
    /// A cylinder with its rim filleted split through the torus band.
    split_rim_filleted_cylinder_through_torus => run "split/rim-filleted-cylinder-through-torus";
    /// A shelled box split across its walls: the cap is a ring.
    split_shelled_box_across_walls => run "split/shelled-box-across-walls";
    /// A cylinder split by a plane through its axis and its seam: the seam a cap edge.
    split_cylinder_axial_seam => run "split/cylinder-axial-seam";
    /// A cylinder split by a plane through its axis off its seam: the seam kept on one side, as Open CASCADE keeps it.
    split_cylinder_axial_off_seam => run "split/cylinder-axial-off-seam";
    /// A plane tangent to a cylinder along its seam: nothing crosses, refused as `NoCrossing`.
    split_cylinder_plane_tangent => run "split/cylinder-plane-tangent";
    /// An L-block split in the plane of its step face: no cap over the step, which goes to the side its normal bounds.
    split_l_block_at_step => run "split/l-block-at-step";
    /// A cube split diagonally through two opposite edges: each side keeps one of them.
    split_box_through_edges => run "split/box-through-edges";
    /// A cube split by a plane through one vertex: a corner tetrahedron and the cube less it.
    split_box_through_vertex => run "split/box-through-vertex";
    /// A plate's hole wall tangent to the plane that crosses the plate: the slit, refused as `TangentContact`.
    split_plate_hole_tangent => run "split/plate-hole-tangent";
    /// A cone split through its apex and axis: a half cone on either side.
    split_cone_through_apex => run "split/cone-through-apex";
    /// A sphere split through both poles: a hemisphere on either side.
    split_sphere_through_poles => run "split/sphere-through-poles";
    /// A plane tangent to a sphere at its pole: refused as `NoCrossing`.
    split_sphere_tangent_at_pole => run "split/sphere-tangent-at-pole";
    /// The same plate split off the hole's seam: refused as `TangentContact` as at it.
    split_plate_hole_tangent_off_seam => run "split/plate-hole-tangent-off-seam";
    /// A 40×30 rectangle as a one-face sheet: the plate's surface properties.
    sheet_planar_face_rectangle => run "sheet/planar-face-rectangle";
    /// A disc on a plane normal to x: one face, one closed edge.
    sheet_planar_face_disc => run "sheet/planar-face-disc";
    /// A slot with two end arcs and two bores: three loops on one face.
    sheet_planar_face_slot_two_holes => run "sheet/planar-face-slot-two-holes";
    /// A half disc, a line and an arc.
    sheet_planar_face_half_disc => run "sheet/planar-face-half-disc";
    /// NIST FTC-08's edge at (59.69, 30.48, 44.831) filleted alone at r 0.2721,
    /// a chain of three: the output fails the checker at L2 where Open CASCADE
    /// builds it, as it did before the blend's tangency took the faces'
    /// tolerance. A release build does not check, so the census counted it as
    /// built.
    #[ignore = "kernel bug: the blend's output fails the checker at L2, two loops' pcurves jump 3.1e-7 and 2.4e-6 in (u, v) (docs/BACKLOG.md, a blend's output at a loosely written corner)"]
    regression_nist_ftc_08_fillet_pcurve_jump_checker_fault => run "regression/nist-ftc-08-fillet-pcurve-jump-checker-fault";
    /// A rounded bar turned 45° about y and moved to z = 100, split by an
    /// oblique plane through its centre, the cut face pressed out by 0.05: the
    /// section is a traced curve on each fillet cylinder and `offset_faces`
    /// returns a body that fails the checker (vertices 2.6e-7 off their edges'
    /// curves, pcurves jumping 1.5e-2 in (u, v)); the same body made as the
    /// common with a half-space box offsets clean.
    #[ignore = "kernel bug: offset_faces of a split side's cut face fails the checker at V2, V3 and L2, 2.6e-7 and 1.5e-2 (docs/BACKLOG.md, a split side's cap offset)"]
    regression_split_cap_offset_checker_fault => run "regression/split-cap-offset-checker-fault";
    /// Open CASCADE's own STEP of `blend/bead-root-fillet`, read as a part: its
    /// walked blend of degree 2 by 14, on which the reader fits a contact's
    /// pcurve for minutes and then refuses it.
    #[ignore = "reader: no pcurve, #21 on face #149, the fit's normal equations singular on Open CASCADE's walked blend surface after minutes of fitting (docs/BACKLOG.md, a walked blend's file)"]
    regression_bead_root_fillet_occt_step => run "regression/bead-root-fillet-occt-step";
    /// Open CASCADE's own STEP of `blend/nurbs-cap-cylinder-rim-fillet`, read
    /// as a part: its blend walked round the rim as a B-spline surface.
    #[ignore = "reader: not finished after 11 minutes on Open CASCADE's walked blend surface (docs/BACKLOG.md, a walked blend's file)"]
    regression_nurbs_cap_cylinder_rim_fillet_occt_step => run "regression/nurbs-cap-cylinder-rim-fillet-occt-step";
    /// An exact through-bore separates a plate into two touching lumps after
    /// both operands undergo the same rotation and large translation.
    #[ignore = "a cycle of f10's arrangement does not turn once"]
    regression_tangent_through_bore_far_pose => run "regression/tangent-through-bore-far-pose";
    /// Open CASCADE's own STEP of the two-rim collar cut, read as a part.
    #[ignore = "STEP reader: solid #15 has two uses of e2 in the same direction"]
    regression_benchcad_shaft_collar_two_rims_occt_step => run "regression/benchcad-shaft-collar-two-rims-occt-step";
    /// Lowering the seam by half a face tolerance still ought to cut the collar.
    #[ignore = "SplitFault::Turn on the drill seam after its near-cap ruling is imaged"]
    regression_benchcad_shaft_collar_seam_within_tolerance => custom
        "regression/benchcad-shaft-collar-seam-within-tolerance",
        benchcad_shaft_collar::seam_within_tolerance;
    /// A resolved inboard offset leaves a drill-wall strip below the model's chart resolution.
    #[ignore = "the selected drill-wall strip is below the chart clearance"]
    regression_benchcad_i_beam_fillet_seam_narrow_chart => run
        "regression/benchcad-i-beam-fillet-seam-narrow-chart";
    /// At a tighter parametric tolerance the narrow strip should also survive STEP transfer.
    #[ignore = "Open CASCADE transfers the written STEP with an additional shell and loses volume"]
    regression_benchcad_i_beam_fillet_seam_narrow_chart_step => custom
        "regression/benchcad-i-beam-fillet-seam-narrow-chart", benchcad_i_beam::narrow_chart_step;
    /// Open CASCADE's own STEP of `boolean/fuse-end-disc-tangent-to-wall`,
    /// read as a part: two `VERTEX_POINT`s at the touch on the end rim.
    #[ignore = "reader: #15: loop 0 of f0 is open at junction 2, the file's two VERTEX_POINTs at one point, (6, 0, 2), where the loop arrives at one and leaves at the other (docs/BACKLOG.md, the reader's coincident VERTEX_POINTs)"]
    regression_fuse_end_disc_tangent_to_wall_occt_step => run "regression/fuse-end-disc-tangent-to-wall-occt-step";
    /// A shared turn leaves dangling sections on the crossbar wall.
    #[ignore = "the lower rim touch does not pave the cylinder crossing after the common turn"]
    regression_fuse_pull_handle_cylinder_tangency_turned => run
        "regression/fuse-pull-handle-cylinder-tangency-turned";
    /// A shallow penetration leaves a top-cap segment below its chart clearance.
    #[ignore = "the upright cap segment has no interior point at its chart clearance"]
    regression_fuse_pull_handle_cylinder_tangency_narrow => run
        "regression/fuse-pull-handle-cylinder-tangency-narrow";
    /// A narrow cap piece at a distinct rim crossing must be classified against the boss.
    #[ignore = "the interior sample is in the rim's band and piece selection cannot decide its side"]
    regression_fuse_tangent_boss_coplanar_cap_corner_narrow => run
        "regression/fuse-tangent-boss-coplanar-cap-corner-narrow";
    /// The coplanar fuse would keep the planar sliver bounded at both ends
    /// by the same trimmed line and short circular image.
    #[ignore = "piece selection cannot resolve the cap sliver within the rim's band"]
    regression_fuse_tangent_boss_coplanar_cap_corner_short_seam => run
        "regression/fuse-tangent-boss-coplanar-cap-corner-short-seam";
    /// Open CASCADE's export uses the planar corner for the cap circle's end.
    #[ignore = "the imported long cap circle's rebuilt pcurve crosses the end trim, L5 on cap f3"]
    regression_fuse_tangent_boss_second_union_occt_step => run
        "regression/fuse-tangent-boss-second-union-occt-step";
    /// An off-centre section fit moves the resolved rim pave past the ruling's face tolerances.
    #[ignore = "the resolved rim pave is beyond either face tolerance of the ruling; SplitFault::Turn"]
    regression_fuse_cylinder_rim_pave_off_ruling => run "regression/fuse-cylinder-rim-pave-off-ruling";
    /// The retainer union with its analytic surfaces and curves converted to B-splines in Open CASCADE.
    #[ignore = "L5: the converted B-spline trims cross on both upper plate caps after import"]
    regression_retainer_plate_arc_union_nurbs_step => run "regression/retainer-plate-arc-union-nurbs-step";
    #[ignore = "L5 on the upper cap with shallow clearance inside the vertex band"]
    regression_retainer_plate_arc_union_near_clearance => variant "regression/retainer-plate-arc-union-near-contact", "default";
    #[ignore = "L5 on the upper cap with shallow penetration inside the vertex band"]
    regression_retainer_plate_arc_union_near_penetration => variant "regression/retainer-plate-arc-union-near-contact", "penetration";
    #[ignore = "dangling cylindrical wall section at the model vertex tolerance"]
    regression_retainer_plate_arc_union_offset_split => variant "regression/retainer-plate-arc-union-near-contact", "split";
    #[ignore = "plate cap tessellation chords cross at 0.001 with separated analytic rims"]
    regression_retainer_plate_arc_union_separated_mesh => variant "regression/retainer-plate-arc-union-near-contact", "separated_mesh";
    #[ignore = "plate cap tessellation chords cross at 0.001 with two analytic intersections"]
    regression_retainer_plate_arc_union_intersecting_mesh => variant "regression/retainer-plate-arc-union-near-contact", "intersecting_mesh";
    #[ignore = "plate cap tessellation chords cross at 0.001 with the cylinder seam at 100 degrees"]
    regression_retainer_plate_arc_union_seam_mesh => run "regression/retainer-plate-arc-union-seam-mesh";
    /// `boolean/fuse-cylinder-tangent-inside-near-seam` with the ruling 1.4e-3
    /// rad off the seams: the inner seam's crossing 2.35e-7 inside the rim,
    /// the section's piece from it to the touch hugging the rim.
    #[ignore = "Open CASCADE measures the Arris STEP below the closed form after read-back"]
    regression_fuse_cylinder_tangent_inside_seam_cusp => run "regression/fuse-cylinder-tangent-inside-seam-cusp";
    /// `boolean/fuse-cylinder-tangent-inside-near-seam` with the ruling 1e-9
    /// rad off the seams, the touch merged into the outer seam's vertex.
    #[ignore = "kernel bug: a cycle of the outer cap's arrangement does not turn once, the section leaving the merged vertex 4e-9 rad off the rim's direction, past the angular tie (docs/BACKLOG.md, a touch merged into a vertex)"]
    regression_fuse_cylinder_tangent_inside_seam_hair => run "regression/fuse-cylinder-tangent-inside-seam-hair";
    /// Open CASCADE's STEP of a cylinder capped by a spherical dome, converted
    /// to B-splines: the cap's pole a vertex the reader finds no singular row
    /// for.
    #[ignore = "reader: unsupported entity, a face of one loop wrapping a period with no singular point on its side, the converted sphere cap's pole (docs/BACKLOG.md, a converted sphere cap)"]
    regression_dome_cap_nurbs_read_back => run "regression/dome-cap-nurbs-read-back";
    /// A cylinder whose circles are placed on the axis `(-1, -6.1e-17, 0)`
    /// with no reference direction, as NIST's CTC-04 and FTC-08 write them:
    /// ISO 10303-42's reference direction is world `Y` for an axis along `X`
    /// to rounding (ADR-0026 §4).
    real_axis_placement_along_x_without_reference => part "real/axis-placement-along-x-without-reference";
    /// A cylinder whose side face is bounded by its two circles and no seam,
    /// as NIST's CTC-03, FTC-10 and FTC-11 write it: the reader joins the two
    /// loops by a seam along a ruling (ADR-0026's amendment of step 5).
    real_seamless_cylinder_band => part "real/seamless-cylinder-band";
    /// A surface model of one open shell of one face (FTC-10's Extract.2), read as a sheet (ADR-0057).
    real_surface_model_extract => part "real/surface-model-extract";
    /// STC-07's Fill.1, in inches, read as a one-face sheet.
    real_surface_model_fill => part "real/surface-model-fill";
    /// CTC-02's Split.1, a one-face sheet with two loops.
    real_surface_model_split => part "real/surface-model-split";
    /// Three faces of a box as a `FACE_BASED_SURFACE_MODEL`, read as a sheet.
    real_face_based_surface_model => part "real/face-based-surface-model";
    /// A cone bounded by its base circle alone, its apex implicit, as NIST's
    /// FTC-10 writes its drill points: the reader adds the apex and its seam
    /// (ADR-0026's amendment of step 5).
    real_cone_face_without_its_apex => part "real/cone-face-without-its-apex";
    /// A half ball whose sphere face is bounded by one meridian circle
    /// through both poles, as NIST's FTC-06 writes face #351: the reader
    /// splits the edge at the pole it runs through (ADR-0026's amendment of
    /// step 5).
    real_edge_through_sphere_pole => part "real/edge-through-sphere-pole";
    /// A half ball shown in two AP242 saved views, draughting models that map
    /// its shape — one from a camera, as NIST's CTC-01 AP242 edition writes
    /// it, one displaced: a presentation places nothing, and the reader reads
    /// one solid (ADR-0026's amendment of step 9).
    real_saved_view_draughting_model => part "real/saved-view-draughting-model";
    /// NIST's CTC-01 whole, whose edge #1864 lies 0.0065 off its cylinders:
    /// its pcurve is fitted past the cap, and the cap judges the gap it
    /// leaves (ADR-0026's amendment of step 5).
    real_pcurve_fit_reported_as_gap => part "real/pcurve-fit-reported-as-gap";
    /// NIST's CTC-05 whole, held to the time budget its read once broke:
    /// fits that climbed to their tolerance one costly miss at a time
    /// (ADR-0026's amendment of step 5). Its solid now reads healed
    /// (ADR-0058).
    real_slow_gap_refusal => part "real/slow-gap-refusal";
    /// NIST's FTC-07 whole, whose torus is tangent to a plane on its seam:
    /// the checker's S5 decides the pair as one touch (ADR-0026's amendment
    /// of step 5).
    real_torus_plane_section_undecided => part "real/torus-plane-section-undecided";
    /// CTC-02's base plane and a drafted boss cylinder as a sheet: their
    /// edge's read tolerance holds where the two surfaces meet, `1 / sin θ`
    /// past its gap from the cylinder (ADR-0059).
    real_edge_off_a_drafted_cylinder => part "real/edge-off-a-drafted-cylinder";
    /// FTC-07 AP242's B-spline edge bending 45° within its tolerance: E8
    /// holds it to no crossing, the curve never leaving the tolerance ball.
    real_edge_bending_within_its_tolerance => part "real/edge-bending-within-its-tolerance";
    /// FTC-07 AP242's sphere face whose loop zigzags inside a vertex's
    /// tolerance: L5 holds it to no crossing.
    real_loop_crossing_inside_a_vertex => part "real/loop-crossing-inside-a-vertex";
    /// CTC-04 AP242's cylinder and sphere as a sheet, their edge 0.0506
    /// off one of them: healed by a grown tolerance and named (ADR-0058).
    real_healed_gap_cylinder_meets_sphere => part "real/healed-gap-cylinder-meets-sphere";
    /// CTC-05 AP242's B-spline band and cylinder, their edge 0.0207 off.
    real_healed_gap_nurbs_meets_cylinder => part "real/healed-gap-nurbs-meets-cylinder";
    /// FTC-11 AP242's engraved plane and a cylinder, their edge 0.0141
    /// off: 1.5e-4 of the part, the largest gap of the corpus for its size.
    real_healed_gap_on_an_engraved_plane => part "real/healed-gap-on-an-engraved-plane";
    /// Three faces of a box corner as a sheet, one written with its bounds
    /// turned as Open CASCADE's writer turns them: read with its walk
    /// turned back and named (ADR-0058 §4).
    real_turned_face_in_an_open_shell => part "real/turned-face-in-an-open-shell";
    /// NIST's FTC-09, AP203 geometry only: one solid of 158 faces, read whole.
    real_nist_ftc_09 => part "real/nist-ftc-09";
    /// `real/nist-ftc-09` with one plane wrapped in an `OFFSET_SURFACE` by
    /// hand: the refusal path, held to the refusal it records.
    real_nist_ftc_09_offset => part "real/nist-ftc-09-offset";
    /// NIST's CTC-01: one solid read whole, an exporter's edge fitted past the cap.
    real_nist_ctc_01 => part "real/nist-ctc-01";
    /// NIST's CTC-02: its solid read healed, gaps up to 0.0392 grown (ADR-0058), its surface body as a surface.
    real_nist_ctc_02 => part "real/nist-ctc-02";
    /// NIST's CTC-03: one solid read whole, its seamless bands joined.
    real_nist_ctc_03 => part "real/nist-ctc-03";
    /// NIST's CTC-04: one solid read whole, its three surface bodies refused as surfaces.
    real_nist_ctc_04 => part "real/nist-ctc-04";
    /// NIST's CTC-05: its solid read healed, a gap of 0.0182 grown (ADR-0058), its surface body as a surface.
    real_nist_ctc_05 => part "real/nist-ctc-05";
    /// NIST's FTC-06: one solid read whole, its meridian edge split at the pole it passes.
    real_nist_ftc_06 => part "real/nist-ftc-06";
    /// NIST's FTC-07: one solid read whole.
    real_nist_ftc_07 => part "real/nist-ftc-07";
    /// NIST's FTC-08: one solid read whole.
    real_nist_ftc_08 => part "real/nist-ftc-08";
    /// NIST's FTC-10: one solid read whole, its bands joined and its cones given their apex.
    real_nist_ftc_10 => part "real/nist-ftc-10";
    /// NIST's FTC-11: one solid read whole, its seamless bands joined.
    real_nist_ftc_11 => part "real/nist-ftc-11";
    /// Found by the differential at 256 cases while the turned parts changed
    /// its draw: no blend in it.
    #[ignore = "checker: S5 cannot decide a cylinder against a cone in a twice-fused result, two pairs unchecked at Full (docs/BACKLOG.md, S5 of a cone against a cylinder)"]
    regression_cone_cylinder_fuse_s5_undecided => run "regression/cone-cylinder-fuse-s5-undecided";
    /// Found by the differential at 1000 cases of nightly 2026-09-28's seed: a
    /// revolve cut by an extrusion, the same S5 family as the fuse above.
    #[ignore = "checker: S5 cannot decide a cone against a cylinder in a cut result (docs/BACKLOG.md, S5 of a cone against a cylinder)"]
    regression_revolve_cut_extrusion_s5_undecided => run "regression/revolve-cut-extrusion-s5-undecided";
    /// A hexagon with an off-centre hole revolved about one of its edges,
    /// posed, cut by a cylinder and fused with a prism, drawn by the body
    /// bytes' property (nightly 2026-10-01): the result had a hole loop that
    /// met its outer loop (L5), because a closed section edge's box ignored the
    /// part of its range past the curve's domain; fixed, and what it waited for
    /// was the reader (a closed B-spline edge ending at its seam).
    boolean_body_bytes_revolved_hole_loops_intersect => run "boolean/body-bytes-revolved-hole-loops-intersect";
    /// A cylinder cut by a turned part, fused with a box blended at one edge
    /// (nightly 2026-09-30, case 862, seed `9f2abc6e…`): the fuse refused as
    /// `Internal(Lumps)`, an undecided nesting of two lumps. Cleared by the
    /// work since (the fillet's tolerance and the checker's rounding); kept as
    /// the case it was.
    boolean_cylinder_revolve_common_fillet_box_fuse => run "boolean/cylinder-revolve-common-fillet-box-fuse";
    /// A turned part cut by a cylinder and fused with a thin box (nightly
    /// 2026-10-01, case 476, seed `e016178c…`): `Internal(Builder)` then; Arris
    /// now builds it and agrees with Open CASCADE in the differential, and the
    /// corpus waits on the reader only.
    boolean_revolve_cylinder_cut_box_fuse_builder_fault => run "boolean/revolve-cylinder-cut-box-fuse-builder-fault";
    /// A cylinder and a posed prism in common, a chamfered box cut from it
    /// (nightly 2026-10-01, case 991): the checker's L5 then, since fixed by
    /// the bounds of a periodic NURBS; the
    /// corpus waits on the reader only.
    boolean_cylinder_prism_common_chamfer_cut_loops_intersect => run "boolean/cylinder-prism-common-chamfer-cut-loops-intersect";
    /// Three unit cylinders on one plane, their axes at the corners of an
    /// equilateral triangle of side 1, fused as a chain: the third meets an
    /// edge on the end plane shared by two coplanar pieces of the first fuse,
    /// imaged on its coincident face once, not once per piece.
    boolean_chained_fuse_coplanar_cylinders => run "boolean/chained-fuse-coplanar-cylinders";
    /// A bore of a hole's own width and a wider counterbore, the tools' tops
    /// inside the part, cut in one call: an annular chamber round the hole.
    /// The counterbore's top crosses the hole wall along the bore's rim, an
    /// edge of a third operand imaged on both: that piece, never a section
    /// edge beside it.
    boolean_cut_many_bore_over_bore_of_its_width => run "boolean/cut-many-bore-over-bore-of-its-width";
    /// Three boxes in an L on one plane fused as a chain: the same cause as
    /// the cylinders'.
    boolean_chained_fuse_coplanar_boxes_l => run "boolean/chained-fuse-coplanar-boxes-l";
    /// Two coaxial cylinders of one radius and a box across them, fused in one
    /// call: the low cylinder's top rim, imaged on the slab's top and the tall
    /// wall, is that edge along its last block too, which ends at the rim's
    /// own vertex, never a section edge beside it.
    boolean_fuse_many_coaxial_cylinders_and_box => run "boolean/fuse-many-coaxial-cylinders-and-box";
    /// A cylinder cut by three slots through its axis, 60 degrees apart, one
    /// cut each: the third slot's floor is coincident with the pieces the
    /// second one split. Genus 5.
    boolean_three_slots_through_cylinder => run "boolean/three-slots-through-cylinder";
    /// The exact B-spline twin of a cylinder cut across by a slab: two
    /// lumps, every face NURBS, their nesting decided by boxes clipped to
    /// each face's own patch (ADR-0068).
    boolean_nurbs_cylinder_slab_cut_two_lumps => run "boolean/nurbs-cylinder-slab-cut-two-lumps";
    /// A B-spline frustum cut by a thin tilted slab: two lumps whose cone
    /// wall's pieces lie 0.04 apart on one B-spline surface
    /// (twin_prop's draw, shrunk).
    #[ignore = "kernel bug: B1 leaves the two lumps' nesting undecided, its box proof spending its budget along the tilted strip before the boxes are thinner than the gap (docs/BACKLOG.md, a twin boolean whose lumps B1 cannot prove apart)"]
    regression_nurbs_frustum_thin_slab_cut_lumps_undecided => run "regression/nurbs-frustum-thin-slab-cut-lumps-undecided";
    /// An elliptic prism, mirrored, fused with a posed revolve (nightly
    /// 2026-10-04, case 328, seed `3549c46a…`): a planar cap bounded by the
    /// ellipse and two section edges, whose polygon at chord 0.001 crosses
    /// itself, so the mesh is refused. The desired mesh is closed and valid.
    #[ignore = "MeshError::Face: the polygon of a cap's loop of an ellipse and two fitted section edges crosses itself at chord 0.001 (docs/BACKLOG.md, findings of the differential)"]
    regression_prism_mirror_revolve_fuse_mesh_crossing => run "regression/prism-mirror-revolve-fuse-mesh-crossing";
    /// The saved binary-cut probe is outside both fuse operands by their
    /// extrusion cap intervals. Check it and both cap controls through native read-back.
    boolean_differential_binary_cut_classification => custom "boolean/differential-binary-cut-classification", differential_binary_cut::run;
    /// The cone faces of two off-axis frusta, 9.43 apart: no other pair is
    /// nearer to prune it, and `extrema_surface_surface` of two off-axis cones
    /// is `Unsupported`. The desired answer is Open CASCADE's distance.
    #[ignore = "OpError::Unsupported: two off-axis cones' interiors need a solver in three unknowns (docs/BACKLOG.md, cone–cone off a common axis)"]
    regression_distance_cone_cone_refused => query "regression/distance-cone-cone-refused";
    /// A cone apex touches the interior of a block face at one point.
    #[ignore = "OpError::Unsupported: the cone apex is classified On at a crossing point with no section edge (docs/BACKLOG.md)"]
    regression_interference_cone_apex_on_face => query "regression/interference-cone-apex-on-face";
    /// The ogive bar's ruling over a step: a cylinder against a cylinder below
    /// a ledge, a cylinder against a plane above, both filleted. The stripes
    /// meet at a vertex of five edges; Arris refuses the corner as `Degenerate`,
    /// where Open CASCADE builds it.
    #[ignore = "OpError::Degenerate: the corner at the end of a ruling blend whose neighbour in line is another ruling blend of a different face pair is not covered (docs/BACKLOG.md, the ruling chain over a ledge)"]
    regression_ogive_bar_step_chain_fillet => run "regression/ogive-bar-step-chain-fillet";
    /// Two overlapping boxes standing on the plane z = 0, nowhere abutting
    /// (the coplanar-solids property's shrunk draw): the union is one solid.
    #[ignore = "OpError::Unsupported: plane against line, the bottoms' coplanar edge of one box against the other's face, for these numbers and not for nearly any others (the retired flat-edge-read-as-tangent-contact plan, step 6)"]
    regression_two_boxes_on_one_plane_fuse_unsupported => run "regression/two-boxes-on-one-plane-fuse-unsupported";
    /// Three boxes and a cylinder on one plane fused as a chain: every pair
    /// and the n-ary call build, the chain's last step is refused.
    #[ignore = "OpError::Unsupported: plane against line at the chain's last step, where the n-ary call builds (the retired flat-edge-read-as-tangent-contact plan, step 6)"]
    regression_chained_fuse_three_boxes_and_cylinder_unsupported => run "regression/chained-fuse-three-boxes-and-cylinder-unsupported";
    /// Three boxes on one plane fused in one call, two of them with one top
    /// plane and the third's wall across both: every pair and the chain build.
    #[ignore = "OpError::Unsupported: plane against plane, a low box's top against the tall box's wall at a right angle, where every pair and the chain build (the retired flat-edge-read-as-tangent-contact plan, step 8)"]
    regression_fuse_many_three_boxes_plane_against_plane_unsupported => run "regression/fuse-many-three-boxes-plane-against-plane-unsupported";
    /// A box, a unit cylinder tangent inside a slab's side and the slab, all on one plane, fused in one call: every pair and the chain build.
    #[ignore = "OpError::Unsupported: no closed form for the cylinder against the plane, its wall tangent to the slab's side along a line inside the box, where every pair and the chain build (the retired tangency-faults plan)"]
    regression_fuse_many_tangent_cylinder_plane_unsupported => run "regression/fuse-many-tangent-cylinder-plane-unsupported";

    /// A rod tilted 1.5 tolerances from its coaxial bore should fuse.
    #[ignore = "builder: the union has an edge with one use"]
    regression_band_tilted_rod_fuse_open_edge => run "regression/band-tilted-rod-fuse-open-edge";
    /// A rod tilted two tolerances from its coaxial bore gives no common at the oracle's tolerance.
    #[ignore = "builder: the common has an edge with one use"]
    regression_band_tilted_rod_common_open_edge => run "regression/band-tilted-rod-common-open-edge";
    /// A pipe moved one tolerance away from its elbow should fuse within the band.
    #[ignore = "builder: the union has an edge with one use"]
    regression_band_elbow_pipe_fuse_open_edge => run "regression/band-elbow-pipe-fuse-open-edge";
    /// Two boxes tilted by two tolerances across their contact edge should fuse.
    #[ignore = "checker: the two result shells cross at B1"]
    regression_band_tilted_edge_boxes_fuse_overlap => run "regression/band-tilted-edge-boxes-fuse-overlap";
}

/// A variant the recipe does not have fails naming it.
#[test]
fn an_unknown_variant_fails_with_its_name() {
    let dir = fixtures::corpus_root().join("primitive/box");
    let err = corpus::run(&dir, "nope").unwrap_err();
    assert!(
        matches!(&err, CorpusError::Variant { variant, .. } if variant == "nope"),
        "{err}"
    );
}

/// A committed dump that differs by one id fails with the diff, and a
/// missing one says how to write it.
#[test]
fn a_dump_that_differs_by_one_id_fails_with_the_diff() {
    let scratch = tempdir("dump-diff");
    let from = fixtures::corpus_root().join("primitive/cylinder");
    for file in ["fixture.json", "expected.json"] {
        std::fs::copy(from.join(file), scratch.join(file)).unwrap();
    }
    let err = corpus::run(&scratch, "default").unwrap_err();
    assert!(
        matches!(&err, CorpusError::Dump { what, .. } if what.contains("not committed")),
        "{err}"
    );
    let dump = std::fs::read_to_string(from.join("dump.txt")).unwrap();
    assert!(dump.contains("coedge +e1 "), "the seam walked up");
    std::fs::write(
        scratch.join("dump.txt"),
        dump.replacen("coedge +e1 ", "coedge +e7 ", 1),
    )
    .unwrap();
    let err = corpus::run(&scratch, "default").unwrap_err();
    match &err {
        CorpusError::Dump { what, .. } => {
            let committed = what
                .lines()
                .any(|l| l.starts_with('-') && l.contains("coedge +e7"));
            let built = what
                .lines()
                .any(|l| l.starts_with('+') && l.contains("coedge +e1"));
            assert!(committed && built, "{what}");
        }
        other => panic!("{other}"),
    }
    std::fs::write(scratch.join("dump.txt"), &dump).unwrap();
    corpus::run(&scratch, "default").unwrap();
}

fn tempdir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("arris-corpus-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Every fixture directory of the corpus has a row in the table, and every
/// row names a fixture directory: a fixture nothing runs is a fixture that
/// cannot fail. Geometry fixtures are not run here (the runner skips them,
/// `corpus_lint.rs` and the geom crate hold them).
#[test]
fn every_fixture_directory_has_a_corpus_test() {
    let root = fixtures::corpus_root();
    let mut problems = Vec::new();
    let mut on_disk = std::collections::BTreeSet::new();
    for dir in fixtures::corpus() {
        if fixtures::kind_of(&dir).unwrap() == fixtures::Kind::Geometry {
            continue;
        }
        on_disk.insert(fixtures::name_of(&dir));
    }
    let rows: std::collections::BTreeSet<&str> = TABLE.iter().copied().collect();
    for name in &on_disk {
        if !rows.contains(name.as_str()) {
            problems.push(format!("{name}: a fixture directory with no corpus test"));
        }
    }
    for row in &rows {
        if !on_disk.contains(*row) || !root.join(row).join("fixture.json").is_file() {
            problems.push(format!("{row}: a corpus test with no fixture directory"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
