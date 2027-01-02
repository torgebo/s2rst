# Feature Specification: Declare and test every supported Python version

**Feature Branch**: `tb/020-frm/1`

**Created**: 2027-01-02

**Status**: Implemented; T011 (the runs on GitHub) is open

**Input**: User description: "Declare and test every supported Python version: add Python 3.14 and 3.15 to
the declared versions of the Python package, and run the CI tests of the Python bindings on each version
from 3.9 to 3.15. The release keeps one stable-ABI wheel per platform (no extra wheels per Python
version); free-threaded builds are out of scope."

## User Scenarios & Testing *(mandatory)*

Today the package can be installed on Python 3.9 and every later version, but it lists only 3.9 to 3.13,
and its tests run on a single version that nothing in the project pins.

### User Story 1 - Every supported version is tested (Priority: P1)

A maintainer who changes the library or its bindings learns from CI, before merging, whether the Python
package still works on each supported version, and on which one it does not.

**Why this priority**: Without it, the declared versions are a promise that nobody checks.

**Independent Test**: Start the CI tests for a change; there is one result for each version from 3.9 to
3.15, and each names the version it ran on.

**Acceptance Scenarios**:

1. **Given** a change, **When** CI runs, **Then** the full Python suite runs on each of the seven versions.
2. **Given** a change that breaks one version only, **When** CI runs, **Then** the check of that version
   fails, and the others still run to the end.
3. **Given** a failure on one version, **When** a contributor wants to repeat it, **Then** the contributor
   guide tells them how to run the same suite on that version locally.

---

### User Story 2 - Users see that their version is supported (Priority: P2)

Someone on Python 3.14 or 3.15 looks at the package's page and sees their version listed.

**Why this priority**: Installing already works without it; the listing removes doubt. It is only
honest once the tests pass on those versions.

**Independent Test**: Read the versions in the metadata of a built package and compare them with the
versions CI tests.

**Acceptance Scenarios**:

1. **Given** a built package, **When** its metadata is read, **Then** it lists 3.9 to 3.15.
2. **Given** the list in the metadata and the list in CI, **When** they are compared, **Then** they are
   the same.

### Edge Cases

- A version's tests fail because of a defect in the bindings: the defect is fixed; the version is not
  left out.
- A development tool gives other findings on some versions, or has no release for one of them: the
  suite is adapted for that version with a recorded reason. The behaviour tests run on every version.
- The CI machine does not come with a version: it is fetched. A version that cannot be obtained fails
  its check and is never replaced by another version without notice.
- A version newer than 3.15 appears: installing stays possible as today, but it is neither listed nor
  tested until someone adds it to both lists.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: CI MUST run the Python suite on each of 3.9, 3.10, 3.11, 3.12, 3.13, 3.14 and 3.15, for
  every change that it tests today.
- **FR-002**: Each version MUST have a check of its own that names the version, and a failure on one MUST
  NOT stop the others.
- **FR-003**: The package metadata MUST list exactly the versions that CI tests.
- **FR-004**: The lowest supported version (3.9) MUST NOT change, and no upper limit may be added.
- **FR-005**: The release MUST still have one wheel per platform, for all supported versions.
- **FR-006**: CI and contributors MUST use the same command for the suite, and the contributor guide MUST
  say how to choose the version.
- **FR-007**: No test or check may be removed or weakened. One that cannot run on a version MUST be
  limited to the others with a recorded reason.
- **FR-008**: Comments and documents that describe the supported Python versions MUST be correct.
- **FR-009**: The changelog MUST tell users that 3.14 and 3.15 are now tested and listed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The suite passes on 7 of 7 versions, with the same behaviour tests on each.
- **SC-002**: The listed and the tested versions are the same seven.
- **SC-003**: The number of files in a release does not change.
- **SC-004**: A contributor can repeat the check of any one version with one command.

## Assumptions

- "Supported" means the standard CPython builds. Free-threaded builds (3.14t, 3.15t) and other
  implementations such as PyPy are out of scope: the one wheel per platform does not cover them.
- 3.9 and 3.10 no longer get upstream fixes but stay supported; dropping them is a separate decision.
- CI tests the versions on Linux x86-64 only, as today. Other platforms are built but not tested.
- The suite tests a build made from the sources for that version, as today, not the released wheel file.
- The change builds on spec 019, whose lock file already has development tools for 3.9 to 3.15.
- If branch protection on GitHub requires the check named `python`, the maintainer replaces it there,
  since the checks get new names. The runs on GitHub are also the maintainer's step.
