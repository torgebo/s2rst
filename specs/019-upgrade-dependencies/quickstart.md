# Quickstart: check the upgrade

From the repository root. `VERUS` is the binary of the release that the `Makefile` names.

| Check | Command | Expected |
|---|---|---|
| Nothing outdated | `cargo update --dry-run --verbose` (also with `--manifest-path` of `fuzz`, `verify`, `verify/deductive`) | only the "Unchanged" lines listed in `result.md` |
| Python | `cd python && uv lock --upgrade --dry-run` | no change |
| Gate | `make test` | passes |
| Oldest compiler | `cargo +1.88 check -p s2rst --all-features` | passes |
| Benchmarks build | `cargo bench -p s2rst --no-run` | passes |
| Instruction counts | `make bench-compare BASE=master` | no unexplained increase |
| Fuzz targets | `cargo +nightly fuzz build` | passes |
| Deductive proofs | `make verify-deductive VERUS=…`, and with `MUTANTS=1` | 132 verified, 0 errors; 10 killed |
| Kani still builds | `make verify-decoding P=links` | passes |
