//! `measure`: the mass properties of a body, integrated exactly over the
//! B-Rep (`docs/ARCHITECTURE.md` §Operations). A query, not an
//! operation: it makes no body, records no provenance and opens no
//! transaction.
//!
//! Every quantity is a flux integral over the body's faces by Green's
//! theorem, taken in each face's own (u, v) through [`face_flux`] with
//! the face use's sign — the one integral the checker's B2 row computes
//! an enclosed volume by. The
//! divergence of the field is the integrand of the volume integral:
//! `P · (∂P/∂u × ∂P/∂v) / 3` for the volume itself, `x² / 2 · n_x` for
//! `∫ x dV`, `x³ / 3 · n_x` for `∫ x² dV`, `x² y / 2 · n_x` for
//! `∫ x y dV`. Nothing is discretised, so the numbers are the geometry's
//! and not a mesh's. Separate shell frames keep tolerance gaps from
//! amplifying with the distance between components.

mod prism;

use arris_check::flux::{FluxError, face_flux, surface_loop_integral};
use arris_check::{Level, check};
use arris_geom::integrate::surface_grid;
use arris_math::real;
use arris_math::{Aabb, Control, Matrix3, Meter, Point3, Vec3};
use arris_topo::entity::{Body as BodyEntity, BodyKind};
use arris_topo::{Body, Face, FaceId, Model, Shape, Shell};

use crate::error::{InputReason, OpError, Reason};

/// The mass properties of a body of unit density
/// (`docs/ARCHITECTURE.md` §Operations): what
/// [`mass_properties`] returns.
///
/// The mass is the volume, since the density is one. The inertia tensor
/// is about the centroid, in the physical convention — `∫ (|r|² I − r
/// rᵀ) dV`, so the diagonal holds the moments of inertia and the
/// off-diagonal the *negated* products — and [`Self::inertia_about`]
/// carries it to any other point by the parallel-axis theorem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassProperties {
    /// The enclosed volume, positive for a solid.
    pub volume: f64,
    /// The total area of the body's faces.
    pub area: f64,
    /// The centre of mass.
    pub centroid: Point3,
    /// The inertia tensor about the centroid, unit density.
    pub inertia: Matrix3,
}

impl MassProperties {
    /// The inertia tensor about `point` instead of the centroid, by the
    /// parallel-axis theorem: `I + m (|r|² I₃ − r rᵀ)` with `r = point −
    /// centroid` and `m` the volume. `inertia_about(centroid)` is
    /// [`Self::inertia`] to rounding.
    ///
    /// ```
    /// use arris_ops::{measure, primitive_box};
    /// use arris_topo::Model;
    /// use arris_math::Point3;
    ///
    /// let mut m = Model::default();
    /// let (body, _) = primitive_box(
    ///     &mut m,
    ///     Point3::new(-1.0, -1.0, -1.0),
    ///     Point3::new(1.0, 1.0, 1.0), &arris_ops::Control::NONE,
    /// )
    /// .unwrap();
    /// let p = measure::mass_properties(&m, body, &arris_ops::Control::NONE).unwrap();
    /// // A cube of side 2: m d² / 6 about the centroid, and 8 · (1 + 1)
    /// // more about a corner.
    /// assert!((p.inertia[(0, 0)] - 8.0 * 4.0 / 6.0).abs() < 1e-12);
    /// let corner = p.inertia_about(Point3::new(1.0, 1.0, 1.0));
    /// assert!((corner[(0, 0)] - (8.0 * 4.0 / 6.0 + 8.0 * 2.0)).abs() < 1e-12);
    /// ```
    pub fn inertia_about(&self, point: Point3) -> Matrix3 {
        let r = point - self.centroid;
        self.inertia + self.volume * (r.dot(&r) * Matrix3::identity() - r * r.transpose())
    }
}

/// The surface properties of a body at unit area density
/// (`docs/ARCHITECTURE.md` §Operations): what [`surface_properties`] and
/// [`face_surface_properties`] return, of a sheet's faces as of a solid's
/// boundary, or of one face.
///
/// A body's is its faces' combined: the areas summed, the centroids
/// weighted by area, and each face's tensor carried to the body's centroid
/// by [`Self::inertia_about`] and summed.
///
/// The mass is the area. The inertia tensor is about the centroid, in
/// the physical convention of [`MassProperties`] — `∫ (|r|² I − r rᵀ)
/// dA` — and [`Self::inertia_about`] carries it to any other point by
/// the parallel-axis theorem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceProperties {
    /// The total area of the body's faces.
    pub area: f64,
    /// The centre of mass of the faces' surface.
    pub centroid: Point3,
    /// The inertia tensor about the centroid, unit area density.
    pub inertia: Matrix3,
}

impl SurfaceProperties {
    /// The inertia tensor about `point` instead of the centroid, by the
    /// parallel-axis theorem with the area as the mass.
    /// `inertia_about(centroid)` is [`Self::inertia`] to rounding.
    ///
    /// ```
    /// use arris_ops::{measure, primitive_box};
    /// use arris_topo::Model;
    /// use arris_math::Point3;
    ///
    /// let mut m = Model::default();
    /// let (body, _) = primitive_box(
    ///     &mut m,
    ///     Point3::new(0.0, 0.0, 0.0),
    ///     Point3::new(1.0, 1.0, 1.0), &arris_ops::Control::NONE,
    /// )
    /// .unwrap();
    /// let p = measure::surface_properties(&m, body, &arris_ops::Control::NONE).unwrap();
    /// let same = p.inertia_about(p.centroid);
    /// assert!((same - p.inertia).norm() < 1e-12);
    /// ```
    pub fn inertia_about(&self, point: Point3) -> Matrix3 {
        let r = point - self.centroid;
        self.inertia + self.area * (r.dot(&r) * Matrix3::identity() - r * r.transpose())
    }
}

/// A surface integrand: the point of the surface, already translated by
/// the pass's offset; the area element weights it.
type Density = fn(Vec3) -> f64;

/// The first surface pass: the area and the three first moments.
const SURFACE_FIRST: [Density; 4] = [|_| 1.0, |p| p.x, |p| p.y, |p| p.z];

/// The second surface pass, about the centroid: `∫ x² dA`, `∫ y² dA`,
/// `∫ z² dA`, `∫ x y dA`, `∫ y z dA`, `∫ z x dA`.
const SURFACE_SECOND: [Density; 6] = [
    |p| p.x * p.x,
    |p| p.y * p.y,
    |p| p.z * p.z,
    |p| p.x * p.y,
    |p| p.y * p.z,
    |p| p.z * p.x,
];

/// A flux integrand: the point of the surface, already translated by the
/// pass's offset, and `∂P/∂u × ∂P/∂v`, the unnormalised normal whose
/// length is the area element.
type Integrand = fn(Vec3, Vec3) -> f64;

/// The first pass: the volume and the three first moments `∫ x dV`, from
/// the fields whose divergence each is — `P / 3` and `x² / 2` along each
/// axis.
const FIRST: [Integrand; 4] = [
    |p, n| p.dot(&n) / 3.0,
    |p, n| p.x * p.x / 2.0 * n.x,
    |p, n| p.y * p.y / 2.0 * n.y,
    |p, n| p.z * p.z / 2.0 * n.z,
];

/// The second pass, taken about the centroid: `∫ x² dV` from `x³ / 3`
/// and `∫ x y dV` from `x² y / 2`, along each axis and each pair.
const SECOND: [Integrand; 6] = [
    |p, n| real::powi(p.x, 3) / 3.0 * n.x,
    |p, n| real::powi(p.y, 3) / 3.0 * n.y,
    |p, n| real::powi(p.z, 3) / 3.0 * n.z,
    |p, n| p.x * p.x * p.y / 2.0 * n.x,
    |p, n| p.y * p.y * p.z / 2.0 * n.y,
    |p, n| p.z * p.z * p.x / 2.0 * n.z,
];

/// The mass properties of `body` at unit density: volume, area, centroid
/// and the inertia tensor about the centroid, integrated by quadrature
/// over the B-Rep's trimmed faces.
///
/// Each shell's moments are integrated in its own local frame and carried
/// to the combined centroid. Disjoint solids keep their component
/// measures, and a cavity subtracts its signed volume and moments.
/// Planar prisms with matching projected boundary or cap rims and negligible
/// projected side area use axial flux through their original caps. Area counts
/// every face use with positive weight.
///
/// A query: it takes `&Model`, returns no body and records no
/// provenance. The body must be a `Solid`; a `Sheet` or a wire has no
/// enclosed volume and is [`OpError::Degenerate`] with
/// [`InputReason::NotSolid`].
///
/// Errors: [`OpError::InvalidInput`] when the body fails the checker
/// (debug builds, and release with the `paranoid` feature, as every
/// operation checks its input); [`OpError::NotFound`] when the body or
/// an entity it refers to does not resolve; [`OpError::Degenerate`] for
/// a body that is not a solid, or whose faces enclose no positive
/// volume; [`OpError::Interrupted`] when the control stops measurement.
///
/// ```
/// use arris_ops::measure::mass_properties;
/// use arris_ops::primitive_cylinder;
/// use arris_topo::Model;
/// use arris_math::{Axis, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let (body, _) = primitive_cylinder(&mut m, Axis::z_at(Point3::origin()), 2.0, 5.0, &arris_ops::Control::NONE).unwrap();
/// let p = mass_properties(&m, body, &arris_ops::Control::NONE).unwrap();
/// let volume = PI * 4.0 * 5.0;
/// assert!((p.volume - volume).abs() < 1e-12 * volume);
/// assert!((p.centroid - Point3::new(0.0, 0.0, 2.5)).norm() < 1e-12);
/// // About its own axis: m r² / 2.
/// assert!((p.inertia[(2, 2)] - volume * 2.0).abs() < 1e-12 * volume);
/// ```
pub fn mass_properties(
    m: &Model,
    body: Body,
    control: &Control<'_>,
) -> Result<MassProperties, OpError> {
    crate::verify_input(m, body)?;
    let mut meter = Meter::new(control);
    let entity = m.body(body.id)?;
    if entity.kind() != BodyKind::Solid {
        return Err(OpError::Degenerate {
            entities: vec![Shape::new(body.id, body.orientation)],
            reason: Reason::Input(InputReason::NotSolid),
        });
    }
    let mut shells = Vec::new();
    let mut volume = Sum::default();
    let mut reference = Vec3::zeros();
    let mut largest = 0.0;
    for &shell in entity.shells() {
        meter.tick()?;
        let moments =
            ShellMoments::first(m, body, shell.oriented_by(body.orientation), &mut meter)?;
        volume.add(moments.volume);
        if moments.volume.abs() > largest {
            largest = moments.volume.abs();
            reference = moments.reference;
        }
        shells.push(moments);
    }
    let volume = volume.value();
    if !(volume.is_finite() && volume > 0.0) {
        return Err(OpError::Degenerate {
            entities: vec![Shape::new(body.id, body.orientation)],
            reason: Reason::Input(InputReason::NotPositive {
                what: "the enclosed volume",
                value: volume,
            }),
        });
    }
    let mut first = [Sum::default(); 3];
    for shell in &shells {
        meter.tick()?;
        add_components(&mut first, shell.first.into());
        add_components(
            &mut first,
            (shell.volume * (shell.reference - reference)).into(),
        );
    }
    let centre = Vec3::from(first.map(Sum::value)) / volume;
    let centroid = Point3::from(reference + centre);
    let mut second = [Sum::default(); 6];
    let mut area = Sum::default();
    for shell in &shells {
        shell.add_second(
            m,
            body,
            shell.reference - reference - centre,
            &mut second,
            &mut meter,
        )?;
        area.add(face_area(m, &shell.faces, &mut meter)?);
    }
    Ok(MassProperties {
        volume,
        area: area.value(),
        centroid,
        inertia: inertia_tensor(second.map(Sum::value)),
    })
}

/// The surface properties of `body` at unit area density: area, centroid
/// and the inertia tensor about the centroid, of every face of any body —
/// a solid's boundary, a sheet's faces — integrated over each face's
/// region in its own (u, v) with the quadrature [`mass_properties`]
/// takes its area by, so on a solid the area is that one's. A face used
/// by two shells counts once per use, as there. The first moments are
/// taken about the centre of the body's vertices and the second about
/// the centroid, keeping the integration coordinates local to the body.
///
/// A query: it takes `&Model`, returns no body and records no
/// provenance.
///
/// Errors: [`OpError::InvalidInput`] when the body fails the checker
/// (debug builds, and release with the `paranoid` feature);
/// [`OpError::NotFound`] when the body or an entity it refers to does not
/// resolve; [`OpError::Degenerate`] with [`InputReason::NotPositive`] for
/// a body whose faces have no area.
///
/// ```
/// use arris_ops::measure::surface_properties;
/// use arris_ops::primitive_cylinder;
/// use arris_topo::Model;
/// use arris_math::{Axis, Point3};
/// use core::f64::consts::PI;
///
/// let mut m = Model::default();
/// let (body, _) = primitive_cylinder(&mut m, Axis::z_at(Point3::origin()), 2.0, 5.0, &arris_ops::Control::NONE).unwrap();
/// let p = surface_properties(&m, body, &arris_ops::Control::NONE).unwrap();
/// let area = 2.0 * PI * 2.0 * 5.0 + 2.0 * PI * 4.0;
/// assert!((p.area - area).abs() < 1e-12 * area);
/// assert!((p.centroid - Point3::new(0.0, 0.0, 2.5)).norm() < 1e-12);
/// ```
pub fn surface_properties(
    m: &Model,
    body: Body,
    control: &Control<'_>,
) -> Result<SurfaceProperties, OpError> {
    crate::verify_input(m, body)?;
    let mut meter = Meter::new(control);
    let entity = m.body(body.id)?;
    let faces = face_uses(m, body, entity)?;
    let reference = reference_point(m, body)?;
    properties_of(
        m,
        &faces,
        reference,
        Shape::new(body.id, body.orientation),
        &mut meter,
    )
}

/// The surface properties of one face at unit area density: its area,
/// centroid and the inertia tensor about the centroid, by the quadrature
/// [`surface_properties`] takes a body's by, so a body's figure is the sum
/// of its faces' to rounding — areas added, centroids weighted by area,
/// tensors carried to the body's centroid by
/// [`SurfaceProperties::inertia_about`] and added. The face's own region
/// in its (u, v) is integrated, trimmed by its loops; orientation does not
/// enter, so a reversed use of the face gives the same value to the bit.
/// The first moments are taken about the centre of the box of the face's
/// own vertices (the origin when it has none), the second about the
/// centroid, keeping the integration coordinates local to the face.
///
/// A query: it takes `&Model`, returns no body and records no provenance.
/// A face is not a body, so the checker is not run on it; what the query
/// resolves it verifies, as [`crate::query::face_frame`] does.
///
/// Errors: [`OpError::NotFound`] when the face, its surface, a loop's
/// curve or a vertex does not resolve; [`OpError::Degenerate`] with
/// [`InputReason::NotPositive`] naming the face for a face with no area;
/// [`OpError::Interrupted`] from the control's meter.
///
/// ```
/// use arris_ops::measure::face_surface_properties;
/// use arris_ops::primitive_box;
/// use arris_topo::Model;
/// use arris_math::Point3;
///
/// let mut m = Model::default();
/// let none = arris_ops::Control::NONE;
/// let (body, _) = primitive_box(&mut m, Point3::origin(), Point3::new(2.0, 3.0, 4.0), &none).unwrap();
/// // Every face of a box is a rectangle: its area is the product of its
/// // sides, its centroid the middle of them.
/// let mut total = 0.0;
/// for face in m.faces(body).unwrap() {
///     let p = face_surface_properties(&m, face, &none).unwrap();
///     total += p.area;
/// }
/// assert!((total - 52.0).abs() < 1e-12 * 52.0);
/// ```
pub fn face_surface_properties(
    m: &Model,
    face: Face,
    control: &Control<'_>,
) -> Result<SurfaceProperties, OpError> {
    let mut meter = Meter::new(control);
    let entity = m.face(face.id)?;
    let mut points = Vec::new();
    for coedge in entity.loops().iter().flat_map(|l| l.coedges()) {
        let edge = m.edge(coedge.edge_use().id)?;
        for v in [edge.start(), edge.end()] {
            points.push(m.vertex(v)?.point().coords.into());
        }
    }
    let reference = Aabb::of_points(&points).map_or_else(Vec3::zeros, |b| Vec3::from(b.center()));
    properties_of(
        m,
        &[(face.id, 1.0)],
        reference,
        Shape::new(face.id, face.orientation),
        &mut meter,
    )
}

/// The two passes of the surface properties over `faces`: the area and
/// first moments about `reference`, then the second moments about the
/// centroid. `named` is what a zero area is reported against.
fn properties_of(
    m: &Model,
    faces: &[(FaceId, f64)],
    reference: Vec3,
    named: Shape,
    meter: &mut Meter<'_>,
) -> Result<SurfaceProperties, OpError> {
    let first = integrate_surface(m, faces, reference, &SURFACE_FIRST, meter)?;
    let area = first[0];
    if !(area.is_finite() && area > 0.0) {
        return Err(OpError::Degenerate {
            entities: vec![named],
            reason: Reason::Input(InputReason::NotPositive {
                what: "the area",
                value: area,
            }),
        });
    }
    let centroid = Point3::from(reference + Vec3::new(first[1], first[2], first[3]) / area);
    let second = integrate_surface(m, faces, centroid.coords, &SURFACE_SECOND, meter)?;
    let inertia = inertia_tensor(second);
    Ok(SurfaceProperties {
        area,
        centroid,
        inertia,
    })
}

/// Diagonals of the physical tensor sum the two transverse squares. Its
/// off-diagonals are the negated cross moments.
fn inertia_tensor(second: [f64; 6]) -> Matrix3 {
    Matrix3::new(
        second[1] + second[2],
        -second[3],
        -second[5],
        -second[3],
        second[0] + second[2],
        -second[4],
        -second[5],
        -second[4],
        second[0] + second[1],
    )
}

/// `∬ f(P − offset) |∂P/∂u × ∂P/∂v| du dv` for each of `densities` over
/// every face. A surface integral, not a flux: no orientation enters it.
fn integrate_surface<const N: usize>(
    m: &Model,
    faces: &[(FaceId, f64)],
    offset: Vec3,
    densities: &[Density; N],
    meter: &mut Meter<'_>,
) -> Result<[f64; N], OpError> {
    let mut totals = [0.0; N];
    for &(id, _) in faces {
        meter.tick()?;
        let face = m.face(id)?;
        let surface = m.surface(face.surface())?;
        let grid = surface_grid(surface);
        for l in face.loops() {
            let pieces = m.loop_pieces(l)?;
            for (total, f) in totals.iter_mut().zip(densities) {
                *total += surface_loop_integral(
                    &pieces,
                    surface,
                    &grid,
                    m.precision().parametric_tolerance,
                    |p, n| f(p.coords - offset) * n.norm(),
                );
            }
        }
    }
    Ok(totals)
}

/// The centre of the body's vertex box for the surface query.
fn reference_point(m: &Model, body: Body) -> Result<Vec3, OpError> {
    let mut points = Vec::new();
    for v in m.vertices(body)? {
        points.push(m.vertex(v.id)?.point().coords.into());
    }
    Ok(Aabb::of_points(&points).map_or_else(Vec3::zeros, |b| Vec3::from(b.center())))
}

/// The body's face uses with their effective orientation, through the
/// shells as the checker's B2 row walks them: a face used by two shells
/// is integrated once per use.
fn face_uses(m: &Model, body: Body, entity: &BodyEntity) -> Result<Vec<(FaceId, f64)>, OpError> {
    let mut out = Vec::new();
    for shell_use in entity.shells() {
        let orientation = body.orientation.compose(shell_use.orientation);
        let shell = m.shell(shell_use.id)?;
        for face_use in shell.faces() {
            out.push((
                face_use.id,
                orientation.compose(face_use.orientation).sign(),
            ));
        }
    }
    Ok(out)
}

/// Neumaier summation retains small signed terms when the next term is
/// larger than the running sum, as it can be for moments of a cavity.
#[derive(Clone, Copy, Default)]
struct Sum {
    total: f64,
    residual: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.total + value;
        self.residual += if self.total.abs() >= value.abs() {
            (self.total - next) + value
        } else {
            (value - next) + self.total
        };
        self.total = next;
    }

    fn value(self) -> f64 {
        self.total + self.residual
    }
}

fn add_components<const N: usize>(totals: &mut [Sum; N], values: [f64; N]) {
    for (total, value) in totals.iter_mut().zip(values) {
        total.add(value);
    }
}

/// A shell's signed volume and first moments about its own vertex box.
/// The shell uses the same flux law when integrated alone or in a compound.
struct ShellMoments {
    faces: Vec<(FaceId, f64)>,
    reference: Vec3,
    reach: f64,
    prism: Option<prism::Caps>,
    volume: f64,
    first: Vec3,
}

impl ShellMoments {
    fn first(m: &Model, body: Body, shell: Shell, meter: &mut Meter<'_>) -> Result<Self, OpError> {
        let mut faces = Vec::new();
        let mut bounds: Option<Aabb> = None;
        for face in m.shell(shell.id)?.faces() {
            meter.tick()?;
            faces.push((
                face.id,
                face.oriented_by(shell.orientation).orientation.sign(),
            ));
            for coedge in m.face(face.id)?.loops().iter().flat_map(|l| l.coedges()) {
                meter.tick()?;
                let edge = m.edge(coedge.edge())?;
                for id in [edge.start(), edge.end()] {
                    let point = Aabb::of_point(m.vertex(id)?.point());
                    bounds = Some(bounds.map_or(point, |b| b.union(point)));
                }
            }
        }
        let reference = bounds.map_or_else(Vec3::zeros, |b| Vec3::from(b.center()));
        let reach = bounds.map_or(0.0, |b| b.diagonal());
        let prism = prism::Caps::find(m, &faces, reference, meter)?;
        let (volume, first) = if let Some(caps) = &prism {
            let [v, x, y, z] =
                integrate_faces(m, body, &caps.faces, &prism::FIRST, meter, |p, n| {
                    caps.local_flux(p.coords - reference, n)
                })?;
            (v, caps.frame.vec_to_world(Vec3::new(x, y, z)))
        } else {
            let [v, x, y, z] = integrate_faces(m, body, &faces, &FIRST, meter, |p, n| {
                (p.coords - reference, n)
            })?;
            (v, Vec3::new(x, y, z))
        };
        Ok(Self {
            faces,
            reference,
            reach,
            prism,
            volume,
            first,
        })
    }

    /// Integrate about the shell centroid when it is local. For a shell
    /// whose signed mass is too small to locate a local centroid, keep the
    /// vertex-box reference and carry its first moment explicitly.
    fn add_second(
        &self,
        m: &Model,
        body: Body,
        shell_to_body: Vec3,
        totals: &mut [Sum; 6],
        meter: &mut Meter<'_>,
    ) -> Result<(), OpError> {
        let candidate = self.first / self.volume;
        let centre = if candidate.norm() <= self.reach {
            candidate
        } else {
            Vec3::zeros()
        };
        let relative = |p: Point3| (p.coords - self.reference) - centre;
        let local = if let Some(caps) = &self.prism {
            let moments = integrate_faces(m, body, &caps.faces, &prism::SECOND, meter, |p, n| {
                caps.local_flux(relative(p), n)
            })?;
            let basis = Matrix3::from_columns(&[
                caps.frame.x().into_inner(),
                caps.frame.y().into_inner(),
                caps.frame.z().into_inner(),
            ]);
            let [xx, yy, zz, xy, yz, zx] = moments;
            let tensor = Matrix3::new(xx, xy, zx, xy, yy, yz, zx, yz, zz);
            moment_entries(basis * tensor * basis.transpose())
        } else {
            integrate_faces(m, body, &self.faces, &SECOND, meter, |p, n| {
                (relative(p), n)
            })?
        };

        // The parallel-axis transport in raw second moments. Form the
        // physical tensor after reduction, so a large axial displacement
        // never subtracts its square from its own squared length.
        let d = shell_to_body + centre;
        let first = self.first - self.volume * centre;
        let mixed = d * first.transpose();
        add_components(totals, local);
        add_components(totals, moment_entries(mixed + mixed.transpose()));
        add_components(totals, moment_entries(self.volume * (d * d.transpose())));
        Ok(())
    }
}

fn moment_entries(m: Matrix3) -> [f64; 6] {
    [
        m[(0, 0)],
        m[(1, 1)],
        m[(2, 2)],
        m[(0, 1)],
        m[(1, 2)],
        m[(2, 0)],
    ]
}

/// `∬ f du dv` for each of `integrands` over every face, summed with the
/// face use's sign: the flux of each field out of the body through
/// [`face_flux`], with the point and normal mapped to the integration frame.
///
/// Errors: [`OpError::NotFound`] naming a face whose face, surface or
/// loop does not resolve; [`OpError::InvalidInput`] with the checker's
/// report for a face whose loops cannot be integrated (L1, E1).
fn integrate_faces<const N: usize>(
    m: &Model,
    body: Body,
    faces: &[(FaceId, f64)],
    integrands: &[Integrand; N],
    meter: &mut Meter<'_>,
    frame: impl Fn(Point3, Vec3) -> (Vec3, Vec3),
) -> Result<[f64; N], OpError> {
    let mut totals = [Sum::default(); N];
    for &(id, sign) in faces {
        meter.tick()?;
        for (total, f) in totals.iter_mut().zip(integrands) {
            let flux = face_flux(m, id, |p, n| {
                let (p, n) = frame(p, n);
                f(p, n)
            })
            .map_err(|e| match e {
                FluxError::NotFound(e) => OpError::from(e),
                FluxError::Unintegrable { .. } => OpError::InvalidInput {
                    body,
                    report: Box::new(check(m, body, Level::Fast)),
                },
            })?;
            total.add(sign * flux);
        }
    }
    Ok(totals.map(Sum::value))
}

/// The total area of the faces: `∬ |∂P/∂u × ∂P/∂v| du dv` over each
/// one's region. A surface integral, not a flux, so no orientation
/// enters it.
fn face_area(m: &Model, faces: &[(FaceId, f64)], meter: &mut Meter<'_>) -> Result<f64, OpError> {
    let mut area = 0.0;
    for &(id, _) in faces {
        meter.tick()?;
        let face = m.face(id)?;
        let surface = m.surface(face.surface())?;
        let grid = surface_grid(surface);
        for l in face.loops() {
            let pieces = m.loop_pieces(l)?;
            area += surface_loop_integral(
                &pieces,
                surface,
                &grid,
                m.precision().parametric_tolerance,
                |_, n| n.norm(),
            );
        }
    }
    Ok(area)
}

#[cfg(test)]
mod tests {
    use arris_topo::entity::Face;
    use arris_topo::{AnyId, SurfaceId};

    use super::*;

    /// A face whose surface id was compacted away: `face_area` names the
    /// surface, not the face that holds it — the id that failed to
    /// resolve, itself.
    #[test]
    fn face_area_names_the_surface_when_it_does_not_resolve() {
        let mut m = Model::default();
        let gone = SurfaceId::new(0, 0);
        let f = m.raw().add_face(Face::new(gone, Vec::new(), 1e-7));
        match face_area(&m, &[(f, 1.0)], &mut Meter::default()).unwrap_err() {
            OpError::NotFound(id) => assert_eq!(id, AnyId::from(gone)),
            other => panic!("{other:?}"),
        }
    }

    /// A tilted cylinder far from the origin, less what lies above an
    /// oblique plane crossing every one of its rulings: `π r² t` exactly,
    /// `t` the axis's length below the plane. Its section is fitted on the
    /// cylinder side, so its faces close only to the fit; taken about the
    /// origin, 110 away, the volume was 1e-9 off (ADR-0024, the
    /// differential's case 172 of the fixed seed).
    #[test]
    fn a_body_far_from_the_origin_measures_to_its_closed_form() {
        use core::f64::consts::PI;

        use arris_math::Axis;

        use crate::{Control, common, primitive_box, primitive_cylinder};

        let mut m = Model::default();
        let base = Point3::new(100.0, -80.0, 60.0);
        let axis = Axis::new(base, Vec3::new(0.3, 0.2, 1.0)).unwrap();
        let (radius, t) = (1.0, 3.0);
        let (cylinder, _) = primitive_cylinder(&mut m, axis, radius, 6.0, &Control::NONE).unwrap();
        let top = base.z + t * axis.direction.z;
        let (slab, _) = primitive_box(
            &mut m,
            base - Vec3::new(10.0, 10.0, 10.0),
            Point3::new(base.x + 10.0, base.y + 10.0, top),
            &Control::NONE,
        )
        .unwrap();
        let (below, _) = common(&mut m, cylinder, slab, &Control::NONE).unwrap();
        let p = mass_properties(&m, below, &Control::NONE).unwrap();
        let volume = PI * radius * radius * t;
        assert!(
            (p.volume - volume).abs() < 1e-11 * volume,
            "{} vs {volume}: {:e} relative",
            p.volume,
            (p.volume - volume) / volume
        );
    }
}
