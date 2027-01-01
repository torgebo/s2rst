// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original tests for [`super::Loop`] as a [`Region`] (specs/017-region-covering-parity, F2 and
//! FR-005). Written for this crate, not ported from upstream S2.

use super::*;
use crate::s2::region_coverer::RegionCoverer;
use crate::s2::{CellUnion, LatLng, Polygon};

fn coverings(region: &dyn Region) -> [CellUnion; 2] {
    let coverer = RegionCoverer::new();
    [coverer.covering(region), coverer.interior_covering(region)]
}

/// Upstream's answers for the special loops and polygons, from
/// `specs/017-region-covering-parity/probe/cpp/full_empty.cc`.
#[test]
fn full_and_empty_regions_have_six_or_no_cells() {
    let faces = CellUnion::whole_sphere();
    let full: [&dyn Region; 2] = [&Loop::full(), &Polygon::full()];
    for region in full {
        for covering in coverings(region) {
            assert_eq!(covering, faces);
        }
    }
    let empty: [&dyn Region; 2] = [&Loop::empty(), &Polygon::empty()];
    for region in empty {
        for covering in coverings(region) {
            assert!(covering.is_empty(), "{covering:?}");
        }
    }
}

/// The full loop's index has a cell for each face, all inside; the empty loop's has none.
#[test]
fn index_of_the_full_loop_has_six_cells() {
    let count = |l: &Loop| {
        let mut it = l.index.iter();
        let mut n = 0;
        while !it.done() {
            assert!(it.cell_id().is_face());
            n += 1;
            it.next();
        }
        n
    };
    assert_eq!(count(&Loop::full()), 6);
    assert_eq!(count(&Loop::empty()), 0);
}

/// Inverting the empty loop gives a loop that behaves as `Loop::full()`, and the reverse.
#[test]
fn inverted_special_loops_cover_as_new_ones() {
    let mut l = Loop::empty();
    l.invert();
    assert_eq!(coverings(&l), coverings(&Loop::full()));
    l.invert();
    assert_eq!(coverings(&l), coverings(&Loop::empty()));
}

/// A notch that enters a cell through one side: all four corners of the cell are inside the loop,
/// and the cell is not.
#[test]
fn cell_with_a_notch_between_its_corners_is_not_contained() {
    let p = |lat, lng| LatLng::from_degrees(lat, lng).to_point();
    let id = CellId::from_point(&p(10.0, 10.0)).parent_at_level(crate::s2::coords::Level::new(5));
    let cell = Cell::from_cell_id(id);
    let c = LatLng::from_point(cell.center());
    let (lat, lng) = (c.lat.degrees(), c.lng.degrees());
    let square = [
        p(lat - 5.0, lng - 5.0),
        p(lat - 5.0, lng + 5.0),
        p(lat + 5.0, lng + 5.0),
        p(lat + 5.0, lng - 5.0),
    ];
    let whole = Loop::new(square.to_vec());
    assert!(whole.contains_cell(&cell));

    let mut vertices = square[..3].to_vec();
    vertices.extend([
        p(lat + 5.0, lng + 0.1),
        p(lat, lng),
        p(lat + 5.0, lng - 0.1),
    ]);
    vertices.push(square[3]);
    let notched = Loop::new(vertices);
    for v in CellVertex::ALL {
        assert!(notched.contains_point(&cell.vertex(v)));
    }
    assert!(!notched.contains_cell(&cell));
    assert!(notched.intersects_cell(&cell));
    assert!(!Polygon::from_loops(vec![notched]).contains_cell(&cell));
}

/// The work of a covering does not grow with the vertices (spec 017, SC-004). The cell tests used
/// to go through all of them. The loop's own list is taken away first: with only the index left, a
/// cell test that still goes through the list gives another covering.
#[test]
fn covering_work_does_not_grow_with_the_vertices() {
    use crate::s2::testing::{
        CountingShape, bulging_ring, check_work_does_not_grow, covering_work,
    };

    let work = [1_000, 100_000].map(|n| {
        let mut l = Loop::new(bulging_ring(n));
        let expected = coverings(&l);
        let (index, edges_read) = CountingShape::index(Box::new(LoopShape {
            vertices: std::mem::take(&mut l.vertices),
            origin_inside: l.origin_inside,
        }));
        l.index = index;
        covering_work(&l, &edges_read, &expected)
    });
    check_work_does_not_grow(work[0], work[1]);
}
