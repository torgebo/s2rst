# Data Model: A Mutant Campaign That Passes and Decides

## 1. Mutant

One file, `verify/mutants/M-NNN-<slug>.patch`: headers, a blank line, a one-defect diff. The headers
are specified in [contracts/mutant-campaign.md](contracts/mutant-campaign.md).

Rules: the id is unique and equals the file's; there is at least one check; every check passes on the
unmodified library; the defect never changes in this feature.

### Changes

| Id | Targets | Checks before | Checks after | Tier |
|----|---------|---------------|--------------|------|
| `M-336` | P-IEXP-01 → P-IEXP-03 | `iv_exp::p_iexp_01_grow__xnoninv` | test T | slow → none |
| `M-343` | P-IEXP-03 | `iv_exp::p_iexp_03__mneg` | test T | slow → none |
| `M-344` | P-IEXP-03 | `iv_exp::p_iexp_03__mneg` | test T | slow → none |
| `M-345` | P-IEXP-03 | `iv_exp::p_iexp_03__mpos` | test T | slow → none |
| `M-346` (new) | P-IEXP-01 | – | `iv_exp::p_iexp_01_grow__xnoninv`, `__xinv` | slow |
| `M-347` (new) | P-IEXP-01 | – | `iv_exp::p_iexp_01_shrink__xnoninv`, `__xinv` | slow |
| `M-621` | P-CAVAL-02, P-CAARI-01 | `ca_val::p_caval_02__ari`, `ca_ari::p_caari_01` | the same | none → slow |

Test T is `core --test cpp_values_diff s1_interval_matches_cpp`.

`M-346` and `M-347` each change one returned value in the early tests of
`core/src/s1/interval.rs`, `expanded`: `full()` to `empty()` when growing, `empty()` to `full()` when
shrinking.

## 2. Check result

| Result | From a harness | From a test |
|--------|----------------|-------------|
| detected | `FAILED`, `RETURNS` | `test result: FAILED` |
| missed | `SUCCESSFUL` | only `test result: ok` |
| known time-out | `KNOWN-TIMEOUT` | – |
| broken | anything else (`OOM`, `TIMEOUT`, `ERROR`, no result) | no `test result` line |

## 3. Outcome

The first rule that applies:

1. The patch does not apply, there is no check, or any check is broken: `error`.
2. Any check missed the defect: `survived`.
3. Any check detected it: `killed`.
4. Otherwise (every check is a known time-out): `no-verdict`.

`error` and `survived` fail the campaign. An outcome holds for the library state it was measured on;
a change to the mutated code makes it stale until the mutant runs again.

## 4. Property records affected

| Entry | Status | Mutants after |
|-------|--------|---------------|
| P-IEXP-01 | proven (unchanged) | `M-346`, `M-347` |
| P-IEXP-03 | not-proven, tool limit (unchanged) | `M-336`, `M-343`, `M-344`, `M-345`, by the C++ test |
| P-CAVAL-02, P-CAARI-01 | proven (unchanged) | unchanged |
