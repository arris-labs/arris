//! Reusable covers of compact nonperiodic NURBS faces for the S5 shell sweep.

use arris_geom::Surface;
use arris_math::{Aabb, Interval, real};

use crate::domain::FaceDomain;

/// Bound the cost of clipping a cover. Broad or periodic spline nets
/// still go through the original face-pair box and trace.
const MAX_CONTROL_POINTS: usize = 16;

/// Depth of a cover, split first along v and then along u. For a loft v
/// follows the rails, so it is the direction in which a narrow side can
/// travel far from its trim's box at another station.
const SPLITS_PER_AXIS: [usize; 2] = [1, 8];

struct Cell {
    bounds: Aabb,
    halves: Option<Box<[Self; 2]>>,
}

impl Cell {
    fn new(surface: &Surface, uv: [Interval; 2], depth: usize) -> Option<Self> {
        if depth == 0 {
            let bounds = surface.bounds(uv)?;
            if !bounds.min.into_iter().chain(bounds.max).all(f64::is_finite) {
                return None;
            }
            return Some(Self {
                bounds,
                halves: None,
            });
        }
        let axis = usize::from(depth > SPLITS_PER_AXIS[0]);
        let range = uv[axis];
        let mid = range.lerp(0.5);
        if !(range.lo() < mid && mid < range.hi()) {
            return None;
        }
        let child = |lo, hi| {
            let mut uv = uv;
            uv[axis] = Interval::new(lo, hi).ok()?;
            Self::new(surface, uv, depth - 1)
        };
        let [a, b] = [child(range.lo(), mid)?, child(mid, range.hi())?];
        Some(Self {
            bounds: a.bounds.union(b.bounds),
            halves: Some(Box::new([a, b])),
        })
    }

    fn apart(&self, other: &Self, margin: f64) -> bool {
        let lower = |x: f64| real::next_down((x - margin).max(-f64::MAX));
        let grown = Aabb {
            min: self.bounds.min.map(lower),
            max: self.bounds.max.map(|x| -lower(-x)),
        };
        if !grown.intersects(&other.bounds) {
            return true;
        }
        match (&self.halves, &other.halves) {
            (None, None) => false,
            (Some(a), None) => a.iter().all(|a| a.apart(other, margin)),
            (None, Some(b)) => b.iter().all(|b| self.apart(b, margin)),
            (Some(a), Some(b)) => a.iter().all(|a| b.iter().all(|b| a.apart(b, margin))),
        }
    }
}

pub(super) struct Cover {
    root: Cell,
    tolerance: f64,
}

impl Cover {
    /// The trim rectangle, intersected with the nonperiodic surface domain,
    /// contains every parameter of the trimmed face. Every cell in that
    /// rectangle gets its own control-hull box. A missing bound keeps the
    /// whole cover from deciding any pair.
    pub(super) fn new(domain: &FaceDomain<'_>, tolerance: f64) -> Option<Self> {
        let surface = domain.surface();
        let Surface::Nurbs(spline) = surface else {
            return None;
        };
        if surface.period().iter().any(Option::is_some)
            || spline.control_points().len() > MAX_CONTROL_POINTS
            || !tolerance.is_finite()
            || tolerance <= 0.0
        {
            return None;
        }
        let [u, v] = domain.uv_box()?;
        let [du, dv] = spline.domain();
        let trim = [u.intersection(&du)?, v.intersection(&dv)?];
        let root = Cell::new(surface, trim, SPLITS_PER_AXIS.iter().sum())?;
        Some(Self { root, tolerance })
    }

    /// A point admitted by S5 is within the larger face tolerance of both
    /// surfaces, so the two projections can be at most twice that distance
    /// apart. Grow one cell by that entire margin with outward rounding.
    /// Shared edge and vertex tolerances only excuse meetings downstream.
    pub(super) fn apart(&self, other: &Self) -> bool {
        let margin = 2.0 * self.tolerance.max(other.tolerance);
        margin.is_finite() && self.root.apart(&other.root, margin)
    }
}

#[cfg(test)]
mod tests {
    use arris_debug::sample;
    use arris_geom::NurbsSurface;
    use arris_math::{Point3, Vec3};
    use arris_topo::entity::{Body as BodyEntity, BodyKind, Face, Shell};
    use arris_topo::{Body, FaceId, Model, Shell as ShellUse};

    use super::*;
    use crate::Report;
    use crate::check::Checker;

    fn patch(model: &mut Model, shift: Vec3, slope: f64, tolerance: f64) -> FaceId {
        let surface = NurbsSurface::new(
            [1, 1],
            [vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]],
            [
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, slope),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 1.0, slope),
            ]
            .map(|p| p + shift)
            .to_vec(),
            vec![1.0; 4],
        )
        .unwrap();
        let patch = sample::patch(
            model,
            Surface::Nurbs(surface),
            Interval::UNIT,
            Interval::UNIT,
        )
        .unwrap();
        let face = model.face(model.faces(patch).unwrap()[0].id).unwrap();
        let copy = Face::new(face.surface(), face.loops().to_vec(), tolerance);
        model.raw().add_face(copy)
    }

    fn report(c: Checker<'_>) -> Report {
        Report::new(c.violations).with_unchecked(c.unchecked)
    }

    fn shell_of(model: &mut Model, faces: [FaceId; 2]) -> Body {
        let uses = faces.map(arris_topo::Face::forward).into();
        let shell = model.raw().add_shell(Shell::new(uses));
        Body::forward(model.raw().add_body(BodyEntity::new(
            BodyKind::Sheet,
            vec![ShellUse::forward(shell)],
            Vec::new(),
            Vec::new(),
        )))
    }

    #[test]
    fn s5_cover_defers_when_a_cell_cannot_be_split() {
        let surface = Surface::Plane {
            frame: arris_math::Frame::world(),
        };
        let cell = Interval::new(real::next_down(1.0), 1.0).unwrap();
        assert!(Cell::new(&surface, [cell, Interval::UNIT], 1).is_none());
    }

    /// The whole face boxes overlap. Cells separate the wide gap but
    /// keep both near gaps (on opposite sides of the pair tolerance),
    /// the shared geometric boundary and the cross-through for tracing.
    #[test]
    fn s5_covers_preserve_reports_with_unequal_face_tolerances() {
        let tolerance = Model::default().precision().default_tolerance;
        for (shift, slope, pruned) in [
            (Vec3::new(0.0, 0.0, 0.25), 1.0, true),
            (Vec3::new(0.0, 0.0, 3.0 * tolerance), 1.0, false),
            (Vec3::new(0.0, 0.0, tolerance / 2.0), 1.0, false),
            (Vec3::new(1.0, 0.0, 1.0), 1.0, false),
            (Vec3::new(1.0, 1.0, 1.0), 1.0, false),
            (Vec3::new(0.0, 0.0, -0.4), 2.0, false),
        ] {
            let mut model = Model::default();
            let a = patch(&mut model, Vec3::zeros(), 1.0, tolerance / 2.0);
            let b = patch(&mut model, shift, slope, tolerance);
            let body = shell_of(&mut model, [a, b]);
            let mut original = Checker::new(&model, body).unwrap();
            original.discretise_faces();
            let (da, db) = (&original.domains[&a], &original.domains[&b]);
            assert!(da.bounds().unwrap().intersects(&db.bounds().unwrap()));
            let ca = Cover::new(da, tolerance / 2.0).unwrap();
            let cb = Cover::new(db, tolerance).unwrap();
            assert_eq!(ca.apart(&cb), pruned, "shift {shift:?}, slope {slope}");
            assert_eq!(cb.apart(&ca), pruned, "shift {shift:?}, slope {slope}");
            original.s5_pairs_with_covers(&Default::default());
            if slope == 2.0 {
                assert!(
                    original
                        .violations
                        .iter()
                        .any(|v| matches!(v, crate::Violation::FacesIntersect { .. }))
                );
            }

            let mut optimized = Checker::new(&model, body).unwrap();
            optimized.discretise_faces();
            optimized.s5_face_pairs();
            assert_eq!(
                report(original),
                report(optimized),
                "shift {shift:?}, slope {slope}"
            );
        }
    }

    #[test]
    fn s5_cover_leaves_equivalent_periodic_charts_to_the_tracer() {
        let mut model = Model::default();
        let cylinder = Surface::Cylinder {
            frame: arris_math::Frame::world(),
            radius: 2.0,
        };
        let period = cylinder.period()[0].unwrap();
        let faces = [0.0, period].map(|shift| {
            let u = Interval::new(0.2 + shift, 0.8 + shift).unwrap();
            let body = sample::patch(&mut model, cylinder.clone(), u, Interval::UNIT).unwrap();
            model.faces(body).unwrap()[0].id
        });
        let body = shell_of(&mut model, faces);
        let mut original = Checker::new(&model, body).unwrap();
        original.discretise_faces();
        original.s5_pairs_with_covers(&Default::default());
        assert!(
            original
                .violations
                .iter()
                .any(|v| matches!(v, crate::Violation::FacesIntersect { .. }))
        );

        let mut optimized = Checker::new(&model, body).unwrap();
        optimized.discretise_faces();
        optimized.s5_face_pairs();
        assert_eq!(report(original), report(optimized));
    }
}
