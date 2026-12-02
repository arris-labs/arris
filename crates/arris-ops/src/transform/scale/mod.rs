use std::collections::{BTreeMap, BTreeSet};

use arris_check::{Level, first_new_coincident_face_overlap};
use arris_geom::Curve;
use arris_math::{Control, Interval, Meter, Precision, real};
use arris_topo::builder::{
    Assembly, BodyIndex, EdgeKey, EdgeSpec, FaceSpec, KeepGeometry, VertexSpec,
};
use arris_topo::entity::{BodyKind, EdgeGeometry};
use arris_topo::{Body, Curve2Id, EdgeId, EntityId, FaceId, Model, Origin, Provenance, Shape};

use super::{finish_copy, forward};
use crate::{InputReason, OpError, Reason};

mod geometry;
mod pcurve;

use geometry::Geometry;
use pcurve::{Chart, Parameters, Uses};

/// Copies a solid with each world point multiplied by `factor` about
/// the world origin. Analytic supports, spline weights, trims, orientation
/// and shell order are preserved. Every vertex, edge, face, shell and the
/// body itself has one `Modified` image. A factor of one still copies
/// the topology and keeps its tolerances.
///
/// The factor must be positive and finite. The image is checked at
/// [`Level::Fast`] before it is returned. When a face tolerance is floored
/// or dominated by rounding, the image is also checked for newly
/// coincident analytic face interiors. A solid whose image overflows,
/// loses a feature, or has a trim that cannot be represented at the
/// model's precision is refused with [`InputReason::UnrepresentableScale`].
/// A finite required tolerance above the model's limit is
/// [`OpError::Tolerance`]. Errors and stops leave the model and its next
/// ids unchanged.
///
/// ```
/// use arris_math::Point3;
/// use arris_ops::{Control, primitive_box, scale_body};
/// use arris_topo::{Model, Shape};
///
/// let mut m = Model::default();
/// let (source, _) = primitive_box(&mut m, Point3::origin(), Point3::new(1.0, 2.0, 3.0), &Control::NONE)?;
/// let (copy, provenance) = scale_body(&mut m, source, 2.0, &Control::NONE)?;
/// assert_eq!(provenance.modified_from(Shape::from(source)), &[Shape::from(copy)]);
/// # Ok::<(), arris_ops::OpError>(())
/// ```
pub fn scale_body(
    m: &mut Model,
    body: Body,
    factor: f64,
    control: &Control<'_>,
) -> Result<(Body, Provenance), OpError> {
    let source = Shape::from(body);
    if !factor.is_finite() {
        return Err(refuse(
            source,
            InputReason::NonFinite {
                what: "scale factor",
            },
        ));
    }
    if factor <= 0.0 {
        return Err(refuse(
            source,
            InputReason::NotPositive {
                what: "scale factor",
                value: factor,
            },
        ));
    }
    crate::verify_solid(m, body)?;
    let mut meter = Meter::new(control);
    meter.tick()?;

    m.transaction(|m| {
        let (mut assembly, index) = Assembly::of_body(m, body, &mut KeepGeometry)?;
        let enlarged = if factor == 1.0 {
            check_original_tolerances(m, &index, &mut meter)?;
            BTreeSet::new()
        } else {
            remap(m, source, &mut assembly, &index, factor, &mut meter)?
        };
        let (copy, provenance) = finish_copy(m, body, BodyKind::Solid, assembly, index)?;
        check_image(m, source, copy, &provenance)?;
        check_clearance(m, &provenance, &enlarged, &mut meter)?;
        Ok((copy, provenance))
    })
}

fn refuse(source: Shape, reason: InputReason) -> OpError {
    OpError::Degenerate {
        entities: vec![source],
        reason: Reason::Input(reason),
    }
}

fn unrepresentable(source: Shape) -> OpError {
    refuse(source, InputReason::UnrepresentableScale)
}

fn check_image(
    m: &Model,
    source: Shape,
    copy: Body,
    provenance: &Provenance,
) -> Result<(), OpError> {
    let report = arris_check::check(m, copy, Level::Fast);
    if report.is_ok() {
        return Ok(());
    }
    let affected: BTreeSet<_> = report.violations().iter().map(|v| v.entity()).collect();
    let mut entities = Vec::new();
    for origin in provenance.origins_recorded() {
        if let Origin::Entity(old) = origin
            && provenance
                .modified_from(origin)
                .iter()
                .any(|new| affected.contains(&new.id))
        {
            entities.push(old);
        }
    }
    if entities.is_empty() {
        entities.push(source);
    }
    Err(OpError::Degenerate {
        entities,
        reason: Reason::Input(InputReason::UnrepresentableScale),
    })
}

fn check_clearance(
    m: &Model,
    provenance: &Provenance,
    enlarged: &BTreeSet<FaceId>,
    meter: &mut Meter<'_>,
) -> Result<(), OpError> {
    if enlarged.is_empty() {
        return Ok(());
    }
    let pairs = provenance.origins_recorded().filter_map(|origin| {
        let Origin::Entity(Shape {
            id: EntityId::Face(old),
            ..
        }) = origin
        else {
            return None;
        };
        let [
            Shape {
                id: EntityId::Face(new),
                ..
            },
        ] = provenance.modified_from(origin)
        else {
            return None;
        };
        Some((old, *new))
    });
    if let Some([a, b]) = first_new_coincident_face_overlap(m, pairs, enlarged, meter)? {
        return Err(OpError::Degenerate {
            entities: vec![forward(a), forward(b)],
            reason: Reason::Input(InputReason::UnrepresentableScale),
        });
    }
    Ok(())
}

fn check_original_tolerances(
    m: &Model,
    index: &BodyIndex,
    meter: &mut Meter<'_>,
) -> Result<(), OpError> {
    let precision = m.precision();
    for &id in index.vertices.keys() {
        meter.tick()?;
        check_tolerance(m.vertex(id)?.tolerance(), precision, forward(id))?;
    }
    for &id in index.edges.keys() {
        meter.tick()?;
        check_tolerance(m.edge(id)?.tolerance(), precision, forward(id))?;
    }
    for &id in index.faces.keys() {
        meter.tick()?;
        check_tolerance(m.face(id)?.tolerance(), precision, forward(id))?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PcurveMap {
    id: Curve2Id,
    chart: Chart,
    line_edge: bool,
}

#[derive(Clone, Copy)]
struct EdgeImage {
    source: EdgeId,
    old_range: Interval,
    range: Interval,
    line: bool,
}

struct FaceTrims {
    charts: BTreeMap<FaceId, Chart>,
    uses: BTreeMap<PcurveMap, Uses>,
}

fn remap(
    m: &mut Model,
    source: Shape,
    assembly: &mut Assembly,
    index: &BodyIndex,
    factor: f64,
    meter: &mut Meter<'_>,
) -> Result<BTreeSet<FaceId>, OpError> {
    let mut geometry = Geometry::new(factor);
    for (&id, &slot) in &index.vertices {
        meter.tick()?;
        let Some(VertexSpec::New { point, .. }) = assembly.vertices.get_mut(slot) else {
            return Err(unrepresentable(forward(id)));
        };
        *point = geometry.point(*point, forward(id))?;
    }
    let edges = remap_edges(m, assembly, index, &mut geometry, source, meter)?;
    let FaceTrims { charts, uses } =
        remap_surfaces(m, assembly, index, &edges, &mut geometry, meter)?;
    let rounding = geometry.rounding();
    let precision = m.precision();

    let mut pcurves = BTreeMap::new();
    let mut fit_allowances = BTreeMap::<EdgeId, f64>::new();
    for (key, uses) in uses {
        meter.tick()?;
        let mut fit_precision = f64::INFINITY;
        let representative = uses.edges.first().copied().map_or(source, forward);
        for &id in &uses.edges {
            meter.tick()?;
            let tolerance = image_tolerance(m.edge(id)?.tolerance(), factor, rounding, precision);
            fit_precision = fit_precision.min(check_tolerance(tolerance, precision, forward(id))?);
        }
        let parameters = Parameters {
            chart: key.chart.factors(factor),
            edge: if key.line_edge { factor } else { 1.0 },
        };
        let (image, allowance) = uses.image(
            m,
            m.curve2(key.id)?,
            parameters,
            representative,
            fit_precision,
            meter,
        )?;
        pcurves.insert(key, m.add_curve2(image));
        for id in uses.edges {
            let stored = fit_allowances.entry(id).or_default();
            *stored = stored.max(allowance);
        }
    }

    let mut face_tolerances = BTreeMap::<EdgeId, f64>::new();
    let mut enlarged = BTreeSet::new();
    for (&id, &(shell, slot)) in &index.faces {
        meter.tick()?;
        let FaceSpec::New {
            surface,
            loops,
            tolerance,
            ..
        } = face_spec(assembly, shell, slot, forward(id))?
        else {
            return Err(unrepresentable(forward(id)));
        };
        // A proportional tolerance preserves the source clearance. If
        // the floor or coordinate rounding dominates, revisit that face.
        let scaled = *tolerance * factor;
        if scaled < precision.min_tolerance || scaled <= rounding {
            enlarged.insert(id);
        }
        *tolerance = check_tolerance(
            image_tolerance(*tolerance, factor, rounding, precision),
            precision,
            forward(id),
        )?;
        let chart = charts[&id];
        let support = m.surface(*surface)?;
        for use_spec in loops.iter_mut().flatten() {
            meter.tick()?;
            let edge = use_edge(&edges, use_spec.edge, forward(id))?;
            if chart != Chart::Identity || edge.line {
                let key = PcurveMap {
                    id: use_spec.pcurve,
                    chart,
                    line_edge: edge.line,
                };
                use_spec.pcurve = pcurves[&key];
            }
            let trim = m.curve2(use_spec.pcurve)?;
            for t in [edge.range.lo(), edge.range.lerp(0.5), edge.range.hi()] {
                let uv = trim.point(t);
                if !uv.coords.iter().all(|c| c.is_finite())
                    || !support
                        .point(uv.x, uv.y)
                        .coords
                        .iter()
                        .all(|c| c.is_finite())
                {
                    return Err(unrepresentable(forward(edge.source)));
                }
            }
            let incident = face_tolerances.entry(edge.source).or_default();
            *incident = incident.max(*tolerance);
        }
    }

    let mut vertex_tolerances = BTreeMap::new();
    for (&id, &slot) in &index.edges {
        meter.tick()?;
        let Some(EdgeSpec::New { tolerance, .. }) = assembly.edges.get_mut(slot) else {
            return Err(unrepresentable(forward(id)));
        };
        let wanted = image_tolerance(*tolerance, factor, rounding, precision)
            .max(face_tolerances.get(&id).copied().unwrap_or_default())
            + fit_allowances.get(&id).copied().unwrap_or_default();
        *tolerance = check_tolerance(wanted, precision, forward(id))?;
        let edge = m.edge(id)?;
        for vertex in [edge.start(), edge.end()] {
            let incident = vertex_tolerances.entry(vertex).or_insert(0.0_f64);
            *incident = incident.max(*tolerance);
        }
    }
    for (&id, &slot) in &index.vertices {
        meter.tick()?;
        let Some(VertexSpec::New { tolerance, .. }) = assembly.vertices.get_mut(slot) else {
            return Err(unrepresentable(forward(id)));
        };
        let wanted = image_tolerance(*tolerance, factor, rounding, precision)
            .max(vertex_tolerances.get(&id).copied().unwrap_or_default());
        *tolerance = check_tolerance(wanted, precision, forward(id))?;
    }
    Ok(enlarged)
}

fn use_edge(edges: &[EdgeImage], key: EdgeKey, source: Shape) -> Result<EdgeImage, OpError> {
    match key {
        EdgeKey::New(slot) => edges
            .get(slot)
            .copied()
            .ok_or_else(|| unrepresentable(source)),
        EdgeKey::Kept(_) => Err(unrepresentable(source)),
    }
}

fn face_spec(
    assembly: &mut Assembly,
    shell: usize,
    slot: usize,
    source: Shape,
) -> Result<&mut FaceSpec, OpError> {
    assembly
        .shells
        .get_mut(shell)
        .and_then(|faces| faces.get_mut(slot))
        .ok_or_else(|| unrepresentable(source))
}

fn image_tolerance(source: f64, factor: f64, rounding: f64, precision: Precision) -> f64 {
    (source * factor + rounding).max(precision.min_tolerance)
}

fn check_tolerance(wanted: f64, precision: Precision, entity: Shape) -> Result<f64, OpError> {
    if !wanted.is_finite() {
        Err(unrepresentable(entity))
    } else if wanted > precision.max_tolerance {
        Err(OpError::Tolerance { entity, wanted })
    } else {
        Ok(wanted)
    }
}

/// Map edge supports once and retain the original ranges through BodyIndex.
fn remap_edges(
    m: &mut Model,
    assembly: &mut Assembly,
    index: &BodyIndex,
    map: &mut Geometry,
    source: Shape,
    meter: &mut Meter<'_>,
) -> Result<Vec<EdgeImage>, OpError> {
    let mut curves = BTreeMap::new();
    let mut images = vec![None; assembly.edges.len()];
    for (&id, &slot) in &index.edges {
        meter.tick()?;
        let Some(EdgeSpec::New { geometry, .. }) = assembly.edges.get_mut(slot) else {
            return Err(unrepresentable(forward(id)));
        };
        let old_range = m.edge(id)?.range();
        let mut edge = EdgeImage {
            source: id,
            old_range,
            range: old_range,
            line: false,
        };
        if let EdgeGeometry::Curve { curve, range } = geometry {
            let old = m.curve(*curve)?;
            edge.line = matches!(old, Curve::Line { .. });
            edge.range = map_range(
                old_range,
                if edge.line { map.factor } else { 1.0 },
                forward(id),
            )?;
            if edge.line {
                map.observe(edge.range.lo(), forward(id))?;
                map.observe(edge.range.hi(), forward(id))?;
            }
            let image = match curves.get(curve) {
                Some(&image) => image,
                None => {
                    let mapped = map.curve(old, forward(id), meter)?;
                    let image = m.add_curve(mapped);
                    curves.insert(*curve, image);
                    image
                }
            };
            let mapped = m.curve(image)?;
            for t in [edge.range.lo(), edge.range.lerp(0.5), edge.range.hi()] {
                if !mapped.point(t).coords.iter().all(|c| c.is_finite()) {
                    return Err(unrepresentable(forward(id)));
                }
            }
            let bounds = mapped
                .bounds(edge.range)
                .ok_or_else(|| unrepresentable(forward(id)))?;
            for coord in bounds.min.into_iter().chain(bounds.max) {
                map.observe(coord, forward(id))?;
            }
            let [x, y, z] = bounds.extent();
            let diagonal = real::hypot(real::hypot(x, y), z);
            if !diagonal.is_finite() || diagonal <= m.precision().min_tolerance {
                return Err(unrepresentable(forward(id)));
            }
            *curve = image;
            *range = edge.range;
        }
        images[slot] = Some(edge);
    }
    images
        .into_iter()
        .collect::<Option<_>>()
        .ok_or_else(|| unrepresentable(source))
}

fn map_range(range: Interval, factor: f64, source: Shape) -> Result<Interval, OpError> {
    let lo = range.lo() * factor;
    let hi = range.hi() * factor;
    if !(lo.is_finite() && hi.is_finite() && lo < hi && (hi - lo).is_finite()) {
        return Err(unrepresentable(source));
    }
    Interval::new(lo, hi).map_err(|_| unrepresentable(source))
}

fn remap_surfaces(
    m: &mut Model,
    assembly: &mut Assembly,
    index: &BodyIndex,
    edges: &[EdgeImage],
    map: &mut Geometry,
    meter: &mut Meter<'_>,
) -> Result<FaceTrims, OpError> {
    let mut surface_images = BTreeMap::new();
    let mut charts = BTreeMap::new();
    let mut trims = BTreeMap::<PcurveMap, Uses>::new();
    for (&id, &(shell, slot)) in &index.faces {
        meter.tick()?;
        let FaceSpec::New { surface, loops, .. } = face_spec(assembly, shell, slot, forward(id))?
        else {
            return Err(unrepresentable(forward(id)));
        };
        let (image, chart) = match surface_images.get(surface) {
            Some(&found) => found,
            None => {
                let old = m.surface(*surface)?;
                let chart = Chart::of(old);
                let image = map.surface(old, forward(id), meter)?;
                let found = (m.add_surface(image), chart);
                surface_images.insert(*surface, found);
                found
            }
        };
        *surface = image;
        charts.insert(id, chart);
        for use_spec in loops.iter().flatten() {
            meter.tick()?;
            let edge = use_edge(edges, use_spec.edge, forward(id))?;
            if chart == Chart::Identity && !edge.line {
                continue;
            }
            let key = PcurveMap {
                id: use_spec.pcurve,
                chart,
                line_edge: edge.line,
            };
            let uses = trims.entry(key).or_insert_with(|| Uses {
                old_range: edge.old_range,
                range: edge.range,
                surfaces: BTreeSet::new(),
                edges: BTreeSet::new(),
            });
            uses.old_range = uses.old_range.hull(&edge.old_range);
            uses.range = uses.range.hull(&edge.range);
            uses.surfaces.insert(image);
            uses.edges.insert(edge.source);
        }
    }
    Ok(FaceTrims {
        charts,
        uses: trims,
    })
}
