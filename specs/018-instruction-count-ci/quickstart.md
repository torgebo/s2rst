# Quickstart: does it work?

Formats and exit statuses: [contracts](contracts/). Needs Rust, Python 3.10 or later and Valgrind.

## 1. The tool's own tests (seconds)

```sh
make bench-compare-test
```

Expected: all pass, and no benchmark is run.

## 2. Nothing changed (one file, about 2 minutes the first time)

```sh
make bench-compare BASE=HEAD FILES="value_lexicon shape_tracker"
```

Expected: pass, 0 over the limit. These two files vary most from run to run (R1). For SC-002, ten runs of
all files: `make bench-compare BASE=HEAD`.

## 3. The covering code from before spec 017 (SC-001)

In a scratch copy of the repository, never in the working tree: put `contains_cell` and `intersects_cell` of
`core/src/s2/s2loop.rs` and `polygon.rs` back to their text at `fed4c1d`, and then

```sh
make bench-compare BASE=HEAD FILES="region_coverer polygon"
```

Expected: fail. `region_coverer::bench_built_loop/vertices_100000` and
`region_coverer::bench_built_polygon/vertices_100000` are at the top of the list, and there is a line to copy
for each benchmark over the limit.

## 4. Accepting one of them (SC-008)

Commit the change of §3 in the scratch copy with one of the lines shown, and a reason, in the message. Run
again with `BASE=HEAD~1`.

Expected: that benchmark is listed as accepted, with the reason; the check still fails for the others. Without
the reason, it fails and says so.

## 5. On GitHub (the maintainer pushes)

1. Push the branch and open the pull request. Expected: the check `instruction counts` passes, compares every
   benchmark, and its page shows the report. Note the time from push to result (SC-005).
2. Start the workflow by hand with the branch itself as the base. The differences it lists, all from identical
   code, are the variation on GitHub's machines. Expected: below 1 %. If it is above, the limit in the spec
   must be looked at again.
3. In a pull request that changes only a document, there is no such check.

## 6. What must not have changed

`make test` passes and takes as long as before. `make bench-iai` runs 47 files.
