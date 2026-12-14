//! Offline probe. Run diagnose.sh at the pinned Arris source revision.

use std::{collections::BTreeMap, env, error::Error, fs};

use arris::{
    Control,
    check::flux::{face_flux, surface_loop_integral},
    geom::{
        Curve, Surface,
        integrate::{Breaks, Grid, surface_grid},
        region2::Piece,
    },
    math::{Point3, Vec3},
    topo::{Body, EdgeId, Face, Model, Orientation, VertexId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const DELTA: Vec3 = Vec3::new(37.0, -23.0, 61.0);
const PLATE_VOLUME: f64 = 57_022.160_107;
const SAMPLES: usize = 32;

#[derive(Clone, Copy, Default)]
struct Flux {
    volume: f64,
    first: Vec3,
}

impl Flux {
    fn add(&mut self, rhs: Self) {
        self.volume += rhs.volume;
        self.first += rhs.first;
    }

    fn world_first(self, reference: Vec3) -> Vec3 {
        self.first + reference * self.volume
    }
}

fn reference(model: &Model, body: Body) -> Result<Vec3> {
    let mut lo = Vec3::repeat(f64::INFINITY);
    let mut hi = Vec3::repeat(f64::NEG_INFINITY);
    for v in model.vertices(body)? {
        let p = model.vertex(v.id)?.point().coords;
        lo = lo.inf(&p);
        hi = hi.sup(&p);
    }
    Ok(0.5 * (lo + hi))
}

fn face_uses(model: &Model, body: Body) -> Result<Vec<Vec<Face>>> {
    model
        .body(body.id)?
        .shells()
        .iter()
        .map(|s| {
            let sign = body.orientation.compose(s.orientation);
            Ok(model
                .shell(s.id)?
                .faces()
                .iter()
                .map(|f| Face::new(f.id, sign.compose(f.orientation)))
                .collect())
        })
        .collect()
}

fn tighter_grid(surface: &Surface, pieces: &[Piece<'_>]) -> Grid {
    let base = surface_grid(surface);
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for piece in pieces {
        for i in 0..=SAMPLES {
            let uv = piece
                .curve
                .point(piece.range.lerp(i as f64 / SAMPLES as f64));
            for axis in 0..2 {
                lo[axis] = lo[axis].min(uv[axis]);
                hi[axis] = hi[axis].max(uv[axis]);
            }
        }
    }
    let period = surface.period();
    let refine = |axis: usize, cuts: &Breaks| {
        // Keep existing breakpoints over the range including possible L2 lifts.
        let margin = period[axis].unwrap_or_default() * (pieces.len() + 1) as f64;
        let mut all = cuts.breaks_in(lo[axis] - margin, hi[axis] + margin);
        let width = hi[axis] - lo[axis];
        all.extend((1..4).map(|i| lo[axis] + width * f64::from(i) / 4.0));
        Breaks::at(all)
    };
    Grid {
        inner: refine(0, &base.inner),
        outer: std::array::from_fn(|axis| refine(axis, &base.outer[axis])),
    }
}

fn first_fields(reference: Vec3) -> impl Fn(Point3, Vec3, usize) -> f64 {
    move |point, normal, field| {
        let p = point.coords - reference;
        if field == 0 {
            p.dot(&normal) / 3.0
        } else {
            let i = field - 1;
            p[i] * p[i] * normal[i] / 2.0
        }
    }
}

fn flux(model: &Model, face: Face, reference: Vec3, tight: bool) -> Result<Flux> {
    let field = first_fields(reference);
    let mut values = [0.0; 4];
    if tight {
        let entity = model.face(face.id)?;
        let surface = model.surface(entity.surface())?;
        for l in entity.loops() {
            let pieces = model.loop_pieces(l)?;
            let grid = tighter_grid(surface, &pieces);
            for (i, value) in values.iter_mut().enumerate() {
                *value += surface_loop_integral(
                    &pieces,
                    surface,
                    &grid,
                    model.precision().parametric_tolerance,
                    |p, n| field(p, n, i),
                );
            }
        }
    } else {
        for (i, value) in values.iter_mut().enumerate() {
            *value = face_flux(model, face.id, |p, n| field(p, n, i))?;
        }
    }
    let sign = face.orientation.sign();
    Ok(Flux {
        volume: sign * values[0],
        first: sign * Vec3::new(values[1], values[2], values[3]),
    })
}

fn shift_flux(local: Flux, d: Vec3, a: Vec3, diagonal: Vec3) -> Flux {
    Flux {
        volume: local.volume - d.dot(&a) / 3.0,
        first: local.first - d.component_mul(&diagonal)
            + d.component_mul(&d).component_mul(&a) / 2.0,
    }
}

fn trim_mismatch(model: &Model, faces: &[Face]) -> Result<()> {
    let mut trim_on_edge: BTreeMap<EdgeId, Vec<[Point3; SAMPLES + 1]>> = BTreeMap::new();
    let mut max_edge_gap: f64 = 0.0;
    let mut max_edge_ratio: f64 = 0.0;
    let mut max_junction_gap: f64 = 0.0;
    let mut max_junction_ratio: f64 = 0.0;
    for face in faces {
        let entity = model.face(face.id)?;
        let surface = model.surface(entity.surface())?;
        let image = |uv: arris::math::Point2| surface.eval(uv.x, uv.y).point;
        for l in entity.loops() {
            let pieces = model.loop_pieces(l)?;
            for ((piece, next), coedge) in pieces
                .iter()
                .zip(pieces.iter().cycle().skip(1))
                .zip(l.coedges())
            {
                let edge = model.edge(coedge.edge())?;
                let end = if piece.reversed {
                    edge.start()
                } else {
                    edge.end()
                };
                let gap = (image(piece.last()) - image(next.first())).norm();
                max_junction_gap = max_junction_gap.max(gap);
                max_junction_ratio = max_junction_ratio.max(gap / model.vertex(end)?.tolerance());
                let image_samples = std::array::from_fn(|i| {
                    let t = piece.range.lerp(i as f64 / SAMPLES as f64);
                    image(piece.curve.point(t))
                });
                if let Some((curve, range)) = edge.curve() {
                    let curve = model.curve(curve)?;
                    for (i, p) in image_samples.iter().enumerate() {
                        let t = range.lerp(i as f64 / SAMPLES as f64);
                        let gap = (curve.point(t) - p).norm();
                        max_edge_gap = max_edge_gap.max(gap);
                        max_edge_ratio = max_edge_ratio.max(gap / edge.tolerance());
                    }
                }
                trim_on_edge
                    .entry(coedge.edge())
                    .or_default()
                    .push(image_samples);
            }
        }
    }
    let mut max_pair_gap: f64 = 0.0;
    let mut max_pair_ratio: f64 = 0.0;
    for (edge, images) in trim_on_edge {
        let tolerance = model.edge(edge)?.tolerance();
        for (i, left) in images.iter().enumerate() {
            for right in &images[..i] {
                for (p, q) in left.iter().zip(right) {
                    let gap = (p - q).norm();
                    max_pair_gap = max_pair_gap.max(gap);
                    max_pair_ratio = max_pair_ratio.max(gap / (2.0 * tolerance));
                }
            }
        }
    }
    println!(
        "  trim mismatch: image/edge={max_edge_gap:.9e} ({max_edge_ratio:.6e} of edge tol) image/image={max_pair_gap:.9e} ({max_pair_ratio:.6e} of 2*edge tol) junction={max_junction_gap:.9e} ({max_junction_ratio:.6e} of vertex tol)",
    );
    Ok(())
}

#[derive(Clone, Copy)]
struct Plane {
    origin: Point3,
    normal: Vec3,
}

fn meet_planes(planes: &[Plane], stored: Point3) -> Option<Point3> {
    let mut best = 0.0;
    let mut hit = None;
    for (i, a) in planes.iter().enumerate() {
        for (j, b) in planes[..i].iter().enumerate() {
            for c in &planes[..j] {
                let ab = a.normal.cross(&b.normal);
                let bc = b.normal.cross(&c.normal);
                let ca = c.normal.cross(&a.normal);
                let det = a.normal.dot(&bc);
                if det.abs() > best {
                    let da = a.normal.dot(&(a.origin - stored));
                    let db = b.normal.dot(&(b.origin - stored));
                    let dc = c.normal.dot(&(c.origin - stored));
                    best = det.abs();
                    hit = Some(stored + (da * bc + db * ca + dc * ab) / det);
                }
            }
        }
    }
    hit
}

fn plane_control(model: &Model, faces: &[Face], r: Vec3) -> Result<Option<Flux>> {
    let mut planes: BTreeMap<VertexId, Vec<Plane>> = BTreeMap::new();
    for face in faces {
        let entity = model.face(face.id)?;
        let Surface::Plane { frame } = model.surface(entity.surface())? else {
            return Ok(None);
        };
        let plane = Plane {
            origin: frame.origin(),
            normal: frame.z().into_inner(),
        };
        for l in entity.loops() {
            for c in l.coedges() {
                let edge = model.edge(c.edge())?;
                let Some((curve, _)) = edge.curve() else {
                    return Ok(None);
                };
                if !matches!(model.curve(curve)?, Curve::Line { .. }) {
                    return Ok(None);
                }
                planes.entry(edge.start()).or_default().push(plane);
                planes.entry(edge.end()).or_default().push(plane);
            }
        }
    }
    let mut vertices = BTreeMap::new();
    let mut max_shift: f64 = 0.0;
    let mut max_vertex_ratio: f64 = 0.0;
    for (id, planes) in planes {
        let vertex = model.vertex(id)?;
        let Some(p) = meet_planes(&planes, vertex.point()) else {
            return Ok(None);
        };
        let shift = (p - vertex.point()).norm();
        max_shift = max_shift.max(shift);
        max_vertex_ratio = max_vertex_ratio.max(shift / vertex.tolerance());
        vertices.insert(id, p);
    }
    let mut totals = Flux::default();
    let mut max_plane_gap: f64 = 0.0;
    let mut max_curve_ratio: f64 = 0.0;
    let mut max_trim_ratio: f64 = 0.0;
    let mut area = 0.0;
    for face in faces {
        let entity = model.face(face.id)?;
        let surface = model.surface(entity.surface())?;
        let mut area_vector = Vec3::zeros();
        for l in entity.loops() {
            let mut corners = Vec::new();
            for c in l.coedges() {
                let edge = model.edge(c.edge())?;
                let (curve, range) = edge.curve().ok_or("expected straight edge")?;
                let curve = model.curve(curve)?;
                let pcurve = model.curve2(c.pcurve())?;
                let start = vertices[&edge.start()];
                let end = vertices[&edge.end()];
                for i in 0..=SAMPLES {
                    let f = i as f64 / SAMPLES as f64;
                    let t = range.lerp(f);
                    let p = start + (end - start) * f;
                    let uv = pcurve.point(t);
                    max_curve_ratio =
                        max_curve_ratio.max((p - curve.point(t)).norm() / edge.tolerance());
                    max_trim_ratio = max_trim_ratio
                        .max((p - surface.eval(uv.x, uv.y).point).norm() / edge.tolerance());
                }
                corners.push(if c.orientation() == Orientation::Forward {
                    start.coords - r
                } else {
                    end.coords - r
                });
                let Surface::Plane { frame } = surface else {
                    return Err("expected plane".into());
                };
                max_plane_gap = max_plane_gap.max(
                    frame
                        .to_local(start)
                        .z
                        .abs()
                        .max(frame.to_local(end).z.abs()),
                );
            }
            if let Some(&a) = corners.first() {
                for pair in corners[1..].windows(2) {
                    let (b, c) = (pair[0], pair[1]);
                    let v = face.orientation.sign() * a.dot(&b.cross(&c)) / 6.0;
                    totals.add(Flux {
                        volume: v,
                        first: (a + b + c) * (v / 4.0),
                    });
                    area_vector += (b - a).cross(&(c - a)) / 2.0;
                }
            }
        }
        area += area_vector.norm();
    }
    println!(
        "  incident-plane control: volume={:.15e} area={area:.15e} first={:?} max plane residual={max_plane_gap:.9e} max vertex shift={max_shift:.9e} ({max_vertex_ratio:.6e} of vertex tol) reconstructed segment/curve={max_curve_ratio:.6e} of edge tol segment/trim={max_trim_ratio:.6e} of edge tol",
        totals.volume,
        totals.world_first(r).as_slice(),
    );
    Ok(Some(totals))
}

fn diagnose(model: &Model, bodies: &[Body], combined: Body, expected: &[f64]) -> Result<()> {
    let combined_reference = reference(model, combined)?;
    let mut original_faces = Vec::new();
    let mut component_sum = Flux::default();
    let mut fixed_sum = Flux::default();
    let mut tight_sum = Flux::default();
    let mut plane_sum = 0.0;
    let mut plane_n = 0;
    let mut public_area = 0.0;
    for (i, &body) in bodies.iter().enumerate() {
        let r = reference(model, body)?;
        let public = arris::ops::measure::mass_properties(model, body, &Control::NONE)?;
        public_area += public.area;
        println!(
            "component {i}: reference={:?} baseline volume={:.15e}",
            r.as_slice(),
            public.volume
        );
        let mut component = Flux::default();
        for (j, shell) in face_uses(model, body)?.into_iter().enumerate() {
            let mut fixed = Flux::default();
            let mut shifted = Flux::default();
            let mut translated = Flux::default();
            let mut tight = Flux::default();
            let mut net_area = Vec3::zeros();
            let mut diagonal = Vec3::zeros();
            println!(" shell {j}: {} faces", shell.len());
            for &f in &shell {
                let local = flux(model, f, r, false)?;
                let shifted_face = flux(model, f, combined_reference, false)?;
                let translated_face = flux(model, f, r + DELTA, false)?;
                let tight_face = flux(model, f, r, true)?;
                let mut a = Vec3::zeros();
                let mut h = Vec3::zeros();
                for axis in 0..3 {
                    let sign = f.orientation.sign();
                    a[axis] = sign * face_flux(model, f.id, |_, n| n[axis])?;
                    h[axis] =
                        sign * face_flux(model, f.id, |p, n| (p.coords[axis] - r[axis]) * n[axis])?;
                }
                let predicted = shift_flux(local, combined_reference - r, a, h);
                println!(
                    "  face {}: A={:?} dV={:.9e} dV-law={:.3e} dQ={:?} dQ-law={:.3e} tight dV={:.3e}",
                    f.id,
                    a.as_slice(),
                    shifted_face.volume - local.volume,
                    shifted_face.volume - predicted.volume,
                    (shifted_face.first - local.first).as_slice(),
                    (shifted_face.first - predicted.first).norm(),
                    tight_face.volume - local.volume,
                );
                fixed.add(local);
                shifted.add(shifted_face);
                translated.add(translated_face);
                tight.add(tight_face);
                net_area += a;
                diagonal += h;
            }
            println!(
                "  net oriented area={:?} diag ∫p_i n_i={:?}",
                net_area.as_slice(),
                diagonal.as_slice()
            );
            let world = fixed.world_first(r);
            for (label, at, actual) in [
                ("combined", combined_reference, shifted),
                ("translated", r + DELTA, translated),
            ] {
                let d = at - r;
                let prediction = shift_flux(fixed, d, net_area, diagonal);
                println!(
                    "  {label} reference={:?}: dV={:.15e} law={:.15e} residual={:.3e} world dQ={:?} law={:?} local Q residual={:.3e}",
                    at.as_slice(),
                    actual.volume - fixed.volume,
                    -d.dot(&net_area) / 3.0,
                    actual.volume - prediction.volume,
                    (actual.world_first(at) - world).as_slice(),
                    (prediction.world_first(at) - world).as_slice(),
                    (actual.first - prediction.first).norm(),
                );
            }
            println!(
                "  tight same reference: dV={:.15e} dQ={:?}",
                tight.volume - fixed.volume,
                (tight.first - fixed.first).as_slice()
            );
            trim_mismatch(model, &shell)?;
            if let Some(plane) = plane_control(model, &shell, r)? {
                plane_sum += plane.volume;
                plane_n += 1;
                if let Some(v) = expected.get(i) {
                    println!(
                        "  component oracle errors: baseline={:.15e} tight={:.15e} plane={:.15e}",
                        fixed.volume - v,
                        tight.volume - v,
                        plane.volume - v
                    );
                }
            }
            original_faces.extend(shell);
            component.add(fixed);
            component_sum.add(Flux {
                volume: fixed.volume,
                first: world,
            });
            fixed_sum.add(Flux {
                volume: shifted.volume,
                first: shifted.world_first(combined_reference),
            });
            tight_sum.add(Flux {
                volume: tight.volume,
                first: tight.world_first(r),
            });
        }
        println!(
            "  fixed instrumentation minus public volume={:.3e}",
            component.volume - public.volume
        );
    }
    let mut combined_faces: Vec<_> = face_uses(model, combined)?.into_iter().flatten().collect();
    original_faces.sort_by_key(|face| (face.id, face.orientation == Orientation::Forward));
    combined_faces.sort_by_key(|face| (face.id, face.orientation == Orientation::Forward));
    let live = arris::ops::measure::mass_properties(model, combined, &Control::NONE)?;
    println!(
        "combined unchanged face uses={} volume={:.15e} volume delta={:.15e} first={:?} first delta={:?} area delta={:.15e}",
        combined_faces == original_faces,
        live.volume,
        live.volume - component_sum.volume,
        (live.centroid.coords * live.volume).as_slice(),
        (live.centroid.coords * live.volume - component_sum.first).as_slice(),
        live.area - public_area
    );
    println!(
        "combined fixed-face residual: volume={:.3e} first={:.3e}",
        live.volume - fixed_sum.volume,
        (live.centroid.coords * live.volume - fixed_sum.first).norm(),
    );
    if !expected.is_empty() {
        let v = expected.iter().sum::<f64>();
        println!(
            "compound oracle errors: live={:.15e} component sum={:.15e} tight sum={:.15e} plane sum={:.15e} ({plane_n} shells)",
            live.volume - v,
            component_sum.volume - v,
            tight_sum.volume - v,
            plane_sum - v
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let input = args.next().ok_or("STEP path required")?;
    let variant = args.next().ok_or("variant required")?;
    let mut text = fs::read_to_string(input)?;
    if variant == "snapped" {
        assert_eq!(text.matches("-67.6300002").count(), 8);
        text = text.replace("-67.6300002", "-67.63");
    }

    let mut model = Model::default();
    let read = arris::io::step::read(&mut model, &text, &Default::default(), &Control::NONE)?;
    let mut bodies = read
        .solids
        .into_iter()
        .map(|solid| solid.result.map(|solid| solid.body))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let expected = match variant.as_str() {
        "original-plates" | "snapped" => vec![PLATE_VOLUME; 2],
        "plate-and-box" => {
            bodies.truncate(1);
            let (native, _) = arris::ops::primitive_box(
                &mut model,
                Point3::new(200.0, 200.0, 200.0),
                Point3::new(201.0, 201.0, 201.0),
                &Control::NONE,
            )?;
            bodies.push(native);
            vec![PLATE_VOLUME, 1.0]
        }
        "original" => vec![],
        _ => return Err(format!("unknown variant {variant}").into()),
    };
    let (combined, _) = arris::ops::fuse_many(&mut model, &bodies, &Control::NONE)?;
    for (i, body) in bodies.iter().copied().chain([combined]).enumerate() {
        let report = arris::check::check(&model, body, arris::check::Level::Full);
        println!(
            "body {i}: full={} unchecked={}",
            report.is_ok(),
            report.unchecked().len()
        );
        assert!(report.is_ok() && report.unchecked().is_empty());
    }
    diagnose(&model, &bodies, combined, &expected)
}
