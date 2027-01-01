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
//!
//! `Polygon` used to keep its loops in order of depth, where C++ puts each loop before those inside
//! it. `parent` and `last_descendant` rely on that order.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use s2rst::s2::crossing_edge_query::CrossingType;
use s2rst::s2::shape_util::visit_crossing_edge_pairs_ab;
use s2rst::s2::{CellId, Loop, Polygon};

const VECTORS: &str = include_str!("data/cpp_polygon_ops_vectors.csv");

/// The rows of one section of the file, which starts at the line `# name`.
fn section(name: &str) -> impl Iterator<Item = &'static str> {
    VECTORS
        .lines()
        .skip_while(move |l| l.strip_prefix("# ") != Some(name))
        .skip(1)
        .take_while(|l| !l.starts_with('#'))
}

/// Areas are sums over triangles, so they may differ in the last bits.
const MAX_AREA_ERROR: f64 = 1e-14;

fn parse_loops(field: &str) -> Vec<Loop> {
    let parse = |l: &str| {
        if l == "empty" {
            return Loop::empty();
        }
        let vertices = l.split(';').map(|id| {
            let id = u64::from_str_radix(id, 16).expect("a hex cell id");
            CellId(id).to_point()
        });
        Loop::new(vertices.collect())
    };
    field.split('/').map(parse).collect()
}

fn parse_polygon(field: &str) -> Polygon {
    Polygon::from_loops(parse_loops(field))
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
    for line in section("POLYGON_OPS") {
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

/// The loops of `p` in the notation of the file, `position:depth:parent:last_descendant` each.
fn nesting(p: &Polygon, loops: &[Loop]) -> String {
    let vertices = |l: &Loop| {
        l.vertices()
            .iter()
            .map(|&v| CellId::from_point(&v))
            .collect()
    };
    let input: Vec<BTreeSet<CellId>> = loops.iter().map(vertices).collect();
    let describe = |k: usize| {
        let l = p.loop_at(k);
        let of_k = vertices(l);
        let position = input
            .iter()
            .position(|v| *v == of_k)
            .expect("a loop of the input");
        let parent = p.parent(k).map_or(-1, |i| i as i64);
        format!("{position}:{}:{parent}:{}", l.depth(), p.last_descendant(k))
    };
    (0..p.num_loops())
        .map(describe)
        .collect::<Vec<_>>()
        .join(";")
}

#[test]
fn polygon_nesting_matches_cpp() {
    let mut rows = 0;
    let mut failures = Vec::new();
    for line in section("POLYGON_NESTING") {
        rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        let loops = parse_loops(f[0]);
        let mut p = Polygon::from_loops(loops.clone());
        let nested = nesting(&p, &loops);

        // The loops of odd depth are the holes; `from_oriented_loops` takes them clockwise.
        let mut oriented = loops.clone();
        for loop_text in f[1].split(';') {
            let n: Vec<usize> = loop_text
                .split(':')
                .take(2)
                .map(|x| x.parse().expect("n"))
                .collect();
            if n[1] % 2 == 1 {
                oriented[n[0]].invert();
            }
        }
        let oriented = nesting(&Polygon::from_oriented_loops(oriented), &loops);
        p.invert();
        let inverted = nesting(&p, &loops);

        let got = [
            ("nested", nested),
            ("oriented", oriented),
            ("inverted", inverted),
        ];
        for ((name, got), want) in got.iter().zip(&f[1..]) {
            if got != want {
                failures.push(format!("row {rows}, {name}: {got}, C++ {want}"));
            }
        }
    }
    assert_eq!(rows, 400);
    assert!(
        failures.is_empty(),
        "{} differences from C++, the first of them:\n{}",
        failures.len(),
        failures[..failures.len().min(10)].join("\n")
    );
}
