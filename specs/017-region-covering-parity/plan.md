# Implementation Plan: Coverings That Match Upstream, for Every Region Type

**Branch**: `tb/017-frm/1`, from `master` once `tb/crossing-seek/1` is merged (not created yet) | **Date**: 2026-12-31 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/017-region-covering-parity/spec.md`

## Summary

Ten small corrections in the core library, each to what upstream does, and the tests that would
have found them:

1. **F8, F9** Polygon operations are right (research R1). Done ahead of this feature; must precede F5.
2. **F5** Shape indexes start at upstream's level (R2).
3. **F7** Latitude bounds use upstream's expression (R7).
4. **F4** The buffered region's bound covers the region (R6).
5. **F2, F6** `Loop` and `Polygon` answer from their index, the full loop included (R4, R5).
6. **F1, F3** The coverer counts and merges cells as upstream does (R3).
7. **F10** Each hole of a polygon follows its shell (R13).
8. **FR-017** A polyline's interior covering is empty at once (R8).

The evidence is a file of C++ results for all 12 types, in layers (R9), and laws that need no
reference (R10). A prototype of all of it already matches C++ in every comparison made (R0).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.88; C++17 for the generator only.

**Primary Dependencies**: none new.

**Storage**: one new reference file under `core/tests/data/`, at most 4 MB.

**Testing**: `cargo test` (unit, `quickcheck`, comparison with C++ results); `make test` as the gate;
`gungraun` for instruction counts.

**Target Platform**: as the library: Linux, macOS, Windows, WebAssembly.

**Project Type**: library with Python and WebAssembly bindings.

**Performance Goals**: a covering at 100,000 vertices costs at most twice that at 1,000 (SC-004;
prototype 1.2). A 1,000 km polyline's interior covering costs no more than its ordinary one (SC-008;
prototype 0.02 µs against 122).

**Constraints**: no existing public signature changes; results equal upstream's bit for bit, but for
documented deviations.

**Scale/Scope**: 10 source files in `core/src/s2/`, about 100 changed lines; 1 generator, 1 reference
file, 1 new test file, 3 extended ones; 1 benchmark; records and a changelog.

No unknown is left open.

## Constitution Check

| Principle / rule | Assessment | Status |
|------------------|-----------|--------|
| **I. Upstream Parity** | The purpose. Every change cites upstream's code; committed C++ results check it. FR-017 skips a search upstream does, with the same result, and is documented where it happens | ✅ Pass |
| **II. Robustness & Memory Safety** | No `unsafe`, no predicate weakened. Three silent wrong answers go away. Panics stay as documented | ✅ Pass |
| **III. Test-Backed Changes** | Each fix comes with a test that fails without it (R11). New unit tests go in `*_tests.rs` files | ✅ Pass |
| **IV. Thin, Synchronized Bindings** | Bindings are not edited; no stub change. Their suites run in the gate | ✅ Pass |
| **V. Measured Performance** | Instruction counts before and after (R12) | ✅ Pass |
| **Allocation** | The coverer stops rebuilding its result for each cell | ✅ Pass |
| **Pull requests: one concern** | One theme, in separate commits. F8 and F5 stand alone | ✅ Pass |
| **Workflow: verification records** | K10's entries and `CORE_TRAITS.md` updated in the same change | ✅ Pass |

**Gate result: PASS.** **Post-design re-check:** still PASS. The added trait method is a provided one,
so no implementation breaks.

## Project Structure

### Documentation (this feature)

```text
specs/017-region-covering-parity/
├── spec.md, plan.md, research.md (R0–R13), data-model.md, quickstart.md
├── contracts/public-behaviour.md, contracts/reference-vectors.md
├── checklists/requirements.md
└── probe/                          # the comparison programs and the prototype
```

### Source Code (repository root)

```text
core/src/s2/
├── shape_util.rs                   # F8: walk both indexes with CellRangeIterator
├── shape_index.rs                  # F8: RangeIterator::seek_to at the end
├── padded_cell.rs                  # F5
├── latlng_rect_bounder.rs          # F7
├── shape_index_buffered_region.rs  # F4
├── s2loop.rs                       # F2; the full loop's index
├── polygon.rs                      # F2, F6; F10: nesting
├── region_coverer.rs               # F1, F3, FR-017
├── region.rs                       # may_contain_cells; K10's note removed
├── polyline.rs                     # may_contain_cells
└── *_tests.rs                      # unit tests beside each

core/tests/
├── cpp_covering_diff.rs            # new
├── data/cpp_covering_vectors.csv   # new
├── cpp_cap_diff.rs                 # K10's exception removed
└── trait_property_tests.rs         # laws for all 12 types, two new laws, agreement

core/benches/region_coverer.rs      # 1,000 and 100,000 vertices
tools/refgen-cpp/                   # generate_covering.cc, CMakeLists.txt, README.md

CHANGELOG.md                        # new
CORE_TRAITS.md                      # the trait's method, laws and instances
VERIFIED_TYPES.md, verify/values/EVALUATION.md   # K10 closed
```

**Structure Decision**: everything goes where its like already is. No new module, crate or make
target.

## Order of work

One commit per step. Each commit passes the tests, and its new test fails without its fix.

1. **Benchmarks before**: the new benchmark cases, and counts on the unchanged code (R12).
2. **The generator and its file** (R9). `cpp_covering_diff.rs` grows with each step: a section is
   compared from the step that makes it pass.
3. **F8: done** on `tb/crossing-seek/1`, with its own reference file
   (`cpp_polygon_ops_vectors.csv`), which this feature starts from. The all-pairs property is left
   for step 10.
4. **F5**, with `INDEX_CELLS`, the `shrink_to_fit` property, and the check that query answers do not
   change.
5. **F7**, then **F4**, with unit tests.
6. **F2, F6 and the full loop**, with `REGION_BOUNDS`, `REGION_CELL_TESTS` and the agreement of the
   three representations.
7. **F1 and F3**, with `COVERINGS`. K10's exception goes. Marked breaking (`!`).
8. **F10**, with `POLYGON_NESTING`. Independent of steps 4 to 7. Marked breaking (`!`).
9. **FR-017**.
10. **Laws** for all 12 types (R10).
11. **Sensitivity** (R11), **benchmarks after**, K2's re-run, records, `CHANGELOG.md`, `make test`.

## Risks

- **F8 reaches far.** Everything built on `S2BooleanOperation` can change where it was wrong. The
  comparison covers 1,500 random pairs of single loops, and the committed one 1,000 pairs, some with
  a hole or a second shell.
- **Order of equal priorities** rests on `BinaryHeap`'s behaviour, which Rust does not promise. If a
  Rust release changes it, `COVERINGS` fails, and the heap then needs its own order.
- **Platforms.** Rectangle bounds use `atan2` and `asin`, whose last bit can differ between maths
  libraries. The existing rectangle comparisons have the same exposure; `REGION_BOUNDS` follows
  their practice.
- **Merge with spec 015.** Both change `trait_property_tests.rs`, `region.rs`, `EVALUATION.md` and
  `VERIFIED_TYPES.md`. Whichever is second resolves it; both parts stay.
- **Python and WebAssembly suites** have not run on the prototype. If a test there names cells, it is
  updated to C++'s.

- **Users who number loops.** F10 moves loops in polygons with several shells and a hole. Nothing
  fails to compile. `CHANGELOG.md` says so plainly.

## Complexity Tracking

No exceptions.
