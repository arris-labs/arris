//! Splitting a face in its own (u, v) (ADR-0004): the arrangement of the
//! pieces of its loops and the section edges on it, walked into regions.
//! Each region is a piece of the face with a point strictly inside it,
//! which the boolean carries to 3D and classifies against the other body.
//! A face with one untouched loop already has its boundary in walking
//! order and takes its interior point from that loop.
//!
//! The arrangement is a planar subdivision: nodes at every vertex image
//! (a seam vertex has two), half-edges for every loop piece — one-sided,
//! since the face has no material on the loop's right — and two for every
//! section edge. At each node the half-edges leaving it are ordered by
//! the angle of their tangent in (u, v), ties within the model's angular
//! tolerance by the signed curvature, and a tie of both is
//! [`BooleanReason::TangentContact`], unless the two are one curve
//! entered twice, which is a kernel fault. A region is walked by taking, at the end
//! of each half-edge, the next half-edge clockwise from the direction
//! one came from; a cycle turning once counter-clockwise bounds a region
//! and one turning clockwise is a hole, assigned to the innermost
//! counter-clockwise cycle that winds around it.
//!
//! A half-edge's tangent and curvature at a node are its analytic 3D curve's,
//! carried into (u, v) through the surface's derivatives there: a fitted
//! pcurve is held to its curve in position, not in direction, and a
//! section fitted on a cylinder leaves the point where it touches the
//! face's rim about a tenth of a micro-radian off the rim's own
//! direction, more than the angular tolerance that decides the tie. Only
//! where the surface is singular, or the edge has no analytic 3D curve,
//! is the pcurve's own tangent read. A parabola or hyperbola from a
//! cone–plane intersection is an exact rational spline. On the cone,
//! project its endpoint to evaluate the chart derivatives there.
//! At a fitted crossing's tangent rim pave, the cylindrical
//! supports supply its tangent and curvature (ADR-0104). A torus or
//! transverse cylinder likewise supplies the order where a section ends
//! on a tangent ruling in the receiving cylinder's chart (ADR-0107,
//! ADR-0111). A circular image whose pave merges into a planar corner
//! can take the tangent of the trim it touches just past the pave
//! (ADR-0114).

use arris_math::real;
use core::f64::consts::{PI, TAU};
use std::collections::{BTreeMap, BTreeSet};

use arris_geom::region2::{Piece as Walk, Polygon2, Side, SideIndex, discretise, interior_point};
use arris_geom::{
    Curve, Curve2, CurveEval, CurveKind, GeomKind, NurbsCurve2, Surface, SurfaceKind,
};
use arris_math::roots::newton_in_interval;
use arris_math::{
    ISOLATED_TOUCH_RETRY_DIVISORS, Interval, Point2, Point3, Precision, RELATIVE_ROUNDING, Vec2,
    Vec3, is_negligible, wrap_angle,
};
use arris_topo::{Curve2Id, EdgeId, EntityId, FaceId, Model, Orientation, Shape};

use arris_check::domain::{band, bands, chord};

use crate::error::{BooleanReason, Fault, OpError, Reason, SplitFault};
use crate::rebuild::{ERef, PieceUse, SubEdge, VRef};

use super::pave::projected_origin_rounding;

/// Which endpoint derivatives to use for a section or boundary ray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DirectionSource {
    /// Use the analytic spatial curve if available.
    Spatial,
    /// The cone–plane intersector supplies an exact rational conic.
    ConePlaneConic,
    /// This pcurve carries a certified endpoint continuation.
    Written,
}

/// An edge that splits a face without being part of its loops, as that
/// face sees it: a section edge of one of its pairs, or a piece of an
/// edge of a coincident face lying inside it (its image).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct EdgeOnFace {
    /// The edge piece.
    pub edge: ERef,
    /// Its parameter range on its curve.
    pub range: Interval,
    /// The vertex at `range.lo()`.
    pub start: VRef,
    /// The vertex at `range.hi()`.
    pub end: VRef,
    /// Its pcurve on this face, already in the model.
    pub pcurve: Curve2Id,
    /// The other face of the pair, for an error.
    pub other: FaceId,
    /// For a section, its paired face. For an image on a coincident
    /// cylinder, the torus across the source edge, if there is one.
    pub ruling_support: Option<FaceId>,
    /// Where the directions in this chart come from.
    pub direction_source: DirectionSource,
}

/// A piece of an operand edge that the result holds as a piece of
/// another edge — a common block of a coincident pair — as one use of
/// it by a loop sees it: what replaces the use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Alias {
    /// The piece the result holds.
    pub edge: ERef,
    /// Its parameter range on its own curve.
    pub range: Interval,
    /// `true` when the replaced piece runs against it.
    pub reversed: bool,
    /// The vertex at `range.lo()`.
    pub start: VRef,
    /// The vertex at `range.hi()`.
    pub end: VRef,
    /// The pcurve of the held piece on this face, in this use's
    /// translate of the domain, same-parameter with `range`.
    pub pcurve: Curve2Id,
}

/// A region of the face's arrangement: a piece of the face.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FacePiece {
    /// The outer loop first, then the holes, each counter-clockwise about
    /// the surface's normal with the piece on its left.
    pub loops: Vec<Vec<PieceUse>>,
    /// A point strictly inside the piece, on the surface.
    pub interior: Point3,
    /// Its (u, v).
    pub uv: Point2,
    /// A section use on an outer loop also bounded by the cylinder seam.
    pub seam_section: Option<(Curve2Id, Orientation)>,
}

impl FacePiece {
    /// Candidate samples on the original surface, in this piece's own
    /// translate and clear of its pcurves. Rebuild the polygons only
    /// when selection needs another point.
    pub(super) fn retry_points(
        &self,
        m: &Model,
        face: FaceId,
        range_of: impl Fn(ERef) -> Option<Interval>,
    ) -> Result<impl Iterator<Item = Point3>, OpError> {
        let entity = m.face(face)?;
        let surface = m.surface(entity.surface())?;
        let tolerance = m.precision().parametric_tolerance;
        let chord = chord(m, entity, surface, tolerance);
        let rings = self
            .loops
            .iter()
            .map(|ring| {
                let walks = ring
                    .iter()
                    .map(|u| {
                        let range =
                            range_of(u.edge).ok_or(OpError::Internal(Fault::Invariant {
                                what: "a piece edge's range for resampling",
                            }))?;
                        Ok(Walk {
                            curve: m.curve2(u.pcurve)?,
                            range,
                            reversed: u.orientation.is_reversed(),
                        })
                    })
                    .collect::<Result<Vec<_>, OpError>>()?;
                Ok(discretise(&walks, chord))
            })
            .collect::<Result<Vec<_>, OpError>>()?;
        let (lo, hi) = rings
            .iter()
            .flat_map(|ring| ring.points())
            .fold((self.uv, self.uv), |(lo, hi), p| (lo.inf(p), hi.sup(p)));
        let span = hi - lo;
        let deviation = rings
            .iter()
            .map(Polygon2::chord_deviation)
            .fold(0.0, f64::max);
        let side = SideIndex::new(&rings);
        let uv = self.uv;
        // At each scale try +u, -u, +v, -v along this piece's chart.
        Ok(ISOLATED_TOUCH_RETRY_DIVISORS
            .into_iter()
            .flat_map(move |divisor| {
                let step = span / divisor;
                [
                    Vec2::new(step.x, 0.0),
                    Vec2::new(-step.x, 0.0),
                    Vec2::new(0.0, step.y),
                    Vec2::new(0.0, -step.y),
                ]
            })
            .filter_map(move |step| {
                let p = uv + step;
                (p != uv && side.side(p, deviation + band(surface, p, tolerance)) == Side::Inside)
                    .then(|| surface.point(p.x, p.y))
            }))
    }
}

/// A face split into its pieces.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct SplitFace {
    /// `true` when nothing on the face changed — no section edge, no
    /// touched edge — so its one piece is the face itself.
    pub untouched: bool,
    /// The pieces, in the order the walk found them.
    pub pieces: Vec<FacePiece>,
}

/// A node of the arrangement: one image of a vertex in (u, v).
struct Node {
    uv: Point2,
}

/// A direction leaving a node: the tangent's angle in `[0, 2π)` and the
/// signed curvature in the direction of travel.
#[derive(Clone, Copy)]
struct Dir {
    angle: f64,
    curvature: f64,
}

/// A half-edge of the arrangement.
struct Half {
    from: usize,
    to: usize,
    pcurve: Curve2Id,
    range: Interval,
    reversed: bool,
    edge: ERef,
    orientation: Orientation,
    /// The other side, for a section edge; a loop piece has none.
    twin: Option<usize>,
    ruling_support: Option<FaceId>,
    /// The trim paired with this rim in a two-edge cap loop below L4
    /// clearance or with an open chart junction.
    unresolved_tangent_trim: Option<usize>,
    /// Leaving `from`.
    start: Dir,
    /// Leaving `to` backwards along this half-edge.
    back: Dir,
    /// What an error names for this half-edge.
    named: Shape,
}

/// An entry of a node's angular order: a half-edge leaving the node, or
/// the direction a one-sided half-edge arrives from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Out(usize),
    Stub(usize),
}

/// The direction a pcurve leaves `t` in when walked along (`reversed`
/// false) or against its parameter, `None` where the tangent vanishes.
fn leaving(c: &Curve2, t: f64, reversed: bool) -> Option<Dir> {
    let e = c.eval(t);
    direction(e.d1, e.d2, reversed)
}

/// The direction of a (u, v) path with first and second derivatives `d1`
/// and `d2`, walked along its parameter or against it, `None` where the
/// tangent vanishes.
fn direction(d1: Vec2, d2: Vec2, reversed: bool) -> Option<Dir> {
    let d1 = if reversed { -d1 } else { d1 };
    let speed = d1.norm();
    if !(speed.is_finite() && speed > 0.0) {
        return None;
    }
    let curvature = (d1.x * d2.y - d1.y * d2.x) / (speed * speed * speed);
    curvature.is_finite().then(|| Dir {
        angle: wrap_angle(real::atan2(d1.y, d1.x)),
        curvature,
    })
}

/// The direction a 3D curve with derivatives `c` leaves `uv` in on
/// `surface`, walked along its parameter or against it: its (u, v)
/// derivatives are the solutions of `C' = S_u u' + S_v v'` and
/// `C'' = S_uu u'² + 2 S_uv u'v' + S_vv v'² + S_u u'' + S_v v''` in the
/// surface's tangent plane, by the first fundamental form. `None` where
/// that form is singular to rounding at the surface's own scale — a pole,
/// where `cos(π/2)` leaves `S_u` at `6e-17` and not `0`, an apex — or the
/// tangent vanishes.
fn leaving_through(surface: &Surface, uv: Point2, c: &CurveEval, reversed: bool) -> Option<Dir> {
    let s = surface.eval(uv.x, uv.y);
    let (e, f, g) = (s.du.dot(&s.du), s.du.dot(&s.dv), s.dv.dot(&s.dv));
    let det = e * g - f * f;
    let scale = e.max(g);
    if !det.is_finite() || is_negligible(det, scale * scale) {
        return None;
    }
    let solve = |w: Vec3| {
        let (a, b) = (w.dot(&s.du), w.dot(&s.dv));
        Vec2::new((g * a - f * b) / det, (e * b - f * a) / det)
    };
    let d1 = solve(c.d1);
    let d2 =
        solve(c.d2 - s.duu * (d1.x * d1.x) - s.duv * (2.0 * d1.x * d1.y) - s.dvv * (d1.y * d1.y));
    direction(d1, d2, reversed)
}

/// The turn from direction `from` to direction `to`, in `[−π, π)`.
fn turn(from: f64, to: f64) -> f64 {
    (to - from + PI).rem_euclid(TAU) - PI
}

/// How far the tangent of the walk `w` rotates from its start to its
/// end, by the sum of the turns between consecutive samples at the
/// walk's own segment count for `chord` — never fewer than the conic
/// minimum, so no two samples are half a turn apart.
fn rotation(w: &Walk<'_>, chord: f64) -> Option<f64> {
    let n = w.segment_count(chord).max(1);
    let mut total = 0.0;
    let mut previous: Option<f64> = None;
    for i in 0..=n {
        let s = i as f64 / n as f64;
        let s = if w.reversed { 1.0 - s } else { s };
        let dir = leaving(w.curve, w.range.lerp(s), w.reversed)?;
        if let Some(p) = previous {
            total += turn(p, dir.angle);
        }
        previous = Some(dir.angle);
    }
    Some(total)
}

/// The arrangement of one face.
struct Arrangement<'m> {
    m: &'m Model,
    face: FaceId,
    surface: &'m Surface,
    /// The 3D curve of each section edge, by its index.
    section_curves: &'m [&'m Curve],
    chord: f64,
    angular: f64,
    /// The smallest distance the model distinguishes: two curves closer
    /// than this at their middles are one.
    distinct: f64,
    nodes: Vec<Node>,
    halves: Vec<Half>,
    /// The nodes standing for each vertex.
    images: BTreeMap<VRef, Vec<usize>>,
    /// Per node, its entries in counter-clockwise angular order.
    order: Vec<Vec<Entry>>,
}

impl<'m> Arrangement<'m> {
    fn fault(&self, fault: SplitFault) -> OpError {
        OpError::Internal(Fault::Split(fault))
    }

    /// The 3D curve `edge` lies on, where one is at hand: an
    /// operand edge's own — none for a degenerate edge — or a section
    /// edge's.
    fn curve_of(&self, edge: ERef) -> Result<Option<&'m Curve>, OpError> {
        Ok(match edge {
            ERef::Sub { edge, .. } => match self.m.edge(edge)?.curve() {
                Some((curve, _)) => Some(self.m.curve(curve)?),
                None => None,
            },
            ERef::Section(k) => self.section_curves.get(k).copied(),
        })
    }

    /// The direction `edge`, over `pcurve`, leaves `t` in. Carry the
    /// analytic 3D derivatives through the surface where available,
    /// except at a certified endpoint continuation. At a singular
    /// projection or a spline fit, read the pcurve's own derivatives.
    fn dir(
        &self,
        edge: ERef,
        pcurve: Curve2Id,
        t: f64,
        reversed: bool,
        source: DirectionSource,
    ) -> Result<Dir, OpError> {
        let c = self.m.curve2(pcurve)?;
        let exact = match (source, self.curve_of(edge)?) {
            (DirectionSource::Spatial, Some(Curve::Nurbs(_)))
            | (DirectionSource::Written, _)
            | (_, None) => None,
            (DirectionSource::Spatial, Some(curve)) => {
                leaving_through(self.surface, c.point(t), &curve.eval(t), reversed)
            }
            (DirectionSource::ConePlaneConic, Some(curve)) => {
                // The fitted pcurve's position can move the tangent
                // plane away from the point at which the conic is exact.
                let eval = curve.eval(t);
                self.surface
                    .project(eval.point)
                    .ok()
                    .and_then(|projection| {
                        leaving_through(self.surface, projection.uv, &eval, reversed)
                    })
            }
        };
        exact
            .or_else(|| leaving(c, t, reversed))
            .ok_or_else(|| self.fault(SplitFault::Turn { face: self.face }))
    }

    /// The (u, v) of `pcurve` at `t`.
    fn uv(&self, pcurve: Curve2Id, t: f64) -> Result<Point2, OpError> {
        Ok(self.m.curve2(pcurve)?.point(t))
    }

    /// A new node, an image of `vertex`.
    fn node(&mut self, uv: Point2, vertex: VRef) -> usize {
        self.nodes.push(Node { uv });
        let k = self.nodes.len() - 1;
        self.images.entry(vertex).or_default().push(k);
        k
    }

    /// The image of `vertex` nearest `uv` — a seam vertex has two, a
    /// period apart — or a new node when the face has none.
    fn image_near(&mut self, vertex: VRef, uv: Point2) -> usize {
        let nearest = self.images.get(&vertex).and_then(|list| {
            list.iter().copied().min_by(|&a, &b| {
                let da = (self.nodes[a].uv - uv).norm();
                let db = (self.nodes[b].uv - uv).norm();
                da.total_cmp(&db).then(a.cmp(&b))
            })
        });
        match nearest {
            Some(k) => k,
            None => self.node(uv, vertex),
        }
    }

    /// A half-edge from `from` to `to` over `pcurve` on `range`.
    #[allow(clippy::too_many_arguments)]
    fn half(
        &mut self,
        from: usize,
        to: usize,
        pcurve: Curve2Id,
        range: Interval,
        reversed: bool,
        edge: ERef,
        orientation: Orientation,
        named: Shape,
        source: DirectionSource,
    ) -> Result<usize, OpError> {
        let (t0, t1) = if reversed {
            (range.hi(), range.lo())
        } else {
            (range.lo(), range.hi())
        };
        let start = self.dir(edge, pcurve, t0, reversed, source)?;
        let back = self.dir(edge, pcurve, t1, !reversed, source)?;
        self.halves.push(Half {
            from,
            to,
            pcurve,
            range,
            reversed,
            edge,
            orientation,
            twin: None,
            ruling_support: None,
            unresolved_tangent_trim: None,
            start,
            back,
            named,
        });
        Ok(self.halves.len() - 1)
    }

    /// The loops of the face as one-sided half-edges, each coedge cut at
    /// its paves, a piece with an alias replaced by the piece it stands
    /// for; consecutive pieces share a node by construction.
    fn loops(
        &mut self,
        sub_edges: &BTreeMap<EdgeId, Vec<SubEdge>>,
        alias: &BTreeMap<(ERef, Curve2Id), Alias>,
    ) -> Result<(), OpError> {
        let face = self.m.face(self.face)?.clone();
        for l in face.loops() {
            let mut steps: Vec<(VRef, Curve2Id, Interval, bool, ERef, Orientation, Shape)> =
                Vec::new();
            for c in l.coedges() {
                let subs = sub_edges
                    .get(&c.edge())
                    .ok_or(OpError::Internal(Fault::Invariant {
                        what: "an edge's sub-edges",
                    }))?;
                let named = Shape::new(c.edge(), Orientation::Forward);
                let reversed = c.orientation().is_reversed();
                let indices: Vec<usize> = if reversed {
                    (0..subs.len()).rev().collect()
                } else {
                    (0..subs.len()).collect()
                };
                for i in indices {
                    let s = &subs[i];
                    let e = ERef::Sub {
                        edge: c.edge(),
                        index: i,
                    };
                    let step = match alias.get(&(e, c.pcurve())) {
                        None => (
                            if reversed { s.end } else { s.start },
                            c.pcurve(),
                            s.range,
                            reversed,
                            e,
                            c.orientation(),
                            named,
                        ),
                        Some(al) => {
                            let against = reversed != al.reversed;
                            (
                                if against { al.end } else { al.start },
                                al.pcurve,
                                al.range,
                                against,
                                al.edge,
                                if against {
                                    Orientation::Reversed
                                } else {
                                    Orientation::Forward
                                },
                                named,
                            )
                        }
                    };
                    steps.push(step);
                }
            }
            let n = steps.len();
            if n == 0 {
                continue;
            }
            let mut nodes = Vec::with_capacity(n);
            for &(vertex, pcurve, range, reversed, _, _, _) in &steps {
                let t = if reversed { range.hi() } else { range.lo() };
                let uv = self.uv(pcurve, t)?;
                nodes.push(self.node(uv, vertex));
            }
            for (k, &(_, pcurve, range, reversed, edge, orientation, named)) in
                steps.iter().enumerate()
            {
                let from = nodes[k];
                let to = nodes[(k + 1) % n];
                self.half(
                    from,
                    to,
                    pcurve,
                    range,
                    reversed,
                    edge,
                    orientation,
                    named,
                    DirectionSource::Spatial,
                )?;
            }
        }
        Ok(())
    }

    /// The section edges and images as pairs of half-edges, their ends
    /// at the vertex images nearest the pcurve's ends, or at new interior
    /// nodes.
    fn sections(&mut self, sections: &[EdgeOnFace]) -> Result<(), OpError> {
        for s in sections {
            let uv_start = self.uv(s.pcurve, s.range.lo())?;
            let uv_end = self.uv(s.pcurve, s.range.hi())?;
            let start = self.image_near(s.start, uv_start);
            let end = self.image_near(s.end, uv_end);
            let named = Shape::new(s.other, Orientation::Forward);
            let edge = s.edge;
            let along = self.half(
                start,
                end,
                s.pcurve,
                s.range,
                false,
                edge,
                Orientation::Forward,
                named,
                s.direction_source,
            )?;
            let against = self.half(
                end,
                start,
                s.pcurve,
                s.range,
                true,
                edge,
                Orientation::Reversed,
                named,
                s.direction_source,
            )?;
            self.halves[along].twin = Some(against);
            self.halves[against].twin = Some(along);
            self.halves[along].ruling_support = s.ruling_support;
            self.halves[against].ruling_support = s.ruling_support;
        }
        Ok(())
    }

    /// The direction of an entry.
    fn entry_dir(&self, e: Entry) -> Dir {
        match e {
            Entry::Out(h) => self.halves[h].start,
            Entry::Stub(h) => self.halves[h].back,
        }
    }

    fn entry_shape(&self, e: Entry) -> Shape {
        match e {
            Entry::Out(h) | Entry::Stub(h) => self.halves[h].named,
        }
    }

    /// At a convex planar corner, a circle crossing one trim can share
    /// the corner's node while having a resolved tangent point a short
    /// way along the other trim. Its tangent at the original pave can
    /// point outside the corner. The tangent to the touched line and
    /// the circle's bend give the order for the merged incidence.
    fn tangent_corner(&mut self, node: usize, entries: &[Entry]) -> Result<(), OpError> {
        let Surface::Plane { frame: plane } = self.surface else {
            return Ok(());
        };
        let [first, second, Entry::Out(arc)] = *entries else {
            return Ok(());
        };
        let (out_index, back_index) = match (first, second) {
            (Entry::Out(out), Entry::Stub(back)) | (Entry::Stub(back), Entry::Out(out)) => {
                (out, back)
            }
            _ => return Ok(()),
        };
        let (out, back, image) = (
            &self.halves[out_index],
            &self.halves[back_index],
            &self.halves[arc],
        );
        let (Some(twin), ERef::Sub { edge, .. }, EntityId::Face(source)) =
            (image.twin, image.edge, image.named.id)
        else {
            return Ok(());
        };
        let wedge = turn(out.start.angle, back.back.angle);
        if out.twin.is_some()
            || wedge <= self.angular
            || PI - wedge <= self.angular
            || !matches!(
                self.m.surface(self.m.face(source)?.surface())?,
                Surface::Plane { .. }
            )
        {
            return Ok(());
        }
        let (
            Some(
                curve @ Curve::Circle {
                    frame: circle,
                    radius,
                },
            ),
            Curve2::Circle {
                frame,
                radius: chart_radius,
            },
        ) = (self.curve_of(image.edge)?, self.m.curve2(image.pcurve)?)
        else {
            return Ok(());
        };
        let (EntityId::Edge(out_edge), EntityId::Edge(back_edge)) = (out.named.id, back.named.id)
        else {
            return Ok(());
        };
        let (
            Some(Curve::Line {
                origin: out_origin,
                direction: out_axis,
            }),
            Some(Curve::Line {
                origin: back_origin,
                direction: back_axis,
            }),
        ) = (self.curve_of(out.edge)?, self.curve_of(back.edge)?)
        else {
            return Ok(());
        };
        let normal = plane.z().into_inner();
        let centre = circle.origin();
        let relative = centre - plane.origin();
        let roundoff = RELATIVE_ROUNDING * normal.abs().dot(&relative.abs())
            + projected_origin_rounding(normal, centre, plane.origin());
        if !is_negligible(normal.cross(&circle.z()).norm(), 1.0)
            || normal.dot(&relative).abs() > roundoff
            || !is_negligible(normal.dot(out_axis), 1.0)
            || !is_negligible(normal.dot(back_axis), 1.0)
        {
            return Ok(());
        }

        let endpoint = |half: &Half, reversed| {
            if reversed {
                half.range.hi()
            } else {
                half.range.lo()
            }
        };
        let pave = endpoint(image, image.reversed);
        let uv = self.uv(image.pcurve, pave)?;
        let tolerance = self
            .m
            .edge(edge)?
            .tolerance()
            .max(self.m.edge(out_edge)?.tolerance())
            .max(self.m.edge(back_edge)?.tolerance());
        if (uv - self.nodes[node].uv).norm() > tolerance {
            return Ok(());
        }
        let line_distance = |(origin, axis): (Point3, Vec3), point: Point3| {
            let across = normal.cross(&axis);
            let delta = point - origin;
            let rounding = RELATIVE_ROUNDING * (across.abs().dot(&delta.abs()) + radius)
                + projected_origin_rounding(across, point, origin);
            (across.dot(&delta).abs(), rounding)
        };
        let out_line = (*out_origin, out_axis.into_inner());
        let back_line = (*back_origin, back_axis.into_inner());
        let bend = image.start.curvature;
        let sweep = image.range.length();
        let sweep_rounding = RELATIVE_ROUNDING * TAU;
        let mut ordered = None;
        // The trim's interior is to the left of its outgoing ray and
        // to the right of its incoming stub.
        for (trim_index, tangent, crossed, dir, reversed, inward_turn) in [
            (out_index, out_line, back_line, out.start, out.reversed, 1.0),
            (
                back_index,
                back_line,
                out_line,
                back.back,
                !back.reversed,
                -1.0,
            ),
        ] {
            let trim = &self.halves[trim_index];
            let Curve2::Line {
                direction: written, ..
            } = self.m.curve2(trim.pcurve)?
            else {
                continue;
            };
            let offset = turn(dir.angle, image.start.angle);
            if bend * inward_turn <= 0.0
                || offset * inward_turn >= -self.angular
                || offset.abs() >= PI * 0.5
                || offset.abs() > sweep + sweep_rounding
            {
                continue;
            }
            // The tangent must touch this written trim, ahead of the
            // corner, and the original pave must lie on the other trim.
            // A pave at the tangency can end both the arc and the trim.
            // The angle and reach tests include those endpoints to
            // account for rounding in the written chart.
            let forward = if reversed {
                -written.into_inner()
            } else {
                written.into_inner()
            };
            let trim_start = self.uv(trim.pcurve, endpoint(trim, reversed))?;
            let reach = (frame.origin() - trim_start).dot(&forward);
            let reach_rounding = RELATIVE_ROUNDING
                * (frame.origin().coords.norm()
                    + trim_start.coords.norm()
                    + trim.range.length()
                    + chart_radius);
            if reach <= 0.0 || reach > trim.range.length() + reach_rounding {
                continue;
            }
            let (distance, rounding) = line_distance(tangent, centre);
            let (crossing, crossing_rounding) = line_distance(crossed, curve.point(pave));
            if (distance - radius).abs() > rounding || crossing > crossing_rounding {
                continue;
            }
            let dir = Dir {
                angle: dir.angle,
                curvature: bend,
            };
            let (trim_end, rim) = if trim.from == node {
                (trim.to, twin)
            } else {
                (trim.from, arc)
            };
            let meets_at_tangent = image.to == trim_end
                && (reach - trim.range.length()).abs() <= reach_rounding
                && (offset.abs() - sweep).abs() <= sweep_rounding;
            let unresolved = meets_at_tangent && {
                let [u, v] = bands(
                    self.surface,
                    trim_start,
                    self.m.precision().parametric_tolerance,
                );
                // L2 reads the two pcurve endpoints, even though they
                // use the same topological vertex.
                let gap = uv - trim_start;
                let open_junction = gap.x.abs() > u || gap.y.abs() > v;

                // A sweep of s from the tangent stays within r*s²/2
                // of the line. Up to a quarter turn it is a convex
                // graph along the line and lies within the triangle
                // bounded by the tangent, the chord and the end gap.
                // The perimeter is at least twice the longitudinal
                // span, so L4's mean width is at most half the sag.
                let across = Vec2::new(-forward.y, forward.x);
                let chart_gap =
                    (across.dot(&(frame.origin() - trim_start)).abs() - chart_radius).abs();
                let extent = sweep + sweep_rounding;
                let divisor = if extent <= PI * 0.5 { 4.0 } else { 2.0 };
                let max_width =
                    chart_radius * extent * extent / divisor + chart_gap + reach_rounding;
                open_junction || max_width <= u.min(v)
            };
            ordered = Some((dir, unresolved.then_some((rim, trim_index))));
            break;
        }
        if let Some((dir, unresolved)) = ordered {
            self.halves[arc].start = dir;
            self.halves[twin].back = dir;
            if let Some((rim, trim_index)) = unresolved {
                self.halves[rim].unresolved_tangent_trim = Some(trim_index);
            }
        }
        Ok(())
    }

    /// A circular rim is a constant-v line in the cylinder chart.
    /// When the other cylinder is exactly tangent to the rim plane,
    /// its axis lies on the side the crossing bends toward. At the
    /// ruling the spatial normal is ±the receiving axis. Implicitly
    /// differentiating half the squared distance to the other axis
    /// gives v' = 0 and |v''| = |S_u × axis|² / radius, with u as
    /// parameter. A resolved bend orders the two rays against the rim.
    fn rim_bend(&self, uv: Point2, other: FaceId) -> Result<Option<f64>, OpError> {
        let (face, other) = (self.m.face(self.face)?, self.m.face(other)?);
        let (
            Surface::Cylinder {
                frame,
                radius: rim_radius,
            },
            Surface::Cylinder {
                frame: tool,
                radius: tool_radius,
            },
        ) = (self.surface, self.m.surface(other.surface())?)
        else {
            return Ok(None);
        };
        let axis = frame.z().into_inner();
        let offset = tool.origin() - frame.origin();
        let distance = axis.dot(&offset) - uv.y;
        let scale = axis.abs().dot(&offset.abs()) + uv.y.abs() + tool_radius;
        let rounding = RELATIVE_ROUNDING * scale
            + projected_origin_rounding(axis, frame.origin(), tool.origin());
        let tool_axis = tool.z().into_inner();
        if !is_negligible(axis.dot(&tool_axis), 1.0)
            || !rounding.is_finite()
            || (distance.abs() - tool_radius).abs() > rounding
        {
            return Ok(None);
        }
        let s = self.surface.eval(uv.x, uv.y);
        let across = axis.cross(&tool_axis);
        let lateral = across.dot(&offset);
        // -S_uu points from the rim centre to the written rim point.
        let ruling_gap = across.dot(&(-s.duu)) - lateral;
        // The ruling must cut the rim circle in two distinct points.
        // At either one, |S_u × axis|² is the squared half-chord.
        let reach = rim_radius - lateral.abs();
        let rounding = RELATIVE_ROUNDING * (across.abs().dot(&offset.abs()) + rim_radius)
            + projected_origin_rounding(across, frame.origin(), tool.origin());
        if !rounding.is_finite()
            || reach <= rounding
            || ruling_gap.abs() > face.tolerance().max(other.tolerance())
        {
            return Ok(None);
        }
        let half_chord_squared = reach * (rim_radius + lateral.abs());
        Ok(Some(half_chord_squared.copysign(distance) / tool_radius))
    }

    /// Replace the directions at an interior pave of one circular rim
    /// where exactly one fitted section continues through the node.
    /// The loop pieces precede the section halves in `entries`.
    /// Keep the pcurve's sense of traversal and update both twins' views
    /// of each ray. Unresolved bends keep the ordinary angular order.
    fn tangent_rim(&mut self, node: usize, entries: &[Entry]) -> Result<(), OpError> {
        let [rim_a, rim_b, Entry::Out(a), Entry::Out(b)] = *entries else {
            return Ok(());
        };
        let (out, back) = match (rim_a, rim_b) {
            (Entry::Out(out), Entry::Stub(back)) | (Entry::Stub(back), Entry::Out(out)) => {
                (out, back)
            }
            _ => return Ok(()),
        };
        let (out, back) = (&self.halves[out], &self.halves[back]);
        let (first, second) = (&self.halves[a], &self.halves[b]);
        let (ERef::Sub { edge, .. }, ERef::Sub { edge: previous, .. }) = (out.edge, back.edge)
        else {
            return Ok(());
        };
        let (ERef::Section(i), ERef::Section(j)) = (first.edge, second.edge) else {
            return Ok(());
        };
        let (Some(twin_a), Some(twin_b), EntityId::Face(other)) =
            (first.twin, second.twin, first.named.id)
        else {
            return Ok(());
        };
        let (along, against) = if first.reversed {
            (second, first)
        } else {
            (first, second)
        };
        if edge != previous
            || out.pcurve != back.pcurve
            || first.named != second.named
            || along.reversed == against.reversed
            || along.range.lo() != against.range.hi()
            || i == j
            || !matches!((self.section_curves.get(i), self.section_curves.get(j)),
                (Some(x @ Curve::Nurbs(_)), Some(y)) if core::ptr::eq(*x, *y))
            || !matches!(self.curve_of(out.edge)?, Some(Curve::Circle { .. }))
            || !matches!(self.m.curve2(out.pcurve)?, Curve2::Line { direction, .. }
                if is_negligible(direction.y, 1.0))
        {
            return Ok(());
        }
        let a_positive = real::cos(first.start.angle) > 0.0;
        let b_positive = real::cos(second.start.angle) > 0.0;
        if a_positive == b_positive {
            return Ok(());
        }
        let Some(bend) = self.rim_bend(self.nodes[node].uv, other)? else {
            return Ok(());
        };
        if !bend.is_finite() || bend * real::cos(out.start.angle) <= 0.0 {
            return Ok(());
        }
        for (ray, twin, positive) in [(a, twin_a, a_positive), (b, twin_b, b_positive)] {
            let dir = if positive {
                Dir {
                    angle: 0.0,
                    curvature: bend,
                }
            } else {
                Dir {
                    angle: PI,
                    curvature: -bend,
                }
            };
            self.halves[ray].start = dir;
            self.halves[twin].back = dir;
        }
        Ok(())
    }

    /// The section's second derivative of u with respect to v at a
    /// ruling tangent to a transverse cylinder. The common normal of
    /// the ruling and the other axis gives their signed distance. At
    /// their closest point, differentiating half the squared distance
    /// to the other axis gives u' = 0 and u'' = -|P S_v|² / (q · S_u),
    /// where P projects across that axis and q is the radial offset.
    fn cylinder_ruling_bend(&self, uv: Point2, support: &Surface, tolerance: f64) -> Option<f64> {
        let (
            Surface::Cylinder { frame, radius },
            Surface::Cylinder {
                frame: transverse,
                radius: transverse_radius,
            },
        ) = (self.surface, support)
        else {
            return None;
        };
        let axis = frame.z().into_inner();
        let transverse_axis = transverse.z().into_inner();
        if !is_negligible(axis.dot(&transverse_axis), 1.0) {
            return None;
        }

        let across = axis.cross(&transverse_axis);
        let normal = across / across.norm();
        let projected_axis = transverse_axis.cross(&across);
        let speed_squared = projected_axis.norm_squared();
        let offset = frame.origin() - transverse.origin();
        let s = self.surface.eval(uv.x, uv.y);
        let radial = -s.duu;
        let distance = normal.dot(&offset) + normal.dot(&radial);
        let rounding = RELATIVE_ROUNDING
            * (normal.abs().dot(&offset.abs()) + radius + transverse_radius)
            + projected_origin_rounding(normal, frame.origin(), transverse.origin());
        if !rounding.is_finite()
            || distance.abs() <= rounding
            || (distance.abs() - transverse_radius).abs() > rounding
        {
            return None;
        }

        // The ruling's exact contact must account for the written pave.
        let along =
            projected_axis.dot(&offset) + projected_axis.dot(&radial) + uv.y * speed_squared;
        let du = normal.dot(&s.du);
        if !along.is_finite()
            || along.abs() > tolerance * speed_squared
            || is_negligible(du, *radius)
        {
            return None;
        }
        let bend = -speed_squared / transverse_radius.copysign(distance) / du;
        bend.is_finite().then_some(bend)
    }

    /// The section's second derivative of u with respect to v at a
    /// cylinder ruling in a plane tangent to the torus along a circle.
    /// Both supports certify the contact to coordinate rounding. The
    /// written pave must also be near one of the two circle intersections
    /// at the incident faces' positional tolerance.
    fn torus_ruling_bend(&self, uv: Point2, support: &Surface, tolerance: f64) -> Option<f64> {
        let (
            Surface::Cylinder { frame, radius },
            Surface::Torus {
                frame: torus,
                major_radius,
                minor_radius,
            },
        ) = (self.surface, support)
        else {
            return None;
        };
        let axis = frame.z().into_inner();
        let normal = torus.z().into_inner();
        let (sin, cos) = real::sin_cos(uv.x);
        let radial = frame.x().into_inner() * cos + frame.y().into_inner() * sin;
        if !is_negligible(normal.dot(&axis), 1.0) || !is_negligible(normal.dot(&radial), 1.0) {
            return None;
        }

        let offset = frame.origin() - torus.origin();
        let rounding = |direction: Vec3, length: f64| {
            RELATIVE_ROUNDING * (direction.abs().dot(&offset.abs()) + length)
                + projected_origin_rounding(direction, frame.origin(), torus.origin())
        };
        let height = normal.dot(&offset) + uv.y * normal.dot(&axis) + radius * normal.dot(&radial);
        let height_rounding = rounding(
            normal,
            uv.y.abs() * normal.abs().dot(&axis.abs())
                + radius * normal.abs().dot(&radial.abs())
                + minor_radius,
        );
        if !height_rounding.is_finite() || (height.abs() - minor_radius).abs() > height_rounding {
            return None;
        }
        let lateral = (radial.dot(&offset) + radius).abs();
        let reach = major_radius - lateral;
        let reach_rounding = rounding(radial, radius + major_radius);
        if !reach_rounding.is_finite() || reach <= reach_rounding {
            return None;
        }
        let half_chord = (reach * (major_radius + lateral)).sqrt();
        let along = axis.dot(&offset) + uv.y;
        if half_chord <= tolerance || (along.abs() - half_chord).abs() > tolerance {
            return None;
        }

        // At the contact circle, the torus height has radial second
        // derivative -sign(height) / minor_radius. Along the ruling
        // the radial derivative is the half-chord divided by the
        // major radius. The cylinder height changes by normal · S_u
        // per unit u and is constant along the ruling.
        let du = normal.dot(&axis.cross(&radial)) * radius;
        let radial_speed = half_chord / major_radius;
        let bend = -(radial_speed * radial_speed).copysign(height) / minor_radius / du;
        bend.is_finite().then_some(bend)
    }

    /// Supply the direction of a fitted section at an interior pave of
    /// one cylinder ruling. The incoming and outgoing loop pieces must
    /// use the same line in this chart, even when the seam has two uses
    /// on the surface.
    fn tangent_ruling(&mut self, node: usize, entries: &[Entry]) -> Result<(), OpError> {
        let [boundary_a, boundary_b, Entry::Out(ray)] = *entries else {
            return Ok(());
        };
        let (out, back) = match (boundary_a, boundary_b) {
            (Entry::Out(out), Entry::Stub(back)) | (Entry::Stub(back), Entry::Out(out)) => {
                (&self.halves[out], &self.halves[back])
            }
            _ => return Ok(()),
        };
        let section = &self.halves[ray];
        let (Some(twin), Some(other)) = (section.twin, section.ruling_support) else {
            return Ok(());
        };
        let EntityId::Edge(boundary) = out.named.id else {
            return Ok(());
        };
        let Some((curve, _)) = self.m.edge(boundary)?.curve() else {
            return Ok(());
        };
        if out.named != back.named || !matches!(self.m.curve(curve)?, Curve::Line { .. }) {
            return Ok(());
        }
        let (
            Curve2::Line {
                origin: a,
                direction: da,
            },
            Curve2::Line {
                origin: b,
                direction: db,
            },
        ) = (self.m.curve2(out.pcurve)?, self.m.curve2(back.pcurve)?)
        else {
            return Ok(());
        };
        // A common block can replace one piece of the written ruling.
        // Both traces must still be the same constant-u line in this chart.
        if !is_negligible(da.x, 1.0)
            || !is_negligible(db.x, 1.0)
            || !is_negligible(a.x - b.x, a.x.abs().max(b.x.abs()).max(TAU))
        {
            return Ok(());
        }
        let other = self.m.face(other)?;
        let support = self.m.surface(other.surface())?;
        let tolerance = self.m.face(self.face)?.tolerance().max(other.tolerance());
        let uv = self.nodes[node].uv;
        let bend = if matches!(section.edge, ERef::Section(_))
            && matches!(support, Surface::Cylinder { .. })
        {
            self.cylinder_ruling_bend(uv, support, tolerance)
        } else {
            self.torus_ruling_bend(uv, support, tolerance)
        };
        let Some(bend) = bend else {
            return Ok(());
        };
        // The section must bend into the trim, on the loop's left.
        let boundary_axial = real::sin(out.start.angle);
        if bend * boundary_axial >= 0.0 {
            return Ok(());
        }
        let axial_direction = real::sin(section.start.angle);
        if is_negligible(axial_direction, 1.0) {
            return Ok(());
        }
        let angle = if axial_direction.signum() == boundary_axial.signum() {
            out.start.angle
        } else {
            back.back.angle
        };
        let dir = Dir {
            angle,
            curvature: -axial_direction.signum() * bend,
        };
        self.halves[ray].start = dir;
        self.halves[twin].back = dir;
        Ok(())
    }

    /// The angular order at every node: ascending by angle, a run of
    /// angles within the angular tolerance ordered by curvature, the
    /// list rotated to start after its widest gap so no run straddles
    /// the wrap. A run two of whose members agree in curvature too is
    /// the tangent contact the manifold result cannot hold.
    fn order(&mut self) -> Result<(), OpError> {
        let mut at: Vec<Vec<Entry>> = vec![Vec::new(); self.nodes.len()];
        for (h, half) in self.halves.iter().enumerate() {
            at[half.from].push(Entry::Out(h));
            if half.twin.is_none() {
                at[half.to].push(Entry::Stub(h));
            }
        }
        let mut order = Vec::with_capacity(at.len());
        for (node, list) in at.into_iter().enumerate() {
            self.tangent_rim(node, &list)?;
            self.tangent_ruling(node, &list)?;
            self.tangent_corner(node, &list)?;
            order.push(self.sorted(list)?);
        }
        self.order = order;
        Ok(())
    }

    fn sorted(&self, mut list: Vec<Entry>) -> Result<Vec<Entry>, OpError> {
        list.sort_by(|&a, &b| {
            let (da, db) = (self.entry_dir(a), self.entry_dir(b));
            da.angle.total_cmp(&db.angle).then(a_key(a).cmp(&a_key(b)))
        });
        let n = list.len();
        if n < 2 {
            return Ok(list);
        }
        // Rotate to start after the widest gap.
        let mut widest = (0usize, f64::NEG_INFINITY);
        for i in 0..n {
            let a = self.entry_dir(list[i]).angle;
            let b = self.entry_dir(list[(i + 1) % n]).angle;
            let gap = if i + 1 == n { b + TAU - a } else { b - a };
            if gap > widest.1 {
                widest = ((i + 1) % n, gap);
            }
        }
        list.rotate_left(widest.0);
        // Runs of near-equal angles, by curvature; a full tie is a
        // tangent contact.
        let mut i = 0;
        while i < n {
            let mut j = i + 1;
            while j < n && self.near(list[j - 1], list[j]) {
                j += 1;
            }
            if j - i > 1 {
                list[i..j].sort_by(|&a, &b| {
                    let (ka, kb) = (self.entry_dir(a).curvature, self.entry_dir(b).curvature);
                    ka.total_cmp(&kb).then(a_key(a).cmp(&a_key(b)))
                });
                for w in list[i..j].windows(2) {
                    let (ka, kb) = (
                        self.entry_dir(w[0]).curvature,
                        self.entry_dir(w[1]).curvature,
                    );
                    if is_negligible((ka - kb).abs(), ka.abs().max(kb.abs())) {
                        if self.same_curve(w[0], w[1])? {
                            return Err(OpError::Internal(Fault::Invariant {
                                what: "one curve entered twice on a face",
                            }));
                        }
                        return Err(OpError::Degenerate {
                            entities: vec![
                                Shape::new(self.face, Orientation::Forward),
                                self.entry_shape(w[0]),
                                self.entry_shape(w[1]),
                            ],
                            reason: Reason::Boolean(BooleanReason::TangentContact),
                        });
                    }
                }
            }
            i = j;
        }
        Ok(list)
    }

    /// `true` when two entries of one node tied in direction and
    /// curvature are one curve: both are section edges or images, run
    /// between the same two nodes and pass within the model's smallest
    /// distance of each other at the middle of their ranges. A section
    /// along a loop piece of the face is the face's boundary touched, and
    /// two curves a thin sliver apart are two faces touching along a
    /// curve: both are the contact. The same curve entered twice is a
    /// section or an image placed on the face two times, a fault of the
    /// operation and not of the input.
    fn same_curve(&self, a: Entry, b: Entry) -> Result<bool, OpError> {
        let ends = |e: Entry| match e {
            Entry::Out(h) => (self.halves[h].from, self.halves[h].to),
            Entry::Stub(h) => (self.halves[h].to, self.halves[h].from),
        };
        if ends(a) != ends(b) {
            return Ok(false);
        }
        let (Entry::Out(x) | Entry::Stub(x), Entry::Out(y) | Entry::Stub(y)) = (a, b);
        if self.halves[x].twin.is_none() || self.halves[y].twin.is_none() {
            return Ok(false);
        }
        let mid = |h: usize| self.uv(self.halves[h].pcurve, self.halves[h].range.lerp(0.5));
        Ok((mid(x)? - mid(y)?).norm() <= self.distinct)
    }

    /// `true` when two entries' angles are within the angular tolerance.
    fn near(&self, a: Entry, b: Entry) -> bool {
        let d = (self.entry_dir(a).angle - self.entry_dir(b).angle).abs();
        d.min(TAU - d) <= self.angular
    }

    /// Two fitted chart edges with the same paves can cross between
    /// them. A clockwise walk cannot subdivide the face until those
    /// crossings have paves of their own.
    fn unpaved_trim_crossing<'a>(
        &self,
        section: &Half,
        mut trims: impl Iterator<Item = &'a Half>,
    ) -> Result<Option<OpError>, OpError> {
        let Some(trim) = trims.next() else {
            return Ok(None);
        };
        let (ERef::Section(_), ERef::Sub { edge, .. }, Surface::Nurbs(_)) =
            (section.edge, trim.edge, self.surface)
        else {
            return Ok(None);
        };
        if section.twin.is_none() || trim.twin.is_some() {
            return Ok(None);
        }
        // A pave can split one continuous graph. Join only exact
        // parameter neighbours in walk order on the same chart use.
        let mut range = trim.range;
        let mut last = trim;
        for next in trims {
            if !matches!(next.edge, ERef::Sub { edge: e, .. } if e == edge)
                || next.twin.is_some()
                || next.pcurve != trim.pcurve
                || next.reversed != trim.reversed
                || last.to != next.from
                || if trim.reversed {
                    range.lo() != next.range.hi()
                } else {
                    range.hi() != next.range.lo()
                }
            {
                return Ok(None);
            }
            range = range.hull(&next.range);
            last = next;
        }
        let same_ends = (section.from == trim.from && section.to == last.to)
            || (section.from == last.to && section.to == trim.from);
        if !same_ends || section.from == section.to {
            return Ok(None);
        }
        let (Curve2::Nurbs(path), Curve2::Nurbs(boundary)) =
            (self.m.curve2(section.pcurve)?, self.m.curve2(trim.pcurve)?)
        else {
            return Ok(None);
        };
        let Some(trim_curve) = self.curve_of(trim.edge)? else {
            return Ok(None);
        };
        let trim_edge = self.m.edge(edge)?;
        let tolerance = trim_edge
            .tolerance()
            .max(self.m.face(self.face)?.tolerance());
        if !fitted_trim_crossing(
            (path, section.range),
            (boundary, range),
            self.surface,
            tolerance,
            self.m.precision().check_samples,
        ) {
            return Ok(None);
        }
        Ok(Some(OpError::Unsupported {
            a: (
                GeomKind::Surface(SurfaceKind::Nurbs),
                Shape::new(self.face, Orientation::Forward),
            ),
            b: (GeomKind::Curve(trim_curve.kind()), trim.named),
        }))
    }

    /// The half-edge that continues the region on the left of `h`: the
    /// next clockwise entry at `h`'s end from the direction `h` arrives
    /// from.
    fn next(&self, h: usize) -> Result<usize, OpError> {
        let half = &self.halves[h];
        let list = &self.order[half.to];
        let back = match half.twin {
            Some(t) => Entry::Out(t),
            None => Entry::Stub(h),
        };
        let r = list
            .iter()
            .position(|&e| e == back)
            .ok_or_else(|| self.fault(SplitFault::Turn { face: self.face }))?;
        if list.len() < 2 {
            return Err(self.fault(SplitFault::Dangling { face: self.face }));
        }
        match list[(r + list.len() - 1) % list.len()] {
            Entry::Out(g) => Ok(g),
            Entry::Stub(g) => {
                if let Some(error) =
                    self.unpaved_trim_crossing(half, std::iter::once(&self.halves[g]))?
                {
                    return Err(error);
                }
                // The predecessor is a stub. At degree three the only
                // other outgoing use besides the section twin can witness
                // a crossing, but cannot continue this clockwise walk.
                if let (3, Some(twin)) = (list.len(), half.twin)
                    && let Some(candidate) = list.iter().find_map(|&entry| match entry {
                        Entry::Out(index) if index != twin => Some(index),
                        Entry::Out(_) | Entry::Stub(_) => None,
                    })
                    && let Some(error) =
                        self.unpaved_trim_crossing(half, std::iter::once(&self.halves[candidate]))?
                {
                    return Err(error);
                }
                Err(self.fault(SplitFault::Turn { face: self.face }))
            }
        }
    }

    /// Every cycle of the walk, each a list of half-edges, in the order
    /// of their first half-edge.
    fn cycles(&self) -> Result<Vec<Vec<usize>>, OpError> {
        let mut visited = vec![false; self.halves.len()];
        let mut cycles = Vec::new();
        for h0 in 0..self.halves.len() {
            if visited[h0] {
                continue;
            }
            let mut cycle = Vec::new();
            let mut h = h0;
            loop {
                if visited[h] {
                    return Err(self.fault(SplitFault::Turn { face: self.face }));
                }
                visited[h] = true;
                cycle.push(h);
                h = self.next(h)?;
                if h == h0 {
                    break;
                }
            }
            cycles.push(cycle);
        }
        Ok(cycles)
    }

    /// The walk pieces of a cycle, for its polygon.
    fn walks(&self, cycle: &[usize]) -> Result<Vec<Walk<'m>>, OpError> {
        cycle
            .iter()
            .map(|&h| {
                let half = &self.halves[h];
                let curve = self.m.curve2(half.pcurve)?;
                Ok(Walk {
                    curve,
                    range: half.range,
                    reversed: half.reversed,
                })
            })
            .collect()
    }

    /// How many turns a cycle makes: `+1` counter-clockwise, `−1`
    /// clockwise, anything else the fault.
    fn turns(&self, cycle: &[usize], walks: &[Walk<'_>]) -> Result<i64, OpError> {
        let mut total = 0.0;
        for (k, &h) in cycle.iter().enumerate() {
            total += rotation(&walks[k], self.chord)
                .ok_or_else(|| self.fault(SplitFault::Turn { face: self.face }))?;
            let g = cycle[(k + 1) % cycle.len()];
            total += self.corner(h, g);
        }
        let turns = (total / TAU).round();
        if turns == 1.0 || turns == -1.0 {
            Ok(turns as i64)
        } else {
            Err(self.fault(SplitFault::Turn { face: self.face }))
        }
    }

    /// The turn at the node from half-edge `h` into `g`, in `[−π, π]`.
    /// At a cusp — `g` leaving back the way `h` arrived, within the
    /// angular tolerance, as where a curve leaves a line tangent to it —
    /// the angle alone cannot say which way the walk turned, and rounding
    /// would pick. The node's order has already decided it by curvature
    /// ([`Arrangement::sorted`]): the walk turns left, `+π`, round a
    /// spike between the two when `g` bends to the right of `h` walked
    /// back, and right, `−π`, otherwise.
    fn corner(&self, h: usize, g: usize) -> f64 {
        let (back, start) = (self.halves[h].back, self.halves[g].start);
        let t = turn(wrap_angle(back.angle + PI), start.angle);
        if PI - t.abs() > self.angular {
            t
        } else if start.curvature < back.curvature {
            PI
        } else {
            -PI
        }
    }

    fn uses(&self, cycle: &[usize]) -> Vec<PieceUse> {
        cycle
            .iter()
            .map(|&h| PieceUse {
                edge: self.halves[h].edge,
                orientation: self.halves[h].orientation,
                pcurve: self.halves[h].pcurve,
            })
            .collect()
    }

    /// Identify a loop cut between a cylinder's seam and an axial plane
    /// section by its section use. Its L4 clearance is checked after
    /// assembly if selection keeps the loop.
    fn seam_section(&self, cycle: &[usize]) -> Result<Option<(Curve2Id, Orientation)>, OpError> {
        let Surface::Cylinder { frame, .. } = self.surface else {
            return Ok(None);
        };
        let mut section = None;
        let mut seam = false;
        for &i in cycle {
            let half = &self.halves[i];
            if let (ERef::Section(_), EntityId::Face(face)) = (half.edge, half.named.id)
                && matches!(
                    self.m.surface(self.m.face(face)?.surface())?,
                    Surface::Plane { .. }
                )
                && matches!(self.curve_of(half.edge)?, Some(Curve::Line { direction, .. })
                    if is_negligible(direction.cross(&frame.z()).norm(), 1.0))
            {
                section = Some((half.pcurve, half.orientation));
            }
            if let EntityId::Edge(id) = half.named.id
                && self
                    .m
                    .edge_uses(id)?
                    .iter()
                    .filter(|u| u.face == self.face)
                    .count()
                    == 2
            {
                seam = true;
            }
        }
        Ok(section.filter(|_| seam))
    }

    /// The regions: every counter-clockwise cycle with the clockwise
    /// cycles it is the innermost to wind around, and a point inside.
    fn regions(&self) -> Result<Vec<FacePiece>, OpError> {
        let cycles = self.cycles()?;
        let mut polygons: Vec<Polygon2> = Vec::with_capacity(cycles.len());
        let mut outer: Vec<(usize, BTreeSet<usize>)> = Vec::new();
        let mut holes: Vec<usize> = Vec::new();
        for (k, cycle) in cycles.iter().enumerate() {
            // A section and one trim can turn once even if they cross.
            // Start immediately after the section, wrapping at most once.
            if let Some(i) = cycle
                .iter()
                .position(|&h| matches!(self.halves[h].edge, ERef::Section(_)))
            {
                let trims = cycle[i + 1..]
                    .iter()
                    .chain(&cycle[..i])
                    .map(|&h| &self.halves[h]);
                if let Some(error) = self.unpaved_trim_crossing(&self.halves[cycle[i]], trims)? {
                    return Err(error);
                }
            }
            let walks = self.walks(cycle)?;
            polygons.push(discretise(&walks, self.chord));
            match self.turns(cycle, &walks)? {
                1 => {
                    let nodes = cycle.iter().map(|&h| self.halves[h].from).collect();
                    outer.push((k, nodes));
                }
                _ => holes.push(k),
            }
        }
        let mut assigned: Vec<Vec<usize>> = vec![Vec::new(); outer.len()];
        for &k in &holes {
            let q = self.halves[cycles[k][0]].from;
            let uv = self.nodes[q].uv;
            let container = outer
                .iter()
                .enumerate()
                .filter(|(_, (c, nodes))| {
                    !nodes.contains(&q) && polygons[*c].winding_number(uv) != 0
                })
                .min_by(|(_, (a, _)), (_, (b, _))| {
                    polygons[*a]
                        .signed_area()
                        .abs()
                        .total_cmp(&polygons[*b].signed_area().abs())
                        .then(a.cmp(b))
                })
                .map(|(i, _)| i)
                .ok_or_else(|| self.fault(SplitFault::Hole { face: self.face }))?;
            assigned[container].push(k);
        }
        let mut pieces = Vec::with_capacity(outer.len());
        for (i, (k, _)) in outer.iter().enumerate() {
            let mut loops = vec![self.uses(&cycles[*k])];
            let mut rings = vec![polygons[*k].clone()];
            for &hole in &assigned[i] {
                loops.push(self.uses(&cycles[hole]));
                rings.push(polygons[hole].clone());
            }
            let polygons = rings;
            let clearance = polygons
                .iter()
                .map(Polygon2::chord_deviation)
                .fold(0.0, f64::max);
            let uv = interior_point(&polygons, clearance)
                .ok_or_else(|| self.no_piece_interior(&cycles[*k]))?;
            pieces.push(FacePiece {
                loops,
                interior: self.surface.point(uv.x, uv.y),
                uv,
                seam_section: self.seam_section(&cycles[*k])?,
            });
        }
        Ok(pieces)
    }

    /// The certified two-edge cap has no usable sample and its written
    /// boundary fails L2 or L4. Name its cap and rim as in piece selection.
    fn no_piece_interior(&self, cycle: &[usize]) -> OpError {
        if let &[a, b] = cycle {
            for (trim, rim) in [(a, b), (b, a)] {
                let rim = &self.halves[rim];
                if rim.unresolved_tangent_trim == Some(trim)
                    && let ERef::Sub { edge, .. } = rim.edge
                {
                    return OpError::Unsupported {
                        a: (
                            GeomKind::Surface(SurfaceKind::Plane),
                            Shape::new(self.face, Orientation::Forward),
                        ),
                        b: (
                            GeomKind::Curve(CurveKind::Circle),
                            Shape::new(edge, Orientation::Forward),
                        ),
                    };
                }
            }
        }
        self.fault(SplitFault::NoInterior { face: self.face })
    }
}

/// The witness search uses up to the default 23-point checker lattice,
/// including the two ends already known from the paves. Larger custom
/// checker counts do not increase the number of bounded root solves here.
const MAX_TRIM_CROSSING_SAMPLES: usize = 23;

fn trim_crossing_parameters(
    range: Interval,
    check_samples: usize,
) -> impl ExactSizeIterator<Item = f64> {
    let segments = check_samples
        .min(MAX_TRIM_CROSSING_SAMPLES)
        .saturating_sub(1);
    (1..segments).map(move |step| range.lerp(step as f64 / segments as f64))
}

/// True for a signed order reversal in one chart. A polynomial B-spline
/// whose controls are strictly ordered along a coordinate is a continuous
/// graph over that coordinate. Opposite orders at two common coordinates
/// then prove an intersection by continuity. Sample spacing only affects
/// which witnesses we find; an inconclusive search keeps the original fault.
fn fitted_trim_crossing(
    (section, section_range): (&NurbsCurve2, Interval),
    (trim, trim_range): (&NurbsCurve2, Interval),
    surface: &Surface,
    tolerance: f64,
    check_samples: usize,
) -> bool {
    let graph = |curve: &NurbsCurve2, range: Interval, axis: usize| {
        curve.period().is_none()
            && curve.domain().contains(range.lo())
            && curve.domain().contains(range.hi())
            && curve.weights().iter().all(|&weight| weight == 1.0)
            && (curve
                .control_points()
                .windows(2)
                .all(|p| p[0][axis] < p[1][axis])
                || curve
                    .control_points()
                    .windows(2)
                    .all(|p| p[0][axis] > p[1][axis]))
    };
    let Some(axis) =
        (0..2).find(|&axis| graph(section, section_range, axis) && graph(trim, trim_range, axis))
    else {
        return false;
    };
    let across = 1 - axis;
    // The projected control differences of the polynomial trim's
    // derivative have one sign. Its exact slope lies within their
    // slope bounds, so an imperfect root cannot reverse a witness
    // whose transverse margin exceeds the induced drift.
    let trim_slope = trim
        .control_points()
        .windows(2)
        .map(|pair| ((pair[1][across] - pair[0][across]) / (pair[1][axis] - pair[0][axis])).abs())
        .fold(0.0, f64::max);
    if !trim_slope.is_finite() {
        return false;
    }
    let mut positive = false;
    let mut negative = false;
    for parameter in trim_crossing_parameters(section_range, check_samples) {
        let p = section.eval(parameter).point;
        let root = newton_in_interval(
            |t| trim.eval(t).point[axis] - p[axis],
            |t| trim.eval(t).d1[axis],
            trim_range,
            0.0,
        );
        let Ok(t) = root else {
            continue;
        };
        let q = trim.eval(t).point;
        let [u, v] = bands(surface, q, tolerance);
        let (longitudinal, transverse) = if axis == 0 { (u, v) } else { (v, u) };
        let axis_residual = (p[axis] - q[axis]).abs();
        let difference = p[across] - q[across];
        if axis_residual > longitudinal
            || difference.abs() <= transverse + trim_slope * axis_residual
            || (surface.point(p.x, p.y) - surface.point(q.x, q.y)).norm() <= tolerance
        {
            continue;
        }
        positive |= difference > 0.0;
        negative |= difference < 0.0;
        if positive && negative {
            return true;
        }
    }
    false
}

/// A key that orders entries with equal directions deterministically.
fn a_key(e: Entry) -> (usize, usize) {
    match e {
        Entry::Out(h) => (h, 0),
        Entry::Stub(h) => (h, 1),
    }
}

/// The pieces of `face`: the regions of the arrangement of its loops,
/// cut at their paves into `sub_edges` with the pieces in `alias`
/// replaced, and of `sections` — the section edges and images on it. A
/// face with no section edge or image and none of its edges in
/// `touched` is untouched. When it has a single positively wound loop,
/// that loop already bounds the piece. `section_curves` holds the 3D
/// curve of each section edge by its index, which the order at a node
/// reads its directions from.
///
/// Errors: [`OpError::Degenerate`] with [`BooleanReason::TangentContact`] for a
/// tie at a node between two curves; [`OpError::Internal`] with
/// [`Fault::Invariant`] for a tie between one curve entered twice, and
/// with a [`SplitFault`] for an arrangement that is not a subdivision; [`OpError::NotFound`] for an id
/// that does not resolve.
#[allow(clippy::too_many_arguments)]
pub(super) fn split_face(
    m: &Model,
    precision: &Precision,
    face: FaceId,
    sub_edges: &BTreeMap<EdgeId, Vec<SubEdge>>,
    touched: &BTreeSet<EdgeId>,
    sections: &[EdgeOnFace],
    section_curves: &[&Curve],
    alias: &BTreeMap<(ERef, Curve2Id), Alias>,
) -> Result<SplitFace, OpError> {
    let entity = m.face(face)?;
    let surface = m.surface(entity.surface())?;
    let untouched = sections.is_empty()
        && !entity
            .loops()
            .iter()
            .flat_map(|l| l.coedges())
            .any(|c| touched.contains(&c.edge()));
    let chord = chord(m, entity, surface, entity.tolerance());
    // The existing coedges already give the order and the winding. A
    // fitted cusp can give the wrong turn sign if we re-read its tangents.
    if untouched && let [ring] = entity.loops() {
        let polygon = discretise(&m.loop_pieces(ring)?, chord);
        if polygon.signed_area() > 0.0 {
            let uv = interior_point(core::slice::from_ref(&polygon), polygon.chord_deviation())
                .ok_or(OpError::Internal(Fault::Split(SplitFault::NoInterior {
                    face,
                })))?;
            let uses = ring
                .coedges()
                .iter()
                .map(|c| PieceUse {
                    edge: ERef::Sub {
                        edge: c.edge(),
                        index: 0,
                    },
                    orientation: c.orientation(),
                    pcurve: c.pcurve(),
                })
                .collect();
            return Ok(SplitFace {
                untouched,
                pieces: vec![FacePiece {
                    loops: vec![uses],
                    interior: surface.point(uv.x, uv.y),
                    uv,
                    seam_section: None,
                }],
            });
        }
    }
    let mut a = Arrangement {
        m,
        face,
        surface,
        section_curves,
        chord,
        angular: precision.angular_tolerance,
        distinct: precision.min_tolerance,
        nodes: Vec::new(),
        halves: Vec::new(),
        images: BTreeMap::new(),
        order: Vec::new(),
    };
    a.loops(sub_edges, alias)?;
    a.sections(sections)?;
    a.order()?;
    let pieces = a.regions()?;
    Ok(SplitFace { untouched, pieces })
}

#[cfg(test)]
mod tests {
    use arris_debug::{corpus, fixtures};
    use arris_geom::Curve2;
    use arris_math::{Control, Interval, Point3, Precision, UnitVec2};
    use arris_topo::Model;

    use super::*;
    use crate::boolean::interferences;
    use crate::primitive_box;

    #[test]
    fn torsion_spring_trim_crossing_caps_the_ordered_witness_lattice() {
        let range = Interval::new(1.0, 3.0).unwrap();
        let segments = Precision::DEFAULT.check_samples - 1;
        let expected = (1..segments)
            .map(|step| range.lerp(step as f64 / segments as f64))
            .collect::<Vec<_>>();
        assert_eq!(trim_crossing_parameters(range, usize::MAX).len(), 21);
        assert!(trim_crossing_parameters(range, usize::MAX).eq(expected.iter().copied()));
        assert!(trim_crossing_parameters(range, Precision::DEFAULT.check_samples).eq(expected));
        assert!(trim_crossing_parameters(range, 5).eq([1.5, 2.0, 2.5]));
        assert_eq!(trim_crossing_parameters(range, 1).len(), 0);
    }

    #[test]
    fn torsion_spring_011508_section_crosses_trim_between_its_paves() {
        let fixture =
            fixtures::corpus_root().join("regression/torsion-spring-interference/arrangement.json");
        let fixture: serde_json::Value =
            serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
        let section: NurbsCurve2 = serde_json::from_value(fixture["section"].clone()).unwrap();
        let trim: NurbsCurve2 = serde_json::from_value(fixture["trim"].clone()).unwrap();
        let surface = Surface::Nurbs(serde_json::from_value(fixture["surface"].clone()).unwrap());
        let [lo, hi]: [f64; 2] = serde_json::from_value(fixture["trim_range"].clone()).unwrap();
        let trim_range = Interval::new(lo, hi).unwrap();
        let tolerance = fixture["linear_tolerance"].as_f64().unwrap();
        let samples = Precision::default().check_samples;
        assert!(fitted_trim_crossing(
            (&section, section.domain()),
            (&trim, trim_range),
            &surface,
            tolerance,
            samples,
        ));
        assert!(!fitted_trim_crossing(
            (&trim, trim_range),
            (&trim, trim_range),
            &surface,
            tolerance,
            samples,
        ));
    }

    #[test]
    fn torsion_spring_015606_section_and_trim_cross_inside_the_closed_cycle() {
        let fixture = fixtures::corpus_root()
            .join("regression/torsion-spring-interference/overlap/arrangement.json");
        let fixture: serde_json::Value =
            serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
        let section: NurbsCurve2 = serde_json::from_value(fixture["section"].clone()).unwrap();
        let trim: NurbsCurve2 = serde_json::from_value(fixture["trim"].clone()).unwrap();
        let surface = Surface::Nurbs(serde_json::from_value(fixture["surface"].clone()).unwrap());
        let range = |name| {
            let [lo, hi]: [f64; 2] = serde_json::from_value(fixture[name].clone()).unwrap();
            Interval::new(lo, hi).unwrap()
        };
        let proof = fitted_trim_crossing(
            (&section, range("section_range")),
            (&trim, range("trim_range")),
            &surface,
            fixture["linear_tolerance"].as_f64().unwrap(),
            Precision::default().check_samples,
        );
        assert!(proof);
    }

    #[test]
    fn torsion_spring_outgoing_trims_have_bounded_crossing_witnesses() {
        let root = fixtures::corpus_root().join("boolean/torsion-spring-outgoing-trim-containment");
        for case in [
            "001140", "004115", "006394", "006412", "011495", "013325", "015741", "018707",
        ] {
            let data: serde_json::Value =
                serde_json::from_slice(&std::fs::read(root.join(format!("{case}.json"))).unwrap())
                    .unwrap();
            let range = |key| {
                let [lo, hi]: [f64; 2] = serde_json::from_value(data[key].clone()).unwrap();
                Interval::new(lo, hi).unwrap()
            };
            let section = serde_json::from_value(data["section"].clone()).unwrap();
            let trim = serde_json::from_value(data["trim"].clone()).unwrap();
            let surface = Surface::Nurbs(serde_json::from_value(data["surface"].clone()).unwrap());
            let tolerance = data["face_tolerance"]
                .as_f64()
                .unwrap()
                .max(data["trim_tolerance"].as_f64().unwrap());
            let samples: usize = serde_json::from_value(data["check_samples"].clone()).unwrap();
            assert!(
                fitted_trim_crossing(
                    (&section, range("section_range")),
                    (&trim, range("trim_range")),
                    &surface,
                    tolerance,
                    samples,
                ),
                "{case}: bounded trim crossing"
            );
        }
    }

    #[test]
    fn torsion_spring_stub_uses_only_a_proven_crossing() {
        use arris_topo::entity::{Edge, Face};

        let path = fixtures::corpus_root()
            .join("boolean/torsion-spring-outgoing-trim-containment/001140.json");
        let data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let range = |key: &str| {
            let [lo, hi]: [f64; 2] = serde_json::from_value(data[key].clone()).unwrap();
            Interval::new(lo, hi).unwrap()
        };
        let mut m = Model::default();
        let (body, _) = primitive_box(
            &mut m,
            Point3::origin(),
            Point3::new(1.0, 1.0, 1.0),
            &Control::NONE,
        )
        .unwrap();
        let box_face = m.faces(body).unwrap()[0].id;
        let edge = m.face(box_face).unwrap().loops()[0].coedges()[0].edge();
        let original = *m.edge(edge).unwrap();
        let section = m.add_curve2(Curve2::Nurbs(
            serde_json::from_value(data["section"].clone()).unwrap(),
        ));
        let boundary_curve: NurbsCurve2 = serde_json::from_value(data["trim"].clone()).unwrap();
        let mut controls = boundary_curve.control_points().to_vec();
        let interior = controls.len() - 1;
        for point in &mut controls[1..interior] {
            point.y += 8.0 * m.precision().parametric_tolerance;
        }
        let one_side = m.add_curve2(Curve2::Nurbs(
            NurbsCurve2::new(
                boundary_curve.degree(),
                boundary_curve.knots().to_vec(),
                controls,
                boundary_curve.weights().to_vec(),
            )
            .unwrap(),
        ));
        let trim = m.add_curve2(Curve2::Nurbs(boundary_curve));
        let surface_id = m.add_surface(Surface::Nurbs(
            serde_json::from_value(data["surface"].clone()).unwrap(),
        ));
        let face_tol = data["face_tolerance"].as_f64().unwrap();
        let edge_tol = data["trim_tolerance"].as_f64().unwrap();
        let face = m
            .raw()
            .add_face(Face::new(surface_id, Vec::new(), face_tol));
        let loose_face = m
            .raw()
            .add_face(Face::new(surface_id, Vec::new(), 4.0 * face_tol));
        let outgoing = m.raw().add_edge(Edge::new(
            original.geometry(),
            original.start(),
            original.end(),
            edge_tol,
        ));
        let incoming = m.raw().add_edge(Edge::new(
            original.geometry(),
            original.start(),
            original.end(),
            edge_tol,
        ));
        let loose_edge = m.raw().add_edge(Edge::new(
            original.geometry(),
            original.start(),
            original.end(),
            4.0 * edge_tol,
        ));
        let dir = Dir {
            angle: 0.0,
            curvature: 0.0,
        };
        let half = |from, to, pcurve, range, edge, twin, named| Half {
            from,
            to,
            pcurve,
            range,
            edge,
            twin,
            named,
            reversed: false,
            orientation: Orientation::Forward,
            ruling_support: None,
            unresolved_tangent_trim: None,
            start: dir,
            back: dir,
        };
        let face_shape = Shape::new(face, Orientation::Forward);
        let boundary = |from, to, edge| {
            half(
                from,
                to,
                trim,
                range("trim_range"),
                ERef::Sub { edge, index: 0 },
                None,
                Shape::new(edge, Orientation::Forward),
            )
        };
        let mut arrangement = Arrangement {
            m: &m,
            face,
            surface: m.surface(surface_id).unwrap(),
            section_curves: &[],
            chord: 0.0,
            angular: 0.0,
            distinct: 0.0,
            nodes: Vec::new(),
            images: BTreeMap::new(),
            halves: vec![
                half(
                    0,
                    1,
                    section,
                    range("section_range"),
                    ERef::Section(0),
                    Some(1),
                    face_shape,
                ),
                half(
                    1,
                    0,
                    section,
                    range("section_range"),
                    ERef::Section(0),
                    Some(0),
                    face_shape,
                ),
                boundary(2, 1, incoming),
                boundary(1, 0, outgoing),
            ],
            order: vec![
                Vec::new(),
                vec![Entry::Out(1), Entry::Out(3), Entry::Stub(2)],
            ],
        };
        let named = |result, edge| {
            assert!(
                matches!(result, Err(OpError::Unsupported { a: (_, a), b: (_, b) })
                if a == face_shape && b == Shape::new(edge, Orientation::Forward))
            );
        };
        let turn_fault = |result, expected| {
            assert!(
                matches!(result, Err(OpError::Internal(Fault::Split(SplitFault::Turn { face })))
                if face == expected)
            );
        };
        for _ in 0..3 {
            named(arrangement.next(0), outgoing);
            arrangement.order[1].rotate_left(1);
        }

        arrangement.halves[2].from = 0;
        named(arrangement.next(0), incoming);
        arrangement.halves[2].from = 2;

        arrangement.halves[3].to = 2;
        turn_fault(arrangement.next(0), face);
        arrangement.halves[3].to = 0;
        arrangement.halves[3].twin = Some(0);
        turn_fault(arrangement.next(0), face);
        arrangement.halves[3].twin = None;

        arrangement.order[1].insert(2, Entry::Out(0));
        turn_fault(arrangement.next(0), face);
        arrangement.order[1].remove(2);

        arrangement.face = loose_face;
        turn_fault(arrangement.next(0), loose_face);
        arrangement.face = face;
        arrangement.halves[3] = boundary(1, 0, loose_edge);
        turn_fault(arrangement.next(0), face);
        arrangement.halves[3] = boundary(1, 0, outgoing);

        // The clamped end controls stay on the trim. Raising every
        // interior control keeps the section on one side at equal u.
        arrangement.halves[0].pcurve = one_side;
        arrangement.halves[0].range = range("trim_range");
        turn_fault(arrangement.next(0), face);

        arrangement.order[1].swap(1, 2);
        assert!(matches!(arrangement.next(0), Ok(3)));
    }

    #[test]
    fn torsion_spring_014759_crossing_needs_both_subranges_of_the_trim() {
        let path = fixtures::corpus_root()
            .join("boolean/torsion-spring-common-containment/arrangement.json");
        let fixture: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let section: NurbsCurve2 = serde_json::from_value(fixture["section"].clone()).unwrap();
        let trim: NurbsCurve2 = serde_json::from_value(fixture["trim"].clone()).unwrap();
        let surface = Surface::Nurbs(serde_json::from_value(fixture["surface"].clone()).unwrap());
        let [[lo, split], [start, hi]]: [[f64; 2]; 2] =
            serde_json::from_value(fixture["trim_ranges"].clone()).unwrap();
        assert_eq!(split, start);
        let [a, b]: [f64; 2] = serde_json::from_value(fixture["section_range"].clone()).unwrap();
        let tolerance = fixture["trim_tolerance"]
            .as_f64()
            .unwrap()
            .max(fixture["face_tolerance"].as_f64().unwrap());
        let crosses = |left, right| {
            fitted_trim_crossing(
                (&section, Interval::new(a, b).unwrap()),
                (&trim, Interval::new(left, right).unwrap()),
                &surface,
                tolerance,
                Precision::default().check_samples,
            )
        };
        // Each separate search sees only one of the two OCCT witnesses.
        assert!(!crosses(lo, split));
        assert!(!crosses(start, hi));
        assert!(crosses(lo, hi));
    }

    #[test]
    fn torsion_spring_endpoint_contact_and_crossing_in_periodic_charts() {
        // Quadratic periodic in u, extruded at unit speed in v.
        let net = [(0., 0.), (1., 0.), (0., 1.), (0., 0.), (1., 0.)]
            .into_iter()
            .flat_map(|(x, y)| [0., 1.].map(|z| Point3::new(x, y, z)))
            .collect();
        let surface = arris_geom::NurbsSurface::new(
            [2, 1],
            [(0..8).map(f64::from).collect(), vec![0., 0., 1., 1.]],
            net,
            vec![1.; 10],
        )
        .unwrap();
        let period = surface.period()[0].unwrap();
        let surface = Surface::Nurbs(surface);
        let samples = Precision::DEFAULT.check_samples;
        let face = 1e-7_f64;
        let edge = 2. * face;
        for shift in [-period, 0., period] {
            // The two graphs share both endpoints. Move only the
            // second interior control through the horizontal trim.
            let graph = |first, second| {
                NurbsCurve2::new(
                    1,
                    vec![0., 0., 1., 2., 3., 3.],
                    [0., first, second, 0.]
                        .into_iter()
                        .enumerate()
                        .map(|(i, d)| Point2::new(2. + shift + i as f64 / 3., 0.5 + d))
                        .collect(),
                    vec![1.; 4],
                )
                .unwrap()
            };
            let trim = graph(0., 0.);
            let crosses = |offset, tol, n| {
                let section = graph(4. * edge, offset);
                fitted_trim_crossing(
                    (&section, section.domain()),
                    (&trim, trim.domain()),
                    &surface,
                    tol,
                    n,
                )
            };
            assert!(!crosses(4. * edge, face.max(edge), samples));
            assert!(crosses(-1.5 * face, face, samples));
            assert!(!crosses(-1.5 * face, face.max(edge), samples));
            assert!(crosses(-4. * edge, face.max(edge), samples));
            // One interior probe cannot prove an order reversal.
            assert!(!crosses(-4. * edge, face.max(edge), 3));
        }
    }

    #[test]
    fn cone_plane_conic_orders_both_rays_at_the_rim() {
        let dir = fixtures::corpus_root().join("boolean/benchcad-bore-wall-keyway");
        for variant in ["default", "moved-seam"] {
            let mut input = corpus::inputs(&dir, variant).unwrap();
            let (stock, tool) = input.operands().unwrap();
            let m = &mut input.model;
            let paves = interferences(m, stock, tool, &Control::NONE).unwrap();
            let face = m
                .faces(stock)
                .unwrap()
                .into_iter()
                .map(|face| face.id)
                .find(|&id| {
                    matches!(
                        m.surface(m.face(id).unwrap().surface()).unwrap(),
                        Surface::Cone { .. }
                    )
                })
                .unwrap();
            let contact = Point3::new(0.0, 2.0, 4.5);
            let at_contact = |vertex: usize| {
                let vertex = &paves.vertices[vertex];
                (vertex.point - contact).norm() <= vertex.tolerance
            };
            let angular = m.precision().angular_tolerance;
            let mut checked = Vec::new();
            for block in &paves.sections {
                let section = &paves.curves[block.curve];
                let pair = &paves.pairs[section.pair];
                let Some(side) = [pair.a, pair.b].iter().position(|&id| id == face) else {
                    continue;
                };
                let (t, reversed, angle, curvature) =
                    match (at_contact(block.start), at_contact(block.end)) {
                        (true, false) => (block.range.lo(), false, PI, -2.0 * 2.0_f64.sqrt()),
                        (false, true) => (block.range.hi(), true, 0.0, 2.0 * 2.0_f64.sqrt()),
                        _ => continue,
                    };
                assert!(matches!(section.curve, Curve::Nurbs(_)));
                let pcurve = m.add_curve2(block.pcurves[side].clone());
                let arrangement = Arrangement {
                    m,
                    face,
                    surface: m.surface(m.face(face).unwrap().surface()).unwrap(),
                    section_curves: &[&section.curve],
                    chord: 0.0,
                    angular,
                    distinct: 0.0,
                    nodes: Vec::new(),
                    halves: Vec::new(),
                    images: BTreeMap::new(),
                    order: Vec::new(),
                };
                let actual = arrangement
                    .dir(
                        ERef::Section(0),
                        pcurve,
                        t,
                        reversed,
                        DirectionSource::ConePlaneConic,
                    )
                    .unwrap();
                assert!(turn(angle, actual.angle).abs() <= angular, "{variant}");
                assert!((actual.curvature - curvature).abs() <= angular, "{variant}");
                checked.push(reversed);
            }
            checked.sort_unstable();
            assert_eq!(checked, [false, true], "{variant}");
        }
    }

    /// The first face of a box, its four corners in loop order, and the
    /// `split_face` of it with `diagonals` section edges, each the same
    /// diagonal from the first corner to the third.
    fn split_with_diagonals(diagonals: usize) -> Result<SplitFace, OpError> {
        let n = &Control::NONE;
        let mut m = Model::default();
        let (body, _) =
            primitive_box(&mut m, Point3::origin(), Point3::new(2.0, 3.0, 4.0), n).unwrap();
        let face = m.faces(body).unwrap()[0].id;
        let coedges = m.face(face).unwrap().loops()[0].coedges().to_vec();
        assert_eq!(coedges.len(), 4);
        let mut sub_edges = BTreeMap::new();
        let mut corner = Vec::new();
        for c in &coedges {
            let e = *m.edge(c.edge()).unwrap();
            let reversed = c.orientation().is_reversed();
            let (at, vertex) = if reversed {
                (e.range().hi(), e.end())
            } else {
                (e.range().lo(), e.start())
            };
            corner.push((m.curve2(c.pcurve()).unwrap().point(at), vertex));
            sub_edges.insert(
                c.edge(),
                vec![SubEdge {
                    range: e.range(),
                    start: VRef::Existing(e.start()),
                    end: VRef::Existing(e.end()),
                }],
            );
        }
        let (from, to) = (corner[0], corner[2]);
        let span = to.0 - from.0;
        let length = span.norm();
        let pcurve = m.add_curve2(Curve2::Line {
            origin: from.0,
            direction: UnitVec2::new_normalize(span),
        });
        let sections: Vec<EdgeOnFace> = (0..diagonals)
            .map(|k| EdgeOnFace {
                edge: ERef::Section(k),
                range: Interval::new(0.0, length).unwrap(),
                start: VRef::Existing(from.1),
                end: VRef::Existing(to.1),
                pcurve,
                other: face,
                ruling_support: None,
                direction_source: DirectionSource::Spatial,
            })
            .collect();
        split_face(
            &m,
            &Precision::default(),
            face,
            &sub_edges,
            &BTreeSet::new(),
            &sections,
            &[],
            &BTreeMap::new(),
        )
    }

    /// One section across a face splits it in two; the same section
    /// entered twice is a fault of the operation naming that, never the
    /// contact of two faces along a curve.
    #[test]
    fn one_curve_entered_twice_is_a_fault_not_a_contact() {
        assert_eq!(split_with_diagonals(1).unwrap().pieces.len(), 2);
        match split_with_diagonals(2) {
            Err(OpError::Internal(Fault::Invariant { what })) => {
                assert_eq!(what, "one curve entered twice on a face");
            }
            Err(e) => panic!("expected the invariant fault, found {e}"),
            Ok(_) => panic!("a doubled section was split"),
        }
    }
}
