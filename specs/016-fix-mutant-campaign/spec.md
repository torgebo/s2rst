# Feature Specification: A Mutant Campaign That Passes and Decides

**Feature Branch**: `tb/016-frm/1`

**Created**: 2026-12-31

**Status**: Implemented 2026-12-31. Open: the CI evidence (T025 to T027), which needs a push.

**Input**: User description: "Identify and improve the mutant failure as observed in CI", with the
log of the weekly job `mutants (3)` of 2026-12-28 (run 52316878391, commit `7c57182`): 41 killed,
`M-336` survived, `M-343` to `M-345` without a verdict, and the upload of the job's logs rejected.

## Context

### What fails

The weekly campaign injects one defect at a time and expects a named proof to fail on it. All eight
weekly runs on the current release (2026-11-09 to 2026-12-28) were read:

| Finding | Seen | Effect |
|---------|------|--------|
| `M-336` survives | 8 of 8 runs | Fails leg 3 every week |
| `M-343`, `M-344`, `M-345` give no verdict | 8 of 8 runs | Does not fail the leg; takes about 3 of its 3.5 hours and yields no evidence |
| `M-621` ends in a time-out, counted as an error | 3 of 8 runs (11-09, 11-16, 12-14) | Fails leg 6 in those weeks |
| Upload of the logs is rejected | Every failed leg read | The evidence of a failure is lost with the runner |

### Why `M-336` survives

`M-336` makes `Interval::expanded` move the low bound the wrong way. Its target, P-IEXP-01, says
that a grown interval contains the original.

- It was killed on 2026-10-13, at `e60a044`. That commit predates the fix for U-011 (spec 004,
  FR-023), which made growth return the full interval whenever the computed bounds do not contain
  the original. The outcome was never re-established after the fix.
- With the fix in place, the wrong low bound is almost always caught by that guard, and the result
  becomes the full interval. The full interval contains everything, so P-IEXP-01 holds.
- Reproduced natively on 140,866 expansions: none broke containment, and 137,545 were wrongly
  full. For example, `[0, 0]` grown by 1 gives the full circle, not `[-1, 1]`.

So the library is correct and P-IEXP-01 is true. What is wrong is the evidence: the growing clause
of P-IEXP-01 is too weak to see this defect. The property that states the exact result, P-IEXP-03,
does not finish.

### What already detects these defects

The library's ordinary tests were run on each mutant, in scratch copies:

| Mutant | Unit tests of the interval | Comparison with the C++ vectors |
|--------|----------------------------|---------------------------------|
| `M-336` | fail | fails |
| `M-343` | fail | fails |
| `M-344` | **pass** | fails |
| `M-345` | fail | fails |

No defect of the four could reach a release unnoticed. The campaign can already take an ordinary
test as a mutant's check (spec 007).

### Decisions this spec takes by default

- **A mutant is never deleted or weakened to make the campaign pass** (spec 004, T040). A mutant
  that survives gets a check that sees its defect.
- **An ordinary test is acceptable evidence** where no proof can decide in the time available. The
  records must then say that the evidence is a test, not a proof.
- **The library does not change.** No defect in it was found.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The surviving mutant is explained and killed (Priority: P1)

As the maintainer, I want `M-336` killed by a check that really sees its defect, and P-IEXP-01's
evidence corrected, so that leg 3 passes for a sound reason.

**Why this priority**: It is the failure in the log, it recurs every week, and a job that is always
red hides new failures.

**Independent Test**: Run the campaign for `M-336` alone: it is killed. Run the same check on the
unmodified library: it passes.

**Acceptance Scenarios**:

1. **Given** the library with `M-336`'s defect, **When** its campaign entry runs, **Then** it is
   reported killed.
2. **Given** the unmodified library, **When** the same check runs, **Then** it passes.
3. **Given** the growing clause of P-IEXP-01, **When** its record is read, **Then** it names a
   mutant killed by that clause on the current library, or says why no single defect can break it.

---

### User Story 2 - The undecided mutants get a verdict (Priority: P2)

As the maintainer, I want `M-343`, `M-344` and `M-345` decided, so that the U-011 fix has evidence
and the leg stops spending three hours to learn nothing.

**Why this priority**: It does not fail the job, but the fix's exactness has no working evidence in
CI: `M-343`, recorded as killed, has not been killed in any of the eight runs.

**Independent Test**: Run the campaign for the three mutants: each is killed, in minutes.

**Acceptance Scenarios**:

1. **Given** any of the three defects, **When** its campaign entry runs on the CI machine, **Then**
   it is reported killed.
2. **Given** leg 3 of the weekly campaign, **When** it runs, **Then** no mutant in it ends without
   a verdict.
3. **Given** P-IEXP-03, **When** its record is read, **Then** it is still listed as not proven, and
   its mutants' evidence is described as coming from tests.

---

### User Story 3 - The campaign's result does not depend on the machine's speed (Priority: P2)

As the maintainer, I want `M-621` to finish well inside its limit, so that a red leg 6 means a
problem in the code or the proofs.

**Why this priority**: It failed three of the last eight weeks without any change to the code.

**Independent Test**: Run `M-621` on the CI machine several times and compare its time with its
limit.

**Acceptance Scenarios**:

1. **Given** `M-621`'s defect, **When** its entry runs on the CI machine, **Then** it is killed
   using at most half of its time limit.

---

### User Story 4 - A failed leg leaves its logs (Priority: P3)

As a contributor, I want to download the logs of a failed mutant leg, so that I can diagnose it
without repeating a run of several hours.

**Why this priority**: It causes no failure, but it made this one harder to diagnose.

**Independent Test**: Make a mutant leg fail on purpose, then download its logs and open the one for
the failing mutant.

**Acceptance Scenarios**:

1. **Given** a leg with a failing mutant, **When** the job ends, **Then** its logs can be
   downloaded, and each can be traced to its mutant and its check.
2. **Given** a message that names a kept log, **When** a reader looks for that name, **Then** a log
   with exactly that name exists.

---

### Edge Cases

- **A check that fails for another reason.** A mutated copy that does not build must not count as a
  kill. Nor must a test that fails on the unmodified library too. The campaign cannot see that
  itself, so a test may decide a mutant only if CI also runs it on the unmodified library.
- **Several checks on one mutant.** If one check detects the defect and another times out as it is
  known to, the mutant has been detected. If a check that finished missed the defect, it survived.
- **Two checks with similar names.** Log names must stay distinct once they are made portable.
- **A stale outcome.** An outcome recorded before a change to the mutated code may no longer hold,
  as with `M-336` and `M-343`.
- **A mutant skipped in CI.** `M-222` needs a larger machine; its outcome stays as recorded.

## Requirements *(mandatory)*

### Functional Requirements

**The surviving mutant**

- **FR-001**: `M-336` MUST be killed on the current library by a check that passes without the
  defect. Its defect MUST stay the same.
- **FR-002**: The growing clause of P-IEXP-01 MUST have a mutant that it kills on the current
  library. If the U-011 guard makes that impossible for a single defect, the catalogue MUST say so.
- **FR-003**: The records MUST explain why `M-336` stopped being detected.

**The undecided mutants**

- **FR-004**: `M-343`, `M-344` and `M-345` MUST each get a verdict on the CI machine, from a check
  that passes without the defect. Their defects MUST stay the same.
- **FR-005**: Deciding a mutant MUST NOT require waiting for a proof already known to time out.
- **FR-006**: P-IEXP-03 MUST remain recorded as not proven unless it is proven. Evidence from a test
  MUST be distinguishable from evidence from a proof.

**Reliability and diagnosis**

- **FR-007**: `M-621` MUST be killed on the CI machine with a margin of at least half its time
  limit, without losing either of the two properties it targets.
- **FR-008**: The logs of a failed mutant leg MUST be downloadable, under names that identify the
  mutant and the check. Messages that name a log MUST use the same name.
- **FR-009**: A surviving mutant, or an unexpected time-out or error, MUST still fail the campaign.
  The change MUST NOT make any such outcome pass.

**Records and non-intrusiveness**

- **FR-010**: Every recorded outcome MUST match the current library. The latest weekly run already
  confirms all but `M-336`, the undecided mutants and the skipped `M-222`.
- **FR-011**: The contributor guidance MUST say that a change to code a mutant touches requires that
  mutant to be run again.
- **FR-012**: The affected records MUST be updated in the same change: the mutant table, the
  value-type catalogue and evaluation, `VERIFIED_TYPES.md`, and the timing notes in the workflow.
- **FR-013**: The library's behaviour and public interface MUST NOT change, and no dependency may be
  added.

### Key Entities

- **Mutant**: one injected defect, the properties it targets and the checks expected to fail on it.
- **Check**: a proof or an ordinary test that passes on the library and should fail on the mutant.
- **Outcome**: killed, survived, no verdict or error, valid for one state of the library.
- **Leg**: the part of the weekly campaign that runs one series of mutants.
- **Property record**: a catalogue entry, with its status and the mutants that support it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Leg 3 reports 0 survived, 0 without a verdict and 0 errors.
- **SC-002**: Leg 3 completes in under 60 minutes on the CI machine (about 3.5 hours today).
- **SC-003**: Every mutant leg passes in two consecutive weekly runs with no change to the code
  between them.
- **SC-004**: Each check added or reassigned passes on the unmodified library and fails on its
  mutant: 100% of them, shown in the evaluation.
- **SC-005**: A deliberately failed leg yields a downloadable set of logs that includes the failing
  mutant's.
- **SC-006**: No recorded outcome differs from that of the first weekly run after the change, except
  for mutants that CI skips.
- **SC-007**: The full quality gate passes, and the library's source is unchanged.

## Assumptions

- **Scope** is the mutant campaign: the failure in the supplied log, and the two problems found in
  the same job's history (`M-621` and the lost logs).
- **Out of scope, for a separate decision**: the weekly `slow` job also failed on 2026-12-28.
  - Three legs fail because a proof listed as timing out now succeeds:
    `p_iexp_02_symmetric__xnoninv_ynoninv`, `p_iexp_02_default` and `c_cell_tests__real`.
  - `values-regions` was cancelled at the six-hour job limit.
  - The workflow as a whole therefore stays red after this feature.
- **Out of scope**: proving P-IEXP-03, and `M-539`, which has no verdict in leg 5 for the same
  reason as `M-343` to `M-345` and can follow the same approach later.
- **Spec 015 is not on master.** It changes the same workflow, mutant table and value-type records.
  This feature starts from master, so whichever merges second must reconcile them.
- **CI evidence needs a push**, which the maintainer does. SC-001 to SC-003, SC-005, SC-006 and
  FR-007 stay open until then. Local runs give interim evidence.
- **Constitution**: verification records change together with `verify/` (Verification records). For
  the mutants, Principle III's tests are the checks themselves; the change to the campaign's own
  behaviour comes with a committed test.
