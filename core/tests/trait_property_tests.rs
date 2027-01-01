// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>
// Written for this crate (not ported from upstream S2).

//! Type-parameterized property-based tests for the core `s2rst` traits.
//!
//! For every public trait in the library (`Region`, `Shape`, `S2Encode`,
//! `S2Decode`, `Projection`, `SnapFunction`, the `distance_target` /
//! `closest_edge_query` target traits), this file defines:
//!
//!  1. **Generic property functions** that encode the trait's *invariants*.
//!     They take a reference to any value implementing the trait plus
//!     some inputs and return a `bool`.
//!
//!  2. **Composable data generators** — plain functions that build
//!     concrete instances from small primitive seeds. They can be
//!     composed for composite types (e.g., `RegionIntersection` combines
//!     two arbitrary `Box<dyn Region>` values).
//!
//!  3. **`#[quickcheck]` wire-ups** that instantiate each generic
//!     property for each concrete implementing type. Adding a new
//!     concrete type only requires defining its generator and satisfying
//!     the trait — the invariant suite comes for free.
//!
//! The invariants themselves are documented in `CORE_TRAITS.md`.

#![allow(
    clippy::doc_markdown,
    reason = "test doc comments use unquoted API names"
)]
#![allow(
    clippy::missing_panics_doc,
    reason = "integration tests — panics document themselves"
)]
#![allow(
    trivial_casts,
    reason = "quickcheck_macros emits `fn as fn` casts for test registration"
)]
#![allow(
    unreachable_pub,
    reason = "internal helper modules re-expose items only to sibling code"
)]
#![allow(
    dead_code,
    reason = "generic generators and property functions are exercised by wire-ups below; a few extras are kept for completeness"
)]

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use quickcheck_macros::quickcheck;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use s2rst::s1::{Angle, ChordAngle};
use s2rst::s2::builder::snap::{
    IdentitySnapFunction, IntLatLngSnapFunction, S2CellIdSnapFunction, SnapFunction,
};
use s2rst::s2::coords::Level;
use s2rst::s2::crossing_edge_query::CrossingType;
use s2rst::s2::edge_crossings::{Crossing, crossing_sign};
use s2rst::s2::edge_vector_shape::EdgeVectorShape;
use s2rst::s2::encoding::{S2Decode, S2Encode};
use s2rst::s2::lax_loop::LaxLoop;
use s2rst::s2::lax_polygon::LaxPolygon;
use s2rst::s2::lax_polyline::LaxPolyline;
use s2rst::s2::point_region::PointRegion;
use s2rst::s2::point_vector::PointVector;
use s2rst::s2::polyline::Polyline;
use s2rst::s2::projections::{MercatorProjection, PlateCarreeProjection, Projection};
use s2rst::s2::region_coverer::RegionCoverer;
use s2rst::s2::region_intersection::RegionIntersection;
use s2rst::s2::region_union::RegionUnion;
use s2rst::s2::shape::{Dimension, Shape};
use s2rst::s2::shape_index::ShapeIndex;
use s2rst::s2::shape_index_buffered_region::ShapeIndexBufferedRegion;
use s2rst::s2::shape_index_region::ShapeIndexRegion;
use s2rst::s2::shape_util::visit_crossing_edge_pairs_ab;
use s2rst::s2::{Cap, Cell, CellId, CellUnion, LatLng, Loop, Point, Polygon, Rect, Region};

// ════════════════════════════════════════════════════════════════════
// Section 1. Primitive helpers and safe `LatLng`/`Point` construction
// ════════════════════════════════════════════════════════════════════

fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

/// Integer-seeded lat/lng in `[-90, 90] × [-180, 180]`, avoiding exact poles/dateline.
fn make_latlng(lat_i: i32, lng_i: i32) -> LatLng {
    let lat = (lat_i.rem_euclid(179)) as f64 - 89.0;
    let lng = (lng_i.rem_euclid(359)) as f64 - 179.0;
    LatLng::from_degrees(lat, lng)
}

/// A latitude/longitude that avoids poles and dateline for maximum numerical stability.
fn make_latlng_safe(lat_i: i32, lng_i: i32) -> LatLng {
    let lat = ((lat_i.wrapping_mul(37)).rem_euclid(121)) as f64 - 60.0;
    let lng = ((lng_i.wrapping_mul(53)).rem_euclid(321)) as f64 - 160.0;
    LatLng::from_degrees(lat, lng)
}

fn make_point(lat_i: i32, lng_i: i32) -> Point {
    make_latlng(lat_i, lng_i).to_point()
}

fn make_safe_point(lat_i: i32, lng_i: i32) -> Point {
    make_latlng_safe(lat_i, lng_i).to_point()
}

fn point_is_unit(p: Point) -> bool {
    let n2 = p.0.x * p.0.x + p.0.y * p.0.y + p.0.z * p.0.z;
    (n2 - 1.0).abs() < 1e-9
}

// ════════════════════════════════════════════════════════════════════
// Section 2. Composable data generators
// ════════════════════════════════════════════════════════════════════
//
// Each generator function returns either `T` or `Option<T>` depending on
// whether degenerate inputs are possible. Composite generators take
// already-generated sub-values and combine them.

mod generators {
    use super::{
        Angle, Cap, Cell, CellId, CellUnion, ChordAngle, EdgeVectorShape, IdentitySnapFunction,
        IntLatLngSnapFunction, LatLng, LaxLoop, LaxPolygon, LaxPolyline, Level, Loop,
        MercatorProjection, PlateCarreeProjection, Point, PointRegion, PointVector, Polygon,
        Polyline, Rect, Region, RegionCoverer, RegionIntersection, RegionUnion, RngExt,
        S2CellIdSnapFunction, SeedableRng, ShapeIndex, ShapeIndexBufferedRegion, ShapeIndexRegion,
        StdRng, make_latlng, make_latlng_safe, make_point, make_safe_point,
    };

    // ---- Core primitives --------------------------------------------------

    pub fn point(lat_i: i32, lng_i: i32) -> Point {
        make_point(lat_i, lng_i)
    }

    pub fn safe_point(lat_i: i32, lng_i: i32) -> Point {
        make_safe_point(lat_i, lng_i)
    }

    pub fn latlng(lat_i: i32, lng_i: i32) -> LatLng {
        make_latlng(lat_i, lng_i)
    }

    pub fn level(l: u8) -> Level {
        Level::new(l % 31)
    }

    pub fn cell_id(lat_i: i32, lng_i: i32, lvl: u8) -> CellId {
        CellId::from_lat_lng(&make_latlng(lat_i, lng_i)).parent_at_level(level(lvl))
    }

    pub fn cell(lat_i: i32, lng_i: i32, lvl: u8) -> Cell {
        Cell::from_cell_id(cell_id(lat_i, lng_i, lvl))
    }

    // ---- Region generators ------------------------------------------------

    pub fn cap(lat_i: i32, lng_i: i32, radius_i: u16) -> Cap {
        // Radius in [0, 180] degrees.
        let radius = Angle::from_degrees((radius_i % 18001) as f64 / 100.0);
        Cap::from_center_angle(safe_point(lat_i, lng_i), radius)
    }

    /// A cap from arbitrary `f64`s, not whole degrees (spec 008 FR-011): a latitude, a longitude
    /// (degrees) and a radius (radians), each folded into range, so that inputs like spec 008's
    /// K5 cap (longitude 1e-14°, radius 1e-18 rad) are reachable. Non-finite inputs become 0.
    pub fn cap_f64(lat: f64, lng: f64, r: f64) -> Cap {
        let fin = |x: f64| if x.is_finite() { x } else { 0.0 };
        let (lat, lng, r) = (fin(lat), fin(lng), fin(r));
        let lat = if lat.abs() <= 90.0 { lat } else { lat % 90.0 };
        let lng = if lng.abs() <= 180.0 { lng } else { lng % 180.0 };
        let r = if r.abs() <= std::f64::consts::PI {
            r.abs()
        } else {
            r.abs() % std::f64::consts::PI
        };
        Cap::from_center_angle(
            LatLng::from_degrees(lat, lng).to_point(),
            Angle::from_radians(r),
        )
    }

    /// Small cap (≤ 10°) for numerical stability in sensitive tests.
    pub fn small_cap(lat_i: i32, lng_i: i32, radius_i: u8) -> Cap {
        let radius = Angle::from_degrees((radius_i % 100) as f64 / 10.0);
        Cap::from_center_angle(safe_point(lat_i, lng_i), radius)
    }

    pub fn rect(lat0: i32, lng0: i32, lat1: i32, lng1: i32) -> Rect {
        Rect::from_lat_lng(make_latlng_safe(lat0, lng0)).add_point(make_latlng_safe(lat1, lng1))
    }

    /// A rectangle from arbitrary `f64`s (spec 010 FR-011): two latitudes and two longitudes
    /// (radians), folded into range, and a family that moves the latitudes next to a pole
    /// (within 10⁻ᵏ of it), onto the north pole, or onto one latitude, so that spec 010's K4
    /// inputs (`UPSTREAM.md` U-016) are reachable. Non-finite inputs become 0.
    pub fn rect_f64(lat0: f64, lat1: f64, lng0: f64, lng1: f64, family: u8) -> Rect {
        use std::f64::consts::{FRAC_PI_2, PI};
        let fin = |x: f64, m: f64| if x.is_finite() { x % m } else { 0.0 };
        let (a, c) = (fin(lat0, FRAC_PI_2), fin(lat1, FRAC_PI_2));
        let (lo, hi) = (a.min(c), a.max(c));
        let k = i32::from(family / 6 % 17);
        let (lo, hi) = match family % 6 {
            1 => (
                FRAC_PI_2 - (a.abs() / FRAC_PI_2) * 10f64.powi(-k),
                FRAC_PI_2,
            ),
            2 => (
                -FRAC_PI_2,
                -FRAC_PI_2 + (a.abs() / FRAC_PI_2) * 10f64.powi(-k),
            ),
            3 => (FRAC_PI_2, FRAC_PI_2),
            4 => (lo, lo),
            _ => (lo, hi),
        };
        Rect::new(
            s2rst::r1::Interval::new(lo, hi),
            s2rst::s1::Interval::new(fin(lng0, PI), fin(lng1, PI)),
        )
    }

    /// A point on or next to `r`'s boundary: a corner, a point on either latitude bound or
    /// either longitude bound at the fraction `t`, or such a point moved `k` ulps inward
    /// (spec 010 research R0's points).
    pub fn boundary_point(r: Rect, which: u8, t: f64, k: u8) -> Point {
        use std::f64::consts::PI;
        let t = if t.is_finite() { t.abs().fract() } else { 0.5 };
        let step = |x: f64, up: bool| {
            (0..k % 17).fold(x, |y, _| if up { y.next_up() } else { y.next_down() })
        };
        let lng = if r.lng.is_inverted() {
            let v = r.lng.lo + t * r.lng.length();
            if v > PI { v - 2.0 * PI } else { v }
        } else {
            r.lng.lo + t * (r.lng.hi - r.lng.lo)
        };
        let lat = r.lat.lo + t * (r.lat.hi - r.lat.lo);
        let (la, ln) = match which % 8 {
            0 => (r.lat.lo, r.lng.lo),
            1 => (r.lat.hi, r.lng.hi),
            2 => (r.lat.lo, lng),
            3 => (r.lat.hi, lng),
            4 => (step(r.lat.lo, true), step(r.lng.lo, true)),
            5 => (step(r.lat.hi, false), step(r.lng.hi, false)),
            6 => (r.lat.lo, step(r.lng.hi, false)),
            _ => (lat, step(r.lng.lo, true)),
        };
        LatLng::from_radians(la, ln).to_point()
    }

    pub fn point_region(lat_i: i32, lng_i: i32) -> PointRegion {
        PointRegion::new(safe_point(lat_i, lng_i))
    }

    /// Spec 011 FR-013: a point region at a special place, by `kind`: a vertex of a cell (of the
    /// level `lvl`), a point on a face boundary (an edge midpoint of a face cell), one of the
    /// poles, or `safe_point`.
    pub fn point_region_special(kind: u8, lat_i: i32, lng_i: i32, lvl: u8) -> PointRegion {
        let c = cell(lat_i, lng_i, lvl);
        let p = match kind % 4 {
            0 => c.vertex(s2rst::s2::CellVertex::ALL[usize::from(lvl % 4)]),
            1 => {
                let f = Cell::from_cell_id(CellId::from_face(c.face()));
                let k = usize::from(lvl % 4);
                let (a, b) = (
                    f.vertex(s2rst::s2::CellVertex::ALL[k]),
                    f.vertex(s2rst::s2::CellVertex::ALL[(k + 1) % 4]),
                );
                Point::from_coords(a.x() + b.x(), a.y() + b.y(), a.z() + b.z())
            }
            2 => Point::from_coords(0.0, 0.0, if lat_i % 2 == 0 { 1.0 } else { -1.0 }),
            _ => safe_point(lat_i, lng_i),
        };
        PointRegion::new(p)
    }

    /// Spec 011 FR-013: a union of a special kind: a polar face with a cell, opposite faces, a
    /// cluster of descendants of one cell, or `cell_union`'s scattered cells.
    pub fn cell_union_special(
        kind: u8,
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lvl: u8,
    ) -> CellUnion {
        let face = |f: usize| CellId::from_face(s2rst::s2::Face::ALL[f % 6]);
        let ids = match kind % 4 {
            0 => vec![
                face(if lat0 % 2 == 0 { 2 } else { 5 }),
                cell_id(lat1, lng1, lvl),
            ],
            1 => {
                let f = usize::try_from(lat0.rem_euclid(3)).unwrap();
                vec![face(f), face(f + 3)]
            }
            2 => {
                let base = cell_id(lat0, lng0, lvl % 20);
                let l = Level::new((base.level().as_u8() + 1 + lvl % 6).min(30));
                vec![
                    cell_id(lat0, lng0, l.as_u8()),
                    cell_id(
                        lat0.wrapping_add(lat1 % 7),
                        lng0.wrapping_add(lng1 % 7),
                        l.as_u8(),
                    ),
                    base.child_begin_at_level(l),
                ]
            }
            _ => return cell_union(lat0, lng0, lat1, lng1, lat0 ^ 0x55, lng1 ^ 0x7f, lvl),
        };
        CellUnion::from_cell_ids(ids)
    }

    /// A point of a union: the centre of a descendant of one of its cells, or a vertex of one.
    pub fn point_in_union(u: &CellUnion, k: u8, d: u8) -> Point {
        let ids = u.cell_ids();
        if ids.is_empty() {
            return safe_point(i32::from(k), i32::from(d));
        }
        let id = ids[usize::from(k) % ids.len()];
        if d % 3 == 0 {
            return Cell::from_cell_id(id).vertex(s2rst::s2::CellVertex::ALL[usize::from(k % 4)]);
        }
        let mut c = id;
        for i in 0..(d % 8) {
            if c.level() == Level::MAX {
                break;
            }
            c = c.children()[usize::from((k >> (i % 4)) & 3)];
        }
        c.to_point()
    }

    pub fn cell_union(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
        lvl: u8,
    ) -> CellUnion {
        let l = level(lvl.saturating_add(5)); // Bias away from face-level cells.
        let ids = vec![
            cell_id(lat0, lng0, l.as_u8()),
            cell_id(lat1, lng1, l.as_u8()),
            cell_id(lat2, lng2, l.as_u8()),
        ];
        let mut u = CellUnion::from_cell_ids(ids);
        u.normalize();
        u
    }

    /// CCW triangle loop (skips degenerate/near-degenerate triangles).
    pub fn triangle_loop(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<Loop> {
        let p0 = make_latlng_safe(lat0, lng0).to_point();
        let p1 = make_latlng_safe(lat1, lng1).to_point();
        let p2 = make_latlng_safe(lat2, lng2).to_point();
        let cross = p0.0.cross(p1.0).dot(p2.0);
        if cross.abs() < 1e-4 {
            return None;
        }
        let lp = Loop::new(vec![p0, p1, p2]);
        if lp.num_vertices() < 3 {
            return None;
        }
        Some(lp)
    }

    pub fn triangle_polygon(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<Polygon> {
        triangle_loop(lat0, lng0, lat1, lng1, lat2, lng2).map(|l| Polygon::from_loops(vec![l]))
    }

    pub fn polyline_three(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<Polyline> {
        let p0 = make_latlng_safe(lat0, lng0).to_point();
        let p1 = make_latlng_safe(lat1, lng1).to_point();
        let p2 = make_latlng_safe(lat2, lng2).to_point();
        if p0.distance(p1).radians() < 1e-6 || p1.distance(p2).radians() < 1e-6 {
            return None;
        }
        Some(Polyline::new(vec![p0, p1, p2]))
    }

    pub fn lax_polyline_three(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<LaxPolyline> {
        let p0 = make_latlng_safe(lat0, lng0).to_point();
        let p1 = make_latlng_safe(lat1, lng1).to_point();
        let p2 = make_latlng_safe(lat2, lng2).to_point();
        if p0.distance(p1).radians() < 1e-6 || p1.distance(p2).radians() < 1e-6 {
            return None;
        }
        Some(LaxPolyline::new(vec![p0, p1, p2]))
    }

    pub fn lax_loop_triangle(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<LaxLoop> {
        let lp = triangle_loop(lat0, lng0, lat1, lng1, lat2, lng2)?;
        let verts: Vec<Point> = (0..lp.num_vertices()).map(|i| lp.vertex(i)).collect();
        Some(LaxLoop::new(verts))
    }

    pub fn lax_polygon_triangle(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<LaxPolygon> {
        let lp = triangle_loop(lat0, lng0, lat1, lng1, lat2, lng2)?;
        let verts: Vec<Point> = (0..lp.num_vertices()).map(|i| lp.vertex(i)).collect();
        Some(LaxPolygon::from_loops_owned(vec![verts]))
    }

    pub fn point_vector(lat0: i32, lng0: i32, lat1: i32, lng1: i32) -> PointVector {
        PointVector::new(vec![safe_point(lat0, lng0), safe_point(lat1, lng1)])
    }

    pub fn edge_vector_shape(
        lat0: i32,
        lng0: i32,
        lat1: i32,
        lng1: i32,
        lat2: i32,
        lng2: i32,
    ) -> Option<EdgeVectorShape> {
        let p0 = make_latlng_safe(lat0, lng0).to_point();
        let p1 = make_latlng_safe(lat1, lng1).to_point();
        let p2 = make_latlng_safe(lat2, lng2).to_point();
        if p0.distance(p1).radians() < 1e-6 || p0.distance(p2).radians() < 1e-6 {
            return None;
        }
        Some(EdgeVectorShape::from_edges(vec![(p0, p1), (p0, p2)]))
    }

    // ---- Composable region combinators ------------------------------------

    pub fn region_intersection(a: Box<dyn Region>, b: Box<dyn Region>) -> RegionIntersection {
        RegionIntersection::from_regions(vec![a, b])
    }

    pub fn region_union(a: Box<dyn Region>, b: Box<dyn Region>) -> RegionUnion {
        RegionUnion::from_regions(vec![a, b])
    }

    // ---- One region of each type, from a seed ------------------------------

    /// A region of one of the 12 types, with what a law needs to probe it.
    pub struct Sample<'a> {
        pub kind: &'static str,
        pub region: &'a dyn Region,
        /// Points in and around the region, some of them inside it.
        pub points: Vec<Point>,
        /// Cells in and around the region, from larger than it to much smaller.
        pub cells: Vec<Cell>,
        /// Random options. The maximum level is a few levels below the region's size, so that a
        /// covering of a polyline ends soon.
        pub coverer: RegionCoverer,
    }

    /// The point at `distance` (radians) from `center`, in the direction `angle`.
    pub fn offset(center: Point, distance: f64, angle: f64) -> Point {
        let x = center.0.ortho();
        let y = center.0.cross(x);
        let direction = x * angle.cos() + y * angle.sin();
        Point((center.0 * distance.cos() + direction * distance.sin()).normalize())
    }

    /// `n` vertices around `center`, at up to 30 % more or less than `radius` (radians).
    pub fn star(rng: &mut StdRng, center: Point, radius: f64, n: usize) -> Vec<Point> {
        let phase = rng.random_range(0.0..std::f64::consts::TAU);
        (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                offset(center, radius * (1.0 + 0.3 * (5.0 * a + phase).sin()), a)
            })
            .collect()
    }

    /// Calls `f` with a random region of each of the 12 types.
    pub fn for_each_region(seed: u64, mut f: impl FnMut(&Sample<'_>)) {
        let rng = &mut StdRng::seed_from_u64(seed);
        let center = make_latlng(rng.random(), rng.random()).to_point();
        let radius = 10.0_f64.powf(rng.random_range(-5.0..-0.3));
        let mut near = |max: f64| {
            let (d, a) = (
                rng.random_range(0.0..max),
                rng.random_range(0.0..std::f64::consts::TAU),
            );
            offset(center, d * radius, a)
        };
        let points: Vec<Point> = (0..24).map(|_| near(1.6)).collect();
        let in_cap = near(0.7);

        let base = (-radius.log2()) as u8;
        let mut random_level =
            |lo: u8, hi: u8| level(rng.random_range(base + lo..=base + hi).min(30));
        let cells = points
            .iter()
            .map(|p| CellId::from_point(p).parent_at_level(random_level(0, 6)))
            .map(Cell::from_cell_id);
        let cells: Vec<Cell> = cells.collect();
        let max_level = random_level(3, 5);

        let n = rng.random_range(3..40);
        let outer = Loop::new(star(rng, center, radius, n));
        let hole_radius = radius * 10.0_f64.powf(rng.random_range(-2.5..-0.3));
        let hole = Loop::new(star(rng, center, hole_radius, 8));
        let line = Polyline::new(star(rng, center, radius, n));
        let cap = Cap::from_center_angle(in_cap, Angle::from_radians(0.8 * radius));
        let ids = cells.iter().take(rng.random_range(1..12)).map(|c| c.id());
        let union = CellUnion::from_cell_ids(ids.collect());
        let mut index = ShapeIndex::new();
        index.add(Box::new(LaxPolygon::from_loops(&[
            outer.vertices(),
            // Clockwise, as a lax polygon's hole must be.
            &hole.vertices().iter().rev().copied().collect::<Vec<_>>(),
        ])));
        index.add(Box::new(LaxPolyline::new(vec![points[0], points[1]])));
        index.add(Box::new(PointVector::new(vec![points[2]])));
        index.build();
        let buffer =
            Angle::from_radians((radius * 10.0_f64.powf(rng.random_range(-1.5..3.0))).min(3.0));
        let members = || -> Vec<Box<dyn Region>> { vec![Box::new(outer.clone()), Box::new(cap)] };

        let coverer = RegionCoverer::new()
            .max_cells(rng.random_range(1..60))
            .max_level(max_level);
        let mut visit = |kind, region: &dyn Region| {
            let (points, cells) = (points.clone(), cells.clone());
            let coverer = coverer.clone();
            f(&Sample {
                kind,
                region,
                points,
                cells,
                coverer,
            });
        };
        visit("Cap", &cap);
        visit("Rect", &cap.rect_bound());
        visit("Cell", &cells[0]);
        visit("CellUnion", &union);
        visit("PointRegion", &PointRegion::new(points[0]));
        visit("Polyline", &line);
        visit("Loop", &outer);
        visit("Polygon", &Polygon::from_loops(vec![outer.clone(), hole]));
        visit("RegionUnion", &RegionUnion::from_regions(members()));
        visit(
            "RegionIntersection",
            &RegionIntersection::from_regions(members()),
        );
        visit("ShapeIndexRegion", &ShapeIndexRegion::new(&index));
        // Points near the edge of the buffer, where a cell bound that is too small shows. It shows
        // most often around a single point, whose own bound is one cell.
        let mut point_index = ShapeIndex::new();
        point_index.add(Box::new(PointVector::new(vec![points[2]])));
        point_index.build();
        let single = rng.random::<bool>();
        let index = if single { &point_index } else { &index };
        let buffered_points = (0..24).map(|i| {
            let from = if single {
                points[2]
            } else {
                outer.vertex(i % n)
            };
            let (d, a) = (
                rng.random_range(0.7..1.0),
                rng.random_range(0.0..std::f64::consts::TAU),
            );
            offset(from, (d * buffer.radians()).min(3.0), a)
        });
        f(&Sample {
            kind: "ShapeIndexBufferedRegion",
            region: &ShapeIndexBufferedRegion::new(index, ChordAngle::from_angle(buffer)),
            points: buffered_points.collect(),
            cells,
            coverer,
        });
    }

    // ---- Projection / snap-function generators ----------------------------

    pub fn plate_carree() -> PlateCarreeProjection {
        PlateCarreeProjection::new(180.0)
    }

    pub fn mercator() -> MercatorProjection {
        MercatorProjection::new(180.0)
    }

    pub fn identity_snap(snap_deg_tenths: u8) -> IdentitySnapFunction {
        // 0.0 .. 6.9 degrees (well below the 70° max).
        let r = Angle::from_degrees((snap_deg_tenths % 70) as f64 / 10.0);
        IdentitySnapFunction::new(r)
    }

    pub fn cellid_snap(lvl: u8) -> S2CellIdSnapFunction {
        // S2CellIdSnapFunction works at levels 0..=30.
        S2CellIdSnapFunction::new(level(lvl))
    }

    pub fn intlatlng_snap(exponent: u8) -> IntLatLngSnapFunction {
        // Valid exponents are 0..=10.
        IntLatLngSnapFunction::new((exponent % 11) as i32)
    }
}

// ════════════════════════════════════════════════════════════════════
// Section 3. Generic property functions (the trait invariants)
// ════════════════════════════════════════════════════════════════════
//
// Each function is a generic `<T: Trait>` predicate. The wire-up in
// section 4 instantiates these for every concrete implementation.

mod prop {
    pub use s2rst::s2::distance_target::DistanceTarget;

    use super::{
        Angle, Cap, Cell, CellId, ChordAngle, Dimension, LatLng, Level, Point, Projection, Region,
        RegionCoverer, S2Decode, S2Encode, Shape, SnapFunction, approx_eq, point_is_unit,
    };
    use s2rst::s2::CellVertex;

    // ---- Region invariants -----------------------------------------------

    /// If the region contains a point, that point lies within the bounding cap.
    pub fn region_cap_bound_contains_point<R: Region + ?Sized>(r: &R, p: Point) -> bool {
        if r.contains_point(&p) {
            r.cap_bound().contains_point(p)
        } else {
            true
        }
    }

    /// If the region contains a point, that point lies within the bounding rect. The Kani twin
    /// is `verify/src/laws.rs` (`laws::region::rect_bound_contains_points`, spec 011 FR-010).
    pub fn region_rect_bound_contains_point<R: Region + ?Sized>(r: &R, p: Point) -> bool {
        if r.contains_point(&p) {
            r.rect_bound().contains_lat_lng(LatLng::from_point(p))
        } else {
            true
        }
    }

    /// If the region contains a point, its covering bound contains the point's leaf: some id of
    /// `cell_union_bound()` contains `CellId::from_point(p)`. The Kani twin is
    /// `verify/src/laws.rs` (`laws::region::covering_contains_points`, spec 011 FR-010).
    ///
    /// A law of regions whose point test is by leaf (`PointRegion`'s covering is its leaf's
    /// neighbours, `CellUnion`'s point test is by leaf) and of points inside a closed region. At
    /// the boundary of a closed region it can fail by design: a `Cell` contains its own vertices,
    /// whose leaves lie in a neighbour; there [`region_covering_contains_point_closed`] holds.
    pub fn region_covering_contains_point<R: Region + ?Sized>(r: &R, p: Point) -> bool {
        let leaf = CellId::from_point(&p);
        !r.contains_point(&p) || r.cell_union_bound().iter().any(|id| id.contains(leaf))
    }

    /// The closed form: some cell of the covering bound contains the point (`Cell::contains_point`,
    /// boundaries included), as upstream's "the union of the cells covers the region".
    pub fn region_covering_contains_point_closed<R: Region + ?Sized>(r: &R, p: Point) -> bool {
        !r.contains_point(&p)
            || r.cell_union_bound()
                .iter()
                .any(|&id| Cell::from_cell_id(id).contains_point(p))
    }

    /// `contains_cell` implies `intersects_cell`.
    pub fn region_contains_implies_intersects<R: Region + ?Sized>(r: &R, c: &Cell) -> bool {
        if r.contains_cell(c) {
            r.intersects_cell(c)
        } else {
            true
        }
    }

    /// `intersects_cell(c) == false` must be consistent with the cell's
    /// center not being contained. (Conservative regions may return true
    /// for a non-intersecting cell, but they must not claim
    /// non-intersection while containing one of its points.)
    pub fn region_non_intersect_implies_no_contained_center<R: Region + ?Sized>(
        r: &R,
        c: &Cell,
    ) -> bool {
        if r.intersects_cell(c) {
            true
        } else {
            !r.contains_point(&c.center())
        }
    }

    /// A cell the region does not intersect has no vertex the region contains. The Kani twin is
    /// `verify/src/laws.rs` (`laws::region::no_intersect_no_vertex`, spec 008 P-CPREG-02).
    pub fn region_no_intersect_no_vertex<R: Region + ?Sized>(r: &R, c: &Cell) -> bool {
        r.intersects_cell(c) || (0..4).all(|k| !r.contains_point(&c.vertex(CellVertex::ALL[k])))
    }

    /// `cell_union_bound()` covers the region's bounding cap center if non-empty.
    pub fn region_cell_union_bound_non_empty<R: Region + ?Sized>(r: &R) -> bool {
        let bound = r.cell_union_bound();
        // Either the cover is non-empty or the region is trivially empty.
        !bound.is_empty() || r.cap_bound().is_empty()
    }

    /// Every cell the region contains is covered by its covering bound: some id of
    /// `cell_union_bound()` contains the cell's id. The Kani twin is
    /// `verify/src/laws.rs` (`laws::region::covering_covers`, spec 004 P-CCNT-03).
    pub fn region_cell_union_bound_covers<R: Region + ?Sized>(r: &R, c: &Cell) -> bool {
        !r.contains_cell(c) || r.cell_union_bound().iter().any(|id| id.contains(c.id()))
    }

    /// Querying twice is deterministic.
    pub fn region_deterministic<R: Region + ?Sized>(r: &R, p: Point) -> bool {
        let a = r.contains_point(&p);
        let b = r.contains_point(&p);
        let c = r.cap_bound();
        let d = r.cap_bound();
        a == b && c == d
    }

    /// A covering contains the region's points: some cell of it contains the point, boundaries
    /// included (spec 017, FR-010).
    pub fn region_covering_by_coverer_contains_point(
        r: &dyn Region,
        coverer: &RegionCoverer,
        points: &[Point],
    ) -> bool {
        let covering = coverer.covering(r);
        points.iter().filter(|p| r.contains_point(p)).all(|&p| {
            let ids = covering.cell_ids();
            ids.iter()
                .any(|&id| Cell::from_cell_id(id).contains_point(p))
        })
    }

    /// An interior covering lies inside the region: the region contains sampled points of each of
    /// its cells (spec 017, FR-010). It asks `contains_point`, not `contains_cell`, which the
    /// covering was made with. The points are centres of cells inside, not on the boundary.
    pub fn region_interior_covering_lies_inside(
        r: &dyn Region,
        coverer: &RegionCoverer,
        samples: &[u8],
    ) -> bool {
        let covering = coverer.interior_covering(r);
        covering.cell_ids().iter().all(|&id| {
            let mut inner = id;
            r.contains_point(&id.to_point())
                && samples.iter().all(|&k| {
                    if !inner.is_leaf() {
                        inner = inner.children()[usize::from(k % 4)];
                    }
                    r.contains_point(&inner.to_point())
                })
        })
    }

    /// `may_contain_cells() == false` implies that no cell is contained (spec 017, FR-017).
    pub fn region_without_cells_contains_none(r: &dyn Region, cells: &[Cell]) -> bool {
        r.may_contain_cells() || !cells.iter().any(|c| r.contains_cell(c))
    }

    // ---- Shape invariants -----------------------------------------------

    /// Sum of chain lengths equals the total edge count.
    pub fn shape_chain_lengths_sum_to_num_edges<S: Shape>(s: &S) -> bool {
        let n: usize = (0..s.num_chains()).map(|i| s.chain(i).length).sum();
        n == s.num_edges()
    }

    /// For every edge id, `chain_position → chain_edge` is the original edge.
    pub fn shape_chain_position_roundtrip<S: Shape>(s: &S) -> bool {
        let n = s.num_edges();
        // Cap to avoid pathological shapes in quickcheck.
        let n = n.min(64);
        for id in 0..n {
            let pos = s.chain_position(id);
            let edge_via_chain = s.chain_edge(pos.chain_id, pos.offset);
            let edge_direct = s.edge(id);
            if edge_via_chain != edge_direct {
                return false;
            }
        }
        true
    }

    /// `is_empty()` and `num_edges() == 0` agree for dim-1+.
    pub fn shape_empty_consistency<S: Shape>(s: &S) -> bool {
        if s.num_edges() == 0 && s.num_chains() == 0 {
            s.is_empty()
        } else if !s.is_empty() && s.num_edges() == 0 {
            // Dim-2 shapes may have zero edges but represent the full sphere via a
            // chain.
            s.dimension() == Dimension::Polygon
        } else {
            true
        }
    }

    /// `has_interior() == (dimension() == Polygon)`.
    pub fn shape_has_interior_matches_dim<S: Shape>(s: &S) -> bool {
        s.has_interior() == (s.dimension() == Dimension::Polygon)
    }

    /// `is_full() ⇒ dim == Polygon && !is_empty()`.
    pub fn shape_full_implies_polygon<S: Shape>(s: &S) -> bool {
        if s.is_full() {
            s.dimension() == Dimension::Polygon && !s.is_empty()
        } else {
            true
        }
    }

    /// Reference point lies on the unit sphere (when the shape has any
    /// geometry).
    pub fn shape_reference_point_is_unit<S: Shape>(s: &S) -> bool {
        if s.num_edges() == 0 && s.num_chains() == 0 {
            return true;
        }
        let rp = s.reference_point();
        point_is_unit(rp.point)
    }

    // ---- S2Encode / S2Decode invariants ---------------------------------

    /// `encode` produces deterministic byte output.
    pub fn encode_deterministic<T: S2Encode>(v: &T) -> bool {
        let mut a = Vec::new();
        v.encode(&mut a).expect("encode a");
        let mut b = Vec::new();
        v.encode(&mut b).expect("encode b");
        a == b
    }

    /// `encode` produces non-empty byte output.
    pub fn encode_non_empty<T: S2Encode>(v: &T) -> bool {
        let mut buf = Vec::new();
        v.encode(&mut buf).expect("encode");
        !buf.is_empty()
    }

    /// Strict round-trip: decoded value equals original.
    pub fn encode_decode_roundtrip_eq<T: S2Encode + S2Decode + PartialEq>(v: &T) -> bool {
        let mut buf = Vec::new();
        v.encode(&mut buf).expect("encode");
        let decoded = T::decode(&mut &buf[..]).expect("decode");
        &decoded == v
    }

    /// Approximate round-trip via a user-supplied comparator.
    pub fn encode_decode_roundtrip_approx<T, F>(v: &T, equiv: F) -> bool
    where
        T: S2Encode + S2Decode,
        F: Fn(&T, &T) -> bool,
    {
        let mut buf = Vec::new();
        v.encode(&mut buf).expect("encode");
        let decoded = T::decode(&mut &buf[..]).expect("decode");
        equiv(v, &decoded)
    }

    // ---- Projection invariants ------------------------------------------

    /// `unproject(project(p))` is approximately `p`.
    pub fn projection_project_unproject_roundtrip<P: Projection>(proj: &P, p: Point) -> bool {
        let projected = proj.project(p);
        if !projected.x.is_finite() || !projected.y.is_finite() {
            return true;
        }
        let back = proj.unproject(projected);
        let d = p.distance(back).radians();
        d < 1e-9
    }

    /// `interpolate(0, a, b) ≈ a`.
    pub fn projection_interpolate_zero_is_start<P: Projection>(
        proj: &P,
        a: Point,
        b: Point,
    ) -> bool {
        let pa = proj.project(a);
        let pb = proj.project(b);
        let mid = proj.interpolate(0.0, pa, pb);
        approx_eq(mid.x, pa.x, 1e-9) && approx_eq(mid.y, pa.y, 1e-9)
    }

    /// `interpolate(1, a, b) ≈ b`.
    pub fn projection_interpolate_one_is_end<P: Projection>(proj: &P, a: Point, b: Point) -> bool {
        let pa = proj.project(a);
        let pb = proj.project(b);
        let mid = proj.interpolate(1.0, pa, pb);
        // For wrapping projections, interpolate might wrap b relative to a,
        // but the projected "destination" should still lie within one wrap.
        let wrap = proj.wrap_distance();
        let dx = (mid.x - pb.x).abs();
        let dy = (mid.y - pb.y).abs();
        let x_ok = dx < 1e-9 || (wrap.x > 0.0 && approx_eq(dx, wrap.x, 1e-9));
        let y_ok = dy < 1e-9 || (wrap.y > 0.0 && approx_eq(dy, wrap.y, 1e-9));
        x_ok && y_ok
    }

    /// `wrap_distance()` components are non-negative.
    pub fn projection_wrap_distance_non_negative<P: Projection>(proj: &P) -> bool {
        let w = proj.wrap_distance();
        w.x >= 0.0 && w.y >= 0.0
    }

    // ---- SnapFunction invariants ----------------------------------------

    /// The distance from `p` to `snap_point(p)` is ≤ `snap_radius()`.
    pub fn snap_respects_radius<S: SnapFunction>(s: &S, p: Point) -> bool {
        let snapped = s.snap_point(p);
        let radius = s.snap_radius().radians();
        // Add a tiny epsilon for numerical slack.
        p.distance(snapped).radians() <= radius + 1e-12
    }

    /// The snapped point is still a unit-length vector.
    pub fn snap_output_is_unit<S: SnapFunction>(s: &S, p: Point) -> bool {
        point_is_unit(s.snap_point(p))
    }

    /// Snapping an already-snapped point is a no-op (idempotence).
    pub fn snap_is_idempotent<S: SnapFunction>(s: &S, p: Point) -> bool {
        let a = s.snap_point(p);
        let b = s.snap_point(a);
        // Idempotence should hold exactly in theory, but allow a small tolerance
        // to account for repeated floating-point round-off through LatLng
        // conversions.
        a.distance(b).radians() < 1e-13
    }

    /// Separation bounds are consistent: `min_edge_vertex ≤ min_vertex ≤ 2*radius`.
    pub fn snap_separation_bounds_consistent<S: SnapFunction>(s: &S) -> bool {
        let r = s.snap_radius().radians();
        let mv = s.min_vertex_separation().radians();
        let mev = s.min_edge_vertex_separation().radians();
        mv >= 0.0 && mev >= 0.0 && mv <= 2.0 * r + 1e-12 && mev <= mv + 1e-12
    }

    /// A cloned snap function preserves radius, separations, and `snap_point`.
    pub fn snap_clone_fidelity<S: SnapFunction>(s: &S, p: Point) -> bool {
        let cloned = s.clone_snap();
        s.snap_radius() == cloned.snap_radius()
            && s.min_vertex_separation() == cloned.min_vertex_separation()
            && s.min_edge_vertex_separation() == cloned.min_edge_vertex_separation()
            && s.snap_point(p) == cloned.snap_point(p)
    }

    // ---- DistanceTarget invariants --------------------------------------

    /// `cap_bound()` is deterministic (repeat calls produce identical caps).
    pub fn distance_target_cap_bound_deterministic<T>(t: &T) -> bool
    where
        T: DistanceTarget,
    {
        let a = t.cap_bound();
        let b = t.cap_bound();
        a == b
    }

    /// `set_max_error` with a small non-negative value does not panic and
    /// leaves `cap_bound()` observable (the return bool is impl-defined).
    pub fn distance_target_set_max_error_safe<T>(mut t: T) -> bool
    where
        T: DistanceTarget,
    {
        let _ = t.set_max_error(ChordAngle::from_radians(1e-6));
        let _ = t.cap_bound();
        true
    }

    /// Closest-edge-query Target: passing `dist_limit = ChordAngle::ZERO` to
    /// `update_distance_to_point` must never "update" (any point is at distance
    /// ≥ 0, so no distance strictly less than 0 exists).
    pub fn closest_target_zero_limit_no_update<T>(t: &T, p: Point) -> bool
    where
        T: s2rst::s2::closest_edge_query::Target,
    {
        let (_d, updated) = t.update_distance_to_point(p, ChordAngle::ZERO);
        !updated
    }

    /// Closest-edge-query Target: `update_distance_to_point(p, ∞)` always
    /// updates (there is some finite distance from any point to the target).
    pub fn closest_target_infinite_limit_updates<T>(t: &T, p: Point) -> bool
    where
        T: s2rst::s2::closest_edge_query::Target,
    {
        let (d, updated) = t.update_distance_to_point(p, ChordAngle::INFINITY);
        updated && d <= ChordAngle::STRAIGHT
    }

    /// Furthest-edge-query Target: `update_distance_to_point(p, ∞)` must
    /// never update (nothing is strictly greater than infinity).
    pub fn furthest_target_infinite_limit_no_update<T>(t: &T, p: Point) -> bool
    where
        T: s2rst::s2::furthest_edge_query::Target,
    {
        let (_d, updated) = t.update_distance_to_point(p, ChordAngle::INFINITY);
        !updated
    }

    // Sentinel: keep type imports in scope even if only used in bounds /
    // generics. The `dead_code` allow is blanket at the file level.
    fn _keepalive(_: Angle, _: Cap, _: Cell, _: CellId, _: Level) {}
}

// ════════════════════════════════════════════════════════════════════
// Section 4. Wire-ups: quickcheck tests for every (trait × concrete type)
// ════════════════════════════════════════════════════════════════════

// ─── 4a. Region ─────────────────────────────────────────────────────

#[quickcheck]
fn region_cap_cap_contains(c_lat: i32, c_lng: i32, r_i: u16, p_lat: i32, p_lng: i32) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&cap, p)
}

#[quickcheck]
fn region_cap_rect_contains(c_lat: i32, c_lng: i32, r_i: u16, p_lat: i32, p_lng: i32) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_rect_bound_contains_point(&cap, p)
}

#[quickcheck]
fn region_cap_contains_implies_intersects(
    c_lat: i32,
    c_lng: i32,
    r_i: u16,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_contains_implies_intersects(&cap, &cell)
}

/// Spec 008 FR-011: the cap generators from arbitrary `f64`s.
#[quickcheck]
fn region_cap_f64_cap_contains(lat: f64, lng: f64, r: f64, p_lat: i32, p_lng: i32) -> bool {
    let cap = generators::cap_f64(lat, lng, r);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&cap, p)
}

#[quickcheck]
fn region_cap_f64_rect_contains(lat: f64, lng: f64, r: f64) -> bool {
    let cap = generators::cap_f64(lat, lng, r);
    // The centre and points near it, where a rounded bound shows first (K5).
    prop::region_rect_bound_contains_point(&cap, cap.center())
}

#[quickcheck]
fn region_cap_f64_contains_implies_intersects(
    lat: f64,
    lng: f64,
    r: f64,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let cap = generators::cap_f64(lat, lng, r);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_contains_implies_intersects(&cap, &cell)
}

#[quickcheck]
fn region_cap_no_intersect_no_vertex(
    c_lat: i32,
    c_lng: i32,
    r_i: u16,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_no_intersect_no_vertex(&cap, &cell)
}

// No `Cell` instance of `region_no_intersect_no_vertex`: it is not a law for cells. A cell's
// `intersects_cell` compares ids, so two face cells sharing an edge do not intersect, while its
// closed region contains the neighbour's shared vertices (quickcheck: face 0 against the face
// at (45°, 0°)). Upstream's `S2Cell::MayIntersect` and `Contains(S2Point)` behave the same.

#[quickcheck]
fn region_rect_no_intersect_no_vertex(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let rect = generators::rect(lat0, lng0, lat1, lng1);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_no_intersect_no_vertex(&rect, &cell)
}

/// Spec 008 K5 (FR-020, FR-011): the bounding rectangle of a cap at longitude 1e-14° with radius
/// 1e-18 rad contains the cap's centre (it was `[0, 0]` before the fix).
#[test]
fn region_cap_rect_contains_k5() {
    let cap = generators::cap_f64(0.0, 1e-14, 1e-18);
    assert!(prop::region_rect_bound_contains_point(&cap, cap.center()));
}

#[quickcheck]
fn region_cap_deterministic(c_lat: i32, c_lng: i32, r_i: u16, p_lat: i32, p_lng: i32) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_deterministic(&cap, p)
}

#[quickcheck]
fn region_rect_cap_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let r = generators::rect(lat0, lng0, lat1, lng1);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&r, p)
}

/// Spec 010 FR-011: the bounding cap contains the points on and next to a rectangle's boundary,
/// for rectangles near and at the poles, where upstream's `GetCapBound` misses some (U-016).
#[quickcheck]
fn region_rect_cap_contains_boundary(
    lats: (f64, f64),
    lngs: (f64, f64),
    family: u8,
    which: u8,
    t: f64,
    k: u8,
) -> bool {
    let r = generators::rect_f64(lats.0, lats.1, lngs.0, lngs.1, family);
    let p = generators::boundary_point(r, which, t, k);
    prop::region_cap_bound_contains_point(&r, p)
}

/// Spec 010 K4's fixed examples (`UPSTREAM.md` U-016): the north pole as a rectangle and a point
/// one ulp past it, and a point five ulps inside a vertex of a small rectangle; upstream's bound
/// misses both.
#[test]
fn region_rect_cap_contains_k4() {
    use s2rst::{r1, s1};
    use std::f64::consts::{FRAC_PI_2, PI};
    let pole = Rect::new(
        r1::Interval::new(FRAC_PI_2, FRAC_PI_2),
        s1::Interval::new(-PI, PI),
    );
    let p = LatLng::from_radians(1.570_796_326_794_896_8, 4.653_912_984_578_174_6e-1).to_point();
    assert!(pole.contains_point(p));
    assert!(prop::region_cap_bound_contains_point(&pole, p));
    let mid = Rect::new(
        r1::Interval::new(1.071_221_527_018_078_5, 1.071_237_668_898_467_3),
        s1::Interval::new(-8.905_155_217_671_079e-1, -8.905_155_217_089_906e-1),
    );
    let p = LatLng::from_radians(1.071_221_527_018_078_5, -8.905_155_217_089_911e-1).to_point();
    assert!(mid.contains_point(p));
    assert!(prop::region_cap_bound_contains_point(&mid, p));
}

#[quickcheck]
fn region_rect_contains_implies_intersects_f64(
    lats: (f64, f64),
    lngs: (f64, f64),
    family: u8,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let r = generators::rect_f64(lats.0, lats.1, lngs.0, lngs.1, family);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_contains_implies_intersects(&r, &cell)
}

#[quickcheck]
fn region_rect_no_intersect_no_vertex_f64(
    lats: (f64, f64),
    lngs: (f64, f64),
    family: u8,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
) -> bool {
    let r = generators::rect_f64(lats.0, lats.1, lngs.0, lngs.1, family);
    let cell = generators::cell(ce_lat, ce_lng, lvl);
    prop::region_no_intersect_no_vertex(&r, &cell)
}

#[quickcheck]
fn region_rect_rect_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let r = generators::rect(lat0, lng0, lat1, lng1);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_rect_bound_contains_point(&r, p)
}

#[quickcheck]
fn region_rect_deterministic(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let r = generators::rect(lat0, lng0, lat1, lng1);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_deterministic(&r, p)
}

#[quickcheck]
fn region_cell_cap_contains(lat: i32, lng: i32, lvl: u8, p_lat: i32, p_lng: i32) -> bool {
    let c = generators::cell(lat, lng, lvl);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&c, p)
}

#[quickcheck]
fn region_cell_contains_self_center(lat: i32, lng: i32, lvl: u8) -> bool {
    let c = generators::cell(lat, lng, lvl);
    c.contains_point(c.center())
}

/// The cell argument of the two integer `Region` laws below: either a descendant of the region
/// cell (same point, a level up to three deeper), so that containment occurs, or an unrelated
/// cell. Spec 004 adds these `Cell` instances (research R15; the Kani twins are P-CCNT-03).
fn law_cell_arg(lat: i32, lng: i32, lvl: u8, near: bool, d: u8, o_lat: i32, o_lng: i32) -> Cell {
    if near {
        generators::cell(lat, lng, lvl.saturating_add(d % 4))
    } else {
        generators::cell(o_lat, o_lng, d)
    }
}

#[quickcheck]
fn region_cell_contains_implies_intersects(
    lat: i32,
    lng: i32,
    lvl: u8,
    near: bool,
    d: u8,
    o_lat: i32,
    o_lng: i32,
) -> bool {
    let r = generators::cell(lat, lng, lvl);
    let c = law_cell_arg(lat, lng, lvl, near, d, o_lat, o_lng);
    prop::region_contains_implies_intersects(&r, &c)
}

#[quickcheck]
fn region_cell_union_bound_covers(
    lat: i32,
    lng: i32,
    lvl: u8,
    near: bool,
    d: u8,
    o_lat: i32,
    o_lng: i32,
) -> bool {
    let r = generators::cell(lat, lng, lvl);
    let c = law_cell_arg(lat, lng, lvl, near, d, o_lat, o_lng);
    prop::region_cell_union_bound_covers(&r, &c)
}

#[quickcheck]
fn region_cell_deterministic(lat: i32, lng: i32, lvl: u8, p_lat: i32, p_lng: i32) -> bool {
    let c = generators::cell(lat, lng, lvl);
    prop::region_deterministic(&c, generators::safe_point(p_lat, p_lng))
}

#[quickcheck]
fn region_point_region_cap_contains(pr_lat: i32, pr_lng: i32, q_lat: i32, q_lng: i32) -> bool {
    let pr = generators::point_region(pr_lat, pr_lng);
    let q = generators::safe_point(q_lat, q_lng);
    prop::region_cap_bound_contains_point(&pr, q)
}

#[quickcheck]
fn region_point_region_contains_self(lat: i32, lng: i32) -> bool {
    let pr = generators::point_region(lat, lng);
    pr.contains_point(&generators::safe_point(lat, lng))
}

#[quickcheck]
fn region_cell_union_cap_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lat2: i32,
    lng2: i32,
    q_lat: i32,
    q_lng: i32,
) -> bool {
    let u = generators::cell_union(lat0, lng0, lat1, lng1, lat2, lng2, 7);
    let q = generators::safe_point(q_lat, q_lng);
    prop::region_cap_bound_contains_point(&u, q)
}

#[quickcheck]
fn region_cell_union_contains_implies_intersects(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    ce_lat: i32,
    ce_lng: i32,
    lvl: u8,
    ce_lvl: u8,
) -> bool {
    let u = generators::cell_union(lat0, lng0, lat1, lng1, lat0 ^ 0x55, lng1 ^ 0x7f, lvl);
    let c = generators::cell(ce_lat, ce_lng, ce_lvl);
    prop::region_contains_implies_intersects(&u, &c)
}

// Spec 011 FR-010, FR-013: the two new laws (the bounding rectangle and the covering contain
// every contained point) for each implementor, with points where a bound shows first.

#[quickcheck]
fn region_cap_covering_contains_point(
    c_lat: i32,
    c_lng: i32,
    r_i: u16,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let cap = generators::cap(c_lat, c_lng, r_i);
    prop::region_covering_contains_point(&cap, cap.center())
        && prop::region_covering_contains_point(&cap, generators::safe_point(p_lat, p_lng))
}

#[quickcheck]
fn region_rect_covering_contains_point(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    which: u8,
    t: f64,
) -> bool {
    let r = generators::rect(lat0, lng0, lat1, lng1);
    prop::region_covering_contains_point(&r, generators::boundary_point(r, which, t, 0))
        && prop::region_covering_contains_point(&r, r.center().to_point())
}

#[quickcheck]
fn region_cell_rect_and_covering_contain_point(lat: i32, lng: i32, lvl: u8, k: u8, d: u8) -> bool {
    let c = generators::cell(lat, lng, lvl);
    let u = CellUnion::from_cell_ids(vec![c.id()]);
    let p = generators::point_in_union(&u, k, d);
    // At a vertex (d % 3 == 0) only the closed form holds: the vertex's leaf is a neighbour's.
    prop::region_rect_bound_contains_point(&c, p)
        && prop::region_covering_contains_point_closed(&c, p)
        && (d % 3 == 0 || prop::region_covering_contains_point(&c, p))
}

#[quickcheck]
fn region_point_region_rect_and_covering_contain_point(
    kind: u8,
    lat: i32,
    lng: i32,
    lvl: u8,
) -> bool {
    let pr = generators::point_region_special(kind, lat, lng, lvl);
    let p = pr.point();
    prop::region_cap_bound_contains_point(&pr, p)
        && prop::region_rect_bound_contains_point(&pr, p)
        && prop::region_covering_contains_point(&pr, p)
        && prop::region_no_intersect_no_vertex(&pr, &generators::cell(lat, lng, lvl))
}

#[quickcheck]
fn region_cell_union_rect_and_covering_contain_point(
    kind: u8,
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lvl: u8,
    k: u8,
    d: u8,
) -> bool {
    let u = generators::cell_union_special(kind, lat0, lng0, lat1, lng1, lvl);
    let p = generators::point_in_union(&u, k, d);
    prop::region_cap_bound_contains_point(&u, p)
        && prop::region_rect_bound_contains_point(&u, p)
        && prop::region_covering_contains_point(&u, p)
}

#[quickcheck]
fn region_loop_cap_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lat2: i32,
    lng2: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    match generators::triangle_loop(lat0, lng0, lat1, lng1, lat2, lng2) {
        Some(l) => {
            let p = generators::safe_point(p_lat, p_lng);
            prop::region_cap_bound_contains_point(&l, p)
        }
        None => true,
    }
}

#[quickcheck]
fn region_polygon_cap_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lat2: i32,
    lng2: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    match generators::triangle_polygon(lat0, lng0, lat1, lng1, lat2, lng2) {
        Some(pg) => {
            let p = generators::safe_point(p_lat, p_lng);
            prop::region_cap_bound_contains_point(&pg, p)
        }
        None => true,
    }
}

#[quickcheck]
fn region_polygon_contains_implies_intersects(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lat2: i32,
    lng2: i32,
    ce_lat: i32,
    ce_lng: i32,
) -> bool {
    match generators::triangle_polygon(lat0, lng0, lat1, lng1, lat2, lng2) {
        Some(pg) => {
            let c = generators::cell(ce_lat, ce_lng, 8);
            prop::region_contains_implies_intersects(&pg, &c)
        }
        None => true,
    }
}

#[quickcheck]
fn region_polyline_cap_contains(
    lat0: i32,
    lng0: i32,
    lat1: i32,
    lng1: i32,
    lat2: i32,
    lng2: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    match generators::polyline_three(lat0, lng0, lat1, lng1, lat2, lng2) {
        Some(pl) => {
            let p = generators::safe_point(p_lat, p_lng);
            prop::region_cap_bound_contains_point(&pl, p)
        }
        None => true,
    }
}

// Composable region generators: intersection and union of two small caps.

#[quickcheck]
fn region_intersection_cap_contains(
    a_lat: i32,
    a_lng: i32,
    a_r: u16,
    b_lat: i32,
    b_lng: i32,
    b_r: u16,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let a: Box<dyn Region> = Box::new(generators::cap(a_lat, a_lng, a_r));
    let b: Box<dyn Region> = Box::new(generators::cap(b_lat, b_lng, b_r));
    let ri = generators::region_intersection(a, b);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&ri, p)
}

#[quickcheck]
fn region_intersection_deterministic(
    a_lat: i32,
    a_lng: i32,
    b_lat0: i32,
    b_lng0: i32,
    b_lat1: i32,
    b_lng1: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let a: Box<dyn Region> = Box::new(generators::cap(a_lat, a_lng, 500));
    let b: Box<dyn Region> = Box::new(generators::rect(b_lat0, b_lng0, b_lat1, b_lng1));
    let ri = generators::region_intersection(a, b);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_deterministic(&ri, p)
}

#[quickcheck]
fn region_union_cap_contains(
    a_lat: i32,
    a_lng: i32,
    a_r: u16,
    b_lat: i32,
    b_lng: i32,
    b_r: u16,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let a: Box<dyn Region> = Box::new(generators::cap(a_lat, a_lng, a_r));
    let b: Box<dyn Region> = Box::new(generators::cap(b_lat, b_lng, b_r));
    let ru = generators::region_union(a, b);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_cap_bound_contains_point(&ru, p)
}

#[quickcheck]
fn region_union_mixed_deterministic(
    a_lat0: i32,
    a_lng0: i32,
    a_lat1: i32,
    a_lng1: i32,
    b_lat: i32,
    b_lng: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let a: Box<dyn Region> = Box::new(generators::rect(a_lat0, a_lng0, a_lat1, a_lng1));
    let b: Box<dyn Region> = Box::new(generators::point_region(b_lat, b_lng));
    let ru = generators::region_union(a, b);
    let p = generators::safe_point(p_lat, p_lng);
    prop::region_deterministic(&ru, p)
}

// Spec 017, FR-010: laws for all 12 types at once, on regions of all sizes. A failure names the
// type.

/// The laws of a region's bounds and point test.
#[quickcheck]
fn region_bounds_contain_points_all_types(seed: u64) {
    generators::for_each_region(seed, |s| {
        for &p in &s.points {
            // `Cell::contains_point` accepts points up to 5/3 ε outside the cell, which its bounds
            // do not cover (UPSTREAM.md, U-017). No random point is that close to an edge.
            assert!(
                prop::region_cap_bound_contains_point(s.region, p),
                "{}: cap",
                s.kind
            );
            assert!(
                prop::region_rect_bound_contains_point(s.region, p),
                "{}: rect",
                s.kind
            );
            assert!(
                prop::region_covering_contains_point_closed(s.region, p),
                "{}: cells",
                s.kind
            );
            // By leaf, this is not a law for points on the boundary of a closed region, such as a
            // cell's vertex, whose leaf can lie outside. No random point is on a boundary, except
            // the `PointRegion`'s own, and its bound includes the leaf's neighbours.
            assert!(
                prop::region_covering_contains_point(s.region, p),
                "{}: leaf",
                s.kind
            );
            assert!(prop::region_deterministic(s.region, p), "{}", s.kind);
        }
        assert!(
            prop::region_cell_union_bound_non_empty(s.region),
            "{}",
            s.kind
        );
    });
}

/// The laws of a region's cell tests.
#[quickcheck]
fn region_cell_tests_agree_all_types(seed: u64) {
    generators::for_each_region(seed, |s| {
        for c in &s.cells {
            let context = || format!("{}: {:?}", s.kind, c.id());
            assert!(
                prop::region_contains_implies_intersects(s.region, c),
                "{}",
                context()
            );
            assert!(
                prop::region_non_intersect_implies_no_contained_center(s.region, c),
                "{}",
                context()
            );
            assert!(
                prop::region_cell_union_bound_covers(s.region, c),
                "{}",
                context()
            );
            // Not a law for `Cell` and `CellUnion`: they test cells by id, so a neighbour does not
            // intersect, though the two share vertices.
            if !matches!(s.kind, "Cell" | "CellUnion") {
                assert!(
                    prop::region_no_intersect_no_vertex(s.region, c),
                    "{}",
                    context()
                );
            }
        }
    });
}

#[quickcheck]
fn region_covering_contains_points_all_types(seed: u64) {
    generators::for_each_region(seed, |s| {
        assert!(
            prop::region_covering_by_coverer_contains_point(s.region, &s.coverer, &s.points),
            "{}: a point of the region is outside its covering",
            s.kind
        );
        assert!(
            s.points
                .iter()
                .all(|&p| prop::region_covering_contains_point_closed(s.region, p)),
            "{}: a point of the region is outside its cell bound",
            s.kind
        );
    });
}

/// Spec 017, FR-017. The polyline is the only one of the 12 that promises it.
#[quickcheck]
fn region_may_contain_cells_all_types(seed: u64) {
    generators::for_each_region(seed, |s| {
        assert_eq!(s.region.may_contain_cells(), s.kind != "Polyline");
        assert!(
            prop::region_without_cells_contains_none(s.region, &s.cells),
            "{}",
            s.kind
        );
    });
}

#[quickcheck]
fn region_interior_covering_lies_inside_all_types(seed: u64, samples: Vec<u8>) {
    let samples = &samples[..samples.len().min(6)];
    generators::for_each_region(seed, |s| {
        assert!(
            prop::region_interior_covering_lies_inside(s.region, &s.coverer, samples),
            "{}: a cell of the interior covering has a point outside the region",
            s.kind
        );
    });
}

/// One shape has the same cells as a `Loop`, a `Polygon` and an index (spec 017, FR-011).
#[quickcheck]
fn region_loop_polygon_and_index_agree(seed: u64) {
    let rng = &mut StdRng::seed_from_u64(seed);
    let center = make_latlng(rng.random(), rng.random()).to_point();
    let radius = 10.0_f64.powf(rng.random_range(-5.0..-0.3));
    let n = rng.random_range(3..60);
    let shape = Loop::new(generators::star(rng, center, radius, n));
    let polygon = Polygon::from_loops(vec![shape.clone()]);
    let mut index = ShapeIndex::new();
    index.add(Box::new(LaxPolygon::from_loops(&[shape.vertices()])));
    index.build();
    let regions: [&dyn Region; 3] = [&shape, &polygon, &ShapeIndexRegion::new(&index)];
    let base = (-radius.log2()) as u8;
    for _ in 0..40 {
        let (distance, angle) = (rng.random_range(0.0..1.6), rng.random_range(0.0..6.3));
        let p = generators::offset(center, distance * radius, angle);
        let level = Level::new((base + rng.random_range(0..7)).min(30));
        let cell = Cell::from_cell_id(CellId::from_point(&p).parent_at_level(level));
        let contains = regions.map(|r| r.contains_cell(&cell));
        let intersects = regions.map(|r| r.intersects_cell(&cell));
        assert!(
            contains == [contains[0]; 3],
            "{:?}: {contains:?}",
            cell.id()
        );
        assert!(
            intersects == [intersects[0]; 3],
            "{:?}: {intersects:?}",
            cell.id()
        );
    }
}

/// The crossings found through two indexes are those of a search of all pairs of edges (spec 017,
/// FR-018). Some were lost, and polygon operations were wrong.
#[quickcheck]
fn crossing_edge_pairs_match_a_search_of_all_pairs(seed: u64) {
    let rng = &mut StdRng::seed_from_u64(seed);
    let center = make_latlng(rng.random(), rng.random()).to_point();
    let radius = 10.0_f64.powf(rng.random_range(-5.0..-0.3));
    let second = radius * 10.0_f64.powf(rng.random_range(-1.5..0.0));
    let near = generators::offset(
        center,
        radius * rng.random_range(0.0..1.2),
        rng.random_range(0.0..6.3),
    );
    let sizes = [rng.random_range(3..50), rng.random_range(3..50)];
    let mut a = generators::star(rng, center, radius, sizes[0]);
    let b = generators::star(rng, near, second, sizes[1]);
    if rng.random() {
        a[0] = b[0]; // a shared vertex
    }
    let index = |v: &[Point]| {
        let mut index = ShapeIndex::new();
        index.add(Box::new(LaxPolygon::from_loops(&[v])));
        index.build();
        index
    };
    for (kind, wanted) in [
        (
            CrossingType::All,
            &[Crossing::Cross, Crossing::MaybeCross][..],
        ),
        (CrossingType::Interior, &[Crossing::Cross]),
    ] {
        let mut found = BTreeSet::new();
        let flow = visit_crossing_edge_pairs_ab(&index(&a), &index(&b), kind, &mut |x, y, _| {
            found.insert((x.id.edge_id, y.id.edge_id));
            ControlFlow::Continue(())
        });
        assert!(flow.is_continue());
        let edge = |v: &[Point], i: usize| (v[i], v[(i + 1) % v.len()]);
        let mut all = BTreeSet::new();
        for i in 0..a.len() {
            for j in 0..b.len() {
                let ((a0, a1), (b0, b1)) = (edge(&a, i), edge(&b, j));
                if wanted.contains(&crossing_sign(a0, a1, b0, b1)) {
                    all.insert((i as i32, j as i32));
                }
            }
        }
        assert_eq!(found, all, "{kind:?}");
    }
}

// ─── 4b. Shape ──────────────────────────────────────────────────────

macro_rules! shape_tests {
    ($mod:ident, $gen:expr) => {
        mod $mod {
            use super::*;

            #[quickcheck]
            fn chain_lengths_sum(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_chain_lengths_sum_to_num_edges(&s),
                    None => true,
                }
            }

            #[quickcheck]
            fn chain_position_roundtrip(
                l0: i32,
                g0: i32,
                l1: i32,
                g1: i32,
                l2: i32,
                g2: i32,
            ) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_chain_position_roundtrip(&s),
                    None => true,
                }
            }

            #[quickcheck]
            fn has_interior_matches_dim(
                l0: i32,
                g0: i32,
                l1: i32,
                g1: i32,
                l2: i32,
                g2: i32,
            ) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_has_interior_matches_dim(&s),
                    None => true,
                }
            }

            #[quickcheck]
            fn full_implies_polygon(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_full_implies_polygon(&s),
                    None => true,
                }
            }

            #[quickcheck]
            fn reference_point_unit(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_reference_point_is_unit(&s),
                    None => true,
                }
            }

            #[quickcheck]
            fn empty_consistency(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
                match $gen(l0, g0, l1, g1, l2, g2) {
                    Some(s) => prop::shape_empty_consistency(&s),
                    None => true,
                }
            }
        }
    };
}

shape_tests!(shape_polyline, generators::polyline_three);
shape_tests!(shape_lax_polyline, generators::lax_polyline_three);
shape_tests!(shape_lax_loop, generators::lax_loop_triangle);
shape_tests!(shape_lax_polygon, generators::lax_polygon_triangle);
shape_tests!(shape_loop, generators::triangle_loop);
shape_tests!(shape_polygon, generators::triangle_polygon);
shape_tests!(shape_edge_vector, generators::edge_vector_shape);

// `PointVector` takes only four seeds (two points).
mod shape_point_vector {
    use super::*;

    #[quickcheck]
    fn chain_lengths_sum(l0: i32, g0: i32, l1: i32, g1: i32) -> bool {
        let pv = generators::point_vector(l0, g0, l1, g1);
        prop::shape_chain_lengths_sum_to_num_edges(&pv)
    }

    #[quickcheck]
    fn chain_position_roundtrip(l0: i32, g0: i32, l1: i32, g1: i32) -> bool {
        let pv = generators::point_vector(l0, g0, l1, g1);
        prop::shape_chain_position_roundtrip(&pv)
    }

    #[quickcheck]
    fn has_interior_matches_dim(l0: i32, g0: i32, l1: i32, g1: i32) -> bool {
        let pv = generators::point_vector(l0, g0, l1, g1);
        prop::shape_has_interior_matches_dim(&pv)
    }

    #[quickcheck]
    fn reference_point_unit(l0: i32, g0: i32, l1: i32, g1: i32) -> bool {
        let pv = generators::point_vector(l0, g0, l1, g1);
        prop::shape_reference_point_is_unit(&pv)
    }
}

// ─── 4c. S2Encode / S2Decode ────────────────────────────────────────

#[quickcheck]
fn encode_cellid_roundtrip(lat: i32, lng: i32, lvl: u8) -> bool {
    let id = generators::cell_id(lat, lng, lvl);
    prop::encode_decode_roundtrip_eq(&id) && prop::encode_deterministic(&id)
}

#[quickcheck]
fn encode_cellid_non_empty(lat: i32, lng: i32, lvl: u8) -> bool {
    let id = generators::cell_id(lat, lng, lvl);
    prop::encode_non_empty(&id)
}

#[quickcheck]
fn encode_point_roundtrip(lat: i32, lng: i32) -> bool {
    let p = generators::safe_point(lat, lng);
    prop::encode_decode_roundtrip_approx(&p, |a, b| a.distance(*b).radians() < 1e-15)
        && prop::encode_deterministic(&p)
}

#[quickcheck]
fn encode_cap_roundtrip(lat: i32, lng: i32, r_i: u16) -> bool {
    let cap = generators::cap(lat, lng, r_i);
    prop::encode_decode_roundtrip_approx(&cap, |a, b| {
        if a.is_empty() {
            b.is_empty()
        } else if a.is_full() {
            b.is_full()
        } else {
            a.center().distance(b.center()).radians() < 1e-15
                && (a.angle_radius().radians() - b.angle_radius().radians()).abs() < 1e-15
        }
    }) && prop::encode_deterministic(&cap)
}

#[quickcheck]
fn encode_rect_roundtrip(lat0: i32, lng0: i32, lat1: i32, lng1: i32) -> bool {
    let r = generators::rect(lat0, lng0, lat1, lng1);
    prop::encode_decode_roundtrip_eq(&r) && prop::encode_deterministic(&r)
}

#[quickcheck]
fn encode_cell_roundtrip(lat: i32, lng: i32, lvl: u8) -> bool {
    let c = generators::cell(lat, lng, lvl);
    prop::encode_decode_roundtrip_eq(&c) && prop::encode_non_empty(&c)
}

#[quickcheck]
fn encode_cell_union_roundtrip(
    l0: i32,
    g0: i32,
    l1: i32,
    g1: i32,
    l2: i32,
    g2: i32,
    lvl: u8,
) -> bool {
    let u = generators::cell_union(l0, g0, l1, g1, l2, g2, lvl);
    prop::encode_decode_roundtrip_eq(&u) && prop::encode_deterministic(&u)
}

#[quickcheck]
fn encode_polyline_roundtrip_via_length(
    l0: i32,
    g0: i32,
    l1: i32,
    g1: i32,
    l2: i32,
    g2: i32,
) -> bool {
    match generators::polyline_three(l0, g0, l1, g1, l2, g2) {
        Some(pl) => {
            prop::encode_decode_roundtrip_approx(&pl, |a, b| a.num_vertices() == b.num_vertices())
                && prop::encode_deterministic(&pl)
        }
        None => true,
    }
}

#[quickcheck]
fn encode_loop_roundtrip_via_area(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
    match generators::triangle_loop(l0, g0, l1, g1, l2, g2) {
        Some(lp) => {
            prop::encode_decode_roundtrip_approx(&lp, |a, b| (a.area() - b.area()).abs() < 1e-10)
        }
        None => true,
    }
}

#[quickcheck]
fn encode_polygon_roundtrip_via_area(l0: i32, g0: i32, l1: i32, g1: i32, l2: i32, g2: i32) -> bool {
    match generators::triangle_polygon(l0, g0, l1, g1, l2, g2) {
        Some(pg) => {
            prop::encode_decode_roundtrip_approx(&pg, |a, b| (a.area() - b.area()).abs() < 1e-10)
        }
        None => true,
    }
}

// ─── 4d. Projection ─────────────────────────────────────────────────

macro_rules! projection_tests {
    ($mod:ident, $gen:expr) => {
        mod $mod {
            use super::*;

            #[quickcheck]
            fn project_unproject_roundtrip(lat: i32, lng: i32) -> bool {
                let proj = $gen;
                let p = generators::safe_point(lat, lng);
                prop::projection_project_unproject_roundtrip(&proj, p)
            }

            #[quickcheck]
            fn interpolate_zero_is_start(a_lat: i32, a_lng: i32, b_lat: i32, b_lng: i32) -> bool {
                let proj = $gen;
                let a = generators::safe_point(a_lat, a_lng);
                let b = generators::safe_point(b_lat, b_lng);
                prop::projection_interpolate_zero_is_start(&proj, a, b)
            }

            #[quickcheck]
            fn interpolate_one_is_end(a_lat: i32, a_lng: i32, b_lat: i32, b_lng: i32) -> bool {
                let proj = $gen;
                let a = generators::safe_point(a_lat, a_lng);
                let b = generators::safe_point(b_lat, b_lng);
                prop::projection_interpolate_one_is_end(&proj, a, b)
            }

            #[test]
            fn wrap_distance_non_negative() {
                let proj = $gen;
                assert!(prop::projection_wrap_distance_non_negative(&proj));
            }
        }
    };
}

projection_tests!(projection_plate_carree, generators::plate_carree());
projection_tests!(projection_mercator, generators::mercator());

// ─── 4e. SnapFunction ───────────────────────────────────────────────

macro_rules! snap_tests {
    ($mod:ident, $gen:expr, $seed_ty:ty) => {
        mod $mod {
            use super::*;

            #[quickcheck]
            fn respects_radius(seed: $seed_ty, p_lat: i32, p_lng: i32) -> bool {
                let s = $gen(seed);
                let p = generators::safe_point(p_lat, p_lng);
                prop::snap_respects_radius(&s, p)
            }

            #[quickcheck]
            fn output_is_unit(seed: $seed_ty, p_lat: i32, p_lng: i32) -> bool {
                let s = $gen(seed);
                let p = generators::safe_point(p_lat, p_lng);
                prop::snap_output_is_unit(&s, p)
            }

            #[quickcheck]
            fn idempotent(seed: $seed_ty, p_lat: i32, p_lng: i32) -> bool {
                let s = $gen(seed);
                let p = generators::safe_point(p_lat, p_lng);
                prop::snap_is_idempotent(&s, p)
            }

            #[quickcheck]
            fn separations_consistent(seed: $seed_ty) -> bool {
                let s = $gen(seed);
                prop::snap_separation_bounds_consistent(&s)
            }

            #[quickcheck]
            fn clone_fidelity(seed: $seed_ty, p_lat: i32, p_lng: i32) -> bool {
                let s = $gen(seed);
                let p = generators::safe_point(p_lat, p_lng);
                prop::snap_clone_fidelity(&s, p)
            }
        }
    };
}

snap_tests!(snap_identity, generators::identity_snap, u8);
snap_tests!(snap_cellid, generators::cellid_snap, u8);
snap_tests!(snap_intlatlng, generators::intlatlng_snap, u8);

// ─── 4f. DistanceTarget + closest-edge-query Targets ────────────────

// We test the `distance_target::DistanceTarget` supertrait contract
// through the closest-edge-query targets (one per variant).

#[quickcheck]
fn dt_point_cap_deterministic(lat: i32, lng: i32) -> bool {
    let t = s2rst::s2::closest_edge_query::PointTarget::new(generators::safe_point(lat, lng));
    prop::distance_target_cap_bound_deterministic(&t)
}

#[quickcheck]
fn dt_edge_cap_deterministic(a_lat: i32, a_lng: i32, b_lat: i32, b_lng: i32) -> bool {
    let a = generators::safe_point(a_lat, a_lng);
    let b = generators::safe_point(b_lat, b_lng);
    if a.distance(b).radians() < 1e-6 {
        return true;
    }
    let t = s2rst::s2::closest_edge_query::EdgeTarget::new(a, b);
    prop::distance_target_cap_bound_deterministic(&t)
}

#[quickcheck]
fn dt_cell_cap_deterministic(lat: i32, lng: i32, lvl: u8) -> bool {
    let t = s2rst::s2::closest_edge_query::CellTarget::new(generators::cell(lat, lng, lvl));
    prop::distance_target_cap_bound_deterministic(&t)
}

#[quickcheck]
fn dt_point_set_max_error_safe(lat: i32, lng: i32) -> bool {
    let t = s2rst::s2::closest_edge_query::PointTarget::new(generators::safe_point(lat, lng));
    prop::distance_target_set_max_error_safe(t)
}

// Monotone-refinement contract for the closest-edge-query PointTarget.

#[quickcheck]
fn closest_point_target_zero_limit(t_lat: i32, t_lng: i32, p_lat: i32, p_lng: i32) -> bool {
    let t = s2rst::s2::closest_edge_query::PointTarget::new(generators::safe_point(t_lat, t_lng));
    let p = generators::safe_point(p_lat, p_lng);
    // Property: a strictly-less-than-zero update is impossible.
    prop::closest_target_zero_limit_no_update(&t, p)
}

#[quickcheck]
fn closest_point_target_infinite_limit(t_lat: i32, t_lng: i32, p_lat: i32, p_lng: i32) -> bool {
    let t = s2rst::s2::closest_edge_query::PointTarget::new(generators::safe_point(t_lat, t_lng));
    let p = generators::safe_point(p_lat, p_lng);
    prop::closest_target_infinite_limit_updates(&t, p)
}

#[quickcheck]
fn closest_edge_target_zero_limit(
    a_lat: i32,
    a_lng: i32,
    b_lat: i32,
    b_lng: i32,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let a = generators::safe_point(a_lat, a_lng);
    let b = generators::safe_point(b_lat, b_lng);
    if a.distance(b).radians() < 1e-6 {
        return true;
    }
    let t = s2rst::s2::closest_edge_query::EdgeTarget::new(a, b);
    let p = generators::safe_point(p_lat, p_lng);
    prop::closest_target_zero_limit_no_update(&t, p)
}

#[quickcheck]
fn closest_cell_target_infinite_limit(
    c_lat: i32,
    c_lng: i32,
    lvl: u8,
    p_lat: i32,
    p_lng: i32,
) -> bool {
    let t = s2rst::s2::closest_edge_query::CellTarget::new(generators::cell(c_lat, c_lng, lvl));
    let p = generators::safe_point(p_lat, p_lng);
    prop::closest_target_infinite_limit_updates(&t, p)
}

// Furthest-edge-query Target: reverse monotone contract.

#[quickcheck]
fn furthest_point_target_infinite_limit(t_lat: i32, t_lng: i32, p_lat: i32, p_lng: i32) -> bool {
    let t = s2rst::s2::furthest_edge_query::PointTarget::new(generators::safe_point(t_lat, t_lng));
    let p = generators::safe_point(p_lat, p_lng);
    prop::furthest_target_infinite_limit_no_update(&t, p)
}

#[quickcheck]
fn furthest_edge_target_cap_deterministic(a_lat: i32, a_lng: i32, b_lat: i32, b_lng: i32) -> bool {
    let a = generators::safe_point(a_lat, a_lng);
    let b = generators::safe_point(b_lat, b_lng);
    if a.distance(b).radians() < 1e-6 {
        return true;
    }
    let t = s2rst::s2::furthest_edge_query::EdgeTarget::new(a, b);
    prop::distance_target_cap_bound_deterministic(&t)
}

// ─── Spec 012 FR-012: Cell's own points, and adaptors of mixed and nested members ───

/// `Cell`'s bounding cap and rectangle contain the cell's own points: its vertices and the
/// centres of its descendants (not the points of `contains_point`'s margin, `UPSTREAM.md` U-017).
#[quickcheck]
fn region_cell_bounds_contain_own_points(lat: i32, lng: i32, lvl: u8, k: u8, d: u8) -> bool {
    let c = generators::cell(lat, lng, lvl);
    let u = CellUnion::from_cell_ids(vec![c.id()]);
    let p = generators::point_in_union(&u, k, d);
    c.contains_point(p) && c.cap_bound().contains_point(p) && c.rect_bound().contains_point(p)
}

/// A member of a law twin, by `kind`: a cap, a rectangle or a point region (implementors that
/// satisfy the vertex and bounding-rectangle laws on the twin's inputs; a `Cell` or a
/// `CellUnion` member breaks the vertex law).
fn law_member(kind: u8, lat: i32, lng: i32, r: u16) -> Box<dyn Region> {
    match kind % 3 {
        0 => Box::new(generators::cap(lat, lng, r)),
        1 => Box::new(generators::rect(
            lat,
            lng,
            lat.wrapping_add(i32::from(r)),
            lng.wrapping_add(i32::from(r)),
        )),
        _ => Box::new(generators::point_region(lat, lng)),
    }
}

/// The adaptors preserve containment implies intersection, the vertex law and the bounding
/// rectangle, for three mixed members, or two nested in an adaptor of the same kind beside the
/// third (the Kani statements are spec 012's `ad_reg`, over abstract members).
#[quickcheck]
fn region_adaptors_preserve_laws(
    kinds: (u8, u8, u8),
    a: (i32, i32, u16),
    b: (i32, i32, u16),
    c: (i32, i32, u16),
    cell: (i32, i32, u8),
    nest: bool,
) -> bool {
    let members = |union: bool| -> Vec<Box<dyn Region>> {
        let mut ms = vec![
            law_member(kinds.0, a.0, a.1, a.2),
            law_member(kinds.1, b.0, b.1, b.2),
        ];
        let third = law_member(kinds.2, c.0, c.1, c.2);
        if !nest {
            ms.push(third);
            return ms;
        }
        let inner: Box<dyn Region> = if union {
            Box::new(RegionUnion::from_regions(ms))
        } else {
            Box::new(RegionIntersection::from_regions(ms))
        };
        vec![inner, third]
    };
    let cl = generators::cell(cell.0, cell.1, cell.2);
    let p = generators::safe_point(a.0, a.1);
    let u = RegionUnion::from_regions(members(true));
    let i = RegionIntersection::from_regions(members(false));
    prop::region_contains_implies_intersects(&u, &cl)
        && prop::region_no_intersect_no_vertex(&u, &cl)
        && prop::region_rect_bound_contains_point(&u, p)
        && prop::region_contains_implies_intersects(&i, &cl)
        && prop::region_no_intersect_no_vertex(&i, &cl)
        && prop::region_rect_bound_contains_point(&i, p)
}

// ─── Spec 013 FR-011: Cell's bounding rectangle over its points as directions ───

/// `Cell`'s bounding rectangle contains `face_uv_to_xyz(face, u, v)` for every `(u, v)` of its
/// u-v bound: its corners, its edges and its interior, normalised or not (P-CREG-02; the Kani
/// statement is spec 013's `cr_reg`, for the direction).
#[quickcheck]
fn region_cell_rect_contains_directions(lat: i32, lng: i32, lvl: u8, a: u16, b: u16) -> bool {
    let c = generators::cell(lat, lng, lvl);
    let uv = c.bound_uv();
    let t = |w: u16| f64::from(w) / f64::from(u16::MAX);
    let at = |lo: f64, hi: f64, s: f64| (lo + (hi - lo) * s).clamp(lo, hi);
    let (u, v) = (at(uv.x.lo, uv.x.hi, t(a)), at(uv.y.lo, uv.y.hi, t(b)));
    let r = c.rect_bound();
    [(u, v), (uv.x.lo, v), (u, uv.y.hi), (uv.x.hi, uv.y.lo)]
        .into_iter()
        .all(|(u, v)| {
            let p = s2rst::s2::coords::face_uv_to_xyz(c.face(), u, v);
            r.contains_point(Point(p)) && r.contains_point(Point(p.normalize()))
        })
}
