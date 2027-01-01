// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original unit tests for [`super::Polygon`] paths not exercised by the
//! in-file test module: the `Region`/`Shape` trait plumbing (`intersects_cell`,
//! `cell_union_bound`, `subregion_bound`, `type_tag`/`encode_tagged`), the
//! nested-loop body of `is_normalized`, the many-loop decode path, the
//! `compare_loops`/`loops_approx_eq` helpers, the `Debug`/`Display`/`PartialEq`/
//! `Default` impls, and several boundary-comparison early returns. Written for
//! this crate, not ported from upstream S2.

use super::*;
use crate::s2::CellVertex;
use crate::s2::Face;
use crate::s2::LatLng;

fn p(lat: f64, lng: f64) -> Point {
    LatLng::from_degrees(lat, lng).to_point()
}

/// A single-loop axis-aligned lat/lng rectangle.
fn rect_polygon(lat_lo: f64, lng_lo: f64, lat_hi: f64, lng_hi: f64) -> Polygon {
    Polygon::from_loops(vec![Loop::new(vec![
        p(lat_lo, lng_lo),
        p(lat_lo, lng_hi),
        p(lat_hi, lng_hi),
        p(lat_hi, lng_lo),
    ])])
}

fn cell_at(lat: f64, lng: f64, level: u8) -> Cell {
    Cell::from_cell_id(CellId::from_point(&p(lat, lng)).parent_at_level(Level::new(level)))
}

// ─── Region: intersects_cell ─────────────────────────────────────────────

#[test]
fn intersects_cell_false_when_bounds_disjoint() {
    // The polygon's bound does not intersect the cell's bound: short-circuit.
    let poly = rect_polygon(0.0, 0.0, 5.0, 5.0);
    let cell = cell_at(0.0, 170.0, 5);
    assert!(!poly.intersects_cell(&cell));
}

#[test]
fn intersects_cell_true_when_cell_vertex_inside_polygon() {
    // A tiny cell deep inside a large polygon: all four cell vertices are
    // contained, so the first detection strategy fires.
    let poly = rect_polygon(-40.0, -40.0, 40.0, 40.0);
    let cell = cell_at(0.0, 0.0, 12);
    assert!(poly.intersects_cell(&cell));
}

#[test]
fn intersects_cell_true_when_polygon_vertex_inside_cell() {
    // A tiny polygon inside a huge (face-level) cell. No cell vertex is inside
    // the polygon, but the polygon's vertices are inside the cell, so the
    // second detection strategy fires.
    let poly = rect_polygon(-0.5, -0.5, 0.5, 0.5);
    let cell = Cell::from_cell_id(CellId::from_face(Face::F0));
    assert!(poly.intersects_cell(&cell));
}

#[test]
fn intersects_cell_true_on_edge_crossing_only() {
    // A thin, tall bar passes vertically through a small cell: the bar's side
    // edges enter and exit the cell. The bar's longitude band is derived from
    // the cell's own geometry so it stays strictly between the cell's corners
    // (no corner inside the bar) while spanning far past it in latitude (no bar
    // vertex inside the cell). The asserts below confirm those preconditions,
    // so the only way `intersects_cell` can return true is the edge crossing.
    let cell_id = CellId::from_point(&p(0.0, 0.0)).parent_at_level(Level::new(6));
    let cell = Cell::from_cell_id(cell_id);
    let center = LatLng::from_point(cell_id.to_point());
    let (clat, clng) = (center.lat.degrees(), center.lng.degrees());
    // Quarter of the distance from the center to the nearest corner longitude:
    // narrow enough to keep every corner outside the bar.
    let half_width = (0..4)
        .map(|i| {
            (LatLng::from_point(cell.vertex(CellVertex::ALL[i]))
                .lng
                .degrees()
                - clng)
                .abs()
        })
        .fold(f64::INFINITY, f64::min)
        * 0.25;

    let bar_verts = [
        p(clat - 30.0, clng - half_width),
        p(clat - 30.0, clng + half_width),
        p(clat + 30.0, clng + half_width),
        p(clat + 30.0, clng - half_width),
    ];
    let bar = Polygon::from_loops(vec![Loop::new(bar_verts.to_vec())]);

    for i in 0..4 {
        assert!(
            !bar.contains_point(&cell.vertex(CellVertex::ALL[i])),
            "precondition: cell vertex {i} must be outside the bar"
        );
    }
    for v in bar_verts {
        assert!(
            !cell.contains_point(v),
            "precondition: bar vertices must be outside the cell"
        );
    }

    assert!(bar.intersects_cell(&cell));
}

#[test]
fn intersects_cell_false_when_disjoint_within_overlapping_bounds() {
    // The SW triangle and a small cell in the NE corner share an overlapping
    // lat/lng bounding rectangle, but are geometrically disjoint. This forces
    // `intersects_cell` past the bound check, through both vertex-containment
    // scans and the full edge-crossing scan, to the final `false`.
    let tri = Polygon::from_loops(vec![Loop::new(vec![
        p(0.0, 0.0),
        p(0.0, 10.0),
        p(10.0, 0.0),
    ])]);
    let cell = cell_at(9.0, 9.0, 8);
    // Bounds overlap (the cell sits inside the triangle's bounding rectangle)…
    assert!(tri.bound().intersects(cell.rect_bound()));
    // …but the cell lies beyond the hypotenuse, so they do not intersect.
    assert!(!tri.intersects_cell(&cell));
}

// ─── Region: cell_union_bound and subregion_bound ────────────────────────

#[test]
fn cell_union_bound_is_nonempty() {
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let cells = poly.cell_union_bound();
    assert!(!cells.is_empty());
}

#[test]
fn subregion_bound_contains_interior_point() {
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let sub = poly.subregion_bound();
    assert!(sub.contains_point(p(5.0, 5.0)));
}

// ─── Shape: type_tag and encode_tagged ───────────────────────────────────

#[test]
fn shape_type_tag_is_one() {
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    assert_eq!(poly.type_tag(), 1);
}

#[test]
fn encode_tagged_roundtrips_as_polygon() {
    use crate::s2::encoded_s2point_vector::CodingHint;
    use crate::s2::encoding::S2Decode;
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let mut buf = Vec::new();
    poly.encode_tagged(&mut buf, CodingHint::Fast)
        .expect("encode_tagged");
    // encode_tagged delegates to encode(), so the bytes decode as a polygon.
    let back = Polygon::decode(&mut buf.as_slice()).expect("decode");
    assert_eq!(back.num_loops(), poly.num_loops());
    assert_eq!(back.num_vertices(), poly.num_vertices());
}

// ─── is_normalized: nested-loop body ─────────────────────────────────────

#[test]
fn is_normalized_true_for_shell_with_disjoint_hole() {
    // Outer CCW shell + inner CW hole that shares no vertices with the shell.
    let outer = Loop::new(vec![p(0.0, 0.0), p(0.0, 20.0), p(20.0, 20.0), p(20.0, 0.0)]);
    let mut inner = Loop::new(vec![p(5.0, 5.0), p(15.0, 5.0), p(15.0, 15.0), p(5.0, 15.0)]);
    inner.invert();
    let poly = Polygon::from_oriented_loops(vec![outer, inner]);
    assert_eq!(poly.num_loops(), 2);
    assert_eq!(poly.loop_at(1).depth(), 1);
    // The hole shares no vertex with its parent shell → normalized.
    assert!(poly.is_normalized());
}

#[test]
fn is_normalized_false_when_hole_shares_two_shell_vertices() {
    // A hole that reuses two of the shell's vertices is not normalized: a loop
    // and its parent sharing more than one vertex should be merged.
    let a = p(0.0, 0.0);
    let b = p(0.0, 20.0);
    let outer = Loop::new(vec![a, b, p(20.0, 20.0), p(20.0, 0.0)]);
    let mut inner = Loop::new(vec![a, b, p(10.0, 10.0)]);
    inner.invert();
    let poly = Polygon::from_oriented_loops(vec![outer, inner]);
    // Precondition: the inner loop nested as a depth-1 hole.
    assert_eq!(poly.num_loops(), 2);
    assert_eq!(poly.loop_at(1).depth(), 1);
    assert!(!poly.is_normalized());
}

// ─── from_oriented_loops / from_decoded_loops ────────────────────────────

#[test]
fn from_oriented_loops_empty_input_is_empty() {
    let poly = Polygon::from_oriented_loops(vec![]);
    assert!(poly.is_empty_polygon());
}

/// The result must not depend on the order of the loops. Nesting sorts them, so whether a loop
/// contained the origin at first must follow the loop, not its position. With the hole first, the
/// result used to be the complement of the polygon.
#[test]
fn from_oriented_loops_does_not_depend_on_loop_order() {
    let square = |lat: f64, lng: f64, h: f64| {
        Loop::new(vec![
            p(lat - h, lng - h),
            p(lat - h, lng + h),
            p(lat + h, lng + h),
            p(lat + h, lng - h),
        ])
    };
    let hole = |lat, lng, h| {
        let mut l = square(lat, lng, h);
        l.invert();
        l
    };
    // Two shells, the first with a hole, and an empty loop, which is dropped.
    let loops = [
        square(0.0, 0.0, 3.0),
        hole(0.0, 0.0, 1.0),
        square(0.0, 20.0, 3.0),
        Loop::empty(),
    ];
    let inside = [p(2.0, 0.0), p(0.0, 20.0)];
    let outside = [p(0.0, 0.0), p(0.0, 10.0), p(40.0, 40.0), p(0.0, 180.0)];
    let mut orders = 0;
    for i in 0..256 {
        let order = [i & 3, (i >> 2) & 3, (i >> 4) & 3, i >> 6];
        if (0..4).any(|k| !order.contains(&k)) {
            continue; // not a permutation
        }
        orders += 1;
        let poly = Polygon::from_oriented_loops(order.map(|k| loops[k].clone()).to_vec());
        assert_eq!(poly.num_loops(), 3, "{order:?}");
        assert!(inside.iter().all(|x| poly.contains_point(x)), "{order:?}");
        assert!(!outside.iter().any(|x| poly.contains_point(x)), "{order:?}");
    }
    assert_eq!(orders, 24);
}

#[test]
fn decode_many_loops_populates_cumulative_edges() {
    use crate::s2::encoding::{S2Decode, S2Encode};
    // 13 disjoint triangles → more than 12 loops → exercises the
    // cumulative_edges fast-path in from_decoded_loops.
    let loops: Vec<Loop> = (0..13)
        .map(|i| {
            let lng = f64::from(i) * 12.0 - 70.0;
            Loop::new(vec![p(0.0, lng), p(0.0, lng + 3.0), p(3.0, lng)])
        })
        .collect();
    let poly = Polygon::from_loops(loops);
    assert_eq!(poly.num_loops(), 13);
    let mut buf = Vec::new();
    poly.encode(&mut buf).expect("encode");
    let back = Polygon::decode(&mut buf.as_slice()).expect("decode");
    assert_eq!(back.num_loops(), 13);
    assert_eq!(back.num_vertices(), poly.num_vertices());
}

// ─── compare_loops / loops_approx_eq ─────────────────────────────────────

#[test]
fn compare_loops_covers_all_orderings() {
    use std::cmp::Ordering;

    // Two fixed filler vertices; only the first vertex drives the comparisons.
    let mk = |first: Point| Loop::new(vec![first, p(40.0, 0.0), p(-40.0, 0.0)]);

    let tri = mk(p(0.0, 0.0));
    let quad = Loop::new(vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0)]);
    // Different vertex counts: ordered by count.
    assert_eq!(compare_loops(&tri, &quad), Ordering::Less);
    assert_eq!(compare_loops(&quad, &tri), Ordering::Greater);

    // Identical loops compare Equal.
    assert_eq!(compare_loops(&tri, &mk(p(0.0, 0.0))), Ordering::Equal);

    // x differs (1 vs 2/sqrt(5) ≈ 0.894).
    let hi_x = mk(Point::from_coords(1.0, 0.0, 0.0));
    let lo_x = mk(Point::from_coords(2.0, 1.0, 0.0));
    assert_eq!(compare_loops(&hi_x, &lo_x), Ordering::Greater);
    assert_eq!(compare_loops(&lo_x, &hi_x), Ordering::Less);

    // Equal x, y differs (±1/sqrt(2)).
    let pos_y = mk(Point::from_coords(1.0, 1.0, 0.0));
    let neg_y = mk(Point::from_coords(1.0, -1.0, 0.0));
    assert_eq!(compare_loops(&pos_y, &neg_y), Ordering::Greater);
    assert_eq!(compare_loops(&neg_y, &pos_y), Ordering::Less);

    // Equal x and y, z differs (±1/sqrt(3)).
    let pos_z = mk(Point::from_coords(1.0, 1.0, 1.0));
    let neg_z = mk(Point::from_coords(1.0, 1.0, -1.0));
    assert_eq!(compare_loops(&pos_z, &neg_z), Ordering::Greater);
    assert_eq!(compare_loops(&neg_z, &pos_z), Ordering::Less);
}

#[test]
fn loops_approx_eq_false_for_mismatched_vertex_counts() {
    let tri = Loop::new(vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 0.0)]);
    let quad = Loop::new(vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0)]);
    assert!(!loops_approx_eq(&tri, &quad, Angle::from_degrees(1.0)));
}

#[test]
fn loops_approx_eq_matches_reversed_loop() {
    // The same quad traced in the opposite direction: no forward rotation
    // matches, so the comparison falls through to the reversed-loop pass.
    let fwd = Loop::new(vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0)]);
    let rev = Loop::new(vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)]);
    assert!(loops_approx_eq(&fwd, &rev, Angle::from_degrees(0.001)));
}

// ─── Debug / Display / PartialEq / Default ───────────────────────────────

#[test]
fn debug_format_reports_loop_and_vertex_counts() {
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let s = format!("{poly:?}");
    assert!(s.contains("Polygon"));
    assert!(s.contains("num_loops"));
    assert!(s.contains("num_vertices"));
}

#[test]
fn display_renders_nonempty_text() {
    let poly = rect_polygon(0.0, 0.0, 10.0, 10.0);
    assert!(!poly.to_string().is_empty());
}

#[test]
fn partial_eq_matches_equal_method() {
    let a = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let b = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let c = rect_polygon(0.0, 0.0, 20.0, 20.0);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn default_polygon_is_empty() {
    let poly = Polygon::default();
    assert!(poly.is_empty_polygon());
    assert_eq!(poly, Polygon::empty());
}

// ─── Boundary / equality early returns for mismatched loop counts ─────────

#[test]
fn boundary_and_equality_false_for_different_loop_counts() {
    let one = rect_polygon(0.0, 0.0, 10.0, 10.0);
    let two = Polygon::from_loops(vec![
        Loop::new(vec![p(0.0, 0.0), p(0.0, 5.0), p(5.0, 0.0)]),
        Loop::new(vec![p(20.0, 20.0), p(20.0, 25.0), p(25.0, 20.0)]),
    ]);
    let tol = Angle::from_degrees(1.0);
    assert!(!one.boundary_approx_eq(&two, tol));
    assert!(!one.boundary_near(&two, tol));
    assert!(!one.equal(&two));
    assert!(!one.boundary_equals(&two));
}

// ─── Shape contract: interior on the left of every edge ───────────────────
//
// Generalized guards for the hole-orientation fix (BUG.md §2, Phase 5): the
// polygon Shape views must present hole-loop edges reversed (C++
// `oriented_vertex` semantics) so the polygon interior is on the left of
// every edge, and the two Shape impls (`Shape for Polygon` and the internal
// indexed `PolygonShape`) must agree exactly.

fn rect_loop(lat_lo: f64, lng_lo: f64, lat_hi: f64, lng_hi: f64) -> Loop {
    Loop::new(vec![
        p(lat_lo, lng_lo),
        p(lat_lo, lng_hi),
        p(lat_hi, lng_hi),
        p(lat_hi, lng_lo),
    ])
}

/// A set of polygons exercising every loop role: plain shell, shell+hole,
/// shell with two holes, and a nested shell/hole/island (depths 0/1/2).
fn shape_contract_polygons() -> Vec<Polygon> {
    vec![
        rect_polygon(0.0, 0.0, 20.0, 20.0),
        Polygon::from_loops(vec![
            rect_loop(0.0, 0.0, 20.0, 20.0),
            rect_loop(4.0, 4.0, 16.0, 16.0),
        ]),
        Polygon::from_loops(vec![
            rect_loop(0.0, 0.0, 20.0, 20.0),
            rect_loop(2.0, 2.0, 8.0, 8.0),
            rect_loop(11.0, 11.0, 18.0, 17.0),
        ]),
        Polygon::from_loops(vec![
            rect_loop(0.0, 0.0, 20.0, 20.0),
            rect_loop(3.0, 3.0, 17.0, 17.0),
            rect_loop(7.0, 7.0, 13.0, 13.0),
        ]),
    ]
}

/// Asserts the Shape contract for one polygon view: every edge has the
/// polygon interior strictly on its left, each chain is a closed cycle, and
/// `chain_edge` is consistent with `edge`.
fn check_shape_contract(poly: &Polygon, shape: &dyn Shape) {
    assert_eq!(shape.num_edges(), poly.num_vertices());
    assert_eq!(shape.num_chains(), poly.num_loops());

    for chain_id in 0..shape.num_chains() {
        let chain = shape.chain(chain_id);
        for offset in 0..chain.length {
            let e = shape.edge(chain.start + offset);

            // chain_edge agrees with the flat edge numbering.
            let ce = shape.chain_edge(chain_id, offset);
            assert_eq!(e.v0, ce.v0);
            assert_eq!(e.v1, ce.v1);

            // The chain is a closed cycle: this edge ends where the next
            // (cyclically) begins.
            let next = shape.chain_edge(chain_id, (offset + 1) % chain.length);
            assert_eq!(e.v1, next.v0, "chain {chain_id} broken at {offset}");

            // Interior-on-left: displace the edge midpoint slightly toward
            // the left of the directed edge (n = v0 × v1 points left) and
            // slightly toward the right; only the left probe is contained.
            // Test geometry keeps all boundaries >= 1 degree apart, so a
            // ~0.06 degree displacement cannot reach another boundary.
            let n = e.v0.0.cross(e.v1.0).normalize();
            let m = (e.v0.0 + e.v1.0).normalize();
            let eps = 1e-3;
            let left = Point::from_coords(m.x + eps * n.x, m.y + eps * n.y, m.z + eps * n.z);
            let right = Point::from_coords(m.x - eps * n.x, m.y - eps * n.y, m.z - eps * n.z);
            assert!(
                poly.contains_point(&left),
                "interior must be on the LEFT of chain {chain_id} edge {offset}"
            );
            assert!(
                !poly.contains_point(&right),
                "exterior must be on the RIGHT of chain {chain_id} edge {offset}"
            );
        }
    }
}

#[test]
fn shape_edges_keep_interior_on_left_for_holes_and_islands() {
    for poly in shape_contract_polygons() {
        check_shape_contract(&poly, &poly);
    }
}

#[test]
fn indexed_polygon_shape_satisfies_the_same_contract() {
    for poly in shape_contract_polygons() {
        let indexed = PolygonShape::from_polygon(&poly);
        check_shape_contract(&poly, &indexed);
    }
}

#[test]
fn polygon_shape_impls_agree_edge_for_edge() {
    for poly in shape_contract_polygons() {
        let indexed = PolygonShape::from_polygon(&poly);
        assert_eq!(poly.num_edges(), indexed.num_edges());
        assert_eq!(poly.num_chains(), indexed.num_chains());
        assert_eq!(poly.dimension(), indexed.dimension());
        assert_eq!(
            poly.reference_point().contained,
            indexed.reference_point().contained
        );
        for e in 0..poly.num_edges() {
            let a = poly.edge(e);
            let b = indexed.edge(e);
            assert_eq!(a.v0, b.v0, "edge {e} v0 differs between Shape impls");
            assert_eq!(a.v1, b.v1, "edge {e} v1 differs between Shape impls");
            assert_eq!(
                poly.chain_position(e).chain_id,
                indexed.chain_position(e).chain_id
            );
            assert_eq!(
                poly.chain_position(e).offset,
                indexed.chain_position(e).offset
            );
        }
    }
}

/// Randomized version: grid-aligned shells with 0–2 disjoint holes. All
/// coordinates are >= 1 degree apart, keeping the left/right probes valid.
#[test]
fn shape_contract_holds_for_randomized_polygons_with_holes() {
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    let mut rng = StdRng::seed_from_u64(0x5333_7001);
    for _ in 0..50 {
        let lat0 = f64::from(rng.random_range(-40..20i32));
        let lng0 = f64::from(rng.random_range(-60..40i32));
        let h = f64::from(rng.random_range(12..28i32));
        let w = f64::from(rng.random_range(12..28i32));
        let mut loops = vec![rect_loop(lat0, lng0, lat0 + h, lng0 + w)];

        let num_holes = rng.random_range(0..=2u32);
        if num_holes >= 1 {
            // First hole in the SW quadrant of the shell interior.
            let s = f64::from(rng.random_range(2..5i32));
            loops.push(rect_loop(
                lat0 + 1.0,
                lng0 + 1.0,
                lat0 + 1.0 + s,
                lng0 + 1.0 + s,
            ));
        }
        if num_holes == 2 {
            // Second hole in the NE quadrant, disjoint from the first.
            let s = f64::from(rng.random_range(2..5i32));
            loops.push(rect_loop(
                lat0 + h - 1.0 - s,
                lng0 + w - 1.0 - s,
                lat0 + h - 1.0,
                lng0 + w - 1.0,
            ));
        }

        let poly = Polygon::from_loops(loops);
        check_shape_contract(&poly, &poly);
        let indexed = PolygonShape::from_polygon(&poly);
        check_shape_contract(&poly, &indexed);
    }
}

// ─── Boolean-op generalizations (BUG.md §2 fixes) ─────────────────────────

/// Generalizes C++ `IntersectionPreservesLoopOrder` (and the lexicon
/// singleton-encoding fix behind it): intersecting a polygon with a container
/// that strictly contains it must reproduce the polygon *exactly* — same
/// loops, same order, same starting vertex per loop. Exactness relies on the
/// boolean-op output carrying input-edge attribution so that
/// `Graph::canonicalize_loop_order` restores the input rotation.
#[test]
fn intersection_with_container_preserves_polygon_exactly() {
    use crate::s2::text_format::polygon_to_string;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    let mut rng = StdRng::seed_from_u64(0x1337_c0de);

    let container = rect_polygon(-40.0, -60.0, 40.0, 60.0);
    for _ in 0..40 {
        let lat0 = f64::from(rng.random_range(-30..0i32));
        let lng0 = f64::from(rng.random_range(-50..20i32));
        let h = f64::from(rng.random_range(10..25i32));
        let w = f64::from(rng.random_range(10..25i32));
        let mut loops = vec![rect_loop(lat0, lng0, lat0 + h, lng0 + w)];
        // Up to two holes with distinct sizes (keeps loop ordering by area
        // deterministic).
        if rng.random_bool(0.8) {
            loops.push(rect_loop(lat0 + 1.0, lng0 + 1.0, lat0 + 4.0, lng0 + 5.0));
        }
        if rng.random_bool(0.5) {
            loops.push(rect_loop(
                lat0 + h - 3.0,
                lng0 + w - 3.0,
                lat0 + h - 1.0,
                lng0 + w - 1.0,
            ));
        }
        let poly = Polygon::from_loops(loops);

        let result = Polygon::intersection(&mut poly.clone(), &mut container.clone());
        assert_eq!(
            polygon_to_string(&poly),
            polygon_to_string(&result),
            "intersection with a container must preserve the polygon exactly"
        );
    }
}

/// Generalizes the robust-predicate fix: boolean ops on randomized
/// near-degenerate sliver pairs (vertex separations down to ~1e-15, like the
/// `test_bug*` inputs) must uphold the `GraphEdgeClipper` invariants — in debug
/// builds the `multiplicity`/`lo <= hi` `debug_assert`s are active, so simply
/// completing without panicking is the check — and any non-empty output must
/// be a valid polygon.
#[test]
fn boolean_ops_on_near_degenerate_slivers_uphold_invariants() {
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    let mut rng = StdRng::seed_from_u64(0xde9e_4e7a);

    for iter in 0..150 {
        // Random base point and tangent frame.
        let base = LatLng::from_degrees(
            rng.random_range(-80.0..80.0f64),
            rng.random_range(-179.0..179.0f64),
        )
        .to_point();
        let e1 = crate::s2::ortho(base).0.normalize();
        let e2 = base.0.cross(e1).normalize();

        // A thin sliver triangle: long direction s, thin direction t.
        let s = 10f64.powf(rng.random_range(-7.0..-4.0f64));
        let t = s * 10f64.powf(rng.random_range(-8.0..-2.0f64));
        let sliver = |dx: f64, dy: f64| {
            let mk = |a: f64, b: f64| {
                let v = base.0 + e1 * (a + dx) + e2 * (b + dy);
                Point::from_coords(v.x, v.y, v.z)
            };
            Loop::new(vec![mk(0.0, 0.0), mk(s, 0.0), mk(s * 0.5, t)])
        };

        // Second sliver: nearly coincident with the first — offset by a few
        // ULP-scale increments, mimicking the regression inputs.
        let jitter = 10f64.powf(rng.random_range(-15.5..-13.0f64));
        let a = Polygon::from_loops(vec![sliver(0.0, 0.0)]);
        let b = Polygon::from_loops(vec![sliver(jitter, -jitter)]);

        for op in 0..4 {
            let mut x = a.clone();
            let mut y = b.clone();
            let out = match op {
                0 => Polygon::union(&mut x, &mut y),
                1 => Polygon::intersection(&mut x, &mut y),
                2 => Polygon::difference(&mut x, &mut y),
                _ => Polygon::symmetric_difference(&mut x, &mut y),
            };
            if !out.is_empty_polygon() {
                assert!(
                    out.find_validation_error().is_none(),
                    "iter {iter} op {op}: boolean op produced an invalid polygon"
                );
            }
        }
    }
}

// ─── Region: interior coverings and holes (spec 017, SC-003) ─────────────────────────────────────

/// No cell of an interior covering meets a hole, however small the hole is. The corner test that
/// `contains_cell` used to make missed a hole that lies inside a cell.
#[test]
fn interior_covering_avoids_a_small_hole() {
    use crate::s1::Angle;
    use crate::s2::region_coverer::RegionCoverer;
    use crate::s2::testing::{make_regular_points, random_point, sample_point_from_cap};
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};

    let mut rng = StdRng::seed_from_u64(17);
    let mut with_cells = 0;
    for case in 0..1000 {
        let center = random_point(&mut rng);
        let radius = 10.0_f64.powf(rng.random_range(-4.0..-0.3));
        let near = Cap::from_center_angle(center, Angle::from_radians(0.5 * radius));
        let hole_center = sample_point_from_cap(&mut rng, &near);
        let hole_radius = radius * 10.0_f64.powf(rng.random_range(-4.0..-2.0));
        let ring = |c, r, n| Loop::new(make_regular_points(c, Angle::from_radians(r), n));
        let hole = ring(hole_center, hole_radius, 8);
        let shell = ring(center, radius, rng.random_range(8..40));
        let polygon = Polygon::from_loops(vec![shell, hole.clone()]);
        assert_eq!(polygon.num_loops(), 2);

        let covering = RegionCoverer::new()
            .max_cells(rng.random_range(8..40))
            .interior_covering(&polygon);
        with_cells += usize::from(!covering.is_empty());
        for &id in covering.cell_ids() {
            let cell = Cell::from_cell_id(id);
            assert!(!hole.intersects_cell(&cell), "case {case}: {id:?}");
            assert!(!cell.contains_point(hole_center), "case {case}: {id:?}");
        }
    }
    assert!(with_cells > 900, "only {with_cells} coverings have a cell");
}

// ─── Order of the loops (spec 017, FR-020) ───────────────────────────────────────────────────────

/// Checks the law of the order: the parent of loop `k` is the nearest earlier loop whose depth is
/// one less, and contains loop `k`; the loops from `k + 1` to `last_descendant(k)` are exactly
/// those inside loop `k`.
fn check_order(p: &Polygon) {
    let inside = |i: usize, k: usize| {
        let (outer, inner) = (p.loop_at(k), p.loop_at(i));
        i != k && outer.contains_point(&inner.vertex(0)) && !inner.contains_point(&outer.vertex(0))
    };
    for k in 0..p.num_loops() {
        let depth = p.loop_at(k).depth();
        let around: Vec<usize> = (0..p.num_loops()).filter(|&i| inside(k, i)).collect();
        assert_eq!(depth as usize, around.len(), "loop {k}");
        match p.parent(k) {
            None => assert_eq!(depth, 0, "loop {k}"),
            Some(parent) => {
                assert!(parent < k && around.contains(&parent), "loop {k}: {parent}");
                assert_eq!(p.loop_at(parent).depth(), depth - 1, "loop {k}");
                assert!((parent + 1..k).all(|i| p.loop_at(i).depth() >= depth));
            }
        }
        let last = p.last_descendant(k);
        for i in 0..p.num_loops() {
            assert_eq!(k < i && i <= last, inside(i, k), "loops {i} and {k}");
        }
    }
}

fn square(lat: f64, lng: f64, half: f64) -> Loop {
    Loop::new(vec![
        p(lat - half, lng - half),
        p(lat - half, lng + half),
        p(lat + half, lng + half),
        p(lat + half, lng - half),
    ])
}

#[test]
fn loops_are_in_depth_first_order() {
    use rand::rngs::StdRng;
    use rand::seq::SliceRandom;
    use rand::{RngExt, SeedableRng};

    fn nest(rng: &mut StdRng, at: (f64, f64), half: f64, levels: u32, out: &mut Vec<Loop>) {
        out.push(square(at.0, at.1, half));
        if levels > 0 {
            for side in [-0.45, 0.45].into_iter().take(rng.random_range(0..3)) {
                let at = (at.0 + side * half, at.1 + side * half);
                let half = half * rng.random_range(0.2..0.4);
                nest(rng, at, half, levels - 1, out);
            }
        }
    }

    let mut rng = StdRng::seed_from_u64(17);
    for _ in 0..500 {
        let mut loops = Vec::new();
        for i in 0..rng.random_range(1..5) {
            let (half, levels) = (rng.random_range(2.0..7.0), rng.random_range(0..4));
            nest(
                &mut rng,
                (0.0, 20.0 * f64::from(i)),
                half,
                levels,
                &mut loops,
            );
        }
        let n = loops.len();
        loops.extend((0..rng.random_range(0..3)).map(|_| Loop::empty()));
        loops.shuffle(&mut rng);
        let polygon = Polygon::from_loops(loops);
        assert_eq!(polygon.num_loops(), n);
        check_order(&polygon);
    }
}

/// `is_normalized` compares each loop with its parent, so with the wrong parent it missed a hole
/// that shares two vertices with its shell.
#[test]
fn is_normalized_finds_the_parent_with_a_second_shell_present() {
    let shell = square(0.0, 0.0, 5.0);
    let mut vertices = shell.vertices()[..2].to_vec();
    vertices.push(p(0.0, 0.0));
    let hole = Loop::new(vertices);
    for loops in [
        vec![shell.clone(), square(0.0, 20.0, 5.0), hole.clone()],
        vec![square(0.0, 20.0, 5.0), hole.clone(), shell.clone()],
        vec![hole, shell, square(0.0, 20.0, 5.0)],
    ] {
        assert!(!Polygon::from_loops(loops).is_normalized());
    }
}

/// Polygons with two shells and a hole in each, encoded by release 0.5.2 with both shells first. The
/// lossless format keeps that order, and `from_loops` corrects it. Decoding the compressed format
/// nests the loops again, which corrects it at once.
#[test]
fn polygons_encoded_in_the_old_order_decode_and_can_be_corrected() {
    use crate::s2::encoding::S2Decode;

    const LOSSLESS: &str = "\
        010101040000000103000000e2337cca8fe9ef3f6c573c9b60c2aabf0ec9ef48c7cbaabfe2337cca\
        8fe9ef3f6c573c9b60c2aa3f0ec9ef48c7cbaabf1de612edc5f4ef3f00000000000000000ec9ef48\
        c7cbaa3f000000000001d739de9e50d8aabf16ec7bf3e9ceaa3fd7eb7bf3e9ceaabfd7eb7bf3e9ce\
        aa3f0103000000a0f3e5f04f8fee3f4234fe36a7afd23f0ec9ef48c7cbaabff332d4fe706aed3fdf\
        08a427f7f8d83f0ec9ef48c7cbaabfc72054836907ee3fb86a0e79fadbd53f0ec9ef48c7cbaa3f00\
        0000000001d439de9e50d8aabf16ec7bf3e9ceaa3f0dc7770c3bfdd23f02c25689f5b0d93f010300\
        0000b4825f3c81fdef3f27dcf7c958de91bf1edd892b0bdf91bfb4825f3c81fdef3f27dcf7c958de\
        913f1edd892b0bdf91bf8aaff597c0feef3f00000000000000001edd892b0bdf913f000100000001\
        9314e403f9df91bfb99d52a246df913f389d52a246df91bf389d52a246df913f01030000000e41cb\
        2a8240ee3fa3fadcd54bd5d43f1edd892b0bdf91bf3afcf4ddb9deed3f3bd1b7319beed63f1edd89\
        2b0bdf91bf69367f1dca10ee3f8cd0e7f7cde2d53f1edd892b0bdf913f0001000000019314e403f9\
        df91bfb89d52a246df913fb41ac2e02339d53f5a6e0cb50c75d73f01d739de9e50d8aabf16ec7bf3\
        e9ceaa3fd7eb7bf3e9ceaabf02c25689f5b0d93f";
    const COMPRESSED: &str = "\
        041e04041894a105ca0dc3f303948895a895a0d120b9cd97fdb5e4f361b3cd97fdb5e4f361000000\
        0418d4915b5bd43af206c29adade97c0d70ab5caf29f9dc0f74e9fcaf29f9dc0f74e0000000418bf\
        c57f0ff00cff0384888480d08ac40289c88ec0f09fcc0783c88ec0f09fcc07000001041842a1221e\
        004cfb06befcccc3fdae900299f8cc96d5eab00793f8cc96d5eab007000001";
    let decode = |hex: &str| {
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
            .collect();
        Polygon::decode(&mut bytes.as_slice()).expect("decode")
    };
    let depths = |p: &Polygon| p.loops().iter().map(Loop::depth).collect::<Vec<_>>();
    let check_points = |polygon: &Polygon| {
        for lng in [0.0, 20.0] {
            assert!(polygon.contains_point(&p(-2.0, lng)));
            assert!(!polygon.contains_point(&p(-0.5, lng)));
        }
    };

    let old = decode(LOSSLESS);
    assert_eq!(depths(&old), [0, 0, 1, 1]);
    check_points(&old);
    let new = Polygon::from_loops(old.loops().to_vec());
    assert_eq!(depths(&new), [0, 1, 0, 1]);
    check_order(&new);
    check_points(&new);

    let compressed = decode(COMPRESSED);
    assert_eq!(depths(&compressed), [0, 1, 0, 1]);
    check_order(&compressed);
    check_points(&compressed);
}

/// The bound comes from the index, as upstream's (spec 017, F6). From the bounding cap, the empty
/// polygon had four cells.
#[test]
fn cell_union_bound_of_the_special_polygons() {
    assert!(Polygon::empty().cell_union_bound().is_empty());
    let mut full = Polygon::full().cell_union_bound();
    full.sort_unstable();
    assert_eq!(full, Face::ALL.map(CellId::from_face));
}

/// The work of a covering does not grow with the vertices (spec 017, SC-004), as for a loop: see
/// `s2loop_tests.rs`. Without its loops, the polygon has only its index.
#[test]
fn covering_work_does_not_grow_with_the_vertices() {
    use crate::s2::region_coverer::RegionCoverer;
    use crate::s2::testing::{
        CountingShape, bulging_ring, check_work_does_not_grow, covering_work,
    };

    let work = [1_000, 100_000].map(|n| {
        let mut polygon = Polygon::from_loops(vec![Loop::new(bulging_ring(n))]);
        let coverer = RegionCoverer::new();
        let expected = [
            coverer.covering(&polygon),
            coverer.interior_covering(&polygon),
        ];
        let shape = PolygonShape::from_polygon(&polygon);
        let (index, edges_read) = CountingShape::index(Box::new(shape));
        polygon.index = index;
        polygon.loops.clear();
        covering_work(&polygon, &edges_read, &expected)
    });
    check_work_does_not_grow(work[0], work[1]);
}
