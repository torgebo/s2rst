# Changelog

Changes that users of `s2rst` need to know about, newest first. The entries start with 0.6.0; for
earlier releases, see the git history.

## 0.6.1 (2027-01-02)

Dependencies are at their latest releases. Nothing changes in the interface or in the results.

### Changed

- The library now needs `num-bigint` 0.5 instead of 0.4. None of its types are in the public interface,
  and a serialised `ExactFloat` looks the same as before. A project that uses `num-bigint` 0.4 itself
  gets both versions until it upgrades.
- The Python package now lists Python 3.14 and 3.15, and its tests run on every version from 3.9 to
  3.15. There is still one wheel per platform for all of them.

## 0.6.0 (2027-01-01)

Coverings, bounds and cell tests of all 12 region types now give the same cells as Google's C++
library, bit for bit. This is tested on 3,200 reference results from C++. No signature changes, so code
compiles as before, but **some results are different**. Read *What to recompute* if you store any.

The only results that still differ on purpose are bounding caps that come from a rectangle: they are
slightly wider than upstream's, which can miss part of the rectangle (`UPSTREAM.md`, U-016).

### Fixed

- Polygon `intersection`, `union`, `difference` and `symmetric_difference`, and everything else built
  on `S2BooleanOperation`, could return a polygon that was wrong or empty: some crossings between the
  two were missed. `visit_crossing_edge_pairs_ab` now reports all of them.
- The same operations, and `Polygon::from_oriented_loops`, could return a polygon inside out if it had
  holes or several shells.
- `contains_cell` of `Loop` and `Polygon` looked only at the cell's four corners. It could say that a
  cell is inside when a hole, or a notch in the boundary, lies between them. Interior coverings of
  loops and polygons could therefore contain points outside the region.
- Coverings and the cell bound of a `ShapeIndexBufferedRegion` could miss part of the buffer.
- `Polygon::parent` and `last_descendant` named the wrong loops for polygons with several shells and a
  hole. `is_normalized`, and the depths after `invert`, could be wrong with them.
- `RegionCoverer::fast_covering` ignored `max_cells`.

### Changed

- **The order of a polygon's loops.** Each loop is now followed by the loops inside it, as in C++: a
  shell, its holes, the next shell, its holes. Before, all shells came first. This changes the numbers
  that `loop_at`, `loops`, `parent` and `last_descendant` use, and the bytes of an encoded polygon,
  **without a compile error**. Only polygons with several shells and at least one hole are affected.
  It holds in the Python and WebAssembly bindings too.
- `RegionCoverer::covering`, `interior_covering`, `cell_union` and `fast_covering` can give other cells
  for any region. The new ones respect the same options.
- The cells of a `ShapeIndex` can be one level smaller, and so can the bounds of a `ShapeIndexRegion`.
  The answers of queries do not change.
- `Polygon::cell_union_bound` is tighter, and has no cells for the empty polygon.
- The index of `Loop::full()` has six cells instead of none.
- Bounding rectangles of loops and polylines can differ in the last bit.
- Covering a loop or polygon no longer gets slower with its number of vertices, once it is built: at
  100,000 vertices, a covering takes 1/5,000 of the instructions for a loop, and 1/11,000 for a
  polygon.
- The interior covering of a `Polyline` is empty at once. It was always empty, but the search for it
  could take very long.

### Added

- `Region::may_contain_cells`, a method with a default. A region that can never contain a cell can
  return `false`, and its interior covering is then empty without a search. Existing implementations of
  `Region` need no change.

### What to recompute

If you store results of earlier releases:

- **Recompute, they can be wrong:** interior coverings of loops and polygons; coverings and bounds of
  buffered regions; intersections, unions and differences of polygons.
- **Correct, if you use the numbers of loops or their hierarchy:** encoded polygons with several shells
  and a hole. They still decode, but can keep the old order. `Polygon::from_loops(p.loops().to_vec())`
  gives a polygon in the new order.
- **Still valid, but different from new ones:** all other coverings, and index terms made from them.
  Terms from old and new coverings can be used together. Do not compare old and new coverings cell by
  cell.
- **Nothing to do:** encoded shape indexes.
