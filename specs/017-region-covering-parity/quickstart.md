# Quickstart: Validating the Change

From the workspace root. Formats are in [contracts/](contracts/), numbers in
[research.md](research.md).

## 1. The reference results

```sh
cargo test -p s2rst --test cpp_covering_diff
```

Expected: every section passes with no deviation. No C++ is needed.

## 2. The laws

```sh
cargo test -p s2rst --test trait_property_tests region_
cargo test -p s2rst --lib region_coverer
cargo test -p s2rst --lib shape_util
```

Expected: all 12 types in the `Region` laws, the two new laws, and crossings equal to a search of all
pairs.

## 3. K10 and K2

```sh
cargo test -p s2rst --test cpp_cap_diff
```

Expected: passes with K10's exception removed (0 of 836). For K2, the survey on `tb/015-frm/1`
(`specs/015-exact-rect-cell-test/probe/README.md`), with its Rust program pointed at this branch:
`CL vs C++ CV` shows 0 of 3,000.

## 4. Each fix is needed

Undo one fix at a time in a scratch copy and run steps 1 and 2.

| Undo | Expected to fail at least |
|------|---------------------------|
| F1, F3 | `COVERINGS` |
| F2 | `REGION_CELL_TESTS`, the interior-covering law |
| F4 | `REGION_BOUNDS`, the covering law for buffered regions |
| F5 | `INDEX_CELLS` |
| F6 | `REGION_BOUNDS` |
| F7 | `REGION_BOUNDS` |
| F8, F9 | `cpp_polygon_ops_diff` |
| F10 | `POLYGON_NESTING` in `cpp_polygon_ops_diff`, the nesting law |

## 5. Cost

```sh
cargo bench -p s2rst --bench region_coverer
```

Expected: instruction counts at 100,000 vertices at most twice those at 1,000, for `loop` and
`polygon` (SC-004), and a 1,000 km polyline's interior covering no dearer than its ordinary one
(SC-008).

## 6. Everything

```sh
make test
```

Expected: passes, the Python and WebAssembly suites included.

## Regenerating the reference results

Only after a change to the generator: `tools/refgen-cpp/README.md`, target `generate_covering`.
