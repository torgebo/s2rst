# Research: Instruction counts checked in CI

All measurements are from 2027-01-01, on 0.6.0 (`2b8ed41`), an 8-thread workstation, Valgrind 3.22.0 and
benchmark runner 0.20.0, unless a line says otherwise.

## R1. How far do counts vary when nothing changed?

All 47 files, 384 benchmarks: one build run twice, and a second build of the same source in another folder.

| Comparison | Benchmarks that differ | Largest difference |
|------------|------------------------|--------------------|
| Same build, run twice | 54 | 0.24 % (`shape_tracker::polyline_point_tracking`, 78 instructions) |
| Two builds in two folders | 54 | 0.22 % (the same one) |
| Earlier sample: 37 benchmarks, run three times | 16 | 0.59 % (`value_lexicon::add_pairs_10k`) |

The large differences are all in code that uses `HashMap` or `HashSet`, whose seed is random in every
process.

**Corrected during the implementation**: this table led to "the folder adds nothing", which is wrong. Its two
folders had paths of about the same length. The *length* of the program's path changes counts by up to 5.7 %,
in benchmarks that use no hash table, and the same way every time. See R11.

**Decision**: one run per version; limit 3 % and 10 instructions, as in the spec; listing from 1 %.

**Rationale**: the limit is five times the largest difference seen. Applied to spec 017's recorded counts,
the rule finds nothing over the limit in the real change (SC-003), and 34 benchmarks over it in the reverse
change, among them all coverings of loops and polygons (SC-001).

**Alternatives considered**: a fixed hash seed, which would change library code for the benefit of a
benchmark; the smallest of several runs, which costs time and is not needed at 3 %; 1 %, which spec 017
would have failed four times for changes nobody made on purpose.

**On GitHub's machines**, five runs in which both versions have the same library:

| Run | Compared | Equal, of 384 | Over 0.1 % | Largest difference |
|-----|----------|---------------|------------|--------------------|
| 53165505395 | `bd8ad47` and the branch, before its commits were squashed | 324 | 4 | 0.23 % (`shape_tracker::polyline_point_tracking`) |
| 53172898150 | `bd8ad47` and the branch, one commit (`733a120`) | 326 | 7 | 0.24 % (`value_lexicon::add_int64_10k`) |
| 53179340772 | `bd8ad47` and `master` after the merge (`49d4b4d`) | 329 | 3 | 0.30 % (`boolean_operation::intersection_two_squares`) |
| 53184732884 | `49d4b4d` and itself, started by hand | 328 | 5 | 0.30 % (`shape_tracker::polyline_point_tracking`) |
| 53191242639 | `49d4b4d` and itself, started by hand | 331 | 3 | 0.32 % (`value_lexicon::add_pairs_10k`) |

Base and change are measured on the same machine, so only the variation within one machine counts. The limit of
3 % stands: it is nine times the largest difference.

## R2. Compare with what?

**Decision**: with the merge base of the change and its target, built and run on the same machine, in the
same job.

**Rationale**: counts depend on the compiler (`stable` moves every six weeks) and on the processor, since
the system's maths and memory functions pick a version for it. Recorded counts would report both as changes
of the library. On a pull request, GitHub checks out the merge with the target branch; the merge base is
then the target's version at that time, so only the pull request's own effect is seen.

**Alternatives considered**: counts committed to the repository (need an update for every compiler release
and every accepted change); counts kept from the last run on `master` (another machine); a hosted service for
benchmark results (an account, a secret, and write access for forks).

## R3. Two versions must never share a build folder

Built one after the other with one `CARGO_TARGET_DIR`, the second version took **0.13 s**: Cargo names the
package by its path *within* the workspace and decides by file times, so it took the first version's programs
for the second's. A benchmark that had been made to crash then "passed". A check built that way would compare
a version with itself and always pass.

**Decision**: each version has its own source and its own build folder. The base is unpacked; both its folders
are named after its commit. The change is the working tree, with a build folder of its own. The role is in the
name too: with `BASE=HEAD` both versions have the same commit, and must still be built apart.
The tool checks that every program it runs lies in the folder of its version, and a test covers that.

**Cost**: the dependencies are built twice, about 140 s of processor time more per machine.

**Alternatives considered**: `git worktree` for the base, which leaves records in the user's repository;
switching branches in the user's checkout, which touches their files. `git archive` does neither.

## R4. Reading the counts

**Decision**: run each file with `--output-format=json` and read `Ir` for each benchmark. The name is made
from `benchmark_file`, `function_name` and `id`.

**Found out**:

- A benchmark that panics ends its whole file: exit status 1, and a line that is not JSON on the standard
  output. Benchmarks after it do not run. So the exit status decides whether a file is `ok`, and its counts
  are used only then.
- A built program can be run without `cargo bench`, given `GUNGRAUN_HOME` and the runner on `PATH`, and
  `cargo bench --no-run --message-format=json` names the program of each file. So the tool knows exactly
  which program it runs, which R3 needs. (Corrected after the first run on GitHub: the library reads
  `GUNGRAUN_RUNNER` only while it is compiled. Setting it for the run had no effect, which did not show on a
  computer with the runner on `PATH`; on GitHub no benchmark ran.)
- If one file does not compile, Cargo starts no further ones and exits with 101. Files without a program after
  that are built again one by one, so that only the broken one is reported as `build-failed`.
- Both versions' programs must be run from paths of the same length (R11). The tool puts a hard link to each
  program in `run/base/` or `run/head/`.
- The harness has its own limits (`--callgrind-limits='ir=3%'`) and comparison with saved counts. They need
  both versions' results in one folder and fail for either limit, not only when both are passed, and they
  know nothing of accepted increases, new benchmarks or a joint report. Not used.

**Alternative considered**: reading the text output, as spec 017's probe did. It works, but the format is made
for people.

## R5. Time, and how many machines

| Step | Processor time, per version |
|------|-----------------------------|
| Dependencies and library | about 140 s |
| Linking the 47 programs (whole-program optimisation) | about 700 s, 15 to 18 s each |
| Running the 47 programs | 514 s; `density_tree` alone 104 s, `region_coverer` 42 s |

Both versions: about 2,700 s. GitHub's machines for public repositories have 4 processors.

**Decision**: 4 machines. Files sorted by name, every fourth to the same machine; each machine measures both
versions. The busiest gets about 1,120 s of processor time, which is 5 minutes at this computer's speed, and
an estimated 7 to 8 on GitHub's, plus 1 to 2 for setting up.

**Rationale**: one machine would take about 12 to 18 minutes, too close to SC-005's 15. Six would save
perhaps two minutes, but the account runs a limited number of jobs at once, and `verify` alone has over 20:
on the last push to `master`, jobs of `test` waited up to five minutes for a machine. Dividing by measured
time would save about a minute and need a list to maintain.

**Alternative considered**: keeping the base's build between runs. Every merge to `master` makes a new base,
so it would rarely help.

**Measured on GitHub**, in the five runs of R1. The time is from the start of the workflow to its result. The
third, the first on `master`, built the runner in every part, 71 s in the one looked at: `master` does not see
a pull request's cache. The others had it from the cache.

| Run | Result after | The four parts ran | Longest wait of a part for a machine |
|-----|--------------|--------------------|--------------------------------------|
| 53165505395 | 8 min 0 s | 2 min 46 s to 7 min 32 s | 11 s |
| 53172898150 | 4 min 54 s | 3 min 26 s to 3 min 42 s | 3 s |
| 53179340772 | 11 min 6 s | 3 min 59 s to 5 min 26 s | 5 min 26 s |
| 53184732884 | 5 min 22 s | 3 min 43 s to 4 min 51 s | 4 s |
| 53191242639 | 5 min 12 s | 2 min 33 s to 4 min 42 s | 3 s |

A wait as long as in the third run, together with a part as slow as in the first, would take about 13 minutes.

**The other checks** do the same work in the same time (`test`: 259 s for all its jobs, 228 to 257 s on four
earlier pull requests). But 20 jobs ran at once, which seems to be the account's limit, and four of them were
this workflow's. The jobs of `test` waited 34 to 167 s, and up to 379 s in the run before; on the four earlier
pull requests it was at most 13 s. Such waits also happened without this workflow: up to 211 s on `master` at
`45a9c53`. `verify` still finishes last, after 889 s (636 to 1,053 s before).

## R6. Tools on GitHub's machines

**Decision**: Valgrind from the system's packages. The runner through `cargo install --locked` in the version
named by `Cargo.lock`, kept in GitHub's cache under that version.

**Rationale**: the library refuses to work with a runner of another version, so the lock file must decide.
Installing took 103 s here (277 s of processor time), so it is worth keeping.

**Alternative considered**: the project's own action
([`setup-gungraun`](https://gungraun.github.io/gungraun/latest/html/installation/ci.html)), which installs
both. It would be one more outside action to trust, and the local command needs its own way in any case. A
change that updates the runner needs two versions at once.

## R7. Language and place of the tool

**Decision**: one Python file, `tools/bench-compare/bench_compare.py`, standard library only, with its tests
beside it.

**Rationale**: it starts programs, reads JSON and writes Markdown. The project already has Python tools, and
GitHub's machines have Python. The tests use a small temporary repository and a stand-in for `cargo`, so they
run in seconds and cover the path from the command line to the verdict.

**Alternatives considered**: a Rust program in the workspace (one more crate to build before every run, and
in every `make test`); shell with `jq` (hard to test).

## R8. The workflow

- **Its own file**, `bench.yml`. `test.yml` mirrors `make test`, of which benchmarks are no part (FR-014).
- **Filter by path**, as in `verify.yml`. A pull request that changes only documents has no such check at
  all. If the maintainer makes the check *required*, GitHub waits for ever for a check that was filtered out;
  the filter must then move into a first job. Not done now, since `master` has no required checks.
- **Runs on `master` are never cancelled**, also not by waiting: GitHub keeps only one waiting run per group,
  so each pushed version needs its own group (FR-012, story 4).
- **The summary page** of the run takes Markdown from a job, without write access. Comments on the pull
  request would need it, and forks do not get it (FR-013).

## R9. Accepted increases

**Decision**: lines `Bench-Accept: <target> <reason>`, searched in all messages of `base..head`, anywhere in
the message ([contract](contracts/acceptance-line.md)).

**Rationale**: Git's own trailers must be in the last paragraph. Merging by squash joins the messages of all
commits into a list, which moves them. Names have no spaces, so no separator is needed.

**Known limit**: the line does not say how large the increase may be. A later commit of the same pull request
can make it larger; the report shows it.

## R10. Rules that change with it

Constitution, Principle V: "MUST NOT be run as part of an ordinary change" becomes: contributors need not run
them, CI compares them for every change that can affect them. It also gets the harness's present name, how far
counts vary, and the limit. That changes the meaning, so the version goes from 1.2.0 to 1.3.0.
`CONTRIBUTING.md` and the Makefile's comments follow in the same change.

## R11. What the implementation showed

Measured on 2027-01-01 with the tool as it is in this change, on the computer of R1, in scratch clones.

### The length of a program's path changes its counts

The first version of the tool ran each program where Cargo had put it: below `base-<commit>/` or `head/`. Ten
comparisons of one version with itself all passed, but with the same differences every time: 13 benchmarks of
`closest_edge_query` and `shape_index` came out 5.2 to 5.7 % *cheaper* in the change, others up to
1 % dearer. That is more than the limit. A real increase of 5 % would have passed there.

| Tried | Result |
|-------|--------|
| The two programs, run from the same path | equal counts: the compiled code does not differ |
| One program, 17 path lengths from 1 to 129 characters more | 22.4 to 23.8 million instructions for the same benchmark, constant within steps of 16 characters |
| Other working folder, longer `GUNGRAUN_HOME`, larger environment | no effect |
| Costs by function | all functions of the library equal; only the C library's `memmove` differs (2.4 against 3.7 million) |

The path is on the program's stack, so its length moves addresses. Lists that grow are then copied more or less
often. **Decision**: both versions are run from `run/base/<file>` and `run/head/<file>`, which have the same
length; a test covers it.

**Known limit**: a change in what the library allocates can move the same benchmarks by a few percent, without
any change in its own work. `CONTRIBUTING.md` says so. Such an increase can be accepted like any other.

### Results

| Criterion | What was compared | Result | Time |
|-----------|-------------------|--------|------|
| SC-001 | 0.6.0 with the old covering code, 2 files | Fails: 9 of 36 over the limit, first `bench_built_polygon/vertices_100000` (48,052 → 546,549,892) and `bench_built_loop/vertices_100000` (71,235 → 353,238,748) | 75 s |
| SC-002 | One version with itself, all files, ten times | Ten passes. 314 of 384 benchmarks equal in all ten; largest difference 0.72 % (`shape_tracker::polyline_point_tracking`; 0.77 % in two earlier runs) | about 4 min each |
| SC-003 | Spec 017's change, `45a9c53~1` to `45a9c53`, all files | Passes: 378 compared, 4 rose by more than 1 %, the most 1.75 % (`shape_nesting_query::nesting_query_chain_depth_20`), as spec 017 found. With the unequal paths it was 2.09 % | 522 s |
| SC-004 | A benchmark that crashes on purpose | Fails, names the file and shows the message | 26 s |
| SC-004 | The branch, all files | "384 benchmarks compared" | |
| (T018 d) | A changed comment in the library | Passes, nothing listed | 52 s |
| SC-006 | The old covering code on the branch, all files: four parts and a report, and the one command | The same 9 names | 542 s and 227 s |
| SC-006 | The old covering code on `master`, on GitHub: pull request 20, run 53196539562 | Fails: 384 compared, the same 9 names. The smallest is 3.24 % over (`bench_covering_loop_256_vertices`; 3.23 % on this computer). The checks `test` and `coverage` fail too, in five tests | 5 min 20 s |
| SC-007 | The page of that run, read by the maintainer | Clear: which benchmark got dearer, and by how much | |
| (T036) | Pull request 21, only documents under `specs/` | `instruction counts` does not start; `CI`, `test` and `coverage` do | |
| SC-008 | The same with one `Bench-Accept` line, 2 files | 1 accepted, with its reason; the other 8 still fail | 45 s |

The four parts ran one after the other, with builds, so their time says nothing about SC-005.

### Found on the way

`s2::cap::quickcheck_tests::prop_serde_roundtrip` failed once in `make test`. The test was wrong, not the
library. It is corrected on `master` by a change of its own (`fdf7ce8`), since this feature changes nothing under
`core/`.

## R12. Requirements checked

| Requirement | Checked by |
|-------------|------------|
| FR-001, FR-011 | Files are found by `core/benches/*.rs`, nowhere listed; `make -n bench-iai` names 47; 384 compared |
| FR-002 | Both versions built and run by one job; reports of parts with different tools are refused (tests `Parts`) |
| FR-003 | Path lists in `bench.yml`, read against R8; `actionlint` finds nothing. Run on GitHub for pull requests, a push to `master` and by hand; not started for documents (R11) |
| FR-004, FR-005 | Tests `States`, at the exact limits; the two numbers are constants at the head of the tool |
| FR-006 | Tests `Measuring` and `Parts`; the crash above |
| FR-007 to FR-008b | Tests `Accepting`; the accepted increase above. Squashed and merged messages by test only |
| FR-009 | Tests `Report`; the summary file written by the four parts' report. The page on GitHub is clear (SC-007, R11) |
| FR-010 | CI calls `make bench-measure` and `make bench-report`, which use the same code as `make bench-compare` |
| FR-012 | Artifact `instruction-counts`, 90 days. Downloaded from all five runs of R1; kept until 2027-04-01 |
| FR-013 | `contents: read`, no secret in the file |
| FR-014 | `make -n test` names no benchmark; the workflow is a file of its own |
| FR-015 | Principle V (1.3.0), `CONTRIBUTING.md` |

SC-005: the results came after 5 to 11 minutes. Its second half, that the existing checks take no longer, holds for
their work but not for their waiting (R5). SC-006 and SC-007 are confirmed on GitHub
(R11). Nothing is open.
