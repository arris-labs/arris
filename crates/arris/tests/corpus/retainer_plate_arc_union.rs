use arris_debug::{corpus, fixtures};
use arris_geom::Surface;
use arris_math::Control;
use arris_mesh::{MeshRequest, TriMesh, tessellate_faces};
use arris_ops::query::tight_bounds;

/// Both routes have the oracle's tight bounds. A wall meshed separately
/// still uses the samples the tangent cap needs on its shared rim.
#[test]
fn retainer_plate_arc_union_bounds_and_welded_subsets() {
    for slug in [
        "retainer-plate-arc-union",
        "retainer-plate-arc-union-occt-step",
    ] {
        let dir = fixtures::corpus_root().join("boolean").join(slug);
        let fixture = fixtures::load(&dir).unwrap();
        let chain = corpus::chain(&dir, "default").unwrap();
        let m = &chain.model;
        let body = chain.result().unwrap();
        let bounds = tight_bounds(m, body.id.into(), &Control::NONE)
            .unwrap()
            .unwrap();
        let tolerance = m.precision().default_tolerance;
        for (actual, oracle) in [
            (bounds.min, [-49.933, -28.19, -10.075]),
            (bounds.max, [49.933, 28.19, 9.575]),
        ] {
            for (a, b) in actual.into_iter().zip(oracle) {
                assert!((a - b).abs() <= tolerance, "{slug}: {a} versus {b}");
            }
        }

        let (caps, walls): (Vec<_>, Vec<_>) = m
            .faces(body)
            .unwrap()
            .into_iter()
            .map(|f| f.id)
            .partition(|&face| {
                matches!(
                    m.surface(m.face(face).unwrap().surface()).unwrap(),
                    Surface::Plane { .. }
                )
            });
        let request = MeshRequest::new(fixture.recipe.tolerances.mesh_chord);
        let parts = [caps, walls]
            .map(|faces| tessellate_faces(m, body, &faces, &request, &Control::NONE).unwrap());
        assert!(TriMesh::weld(&parts).unwrap().is_closed(), "{slug}");
    }
}

/// Hold the repaired seam cusp through its Full, measures, probes, mesh
/// and provenance stages while the separate STEP oracle discrepancy is open.
#[test]
fn boolean_fuse_cylinder_tangent_inside_seam_cusp_builds_and_meshes() {
    let dir = fixtures::corpus_root().join("regression/fuse-cylinder-tangent-inside-seam-cusp");
    let fixture = fixtures::load(&dir).unwrap();
    let chain = corpus::chain(&dir, "default").unwrap();
    let expected = &fixture.expected.results["default"];
    let (_, report) = corpus::check_stage(&fixture, &chain).unwrap();
    corpus::counts_stage(&fixture, &chain, &report, expected).unwrap();
    let target = corpus::measure_stage(&fixture, &chain, expected).unwrap();
    corpus::mesh_stage(&fixture, &chain, &target).unwrap();
    corpus::probe_stage(&fixture, &chain, expected).unwrap();
    corpus::provenance_stage(&fixture, &chain).unwrap();
}
