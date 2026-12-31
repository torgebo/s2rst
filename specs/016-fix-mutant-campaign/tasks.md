---

description: "Task list for a mutant campaign that passes and decides (spec 016)"
---

# Tasks: A Mutant Campaign That Passes and Decides

**Input**: `specs/016-fix-mutant-campaign/` (plan, spec, research R0–R9, data-model,
contracts/mutant-campaign.md, quickstart).

**Tests**: the spec asks for each check to be shown passing without its defect and failing with it
(SC-004). Those are tasks below. The runner's new behaviour gets a committed test, written first
(Constitution III, research R8). No test under `core/` is needed.

**Rules for every task**

- Nothing under `core/` changes, and no existing mutant's diff changes (FR-001, FR-004, FR-013).
- Kani runs only through the Makefile, `run-verify.sh` or `run-mutants.sh`, one at a time.
- Never two runs of `run-mutants.sh` in the same tree: each one's cleanup removes the other's
  worktrees. Runs of more than a few minutes go in the background.
- Temporary patches live in a scratch clone, never in this tree. The clone has only
  what is committed, so copy the working `verify/` (without `target/`) into it first.
- `verify/MUTANTS.md` is only ever written by the runner.
- Nothing is pushed. Tasks that need CI stay open until the maintainer pushes.

| Story | Priority | Phase |
|-------|----------|-------|
| US1 the surviving mutant is explained and killed | P1 | 3 |
| US2 the undecided mutants get a verdict | P2 | 4 |
| US3 the result does not depend on the machine's speed | P2 | 5 |
| US4 a failed leg leaves its logs | P3 | 6 |

## Phase 1: Setup

- [X] T001 Create the local branch `tb/016-frm/1` from `master` at `7c57182`; `git diff master -- core/`
  is empty. Leave the untracked `specs/015-exact-rect-cell-test/` alone. Make a scratch clone in
  the session's scratch directory for T005.

## Phase 2: Foundational (the runner)

**Blocks every story**: the new column rewrites every row of `verify/MUTANTS.md`, and the outcome
rule decides every run below.

- [X] T002 New `verify/tests/run_mutants.rs`, written before the runner changes (research R8). It
  builds a git repository of its own under `CARGO_TARGET_TMPDIR`: a dummy `core/`, a copy of
  `verify/run-mutants.sh`, a stand-in `run-verify.sh` that prints `<harness> <status>`, a stand-in
  `cargo` first on the `PATH`, and one patch per case. Clear git's environment variables, and give
  the commit its own identity, so that the user's settings and repository play no part. Check each
  mutant's outcome and the run's exit code, one run per exit code expected:

  | Checks | Outcome | Exit |
  |--------|---------|------|
  | detected, by a harness; by a test | `killed` | 0 |
  | detected + known time-out, in both orders, and by a test * | `killed` (before: `no-verdict`) | 0 |
  | known time-out only | `no-verdict` | 0 |
  | missed + detected; missed + known time-out | `survived` | 1 |
  | detected + `TIMEOUT`; detected + `OOM`; detected + no result | `error` | 1 |
  | a test with no `test result` line; no check; a patch that does not apply | `error` | 1 |

  Also check the `MUTANTS.md` columns: two `Test:` headers joined, a `|` escaped, an empty cell as
  `–`, and an earlier outcome kept for a mutant that did not run, from an old row and from a new
  one. On the present runner, only the row marked * and the column checks may fail: record that.
- [X] T003 `verify/run-mutants.sh`, outcomes: replace the running `result` with one count per check
  result (detected, missed, known time-out, broken; data-model §2), for tests and harnesses alike.
  Derive the outcome once, after the last check, by the first rule that applies (data-model §3):
  the patch does not apply, there is no check, or any check is broken: `error`; any check missed
  the defect: `survived`; any check detected it: `killed`; otherwise `no-verdict`. The messages on
  standard error, the line per mutant, the summary and the exit codes stay as they are. Update the
  outcomes in the header comment. T002's outcome cases pass.
- [X] T004 `verify/run-mutants.sh`, the Python part: write
  `| Id | Defect | Targets | Expect-Fail | Test | Outcome |` (contract, "`verify/MUTANTS.md`").
  Collect repeated `Test:` headers in a list, since the present dictionary keeps only the last;
  join them with `; `; write an empty cell as `–`; escape `|` in every cell (one existing `Defect`
  contains `||`). `Outcome` stays last, so the existing expression still reads both the old and
  the new rows. Change the page's introduction: a listed harness or test must fail. All of T002
  passes.
- [X] T005 Check the real campaign. In this tree, run the runner on one quick mutant, `M-301`, and
  compare `verify/MUTANTS.md` with `git show HEAD:verify/MUTANTS.md`: 404 rows in both, and the same
  id, defect, targets and outcome in every row; the 38 mutants with a `Test:` header show it. In the
  scratch clone, with patches made from `verify/mutants/M-344-crossing-fix-widened.patch`:
  `Test: core --lib s1::interval` gives `survived`, and `Test: core --test no_such_test` gives
  `error` (quickstart §3).

**Checkpoint**: the runner reports outcomes by the new rule, and no recorded outcome changed.

## Phase 3: US1 — the surviving mutant is explained and killed (P1) 🎯 MVP

**Goal**: `M-336` is killed for a sound reason, and P-IEXP-01's clauses have mutants they kill.

**Independent test**: `make verify-mutants M="M-336 M-346 M-347"` reports 3 killed; the same checks
pass on the unmodified library.

- [X] T006 [P] [US1] `verify/mutants/M-336-expanded-lo-wrong-way.patch`, headers only: `Targets:
  P-IEXP-03`; an empty `Expect-Fail:`; add
  `Test: core --test cpp_values_diff s1_interval_matches_cpp`; remove `Tier: slow` (research R1).
- [X] T007 [P] [US1] New `verify/mutants/M-346-expanded-overgrown-is-empty.patch`: in
  `core/src/s1/interval.rs`, `expanded`, the early test of the growing branch returns
  `Interval::empty()` instead of `Interval::full()`. Headers: `Mutant: M-346`;
  `Targets: P-IEXP-01`; `Expect-Fail: iv_exp::p_iexp_01_grow__xnoninv iv_exp::p_iexp_01_grow__xinv`;
  `Defect: expanded() gives the empty interval, not the full one, when growing past the whole
  circle` (on one line); `Tier: slow` (research R3).
- [X] T008 [P] [US1] New `verify/mutants/M-347-expanded-overshrunk-is-full.patch`: the early test of
  the shrinking branch returns `Interval::full()` instead of `Interval::empty()`. Headers:
  `Mutant: M-347`; `Targets: P-IEXP-01`;
  `Expect-Fail: iv_exp::p_iexp_01_shrink__xnoninv iv_exp::p_iexp_01_shrink__xinv`;
  `Defect: expanded() gives the full interval, not the empty one, when shrinking to nothing`;
  `Tier: slow`.
- [X] T009 [US1] Show the checks pass without the defects (SC-004): the test
  `cargo test -p s2rst --test cpp_values_diff s1_interval_matches_cpp` reports 1 passed, not 0; and
  `make verify-harness H=<h>` is `SUCCESSFUL` for `iv_exp::p_iexp_01_grow__xnoninv`,
  `iv_exp::p_iexp_01_grow__xinv`, `iv_exp::p_iexp_01_shrink__xnoninv` and
  `iv_exp::p_iexp_01_shrink__xinv`. Keep the times for T020.
- [X] T010 [US1] `make verify-mutants M="M-336 M-346 M-347"`: 3 killed, exit 0. Confirm from the logs
  that both harnesses of `M-346` and of `M-347` failed, and that `M-336`'s log says
  `test result: FAILED`.
- [X] T011 [US1] `verify/values/PROPERTIES.md`, row P-IEXP-01: the mutants become `M-346, M-347`; the
  status stays `proven`. Row P-IEXP-03: add `M-336`. Add a dated status note after the spec-004
  note, which stays as it is: `M-336` was killed on 2026-10-13 at `e60a044`, before FR-023's guard;
  the guard now turns its wrong bound into the full circle, which contains the original, so
  P-IEXP-01 holds on the mutated library (FR-003).

**Checkpoint**: the failure in the supplied log is fixed and explained.

## Phase 4: US2 — the undecided mutants get a verdict (P2)

**Goal**: `M-343`, `M-344` and `M-345` are killed in minutes, by a check recorded as a test.

**Independent test**: `make verify-mutants M="M-343 M-344 M-345"` reports 3 killed.

- [X] T012 [US2] `verify/mutants/M-343-crossing-fix-removed.patch`, `M-344-crossing-fix-widened.patch`
  and `M-345-grow-guard-reversed.patch`, headers only: an empty `Expect-Fail:`; add
  `Test: core --test cpp_values_diff s1_interval_matches_cpp`; remove `Tier: slow`; `Targets` stays
  P-IEXP-03. Then `make verify-mutants M="M-343 M-344 M-345"`: 3 killed. (T009 covers the check on
  the unmodified library.)
- [X] T013 [US2] Confirm that `iv_exp::p_iexp_03__mneg` and
  `iv_exp::p_iexp_03__mpos` are still in `verify/known-timeouts.txt` and still selected by the weekly
  `slow` job in `.github/workflows/verify.yml`: no mutant names them any more, but they must keep
  running (research R2). Read only; nothing to change.
- [X] T014 [US2] `verify/values/PROPERTIES.md`: row P-IEXP-03's mutants become `M-336`, `M-343`,
  `M-344`, `M-345`, marked as killed by the C++ comparison test, not by a proof; the status stays
  `not-proven (tool limit)` (FR-006). Extend T011's note to say so.

**Checkpoint**: no mutant of leg 3 waits for a proof that is known to time out.

## Phase 5: US3 — the result does not depend on the machine's speed (P2)

**Goal**: `M-621` finishes well inside its limit, with both of its targets.

**Independent test**: `VERIFY_SLOW_HARNESS_TIMEOUT=60m make verify-mutants M=M-621` reports killed,
its slower harness in at most 30 minutes.

- [X] T015 [US3] `verify/mutants/M-621-add-without-clamp.patch`: add `Tier: slow`; keep both harnesses
  in `Expect-Fail` and both properties in `Targets` (FR-007). Run it as above. Read each harness's
  time from its `run-verify.sh` status line, not from the wall clock (research R0 measured 249.5 s
  and 930.5 s).
- [X] T016 [US3] Show that `ca_val::p_caval_02__ari` and `ca_ari::p_caari_01` are `SUCCESSFUL` on the
  unmodified library (`make verify-harness H=<h>`), and keep the times for T020.

**Checkpoint**: what remains for FR-007 is the time on CI (T025).

## Phase 6: US4 — a failed leg leaves its logs (P3)

**Goal**: every log can be uploaded and traced to its mutant and check.

**Independent test**: run `M-720`: it leaves two test logs, no new log name has a forbidden
character, and a message names a file that exists.

- [X] T017 [US4] First add the log cases to `verify/tests/run_mutants.rs`: two tests in one
  directory leave two logs; no name has a forbidden character; every path that a message names
  exists. They fail on the runner as it is. Then `verify/run-mutants.sh`: build each log's path
  once, and use it for the file and in the message. Names (contract, "Logs"): a harness
  `<id>.<module>.<harness>.log`, each `::` as `.`; a test `<id>.test<N>.<directory>.log`, `N` from 1
  in header order, `/` in the directory as `_`; applying the patch `<id>.apply.log`. "No name
  contains `" : < > | * ?` or a line break." "Two checks of one mutant never share a log." Say so in
  the header comment. The upload step in `.github/workflows/verify.yml` needs no change.
- [X] T018 [US4] Check it in this tree: `make verify-mutants M="M-301 M-720"`, then list only the logs
  newer than the start of the run (`find … -newer`; the older logs there have the old names). Two
  logs for `M-720`, one for `M-301`'s harness, none with a forbidden character.

**Checkpoint**: all four stories are in place.

## Phase 7: Evidence, records and gate

- [X] T019 One run in this tree, in the background, with the final runner and patches:
  `VERIFY_SLOW_HARNESS_TIMEOUT=60m make verify-mutants M="M-3* M-621 M-720 M-728 M-929 M-932 M-934
  M-967 M-971"` (on one line). Expected: 55 killed (47 `M-3NN`, `M-621`, and the seven whose logs
  collided), 0 survived, 0 no-verdict, 0 error; two test logs for each of the seven. Then compare
  `verify/MUTANTS.md` with the CI run of 2026-12-28: outside this feature's mutants only `M-222`
  differs, which CI skips (FR-010; SC-006 waits for T025).
- [X] T020 `verify/values/EVALUATION.md`: a "Spec 016" part at the end: what failed in the eight
  weekly runs; the cause of `M-336` (FR-003); a table of every added or reassigned check with its
  result and time with and without the defect (SC-004); `M-343` by `iv_exp::p_iexp_01_shrink__xinv`
  in 2,284.9 s, as the option not taken; `M-621`'s times and its fallback; the outcome rule and
  T002's cases, old runner and new; what is out of scope (the `slow` job, `M-539`); and SC-001 to
  SC-007, with those that need CI marked open. The earlier parts stay; their two notes that `M-344`
  and `M-345` have no verdict (spec 006's "Measurements" and "After the analysis") get a pointer to
  the new part.
- [X] T021 [P] `VERIFIED_TYPES.md`: the "Mutants" row says 47 `M-3NN` and that only `M-539` has no
  verdict, and that `M-336` and `M-343` to `M-345` are killed by a test, not a proof; section 2.4's
  records say `M-301` … `M-347`.
- [X] T022 [P] `verify/README.md`: the `make verify-mutants` row gives the new outcome rule; step 5,
  "Kill a mutant", describes `Test: <directory> <cargo test arguments>` as the check where no proof
  can decide, on the condition that CI also runs that test on the unmodified library (in `make test`
  or a `make verify-*` leg), since the runner cannot tell a test that always fails from a kill; and
  `Tier: slow` also for a per-change harness that needs the longer limit to fail; a new rule says
  that a change to code a mutant touches requires running that mutant again, with
  `grep -l '^diff --git a/core/src/s1/interval.rs' verify/mutants/*.patch` as the example of how to
  list them (FR-011); the table of files lists `tests/run_mutants.rs`.
- [X] T023 [P] Comments: `verify/known-timeouts.txt` line 8 (no verdict only when every check of the
  mutant is a known time-out; prefer a check that can decide), and the timing comment of the
  `mutants` job in `.github/workflows/verify.yml` (leg 3 no longer waits for `M-343` to `M-345`;
  `M-621` uses the weekly limit). No key of the workflow changes.
- [X] T024 The gate (quickstart §5): `shellcheck verify/run-mutants.sh` shows nothing beyond the two
  findings already on master (SC2015, SC2054); all of `cargo test` in `verify/` passes,
  `run_mutants` and `property_kinds` included; `git diff --stat master -- core/` is empty;
  `git worktree list` shows no leftover of the runner; `make test` passes (SC-007). Then update the
  spec's status, remove the scratch clone, and commit locally with only this feature's files.
  **2026-12-31:** `make test` first failed on `master` too (Rust 1.101's `clippy` lints in `core/`
  and three `serde_json` advisories). A separate commit fixed both (FR-013), and it passes since the
  rebase onto it; "`master`" in the `core/` check above then means that commit.

## Phase 8: On CI (open until the maintainer pushes)

- [ ] T025 Read the first weekly run of `.github/workflows/verify.yml` on the pushed commit:
  `mutants (3)` has 47 killed, 0 survived, 0 no-verdict and 0 errors in under 60 minutes (SC-001,
  SC-002); `mutants (6)` kills `M-621`, at most 30 minutes after the line of `M-620` (FR-007; an
  upper bound, since a passing leg uploads no logs, research R9). If it took longer, read
  `p_caari_01`'s own time from a run on T026's branch that uploads its logs, and if that is more
  than 30 minutes, split it in `verify/src/ca_ari.rs`, with its records (research R4). Every
  mutant's outcome is the one in `verify/MUTANTS.md`, except `M-222`, which CI skips (SC-006).
- [ ] T026 On a branch not meant for merging, reduce `.github/workflows/verify.yml` to the `mutants`
  job with one short series (8), so that the hours of the `slow` job are not spent, and give one of
  its mutants a check that misses its defect. Run the workflow there, download
  `verify-mutant-logs-8` and open the failing mutant's log (SC-005).
- [ ] T027 Every mutant leg passes in two consecutive weekly runs with no change to the code between
  them (SC-003). Record T025 to T027 in the spec-016 part of `verify/values/EVALUATION.md`, and
  replace the plan's estimate for leg 3 in the workflow's comment with the measured time.

## Dependencies

```text
T001 → T002 → T003 → T004 → T005 ─┬→ US1: T006, T007, T008 → T009 → T010 → T011
                                  ├→ US2: T012 → T013 → T014 (after T009, T011)
                                  ├→ US3: T015 → T016
                                  └→ US4: T017 → T018
US1 – US4 → T019 → T020 → T021, T022, T023 → T024 → (push) → T025, T026 → T027
```

- The stories are independent in what they deliver. Three things order them: `M-336` and US2 share
  one check (T009); T011 and T014 edit the same rows; and runs in one tree cannot overlap.
- T002 comes before T003 and T004, so that it is seen to fail on the old runner.
- US4 changes `verify/run-mutants.sh` and its test, as T002 to T004 do, so it follows them.
- T019 comes after every change to the runner and the patches, so that the records rest on one run
  of the final state.

## Parallel work

- **US1**: T006, T007 and T008 are three separate files.
- **Across stories**: the header edits of T006 to T008, T012 and T015 can be made together, and then
  run one after another.
- **While T019 runs**: T021, T022 and T023 can be drafted, being three sets of files the run does not
  read. (The runner copies `verify/` for each mutant, so leave the patches, the scripts and
  `verify/src/` alone.) T020 needs the run's results.

## Implementation strategy

1. **MVP**: phases 1 to 3. Leg 3 no longer fails, for a sound reason. It still takes about 3.5 hours.
2. **US2** brings the leg under an hour and gives the U-011 fix evidence that works.
3. **US3**, then **US4**. Each is one small change.
4. **Phase 7** once, at the end. Phase 8 waits for the push.

## Coverage

| Requirement | Tasks | Requirement | Tasks |
|-------------|-------|-------------|-------|
| FR-001 | T006, T009, T010 | FR-008 | T017, T018, T026 |
| FR-002 | T007, T008, T010, T011 | FR-009 | T002, T003, T005 |
| FR-003 | T011, T020 | FR-010 | T005, T019, T025 |
| FR-004 | T012, T025 | FR-011 | T022 |
| FR-005 | T012, T013 | FR-012 | T011, T014, T019 to T023 |
| FR-006 | T004, T014, T021 | FR-013 | T024 |
| FR-007 | T015, T016, T025 | | |
