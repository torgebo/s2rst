# Feature Specification: Upgrade dependencies

**Feature Branch**: `tb/019-frm/1`

**Created**: 2027-01-01

**Status**: Complete; the workflows pass on GitHub. The job `Release` in `CI.yml` runs for tags and manual starts only, so its new actions are first used then

**Input**: User description: "Upgrade dependencies to latest version where possible"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The library builds on current dependencies (Priority: P1)

A user of the library, in any of its three languages, gets a version that works with the latest
releases of what it depends on. They get fixes made upstream, and no second, older copy of a
package their own project already uses in its latest version. Their own code and results do not change.

**Why this priority**: These are the only dependencies that reach users.

**Independent Test**: List the outdated dependencies of the published packages; run the whole test
suite, which includes the reference results from C++ and Go.

**Acceptance Scenarios**:

1. **Given** the published packages, **When** outdated dependencies are listed, **Then** each one is at
   its latest release or has a recorded reason.
2. **Given** the upgraded library, **When** the reference tests run, **Then** every result is the same
   as before.
3. **Given** the oldest supported compiler, **When** the library is built with it, **Then** it builds.

---

### User Story 2 - Contributors work with current tools (Priority: P2)

A contributor who runs the tests, benchmarks, linters or fuzzers, locally or in CI, uses current
releases of the packages and CI actions behind them.

**Why this priority**: It reaches no user, but old test packages and actions stop being supported and
then block other work.

**Independent Test**: List the outdated development packages and CI actions; run the local gate, build
every benchmark and fuzz target.

**Acceptance Scenarios**:

1. **Given** the development packages of every workspace, **When** outdated ones are listed, **Then**
   each is at its latest release or has a recorded reason.
2. **Given** the upgraded packages, **When** the gate runs, **Then** it passes with no test removed or
   weakened.
3. **Given** the CI workflows, **When** their actions are compared with the latest releases, **Then**
   each uses the latest major version or has a recorded reason.

---

### User Story 3 - The deductive proofs follow their verifier (Priority: P3)

A maintainer checks the deductive proofs with the current release of the verifier and its packages.

**Why this priority**: The packages are pinned to one release of an external tool, so they can only
move together with it, and only if every proof still holds.

**Independent Test**: Run the deductive proofs, and their mutants, with the new release.

**Acceptance Scenarios**:

1. **Given** the new release, **When** the deductive proofs run, **Then** as many obligations are
   verified as before, and every mutant is still rejected.
2. **Given** that a proof, or a build that uses these packages, fails with the new release, **When** it
   cannot be solved without weakening a proof, **Then** the old release stays and the reason is recorded.

### Edge Cases

- The latest release needs a newer compiler than the oldest supported one: take the newest release that
  does not.
- A dependency is fixed by another dependency: it stays, and the other one is named as the reason.
- A new release of a random-number package gives other numbers for the same seed: a test that then
  fails is examined; it may have found a real defect. Its assertion is not loosened to make it pass.
- A new linter release reports new findings: they are fixed, or configured with a reason.
- A new dependency has a licence or advisory that the audit rejects: it is not taken.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every direct dependency of every maintained workspace MUST be at its latest release, unless
  a reason is recorded.
- **FR-002**: Every indirect dependency MUST be at the latest release its dependents allow.
- **FR-003**: The library's results and public interface MUST NOT change.
- **FR-004**: The oldest supported compiler (1.88) and Python version (3.9) MUST NOT change.
- **FR-005**: No test, lint, proof or audit may be removed or weakened.
- **FR-006**: Every CI action MUST use its latest major version, unless a reason is recorded.
- **FR-007**: The deductive verifier and its packages MUST move together or not at all.
- **FR-008**: Instruction counts MUST be compared with those before the upgrade, and an increase above
  the project's limits MUST be explained.
- **FR-009**: The dependencies that stay behind MUST be listed with version, latest version and reason.
- **FR-010**: Users MUST be told in the changelog what changes for them.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: No direct dependency is outdated without a recorded reason.
- **SC-002**: The full gate passes, with at least as many tests as before.
- **SC-003**: All reference results are unchanged.
- **SC-004**: No benchmark gets more than 3 % and more than 10 instructions dearer without an
  explanation.
- **SC-005**: The dependency audit reports no error.

## Assumptions

- "Dependencies" means what the manifests, lock files and CI workflows name. The bounded model checker
  (Kani) is an external tool, not a dependency: all recorded proof results and known issues hold for its
  pinned release, and repeating them takes days. It stays, and is listed under FR-009.
- Lock files of finished experiments below `specs/` are records and stay as they are.
- The reference-result generators are not upgraded: they are built against local checkouts of upstream.
- The release itself, and the runs on GitHub, are the maintainer's steps.
