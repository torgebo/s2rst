# Data Model: Instruction counts checked in CI

Plain JSON files and values in memory; nothing is stored beyond a run's artifacts.

## Benchmark name

`<file>::<function>` or `<file>::<function>/<id>`, without spaces. `<file>` is the benchmark file without
`.rs`. The group that the harness puts between the two is left out. Example:
`region_coverer::bench_covering_cap`.

- Names are unique within a version. Two benchmarks with one name are an error, not a choice of one.
- New benchmark files are found by listing `core/benches/*.rs` in each version, so there is no second list
  (FR-001). The time benchmarks are in `core/benches/wall/` and are not matched.

## Measurement (one version, one or more files)

| Field | Meaning |
|-------|---------|
| `role` | `base` or `head` |
| `commit` | Full hash. For `head`, also `dirty: true` if the working tree has changes |
| `programs` | Folder the programs were built in. It must differ between base and head (research R3) |
| `rustc`, `runner`, `valgrind`, `cpu` | What it was measured with |
| `files` | Per benchmark file: `status` (`ok`, `build-failed`, `run-failed`, `no-count`, `absent`), `error` (the last lines of output, if not `ok`), `counts` (name → instructions) |

`absent` means that this version has no such file. Every file of either version has an entry for both, so a
report can tell "missing in this version" from "not measured".

**Validation when parts are put together**: the same `commit` for the same `role`; the same `rustc`,
`runner` and `valgrind` in base and head of one part (the runner may differ only if the two lock files name
different versions); every file of both versions present exactly once. Any violation fails the check.

## Comparison (one benchmark)

With `b` the count of the base and `h` that of the change:

| State | Condition | Fails the check | In the report |
|-------|-----------|-----------------|---------------|
| failed | its file is not `ok` in a version that has it | yes | yes |
| over | `h − b > 10` and `100 × (h − b) > 3 × b`, not accepted | **yes** | yes |
| accepted | as `over`, with an accepted increase that matches | no | yes, with the reason |
| listed | not over, and `100 × abs(h − b) > b` | no | yes |
| new / removed | only in the change / only in the base | no | yes |
| unchanged | anything else | no | only in the total |

Whole numbers only, so there is no rounding at the limit. Both limits and the 1 % for listing are constants
in one place (FR-004).

## Accepted increase

| Field | Rule |
|-------|------|
| `target` | `<file>`, `<file>::<function>` (all its ids) or a full name. No patterns, and nothing that means "all" |
| `reason` | Not empty |
| `commit` | The commit whose message has the line |

Taken from the messages of the commits in `base..head`. Invalid, and failing the check, if the reason is
missing or if neither version has a benchmark that `target` names. If `FILES` left out the file of a target that
exists, the target cannot be checked: it is mentioned and is not an error. A target with nothing over the limit is
mentioned in the report and is not an error.

## Verdict

`fail` if there is any `failed` or `over` benchmark, any invalid accepted increase, or any violation above.
Otherwise `pass`. There is no third outcome: a comparison that could not be made is a `fail` (spec, Edge
Cases).
