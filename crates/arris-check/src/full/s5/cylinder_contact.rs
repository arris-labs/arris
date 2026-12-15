//! Enclose a refused cylinder–NURBS section against a shared circular trim.

use arris_geom::{Curve, Curve2, Surface};
use arris_math::roots::POLYNOMIAL_ROUNDING;
use arris_math::{Frame, Meter, real};
use arris_topo::FaceId;

use super::super::Checker;
use super::patch_contact::{
    Bound, Net, Vector, cross, difference, dot, enclose, point, trim_extent,
};

fn scale(axis: Vector, factor: Bound) -> Vector {
    axis.map(|component| component.mul(factor))
}

fn add(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i].add(b[i]))
}

fn length_bound(vector: Vector) -> Bound {
    vector
        .map(Bound::magnitude)
        .into_iter()
        .map(Bound::of)
        .fold(Bound::ZERO, Bound::add)
}

fn axes(frame: &Frame) -> [Vector; 3] {
    [frame.x(), frame.y(), frame.z()].map(|axis| point(axis.into_inner().into()))
}

struct ArcTrim {
    axial: Bound,
    seam_height: Bound,
    axis_length: Bound,
    arc_error: Bound,
    tolerance: f64,
}

impl ArcTrim {
    fn new(checker: &Checker<'_>, faces: [FaceId; 2], frame: &Frame, radius: f64) -> Option<Self> {
        let [cylinder, spline] = faces;
        let [shared] = checker.shared_edges(cylinder, spline)[..] else {
            return None;
        };
        let model = checker.model;
        let mut uses = model
            .face(cylinder)
            .ok()?
            .loops()
            .iter()
            .flat_map(|boundary| boundary.coedges())
            .filter(|coedge| coedge.edge() == shared);
        let coedge = uses.next()?;
        if uses.next().is_some() {
            return None;
        }
        let Curve2::Line { origin, direction } = model.curve2(coedge.pcurve()).ok()? else {
            return None;
        };
        if direction.y != 0.0 || direction.x.abs() != 1.0 {
            return None;
        }
        let edge = model.edge(shared).ok()?;
        let (curve, range) = edge.curve()?;
        let Curve::Circle {
            frame: arc_frame,
            radius: arc_radius,
        } = model.curve(curve).ok()?
        else {
            return None;
        };
        if !radius.is_finite() || radius <= 0.0 || !arc_radius.is_finite() || *arc_radius <= 0.0 {
            return None;
        }
        let [angular, axial] = trim_extent(checker, cylinder)?;
        // t is the angular coordinate in the edge's chart. Clamping it
        // to the finite arc moves a point by at most speed times excess.
        let sign = Bound::of(direction.x);
        let angular_origin = Bound::of(origin.x);
        let t = angular.sub(angular_origin).mul(sign);
        let excess = Bound::of(range.lo())
            .sub(Bound::of(t.lo))
            .hi
            .max(Bound::of(t.hi).sub(Bound::of(range.hi())).hi)
            .max(0.0);
        let [x, y, z] = axes(frame);
        let [ex, ey, _] = axes(arc_frame);
        let seam_height = Bound::of(origin.y);
        // Rotate the cylinder's radial basis by the pcurve phase. The
        // two circles are now affine functions of the same (cos t, sin t).
        let (sine, cosine) = real::sin_cos(origin.x);
        let rr = Bound::of(radius);
        let arc_radius = Bound::of(*arc_radius);
        let sine = Bound::of(sine);
        let cosine = Bound::of(cosine);
        let rotated_x = scale(add(scale(x, cosine), scale(y, sine)), rr);
        let rotated_y = scale(
            add(scale(x, Bound::ZERO.sub(sine)), scale(y, cosine)),
            rr.mul(sign),
        );
        let centre = add(point(frame.origin()), scale(z, seam_height));
        let speed = length_bound(ex).add(length_bound(ey)).mul(arc_radius);
        let mismatch = length_bound(difference(centre, point(arc_frame.origin())))
            .add(length_bound(difference(rotated_x, scale(ex, arc_radius))))
            .add(length_bound(difference(rotated_y, scale(ey, arc_radius))));
        // Charge trigonometric evaluation and chart arithmetic at the
        // sizes of the original terms, including any whole-turn shift.
        let rounding = length_bound(point(frame.origin()))
            .add(length_bound(point(arc_frame.origin())))
            .add(length_bound(z).mul(Bound::of(axial.magnitude())))
            .add(
                speed
                    .add(rr)
                    .mul(Bound::of(1.0 + angular.magnitude() + t.magnitude())),
            )
            .mul(Bound::of(POLYNOMIAL_ROUNDING));
        let arc_error = mismatch.add(speed.mul(Bound::of(excess))).add(rounding);
        let tolerance = edge.tolerance();
        if !tolerance.is_finite() || !arc_error.finite() || arc_error.hi >= tolerance {
            return None;
        }
        Some(Self {
            axial,
            seam_height,
            axis_length: length_bound(z),
            arc_error,
            tolerance,
        })
    }

    fn covers(&self, patch: &Net<2>) -> Option<bool> {
        let mut hull = None;
        for &[height, weight] in patch.iter().flatten() {
            let height = height.div(weight)?;
            hull = Some(hull.map_or(height, |h: Bound| h.hull(height)));
        }
        let Some(overlap) = hull?.intersection(self.axial) else {
            return Some(true);
        };
        let height = Bound::of(overlap.sub(self.seam_height).magnitude());
        let error = self.arc_error.add(height.mul(self.axis_length));
        Some(error.finite() && error.hi <= self.tolerance)
    }
}

pub(in crate::full) fn prove(
    checker: &Checker<'_>,
    pair: [(FaceId, &Surface); 2],
    meter: &mut Meter<'_>,
) -> Option<()> {
    let [(a, sa), (b, sb)] = pair;
    let (a, frame, radius, b, spline) = match (sa, sb) {
        (Surface::Cylinder { frame, radius }, Surface::Nurbs(spline)) => {
            (a, frame, *radius, b, spline)
        }
        (Surface::Nurbs(spline), Surface::Cylinder { frame, radius }) => {
            (b, frame, *radius, a, spline)
        }
        _ => return None,
    };
    let trim = ArcTrim::new(checker, [a, b], frame, radius)?;
    // Use the dual of the two stored radial axes to measure axial
    // position on the cylinder, including for a rounded posed frame.
    let [x, y, z] = axes(frame);
    let normal = cross(x, y);
    let unit_height = dot(normal, z);
    let reference = point(frame.origin());
    let extent = trim_extent(checker, b)?;
    let domains = spline.domain().map(Bound::from_interval);
    enclose(
        spline,
        std::array::from_fn(|i| domains[i].hull(extent[i])),
        |pole, weight| {
            let w = Bound::of(weight);
            let height = dot(difference(point(pole), reference), normal);
            [height.mul(w), unit_height.mul(w)]
        },
        |patch| trim.covers(patch),
        meter,
    )
}
