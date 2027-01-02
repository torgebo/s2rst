# Implementation Plan: Declare and test every supported Python version

**Branch**: `tb/020-frm/1` | **Date**: 2027-01-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/020-python-version-coverage/spec.md`

## Summary

The CI job `python` becomes one job per version, which sets `UV_PYTHON` and runs the same
`make -C python test` as before. The type-stub check tolerates unused allowlist entries on Python 3.9,
whose mypy is older. 3.14 and 3.15 are added to the package's classifiers, and outdated comments are
corrected. See [research.md](research.md).

## Technical Context

**Language/Version**: Python 3.9–3.15 (CPython); Rust stable for the extension

**Primary Dependencies**: PyO3 0.30 with `abi3-py39`, maturin, uv

**Storage**: N/A

**Testing**: `make -C python test` (ruff, mypy, stubtest, pytest)

**Target Platform**: tests on Linux x86-64; wheels as today

**Project Type**: library with Python bindings

**Performance Goals**: N/A; no library code changes

**Constraints**: one wheel per platform; Python floor stays 3.9; no check weakened

**Scale/Scope**: 2 workflows, 1 Makefile, package metadata, documents

## Constitution Check

| Principle | Verdict |
|---|---|
| I. Upstream parity, II. Robustness | Pass: no library code changes. |
| III. Test-backed | Pass: the same tests run on seven versions instead of one. |
| IV. Bindings | Pass: stubtest stays on every version; see research R2 for 3.9. |
| V. Performance | Pass: nothing that is benchmarked changes. |
| Constraints | Pass: no new dependency. |

Checked again after the design: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/020-python-version-coverage/
└── spec.md, plan.md, research.md, quickstart.md, tasks.md, checklists/
```

There is no `data-model.md` (no data) and no `contracts/` (no interface changes).

### Source Code (repository root)

```text
.github/workflows/test.yml   # one job per version
.github/workflows/CI.yml     # comments only
python/Makefile              # stubtest on 3.9
python/pyproject.toml        # classifiers
python/Cargo.toml            # comment only
CONTRIBUTING.md, CHANGELOG.md
```

**Structure Decision**: the existing layout.

## Complexity Tracking

No violations.
