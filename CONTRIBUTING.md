# Contributing to s2rst

Thanks for your interest in s2rst, a Rust port of
[Google's S2 Geometry library](https://s2geometry.io/) with optional Python
(PyO3) and WebAssembly bindings.

The software is **beta and not intended for production** (see the
[README](README.md)), so the bar for changes is correctness and parity with
upstream S2, kept honest by the test suite.

This is a small project. Before starting non-trivial work, please open an issue
to discuss it so we don't duplicate effort or diverge on approach.

## Workspace layout

| Path      | Crate          | Description                                      |
|-----------|----------------|--------------------------------------------------|
| `core/`   | `s2rst`        | The Rust core library (the published crate).     |
| `python/` | `s2rst-python` | Python bindings, exposed as the `s2rst` module.  |
| `wasm/`   | `s2rst-wasm`   | WebAssembly bindings.                            |

## Building and testing

Targets are driven from the [`Makefile`](Makefile); run `make help` to list them.

The verification gate for the **whole workspace** is:

```
make test
```

It runs, in order: `cargo check` (all features), `cargo fmt --check`,
`cargo clippy` (warnings as errors), the core Rust tests, the API docs build
(warnings as errors), the Python suite, the wasm suite, and `cargo-deny`.
**`make test` must pass before a pull request is ready for review.**

Useful narrower targets while iterating:

| Target              | What it does                                              |
|---------------------|----------------------------------------------------------|
| `make check`        | Type-check the workspace (all features).                 |
| `make fmt-check`    | `cargo fmt --check` (formatting only).                   |
| `make clippy`       | Lint the workspace, warnings as errors.                  |
| `make test-core`    | Run the core (`s2rst`) Rust test suite.                  |
| `make doc`          | Build the `s2rst` API docs, warnings as errors.          |
| `make deny`         | Audit dependencies with `cargo-deny`.                    |
| `make -C python test` | The full Python suite (see below).                     |
| `make -C wasm test` | The wasm-bindgen tests in Node (`wasm-pack test --node`).|
| `make bench-compare` | Compare instruction counts with `master` (see below).   |

The Python and wasm targets need extra tooling
([`uv`](https://docs.astral.sh/uv/) / [maturin](https://www.maturin.rs/) for
Python; [`wasm-pack`](https://rustwasm.github.io/wasm-pack/) and a Node runtime
for wasm). If you only touch the core crate, `make test-core` plus
`make fmt-check`, `make clippy`, and `make doc` cover most of it — but the full
`make test` is what gates a PR.

The benchmark targets (`bench-iai`, `bench-wall`, `pgo`, …) are for performance
work and are **not** part of `make test`. You don't need to run them for a normal
change: CI checks the instruction counts for you.

### Instruction counts

The CI check `instruction counts` runs the benchmarks of `core/benches/` on your
change and on the version it is based on. It fails if a benchmark takes more than
3 % **and** more than 10 instructions more than before, or if one does not run.
The report is on the check's summary page. It runs only for changes that can
affect the counts.

To get the same verdict locally, uncommitted edits included:

```sh
make bench-compare                                        # all benchmarks, against origin/master
make bench-compare BASE=v0.6.0 FILES="region_coverer cap" # two files, against another version
```

This needs Valgrind and Python 3.10 or later. All files take several minutes; name
the ones you are interested in with `FILES`.

**If an increase is intended**, for example because giving upstream's answer takes
more work, say so in a commit message of the change. The failed check prints the
line to copy; replace `<reason>` with yours:

```text
Bench-Accept: latlng_rect_bounder::add_latlng_as_latlng_1000 upstream's square root, 6 instructions more per point
```

The line can name one benchmark, a function with all its inputs
(`file::function`) or a whole benchmark file, and has to be on one line. **Keep it
when commits are squashed**: the check on `master` looks for it again. An empty
commit that only has the line works too (`git commit --allow-empty`).

Counts also contain the copying of lists that grow, and whether a list has to be
copied depends on where it lies in memory. A change in what is allocated can
therefore move a benchmark with large lists by a few percent, up or down, without
any change in the library's own work. If that is all it is, accept it with that
reason.

## Tests

Add tests for new behaviour and for any bug you fix.

### Rust: separate `<module>_tests.rs` files

New Rust unit tests for a module go in a **separate sibling file** named
`<module>_tests.rs`, wired from the source file with a `#[path = ...]`
declaration — not appended to an inline `#[cfg(test)] mod tests`:

```rust
#[cfg(test)]
#[path = "foo_tests.rs"]
mod foo_tests;
```

Because the test module is still a child of the module under test, `use super::*`
(and `use super::Item`) reaches `pub(crate)` and private items. Leave any
pre-existing inline tests where they are.

Integration-style tests live under `core/tests/` (e.g.
`core/tests/property_tests.rs`); property-based tests use `quickcheck`.

### Python and wasm

Python tests run under `pytest` (`python/tests/`); wasm tests are
`wasm-bindgen` tests run in Node via `wasm-pack`.

CI runs the Python suite on every supported version, 3.9 to 3.15. To repeat one of these
checks, name the version; `uv` fetches it if needed (a version your `uv` does not know needs
`uv self update` first):

```
UV_PYTHON=3.14 make -C python test
```

### Formal verification

`verify/` holds Kani proofs of `CellId`, `CellUnion`, the binary decoding layer and the value
types `Cell`, `s1::Interval`, `r1::Interval`, `s2::Rect`, `r2::Rect`, `s2::Point`,
`s1::ChordAngle` and `s1::Angle`, and `verify/deductive/` Verus proofs of the decoding layer's
variable-length codecs (see
[`verify/README.md`](verify/README.md); what they guarantee, by kind, is in
[`verify/PROPERTIES_BY_KIND.md`](verify/PROPERTIES_BY_KIND.md)). They need their own toolchains and are not part of
`make test`; CI runs them when the verified code changes. Before changing a decoder or an
encoder in `core/src/s2/`, run `make verify-decoding` (Kani 0.68.0) and, for the
variable-length codecs, `make verify-deductive` (Verus 0.2026.12.27.fb52791). A change to a
function that `verify/deductive/mirrors.toml` lists fails the drift guard until its restated
copy in `verify/deductive/src/` has been reviewed against it (and updated and re-proved if
the behaviour changed); then record the new fingerprint with `make verify-deductive-bless`.
Before changing `core/src/s2/cell.rs`, `core/src/s2/region.rs`, `core/src/s1/interval.rs`,
`core/src/r1/interval.rs`, `core/src/s2/rect.rs`, `core/src/s2/latlng.rs`,
`core/src/r2/rect.rs`, `core/src/s2/point.rs`, `core/src/r3/vector.rs`, the scaling in
`core/src/s2/edge_crossings.rs`, `core/src/s1/chord_angle.rs` or `core/src/s1/angle.rs`, run
`make verify-values`; `s1::Interval::length` deviates
from upstream at exactly one interval, and its proof (P-IMEA-01) fails if a change widens
that.

A change under `verify/` updates its records in the same change: the suite's `INVENTORY.md`
and `PROPERTIES.md`, `verify/PROPERTIES_BY_KIND.md` and the rendered `.html` copies, and
[`VERIFIED_TYPES.md`](VERIFIED_TYPES.md).

## Code style and lints

- **Rust formatting:** `cargo fmt`. CI checks it with `make fmt-check`.
- **Rust lints:** clippy is configured in pedantic mode in
  [`core/Cargo.toml`](core/Cargo.toml) (`[lints.clippy]`, plus a strict
  `[lints.rust]` set including `unsafe_code = "forbid"`). `make clippy` treats
  **all warnings as errors**, so a change must not introduce new warnings. If a
  lint genuinely doesn't fit, prefer adjusting the shared config over scattering
  `#[allow]`s — and note that `allow_attributes_without_reason` is on, so any
  `#[allow]` needs a `reason = "…"`.
- **Allocation:** when a collection's final size is known up front from trusted
  data, allocate it once at that size (`Vec::with_capacity`, a fixed-size array)
  instead of letting it grow. Never reserve from a size read from untrusted input,
  such as a decoded count: those collections grow on demand (see the
  [constitution](.specify/memory/constitution.md), Technical Constraints).
- **Docs:** public items are documented (`missing_docs` is a warning and
  `make doc` denies warnings).
- **Bounded parameters:** a parameter restricted to a range or a small set takes
  a bounded type (`Level`, `Face`, `LevelMod`, `CellVertex`, or a new one beside
  them in `s2::bounded`), never a raw integer. Conversions from raw integers are
  `TryFrom` returning `OutOfRange`, never `From`, and a parameter of a bounded
  type is plain `T`, not `impl Into<T>`. The bindings convert each kind in one
  place (`python/src/bounded.rs`, `wasm/src/bounded.rs`). See
  [`BOUNDED_TYPES.md`](BOUNDED_TYPES.md) for the reasons and the measurements.
- **Python:** [`ruff`](https://docs.astral.sh/ruff/) for lint and format
  (`ruff check` / `ruff format --check`).
- **Python stub:** the package ships type stubs
  (`python/python/s2rst/_core.pyi` + `py.typed`). They are checked with `mypy`
  and `mypy.stubtest` (`make -C python typecheck`). If you change the bindings'
  public API, **update the stub to match** — stubtest will fail otherwise.

## License and SPDX headers

s2rst is licensed under the [Apache License, Version 2.0](LICENSE), the same
license as upstream S2. By contributing you agree your contribution is licensed
under those terms.

Every source file carries an SPDX header. Match the surrounding files:

- **Ported / derivative source files** (most of `core/src/`) carry
  `SPDX-License-Identifier: Apache-2.0`, an `SPDX-FileCopyrightText` line, and a
  short note that the file is part of a Rust port of Google's S2 (a derivative
  work of the upstream Apache-2.0 implementations). See
  [`core/src/lib.rs`](core/src/lib.rs) for the exact style.
- **Original test files** (`<module>_tests.rs`, files under `core/tests/`) carry
  only the two-line header

  ```rust
  // SPDX-License-Identifier: Apache-2.0
  // SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>
  ```

  plus a one-line note that they were written for this crate and not ported from
  upstream S2. Do **not** add the Google/derivative-work attribution lines to
  original test files.

## Pull requests

Before opening a PR:

1. `make test` passes (or the relevant per-crate target if you only touched one
   crate — but the full suite is the gate).
2. Tests are added or updated for the change.
3. Docs and the Python stub are updated if the public API changed.
4. No new clippy warnings.

The [pull request template](.github/PULL_REQUEST_TEMPLATE.md) restates this as a
checklist. Keep PRs focused and the description clear about what changed and why.
