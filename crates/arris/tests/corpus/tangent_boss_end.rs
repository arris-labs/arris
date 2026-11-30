use arris_geom::{Curve, Surface};
use arris_math::{
    Isometry, Vec3,
    nalgebra::{Quaternion, UnitQuaternion},
};
use arris_ops::{Control, boolean::interferences};
use arris_topo::{Body, Model};

use arris_debug::prop::tangent::{BarBosses, Boss};
use arris_debug::{corpus, fixtures};

use super::cad_recode_edge_vertex_contact::translate_cylinder_charts;
use super::tangent_boss_corner::{assert_volume, checked_fuse};

pub(super) fn near(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = inputs.operands().unwrap();
    check_end(&mut inputs.model, bar, boss, true);

    let recharted = translate_cylinder_charts(&mut inputs.model, boss);
    check_end(&mut inputs.model, bar, recharted, true);

    let mut recipe = fixtures::load(&dir).unwrap().recipe;
    recipe.precision.default_tolerance *= 2.0;
    let loose = corpus::inputs_for_step(name, &recipe, &recipe.result).unwrap();
    let (loose_bar, loose_boss) = loose.operands().unwrap();
    let (loose_bar, _) = inputs.model.import(&loose.model, loose_bar).unwrap();
    let (loose_boss, _) = inputs.model.import(&loose.model, loose_boss).unwrap();
    let tolerance = |body| {
        let face = inputs.model.faces(body).unwrap()[0];
        inputs.model.face(face.id).unwrap().tolerance()
    };
    assert!(tolerance(loose_bar) > tolerance(boss));
    assert!(tolerance(loose_boss) > tolerance(bar));
    for (a, b) in [(loose_bar, boss), (bar, loose_boss)] {
        check_end(&mut inputs.model, a, b, true);
    }
}

pub(super) fn clearance(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (bar, boss) = inputs.operands().unwrap();
    check_end(&mut inputs.model, bar, boss, false);
}

fn check_end(model: &mut Model, bar: Body, boss: Body, near: bool) {
    let paves = interferences(model, bar, boss, &Control::NONE).unwrap();
    let [contact] = paves.contacts.as_slice() else {
        panic!("expected the end contact ruling:\n{paves}");
    };
    let end = paves.pairs[contact.pair].a;
    let end_face = model.face(end).unwrap();
    let surface = end_face.surface();
    let Surface::Plane { frame } = model.surface(surface).unwrap() else {
        panic!("the bar end must be planar");
    };
    assert_eq!(*frame.z(), Vec3::x());
    let corner_edge = end_face.loops()[0]
        .coedges()
        .iter()
        .map(|c| c.edge())
        .find(|&edge| {
            let (curve, _) = model.edge(edge).unwrap().curve().unwrap();
            matches!(model.curve(curve).unwrap(), Curve::Line { origin, direction }
                if origin.y == -1.0 && direction.z.abs() == 1.0)
        })
        .expect("the bar end has a vertical edge on the boss side");
    let (corner_curve, corner_range) = model.edge(corner_edge).unwrap().curve().unwrap();

    let cap_sections: Vec<_> = paves
        .curves
        .iter()
        .filter(|curve| paves.pairs[curve.pair].a == end)
        .collect();
    assert_eq!(cap_sections.len(), 2, "{paves}");
    let corner_paves = paves.paves.get(&corner_edge).map_or(&[][..], Vec::as_slice);
    assert_eq!(corner_paves.len(), if near { 2 } else { 0 });
    for (index, section) in cap_sections.iter().enumerate() {
        assert!(matches!(section.curve, Curve::Line { .. }));
        assert_eq!(section.paves.len(), if near { 2 } else { 1 }, "{paves}");
        assert!(section.edges.is_empty(), "{paves}");
        if near {
            let corner = section.paves[1];
            let tangent = section.paves[0];
            assert_eq!(corner.vertex, corner_paves[index].vertex);
            assert!(paves.vertices[tangent.vertex].point.y > -1.0);
            assert!(!paves.vertices[tangent.vertex].existing.is_empty());
        }
    }
    assert!(
        !paves
            .images
            .iter()
            .any(|im| im.on == 0 && paves.pairs[im.pair].a == end)
    );

    let rim_crossings: Vec<_> = paves
        .hits
        .iter()
        .filter(|hit| {
            hit.face != end
                && hit.point.x > 1.5
                && model
                    .edge(hit.edge)
                    .ok()
                    .and_then(|e| e.curve())
                    .and_then(|(c, _)| model.curve(c).ok())
                    .is_some_and(|c| matches!(c, Curve::Circle { .. }))
        })
        .collect();
    assert_eq!(rim_crossings.len(), 2, "{paves}");
    for hit in rim_crossings {
        let gap = frame.z().dot(&(hit.point - frame.origin())).abs();
        let tolerance = end_face
            .tolerance()
            .max(model.edge(hit.edge).unwrap().tolerance());
        assert_eq!(gap <= tolerance, near, "gap {gap}, tolerance {tolerance}");
    }

    let (result, read) = checked_fuse(model, bar, boss);
    assert_eq!(read.faces(result).unwrap().len(), 9);
    let end_faces: Vec<_> = read
        .faces(result)
        .unwrap()
        .into_iter()
        .filter(|f| read.face(f.id).unwrap().surface() == surface)
        .collect();
    let [end] = end_faces.as_slice() else {
        panic!("expected one end wall");
    };
    let [ring] = read.face(end.id).unwrap().loops() else {
        panic!("expected one end-wall loop");
    };
    assert_eq!(ring.coedges().len(), if near { 6 } else { 4 });
    let mut corner_blocks = Vec::new();
    for use_edge in ring.coedges() {
        let id = use_edge.edge();
        let (curve, range) = read.edge(id).unwrap().curve().unwrap();
        assert!(matches!(read.curve(curve), Ok(Curve::Line { .. })));
        if curve == corner_curve {
            corner_blocks.push((id, range));
        }
    }
    corner_blocks.sort_by(|a, b| a.1.lo().total_cmp(&b.1.lo()));
    let stops: Vec<_> = [corner_range.lo()]
        .into_iter()
        .chain(corner_paves.iter().map(|pave| pave.t))
        .chain([corner_range.hi()])
        .collect();
    assert_eq!(corner_blocks.len(), stops.len() - 1);
    for ((_, range), endpoints) in corner_blocks.iter().zip(stops.windows(2)) {
        assert_eq!([range.lo(), range.hi()], endpoints);
    }
    if near {
        let cylinder = read
            .faces(result)
            .unwrap()
            .into_iter()
            .find(|f| {
                let surface = read.face(f.id).unwrap().surface();
                matches!(read.surface(surface), Ok(Surface::Cylinder { .. }))
            })
            .expect("the exposed cylinder survives");
        assert!(
            read.edge_uses(corner_blocks[1].0)
                .unwrap()
                .iter()
                .any(|u| u.face == cylinder.id)
        );
    }
}

pub(super) fn shared_edge(name: &str) {
    super::run(name);
    let dir = fixtures::corpus_root().join(name);
    let mut inputs = corpus::inputs(&dir, "default").unwrap();
    let (a, b) = inputs.operands().unwrap();
    let paves = interferences(&inputs.model, a, b, &Control::NONE).unwrap();
    assert_eq!(paves.blocks.len(), 4, "{paves}");
    let (result, read) = checked_fuse(&mut inputs.model, a, b);
    let edges = read.closure(result).unwrap().edges;
    for block in paves.blocks {
        assert!(edges.contains(&block.a.0));
        assert!(!edges.contains(&block.b.0));
    }
}

/// Nightly chunk 359 in its recorded common pose. Require the public
/// operation to build the named draw and agree with its closed form.
#[test]
fn boolean_fuse_tangent_boss_near_bar_edge_posed() {
    posed_end(
        [10.498943238515931, 2.841238416498358, 0.5740718702662685],
        2.841138086197386,
        [
            0.8120849993239476,
            -0.40913547645299964,
            -0.3269245571551589,
            -0.25738385673834346,
        ],
        [80.16068799465228, -20.495333385710413, 60.27721699570737],
        false,
    );
}

/// The saved `fuse(bar, boss)` failures from chunks 421, 123 and 223.
#[test]
fn boolean_fuse_tangent_boss_near_bar_edge_historical() {
    posed_end(
        [8.876902465974426, 2.1689141305532664, 1.1487215483302788],
        -2.1686592597968826,
        [
            -0.6806576822644219,
            0.04150800233173,
            0.38445615851794795,
            0.6222344152282778,
        ],
        [55.7148420333776, 86.83486944318868, 44.928722043720676],
        false,
    );
    posed_end(
        [11.476781692774999, 3.382364414973551, 1.446383964475683],
        -3.3822544450991967,
        [
            -0.794007219158305,
            0.4124872923209801,
            0.16144208593284962,
            -0.416345076214253,
        ],
        [53.65723377089071, -68.8959900950886, -11.40615439570205],
        true,
    );
    posed_end(
        [9.84369343392632, 1.6431846030971051, 0.9803091521062073],
        -1.642921178561498,
        [
            0.5751474105601755,
            0.4201046347427442,
            0.6312753420232449,
            -0.3069348376236,
        ],
        [94.11453723270125, 39.09366804294572, -18.123988834227127],
        true,
    );
}

fn posed_end(
    [half_length, half_width, half_thickness]: [f64; 3],
    across: f64,
    [w, x, y, z]: [f64; 4],
    translation: [f64; 3],
    second_in_model: bool,
) {
    let pose = Isometry::new(
        UnitQuaternion::new_unchecked(Quaternion::new(w, x, y, z)),
        Vec3::from(translation),
    );
    let first = Boss {
        radius: 1.0,
        across,
        z: (0.0, 0.5),
    };
    let second = second_in_model.then_some(Boss {
        across: 0.0,
        ..first
    });
    let case = BarBosses {
        half_length,
        half_width,
        half_thickness,
        first,
        second,
        pose,
    };
    let mut model = Model::default();
    let (bar, bosses) = case.build(&mut model).unwrap();
    let (boss, shared) = case.boss_volumes(&first);
    let volume = case.bar_volume() + boss - shared;
    let (solid, read) = checked_fuse(&mut model, bar, bosses[0]);
    assert_eq!(read.faces(solid).unwrap().len(), 9);
    assert_volume(&read, solid, volume);
}
