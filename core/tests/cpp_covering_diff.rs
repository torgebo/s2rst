// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Differential test of shape indexes, `RegionCoverer` and all 12 `Region` types against C++
//! (specs/017-region-covering-parity). The rows of `tests/data/cpp_covering_vectors.csv` come from
//! `tools/refgen-cpp/generate_covering.cc`, whose README describes them; no C++ is needed here.
//!
//! Everything is compared exactly, layer by layer: a covering depends on the cell tests and
//! bounds, and those of loops, polygons and indexes on the cells of a shape index. Read the first
//! failing section first.

use s2rst::r1;
use s2rst::s1::{self, ChordAngle};
use s2rst::s2::lax_polygon::LaxPolygon;
use s2rst::s2::lax_polyline::LaxPolyline;
use s2rst::s2::point_region::PointRegion;
use s2rst::s2::point_vector::PointVector;
use s2rst::s2::polyline::Polyline;
use s2rst::s2::region_coverer::RegionCoverer;
use s2rst::s2::region_intersection::RegionIntersection;
use s2rst::s2::region_union::RegionUnion;
use s2rst::s2::shape_index::ShapeIndex;
use s2rst::s2::shape_index_buffered_region::ShapeIndexBufferedRegion;
use s2rst::s2::shape_index_region::ShapeIndexRegion;
use s2rst::s2::{
    Cap, Cell, CellId, CellUnion, Level, LevelMod, Loop, Point, Polygon, Rect, Region,
};

const CSV: &str = include_str!("data/cpp_covering_vectors.csv");

/// Lists of more cells than this are written as a count and a hash.
const MAX_LISTED: usize = 24;

fn section(name: &str) -> Vec<Vec<&'static str>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in CSV.lines() {
        if let Some(header) = line.strip_prefix("# ") {
            inside = header == name;
        } else if inside {
            rows.push(line.split(',').collect());
        }
    }
    assert!(!rows.is_empty(), "section {name} is empty or missing");
    rows
}

fn hex(text: &str) -> u64 {
    u64::from_str_radix(text, 16).expect("16 hex digits")
}

fn real(text: &str) -> f64 {
    f64::from_bits(hex(text))
}

fn list<T>(text: &str, separator: char, parse: impl Fn(&str) -> T) -> Vec<T> {
    text.split_terminator(separator).map(parse).collect()
}

fn vertex(text: &str) -> Point {
    CellId(hex(text)).to_point()
}

fn chain(text: &str) -> Vec<Point> {
    list(text, ';', vertex)
}

/// `ids` as the generator writes them.
fn cells(ids: &[CellId]) -> String {
    if ids.len() > MAX_LISTED {
        let bytes = ids.iter().flat_map(|id| id.0.to_le_bytes());
        let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        return format!("#{}:{hash:016x}", ids.len());
    }
    let ids: Vec<String> = ids.iter().map(|id| format!("{:016x}", id.0)).collect();
    ids.join(";")
}

fn parse_index(text: &str) -> ShapeIndex {
    let mut index = ShapeIndex::new();
    for shape in text.split_terminator('|') {
        let (kind, chains) = shape.split_once(':').expect("a kind of shape");
        match kind {
            "P" => index.add(Box::new(PointVector::new(chain(chains)))),
            "L" => index.add(Box::new(LaxPolyline::new(chain(chains)))),
            "G" => index.add(Box::new(LaxPolygon::from_loops_owned(list(
                chains, '/', chain,
            )))),
            _ => panic!("unknown shape {kind}"),
        };
    }
    index.build();
    index
}

fn parse_cap(text: &str) -> Cap {
    match text {
        "empty" => Cap::empty(),
        "full" => Cap::full(),
        _ => {
            let (center, length2) = text.split_once(';').expect("centre and radius");
            Cap::from_center_chord_angle(vertex(center), ChordAngle::from_length2(real(length2)))
        }
    }
}

fn parse_loop(text: &str) -> Loop {
    match text {
        "empty" => Loop::empty(),
        "full" => Loop::full(),
        _ => Loop::new(chain(text)),
    }
}

/// Calls `f` with the region that the row describes.
fn with_region<T>(kind: &str, text: &str, f: impl FnOnce(&dyn Region) -> T) -> T {
    let members = || -> Vec<Box<dyn Region>> {
        let (l, cap) = text.split_once('|').expect("a loop and a cap");
        vec![Box::new(parse_loop(l)), Box::new(parse_cap(cap))]
    };
    match kind {
        "cap" => f(&parse_cap(text)),
        "rect" => {
            let b = list(text, ';', real);
            f(&Rect::new(
                r1::Interval::new(b[0], b[1]),
                s1::Interval::new(b[2], b[3]),
            ))
        }
        "cell" => f(&Cell::from(CellId(hex(text)))),
        "cell_union" => f(&CellUnion::from_cell_ids(list(text, ';', |id| {
            CellId(hex(id))
        }))),
        "point" => f(&PointRegion::new(vertex(text))),
        "polyline" => f(&Polyline::new(chain(text))),
        "loop" => f(&parse_loop(text)),
        "polygon" => match text {
            "empty" => f(&Polygon::empty()),
            "full" => f(&Polygon::full()),
            _ => f(&Polygon::from_loops(list(text, '/', parse_loop))),
        },
        "union" => f(&RegionUnion::from_regions(members())),
        "intersection" => f(&RegionIntersection::from_regions(members())),
        "index" => f(&ShapeIndexRegion::new(&parse_index(text))),
        "buffered" => {
            let (index, length2) = text.split_once('@').expect("an index and a radius");
            let radius = ChordAngle::from_length2(real(length2));
            f(&ShapeIndexBufferedRegion::new(&parse_index(index), radius))
        }
        _ => panic!("unknown region {kind}"),
    }
}

/// Runs `check` on each row of the section. It returns a pair (this library's result, C++'s) for
/// each thing compared. Fails with the number of differences and the first ones.
fn compare(
    name: &str,
    rows: usize,
    check: impl Fn(&[&str]) -> Vec<(&'static str, String, String)>,
) {
    let section = section(name);
    assert_eq!(section.len(), rows, "{name}");
    let mut failures = Vec::new();
    for (i, row) in section.iter().enumerate() {
        for (what, got, want) in check(row) {
            if got != want {
                let kind = if name == "INDEX_CELLS" { "" } else { row[0] };
                failures.push(format!("row {}: {kind} {what}: {got}, C++ {want}", i + 1));
            }
        }
    }
    let shown = &failures[..failures.len().min(40)];
    assert!(
        failures.is_empty(),
        "{name}: {} differences from C++, the first of them:\n{}",
        failures.len(),
        shown.join("\n")
    );
}

#[test]
fn index_cells_match_cpp() {
    compare("INDEX_CELLS", 600, |row| {
        let index = parse_index(row[0]);
        let (mut ids, mut edges) = (Vec::new(), Vec::new());
        let mut it = index.iter();
        while let Some(cell) = it.index_cell() {
            ids.push(it.cell_id());
            edges.push(cell.num_edges().to_string());
            it.next();
        }
        vec![
            ("cells", cells(&ids), row[1].to_string()),
            ("edges", edges.join(";"), row[2].to_string()),
        ]
    });
}

#[test]
fn region_bounds_match_cpp() {
    compare("REGION_BOUNDS", 650, |row| {
        with_region(row[0], row[1], |region| {
            let r = region.rect_bound();
            let bits =
                [r.lat.lo, r.lat.hi, r.lng.lo, r.lng.hi].map(|x| format!("{:016x}", x.to_bits()));
            vec![
                (
                    "cell_union_bound",
                    cells(&region.cell_union_bound()),
                    row[2].to_string(),
                ),
                ("rect_bound", bits.join(";"), row[3].to_string()),
            ]
        })
    });
}

#[test]

fn region_cell_tests_match_cpp() {
    compare("REGION_CELL_TESTS", 650, |row| {
        with_region(row[0], row[1], |region| {
            let tests = list(row[2], ';', |test| {
                let id = test.split(':').next().expect("a cell id");
                let cell = Cell::from(CellId(hex(id)));
                format!(
                    "{id}:{}{}",
                    u8::from(region.contains_cell(&cell)),
                    u8::from(region.intersects_cell(&cell))
                )
            });
            vec![("cell tests", tests.join(";"), row[2].to_string())]
        })
    });
}

#[test]
fn coverings_match_cpp() {
    compare("COVERINGS", 1300, |row| {
        let o = list(row[2], ';', |x| x.parse::<u8>().unwrap_or(u8::MAX));
        let max_cells = row[2].split(';').next().map(str::parse);
        let coverer = RegionCoverer::new()
            .max_cells(max_cells.expect("options").expect("a number"))
            .min_level(Level::new(o[1]))
            .max_level(Level::new(o[2]))
            .level_mod(LevelMod::new(o[3]));
        with_region(row[0], row[1], |region| {
            let result = |c: CellUnion| cells(c.cell_ids());
            vec![
                (
                    "covering",
                    result(coverer.covering(region)),
                    row[3].to_string(),
                ),
                (
                    "interior covering",
                    result(coverer.interior_covering(region)),
                    row[4].to_string(),
                ),
                (
                    "fast covering",
                    result(coverer.fast_covering(region)),
                    row[5].to_string(),
                ),
            ]
        })
    });
}
