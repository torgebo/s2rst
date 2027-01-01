---

description: "Task list for instruction counts checked in CI (spec 018)"
---

# Tasks: Instruction Counts Checked in CI

**Input**: `specs/018-instruction-count-ci/` (plan, spec, research R1–R10, data-model, contracts, quickstart).

**Tests**: the plan requires them (Principle III, R7). Each is written first and seen to fail.

**Rules for every task**

- **Commits.** One per task marked **Commit**, local only. Nothing is pushed; tasks that need a push are
  marked **Maintainer**.
- **No library change.** Nothing under `core/` is edited in this tree. Slow or crashing code for a proof goes
  into a scratch clone.
- **The tool** is `tools/bench-compare/bench_compare.py`, its tests are
  `tools/bench-compare/test_bench_compare.py`: Python 3.10 or later, standard library only, two-line SPDX
  header, no Google attribution. Below they are called *the tool* and *the tests*.
- **The tests** start no benchmark, no Valgrind and no real Cargo, and take seconds. They use a temporary Git
  repository, and stand-ins for `cargo`, `gungraun-runner` and `valgrind` that come first on `PATH`.

| Story | Priority | Phase |
|-------|----------|-------|
| US1 A slowdown is caught before the merge | P1 | 3 |
| US2 An intended increase is accepted, on the record | P2 | 4 |
| US3 The same comparison locally | P2 | 5 |
| US4 The counts of every merged version are kept | P3 | 6 |

---

## Phase 1: Setup

- [X] T001 Create the branch `tb/018-frm/1` from `master`, and commit `specs/018-instruction-count-ci/` as it is. **Commit**
- [X] T002 Create `tools/bench-compare/bench_compare.py` with the SPDX header, a module text that points to `specs/018-instruction-count-ci/contracts/`, the sub-commands `compare`, `measure` and `report` (each only failing with "not implemented" for now), and the constants in one block at the top, the only place that has them (FR-004): `LIMIT_PERCENT = 3`, `LIMIT_INSTRUCTIONS = 10`, `LIST_PERCENT = 1`, `LIST_ENTRIES = 50`
- [X] T003 Create `tools/bench-compare/test_bench_compare.py` with the helpers all tests use: a temporary repository with two commits and a few `core/benches/*.rs`; a stand-in `cargo` that answers `bench --no-run --message-format=json` with one `executable` line per file and writes that program below `CARGO_TARGET_DIR`; programs that print given counts in the harness's JSON form (one object per benchmark, `benchmark_file`, `function_name`, `id`, `profiles[].data.parts[].metrics.Ir.values.new`; take a real line from `/tmp/claude-1000/s/828635385174/scratchpad/t18/out.json`, or make one as R4 says). Each can be told to fail
- [X] T004 Add the target `bench-compare-test` to `Makefile` (`python3 -B -m unittest`, so that no `__pycache__` is left behind), in the benchmarking part, with a `##` help text. It must not be reachable from `make test`

---

## Phase 2: Foundational

**Purpose**: counts of two versions, and a state for each benchmark. Every story needs both.

### Tests

- [X] T005 Tests for names and counts in `tools/bench-compare/test_bench_compare.py`: `<file>::<function>` and `<file>::<function>/<id>`, without the group; two benchmarks with one name are an error; a program with exit status 1 gives `run-failed` and its counts are **not** used, although lines before the crash are valid; a line that is not JSON in a run with status 0 is an error; a run with no benchmark gives `no-count`
- [X] T006 Tests for building and running in the same file: base and change get different source and build folders, also with `BASE=HEAD`; **a program that lies outside its version's build folder is refused** (R3's trap, with a stand-in `cargo` that names the other version's program); a file that does not compile is `build-failed` and the files Cargo then left out are built again one by one and are `ok`; a file only in one version is `absent` in the other; the user's checkout, index and branches are as before
- [X] T007 Tests for the states in the same file, one per row of the table in `data-model.md`, and the limits exactly: base 1,000 → 1,030 is not over and 1,031 is; base 8 → 18 is not over and is listed, 19 is over; base 100,000 → 101,000 is unchanged and 101,001 is listed; the same for decreases; base 0 does not divide by zero

### Implementation

- [X] T008 The versions, in `tools/bench-compare/bench_compare.py`: find the merge base of `BASE` and `HEAD`; unpack it with `git archive` to `target/bench-compare/base-<commit>/src` (to a temporary name first and then renamed, so that an interrupted run leaves no half folder); the change is the working tree, with `dirty` if it has changes. Build folders: `target/bench-compare/base-<commit>/build` and `target/bench-compare/head/build`. The list of files is `core/benches/*.rs` of each version
- [X] T009 Building: `cargo bench --manifest-path <source>/Cargo.toml -p s2rst --bench … --no-run --message-format=json`, with the version's `CARGO_TARGET_DIR`, and the repository root as working directory for both, so that both use one toolchain. Base and change one after the other, each with all processors. Take the program of each file from the messages and check that it lies in the version's build folder. Files without a program are built again one by one
- [X] T010 Running: each program directly with `--bench --output-format=json`, `core/` of its version as working directory, the folder of its runner first on `PATH`, and a `GUNGRAUN_HOME` of its own per version; as many at once as there are processors. The file's status as in `data-model.md`, with the last lines of the output as `error`
- [X] T011 The runner and the tools' versions: read the version of `gungraun-runner` from each version's `Cargo.lock`; use the one on `PATH` if it matches, otherwise `cargo install --locked --root target/bench-compare/runner-<version>`; exit status 2, with what to install, if Valgrind or the base is missing
- [X] T012 The comparison: the state of each benchmark by `data-model.md`, in whole numbers (`h − b > 10` and `100 × (h − b) > 3 × b`). T005 to T007 pass. **Commit** (T002–T012)

**Checkpoint**: the tool can measure two versions and knows the state of each benchmark.

---

## Phase 3: User Story 1 - A slowdown is caught before the merge (P1) 🎯 MVP

**Goal**: every pull request that can change the counts gets a verdict and a readable report.

**Independent test**: with the covering code from before spec 017 the check fails and names the covering
benchmarks; with a changed comment it passes.

### Tests

- [X] T013 [US1] Tests for parts and their joining in `tools/bench-compare/test_bench_compare.py`: for `n` = 1 to 5 and any number of files, the parts together are all files, each once; the report **fails** if a part is missing, if a file is reported twice, if two parts name different commits, or if `rustc`, runner or Valgrind differ between base and change (the runner may, if the two lock files do); `measure` gives status 0 when a benchmark failed, and `report` then 1
- [X] T014 [US1] Tests for the report in the same file: the order of the sections and "sections without an entry are left out" of `contracts/report-and-workflow.md`; the largest increase first; both counts and the percentage; "benchmark changed" where the benchmark's own file differs; a list of over 50 is cut and says how many are missing; the number of benchmarks compared is in the first sentence; names with Markdown characters do not break a table; no comparable benchmark at all is a fail

### Implementation

- [X] T015 [US1] `measure` with `SHARD=i/n` in `tools/bench-compare/bench_compare.py`: files of both versions sorted by name, every `n`-th; writes `target/bench-compare/parts/part-<i>-of-<n>.json` with the fields of *Measurement* in `data-model.md`, after deleting older parts
- [X] T016 [US1] `report`: reads the parts, checks them as in `data-model.md`, prints the report to the terminal, appends it as Markdown to `$GITHUB_STEP_SUMMARY` if that is set, writes `target/bench-compare/counts.json`, and gives status 0 or 1. T013 and T014 pass
- [X] T017 [US1] The targets `bench-measure` and `bench-report` in `Makefile`, with `BASE ?= origin/master`, `FILES` and `SHARD`; values are passed in quotes. **Commit** (T013–T017)
- [X] T018 [US1] **Proof with the real benchmarks** (SC-001, SC-003, SC-004). In scratch clones, with the tool called directly: (a) 0.6.0 with the old covering code (quickstart §3), files `region_coverer` and `polygon`: fails, `bench_built_loop/vertices_100000` and `bench_built_polygon/vertices_100000` at the top; (b) `45a9c53` against `45a9c53~1`, all files: nothing over the limit; (c) a benchmark made to crash: fails and is named; (d) a changed comment in the library: passes. Put the results in `specs/018-instruction-count-ci/research.md` as R11
- [X] T019 [US1] Create `.github/workflows/bench.yml` by the table in `contracts/report-and-workflow.md`: a heading comment in the style of `test.yml`; `permissions: contents: read`; the path list for `pull_request` and for `push`; `workflow_dispatch` with an optional `base`. Job `measure`: matrix 1 to 4, `fail-fast: false`, `timeout-minutes: 30`, checkout with `fetch-depth: 0`, Rust stable, Valgrind from `apt-get`, the runner's folder from `actions/cache` with the version in the key, `make bench-measure SHARD=i/4`, upload of the part. Job `instruction counts`: needs `measure`, `if: ${{ !cancelled() }}`, `make bench-compare-test`, download of the parts, `make bench-report`. The base by event: `origin/<target branch>`, `github.event.before`, or the input. Values from the event reach the shell only through `env:`, never inside `run:` text
- [X] T020 [US1] In the same file, `concurrency`: a newer push to a pull request cancels the older run; on `master` each run has a group of its own (`github.run_id`) and is never cancelled. Check the file with a YAML parser, and with `actionlint` if it is installed. Run the steps of both jobs by hand in a fresh scratch clone, parts 1 to 4 and then the report, with the environment variables that GitHub sets. **Commit** (T018–T020)

**Checkpoint**: the check is complete except for accepting an increase. It could be merged like this.

---

## Phase 4: User Story 2 - An intended increase is accepted, on the record (P2)

**Goal**: a line in a commit message lets one named increase through, and the report says so.

**Independent test**: quickstart §4.

- [X] T021 [US2] Tests in `tools/bench-compare/test_bench_compare.py`, one per row of the last table in `contracts/acceptance-line.md`, and: the line in the first, the middle and the last paragraph; after blanks and `*` or `-`; several lines; a target that is a file, `file::function` (all its ids) and a full name; an id does not match another id that starts with it; `bench-accept:` and `Bench-Accept` without the colon are not read; a line in the base's own history is not read; a file left out by `FILES` is mentioned and does not fail; the line printed for a failed benchmark is accepted once a reason is filled in, and **not** while it still says `<reason>`
- [X] T022 [US2] Implement it in `tools/bench-compare/bench_compare.py`: read the messages of `base..head` (`git log --format=%H%x00%B%x00`), check target and reason, state `accepted`, the section *Accepted* with reason and commit, the lines to copy under *Over the limit*, and the closest name for an unknown one. T021 passes
- [X] T023 [US2] Proof with the real benchmarks (SC-008), quickstart §4, in the clone of T018(a): one increase accepted, the others still fail; the squash of two such commits keeps the line and is still read. Add the result to R11. **Commit** (T021–T023)

---

## Phase 5: User Story 3 - The same comparison locally (P2)

**Goal**: one command gives the verdict of CI on a contributor's computer.

**Independent test**: for the change of T018(a), the command names the same benchmarks as the four parts do.

- [X] T024 [US3] Tests in `tools/bench-compare/test_bench_compare.py`: `compare` measures and reports in one step; uncommitted edits are measured; commits that reached the base branch after the branch left it have no effect; an unknown `BASE` or file name gives status 2 and a message without a stack trace; only the files in `FILES` are built and run, and the others are not reported as missing; the base's folder is used again in a second run, and a base from another commit is not
- [X] T025 [US3] Implement `compare` in `tools/bench-compare/bench_compare.py`, and the target `bench-compare` in `Makefile`. T024 passes
- [X] T026 [US3] `bench-iai` in `Makefile` runs every file of `core/benches/*.rs`, found with `$(wildcard …)` (FR-011); `baseline` keeps its three through `P0_IAI`. Correct the comments of that part: what the suite is, how far counts vary (R1), and that CI compares them. Check with `make -n bench-iai` that it names 47 files and none of `wall/`
- [X] T027 [US3] Proof (SC-002, SC-006): ten comparisons of one version with itself, all files, ten passes (the build is made once; run it in the background); and for the change of T018(a), all files, `compare` and the four parts with `report` name the same benchmarks. Add both to R11, with the largest difference seen. **Commit** (T024–T027)

---

## Phase 6: User Story 4 - The counts of every merged version are kept (P3)

**Goal**: the counts of each version on `master` can be downloaded for at least 90 days.

**Independent test**: take `counts.json` of two runs, and compare them without running anything.

- [X] T028 [US4] Test in `tools/bench-compare/test_bench_compare.py`: `counts.json` has every benchmark of both versions with its full name, both commits and the tools' versions, and is written for a failing check too
- [X] T029 [US4] Upload `target/bench-compare/counts.json` in the last job of `.github/workflows/bench.yml` as `instruction-counts`, `retention-days: 90`, also if the verdict was a fail; the parts only for a day. **Commit**

---

## Phase 7: Rules, documents and the whole

- [X] T030 [P] Amend Principle V in `.specify/memory/constitution.md` (R10, FR-015): Gungraun, formerly `iai-callgrind`; counts repeat to within 1 %, not exactly; CI compares them for every change that can affect them, with the limit of 3 % and 10 instructions; contributors need not run them, and they stay outside `make test`; an intended increase is accepted in a commit message. Adjust the rationale. Version 1.3.0, *Last Amended* with the day's date. Check `.specify/templates/` for text that repeats the old rule
- [X] T031 [P] `CONTRIBUTING.md`: replace "don't run them as part of a normal change" (line 57 on) with a short part on the check: what it compares, `make bench-compare BASE=… FILES=…`, what it needs, how to accept an increase, and **keep the `Bench-Accept` line when squashing**. Use the example of `contracts/acceptance-line.md`
- [X] T032 Run in parallel: `make test`; `make bench-compare-test`; quickstart §2 in this tree. Confirm that `git diff master -- core/ python/ wasm/` is empty and that `make -n test` names no benchmark target (FR-014)
- [X] T033 Go through FR-001 to FR-015 and SC-001 to SC-008 against the result; write what was checked where, and what is open until the first run on GitHub, at the end of `research.md`. Correct `spec.md` (status) and `plan.md` if the work differs from them. **Commit** (T030–T033)

### On GitHub (Maintainer)

- [X] T034 **Maintainer**: push the branch and open the pull request (quickstart §5.1). The check compares all benchmarks and passes. Note the time from push to result (SC-005: 15 minutes) and whether the other checks got slower, in `research.md`. This pull request changes nothing under `core/`, so every difference in the report's data is variation on GitHub's machines: note the largest in R1. If it is above 1 %, look at the limit in `spec.md` again before merging
- [X] T035 **Maintainer**: after the merge (GitHub offers a start by hand only for a workflow that is on `master`), start it once by hand with a base, and see that the run on `master` passed and that `instruction-counts` can be downloaded (story 4). Compare the variation with T034's in `research.md`. *Done; started by hand twice, both times with the default base `origin/master`, so the field for another base has not been used yet*
- [ ] T036 **Maintainer**: a draft pull request with the old covering code: the check names the same benchmarks as the local command (SC-006), and the page answers "which one, and by how much" within a minute (SC-007). A pull request with only a document gets no check. Close both without merging. *Done: pull request 20, the same 9 names. Open: whether the page answers within a minute, which the maintainer judges; the pull request with only a document*

---

## Dependencies

```text
Setup (T001–T004) → Foundational (T005–T012) → US1 (T013–T020) → US2 (T021–T023)
                                                               → US3 (T024–T027)
                                                               → US4 (T028–T029)
US2 + US3 + US4 → rules and the whole (T030–T033) → GitHub (T034–T036)
```

- US2, US3 and US4 each need US1 (the report), and not each other. They edit the same two Python files, so one
  person does them one after another.
- T023 and T027 use the clone made in T018.
- T035 can only be done after the merge, T034 and T036 before it or after.

## What can run at the same time

- **Writing**: T030 and T031, in different files, at any time after US2.
- **Measuring**: the builds use all processors, so (a), (c) and (d) of T018 share one build of the base and
  run together as one job; (b) runs after them, while T019 is written. T027's ten comparisons run in the
  background during T028 and T029.
- **Checking**: the three parts of T032.

## Strategy

1. **MVP**: phases 1 to 3. Every pull request gets a verdict. An intended increase would show as a failed
   check, which blocks nothing today, since `master` has no required checks.
2. Then US2, before the first intended increase comes along; then US3 and US4.
3. Phase 7 belongs in the same pull request: until the constitution is amended, the check contradicts it.
