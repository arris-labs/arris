use arris::check::{Classification, Level, check, classify_point};
use arris::geom::{Curve, Surface};
use arris::io::{body as native_body, native};
use arris::math::{Control, Point3, Stop};
use arris::ops::{OpError, query::tight_bounds};
use arris::topo::{Body, Edge, Face, Model, Vertex, provenance::audit};
use arris_debug::{corpus, dump_text, fixtures};

/// Both half-edges own the cylinder and its boundaries. Interruption
/// inside the wall-crossing bisection leaves the whole arena intact.
#[test]
fn blend_wing_fillet_corner_provenance_and_native() {
    let dir = fixtures::corpus_root().join("blend/benchcad-wing-fillet-corner");
    let inputs = corpus::inputs(&dir, "default").unwrap();
    let operand = inputs.bodies["operand"];
    let mut model = inputs.model.clone();
    let before = native::to_bytes(&model).unwrap();
    let original = dump_text(&model, operand).unwrap();
    let shape_at = |point| {
        let Classification::On(shape) =
            classify_point(&inputs.model, operand, Point3::from(point)).unwrap()
        else {
            panic!("expected a boundary at {point:?}");
        };
        shape
    };
    let roots = [shape_at([7.0, 0.2915, 0.0]), shape_at([7.0, -0.2915, 0.0])];
    let split = shape_at([7.0, 0.0, 0.0]);
    let cap_rim = shape_at([0.0, 7.0, 0.0]);
    let partition = shape_at([6.9, 0.583, 0.0]);
    let bore_seam = model
        .edges(operand)
        .unwrap()
        .into_iter()
        .find(|e| {
            let edge = model.edge(e.id).unwrap();
            [edge.start(), edge.end()].map(|v| model.vertex(v).unwrap().point())
                == [Point3::new(3.2, 0.0, 0.0), Point3::new(3.2, 0.0, 8.0)]
        })
        .unwrap();

    // Fifteen ticks read the edges and build the stripes, and the next
    // starts the join. This budget reaches its first wall root.
    let budget = 30;
    let Err(corpus::CorpusError::Op {
        source: OpError::Interrupted(stop),
        ..
    }) = inputs.run_result(&mut model, &Control::budget(budget))
    else {
        panic!("the cap join should stop at the wall crossing");
    };
    assert_eq!((stop.by, stop.steps), (Stop::Budget, budget));
    assert_eq!(native::to_bytes(&model).unwrap(), before);

    let result = inputs.run_result(&mut model, &Control::NONE).unwrap();
    let record = &result.provenance;
    audit(&model, &[operand], result.body, record).unwrap();
    assert_eq!(dump_text(&model, operand).unwrap(), original);
    for shape in roots.into_iter().chain([split]) {
        assert!(record.deleted().any(|e| e == shape));
    }
    assert_eq!(
        record
            .deleted()
            .filter(|&e| Face::try_from(e).is_ok())
            .count(),
        2,
        "both sliver faces are consumed",
    );
    for shape in [cap_rim, partition] {
        assert_eq!(record.modified_from(shape).len(), 1);
    }
    assert!(record.modified_from(bore_seam.shape()).is_empty());
    assert!(
        model
            .edges(result.body)
            .unwrap()
            .iter()
            .any(|e| e.id == bore_seam.id)
    );
    let shared = record.generated_pair(roots[0], roots[1]);
    let [stripe] = shared
        .iter()
        .filter_map(|&e| Face::try_from(e).ok())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let face = model.face(stripe.id).unwrap();
    let Surface::Cylinder { radius, .. } = model.surface(face.surface()).unwrap() else {
        panic!("expected one analytic cylindrical face through the split");
    };
    assert_eq!(*radius, 0.443);
    assert_eq!(
        shared
            .iter()
            .filter(|&&e| Vertex::try_from(e).is_ok())
            .count(),
        8
    );
    assert_eq!(
        shared
            .iter()
            .filter(|&&e| Edge::try_from(e).is_ok())
            .count(),
        8
    );
    assert_eq!(face.loops()[0].coedges().len(), 8);
    assert_cone_sections(&model, stripe);
    let rim = Edge::try_from(record.modified_from(cap_rim)[0]).unwrap();
    let (curve, range) = model.edge(rim.id).unwrap().curve().unwrap();
    let Curve::Circle { radius, .. } = model.curve(curve).unwrap() else {
        panic!("the retained cone rim is circular");
    };
    assert!(
        (radius * range.length() - 40.76966252623454).abs()
            <= model.edge(rim.id).unwrap().tolerance()
    );
    assert_full_and_bounds(&model, result.body);

    let bytes = native_body::write(&model, result.body, record).unwrap();
    let mut read = Model::new(model.precision()).unwrap();
    let back = native_body::read(&mut read, &bytes, &Control::NONE).unwrap();
    assert_eq!(&back.provenance, record);
    assert_full_and_bounds(&read, back.body);
}

fn assert_cone_sections(model: &Model, stripe: Face) {
    let uses = model.face(stripe.id).unwrap().loops()[0].coedges();
    let mut branches = 0;
    for coedge in uses {
        let edge = model.edge(coedge.edge()).unwrap();
        let (curve, range) = edge.curve().unwrap();
        let curve = model.curve(curve).unwrap();
        if !matches!(curve, Curve::Nurbs(_)) {
            continue;
        }
        branches += 1;
        let supports = model.edge_uses(coedge.edge()).unwrap();
        assert_eq!(supports.len(), 2);
        let tolerance = edge.tolerance();
        assert!((range.hi() - 0.36122646772336).abs() <= model.precision().angular_tolerance);
        let side = curve.point(range.midpoint()).y.signum();
        for theta in range.samples(257) {
            let (sin, cos) = arris::math::real::sin_cos(theta);
            let x =
                7.0 - 0.443 * arris::math::real::tan(core::f64::consts::FRAC_PI_8) + 0.443 * sin;
            let z = 0.443 * (1.0 - cos);
            let rho = 7.0 - 0.091 * z;
            let expected = Point3::new(x, side * (rho * rho - x * x).sqrt(), z);
            let p = curve.point(theta);
            assert!((p - expected).norm() <= tolerance);
            for use_ in supports {
                let owner = model.face(use_.face).unwrap();
                let surface = model.surface(owner.surface()).unwrap();
                let coedge = &owner.loops()[use_.loop_index].coedges()[use_.coedge_index];
                let uv = model.curve2(coedge.pcurve()).unwrap().point(theta);
                assert!((p - surface.point(uv.x, uv.y)).norm() <= tolerance);
            }
        }
    }
    assert_eq!(branches, 2);
}

fn assert_full_and_bounds(model: &Model, body: Body) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let bounds = tight_bounds(model, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    let oracle_min = [-7.0000001, -7.0000001, -1.0e-7];
    let oracle_max = [17.505685298777024, 7.0000001, 15.99575132110361];
    let reach = 3.0 * model.precision().default_tolerance;
    for (got, oracle) in bounds
        .min
        .into_iter()
        .zip(oracle_min)
        .chain(bounds.max.into_iter().zip(oracle_max))
    {
        assert!((got - oracle).abs() <= reach, "{bounds:?}");
    }
}
