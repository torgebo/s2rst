# Tasks: Upgrade dependencies

**Input**: Design documents from `/specs/019-upgrade-dependencies/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md

**Tests**: The existing suites decide; one new test (T004).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Record the results before the upgrade (number of tests of core, Python, WebAssembly and `verify/deductive`; obligations of `verify/deductive`) in `specs/019-upgrade-dependencies/result.md`

## Phase 2: Foundational

None: the stories do not depend on shared new code.

## Phase 3: User Story 1 - The library builds on current dependencies (P1) 🎯 MVP

**Goal**: the published packages use the latest releases, with the same results.

**Independent Test**: the core, Python and WebAssembly suites pass; 1.88 builds the library.

- [X] T002 [US1] Take a serialised `ExactFloat` from `num-bigint` 0.4, as the expected value of T004, from `core/src/r3/exact_float.rs`
- [X] T003 [US1] Raise `num-bigint` to 0.5 in `core/Cargo.toml` and update `Cargo.lock`
- [X] T004 [US1] Test that the serialised form is unchanged, in `core/src/r3/exact_float.rs`
- [X] T005 [US1] Check `cargo +1.88 check -p s2rst --all-features` against `core/Cargo.toml`

## Phase 4: User Story 2 - Contributors work with current tools (P2)

**Goal**: development packages and CI actions are current.

**Independent Test**: gate passes; benchmarks and fuzz targets build; workflows name the latest majors.

- [X] T006 [US2] Raise `rand`, `rand_chacha` to 0.10 in `core/Cargo.toml` and adapt `core/src/**` and `core/tests/**` (research R3); examine every test that fails
- [X] T007 [US2] Raise `criterion` to 0.8 and `gungraun` to 0.20.2 in `core/Cargo.toml`; take `black_box` from `std::hint` in `core/benches/wall/*.rs`
- [X] T008 [P] [US2] Update `python/uv.lock`; fix what the new linters report in `python/`
- [X] T009 [P] [US2] Update `fuzz/Cargo.lock` and build every fuzz target
- [X] T010 [P] [US2] Raise the actions in `.github/workflows/*.yml` (research R8)

## Phase 5: User Story 3 - The deductive proofs follow their verifier (P3)

**Goal**: Verus and its packages move together.

**Independent Test**: 132 obligations verified, 10 mutants killed, drift and agreement tests pass, Kani builds.

- [X] T011 [US3] Raise `vstd`, `verus_builtin`, `verus_builtin_macros` and `syn` in `verify/deductive/Cargo.toml`; update `verify/deductive/Cargo.lock` and `verify/Cargo.lock`
- [X] T012 [US3] Name the new release and its Rust version in `Makefile`, `verify/deductive/run-verus.sh`, `verify/deductive/README.md`, `verify/README.md`, `CONTRIBUTING.md`, `.github/workflows/verify.yml`
- [X] T013 [US3] Run `make verify-deductive`, and with `MUTANTS=1`; the fingerprints in `verify/deductive/mirrors.toml` stay the same
- [X] T014 [US3] Run the tests of `verify/` and the proofs that use these packages (`make verify-decoding P=links`) with Kani 0.68.0

## Phase 6: Polish

- [X] T015 Compare the instruction counts with `make bench-compare BASE=master`; record and explain in `specs/019-upgrade-dependencies/result.md`
- [X] T016 [P] List the held-back dependencies with version, latest version and reason in `specs/019-upgrade-dependencies/result.md`
- [X] T017 [P] Tell users in `CHANGELOG.md`
- [X] T018 Run every part of `make test`, and the checks in `specs/019-upgrade-dependencies/quickstart.md`
- [X] T019 See the workflows in `.github/workflows/` run on GitHub with the new actions (the maintainer reported on 2027-01-02 that they pass, the verification workflows included)

## Dependencies & Execution Order

- T001 → T002 → T003 → T004, T005. T006 and T007 edit `core/Cargo.toml` too, so they follow T003.
- T008, T009 and T010 are independent of everything else. T011 → T012 → T013, T014.
- Phase 6 follows all stories.

## Parallel Example

T008, T009, T010 and T011 touch different files and can run side by side with Phase 3.

## Implementation Strategy

MVP: User Story 1, the only part that reaches users. Stories 2 and 3 follow; each can be left out
without harm to the others.
