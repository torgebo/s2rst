# Contract: Reference Results

`core/tests/data/cpp_covering_vectors.csv`, written by `tools/refgen-cpp/generate_covering.cc` and
read by `core/tests/cpp_covering_diff.rs`. At most 4 MB. The output is deterministic (fixed seed).
CI needs no C++.

## Conventions

As the other vector files: `# NAME` starts a section, fields are separated by commas, lists by
semicolons, cell ids are 16 hex digits, and `f64`s are the hex of their bits. In addition:

- **Vertex**: the id of a leaf cell; the point is its centre.
- **Shape**: chains separated by `/`, vertices by `;`. `full` and `empty` name the special shapes.
- **Cells**: a list of at most 24 ids, or `#count:hash`, the hash being 64-bit FNV-1a over the ids'
  little-endian bytes in order.

## Sections

Polygon operations and crossings (F8, F9) have their own file, `cpp_polygon_ops_vectors.csv`, already
committed. F10 appends one section to it, `POLYGON_NESTING`, with 400 rows: a polygon's loops in
random order; then, as built and after `Invert`, each loop's position in the input, depth, parent and
last descendant. All are compared exactly.

| Section | Fields | Compared | Rows |
|---------|--------|----------|-----:|
| `INDEX_CELLS` | shapes, cells, number of edges per cell | exactly | 600 |
| `REGION_BOUNDS` | kind, region; cell bound, rectangle | exactly | 650 |
| `REGION_CELL_TESTS` | kind, region, cell; contains, intersects | exactly | 650 regions, 16 cells each |
| `COVERINGS` | kind, region, `max_cells`, minimum and maximum level, level step; covering, interior, fast | exactly | 1,300 |

**Kinds:** `cap`, `rect`, `cell`, `cell_union`, `point`, `polyline`, `loop`, `polygon`, `union`,
`intersection`, `index`, `buffered`: the 12 types. Each has at least 50 rows in every `REGION_*`
section and in `COVERINGS`.

**Interior coverings of polylines** use a maximum level of 12, so that upstream finishes (FR-017).

## Rows that must be present

- Full and empty loop and polygon, in every section that takes a shape.
- Polygons with a hole small enough to lie inside one cell.
- `max_cells` of 1, 2, 3, 4, 8, 20, 50, 100 and 300; level steps 1, 2 and 3.
- Buffer radii of 0, of up to 50 times the shape's size, and of the whole sphere.
- Indexes of several shapes, with points and polylines among them, and the empty index.
- Shapes across a face boundary, a pole and the antimeridian.
- For every finding, F1 to F7, rows that fail without its fix; at least 10 where the finding is common
  enough. F7 is rare (1 loop in 200 in the probe), so its rows are searched for and added by hand.
  The generator cannot know which rows these are: they are found once by undoing the fix (research
  R11).

## Deviations

None is expected. Cap bounds are not in the file, because `Rect::cap_bound` is wider than upstream's
by design (U-016); `cpp_latlng_diff` covers them.
