# Feature Specification: Coverings That Match Upstream, for Every Region Type

**Feature Branch**: `tb/017-frm/1`, from `master` (not created yet)

**Created**: 2026-12-31

**Status**: Draft

**Input**: User description: "Fix the port to follow the C++ implementation and fix the found
issues", with two additions: "Also look into recommended correctness methods" and "Also look into
the covering for each type to handle each of them".

## Context

A *covering* is a small set of cells that contains a region. An *interior covering* is a set of
cells inside it. The question that led here was why the cost of a covering grows with the number
of vertices. It does not in C++, and looking for the reason showed that the coverings themselves
often differ, and that some are wrong.

### What was found

The library was compared with C++ on the same inputs, bit for bit (`probe/README.md`).

| ID | Finding | Effect | Kind |
|----|---------|--------|------|
| F1 | The coverer merges cells after every step; upstream merges once, at the end. The count held against `max_cells` is then too low | Different coverings, often with more cells: 100 against 67 in one case | parity |
| F2 | `Loop` and `Polygon` test a cell by its four corners and by a scan of every vertex; upstream uses the shape index | **Wrong:** a cell with a hole inside it counts as contained, so an interior covering can include the hole. **Slow:** cost grows with the vertices | correctness, speed |
| F3 | `fast_covering` skips upstream's last step, which merges cells down to `max_cells`. Every covering starts from a fast covering | More cells than allowed; different coverings for small `max_cells` | parity |
| F4 | `ShapeIndexBufferedRegion`'s bound picks the cell level with the wrong one of two level functions, and is one level too fine | **Wrong:** the bound missed part of the region in 92 of 3,000 cases (C++: 0) | correctness |
| F5 | `PaddedCell::shrink_to_fit` returns one level too coarse | The shape index has other cells than upstream's in 508 of 3,000 cases. No wrong answer is known, but bounds and coverings differ | parity |
| F6 | `Polygon`'s cell bound comes from its bounding cap; upstream's comes from its shape index | Looser fast coverings. The empty polygon gets four cells, upstream none | parity |

**Added during planning (2026-12-31).** Checking that F5 changes no query answer (FR-008) turned up
two more:

| ID | Finding | Effect | Kind |
|----|---------|--------|------|
| F7 | The latitude bound of an edge uses `hypot` where upstream takes the square root of a sum of squares | One loop's rectangle in 200 differed in its last bit | parity |
| F8 | The search for crossing edges between two shape indexes can skip a large index cell: upstream's step back to the previous cell is missing | **Wrong:** the intersection, union and difference of 24 of 1,500 pairs of ordinary overlapping polygons, often returned as empty | correctness |

F8 is not about coverings, but F5 depends on it. F5 alone does not add wrong answers, but it moves
them: one of the 1,500 pairs becomes right and another becomes wrong. With F8 fixed first, all
4,500 polygon operations match C++ and F5 changes no answer.

**F8 is fixed ahead of this feature** (2026-12-31, branch `tb/crossing-seek/1`, for a 0.5.x patch).
Its reference test turned up two more defects in `Polygon`, neither of them about coverings:

| ID | Finding | Effect | Status |
|----|---------|--------|--------|
| F9 | `from_oriented_loops` looks up loops by their old position after nesting has reordered them | **Wrong:** the complement of the polygon, in 288 of 4,000 polygon operations with holes or several shells | fixed on the same branch, in a commit of its own |
| F10 | Nesting stores all shells and then all holes. Upstream stores each hole after its shell | **Wrong:** `parent`, `last_descendant` and `is_normalized` when several shells have holes, and the depths after `invert`. Areas and containment are right | **in this feature** (FR-020), because it changes the order of loops that users see |

F4 is the mistake that spec 008 fixed in `Cap` (its K1).

With F1 to F6 addressed in a scratch copy, **none of 56,000 compared results differed**. This also
bears on two open findings:

- **K10 (spec 008)**, 38 of 836 cap coverings that differ from C++: 0 differ with the fixes.
- **K2 (spec 015)**, 75 of 3,000 rectangle coverings: every rectangle covering in the probe
  matches. Spec 015 suspected the order of equal-priority candidates. The probe does not support
  that. Spec 015's own 3,000 cases, re-run during planning: 75 differ before, 0 after.

### Each region type

Results that differ from C++ today, of 400 regions per kind. All are 0 with the fixes.

| Type | Covering | Interior | Fast | Cell bound | Contains cell | Causes | Needs its own change |
|------|---------:|---------:|-----:|-----------:|--------------:|--------|----------------------|
| `Cap` | 129 | 32 | 50 | 0 | 0 | F1, F3 | no |
| `Rect` | 111 | 32 | 47 | 0 | 0 | F1, F3 | no |
| `Cell` | 0 | 5 | 0 | 0 | 0 | F1 | no |
| `CellUnion` | 2 | 7 | 31 | 0 | 0 | F1, F3 | no |
| `PointRegion` | 0 | — | 36 | 0 | 0 | F3 | no |
| `Polyline` | 36 | — | 41 | 0 | 0 | F1, F3 | no |
| `Loop` | 123 | 209 | 51 | 0 | 104 | F1, F2, F3 | **yes** (F2) |
| `Polygon` | 124 | 209 | 372 | 400 | 83 | F1–F3, F5, F6 | **yes** (F2, F6) |
| `Polygon` with a hole | 128 | 252 | 383 | 400 | 181 | F1–F3, F5, F6 | **yes** (F2, F6) |
| `RegionUnion` | 125 | 178 | 43 | 0 | 71 | F1, F3, its members | no |
| `RegionIntersection` | 120 | 85 | 52 | 0 | 10 | F1, F3, its members | no |
| `ShapeIndexRegion` | 132 | 36 | 59 | 44 | 0 | F1, F3, F5 | no (F5 is in the index) |
| `ShapeIndexBufferedRegion` | 137 | 107 | 60 | 32 | 0 | F1, F3–F5 | **yes** (F4) |

"—": not compared. A polyline or a point contains no cell, so the search for an interior covering
runs down to the smallest cells, in upstream too. For a point that is cheap. For a polyline the time
grew 3 to 5 times per level, 83 µs at level 22 for a 44 m line, and the default limit is level 30;
the library will skip that search (FR-017). The test whether a cell intersects the region,
and the point test, matched for every type.

### Cost

One covering with `max_cells = 8`, in microseconds:

| Region | Vertices | C++ | Today | Scratch copy |
|--------|---------:|----:|------:|-------------:|
| `Polygon` | 1,000 | 4.1 | 611 | 7.0 |
| `Polygon` | 100,000 | 5.2 | 70,347 | 8.9 |
| `Loop` | 100,000 | 5.5 | 61,933 | 8.8 |
| `Polyline` | 100,000 | 88,931 | 151,432 | not changed |

The scratch copy timed here had F1 and F2's cell tests only. A `Polyline` scans its vertices in
upstream too, so its cost stays linear.

### Which correctness methods fit

The project's own rules, upstream's tests and published experience point the same way.

| Method | Use here | Why |
|--------|----------|-----|
| Comparison with C++ on committed reference results | **Main evidence** | The constitution requires it where an oracle exists (Principle I). It found F1, F3, F5 and F6. Of these, today's tests show only one symptom, K10's pinned count. AWS reports the same approach for [Cedar](https://arxiv.org/pdf/2407.01688): random inputs run through a reference model and the Rust code |
| Comparison layer by layer: index cells, then bounds, then cell tests, then coverings | **Yes** | A covering that differs does not say why. Comparing each layer separated F5 from F2 |
| Laws checked without a reference: a covering contains its region, an interior covering lies inside it | **Yes** | These find F2 and F4 with no C++ at hand, and would also find an error that both libraries share. Upstream tests its coverer this way (`S2Testing::CheckCovering`) |
| Agreement between representations: one shape as `Loop`, `Polygon` and `ShapeIndexRegion` | **Yes** | A metamorphic test. Work on [spatial databases](https://arxiv.org/pdf/2410.12496v2) found bugs this way that comparing systems hides, because the systems shared a library |
| Undoing each fix, one at a time | **Yes** | Shows that the tests can see each defect (Principle III) |
| Formal proof (Kani) of the coverer or index | **No** | `VERIFIED_TYPES.md` rates both "poor: large state; rely on tests and differential checks" |
| Proof or exhaustive test of the level calculation in F5 | **Optional** | Small integer arithmetic; the plan decides |
| New fuzz targets | **No** | No untrusted bytes are read here |

One gap explains why F4 and F5 went unseen: `ShapeIndexRegion` and `ShapeIndexBufferedRegion` have
no instance of the general `Region` laws, and `Loop` and `Polygon` have only some.

### Decisions this spec takes by default

- **Upstream's result is the target**, including which cells are chosen, not only that the result
  is a valid covering.
- **Results change and this is intended.** No signature changes. The change is marked for 0.6.0, so
  that no one gets it by an automatic update, and described in a new `CHANGELOG.md` (Clarifications,
  FR-014).
- **One shortcut that upstream does not have**: the interior covering of a polyline (Clarifications,
  FR-017). The result is upstream's.
- **F5 is in scope**, though it affects every shape index: without it, polygon coverings cannot
  match. It is a commit of its own, with its own evidence (Clarifications, FR-008).

## Clarifications

### Session 2026-12-31

- Q: Should the fix that changes the cells of every shape index ship together with the covering fixes, or separately? → A: Together, in this feature, but as its own commit with its own C++ comparison of index cells and checks that query answers do not change.
- Q: What should an interior covering do for a polyline, which has no interior and so can never contain a cell? → A: Return the empty result at once. The result is upstream's; only the search is skipped.
- Q: How should users be told that their coverings will change after upgrading? → A: Mark the change for a 0.6.0 release, and start a `CHANGELOG.md` that says what changed and what to recompute.
- Q: Should the order of a polygon's loops (F10), found while fixing F8, be corrected in this feature for 0.6.0? → A: Yes.
- Q: Which branch should this work start from, given that spec 015 isn't on `master` yet? → A: From `master`. K2's cases are re-run here and the result recorded in this spec; K2's own entry is closed when spec 015 is merged.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Coverings are correct (Priority: P1)

As a user of the library, I want a covering to contain my region and an interior covering to stay
inside it, so that a filter built on them neither loses nor invents matches.

**Why this priority**: F2, F4 and F8 give wrong answers, silently.

**Independent Test**: Check both laws on random regions of every type, and the crossings found
through the index against a search of all pairs. No reference is needed.

**Acceptance Scenarios**:

1. **Given** a polygon with a small hole inside a cell, **When** an interior covering is computed,
   **Then** no cell of it contains the hole's centre.
2. **Given** a buffered shape whose radius is large for the shape, **When** its cell bound is
   computed, **Then** every point within the radius lies in the bound.
3. **Given** any region of the 12 types, **When** it is covered, **Then** every sampled point of the
   region lies in the covering.
4. **Given** two overlapping polygons, **When** their intersection, union and difference are
   computed, **Then** the results match C++, and none is empty that should not be.
5. **Given** a polygon of two shells, each with a hole, **When** each hole's parent is asked for,
   **Then** it is the shell around that hole.

---

### User Story 2 - Every region type gives upstream's coverings (Priority: P1)

As a user who works with both this library and C++, I want the same region and options to give the
same cells, so that results can be exchanged and compared.

**Why this priority**: Parity is the project's first principle, and about 3 in 10 results in the
probe differ.

**Independent Test**: Compare all 12 types with committed C++ results, with no C++ installed.

**Acceptance Scenarios**:

1. **Given** the reference results, **When** coverings, interior coverings and fast coverings are
   computed for each of the 12 types, **Then** every cell matches.
2. **Given** options with a small `max_cells`, a level range or a level step, **When** a fast
   covering is computed, **Then** it matches, and exceeds `max_cells` only where upstream's does.
3. **Given** the cap vectors that pin K10's count at 38, **When** they are run, **Then** the count
   is 0 and the exception is gone.

---

### User Story 3 - Covering cost does not grow with the vertices (Priority: P2)

As a user with detailed polygons, I want the cost of a covering to depend on the covering, not on
the number of vertices.

**Why this priority**: It is what prompted this work, at more than 10,000 times upstream's cost for
100,000 vertices, but a slow answer is less harmful than a wrong one.

**Independent Test**: Measure coverings of one shape drawn with 1,000 and with 100,000 vertices.

**Acceptance Scenarios**:

1. **Given** a loop or polygon already built, **When** its vertices increase from 1,000 to 100,000,
   **Then** the cost of a covering stays within a factor of 2.
2. **Given** a long polyline and the default options, **When** an interior covering is computed,
   **Then** it is empty and returned at once.

---

### User Story 4 - The evidence lasts (Priority: P2)

As the maintainer, I want tests that see each defect, for every type, so that none returns.

**Why this priority**: Today's tests pass with all six findings present.

**Independent Test**: Undo each fix alone and run the tests.

**Acceptance Scenarios**:

1. **Given** the finished change, **When** any one of F1 to F10 is reintroduced, **Then** at least one
   test fails.
2. **Given** a new `Region` type, **When** a contributor adds it, **Then** the trait's documentation
   says which laws and comparisons it needs.

### Edge Cases

- **The full and empty loop and polygon.** The full loop has no built index, so a direct move to
  the index makes it contain nothing. The scratch copy did exactly that: 6 cells became 0. Upstream
  gives 6 cells for both full regions, and none for both empty ones. The *fast* covering has 4
  cells for the empty loop and none for the empty polygon.
- **An edge that dips into a cell** whose four corners are all inside: the cell is not contained.
- **A region that spans several faces**, and a cell that touches the region only along its edge.
- **The interior covering of a polyline** with a minimum level above the maximum still panics, as
  every covering does.
- **`max_cells` of 1 to 3**, below the number of cells the search starts from.
- **An index with several shapes**, some of them points or polylines: only polygons contain cells.
- **A buffer radius of zero**, and one that reaches around the sphere.
- **Nested loops given in any order**, holes before shells included, several levels deep, and with
  empty loops among them.
- **Members of a union or intersection** that are loops or polygons take on the corrected tests.

## Requirements *(mandatory)*

### Functional Requirements

**The coverer (all types)**

- **FR-001** (F1): The count of cells held against `max_cells` during a covering MUST be upstream's.
  Merging MUST happen where upstream does it.
- **FR-002** (F3): A fast covering MUST meet the coverer's options as upstream's does, including
  `max_cells`, also when it is the start of another covering.

**Region types**

- **FR-003** (F2): `Loop` and `Polygon` MUST decide whether they contain or may intersect a cell as
  upstream does. A cell that holds any part of the boundary MUST NOT count as contained.
- **FR-004** (F6): `Polygon`'s cell bound MUST be upstream's, taken from its shape index.
- **FR-005**: The full and empty loop and polygon MUST give upstream's results for coverings, bounds
  and cell tests.
- **FR-006** (F4): `ShapeIndexBufferedRegion`'s cell bound MUST contain the whole buffered region and
  equal upstream's.
- **FR-007**: Every other type (`Cap`, `Rect`, `Cell`, `CellUnion`, `PointRegion`, `Polyline`,
  `RegionUnion`, `RegionIntersection`, `ShapeIndexRegion`) MUST match upstream in coverings, bounds
  and cell tests. Deviations already documented, such as `Rect`'s widened cap (U-016), stay.

**The shape index**

- **FR-008** (F5): A shape index MUST have the same cells as upstream's for the same shapes. Queries
  on an index MUST give the same answers as before, unless the old answer is shown to be wrong. An
  index encoded by an earlier release MUST still decode. This fix MUST be a commit of its own,
  separate from the covering fixes, and that commit MUST carry the comparison of index cells with
  C++ and the checks that query answers do not change. It MUST come after FR-018's.
- **FR-018** (F8, added during planning): The search for crossing edges between two indexes MUST find
  every crossing pair that a search of all pairs finds. This fix MUST be a commit of its own that
  does not depend on the others, so that it can be released alone.
- **FR-019** (F7, added during planning): An edge's latitude bound MUST be computed as upstream does,
  so that the rectangle bounds of loops and polylines are equal bit for bit.

**The order of a polygon's loops**

- **FR-020** (F10): A polygon's loops MUST have upstream's order, depth, parent and last descendant:
  each loop is followed by the loops inside it, and loops side by side keep upstream's order. This
  holds for polygons built from loops, after `invert`, and for the results of polygon operations.
  Areas, containment and the results of operations MUST NOT change otherwise. This fix MUST be a
  commit of its own. Polygons encoded by earlier releases MUST still decode, in the order they were
  stored in or in the new one; the documentation MUST say how to correct the old one.

**Polylines**

- **FR-017**: The interior covering of a `Polyline` MUST be empty, as upstream's is, without the
  search over its cells. Options with a minimum level above the maximum MUST still panic. The
  documentation MUST say that upstream searches here. A test MUST compare the result with upstream's
  at a maximum level low enough for upstream to finish.

**Evidence**

- **FR-009**: C++ reference results MUST be committed for all 12 types and compared in the ordinary
  tests, with no C++ needed. They MUST cover the index cells, bounds, cell tests and three kinds of
  covering separately, and MUST include the edge cases above.
- **FR-010**: The general `Region` laws MUST be tested for all 12 types. Two laws are added where
  missing: a covering contains the region's points, and an interior covering's cells are contained
  in the region.
- **FR-011**: The same shape as a `Loop`, a `Polygon` and a `ShapeIndexRegion` MUST be tested to give
  the same cell tests.
- **FR-012**: Each finding, F1 to F10, MUST have a test that fails without its fix.
- **FR-013**: K10 and K2 MUST be re-run on their original cases. K10 MUST be closed in the records.
  K2's 3,000 cases come from the survey program on spec 015's branch; the result MUST be recorded in
  this spec's directory, and K2's own entry, which exists only on that branch, is closed when spec
  015 is merged. Any case that still differs MUST be explained, not pinned.

**Records and scope**

- **FR-014**: A new `CHANGELOG.md` MUST have an entry for 0.6.0 that tells users: which calls give
  other results; that interior coverings of loops and polygons, and coverings of buffered regions,
  made by earlier releases can be wrong and should be recomputed; that polygon intersections, unions
  and differences could be wrong, empty or inside out in releases before the patch (F8, F9); that the
  order of loops changes, and with it the numbers that `parent`, `last_descendant` and loop access
  use, and the bytes of encoded polygons (F10); that other stored coverings, and
  index terms made from them, stay valid but differ; and that shape indexes have other cells. The
  change MUST be marked as breaking in its commit. Making the release is the maintainer's step. The documentation of the affected items, `CORE_TRAITS.md`, and any verification
  records the change touches MUST be updated.
- **FR-015**: The cost of coverings MUST be measured before and after with the existing benchmarks,
  and with a case large enough to show growth with the vertices.
- **FR-016**: No public signature may change, in the core library or the Python and WebAssembly
  bindings.

### Key Entities

- **Region**: a shape that can be covered; 12 types. Each offers bounds, two cell tests and a point
  test.
- **Covering**: cells that contain a region; ordinary, interior or fast, under the options
  `max_cells`, minimum and maximum level, and level step.
- **Shape index**: the cells that a loop, polygon or set of shapes is divided into for fast tests.
- **Reference results**: C++'s answers for fixed inputs, kept in the repository.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Of all committed reference results for the 12 types, 100 % match, other than documented
  deviations. The probe's 56,000 comparisons and its 3,000 index cases also give 0 mismatches
  (today 10,764 and 508).
- **SC-002**: Over at least 3,000 random buffered regions, 0 bounds miss a point of the region
  (today 92).
- **SC-003**: Over at least 1,000 random polygons with holes, 0 interior coverings contain a point
  of a hole.
- **SC-004**: A covering of a loop or polygon with 100,000 vertices costs at most twice that of one
  with 1,000 (today about 100 times).
- **SC-005**: Each of the 12 types is covered by the general laws and by the reference results.
- **SC-006**: Reintroducing any one of the ten findings makes at least one test fail: 10 of 10.
- **SC-007**: The full verification of the workspace passes, and no existing test is weakened. The
  one expected change is K10's pinned count, from 38 to 0.
  (One Python test changed too: its premise is false for C++ as well. See research, SC-007.)
- **SC-008**: With the default options, the interior covering of a polyline 1,000 km long costs no
  more than its ordinary covering.
- **SC-009**: Over at least 1,000 pairs of overlapping polygons, the intersection, union and
  difference match C++ in every case (before F8's fix, 24 of 1,500 pairs did not).
- **SC-010**: Over at least 1,000 polygons with loops nested up to three levels deep, given in random
  order, the order, depth, parent and last descendant of every loop match C++ (today 1,199 of 2,000
  polygons do not).

## Assumptions

- C++ at the version the project already compares against is the reference. If C++ itself proves
  wrong, the project's practice holds: an entry in `UPSTREAM.md`, and a documented deviation.
- When upstream's queue holds candidates of equal priority, their order depends on its standard
  library. The probe's C++ build and this library agreed in every case, so the current order is
  kept, and the reference results guard it.
- The library may keep building the index when a loop or polygon is made, where C++ waits until
  first use. This changes when the cost is paid, not the result.
- Other regions that contain no cell keep upstream's search for an interior covering: for example a
  `ShapeIndexRegion` that holds only polylines. FR-017 is for the `Polyline` type.
- The exact rectangle test of spec 015, not yet on `master`, is independent of this work, which
  needs none of its code. Only its finding K2 is taken over here. Both change the trait property
  tests and the verification records, so whichever is merged second resolves the conflicts.
- With the complete prototype, 1 of 3,759 core tests fails: K10's pinned count, as expected. The
  Python and WebAssembly suites were not run.

## Out of Scope

- Making ordinary or fast coverings of polylines faster than upstream's.
- Publishing the 0.6.0 release, and changelog entries for earlier releases.
- Building the index later, or the cost of construction.
- A formal proof of the coverer or the shape index.
