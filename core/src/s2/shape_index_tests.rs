// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original regression tests for [`super::ShapeIndex`] (specs/002-formal-verify-cell-union,
//! defect D-002; specs/017-region-covering-parity, F5). Written for this crate, not ported from
//! upstream S2.

use super::*;
use crate::s2::LatLng;
use crate::s2::cell_range_iterator::CellRangeIterator;
use crate::s2::contains_point_query::{ContainsPointQuery, VertexModel};
use crate::s2::lax_polygon::LaxPolygon;
use crate::s2::lax_polyline::LaxPolyline;
use crate::s2::text_format::make_loop;

/// The index cells of `index`, in order.
fn index_cells(index: &ShapeIndex) -> Vec<CellId> {
    let mut it = CellRangeIterator::new(index);
    let mut ids = Vec::new();
    while !it.done() {
        ids.push(it.id());
        it.next();
    }
    ids
}

/// D-002: the ranges skipped while building the index (C++
/// `MutableS2ShapeIndex::SkipCellRange`) must become exactly the cells of
/// `S2CellUnion::FromBeginEnd(begin, end)`. With a wrong range covering, the index of a
/// polygon whose interior is almost the whole sphere got overlapping cells and gaps.
#[test]
fn skipped_ranges_give_disjoint_cells_without_gaps() {
    // Clockwise loops: the sphere minus a small hole. (lat, lng) of the hole's corner.
    let holes = [
        ("35:45, 35.5:45, 35.5:45.5, 35:45.5", (35.0, 45.0)),
        (
            "40:-73.9, 40.001:-73.9, 40.001:-73.899, 40:-73.899",
            (40.0, -73.9),
        ),
    ];
    for (text, (hole_lat, hole_lng)) in holes {
        let l = make_loop(text);
        let mut index = ShapeIndex::new();
        index.add(Box::new(LaxPolygon::from_loops(&[l.vertices()])));
        index.build();
        let cells = index_cells(&index);
        for w in cells.windows(2) {
            assert!(
                w[0].range_max() < w[1].range_min(),
                "{text}: index cells {:?} and {:?} overlap",
                w[0],
                w[1]
            );
        }
        // Every point well away from the hole is inside the polygon, so some index cell
        // must contain it.
        for lat in (-85..=85).step_by(5) {
            for lng in (-180..180).step_by(5) {
                let (lat, lng) = (f64::from(lat), f64::from(lng));
                if (lat - hole_lat).abs() < 3.0 && (lng - hole_lng).abs() < 3.0 {
                    continue;
                }
                let leaf = CellId::from_point(&LatLng::from_degrees(lat, lng).to_point());
                assert!(
                    cells.iter().any(|c| c.contains(leaf)),
                    "{text}: no index cell contains ({lat}, {lng})"
                );
            }
        }
    }
}

/// An index encoded by release 0.5.2 still decodes, with the cell that was stored. That release
/// started one level higher than upstream does; a new index of the same shapes has a smaller cell.
#[test]
fn index_encoded_before_the_shrink_to_fit_fix_decodes() {
    const BYTES: &str = "\
        2a104c7e05010118f0342621fb08ef3fc4d11975a8e3c53fa43bbe7d1a3ac63f1efa755352efee3f\
        f131c9d2700dc83f42852d7e1a3ac63f85fe655352efee3fe6ef986d8fd1c53f7c42a5de6d6cc83f\
        0410a31d6907f2efee3fcac3942080efc63fe14034647e53c73fa30341f413dbee3fcaf0849a7dc4\
        c73fad90df8b4734c83fe0081408051300020000";
    let bytes: Vec<u8> = (0..BYTES.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&BYTES[i..i + 2], 16).expect("hex"))
        .collect();
    let index = ShapeIndex::decode_from_reader(&mut bytes.as_slice()).expect("decode");
    assert_eq!(index_cells(&index), [CellId(0x1400_0000_0000_0000)]);
    assert_eq!(index.num_shape_ids(), 2);

    // The triangle (10,10), (10,11), (11,10), and a polyline across its long side.
    let p = |lat, lng| CellId::from_point(&LatLng::from_degrees(lat, lng).to_point()).to_point();
    let mut query = ContainsPointQuery::new(&index, VertexModel::SemiOpen);
    assert!(query.contains(p(10.2, 10.2)));
    assert!(!query.contains(p(10.8, 10.8)));
    assert!(!query.contains(p(-40.0, 100.0)));

    let mut fresh = ShapeIndex::new();
    fresh.add(Box::new(LaxPolygon::from_loops(&[&[
        p(10.0, 10.0),
        p(10.0, 11.0),
        p(11.0, 10.0),
    ]])));
    fresh.add(Box::new(LaxPolyline::new(vec![
        p(10.5, 10.5),
        p(10.9, 10.9),
    ])));
    fresh.build();
    let cells = index_cells(&fresh);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].level(), 2, "{:?}", cells[0]);
}
