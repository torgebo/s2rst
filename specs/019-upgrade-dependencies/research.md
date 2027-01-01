# Research: Upgrade dependencies

Versions as of 2027-01-01, from `cargo update --dry-run --verbose`, `uv lock --upgrade --dry-run`
and GitHub's releases.

## R1. What is outdated

| Where | Direct dependency | From | To |
|---|---|---|---|
| `core` | `num-bigint` | 0.4 | 0.5 |
| `core` (dev) | `criterion` | 0.5 | 0.8 |
| `core` (dev) | `rand` | 0.8 | 0.10 |
| `core` (dev) | `rand_chacha` | 0.3 | 0.10 |
| `core` (dev) | `gungraun` | 0.20.0 | 0.20.2 |
| `verify/deductive` | `vstd`, `verus_builtin`, `verus_builtin_macros` | 2026-09 | 2026-12 |
| `verify/deductive` (dev) | `syn` | 2 | 3 |
| CI | `checkout`, `cache`, `upload-artifact` | v4 (v6) | v7, v6, v7 |
| CI | `setup-python`, `setup-node`, `download-artifact` | v6, v4, v7 | v7, v7, v8 |
| CI | `attest-build-provenance`, `setup-uv` | v3, v6/v7 | v4, v10.4.2 |

All other direct dependencies already accept their latest release; only lock files move.

## R2. `num-bigint` 0.5

- **Decision**: take it.
- **Rationale**: 0.5 breaks only the `rand` features, which are not used. MSRV 1.60. `BigInt` is a
  private field of `ExactFloat`, so no public signature changes. Its `serde` form is visible in a
  serialised `ExactFloat`; a test compares it with 0.4's.
- **Alternatives**: accepting `>=0.4, <0.6` would spare some users a second copy, but the lower half
  would be untested.

## R3. `rand` and `rand_chacha` 0.10

- **Decision**: take both. `gen_range` → `random_range`, `gen` → `random`, `gen_bool` →
  `random_bool`, `Rng` → `RngExt`; the `small_rng` feature is gone (always on). MSRV 1.85.
- **Rationale**: tests only. The same seed gives other numbers, so the randomised tests see new
  inputs. A test that then fails is a finding, and gets examined.

## R4. `criterion` 0.8

- **Decision**: take it; `black_box` comes from `std::hint`. MSRV 1.86, below ours.
- Wall-clock numbers recorded with 0.5 are not comparable: 0.8 randomises the stack layout.

## R5. `syn` 3

- **Decision**: try it. `tests/drift.rs` hashes token text from `quote`; the fingerprints in
  `mirrors.toml` must stay the same. If they do not, the library functions are shown to be unchanged
  before anything is recorded anew.

## R6. Verus

- **Decision**: 0.2026.12.27.fb52791 with Rust 1.100.1.
- **Rationale**: tried on 2027-01-01: 132 obligations verified, 0 errors, the same number per module as
  with 0.2026.09.20. `verify/` builds these crates with Kani's compiler (1.100.0-nightly,
  2026-08-21), which must still work; if it does not, all stay (FR-007).

## R7. Kani stays at 0.68.0

- **Decision**: not upgraded to 0.69.0.
- **Rationale**: about 900 recorded proof results, their time and memory budgets, and the tool defects in
  `KANI_ISSUES.md` were established with 0.68.0. The weekly tier alone runs for about 24 hours. It is a
  change of its own.

## R8. CI actions

- **Decision**: latest major everywhere. `setup-uv` has no moving major tags since v8, so it is pinned to
  `v10.4.2`. `maturin-action`, `rust-cache`, `install-action`, `wasm-pack-action` and
  `dtolnay/rust-toolchain` are at their latest major already.
- `download-artifact` v8 makes a wrong digest an error, which is wanted.
- They can only be run on GitHub, which needs a push: the maintainer's step.

## R9. Python

- **Decision**: `uv lock --upgrade`. For Python 3.9, older releases of `mypy`, `pytest` and
  `hypothesis` remain beside the new ones, because new ones no longer support it (FR-004).

## R10. Instruction counts

- **Decision**: `make bench-compare BASE=master`. `num-bigint` runs in the exact fallbacks of the
  predicates, so their counts may move. CI applies the same limits.
