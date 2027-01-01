# Implementation Plan: Instruction counts checked in CI

**Branch**: `tb/018-frm/1`  | **Date**: 2027-01-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/018-instruction-count-ci/spec.md`

## Summary

A tool measures the instruction counts of two versions, the change and the version it is based on, and
decides: pass or fail. It is called through the Makefile, by contributors and by a new workflow alike. In CI,
four machines each measure both versions for a quarter of the 47 benchmark files, and a last job puts the
parts together, writes the report to the run's page and gives the verdict. An increase of more than 3 % and
more than 10 instructions fails, unless a line in a commit message accepts it.

No library code changes.

## Technical Context

**Language/Version**: Python 3.10 or later, standard library only, for the tool; GitHub Actions; Make. The
benchmarks are Rust stable, as they are.

**Primary Dependencies**: none new in any crate. On the machine: Valgrind, and `gungraun-runner` in the
version of `Cargo.lock` (0.20.0).

**Storage**: JSON below `target/bench-compare/`; in CI an artifact kept for 90 days.

**Testing**: `unittest` beside the tool, with a temporary repository and a stand-in for `cargo` (R7);
quickstart for the real thing.

**Target Platform**: GitHub `ubuntu-latest` (4 processors, 16 GB); Linux workstation.

**Project Type**: CI and developer tooling of a library.

**Performance Goals**: result within 15 minutes of the push (SC-005); estimated 8 to 10 once the machines
have started.

**Constraints**: no secrets, no write access; no effect on `make test`; the user's checkout is not touched;
the two versions never share a build folder (R3).

**Scale/Scope**: 47 benchmark files, 384 benchmarks; 1 tool and its tests, 1 workflow, 4 new Makefile targets
and 1 corrected, 2 documents.

The variation on GitHub's machines was confirmed by the first runs there: 0.32 % at most (R1).

## Constitution Check

| Principle / rule | Assessment | Status |
|------------------|-----------|--------|
| **I. Upstream Parity** | No library change. Accepted increases keep parity ahead of speed | ✅ Pass |
| **II. Robustness & Memory Safety** | No library change | ✅ Pass |
| **III. Test-Backed Changes** | The tool has tests for every state of the verdict, and for R3's trap | ✅ Pass |
| **IV. Thin, Synchronized Bindings** | Not touched | ✅ Pass |
| **V. Measured Performance** | Makes the "regression gate" real. Its sentence "MUST NOT be run as part of an ordinary change" stands against it | ⚠️ Amended in this change (FR-015, R10) |
| **The gate** | `make test` stays as it is. CI calls Makefile targets only | ✅ Pass |
| **Dependencies, licensing** | No new crate; new files carry the two-line SPDX header | ✅ Pass |

**Gate result: PASS**, on condition that the amendment (1.2.0 → 1.3.0) is part of the same change.
**Post-design re-check:** still PASS.

## Project Structure

### Documentation (this feature)

```text
specs/018-instruction-count-ci/
├── spec.md, plan.md, research.md (R1–R10), data-model.md, quickstart.md
├── contracts/bench-compare-command.md, acceptance-line.md, report-and-workflow.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
tools/bench-compare/bench_compare.py        # new: measure, compare, report
tools/bench-compare/test_bench_compare.py   # new: its tests
Makefile                                    # bench-compare, -measure, -report, -compare-test; bench-iai
.github/workflows/bench.yml                 # new
.specify/memory/constitution.md             # Principle V, version 1.3.0
CONTRIBUTING.md                             # the check, the local command, accepting an increase
```

**Structure Decision**: the tool is beside the other developer tools under `tools/`. Nothing goes into
`core/`, so the published crate does not change.

## Design notes

- **Measuring and deciding are separate steps** with JSON between them. CI runs the first on four machines and
  the second once; locally, `make bench-compare` runs both.
- **Order within a machine**: build base, build change, then run the programs of both, several at a time. Counts
  do not depend on the load.
- **Nothing passes by absence** (FR-006): the last job knows all files of both versions and fails for each one
  that no part reports.
- **Order of work**: tool with tests; local command and proof with spec 017's code (SC-001, SC-006); workflow;
  accepted increases; rules and documents; first run on GitHub.

## Complexity Tracking

No violation to justify. The amendment of Principle V is a change of the rule, by the rule's own procedure.
