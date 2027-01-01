# Implementation Plan: Upgrade dependencies

**Branch**: `tb/019-frm/1` | **Date**: 2027-01-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/019-upgrade-dependencies/spec.md`

## Summary

Raise the version requirements that exclude the latest releases, adapt the code that uses changed
interfaces (nearly all of it tests), then update every maintained lock file and the CI actions. Each
step is checked against results recorded before the upgrade. See [research.md](research.md).

## Technical Context

**Language/Version**: Rust stable (1.101), MSRV 1.88, edition 2024; Python ≥ 3.9

**Primary Dependencies**: `num-bigint`, `num-traits`; optional `serde`, `geo-types`; PyO3; wasm-bindgen

**Storage**: N/A

**Testing**: `make test`; `make bench-compare`; `make verify-deductive`; part of the Kani suite

**Target Platform**: Linux, macOS, Windows, WebAssembly

**Project Type**: library with Python and WebAssembly bindings

**Performance Goals**: no benchmark more than 3 % and 10 instructions dearer without a reason

**Constraints**: same results, same public interface, same MSRV and Python floor

**Scale/Scope**: 4 Cargo workspaces, 1 Python project, 6 workflows

## Constitution Check

| Principle | Verdict |
|---|---|
| I. Upstream parity | Pass: no algorithm changes; the C++ and Go reference tests decide. |
| II. Robustness | Pass: the exact fallback stays; only its integer package moves. No `unsafe`. |
| III. Test-backed | Pass: no test is removed; the serialised form of `ExactFloat` gets a test. |
| IV. Bindings | Pass: untouched apart from lock files. |
| V. Performance | Pass: `make bench-compare` against `master`. |
| Constraints | Pass: no new runtime dependency; MSRV kept; `cargo-deny` runs in the gate. |
| Verification records | `verify/` records that name the Verus release are updated; history is not. |

Checked again after the design: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/019-upgrade-dependencies/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md, tasks.md
└── result.md            # measurements, and the held-back dependencies (FR-009)
```

There is no `contracts/`: no interface changes.

### Source Code (repository root)

```text
core/Cargo.toml, core/src/**, core/tests/**, core/benches/wall/**   # requirements; rand, criterion
Cargo.lock, fuzz/Cargo.lock, verify/Cargo.lock, verify/deductive/{Cargo.toml,Cargo.lock}
python/uv.lock
Makefile, verify/deductive/{run-verus.sh,README.md}, CONTRIBUTING.md # the Verus release
.github/workflows/*.yml
CHANGELOG.md
```

**Structure Decision**: the existing layout; no new source folders.

## Complexity Tracking

No violations.
