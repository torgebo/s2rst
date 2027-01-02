# Research: Declare and test every supported Python version

Measured on 2027-01-02 in a separate copy, with uv 0.14.0 and CPython 3.9.25, 3.10.22, 3.11.18, 3.12.16,
3.13.18, 3.14.11 and 3.15.3.

## R1: How CI selects the version

**Decision**: a matrix over the versions that sets `UV_PYTHON` for the job.

**Rationale**: every `uv` command in `python/Makefile` obeys it, so the command stays the same in CI and
locally. uv fetches a version that the machine does not have, and fails if it cannot.

**Alternatives considered**: `actions/setup-python` (a second tool that selects Pythons, and uv could still
pick another one); a loop in one job (one result for all versions); nox or tox (a new dependency).

## R2: What fails today

| Step | 3.9 | 3.10–3.15 |
|---|---|---|
| ruff check, ruff format, mypy | pass | pass |
| stubtest | 61 × "unused allowlist entry" | pass |
| pytest | 1,174 pass | 1,174 pass |

mypy 1.19.1 is the last release for Python 3.9; the other versions use 2.5.0, which reports more kinds of
difference. All 61 messages are about entries 1.19.1 does not need; none is about the stub.

**Decision**: `--ignore-unused-allowlist` on 3.9 only, chosen in the Makefile.

**Rationale**: a real difference still fails on 3.9, and an entry that nobody needs still fails on the six
other versions.

**Alternatives considered**: the flag on every version (outdated entries would stay unnoticed); a second
allowlist (two lists to maintain); no stubtest on 3.9 (weaker).

## R3: Does one wheel serve every version?

**Decision**: the release stays as it is.

**Rationale**: the extension built with each of the seven versions is the same file, byte for byte. The
quickstart also installs one wheel on all seven.

**Alternatives considered**: a wheel per version (seven times the files, for the same content);
free-threaded wheels (out of scope).

## R4: Keeping the two lists equal

**Decision**: a comment at each list names the other.

**Rationale**: they change about once a year. A check would be more to maintain than the two lists.

## Result after the change

- `make -C python test` passes on all seven versions, with 1,174 tests on each.
- One wheel, `s2rst-0.6.0-cp39-abi3-linux_x86_64.whl`, lists the seven versions. Installed on each of
  them, it passes the same 1,174 tests.
- A function that exists only in the stub still fails stubtest on 3.9; an unused allowlist entry still
  fails on 3.14.
- All steps of `make test` pass.
