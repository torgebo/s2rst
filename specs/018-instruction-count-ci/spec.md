# Feature Specification: Instruction counts checked in CI

**Feature Branch**: `tb/018-frm/1`, from `master`

**Created**: 2027-01-01

**Status**: Implemented; the first runs on GitHub passed; all criteria are met, except that the jobs of other checks wait longer for a machine (SC-005, research R5)

**Input**: User description: "Add the instruction count performance jobs to CI"

## Why

The project has 47 files of instruction-count benchmarks (384 benchmarks) and its constitution calls
them "the deterministic regression gate" (Principle V). Nothing runs them: no CI job does, and the
local command that claims to run the full suite runs 3 of the 47 files. A change that makes the library
slower is noticed only if somebody thinks of measuring the right thing.

That has happened. Until 0.6.0, covering a loop of 100,000 vertices took 353 million instructions
instead of 71,529, because each step went through every vertex. A user's question brought it up, not a
check (spec 017). None of the 3 files in the local command would have shown it.

### Measured before writing this (2027-01-01)

| Question | Result |
|----------|--------|
| Do counts repeat exactly when nothing changed? | Not all. Of all 384, 54 differ between two runs, by up to 0.24 %; in an earlier sample of 37, run three times, by up to 0.59 %. The largest differences are in benchmarks that use hash tables, which are seeded at random |
| How far do counts move for reasons other than the work done? | In spec 017, which touched much of the library, 4 of 383 benchmarks rose by more than 1 %, and none by 2 % or more (largest: 1.75 %) |
| How small are the smallest benchmarks? | 31 of 383 take under 100 instructions, the smallest 8. One more instruction there is over 10 % |
| How long does a run take? | 41 of the 47 files, on two versions at once, building included: 8 minutes on an 8-thread computer, 42 minutes of processor time |

## Clarifications

### Session 2027-01-01

- Q: How is an intended increase over the limit accepted? → A: With a line in a commit message that names
  the benchmark and gives the reason. The check then passes, and the reason stays in the history.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A change that makes the library slower is caught before it is merged (Priority: P1)

A contributor opens a pull request. Besides the tests, a check compares the instruction counts of every
benchmark with those of the version the change is based on. If one rose by more than the limit, the
check fails and names it.

**Why this priority**: this is the feature. The other stories make it pleasant to live with.

**Independent Test**: open a pull request that puts back the covering code from before spec 017. The
check fails and names the covering benchmarks. Open one that changes only a comment in the library. The
check passes.

**Acceptance Scenarios**:

1. **Given** a pull request that makes one benchmark cost more than the limit allows, **When** the check
   runs, **Then** it fails, and names that benchmark with both counts and the change in percent.
2. **Given** a pull request that leaves the library's work as it was, **When** the check runs, **Then**
   it passes, although some counts differ slightly from run to run.
3. **Given** a pull request that makes benchmarks cheaper, **When** the check runs, **Then** it passes
   and lists the improvements.
4. **Given** a pull request that only changes documents, **When** CI runs, **Then** no time is spent on
   counting.

---

### User Story 2 - An increase that is intended can be accepted, on the record (Priority: P2)

Some changes should cost more: in this project, giving upstream's answer comes before speed (Principle
I). Spec 017's square root added about six instructions per point for that reason. The maintainer needs
a way to say "this is intended, because …" and go on. They say it in a commit message of the change, so the
reason stays in the history, next to the code it explains.

**Why this priority**: without it, the check either gets in the way of correct changes or teaches people
to ignore a failure. Increases over the limit are rare, so the check is useful before this exists.

**Independent Test**: take a change that fails the check, accept the increase with a reason, and see
what the check, and later the run on `master`, say.

**Acceptance Scenarios**:

1. **Given** a change whose increase is over the limit and intended, **When** the maintainer accepts it
   with a reason, **Then** the change can be merged, and the reason can be found later from the change
   itself.
2. **Given** that change is merged with the line still in a commit message, **When** the check runs on
   `master`, **Then** it passes there too.
3. **Given** an accepted increase in one benchmark, **When** another benchmark in the same change also
   rises over the limit, **Then** that one is still reported as not accepted.

---

### User Story 3 - The same comparison can be made locally (Priority: P2)

A contributor whose check failed wants to find the cause, and to see whether a fix helps, without
pushing for every attempt. One command on their own computer compares their work with a version they
name and gives the same verdict as CI.

**Why this priority**: CI and local results must not drift (the constitution's rule for the gate), and a
failure that cannot be reproduced is hard to fix.

**Independent Test**: run the command on the two versions from story 1's failing pull request, and
compare the benchmarks it names with those CI named.

**Acceptance Scenarios**:

1. **Given** a change that fails in CI, **When** the contributor runs the local command against the same
   base, **Then** it fails and names the same benchmarks.
2. **Given** a single benchmark file of interest, **When** the contributor names it, **Then** only that
   file is run.

---

### User Story 4 - The cost of every merged version is on record (Priority: P3)

The maintainer wants to know when a cost changed: several small increases, each under the limit, can add
up. Each version that reaches `master` leaves its counts behind.

**Why this priority**: it covers the one thing a limit per change cannot see, but it matters over months,
not on the first day.

**Independent Test**: after two merges, get the counts of both versions without running anything, and
compare them.

**Acceptance Scenarios**:

1. **Given** a change merged to `master`, **When** its run has finished, **Then** the counts of all
   benchmarks for that version can be downloaded.

### Edge Cases

- **A benchmark is new, renamed or removed**: there is nothing to compare it with. It is listed as new or
  removed, and does not fail the check.
- **The benchmark's own code changed**: its counts may differ because it measures something else. Each
  version is measured with its own benchmarks; the report marks those whose file changed.
- **The line is lost when commits are squashed**: the check on `master` fails, since nothing there says that
  the increase was intended. `CONTRIBUTING.md` says to keep the line.
- **The line names a benchmark that is not over the limit**: for example, because a later commit fixed it.
  The report mentions it, and the check does not fail for it.
- **A benchmark crashes, or gives no count**: the check fails and says which. A benchmark that silently
  went missing must never look like a pass.
- **The base version does not build or cannot be measured**: the check fails with that reason. It does not
  pass for want of something to compare with.
- **A new compiler version is released**: counts change without a change in the library. Both versions are
  measured in the same run with the same compiler, so this does not show up as an increase.
- **Very small benchmarks**: one instruction more on a benchmark of 8 is 12.5 %. The limit therefore also
  asks for a minimum number of instructions (FR-004).
- **A pull request from a fork**: it has no access to secrets and cannot write to the repository. The
  check and its report work all the same.
- **Several commits are pushed in quick succession**: only the newest version of a pull request needs a
  result. On `master`, every pushed version gets one.

## Requirements *(mandatory)*

### Functional Requirements

**The comparison**

- **FR-001**: CI MUST measure the instruction counts of every instruction-count benchmark in the project,
  not a selection. A benchmark file added later MUST be included without editing a second list.
- **FR-002**: The comparison MUST be between the change and the version it is based on, both measured in
  the same run, on the same kind of machine and with the same compiler. Recorded counts from another
  machine or day MUST NOT decide the verdict.
- **FR-003**: The comparison MUST run for every pull request and every push to `master` that touches
  something the counts depend on: the library, the benchmarks, their dependencies, the compiler settings,
  or the check itself. It MUST be possible to start it by hand.
- **FR-004**: An increase is over the limit if it is **more than 3 % and more than 10 instructions**. Both
  numbers MUST be defined in one place.
- **FR-005**: Increases and decreases of more than 1 % that are not over the limit MUST be listed in the
  report without failing the check.
- **FR-006**: The check MUST fail if a benchmark of either version fails to build, fails to run or gives no
  count, and MUST name it. The report MUST state how many benchmarks were compared.

**The verdict**

- **FR-007**: The check MUST fail if any benchmark is over the limit and the increase was not accepted.
- **FR-008**: An intended increase MUST be accepted by a line in the message of a commit that belongs to the
  change. The line names a benchmark, or a whole benchmark file, and gives the reason. There MUST be no way
  to accept everything at once. A line without a reason, or with a name that no benchmark has, MUST fail the
  check and say what is wrong with it.
- **FR-008a**: An accepted increase MUST NOT fail the check, on the pull request or on `master` after the
  merge. The report MUST still list it, with both counts, the change in percent and the reason.
- **FR-008b**: The failure message MUST show the line to add, ready to copy, with only the reason left to
  fill in.
- **FR-009**: The report MUST be readable from the check's own page, without downloading anything and
  without searching a log. For each benchmark listed it MUST give the name, both counts and the change in
  percent, the largest increase first.

**Local use and records**

- **FR-010**: CI MUST call the same command that a contributor runs locally. That command MUST take the
  version to compare with, and optionally the benchmark files to run.
- **FR-011**: The existing local command for the instruction counts MUST run all the benchmarks, as its
  description already says, or its description MUST say what it does run.
- **FR-012**: The counts of each measured version MUST be kept with the run for at least 90 days.

**Limits on the check itself**

- **FR-013**: The check MUST NOT need secrets or permission to write to the repository.
- **FR-014**: The check MUST be separate from the tests, so that neither waits for the other. The
  benchmarks MUST NOT become part of the local gate (`make test`).
- **FR-015**: The project's rules MUST agree with the new check. Principle V says that benchmarks "MUST NOT
  be run as part of an ordinary change": that MUST be reworded to say that contributors need not run them,
  since CI does. Its "deterministic" MUST say how far counts vary. `CONTRIBUTING.md` MUST describe the
  check, how to run it locally and how to accept an increase.

### Key Entities

- **Count**: the number of instructions one benchmark takes in one version. Identified by benchmark file,
  benchmark and input.
- **Comparison**: the counts of two versions, a change and its base, with the verdict per benchmark:
  unchanged, listed, over the limit, accepted, new, removed or failed.
- **Accepted increase**: a line in a commit message, with the benchmark or benchmark file it applies to and
  the reason. It applies to the change that the commit belongs to, not to later ones.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Putting back the covering code from before spec 017 makes the check fail, and the covering
  benchmarks are among those it names.
- **SC-002**: Ten comparisons of a version with itself give ten passes.
- **SC-003**: The check passes for the changes of spec 017, whose largest increase was 1.75 %.
- **SC-004**: All benchmarks (384 today) are compared, and the report says so. A benchmark made to crash on purpose
  fails the check.
- **SC-005**: The result of a pull request is there within 15 minutes of pushing, and the existing checks
  take no longer than before.
- **SC-006**: The local command and CI name the same benchmarks as over the limit for the change of SC-001.
- **SC-007**: From the check's page, a reader finds which benchmark got dearer, and by how much, in under
  one minute.
- **SC-008**: Adding the line that the failed check shows, with a reason, to a commit of the change of SC-001
  makes the check pass for the benchmark it names, and for no other.

## Assumptions

- **All benchmarks, not the three of the local command.** The case that prompted this is in a file outside
  those three.
- **The limit of 3 %** is almost four times the largest difference seen between identical versions (0.77 %, in
  twelve comparisons of all benchmarks), and above the largest increase of spec 017 (1.75 %). The first
  figure comes from one computer. The first run on CI's own machines confirmed it: 0.32 % at most in five runs.
- **The minimum of 10 instructions** lets a benchmark of 8 instructions grow to 18 without failing. Such a
  change is still listed (FR-005).
- **CI time costs nothing but waiting**: the repository is public. The 15 minutes of SC-005 are an estimate:
  CI's machines are smaller than the one measured here, but the work can be split between several.
- **`master` has no required checks today.** A failed check is therefore a clear signal and not a lock.
  Making it required is a repository setting, and the maintainer's decision.

### Out of scope

- Benchmarks that measure time. Results on shared machines vary too much to judge a change.
- Recording new reference measurements under `core/benches/baselines/`, which stays a local step.
- Charts of cost over time, and comparison with the C++ library.
- The Python and WebAssembly packages, which have no instruction-count benchmarks.
- Making any benchmark faster.
