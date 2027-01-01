# Research: Coverings That Match Upstream

Spec: [spec.md](spec.md). Programs: [probe/README.md](probe/README.md). All measurements were made
on 2026-12-31, on the maintainer's workstation, against the C++ build at `37a4501`, with a
prototype of every change in a scratch copy (`probe/draft-fix.patch`).

## R0: The prototype's results

| Check | As released | Prototype |
|-------|------------:|----------:|
| Coverings, 7 kinds of region (20,000 results) | 5,895 differ | 0 |
| Coverings, cell bounds, cell and point tests, 13 kinds (36,000) | 4,869 differ | 0 |
| Shape-index cells (3,000 indexes) | 508 differ | 0 |
| Buffered bounds that miss part of the region (3,000) | 92 | 0 |
| Rectangle bounds, 13 kinds (2,600) | 1 differs | 0 |
| Polygon intersection, union, difference (4,500) | 72 differ, in 24 of 1,500 pairs | 0 |
| K2: spec 015's rectangle coverings (3,000) | 75 differ | 0 |
| K10: spec 008's cap coverings (836) | 38 differ | 0 |
| Core tests (3,759, `QUICKCHECK_TESTS=100`) | pass | 1 fails: K10's pinned 38 |

**The finished code gives the prototype's numbers**: every check above was run again on it (T027), with
0 differences each, and so were 2,000 polygons with nested loops and the results of operations on them
(0). K2's 3,000 rectangle coverings are 0 too, with spec 015's survey program pointed at this branch.
K2's own entry is closed when spec 015 is merged.

The Python and WebAssembly suites have not been run on the prototype. Their tests assert sizes and
kinds of coverings, not particular cells (read, not run). On the finished code they pass, after one
correction: see SC-007 below.

Cap bounds differ from C++ for `Rect` and for every type whose cap comes from its rectangle: 1,400
of 2,600, all of them in the seven kinds that use `Rect::cap_bound`. That is the documented widening
(U-016) and stays.

## R1: Crossing pairs between two indexes (F8, FR-018)

**Done** on `tb/crossing-seek/1` (4735672), as decided here.

**Decision:** in `shape_util::visit_crossing_edge_pairs_ab`, replace the two plain seeks with
upstream's `SeekTo`, by walking the indexes with the existing `CellRangeIterator`, as upstream does.
Correct `shape_index::RangeIterator::seek_to` in the same commit.

**Rationale:** when the cells of A and B do not overlap, upstream seeks to the start of the other
cell and then steps back once if the *previous* cell contains it
(`s2cell_range_iterator.h:228–241`). The library only seeks. An index cell's id lies in the middle
of its range, so a large cell that contains the target can sort before it and be skipped, with all
its crossings. `S2BooleanOperation` then builds inconsistent output, and `Polygon`'s wrapper turns
the error into an empty polygon.

- `cell_range_iterator.rs:115` already has the right form.
- `shape_index.rs:932` (`RangeIterator`, public, not used in the library) steps back only when the
  iterator is not at the end. Upstream also does so at the end.
- Fixed alone, on the released code: 0 of 4,500 operations differ, and all core tests pass. So the
  commit can be released by itself.

**Alternatives:** a private helper in `shape_util.rs` (what the prototype does): a third copy of
code that has now been wrong twice.

**Not changed:** `Polygon::operation_with_snap` still returns an empty polygon on an error, silently.
Upstream's `InitToOperation` logs it, and stops the program in debug builds
(`s2polygon.cc:946–954`). That silence is why F8 went unseen; reporting the error is a follow-up.

## R2: Shape-index cells (F5, FR-008)

**Decision:** `PaddedCell::shrink_to_fit`: the level is `30 − (bit width − 1)`, as in
`s2padded_cell.cc:164–166`.

**Rationale:** the library omits the `− 1`. When all edges fit in one descendant of the face cell,
the index starts one level too high. If that cell has few enough edges it stays, and the index has
one coarser cell than upstream.

**Order matters.** With F5 but not F8, the 1,500 query rows differ in 2: pair 1142 becomes right and
pair 979 becomes wrong. With F8 first, F5 changes **0 of 1,500** rows (each has 90 point tests, 60
distances, 3 relations and 3 polygon operations). F5 alone passes all core tests.

**Encoded indexes:** the encoding stores the cells, and decoding does not recompute them, so older
data still decodes. A test pins one encoding made before the change.

**Proof or test?** The level arithmetic is checked by a property test: the result contains the
padded rectangle, and none of its children does. The C++ reference covers the rest. A Kani proof
would need the u-v projection, a known heavy case (spec 004), for one subtraction.

## R3: The coverer (F1, F3; FR-001, FR-002)

**Decision:** `Coverer::result` becomes a plain `Vec<CellId>`, normalised once at the end.
`fast_covering` calls `canonicalize_covering` on the region's cell bound. `normalize_covering` is
then unused and is removed.

**Rationale:** both are upstream's (`s2region_coverer.cc:148, 298, 333–337`). `canonicalize_covering`
already exists, is upstream's in full, and is tested. The initial candidates use `fast_covering`
with `max_cells` of at most 4, so F3 reaches every covering. Pushing also removes a copy and sort of
the whole result for each cell.

**Equal priorities:** upstream leaves the order to `std::priority_queue`. `BinaryHeap` gave the same
order as the C++ build (libstdc++) in every case, so K2's hypothesis is refuted and nothing changes.
Rust does not promise that order. The reference results guard it.

## R4: Cell tests and bound of `Loop` and `Polygon` (F2, F6; FR-003, FR-004)

**Decision:** both types answer `contains_cell` and `intersects_cell` through `ShapeIndexRegion`
over their own index. `Polygon::cell_union_bound` does too. `Loop::cell_union_bound` keeps the cap,
as upstream's does.

**Rationale:** upstream's `S2Polygon` does exactly this (`s2polygon.cc:668–702`). `S2Loop` has its
own copy of the same tests (`s2loop.cc:495–535`), whose answers agreed with `ShapeIndexRegion`'s on
every case. One implementation is enough.

**Cost** (`max_cells = 8`): a polygon with 100,000 vertices takes 6.3 µs instead of 70,347; with
1,000 vertices, 5.1 µs. The ratio is 1.2 (SC-004 allows 2).

## R5: The full loop (FR-005)

**Decision:** `LoopShape::num_chains` returns 1 for the full loop, and `Loop::full()` builds its
index.

**Rationale:** upstream's full loop has one chain and no edges, which is how an index knows a full
shape. The library's private `LoopShape` reports 0 chains, and `Loop::full()` never builds the
index, so the index is empty and R4 would find nothing (6 cells became 0). With both changes the full
and empty loop and polygon give upstream's results in all six checks.

**Cost:** `Loop::full()` takes 0.6 µs.

**Alternatives:** an early return for full loops in the two cell tests. It works, but leaves
`Loop::shape_index()` of a full loop empty, where upstream's has six cells (FR-008).

## R6: The buffered region's bound (F4, FR-006)

**Decision:** `MIN_WIDTH.max_level(radius)` in place of `min_level(radius)`.

**Rationale:** upstream uses `GetLevelForMinValue`, which is `max_level` here. `min_level` gives a
level whose cells can be narrower than the radius, so a cell's neighbours need not reach far enough.
No other use of `min_level` in the library has this pattern (searched).

## R7: The latitude bound (F7, FR-019)

**Decision:** `(x² + y²).sqrt()` in place of `hypot` in `latlng_rect_bounder.rs`.

**Rationale:** upstream's expression. `hypot` is slightly more accurate, but differs in the last bit.
The bound's margin of 3 ε covers either.

## R8: The interior covering of a polyline (FR-017)

**Decision:** a new provided method on the trait `Region`:

```rust
/// Whether the region can contain a cell at all. …
fn may_contain_cells(&self) -> bool { true }
```

`Polyline` returns `false`. `RegionCoverer::interior_covering` returns the empty union in that case,
after its level check.

**Rationale:** the coverer sees only `&dyn Region`. A provided method leaves every existing signature
and every user's `Region` valid (FR-016), and is named for the fact, not for the coverer. The result
is upstream's: a polyline contains no cell, so no candidate ever becomes part of the result.

| 1,000 km line | Interior | Ordinary |
|---------------|---------:|---------:|
| 2 vertices | 0.02 µs | 122 µs |
| 1,000 vertices | 0.02 µs | 8,866 µs |

**Alternatives:** testing the type with `Any` needs `'static`, which `ShapeIndexRegion<'_>` is not.
Asking the region whether it contains the six face cells does not decide it. Extending the method to
`PointRegion`, or to indexes and unions of polylines, was not asked for (spec, Assumptions).

## R9: Reference results (FR-009)

**Decision:** one generator, `tools/refgen-cpp/generate_covering.cc`; one file,
`core/tests/data/cpp_covering_vectors.csv`; one test, `core/tests/cpp_covering_diff.rs`. The format
is in [contracts/reference-vectors.md](contracts/reference-vectors.md). Budget: 4 MB.

- **Layers** are separate sections, so a failure names its layer.
- **Vertices are leaf-cell centres**, written as one cell id (17 bytes, against 51 for three
  `f64`). In the probe the inputs were 90 % of the compact size. A cell's centre needs only
  arithmetic and a square root, so it is the same bit for bit on every platform.
- **Long coverings** (over 24 cells) are written as a count and a 64-bit hash.
- **Estimate:** at about 20 vertices per shape and 260 bytes of results, about 0.8 KB a row, or 2.4
  MB for 3,000 rows.

**Alternatives:** raw coordinates for all rows: the probe's files are 21 to 28 MB. Regenerating the
inputs in Rust from a seed: needs `sin` and `cos`, which differ between platforms.

## R10: Laws without a reference (FR-010, FR-011)

**Decision:** in `trait_property_tests.rs`, instantiate the existing `Region` laws for the types
that lack them, and add two laws:

- *A covering contains the region's points*: for a sampled point in the region, some cell of the
  covering contains it (the closed form, as the existing law for the bound).
- *An interior covering lies inside*: for each cell, sampled points of it are in the region. It asks
  the point test, not `contains_cell`, because F2 was a wrong `contains_cell`.

Upstream's recursive `CheckCovering` is ported as a test helper for the coverer. Agreement of `Loop`,
`Polygon` and `ShapeIndexRegion` on one shape is a further property. For F8, the crossings found
through two indexes are compared with a search of all pairs, on random overlapping polygons; the
existing helpers in `shape_util.rs` do that for fixed grids only.

**Rationale:** spec, "Which correctness methods fit".

## R11: Sensitivity (FR-012, SC-006)

**Decision:** undo each fix alone, once, when the work is complete, and record which test fails in
this file. Not added to the weekly mutant campaign.

**Rationale:** that campaign is for proofs, and takes hours of CI. These are ordinary tests that run
on every change.

**Result** (T026): 10 of 10. The core library's tests, `trait_property_tests`, `cpp_covering_diff`,
`cpp_polygon_ops_diff` and `cpp_cap_diff` were run with each fix undone.

| Undone | Reference results that fail | Laws and unit tests that fail |
|--------|-----------------------------|-------------------------------|
| F1 | `COVERINGS`, `cpp_cap_diff` | random regions (`CheckCovering`) |
| F2 | `COVERINGS`, `REGION_CELL_TESTS` | interior covering lies inside; loop, polygon and index agree; small hole; notch; random regions |
| F3 | `COVERINGS` | random regions |
| F4 | `COVERINGS`, `REGION_BOUNDS` | bounds and coverings contain points; buffered bound |
| F5 | `COVERINGS`, `INDEX_CELLS`, `REGION_BOUNDS` | upstream's `ShrinkToFit`; children that meet the rectangle; the old encoded index |
| F6 | `COVERINGS`, `REGION_BOUNDS` | special polygons |
| F7 | `REGION_BOUNDS` | latitude bits |
| F8 | `crossing_edge_pairs`, `polygon_operations` | crossings against all pairs; two in `shape_util_tests` |
| F9 | `polygon_operations`, `POLYGON_NESTING` | independence of loop order |
| F10 | `POLYGON_NESTING` | depth-first order; `is_normalized`; the old encoded polygon |

## R12: Benchmarks (FR-015)

**Decision:** add `loop` and `polygon` coverings at 1,000 and 100,000 vertices to
`core/benches/region_coverer.rs`, with construction outside the measured part. Record instruction
counts before and after for `region_coverer`, `shape_index_region`, `shape_index`,
`boolean_operation` and `loop_polygon`.

**Rationale:** the existing loop benchmarks go up to 256 vertices and include construction, which
hides the covering's growth. Principle V names instruction counts as the measure.

## R13: The order of a polygon's loops (F10, FR-020)

**Decision:** `Polygon::init_nesting` becomes upstream's `InsertLoop` and `InitLoops`
(`s2polygon.cc:297–351`): insert each loop under the most nested loop that contains it, move that
loop's children which lie inside the new one, then number the tree depth first. Empty loops are
removed as upstream does, by moving the last loop into the gap, which affects the order.

**Rationale:** `parent` and `last_descendant` read the hierarchy from the order, as upstream's do. The
library sorts by depth, which puts all shells first. A hole then seems to belong to the last shell.

- `is_normalized` compares a hole with its parent. A hole that shares two vertices with its shell is
  reported as normalized (wrong) once the polygon has a second shell.
- `invert` moves the inverted shell's descendants by `last_descendant`. It then gives other depths
  than upstream. Whether a loop is a shell or a hole stays right, so areas do too.

**Measured** with a prototype (`probe/draft-fix-nesting.patch`, on `tb/crossing-seek/1`) and
`probe/cpp/nesting.cc`: 2,000 pairs of polygons with loops nested up to three levels deep, shuffled.

| Polygon | Order or hierarchy differs, before | After |
|---------|-----------------------------------:|------:|
| As built | 1,199 | 0 |
| Intersection | 975 | 0 |
| Union | 1,506 | 0 |
| Difference | 1,237 | 0 |
| Inverted | 1,199 (848 in depths too) | 0 |

All 3,957 core tests pass with it, so no test pins the old order. The prototype does not remove empty
loops in upstream's way yet; the Python and WebAssembly suites have not run with it.

**Encoded polygons:** encoding keeps the order, and decoding trusts it, as upstream does. Data from
C++ is right already. Data written by earlier releases of this library decodes with the old order;
`Polygon::from_loops(p.loops().to_vec())` corrects it. Sorting while decoding was rejected: it would
change valid data from C++.

*Corrected during implementation:* this holds for the lossless format. The compressed format, used
when most vertices are centres of cells, has always been decoded with `from_loops`, which nests the
loops again. So old data in that format is in upstream's order as soon as it is decoded, and valid
data keeps its order, since nesting loops that are in depth-first order changes nothing. That
decoder is left as it is.

**Evidence:** a section `POLYGON_NESTING` of 400 rows, appended to `cpp_polygon_ops_vectors.csv`
(existing rows stay byte-identical), and a law: every loop's parent contains it, and no loop between
the two does.

**Alternatives:** computing `parent` by containment instead of by order: slower, and the order would
still differ from C++. Keeping the old order and adding a second accessor: two hierarchies.

## Measured during implementation

**Before any change** (T003): `probe/counts-before.txt`, instruction counts of six benches.

**Rows of the reference file that differ before any change** (T006):

| Section | Rows | Differences |
|---------|-----:|------------:|
| `INDEX_CELLS` | 600 | 102 |
| `REGION_BOUNDS` | 650 | 136 |
| `REGION_CELL_TESTS` | 650 | 36 |
| `COVERINGS` | 1,300 | 907 |

With the complete prototype, all four sections match. The file is 1.5 MB.

**After F5, F4 and F2**: `INDEX_CELLS` 0, `REGION_CELL_TESTS` 0, `REGION_BOUNDS` 100, `COVERINGS`
760 differences. The second needs no other fix, so it is tested from F2 on.

**`POLYGON_NESTING`** (T013): 737 of 1,200 comparisons differ before F10, and none after.

**Rows that fail when one fix alone is undone** (T016), of the 3,200 rows; a row counts once per
test:

| Fix undone | `INDEX_CELLS` | `REGION_BOUNDS` | `REGION_CELL_TESTS` | `COVERINGS` |
|------------|--------------:|----------------:|--------------------:|------------:|
| F1 | | | | 378 |
| F2 | | | 36 | 161 |
| F3 | | | | 226 |
| F4 | | 10 | | 21 |
| F5 | 102 | 49 | | 63 |
| F6 | | 99 | | 172 |
| F7 | | 1 | | |

F7 has one row without a hand-made case. Its unit test has eight more edges with C++'s bits, so the
generator did not need to change.

**Instruction counts** (T022): `probe/counts-before.txt` and `probe/counts-after.txt`.

| Bench | Before | After |
|-------|-------:|------:|
| Loop, 1,000 vertices | 3,832,302 | 63,470 |
| Loop, 100,000 vertices | 353,243,274 | 71,529 |
| Polygon, 1,000 vertices | 5,764,606 | 42,612 |
| Polygon, 100,000 vertices | 547,035,618 | 48,303 |
| Polyline of 1,000 km, ordinary covering | 64,441,979 | 64,414,611 |
| Polyline of 1,000 km, interior covering | not measured | 48 |

Of the other 79 benches in these six files, none costs over 1 % more. The coverings of 64-vertex and
fractal polygons cost 40 to 46 % less, and building the index of a polyline 2 to 4 % less.

The other 41 bench files were run on 2027-01-01, on `master` (`fed4c1d`) and on this branch: 299
benches, in the same two files of counts. 33 cost over 1 % less, up to 64 % (`cell_index`, which covers
caps). Four cost over 1 % more, none over 2 %: `nesting_query_chain_depth_20` (1.75 %),
`polygon_decode_64v` (1.46 %), `convex_hull_10_points` (1.44 %) and `add_latlng_as_latlng_1000`
(1.12 %). The last is F7: about six more instructions per point for upstream's square root. The causes
of the other three were not traced.

## Success criteria (2027-01-01)

| Criterion | Met | Evidence |
|-----------|-----|----------|
| SC-001 | yes | `cpp_covering_diff`: 3,200 rows, 0 differ; probes 0 of 56,000 and 0 of 3,000. `cap_bound` is not in the file, because of U-016 |
| SC-002 | yes | probe: 0 of 3,000; `cell_union_bound_contains_the_buffer`: 2,000 regions |
| SC-003 | yes | `interior_covering_avoids_a_small_hole`: 1,000 polygons |
| SC-004 | yes | 1.13 times, for loops and polygons, of one shape. `covering_work_does_not_grow_with_the_vertices` (loop and polygon) guards it in CI, which runs no benches: the same number of cell tests, none of which reads more than one index cell's edges, or the shape's own vertices |
| SC-005 | yes | `region_*_all_types`; 50 rows or more of each type |
| SC-006 | yes | 10 of 10 (R11) |
| SC-007 | yes, with one more change | all parts of `make test` pass. Besides K10, one Python test changed: see below |
| SC-008 | yes | 48 instructions against 64 million |
| SC-009 | yes | 0 of 1,500 pairs differ, and 0 of the 1,000 committed |
| SC-010 | yes | 0 of 2,000, and 0 of the 400 committed |

**The Python test** (SC-007): `test_interior_covering_runs` asserted that an interior covering has at
most one cell more than the ordinary one. That is not true: for its cap, C++ gives 14 and 20 cells, and
so does the library now. The test now checks those two numbers, and that each cell is inside.
