# Tasks: Declare and test every supported Python version

**Input**: Design documents from `/specs/020-python-version-coverage/`

**Prerequisites**: plan.md, spec.md, research.md, quickstart.md

## Phase 1: Setup

- [X] T001 Run every step of `python/Makefile`'s `test` on 3.9–3.15 in a separate copy; record the result in `specs/020-python-version-coverage/research.md`

## Phase 2: User Story 1 - Every supported version is tested (P1)

**Goal**: one CI check per version. **Independent test**: the suite passes on all seven versions.

- [X] T002 [US1] Pass `--ignore-unused-allowlist` to stubtest on Python 3.9 only, with the reason, in `python/Makefile`
- [X] T003 [P] [US1] Run the job `python` once per version with `UV_PYTHON` and `fail-fast: false` in `.github/workflows/test.yml`
- [X] T004 [P] [US1] Describe how to choose the version in `CONTRIBUTING.md`
- [X] T005 [US1] Run `make -C python test` with `UV_PYTHON` on all seven versions; confirm that on 3.9 a wrong stub still fails

## Phase 3: User Story 2 - Users see that their version is supported (P2)

**Goal**: the metadata lists what is tested. **Independent test**: read the metadata of a built wheel.

- [X] T006 [US2] Add the classifiers for 3.14 and 3.15, and a comment that names the CI list, in `python/pyproject.toml`
- [X] T007 [P] [US2] Tell users in `CHANGELOG.md`
- [X] T008 [US2] Build the wheel: one `cp39-abi3` file, the seven versions in its metadata, and the tests pass with it installed on each

## Phase 4: Polish

- [X] T009 [P] Correct the comments about PyO3 0.24 in `python/Cargo.toml` and `.github/workflows/CI.yml`
- [X] T010 Run `make test`
- [X] T011 See the seven checks pass on GitHub (the maintainer reported on 2027-01-02 that the workflows pass). If the branch protection requires `python`, it needs the new names

## Dependencies

T002 before T005; T006 before T008; T010 after all edits; T011 after the maintainer's push. Tasks marked
[P] touch different files. User Story 1 alone is a useful first step.
