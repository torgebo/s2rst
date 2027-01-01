# Contract: the report and the workflow

## Report

Written to the run's summary page in CI and to the terminal locally, from the same data. In this order:

1. **Verdict** in one sentence: pass or fail, how many benchmarks were compared, and of which two commits.
2. **Not valid**: what does not fit together (a missing part, another version or tool, an invalid acceptance
   line). Any entry here is a fail.
3. **Over the limit**: name, base, change, difference in percent; the largest first. Then the lines to copy
   ([acceptance-line.md](acceptance-line.md)).
4. **Failed**: benchmark file, which version, the last lines of its output. Files with the same output are
   named together.
5. **Accepted**: as 3, with the reason and the commit.
6. **Bench-Accept lines without effect**.
7. **Dearer by more than 1 %, within the limit**, and **cheaper by more than 1 %**.
8. **New** and **removed** benchmarks.
9. The limits, and the measuring tools' versions.

Sections without an entry are left out. A benchmark whose own file differs between the versions is marked
"benchmark changed". A list of over 50 entries is cut with the number left out; the JSON has them all.

## Workflow `.github/workflows/bench.yml`

| Property | Value |
|----------|-------|
| Runs on | `pull_request`, `push` to `master`, `workflow_dispatch` with an optional base |
| Only for changes in | `core/src/**` (not `*_tests.rs`), `core/benches/**` (not `baselines/`), `core/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `tools/bench-compare/**`, `Makefile`, the workflow |
| Base | pull request: `origin/<target branch>`; push: the version `master` had before; by hand: the input |
| Permissions | `contents: read` only. No secrets |
| Newer push to a pull request | cancels the run for the older one. Runs on `master` are never cancelled |
| Jobs | `measure` (4 machines, each measuring **both** versions of its files) → `instruction counts` (report and verdict) |
| Kept | `instruction-counts` artifact: the JSON of both versions, 90 days |

- The last job runs even if a measuring job failed, so there is always a report. A missing part is a
  failure.
- `instruction counts` is the name to require, if the maintainer ever makes the check required. Because of
  the filter on changes, a pull request without it must then be handled as well (research R8).
