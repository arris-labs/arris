use arris_geom::{Curve2, Surface};
use arris_topo::{Body, Face, Model, Shell, entity};

pub fn translate_wall_charts(m: &mut Model, b: Body, shift: f64) -> Body {
    let &[shell] = m.body(b.id).unwrap().shells() else {
        panic!("expected one shell");
    };
    let mut faces = m.shell(shell.id).unwrap().faces().to_vec();
    for f in &mut faces {
        let face = m.face(f.id).unwrap().clone();
        if !matches!(m.surface(face.surface()).unwrap(), Surface::Cylinder { .. }) {
            continue;
        }
        let [boundary] = face.loops() else {
            panic!("expected one wall loop");
        };
        assert_eq!(boundary.coedges().len(), 4);
        let translated = boundary
            .coedges()
            .iter()
            .map(|coedge| {
                let mut curve = m.curve2(coedge.pcurve()).unwrap().clone();
                let Curve2::Line { origin, .. } = &mut curve else {
                    panic!("expected a wall chart line");
                };
                origin.x += shift;
                entity::Coedge::new(coedge.edge(), coedge.orientation(), m.add_curve2(curve))
            })
            .collect();
        let id = m.raw().add_face(entity::Face::new(
            face.surface(),
            vec![entity::Loop::new(translated)],
            face.tolerance(),
        ));
        *f = Face::forward(id).oriented_by(f.orientation);
    }
    let id = m.raw().add_shell(entity::Shell::new(faces));
    let shell = Shell::forward(id).oriented_by(shell.orientation);
    let id = m.raw().add_body(entity::Body::solid(vec![shell]));
    Body::forward(id).oriented_by(b.orientation)
}
