# Quickstart: Checking the Mutant Campaign

Run from the repository root with Kani 0.68.0 installed. `run-mutants.sh` works on `HEAD` in
throwaway worktrees and changes only `verify/MUTANTS.md`. Formats:
[contracts](contracts/mutant-campaign.md).

## 1. The mutants of this feature

```sh
make verify-mutants M="M-336 M-343 M-344 M-345"     # tests only, about 2 minutes
make verify-mutants M="M-346 M-347"                 # proofs, a few minutes
VERIFY_SLOW_HARNESS_TIMEOUT=60m make verify-mutants M=M-621   # about 20 minutes
```

Expected: all killed, `0 survived, 0 no-verdict, 0 error`, exit 0.

## 2. The same checks pass without the defects

```sh
cargo test -p s2rst --test cpp_values_diff s1_interval_matches_cpp
make verify-harness H=iv_exp::p_iexp_01_grow__xnoninv     # and __xinv, and the two shrink__ ones
```

Expected: the test reports 1 passed, not 0; each harness is `SUCCESSFUL`.

## 3. The campaign still fails when it should

The runner's own test covers every outcome, the columns and the log names with stand-ins, in seconds:

```sh
(cd verify && cargo test --test run_mutants)
```

With real tests, in a scratch clone and never in this tree, add temporary patches made from `M-344`:

| Case | Header | Expected |
|------|--------|----------|
| a check that misses the defect | `Test: core --lib s1::interval` | `survived`, exit 1 |
| a check that does not exist | `Test: core --test no_such_test` | `error`, exit 1 |

## 4. Logs

```sh
make verify-mutants M=M-720
ls verify/target/mutant-worktrees/ | grep '[":<>|*?]'      # after deleting logs with old names
```

Expected: two separate test logs for `M-720`, and no output from the second command.

## 5. The whole leg, records and gate

```sh
VERIFY_SLOW_HARNESS_TIMEOUT=60m make verify-mutants M='M-3*'   # 47 killed
shellcheck verify/run-mutants.sh
(cd verify && cargo test --test property_kinds)
git diff --stat master -- core/                                # empty
make test
```

## 6. On CI (after the maintainer's push)

Start the `verify` workflow by hand, or wait for its weekly run.

- `mutants (3)`: 47 killed, 0 without a verdict, under 60 minutes (SC-001, SC-002).
- `mutants (6)`: `M-621` killed, at most 30 minutes after the line of `M-620` (FR-007, research R9).
- The first weekly run gives every mutant its recorded outcome, except `M-222`, which CI skips
  (SC-006).
- Every mutant leg passes in two consecutive weekly runs (SC-003).
- SC-005: on a branch not meant for merging, reduce the workflow to one mutant leg, give one of its
  mutants a check that misses its defect, run it, and download that leg's logs.
