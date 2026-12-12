// Append to split_prop.rs in the af8a24ec replay worktree.
#[test]
fn dec11_export_seam_geometry() {
    use arris_geom::{Curve, Curve2, trace_section};
    use arris_math::Meter;
    use arris_topo::EdgeId;
    use serde_json::json;
    use std::{env, fs, path::PathBuf};

    let capture = PathBuf::from(env::var_os("ARRIS_SPLIT_DEC11_CAPTURE").unwrap());
    let bytes = fs::read(capture.join("historical/2-12/model.arris")).unwrap();
    let model = arris_io::native::from_bytes(&bytes).unwrap();
    let edge = model.edge(EdgeId::new(118, 0)).unwrap();
    let (curve, range) = edge.curve().unwrap();
    let curve = model.curve(curve).unwrap();
    let Curve::Circle { frame, radius } = curve else {
        panic!("e118 must be a circle arc");
    };
    let faces = [66, 67].map(|index| model.face(FaceId::new(index, 0)).unwrap());
    let [a, b] = faces.map(|face| model.surface(face.surface()).unwrap());
    let trace = trace_section(
        a,
        b,
        &curve.bounds(range).unwrap(),
        model.precision().tolerance(),
        &mut Meter::default(),
    );
    let trace = match trace {
        Err(err) => format!("{err:?}"),
        Ok(section) => format!(
            "branches {} isocurves {} points {}",
            section.branches().len(),
            section.circles().len(),
            section.points().len()
        ),
    };
    let stripes = faces.map(|face| {
        let Surface::Nurbs(surface) = model.surface(face.surface()).unwrap() else {
            panic!("both stripes must be NURBS");
        };
        let [boundary] = face.loops() else {
            panic!("one trim loop expected");
        };
        let trims = boundary
            .coedges()
            .iter()
            .map(|coedge| {
                let (_, range) = model.edge(coedge.edge()).unwrap().curve().unwrap();
                let pcurve = model.curve2(coedge.pcurve()).unwrap();
                let points = match pcurve {
                    Curve2::Line { .. } => {
                        [range.lo(), range.hi()].map(|t| pcurve.point(t)).to_vec()
                    }
                    Curve2::Nurbs(spline) => {
                        assert!(spline.domain().contains(range.lo()));
                        assert!(spline.domain().contains(range.hi()));
                        assert!(spline.weights().iter().all(|w| *w > 0.0));
                        spline.control_points().to_vec()
                    }
                    _ => panic!("expected a line or NURBS pcurve"),
                };
                points.into_iter().map(|p| [p.x, p.y]).collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        json!({
            "degree": surface.degree(),
            "knots": surface.knots(),
            "points": surface.control_points().iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>(),
            "weights": surface.weights(),
            "trim_hulls": trims,
        })
    });
    let geometry = json!({
        "historical_trace": trace,
        "edge": {
            "origin": frame.origin().coords.as_slice(),
            "x": frame.x().as_slice(),
            "y": frame.y().as_slice(),
            "radius": radius,
            "extent": [range.lo(), range.hi()],
            "tolerance": edge.tolerance(),
        },
        "stripes": stripes,
    });
    let output = PathBuf::from(env::var_os("ARRIS_SPLIT_DEC11_SEAM_GEOMETRY").unwrap());
    fs::write(output, serde_json::to_vec(&geometry).unwrap()).unwrap();
}
