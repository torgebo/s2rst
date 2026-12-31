// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Differential test of polygon operations against C++, on random overlapping polygons, some
//! with a hole or a second shell. The rows of `tests/data/cpp_polygon_ops_vectors.csv` come from
//! `tools/refgen-cpp/generate_polygon_ops.cc`; no C++ is needed here.
//!
//! `visit_crossing_edge_pairs_ab` used to skip a large index cell when the other index's cell
//! lay in its second half. Its crossings were lost, and the operations returned an empty or
//! wrong polygon (or, with debug assertions, panicked).
//!
//! `Polygon::from_oriented_loops` used to return the complement for some orders of the loops. The
//! loops and vertices were right; only the area shows it.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use s2rst::s2::crossing_edge_query::CrossingType;
use s2rst::s2::shape_util::visit_crossing_edge_pairs_ab;
use s2rst::s2::{CellId, Loop, Polygon};

const VECTORS: &str = include_str!("data/cpp_polygon_ops_vectors.csv");

/// Areas are sums over triangles, so they may differ in the last bits.
const MAX_AREA_ERROR: f64 = 1e-14;

fn parse_polygon(field: &str) -> Polygon {
    let loops = field.split('/').map(|l| {
        let vertices = l.split(';').map(|id| {
            let id = u64::from_str_radix(id, 16).expect("a hex cell id");
            CellId(id).to_point()
        });
        Loop::new(vertices.collect())
    });
    Polygon::from_loops(loops.collect())
}

/// The number of distinct pairs of edges of `a` and `b` that cross or share a vertex.
fn count_crossings(a: &Polygon, b: &Polygon) -> usize {
    let mut pairs = BTreeSet::new();
    let flow = visit_crossing_edge_pairs_ab(
        a.shape_index(),
        b.shape_index(),
        CrossingType::All,
        &mut |x, y, _| {
            pairs.insert((x.id, y.id));
            ControlFlow::Continue(())
        },
    );
    assert!(flow.is_continue());
    pairs.len()
}

/// Describes the difference between `got` and the C++ result `loops;vertices;area`, if any.
fn difference(got: &Polygon, want: &str) -> Option<String> {
    let fields: Vec<&str> = want.split(';').collect();
    let loops: usize = fields[0].parse().expect("loops");
    let vertices: usize = fields[1].parse().expect("vertices");
    let area: f64 = fields[2].parse().expect("area");
    let same = got.num_loops() == loops
        && got.num_vertices() == vertices
        && (got.area() - area).abs() <= MAX_AREA_ERROR;
    (!same).then(|| {
        format!(
            "{};{};{:e}, C++ {want}",
            got.num_loops(),
            got.num_vertices(),
            got.area()
        )
    })
}

/// Calls `check` with each row's two polygons and its remaining fields, and fails with all the
/// differences it returns.
fn check_rows(check: impl Fn(&mut Polygon, &mut Polygon, &[&str]) -> Vec<String>) {
    let mut rows = 0;
    let mut failures = Vec::new();
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        assert_eq!(f.len(), 7, "row {rows}");
        let (mut a, mut b) = (parse_polygon(f[0]), parse_polygon(f[1]));
        for failure in check(&mut a, &mut b, &f[2..]) {
            failures.push(format!("row {rows}: {failure}"));
        }
    }
    assert_eq!(rows, 1000);
    assert!(
        failures.is_empty(),
        "{} differences from C++:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn crossing_edge_pairs_match_cpp() {
    check_rows(|a, b, fields| {
        let want: usize = fields[0].parse().expect("crossings");
        let got = count_crossings(a, b);
        if got == want {
            Vec::new()
        } else {
            vec![format!("{got} crossings, C++ {want}")]
        }
    });
}

#[test]
fn polygon_operations_match_cpp() {
    check_rows(|a, b, fields| {
        let results = [
            ("intersection", Polygon::intersection(a, b)),
            ("union", Polygon::union(a, b)),
            ("difference", Polygon::difference(a, b)),
            ("symmetric_difference", Polygon::symmetric_difference(a, b)),
        ];
        results
            .iter()
            .zip(&fields[1..])
            .filter_map(|((name, got), want)| Some(format!("{name} {}", difference(got, want)?)))
            .collect()
    });
}
