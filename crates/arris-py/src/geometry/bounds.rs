//! Padded bounds for the Python geometry query.

use arris::check::domain::FaceDomain;
use arris::geom::region2::Piece;
use arris::geom::{Curve, Curve2, NurbsCurve, NurbsCurve2, NurbsSurface, Surface};
use arris::math::{Aabb, Control, Interval, Meter};
use arris::ops::{OpError, query::tight_bounds};
use arris::topo::{self, EntityId, FaceId, NotFound};

/// Per edge or face without a surface-specific limit. The three-section
/// gear's sides use at most 14 steps.
const REFINEMENT_STEPS: u64 = 64;
/// The pinned Gym reduction uses 76 steps on its bore wall. The
/// BenchCAD piston replay reaches 148 steps on a larger bore.
const CYLINDER_REFINEMENT_STEPS: u64 = 160;
/// The pinned keyway's inner fillet takes up to 673 steps, including
/// winding tests of its stationary extrema.
const TORUS_REFINEMENT_STEPS: u64 = 768;
/// The tilted-circle loft side uses 73 steps at its explicit section
/// parameter and 71 with the default placement.
const QUADRATIC_SKIN_REFINEMENT_STEPS: u64 = 96;

/// The tolerance envelope of an entity, with bounded refinement for
/// eligible curves and faces.
pub(crate) fn bounds(model: &topo::Model, entity: EntityId) -> Result<Option<Aabb>, NotFound> {
    Bounds::new(model).entity_box(entity)
}

struct Bounds<'a> {
    model: &'a topo::Model,
    control: Control<'static>,
    cylinder_control: Control<'static>,
    torus_control: Control<'static>,
    quadratic_skin_control: Control<'static>,
}

impl<'a> Bounds<'a> {
    fn new(model: &'a topo::Model) -> Self {
        Self {
            model,
            control: Control::budget(REFINEMENT_STEPS),
            cylinder_control: Control::budget(CYLINDER_REFINEMENT_STEPS),
            torus_control: Control::budget(TORUS_REFINEMENT_STEPS),
            quadratic_skin_control: Control::budget(QUADRATIC_SKIN_REFINEMENT_STEPS),
        }
    }

    fn entity_box(&self, entity: EntityId) -> Result<Option<Aabb>, NotFound> {
        let faces = match entity {
            EntityId::Vertex(v) => return self.vertex_box(v).map(Some),
            EntityId::Edge(e) => return self.edge_box(e, Some(&self.control)).map(Some),
            EntityId::Face(f) => return self.face_box(f),
            EntityId::Shell(s) => self
                .model
                .shell(s)?
                .faces()
                .iter()
                .map(|f| f.id)
                .collect::<Vec<_>>(),
            EntityId::Body(b) => {
                // A wire or an acorn body has edges or vertices outside any face.
                let closure = self.model.closure(topo::Body::forward(b))?;
                let mut all = None;
                for e in closure.edges {
                    include(&mut all, self.edge_box(e, Some(&self.control))?);
                }
                for v in closure.vertices {
                    include(&mut all, self.vertex_box(v)?);
                }
                return self.faces_box(&closure.faces, all);
            }
        };
        self.faces_box(&faces, None)
    }

    fn faces_box(&self, faces: &[FaceId], mut all: Option<Aabb>) -> Result<Option<Aabb>, NotFound> {
        for &face in faces {
            let Some(b) = self.face_box(face)? else {
                return Ok(None);
            };
            include(&mut all, b);
        }
        Ok(all)
    }

    fn vertex_box(&self, vertex: topo::VertexId) -> Result<Aabb, NotFound> {
        let v = self.model.vertex(vertex)?;
        Ok(Aabb::of_point(v.point()).inflated(v.tolerance()))
    }

    /// The curve's box over the edge's range and its two vertices' balls.
    fn edge_box(&self, edge: topo::EdgeId, refine: Option<&Control<'_>>) -> Result<Aabb, NotFound> {
        let entity = self.model.edge(edge)?;
        let mut b = self
            .vertex_box(entity.start())?
            .union(self.vertex_box(entity.end())?);
        if let Some((curve, range)) = entity.curve() {
            let curve = self.model.curve(curve)?;
            let refined = match (refine, curve) {
                (Some(control), Curve::Nurbs(n)) if is_edge_candidate(n) => curve
                    .tight_bounds_with(
                        range,
                        self.model.precision().default_tolerance * 0.5,
                        &mut Meter::new(control),
                    )
                    .ok()
                    .flatten(),
                _ => None,
            };
            if let Some(c) = refined.or_else(|| curve.bounds(range)) {
                b = b.union(c.inflated(entity.tolerance()));
            }
        }
        Ok(b)
    }

    fn face_box(&self, face: FaceId) -> Result<Option<Aabb>, NotFound> {
        let entity = self.model.face(face)?;
        let surface = self.model.surface(entity.surface())?;
        if let Some(control) = self.face_control(entity, surface)? {
            match tight_bounds(self.model, face.into(), control) {
                Ok(Some(mut b)) => {
                    for coedge in entity.loops().iter().flat_map(|l| l.coedges()) {
                        b = b.union(self.edge_box(coedge.edge(), Some(&self.control))?);
                    }
                    return Ok(Some(b.inflated(entity.tolerance())));
                }
                Err(OpError::NotFound(id)) => return Err(NotFound::new(id)),
                // No certificate, including when the work limit is spent.
                Ok(None) | Err(_) => {}
            }
        }
        let tolerance = self.model.precision().parametric_tolerance;
        let domain = FaceDomain::of(self.model, face, tolerance)?;
        // The clipped hull can omit wrapped spans of a clamped-closed
        // skin. Use its whole support when the trim chart leaves the knots.
        let wrapped_skin = if let (Surface::Nurbs(nurbs), Some(uv)) = (surface, domain.uv_box())
            && let Some(axis) = quadratic_skin_closed_axis(nurbs)
        {
            let knot = nurbs.domain()[axis];
            !knot.contains(uv[axis].lo()) || !knot.contains(uv[axis].hi())
        } else {
            false
        };
        if !wrapped_skin && let Some(b) = domain.bounds() {
            return Ok(Some(b));
        }
        let Some(mut b) = surface.bounds(surface.domain()) else {
            return Ok(None);
        };
        let face_tolerance = entity.tolerance();
        b = b.inflated(face_tolerance);
        for coedge in entity.loops().iter().flat_map(|l| l.coedges()) {
            let edge_box = self.edge_box(coedge.edge(), None)?;
            b = b.union(if wrapped_skin {
                edge_box.inflated(face_tolerance)
            } else {
                edge_box
            });
        }
        Ok(Some(b))
    }

    fn face_control(
        &self,
        face: &topo::entity::Face,
        surface: &Surface,
    ) -> Result<Option<&Control<'static>>, NotFound> {
        if face.loops().is_empty() {
            return Ok(None);
        }
        let eps = self.model.precision().default_tolerance;
        let (knot_domain, closed_axis, control) = match surface {
            Surface::Plane { .. } => (None, None, &self.control),
            Surface::Cone { .. } => {
                // Cone–plane corner trims can couple angle and radius. A
                // rectangle in the cone chart loses that coupling.
                return Ok(self
                    .refines_analytic_trim(face, false)?
                    .then_some(&self.control));
            }
            Surface::Cylinder { .. } => {
                return Ok(self
                    .refines_analytic_trim(face, true)?
                    .then_some(&self.cylinder_control));
            }
            Surface::Torus { .. } => {
                return Ok(self
                    .refines_analytic_trim(face, true)?
                    .then_some(&self.torus_control));
            }
            Surface::Nurbs(nurbs) if has_ruled_direction(nurbs, eps) => {
                (Some(nurbs.domain()), None, &self.control)
            }
            Surface::Nurbs(nurbs) => {
                let Some(axis) = quadratic_skin_closed_axis(nurbs) else {
                    return Ok(None);
                };
                (
                    Some(nurbs.domain()),
                    Some(axis),
                    &self.quadratic_skin_control,
                )
            }
            Surface::EllipticCylinder { .. } | Surface::Sphere { .. } => return Ok(None),
        };
        let eligible_trim = |p: &Piece<'_>| {
            if !p.range.is_bounded() || p.range.lo() >= p.range.hi() {
                return false;
            }
            let Some(domain) = knot_domain else {
                return is_planar_trim_candidate(p.curve, p.range, eps);
            };
            is_isoline(p.curve)
                && [p.first(), p.last()].iter().all(|point| {
                    (0..2).all(|axis| {
                        point[axis].is_finite()
                            && (closed_axis == Some(axis) || domain[axis].contains(point[axis]))
                    })
                })
        };
        for trim in face.loops() {
            let pieces = self.model.loop_pieces(trim)?;
            if pieces.is_empty() || !pieces.iter().all(eligible_trim) {
                return Ok(None);
            }
        }
        Ok(Some(control))
    }

    fn refines_analytic_trim(
        &self,
        face: &topo::entity::Face,
        needs_fitted_trim: bool,
    ) -> Result<bool, NotFound> {
        let mut fitted_trim = false;
        for trim in face.loops() {
            let pieces = self.model.loop_pieces(trim)?;
            if pieces.is_empty() {
                return Ok(false);
            }
            for piece in pieces {
                if !piece.range.is_bounded() || piece.range.lo() >= piece.range.hi() {
                    return Ok(false);
                }
                if is_isoline(piece.curve) {
                    continue;
                }
                let Curve2::Nurbs(curve) = piece.curve else {
                    return Ok(false);
                };
                if !is_fitted_trim_candidate(curve, piece.range) {
                    return Ok(false);
                }
                fitted_trim = true;
            }
        }
        Ok(fitted_trim || !needs_fitted_trim)
    }
}

fn include(acc: &mut Option<Aabb>, b: Aabb) {
    *acc = Some(acc.map_or(b, |a| a.union(b)));
}

fn is_edge_candidate(curve: &NurbsCurve) -> bool {
    (curve.degree() == 2 && curve.control_points().len() == 3)
        || (curve.degree() == 5 && curve.period().is_some())
}

fn is_planar_trim_candidate(curve: &Curve2, range: Interval, eps: f64) -> bool {
    match curve {
        Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Ellipse { .. } => true,
        Curve2::Nurbs(nurbs) => {
            if is_fitted_trim_candidate(nurbs, range) {
                return true;
            }
            let [a, mid, b] = nurbs.control_points() else {
                return false;
            };
            let [wa, wm, wb] = nurbs.weights() else {
                return false;
            };
            let domain = nurbs.domain();
            let (lo, hi) = (domain.lo(), domain.hi());
            // Loft caps can store nearly degree-elevated lines. Use the
            // original pcurve for certification, including its rounding.
            nurbs.degree() == 2
                && nurbs.knots() == [lo, lo, lo, hi, hi, hi]
                && domain.contains(range.lo())
                && domain.contains(range.hi())
                && wa == wm
                && wb == wm
                && (mid - (a + 0.5 * (b - a))).abs().max() <= eps
        }
    }
}

fn is_fitted_trim_candidate(curve: &NurbsCurve2, range: Interval) -> bool {
    let domain = curve.domain();
    curve.degree() == 5 && domain.contains(range.lo()) && domain.contains(range.hi())
}

fn is_isoline(curve: &Curve2) -> bool {
    matches!(curve, Curve2::Line { direction, .. } if direction.x == 0.0 || direction.y == 0.0)
}

fn has_ruled_direction(surface: &NurbsSurface, eps: f64) -> bool {
    let counts = surface.counts();
    let degrees = surface.degree();
    let closure = surface.closure();
    (0..2).any(|axis| {
        closure[axis].is_none()
            && match (degrees[axis], counts[axis]) {
                (1, 2) => true,
                (2, 3) => near_elevated_linear_span(surface, axis, eps),
                _ => false,
            }
    })
}

/// One open clamped quadratic span along the skin and four clamped
/// quadratic spans around it. The tight query handles the lifted chart.
fn quadratic_skin_closed_axis(surface: &NurbsSurface) -> Option<usize> {
    let axis = match surface.closure() {
        [Some(_), None] => 0,
        [None, Some(_)] => 1,
        _ => return None,
    };
    let open = 1 - axis;
    let counts = surface.counts();
    if surface.degree() != [2, 2]
        || surface.period()[axis].is_some()
        || counts[axis] != 9
        || counts[open] != 3
    {
        return None;
    }
    let domain = surface.domain();
    let knots = surface.knots();
    let [_, _, _, a, aa, b, bb, c, cc, _, _, _] = *knots[axis] else {
        return None;
    };
    (a == aa
        && b == bb
        && c == cc
        && domain[axis].lo() < a
        && a < b
        && b < c
        && c < domain[axis].hi()
        && is_clamped_single_span(knots[open], domain[open]))
    .then_some(axis)
}

fn is_clamped_single_span(knots: &[f64], domain: Interval) -> bool {
    knots.iter().all(|&t| t == domain.lo() || t == domain.hi())
}

/// Smooth lofts can store a linear section as a quadratic span. Use the
/// middle controls to select candidates, then leave the certificate to
/// the tight query, which also checks for interior extrema.
fn near_elevated_linear_span(surface: &NurbsSurface, axis: usize, eps: f64) -> bool {
    let domain = surface.domain()[axis];
    if !is_clamped_single_span(surface.knots()[axis], domain) {
        return false;
    }
    let [u_count, v_count] = surface.counts();
    let (rulings, across, along) = if axis == 0 {
        (v_count, 1, v_count)
    } else {
        (u_count, v_count, 1)
    };
    let controls = surface.control_points();
    let weights = surface.weights();
    (0..rulings).all(|ruling| {
        let start = ruling * across;
        let [a, mid, b] = [start, start + along, start + 2 * along];
        let [Some(a), Some(mid), Some(b)] =
            [a, mid, b].map(|i| controls.get(i).zip(weights.get(i)))
        else {
            return false;
        };
        a.1 == mid.1 && b.1 == mid.1 && (mid.0 - (a.0 + 0.5 * (b.0 - a.0))).abs().max() <= eps
    })
}

#[cfg(test)]
mod face_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use arris::check::{Level, check};
    use arris::math::{Interval, Point3};
    use arris::topo::entity::{Body, BodyKind, Edge, EdgeGeometry, Vertex};

    #[test]
    fn padded_bounds_refine_a_clipped_quadratic_rail() {
        let mut model = topo::Model::default();
        let tol = model.precision().default_tolerance;
        let curve = Curve::Nurbs(
            NurbsCurve::new(
                2,
                vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                vec![
                    Point3::origin(),
                    Point3::new(5.0, 0.0, 1.0),
                    Point3::new(2.0, 0.0, 2.0),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        );
        let range = Interval::new(0.25, 0.75).unwrap();
        let first = curve.point(range.lo());
        let last = curve.point(range.hi());
        let start_tol = 3.0 * tol;
        let end_tol = 4.0 * tol;
        let edge_tol = 2.0 * tol;
        let hull = curve.bounds(range).unwrap();
        let curve = model.add_curve(curve);
        let mut raw = model.raw();
        let start = raw.add_vertex(Vertex::new(first, start_tol));
        let end = raw.add_vertex(Vertex::new(last, end_tol));
        let edge = raw.add_edge(Edge::new(
            EdgeGeometry::Curve { curve, range },
            start,
            end,
            edge_tol,
        ));
        let wire = raw.add_body(Body::new(
            BodyKind::Wire,
            vec![],
            vec![topo::Edge::forward(edge)],
            vec![],
        ));
        let report = check(&model, topo::Body::forward(wire), Level::Full);
        assert!(report.is_ok() && report.unchecked().is_empty(), "{report}");

        let vertices = Aabb::of_point(first)
            .inflated(start_tol)
            .union(Aabb::of_point(last).inflated(end_tol));
        // X(t) = 10t - 8t²; X'(t) vanishes at 5/8 and X(5/8) = 25/8.
        let exact = Aabb {
            min: [2.0, 0.0, 0.5],
            max: [25.0 / 8.0, 0.0, 1.5],
        };
        let padded = exact.inflated(edge_tol).union(vertices);
        let got = bounds(&model, edge.into()).unwrap().unwrap();
        assert_eq!(got.union(padded), got);
        assert_eq!(got.min, padded.min);
        assert_eq!(got.max[1..], padded.max[1..]);
        assert!(got.max[0] - padded.max[0] <= tol * 0.5);
        assert_eq!(bounds(&model, wire.into()).unwrap(), Some(got));
        assert_eq!(
            bounds(&model, start.into()).unwrap(),
            Some(Aabb::of_point(first).inflated(start_tol))
        );

        let fallback = Bounds {
            control: Control::budget(0),
            ..Bounds::new(&model)
        };
        let envelope = hull.inflated(edge_tol).union(vertices);
        assert_eq!(fallback.entity_box(edge.into()).unwrap(), Some(envelope));
        assert!(envelope.max[0] > got.max[0]);
    }
}
