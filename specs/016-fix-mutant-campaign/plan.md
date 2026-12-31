# Implementation Plan: A Mutant Campaign That Passes and Decides

**Branch**: `tb/016-frm/1` | **Date**: 2026-12-31 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/016-fix-mutant-campaign/spec.md`

## Summary

Four changes to the mutant campaign, none to the library:

1. `M-336`, `M-343`, `M-344` and `M-345` keep their defects and are decided by the existing C++
   comparison test instead of a proof that cannot see or cannot finish them (research R1, R2).
2. Two new mutants, `M-346` and `M-347`, give P-IEXP-01's growing and shrinking clauses mutants
   that the proofs do kill (R3).
3. `M-621` moves to the campaign's longer time limit (R4).
4. `run-mutants.sh` writes log names that can be uploaded and do not collide, takes a detected
   defect as a kill even if another check has a known time-out, and shows each mutant's test
   checks in `MUTANTS.md` (R5, R6). A committed test covers these rules (R8).

The records and the contributor guidance follow (R7).

## Technical Context

**Language/Version**: Bash and the Python 3 embedded in `run-mutants.sh`; Rust stable for the
tests; Kani 0.68.0 with CBMC 6.11.0.

**Primary Dependencies**: none new.

**Storage**: files under `verify/`; logs under `verify/target/`, which git ignores.

**Testing**: `verify/tests/run_mutants.rs` (new) for the runner, in the `cargo test` of `verify/`
that every per-change `make verify-*` leg starts with; `make verify-mutants M=…`; `make test`;
`shellcheck`.

**Target Platform**: GitHub `ubuntu-latest` (4 vCPUs, 16 GB); Linux workstation.

**Project Type**: verification tooling and records of a library.

**Performance Goals**: leg 3 under 60 minutes on CI (SC-002), estimated at 35 to 45; `M-621` at
most half of its limit (measured: 26 %).

**Constraints**: no change under `core/`; no mutant's defect changes; Kani only under the memory
guard.

**Scale/Scope**: 1 script and its test, 5 patch headers, 2 new patches, 1 workflow comment, 6 record
files.

No unknown is left open; research R0 to R9 resolves them with measurements.

## Constitution Check

| Principle / rule | Assessment | Status |
|------------------|-----------|--------|
| **I. Upstream Parity** | No library change. The deciding test compares with C++ vectors | ✅ Pass |
| **II. Robustness & Memory Safety** | No library change; Kani stays under the guard | ✅ Pass |
| **III. Test-Backed Changes** | The runner's new behaviour has a committed test that fails on the old runner (R8). The mutants' checks are shown with and without their defects (quickstart §1, §2) | ✅ Pass |
| **IV. Thin, Synchronized Bindings** | Not touched | ✅ Pass |
| **V. Measured Performance** | No performance change to the library | ✅ Pass |
| **Workflow: verification records** | Updated in the same change (R7) | ✅ Pass |

**Gate result: PASS.** **Post-design re-check:** still PASS.

## Project Structure

### Documentation (this feature)

```text
specs/016-fix-mutant-campaign/
├── spec.md, plan.md, research.md (R0–R9), data-model.md, quickstart.md
├── contracts/mutant-campaign.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
verify/run-mutants.sh                       # outcome rule, log names, MUTANTS.md columns, header
verify/tests/run_mutants.rs                 # new: outcomes, columns and log names of the runner
verify/mutants/M-{336,343,344,345,621}-*    # headers only
verify/mutants/M-{346,347}-*                # new
verify/MUTANTS.md                           # regenerated
verify/README.md                            # outcomes, `Test:` header, re-running after a change
verify/known-timeouts.txt                   # its note on the campaign
verify/values/{PROPERTIES,EVALUATION}.md    # P-IEXP-01, P-IEXP-03; a spec-016 part
VERIFIED_TYPES.md                           # the mutants row; section 2.4's range
.github/workflows/verify.yml                # the mutants job's timing comment
```

**Structure Decision**: everything stays in the existing campaign. No new script, target or job:
the runner's test joins the tests that `verify/` already has.

## Order of work

1. The runner's test, then the runner (R5, R6, R8).
2. The patches (R1 to R4), each run through the new runner.
3. All of leg 3, `M-621`, and the seven mutants whose logs collided.
4. The records, from those runs.
5. After the maintainer's push: the CI evidence (SC-001 to SC-003, SC-005, SC-006,
   FR-007).

Step 1 comes first because its new columns rewrite every row of `MUTANTS.md`.

## Risks

- **Merge with spec 015**, whose branch edits five of the same files: `verify.yml`, `MUTANTS.md`,
  `VERIFIED_TYPES.md`, and `PROPERTIES.md` and `EVALUATION.md` in `verify/values/`. `MUTANTS.md` is
  generated, so regenerate it rather than merging it by hand; both features add a part at the end of
  `EVALUATION.md`, and both stay. The ids do not clash (015 uses `M-938` to `M-943`).
- **`M-621` on a slow runner.** Its time beyond 12 minutes on CI is not known, because the limit
  cut it off. The new limit allows about four times the time measured here. R4 has the fallback.

## Complexity Tracking

No exceptions.
