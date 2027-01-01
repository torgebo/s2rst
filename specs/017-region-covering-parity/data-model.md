# Data Model: Coverings That Match Upstream

No stored data changes its format. This lists the state that changes meaning, and the rules that
tests check.

## Coverer state (`region_coverer.rs`, private)

| Field | Before | After |
|-------|--------|-------|
| `result` | `CellUnion`, normalised after each cell | `Vec<CellId>` in the order found; normalised once at the end |
| `pq` | unchanged | unchanged |

**Rule:** a candidate is expanded if `result.len() + pq.len() + children ≤ max_cells`, where `result`
counts cells as found (FR-001).

## Region types

| Type | `contains_cell`, `intersects_cell` | `cell_union_bound` | `may_contain_cells` |
|------|-----------------------------------|--------------------|---------------------|
| `Loop` | **its index** | its cap | default (`true`) |
| `Polygon` | **its index** | **its index** | default |
| `ShapeIndexBufferedRegion` | unchanged | **level from `max_level`** | default |
| `Polyline` | unchanged | unchanged | **`false`** |
| the other eight | unchanged | unchanged | default |

**Rules** (spec FR-003 to FR-007, FR-010):

- `contains_cell(c)` implies `intersects_cell(c)`.
- `contains_cell(c)` implies that no edge of the region's boundary meets the interior of `c`.
- Every point of the region lies in some cell of `cell_union_bound()`, and of any covering.
- Every point of an interior covering's cells lies in the region.
- `may_contain_cells() == false` implies `contains_cell(c) == false` for every `c`.

## Shape index

| Shape | Edges | Chains | Index cells |
|-------|------:|-------:|-------------|
| Empty loop, empty polygon | 0 | 0 | none |
| Full loop, full polygon | 0 | 1 | the six faces (**changed** for the loop) |
| Any other | n | loops | upstream's (**changed**: F5) |

**Rule** for `shrink_to_fit(rect)`: the result is the smallest cell that contains the padded
rectangle within the cell.

## A polygon's loops (F10)

| | Before | After |
|-|--------|-------|
| Order | by depth: all shells, then all holes | depth first: each loop, then the loops inside it |
| Two shells with a hole each | shell, shell, hole, hole | shell, hole, shell, hole |

**Rules:**

- The parent of loop `k` is the nearest earlier loop whose depth is one less, and contains loop `k`.
- The loops from `k + 1` to `last_descendant(k)` are exactly those inside loop `k`.

## Walking two indexes (F8)

`seek_to(target)` leaves the iterator at the first cell that overlaps or follows `target`.

| After the seek | Step |
|----------------|------|
| The cell overlaps the target | stay |
| At the end, or past the target, and the previous cell contains the target | go back one |
| Otherwise | stay |

**Rule:** the pairs visited, as a set, are those that a search of all pairs finds.
