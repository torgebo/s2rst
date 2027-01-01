# Probe: coverings against upstream (2026-12-31)

Throwaway programs behind the spec's numbers. Upstream is `google/s2geometry` at `37a4501`
(library sources as upstream's `8d5c2a8`), built `Release`; the library is at `8b54095`.
The C++ programs write their cases (inputs as the bits of each `f64`, results as cell ids) and
the Rust programs read them and compare exactly.

| C++ | Rust | What it compares |
|-----|------|------------------|
| `gen_coverings.cc` | `cmp_coverings.rs` | 7,000 regions of 7 kinds; covering, interior covering, fast covering |
| `gen_all_types.cc` | `cmp_all_types.rs` | 5,200 regions of 13 kinds (all 12 types); the same, and each region's cell bound, cell tests and point test |
| `gen_index_buffered.cc` | `cmp_index_buffered.rs` | 3,000 shape indexes: their cells, their region's bound, the buffered region's bound, and whether that bound covers the region |
| `full_empty.cc` | `full_empty.rs` | the full and empty loop and polygon |
| `bench.cc` | `bench.rs` | time of one covering, by number of vertices |
| `gen_bounds.cc` | `cmp_bounds.rs` | 2,600 regions of 13 kinds: cap and rectangle bounds |
| `boolean_ops.cc` | `queries.rs`, `compare_boolean.py` | 1,500 pairs of polygons: point, distance and relation queries, and intersection, union, difference |
| `nesting.cc` | `nesting.rs` | 2,000 pairs of polygons with nested loops: order, depth, parent and last descendant, as built, inverted, and in operations (F10; `draft-fix-nesting.patch`, which applies to `tb/crossing-seek/1`) |
| — | `polyline_interior.rs` | cost of a polyline's interior covering, by maximum level |
| — | `hole.rs` | an interior covering over a hole (F2) |

`draft-fix.patch` is the prototype of all eight findings and FR-017 (research R1 to R9). It passes
every comparison here and all core tests but K10's pinned count. It has no tests, documentation or
cleanup, so it is a starting point, not the change.

Mismatches in `cmp_coverings`, of 20,000 results, as the spec's findings are fixed one after another:

| State | Mismatches |
|-------|-----------|
| As released | 5,895 |
| F1 | 4,577 |
| F1, F2, F6 | 1,155 |
| F1, F2, F3, F6 | 149 |
| F1 to F6 | 0 |

`cmp_all_types`: 4,869 of 36,000 as released, 235 with F1, F2, F3 and F6, 0 with F1 to F6.
