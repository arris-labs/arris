use std::fs;

use arris::check::{EulerLine, Level, check, lumps};
use arris::io::body as native_body;
use arris::math::real::next_down;
use arris::ops::Control;
use arris::ops::measure::{face_surface_properties, mass_properties};
use arris::ops::query::tight_bounds;
use arris::topo::provenance::{BoxPart, Coord, Provenance, Role, Side, audit};
use arris::topo::{Body, Face, Model};
use arris_debug::{corpus, dump_text, fixtures};

pub(super) fn run(name: &str) {
    let dir = fixtures::corpus_root().join(name);
    let fixture = fixtures::load(&dir).unwrap();
    let expected = &fixture.expected.results["default"];
    let oracle: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("gym-oracle.json")).unwrap()).unwrap();
    let expected_bounds: [[f64; 3]; 2] =
        serde_json::from_value(oracle["measures"]["bounds"].clone()).unwrap();
    // Pin the first admitted binary64 width, independent of the model's tolerance.
    let width = -next_down(-1e-7); // tol-literal: pinned CadQuery box boundary
    assert_eq!(fixture.recipe.params["h"].to_bits(), width.to_bits());
    assert_eq!(expected_bounds, [[0.0; 3], [width, 3.0, 4.0]]);
    let chain = corpus::chain(&dir, "default").unwrap();
    let made = &chain.steps[&chain.result];
    assert_body(
        &chain.model,
        made.body,
        &made.provenance,
        expected,
        expected_bounds,
    );

    let data = native_body::write(&chain.model, made.body, &made.provenance).unwrap();
    let mut read = Model::new(chain.model.precision()).unwrap();
    let imported = native_body::read(&mut read, &data, &Control::NONE).unwrap();
    assert_eq!(imported.provenance, made.provenance);
    assert_body(
        &read,
        imported.body,
        &imported.provenance,
        expected,
        expected_bounds,
    );
    corpus::probe_stage(&fixture, &chain, expected).unwrap();
    let dump = dump_text(&chain.model, made.body).unwrap();
    let path = corpus::dump_path(&dir, "default");
    if corpus::blessing() {
        fs::write(path, dump).unwrap();
    } else {
        assert_eq!(fs::read_to_string(path).unwrap(), dump);
    }
}

fn assert_body(
    model: &Model,
    body: Body,
    record: &Provenance,
    expected: &fixtures::Measured,
    expected_bounds: [[f64; 3]; 2],
) {
    let report = check(model, body, Level::Full);
    assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");
    let line = report.euler().unwrap();
    assert_eq!(line, EulerLine::new(8, 12, 6, 6, 1));
    assert_eq!(line.residual(), 0);
    assert_eq!(line.faces, expected.counts.faces);
    assert_eq!(lumps(model, body).unwrap().len(), expected.counts.solids);
    assert_eq!(expected.counts.solids, 1);
    audit(model, &[], body, record).unwrap();

    let width = expected_bounds[1][0];
    let props = mass_properties(model, body, &Control::NONE).unwrap();
    assert_relative(props.volume, expected.volume.unwrap());
    assert_relative(props.volume, 12.0 * width);
    assert_relative(props.area, expected.area.unwrap());
    assert_relative(props.area, 24.0 + 14.0 * width);
    for (axis, analytic) in [width / 2.0, 1.5, 2.0].into_iter().enumerate() {
        assert_relative(props.centroid[axis], expected.centroid.unwrap()[axis]);
        assert_relative(props.centroid[axis], analytic);
    }

    let [min, max] = expected_bounds;
    let bounds = tight_bounds(model, body.id.into(), &Control::NONE)
        .unwrap()
        .unwrap();
    assert_bounds(bounds.min, bounds.max, [min, max]);
    for (axis, (coord, area)) in [
        (Coord::X, 12.0),
        (Coord::Y, 4.0 * width),
        (Coord::Z, 3.0 * width),
    ]
    .into_iter()
    .enumerate()
    {
        for side in [Side::Min, Side::Max] {
            let faces = record.generated_from(Role::Box(BoxPart::Face(coord, side)));
            assert_eq!(faces.len(), 1);
            let face = Face::try_from(faces[0]).unwrap();
            let props = face_surface_properties(model, face, &Control::NONE).unwrap();
            assert_relative(props.area, area);
            let bounds = tight_bounds(model, face.id.into(), &Control::NONE)
                .unwrap()
                .unwrap();
            let [mut face_min, mut face_max] = expected_bounds;
            match side {
                Side::Min => face_max[axis] = min[axis],
                Side::Max => face_min[axis] = max[axis],
            }
            assert_bounds(bounds.min, bounds.max, [face_min, face_max]);

            for other in [Side::Min, Side::Max] {
                assert_role(
                    record,
                    BoxPart::Edge {
                        along: coord,
                        sides: [side, other],
                    },
                );
            }
        }
    }
    for x in [Side::Min, Side::Max] {
        for y in [Side::Min, Side::Max] {
            for z in [Side::Min, Side::Max] {
                assert_role(record, BoxPart::Vertex([x, y, z]));
            }
        }
    }
    assert_role(record, BoxPart::Shell);
    assert_eq!(
        record.generated_from(Role::Box(BoxPart::Body)),
        &[body.into()]
    );
}

fn assert_role(record: &Provenance, part: BoxPart) {
    assert_eq!(record.generated_from(Role::Box(part)).len(), 1, "{part:?}");
}

fn assert_bounds(min: [f64; 3], max: [f64; 3], expected: [[f64; 3]; 2]) {
    for (got, want) in [min, max]
        .into_iter()
        .flatten()
        .zip(expected.into_iter().flatten())
    {
        assert_relative(got, want);
    }
}

fn assert_relative(got: f64, expected: f64) {
    assert!(
        (got - expected).abs() <= 1e-10 * expected.abs(),
        "{got} vs {expected}"
    );
}
