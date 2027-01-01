# Contract: the local command

CI runs the same targets (FR-010).

## Targets

```text
make bench-compare [BASE=<ref>] [FILES="<file> …"]      measure both versions, then report
make bench-measure [BASE=<ref>] [FILES=…] [SHARD=i/n]   measure only, write the part's JSON
make bench-report  [BASE=<ref>] [FILES=…]               put the parts together, report, decide
make bench-compare-test                                 the tool's own tests (no benchmark is run)
```

- `BASE` defaults to `origin/master`. The version compared with is the **merge base** of `BASE` and `HEAD`,
  so commits that reached `master` after the branch left it do not count for or against the change.
- The change is the **working tree**, uncommitted edits included. Accepted increases are read from commits
  only.
- `FILES` names benchmark files without `.rs`. An unknown name is an error.
- `SHARD=i/n` takes the `i`-th of `n` parts of the files. All parts together are all files, each once. The
  division depends only on the files present, so all machines agree on it.
- Each version has its own source and build folder, and every program run is checked to come from the folder
  of its version (research R3). The base's is `base-<commit>` and is used again in the next run; the change's
  is `head`. The role is part of the name because with `BASE=HEAD` both versions have the same commit.
- `bench-report` takes the same `BASE` and `FILES` as the measuring, to know which files must have been
  measured. Parts left from an earlier run are deleted before measuring and refused if their commits differ.
- Everything is written below `target/bench-compare/`. The base is unpacked there; the user's checkout,
  branches and index are not touched.

## Exit status

| Status | Meaning |
|--------|---------|
| 0 | pass |
| 1 | fail: over the limit, a benchmark failed, or an accepted increase is invalid |
| 2 | wrong use: unknown ref, file or part, or a tool is missing. The message says what to install |

`bench-measure` gives 0 once it has written its part, even if a benchmark failed: the failure is in the part,
and only the report decides. Otherwise a failed benchmark would show as two failed checks.

Through `make` both 1 and 2 show as a failed target; the message tells them apart.

## What it needs

Rust, Python 3.10 or later (standard library only), Valgrind, and the benchmark runner in the version that
`Cargo.lock` names. If the runner on `PATH` has another version, the right one is installed below
`target/bench-compare/`, not into the user's Cargo folder. If base and change name different versions, each
gets its own.

## The existing target

`make bench-iai` runs all files in `core/benches/*.rs`, as its description says (FR-011). `make baseline`
keeps its selection of three.
