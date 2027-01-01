# Result: Upgrade dependencies

Measured on 2027-01-01, Linux, Rust 1.101.0.

## Before and after

| Check | Before | After |
|---|---|---|
| Core tests | 3,990 passed, 17 ignored | 3,991 passed (one new), 17 ignored |
| Python tests | 1,174 passed | 1,174 passed |
| WebAssembly tests | 308 passed | 308 passed |
| `verify/deductive` tests | 7 passed | 7 passed; fingerprints unchanged |
| Verus obligations | 132 verified, 0 errors | 132 verified, 0 errors; 10 of 10 mutants killed |
| Lock files, format, clippy, docs, `cargo-deny` | – | pass |
| `cargo +1.88 check` | – | passes |
| Fuzz targets, all benchmarks | – | build |
| `make verify-decoding P=links` (Kani 0.68.0) | – | 43 of 43 harnesses |
| `make bench-compare BASE=master` | – | 384 benchmarks, none over the limit |

Not run here: the other Kani proofs, and the workflows with the new actions. CI runs both, since
`core/Cargo.toml` changed.

## Held back (FR-009)

| Dependency | Where | In use | Latest | Reason |
|---|---|---|---|---|
| `minicov` | `wasm`, indirect | 0.3.8 | 0.3.9 | `wasm-bindgen-test` requires 0.3.8 exactly |
| `syn` 2 | indirect | 2.0.119 | 3.0.15 | packages that have not moved to 3; beside it, not instead |
| `mypy`, `pytest`, `hypothesis` and what they need | `python`, for Python 3.9 only | older releases | – | the new ones do not support 3.9; newer Python versions get the latest |
| Kani | `Makefile`, CI | 0.68.0 | 0.69.0 | all recorded proofs and known issues hold for 0.68.0 (research R7) |
| Dependencies below `specs/*/probe`, `tools/refgen*` | records, generators | – | – | not maintained workspaces (spec, Assumptions) |

## What needed a decision

- **`rand` 0.10** gives other numbers for the same seed. Every randomised test passes on its new inputs;
  no assertion was touched. A bare `usize` can no longer be drawn, so one draw became a range.
- **ruff 0.17** enables many more rules by default: 1,903 findings, nearly all about the style of the stub.
  The rules that applied until now are written out in `python/pyproject.toml`, so nothing is checked less
  than before. The findings that could have been defects (`B023`, `PLR0124`, `RUF059`, `SIM201`) were
  read: none is. Its formatter now covers `python/README.md` too.
- **mypy 2.5**'s `stubtest` reports 16 reflected operators (`Angle.__radd__`, …) missing from the stub.
  CPython adds them to every class with the operator itself. Called, all 16 return `NotImplemented`, so they
  are listed by name in `python/stubtest-allowlist.txt`.
- **Node** in CI goes from 20, which is no longer supported, to 24.
- **`setup-uv`** has no moving major tags any more, so it is pinned to `v10.4.2`.
