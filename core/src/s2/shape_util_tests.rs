// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original regression tests for [`super::shape_to_points`]: it returns a typed
//! `S2Error` for a non-point shape instead of asserting/panicking; and for the walk over two
//! indexes in [`super::visit_crossing_edge_pairs_ab`]. Written for this crate, not ported from
//! upstream S2.

use super::*;
use crate::s2::edge_vector_shape::EdgeVectorShape;
use crate::s2::shape_index::{CellRelation, RangeIterator};
use crate::s2::{Cell, CellVertex, Face, text_format};

#[test]
fn shape_to_points_accepts_point_shape() {
    let index = text_format::make_index("0:0 | 1:1 | 2:2 # #");
    let shape = index.shape(0).unwrap();
    let pts = shape_to_points(shape).expect("point shape should succeed");
    assert_eq!(pts.len(), 3);
}

#[test]
fn shape_to_points_rejects_polyline_shape() {
    let shape = text_format::make_lax_polyline("0:0, 1:0, 2:0");
    let err = shape_to_points(&shape).expect_err("polyline is not dimension 0");
    assert_eq!(err.code, S2ErrorCode::InvalidArgument);
}

#[test]
fn shape_to_points_rejects_polygon_shape() {
    let shape = text_format::make_lax_polygon("0:0, 0:1, 1:0");
    let err = shape_to_points(&shape).expect_err("polygon is not dimension 0");
    assert_eq!(err.code, S2ErrorCode::InvalidArgument);
}

/// Two indexes on face 0. In A, a cluster of short edges in child 0 splits the face cell, so that
/// A's single edge in child 3 gets all of child 3 as its index cell. B has one edge, which crosses
/// that one, in the last sixteenth of child 3. With `past_target`, A also has cells after child 3;
/// without it, child 3 is its last cell.
fn index_with_large_cell_and_small_target(past_target: bool) -> (ShapeIndex, ShapeIndex) {
    let face = CellId::from_face(Face::F0);
    let big = face.children()[3];
    let corners = Cell::from(big.children()[3].children()[3]);
    let mut a = EdgeVectorShape::new();
    let cluster = Cell::from(face.children()[0].children()[0]);
    for _ in 0..20 {
        a.add(cluster.vertex(CellVertex::UpperRight), cluster.center());
    }
    // Pulled towards the centre, so that both edges stay inside the small cell.
    let inner = |k| (corners.vertex(k) + corners.center()).normalize();
    a.add(inner(CellVertex::LowerLeft), inner(CellVertex::UpperRight));
    if past_target {
        let other = Cell::from(CellId::from_face(Face::F5));
        a.add(other.center(), other.vertex(CellVertex::LowerLeft));
    }
    let mut b = EdgeVectorShape::new();
    b.add(inner(CellVertex::LowerRight), inner(CellVertex::UpperLeft));
    let build = |shape: EdgeVectorShape| {
        let mut index = ShapeIndex::new();
        index.add(Box::new(shape));
        index.build();
        index
    };
    let (a, b) = (build(a), build(b));

    // The layout that this test is about.
    let mut it = a.iter();
    assert_eq!(it.locate_cell_id(big), CellRelation::Indexed);
    assert_eq!(it.cell_id(), big);
    let target = b.iter().cell_id();
    assert!(big.contains(target) && big < target.range_min());
    it.next();
    assert_eq!(it.done(), !past_target);
    (a, b)
}

/// A cell that contains the other index's cell can sort before it. The walk over two indexes must
/// step back to it (C++ `S2CellRangeIterator::SeekTo`) in either order of the arguments.
#[test]
fn crossings_in_a_large_cell_before_the_target_are_found() {
    for past_target in [false, true] {
        let (a, b) = index_with_large_cell_and_small_target(past_target);
        for (x, y, swapped) in [(&a, &b, false), (&b, &a, true)] {
            let mut pairs = Vec::new();
            let flow =
                visit_crossing_edge_pairs_ab(x, y, CrossingType::Interior, &mut |e, f, _| {
                    pairs.push(if swapped { (f.id, e.id) } else { (e.id, f.id) });
                    ControlFlow::Continue(())
                });
            assert!(flow.is_continue());
            let want = (ShapeEdgeId::new(0, 20), ShapeEdgeId::new(0, 0));
            assert_eq!(pairs, [want], "past_target={past_target} swapped={swapped}");
        }
    }
}

/// The same for `RangeIterator::seek_to`, also when the seek runs off the end of the index.
#[test]
fn range_iterator_steps_back_to_a_cell_that_contains_the_target() {
    for past_target in [false, true] {
        let (a, b) = index_with_large_cell_and_small_target(past_target);
        let mut it = RangeIterator::new(&a);
        it.seek_to(&RangeIterator::new(&b));
        assert!(!it.done(), "past_target={past_target}");
        assert_eq!(it.cell_id(), CellId::from_face(Face::F0).children()[3]);
    }
}
