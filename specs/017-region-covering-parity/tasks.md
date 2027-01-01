---

description: "Task list for coverings that match upstream (spec 017)"
---

# Tasks: Coverings That Match Upstream, for Every Region Type

**Input**: `specs/017-region-covering-parity/` (plan, spec, research R0–R13, data-model, contracts,
quickstart, probe).

**Tests**: the spec requires them (FR-009 to FR-012). Each fix has a test, written first and seen to
fail on the code before the fix.

**Rules for every task**

- **Commits.** One per task marked **Commit**, local only; nothing is pushed. Every commit passes the
  core tests. Commits that change results are marked breaking (`!`).
- **Prototype.** `probe/draft-fix.patch` and `probe/draft-fix-nesting.patch` hold every code fix. Both
  apply together after F8 and F9 with `git apply --exclude=core/src/s2/shape_util.rs` (checked
  2026-12-31). Take the hunks a task needs, then add documentation and tidy up. They are a starting
  point, not the change.
- **Tests.** New unit tests go in `core/src/s2/<module>_tests.rs`, declared in the module with
  `#[cfg(test)] #[path = "…"]`. Original test files carry the two-line SPDX header.
- **Signatures.** No existing public signature changes (FR-016).
- **Reference files** are only ever written by their generators. Each run's output is byte-identical.
- **Undoing a fix** to see a test fail is done in a scratch copy, never in this tree.
- Leave the untracked `specs/015-exact-rect-cell-test/` alone.

| Story | Priority | Phase |
|-------|----------|-------|
| US1 coverings are correct | P1 | 3 |
| US2 every region type gives upstream's coverings | P1 | 4 |
| US3 cost does not grow with the vertices | P2 | 5 |
| US4 the evidence lasts | P2 | 6 |

## Phase 1: Setup

- [X] T001 Check that `master` holds F8 and F9 (`0cdbbf8` and `fed4c1d` on `master`, or
  the same changes under other ids: `cargo test -p s2rst --test cpp_polygon_ops_diff` passes there
  and compares areas). If it does not, stop and ask the maintainer to merge that branch. Then create
  the local branch `tb/017-frm/1` from `master` and commit `specs/017-region-covering-parity/`.
  **Commit.**
- [X] T002 Extend `core/benches/region_coverer.rs` (research R12): coverings of a `Loop` and of a
  `Polygon` with 1,000 and with 100,000 vertices, `max_cells` 8, and the interior and the ordinary
  covering of a 1,000 km `Polyline`. Construction and `build()` of the index go in the benchmark's
  `setup`, outside the measured part. The interior polyline case cannot finish before T021, so add
  it there. **Commit.**
- [X] T003 Record instruction counts of the unchanged code for the benches `region_coverer`,
  `shape_index_region`, `shape_index`, `boolean_operation`, `loop_polygon` and `polygon`, in a new
  section "Measured" of `specs/017-region-covering-parity/research.md`. Keep the raw output in the
  session's scratch directory.

## Phase 2: Foundational

**Blocks every story**: the reference results are the main evidence, and the region types will answer
from their index, so the index must be right first.

- [X] T004 Write `tools/refgen-cpp/generate_covering.cc` to `contracts/reference-vectors.md`: sections
  `INDEX_CELLS` (600 rows), `REGION_BOUNDS` (650), `REGION_CELL_TESTS` (650 regions, 16 cells each)
  and `COVERINGS` (1,300), for the 12 kinds, at least 50 rows each. Start from
  `probe/cpp/gen_all_types.cc` and `gen_index_buffered.cc`. In particular:
  - vertices are leaf-cell centres, written as the cell's id; lists over 24 cells are written as
    `#count:hash` (64-bit FNV-1a over the ids' little-endian bytes);
  - fixed seed, and its own uniform function, as in `generate_polygon_ops.cc`, since
    `std::uniform_real_distribution` differs between standard libraries;
  - every item under "Rows that must be present", the full and empty shapes included;
  - interior coverings of polylines use a maximum level of 12;
  - polygons are checked with `IsValid()`, and invalid ones are skipped.

  Add it to `tools/refgen-cpp/CMakeLists.txt` and give it a section in `tools/refgen-cpp/README.md`
  with the row formats and the version of google/s2geometry used.
- [X] T005 Generate `core/tests/data/cpp_covering_vectors.csv`. Two runs are identical, and the file is
  at most 4 MB. If it is larger, lower the vertices per shape before the number of rows.
- [X] T006 Write `core/tests/cpp_covering_diff.rs`: a parser for the format, one constructor per kind,
  and one test per section that lists every differing row before it fails. Commit the tests of
  sections that do not pass yet only with the task that makes them pass (T008, T018, T020). In
  the scratch copy, record how many rows of each section differ today; each kind that the probe found
  wrong must show differences here too. **Commit** (with T004 and T005), with the tests that pass.
- [X] T007 Before F5 changes anything: encode one `ShapeIndex` whose cells F5 will change, with today's
  code, and commit its bytes in a test in `core/src/s2/shape_index_tests.rs` that decodes them and
  checks the shapes, the stored cells and some point containment answers (FR-008, "an index encoded
  by an earlier release MUST still decode"). Goes into T008's commit.
- [X] T008 F5 (R2): in `core/src/s2/padded_cell.rs`, `shrink_to_fit` uses `63 - leading_zeros`, which is
  upstream's `bit_width - 1`. Tests first:
  - new `core/src/s2/padded_cell_tests.rs`, a property: "the result is the smallest cell that contains
    the padded rectangle within the cell", so the result contains it and none of its children does;
  - `INDEX_CELLS` in `core/tests/cpp_covering_diff.rs`;
  - query answers do not change: in `core/tests/`, point containment and closest-edge distance
    through the index equal a brute-force answer on random polygons.

  Also run `probe/rust/queries.rs` on the code before and after: 0 of 1,500 rows differ. **Commit**
  on its own (FR-008).

**Checkpoint**: shape indexes equal C++'s, and no query answer has changed.

## Phase 3: User Story 1 - Coverings are correct (P1) 🎯 MVP

**Goal**: no covering misses part of its region, no interior covering leaves it, and a polygon's
holes belong to the right shells.

**Independent test**: the laws of T009 and T010, and the nesting law of T014, on random regions. They
need no reference.

- [X] T009 [US1] Add two laws to `core/tests/trait_property_tests.rs`, module `prop` (R10): for any
  `Region`, *a covering contains the region's points* (closed form, for sampled points) and *an
  interior covering lies inside* (sampled points of each cell are in the region; ask `contains_point`,
  not `contains_cell`). Instances here: `Loop`, `Polygon` with holes, `ShapeIndexRegion` and
  `ShapeIndexBufferedRegion`. The instances for `Loop`, `Polygon` and `ShapeIndexBufferedRegion` must
  fail before T011 and T012; commit each with its fix.
- [X] T010 [US1] SC-003 as a test in `core/src/s2/polygon_tests.rs`: 1,000 random polygons, each with a
  hole small enough to lie inside one cell; no interior covering contains the hole's centre. It fails
  before T012 (`probe/rust/hole.rs` shows one case).
- [X] T011 [US1] F4 (R6): `core/src/s2/shape_index_buffered_region.rs` uses
  `MIN_WIDTH.max_level(radians)` in `cell_union_bound`. New
  `core/src/s2/shape_index_buffered_region_tests.rs`: over random shapes and radii, 0, tiny, large and
  the whole sphere included, no sampled point of the region is outside the bound. **Commit.**
- [X] T012 [US1] F2 and the full loop, together, because F2 alone makes a full loop contain nothing
  (R4, R5):
  - `core/src/s2/s2loop.rs`: `contains_cell` and `intersects_cell` go through `ShapeIndexRegion` over
    the loop's own index; `LoopShape::num_chains` is 1 for the full loop; `Loop::full()` adds its
    shape and builds the index;
  - `core/src/s2/polygon.rs`: `contains_cell` and `intersects_cell` likewise.

  New `core/src/s2/s2loop_tests.rs`: full and empty loop and polygon give upstream's 6 or 0 cells for
  covering and interior covering, and the full loop's index has six cells; an edge that dips into a
  cell whose four corners are inside. Update the documentation of these methods. The two tests in
  `core/tests/loop_geometry.rs` (`Loop::full()` around lines 212 and 232) pass unchanged. **Commit.**
- [X] T013 [US1] Append the section `POLYGON_NESTING` (400 rows) to
  `tools/refgen-cpp/generate_polygon_ops.cc` and regenerate
  `core/tests/data/cpp_polygon_ops_vectors.csv`; `git diff` shows only added lines. Start from
  `probe/cpp/nesting.cc`. A row has the loops in random order, nested up to three levels deep, some
  with empty loops among them; then, as built and after `Invert`, each loop's position in the input,
  depth, parent and last descendant. In `core/tests/cpp_polygon_ops_diff.rs`, read the file by
  section (it now takes every line) and compare the new one exactly. Update the README's section.
- [X] T014 [US1] F10 (R13, FR-020): in `core/src/s2/polygon.rs`, `init_nesting` becomes upstream's
  `InsertLoop` and `InitLoops`. `from_loops_with_order` and `from_oriented_loops` remove empty loops
  as upstream does, by moving the last loop into the gap; the prototype does not do this yet. Remove
  `compute_nesting_depths` if unused. In `core/src/s2/polygon_tests.rs`:
  - the law of data-model.md: "The parent of loop `k` is the nearest earlier loop whose depth is one
    less, and contains loop `k`. The loops from `k + 1` to `last_descendant(k)` are exactly those
    inside loop `k`.";
  - `is_normalized` is false for a hole that shares two vertices with its shell, with a second shell
    present;
  - a polygon encoded with the old order (bytes made before this change) decodes in that order, and
    `Polygon::from_loops(p.loops().to_vec())` corrects it.

  Document the order on `loops`, `loop_at`, `parent` and `last_descendant`, and the correction on the
  decoder. **Commit** (with T013), breaking.

**Checkpoint**: every wrong answer in the spec is fixed. This is the MVP.

## Phase 4: User Story 2 - Every region type gives upstream's coverings (P1)

**Goal**: all 12 types give C++'s cells, bit for bit.

**Independent test**: `cargo test -p s2rst --test cpp_covering_diff`, with no C++ installed.

- [X] T015 [US2] F7 (R7): `core/src/s2/latlng_rect_bounder.rs` uses `(x² + y²).sqrt()` in place of
  `hypot`, with a comment that upstream's expression is used for equal bits. New
  `core/src/s2/latlng_rect_bounder_tests.rs`: a loop whose bound differs in the last bit without the
  fix, against C++'s bits. Find it with `probe/cpp/gen_bounds.cc` (1 loop in 200). **Commit.**
- [X] T016 [US2] Make sure that each of F1 to F7 has rows in the reference file that fail without its fix,
  "at least 10 where the finding is common enough" (contract). For F7, add T015's loop to
  `tools/refgen-cpp/generate_covering.cc` by hand. Regenerate if the generator changed.
- [X] T017 [US2] F6 (R4): `core/src/s2/polygon.rs`, `cell_union_bound` comes from `ShapeIndexRegion`. In
  `core/src/s2/polygon_tests.rs`: the empty polygon has no cells, the full one six. `Loop` keeps its
  cap's bound, as upstream does; say so in its documentation.
- [X] T018 [US2] Turn on `REGION_BOUNDS` and `REGION_CELL_TESTS` in `core/tests/cpp_covering_diff.rs`: 0
  rows differ. A row that still differs is explained, not pinned. **Commit** (with T016 and T017).
- [X] T019 [US2] F1 and F3 (R3) in `core/src/s2/region_coverer.rs`: `Coverer::result` is a `Vec<CellId>`,
  normalised once at the end of `covering`, `interior_covering` and `cell_union`; `fast_covering` calls
  `canonicalize_covering` on the region's cell bound; `normalize_covering` is removed. Rule: "a
  candidate is expanded if `result.len() + pq.len() + children ≤ max_cells`, where `result` counts
  cells as found". Note at the heap that the order of equal priorities is `BinaryHeap`'s, which the
  reference results guard. In `core/src/s2/region_coverer_tests.rs`, port upstream's recursive
  `S2Testing::CheckCovering` as a helper, and use it on coverings and fast coverings with random
  options.
- [X] T020 [US2] Turn on `COVERINGS` in `core/tests/cpp_covering_diff.rs`: 0 rows differ. In
  `core/tests/cpp_cap_diff.rs`, K10's count of 38 becomes 0 and the exception goes, code and header
  comment; remove the K10 note in `core/src/s2/region.rs`. No other existing test changes; if one
  names other cells, check it against C++ before editing it. **Commit** (with T019), breaking.

**Checkpoint**: 100 % of the committed reference results match (SC-001).

## Phase 5: User Story 3 - Covering cost does not grow with the vertices (P2)

**Goal**: cost depends on the covering, not on the shape's detail.

**Independent test**: `cargo bench -p s2rst --bench region_coverer` at 1,000 and 100,000 vertices.

- [X] T021 [US3] FR-017 (R8): the provided method `Region::may_contain_cells` in `core/src/s2/region.rs`,
  documented as in `contracts/public-behaviour.md`, `false` for `Polyline` in
  `core/src/s2/polyline.rs`. `RegionCoverer::interior_covering` returns the empty union if it is
  `false`, after the level check. The documentation says that upstream searches here. Tests in
  `core/src/s2/region_coverer_tests.rs`: empty at default options for a 1,000 km line; a minimum level
  above the maximum still panics, for polylines too. In `trait_property_tests.rs`, the law:
  "`may_contain_cells() == false` implies `contains_cell(c) == false` for every `c`". Add the
  benchmark that T002 left out. **Commit.**
- [X] T022 [US3] Run the benches of T003 again and add the results to "Measured" in
  `specs/017-region-covering-parity/research.md`. Expected: at 100,000 vertices at most twice the
  instructions at 1,000, for `loop` and `polygon` (SC-004); the polyline's interior covering costs no
  more than its ordinary one (SC-008). Explain any other bench that grows by more than 2 %.

## Phase 6: User Story 4 - The evidence lasts (P2)

**Goal**: tests see each defect, for every type.

**Independent test**: undo each fix alone; at least one test fails each time.

- [X] T023 [US4] In `core/tests/trait_property_tests.rs`, instantiate every general `Region` law, the
  two of T009 included, for each of the 12 types, or say in a comment why one is not a law for a type,
  as is done for `Cell` (FR-010, SC-005).
- [X] T024 [US4] Two properties in `core/tests/trait_property_tests.rs`: one shape as `Loop`, `Polygon`
  and `ShapeIndexRegion` gives the same `contains_cell` and `intersects_cell` (FR-011); and, on random
  overlapping polygons, the crossings found by `visit_crossing_edge_pairs_ab` equal those of a search
  of all pairs (FR-018). **Commit** (with T023).
- [X] T025 [US4] `CORE_TRAITS.md`, Region: the new method, the new laws, which types have which
  instances, and what a contributor owes for a new `Region` type: laws, a kind in the reference
  results, and the choice of `may_contain_cells` (US4, scenario 2).
- [X] T026 [US4] In scratch copies, undo F1 to F10 one at a time, and run the core tests that
  `quickstart.md` step 4 names. Record in research R11 which test fails for each: 10 of 10 (SC-006). A
  finding that no test sees gets a test.

## Phase 7: Polish and records

- [X] T027 [P] Run the probes on the finished code (`probe/README.md`): 0 of 56,000 comparisons, 0 of
  3,000 indexes, and 0 of 3,000 buffered bounds that miss a point (SC-001, SC-002); `nesting.rs` 0 of
  2,000 (SC-010); `queries.rs` with `compare_boolean.py` 0 of 1,500 (SC-009). Re-run K2's 3,000 cases
  with the survey program from `tb/015-frm/1`, taken with `git archive` into a scratch directory
  (FR-013). Record the results in `specs/017-region-covering-parity/research.md`, R0, and say there
  that K2's own entry is closed when spec 015 is merged.
- [X] T028 [P] New `CHANGELOG.md` in the workspace root, entry `Unreleased (0.6.0)`, with *Fixed*,
  *Changed*, *Added* and *What to recompute*, to FR-014 and `contracts/public-behaviour.md`. State
  plainly that loop numbers change in polygons with several shells and a hole (F10), with no compile
  error. If 0.5.3 has been released by then, F8 and F9 go under an entry of its own.
- [X] T029 [P] Close K10: `VERIFIED_TYPES.md` (line 207) and `verify/values/EVALUATION.md` (the K10
  entries around lines 1016, 1162, 1304 and 1368), each with this spec's number and the result, 0 of
  836. Check that all patches in `verify/mutants/` still apply; `M-307` and `M-924` to `M-926` touch
  `core/src/s2/region.rs`. Run `cargo test` for the `verify` crate.
- [X] T030 `make test` passes, the Python and WebAssembly suites included (SC-007). No test was weakened:
  `git diff master -- core/tests python/tests wasm/tests` shows no removed or loosened check but K10's.
  Neither bindings' sources nor the Python stub changed. **Commit** the records (T025 to T029).
- [X] T031 Go through `quickstart.md` once, and mark each success criterion met or not in
  `specs/017-region-covering-parity/research.md`. Making the 0.6.0 release and closing K2's entry are
  the maintainer's steps.

## Dependencies

```text
T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008 ─┬→ US1: T009 → T010 → T011 → T012
                                                       │        T013 → T014
                                                       ├→ US2: T015 → T016 → T017 → T018 → T019 → T020
                                                       ├→ US3: T021 → T022
                                                       └→ US4: T023 → T024, T025 → T026
US1 – US4 → T027, T028, T029 → T030 → T031
```

- **T003 comes before any library change**, and T007 before T008: both record the old behaviour.
- **US2 needs US1's T011 and T012**: `REGION_BOUNDS` and `REGION_CELL_TESTS` cannot pass without them.
- **US3's T021** stands alone. T022 measures the final state, so it follows T020.
- **US4** needs all fixes: T023's instances fail without them, and T026 undoes each.
- **F10 (T013, T014)** depends on nothing after T001.

## Parallel work

Most code tasks share `polygon.rs`, `trait_property_tests.rs` or `cpp_covering_diff.rs`, so they go one
after another. What can overlap:

- **US1**: T013's generator can be written while T011 and T012 are in progress.
- **US2**: T015's search for a loop can run during US1.
- **US3**: T021 can be written during US2. It shares only `region_coverer.rs` with T019.
- **T026**: the ten scratch copies are independent. Run two or three at a time, so that the machine
  is not overloaded.
- **Phase 7**: T027, T028 and T029 are separate files.

## Implementation strategy

1. **MVP**: phases 1 to 3. All wrong answers are gone. Coverings are correct, though not yet C++'s.
2. **US2** gives the exact cells and closes K10 and K2.
3. **US3** is one small addition and a measurement; the speed itself comes with T012.
4. **US4** and phase 7 once, on the finished code.

## Coverage

| Requirement | Tasks | Requirement | Tasks |
|-------------|-------|-------------|-------|
| FR-001 | T019, T020 | FR-011 | T024 |
| FR-002 | T019, T020 | FR-012 | T026 |
| FR-003 | T010, T012, T018 | FR-013 | T020, T027, T029 |
| FR-004 | T017, T018 | FR-014 | T025, T028, T029 |
| FR-005 | T012, T018, T020 | FR-015 | T002, T003, T022 |
| FR-006 | T011, T018 | FR-016 | T030 |
| FR-007 | T018, T020 | FR-017 | T021, T020 |
| FR-008 | T007, T008 | FR-018 | done (F8); T024 |
| FR-009 | T004, T005, T006 | FR-019 | T015, T018 |
| FR-010 | T009, T023 | FR-020 | T013, T014 |

| Criterion | Tasks | Criterion | Tasks |
|-----------|-------|-----------|-------|
| SC-001 | T008, T018, T020, T027 | SC-006 | T026 |
| SC-002 | T011, T027 | SC-007 | T030 |
| SC-003 | T010 | SC-008 | T021, T022 |
| SC-004 | T012, T022 | SC-009 | done (F8, F9); T027 |
| SC-005 | T018, T020, T023 | SC-010 | T013, T027 |
