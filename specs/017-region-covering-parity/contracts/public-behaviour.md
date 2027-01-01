# Contract: Public Behaviour

No existing signature changes, in the core library or the bindings (FR-016). One provided method is
added.

## Added

```rust
pub trait Region {
    /// Whether this region can contain a cell at all. `false` promises that `contains_cell` is
    /// `false` for every cell, and lets `RegionCoverer::interior_covering` skip its search.
    fn may_contain_cells(&self) -> bool { true }
}
```

Its documentation says that upstream has no such method. Existing implementations need no change.

## Changed results

| Item | Change | Finding |
|------|--------|---------|
| `RegionCoverer::covering`, `interior_covering`, `cell_union`, `fast_covering` | Upstream's cells. `fast_covering` respects `max_cells` as upstream's does | F1, F3 |
| `Loop`, `Polygon`: `contains_cell`, `intersects_cell` | A cell with any boundary in it is not contained | F2 |
| `Polygon::cell_union_bound` | From the index. None for the empty polygon | F6 |
| `ShapeIndexBufferedRegion::cell_union_bound` | Covers the region | F4 |
| `ShapeIndex` cells; `ShapeIndexRegion`'s bounds; encoded indexes | Upstream's cells | F5 |
| `Loop::full().shape_index()` | Six cells instead of none | FR-005 |
| Rectangle bounds of loops and polylines | May differ in the last bit | F7 |
| `Polygon::intersection`, `union`, `difference`, `symmetric_difference` and all else built on `S2BooleanOperation`; `visit_crossing_edge_pairs_ab` | No crossing is missed | F8 |
| `Polygon`: the order of `loops()` and `loop_at`, `parent`, `last_descendant`, `is_normalized`, the depths after `invert`, encoded bytes; also in the results of polygon operations and in the bindings | Upstream's order: each hole follows its shell. Only polygons with several shells and a hole change | F10 |
| `interior_covering` of a `Polyline` | Same result (empty), at once | FR-017 |
| `RegionTermIndexer` terms | Follow the coverings. Old and new terms can be used together | F1, F3 |

## Unchanged

- Panics: a minimum level above the maximum still panics, for polylines too.
- Decoding of data written by earlier releases. A polygon keeps the order of loops it was stored in;
  `Polygon::from_loops(p.loops().to_vec())` gives it the new one.
- `Rect::cap_bound`'s widening (U-016).

## `CHANGELOG.md`

New, at the workspace root. It starts with an `Unreleased (0.6.0)` entry with the parts *Fixed*,
*Changed*, *Added* and *What to recompute*. The last says:

- Recompute: interior coverings of loops and polygons; coverings and bounds of buffered regions;
  polygon intersections, unions and differences.
- Correct, if you use loop numbers or the hierarchy: stored polygons with several shells and a hole.
- Still valid, but different from new ones: all other coverings, and index terms made from them.
