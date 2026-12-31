# Research: A Mutant Campaign That Passes and Decides

Spec: [spec.md](spec.md). All measurements are from 2026-12-31, on the workstation (8 cores, 30 GB),
in throwaway clones of `7c57182`, through `run-mutants.sh`, one harness at a time per clone. Three
clones ran at once, so the times are upper estimates for this machine.

## R0: Measurements

| Mutant | Check | Result | Time |
|--------|-------|--------|------|
| `M-336`, `M-343`, `M-344`, `M-345` | `cpp_values_diff s1_interval_matches_cpp` | all 4 killed | 106 s for the four, builds included |
| `M-343` | `iv_exp::p_iexp_01_shrink__xinv` | killed | 2,284.9 s |
| `M-346` (new) | `iv_exp::p_iexp_01_grow__xnoninv` / `__xinv` | killed by both | 24.6 s / 15.1 s |
| `M-347` (new) | `iv_exp::p_iexp_01_shrink__xnoninv` / `__xinv` | killed by both | 15.3 s / 32.9 s |
| `M-621` | `ca_val::p_caval_02__ari` | killed | 249.5 s |
| `M-621` | `ca_ari::p_caari_01` | killed | 930.5 s |

Known negatives, so that a kill means something:

- `M-344`'s defect with the interval's unit tests as its check: **survived**, exit 1. Those tests
  do not see it, so they cannot be its check.
- The same defect with a test that does not exist: **error**, exit 1.

The recorded outcomes of all 404 mutants were compared with the CI run of 2026-12-28. Besides
`M-222`, which CI skips, only `M-336` and `M-343` differ (FR-010).

## R1: What decides `M-336`

**Decision:** `Test: core --test cpp_values_diff s1_interval_matches_cpp`, with no `Expect-Fail`
harness and no `Tier`. `Targets` becomes P-IEXP-03, the property the defect breaks.

**Rationale:** the defect gives a wrong result that still contains the original, so only a statement
of the exact result can see it. That is P-IEXP-03, which does not finish. The C++ rows check the
same statement on samples.

**Alternatives considered:**

- *Keep P-IEXP-01 as the target:* impossible; the mutated library satisfies it.
- *Target `p_iexp_03__mpos`:* it timed out at 60 minutes on `M-345`, where nearly every growth is a
  counterexample, so there is no reason to expect a verdict here.
- *A new proof over a small grid of intervals:* more code for the same samples the C++ rows give.
- *Remove the U-011 guard in the mutant as well:* that changes the defect (FR-001).

## R2: What decides `M-343`, `M-344` and `M-345`

**Decision:** the same test for all three, and no harness. P-IEXP-03 stays not proven, and its
members keep running weekly in the `slow` job, as `known-timeouts.txt` requires.

**Rationale:** the test kills each in under half a minute. Dropping the timed-out harness satisfies
FR-005: the runner would otherwise wait an hour for each.

**Alternatives considered:** `p_iexp_01_shrink__xinv` does kill `M-343`, which would be proof
evidence. It took 38 minutes here and could exceed 60 on CI, and it would use up most of SC-002's
budget. The evaluation records the measurement, so the option stays known.

## R3: P-IEXP-01's own evidence

**Decision:** two new mutants, each one word in the early tests of `expanded`:

- `M-346`: growing past the whole circle returns the empty interval, not the full one.
- `M-347`: shrinking to nothing returns the full interval, not the empty one.

Each names both proofs of its clause (`xinv`, `xnoninv`), with `Tier: slow`, as they are weekly.

**Rationale:** both are plausible slips, since the two branches mirror each other. FR-002 asks only
about growth. The shrinking clause had no mutant either, and closing that costs under a minute.

**Alternatives considered:** other single defects in growth (a wrong high bound, no early test, an
inverted guard) end in the guard and give the full interval, as `M-336` does.

## R4: `M-621`'s time limit

**Decision:** add `Tier: slow`, which gives it the 60-minute limit on CI. Both harnesses stay.

**Rationale:** `p_caari_01` proves in 15.8 s on the library, but needs 930.5 s to fail on this
defect, over the 12-minute limit. In CI it has finished just inside that limit in five weeks and
outside it in three. 930.5 s is 26 % of 60 minutes. The leg takes 25 to 40 minutes of its 6 hours.

**Alternatives considered:**

- *Drop `p_caari_01` from the mutant:* loses one of the two targets (FR-007).
- *Split `p_caari_01`:* changes a proof, the catalogue and the CI suite for one mutant's sake. It is
  the fallback if CI shows more than 30 minutes.
- *Raise the default limit:* weakens the per-change budget for every harness.

## R5: Log names

**Decision:** `<id>.<module>.<harness>.log` for harnesses (each `::` becomes `.`), and
`<id>.test<N>.<directory>.log` for tests, where `N` counts the mutant's `Test:` headers from 1. The
path is built once and used for both the file and the message.

**Rationale:** `::` is what the upload rejects. A Rust identifier has no dot, so the replacement
cannot make two names equal. The number fixes a second fault found here: seven mutants (`M-720`,
`M-728`, `M-929`, `M-932`, `M-934`, `M-967`, `M-971`) run two tests in one directory, and the second
overwrites the first's log.

**Alternatives considered:** packing the logs into an archive in the workflow leaves the names, and
the overwriting, as they are.

## R6: Outcomes and the table

**Decision:** count the checks' results and derive the outcome in this order: an error gives
`error`; else a check that passed gives `survived`; else a check that failed gives `killed`; else,
when every check ended in a known time-out, `no-verdict`. `MUTANTS.md` gets a `Test` column.

**Rationale:** the only change from today is a detected defect with a known time-out elsewhere, now
`killed`, not `no-verdict` (spec, Edge Cases). Nothing that fails the campaign now would pass
(FR-009). Without the column, a mutant decided by a test shows an empty cell and its evidence cannot
be told from a proof (FR-006); 38 existing mutants have a `Test:` header the table hides.

**Alternatives considered:** a separate outcome such as `killed-by-test` would break every reader of
the outcome column for something the new column already shows.

## R7: Records and guidance

- `verify/values/PROPERTIES.md`: P-IEXP-01's mutants become `M-346`, `M-347`; P-IEXP-03's become
  `M-336`, `M-343` to `M-345`, marked as killed by the C++ test; a dated status note.
- `verify/values/EVALUATION.md`: a spec-016 part with the cause, R0's table and the criteria. The
  dated earlier parts stay; the notes on `M-344` and `M-345` get a pointer to it.
- `VERIFIED_TYPES.md`: 47 `M-3NN`; only `M-539` without a verdict; the range to `M-347`.
- `verify/README.md`: the `Test:` header and the condition that CI also runs that test on the
  unmodified library, the outcome rule, the runner's own test, and the rule that a change to code a
  mutant touches requires running that mutant again, with the command that lists them.
- `verify/known-timeouts.txt` and `verify.yml`: their comments on the campaign.
- `PROPERTIES_BY_KIND.md` and `.html` list no mutants and no status changes, so they stay as they
  are. The `property_kinds` test confirms it.

## R8: The runner's own test

**Decision:** a committed test, `verify/tests/run_mutants.rs`. It copies `run-mutants.sh` into a small
git repository of its own under `CARGO_TARGET_TMPDIR`, with stand-ins for `run-verify.sh` and, first
on the `PATH`, for `cargo`. The stand-ins report the status that the harness's or the test's name
asks for. The test then checks the outcomes, the exit code, the columns and the log names.

**Rationale:** Principle III asks that a behaviour change come with a test, and one-off runs in a
scratch clone would not catch a later regression. The rules under test are the runner's, so neither
Kani nor a real build is needed, and it takes seconds. The `verify/` crate's tests already run at
the start of every per-change `make verify-*` leg, so no job or target is added. They are not part
of `make test`.

**Alternatives considered:** a shell script with its own Makefile target would need a new CI step.
Real mutants would need Kani and an hour for the known time-outs.

## R9: Reading `M-621`'s time on CI

**Decision:** use the time between the log lines of `M-620` and `M-621` as an upper bound for the
slower proof, and require at most 30 minutes.

**Rationale:** a passing leg uploads no logs, so the proof's own time is not available. The interval
also holds the build and the other proof. In the five weekly runs where `M-621` was killed it was 11
to 15 minutes, so the bound is loose enough to use.
