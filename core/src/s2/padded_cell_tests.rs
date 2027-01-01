// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Tests of [`super::PaddedCell::shrink_to_fit`]: a port of upstream's `S2PaddedCell.ShrinkToFit`
//! test, and the law it rests on, checked against the cell's children.

use super::*;
use crate::r1;
use crate::s2::testing::random_cell_id_at_level;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// A rectangle and padding for which `result` is the cell to find, as upstream's test makes them.
/// Like upstream's, the calculation ignores rounding errors.
fn rect_that_fits(rng: &mut StdRng, result: CellId) -> (r2::Rect, f64) {
    let sample = |rng: &mut StdRng, i: r1::Interval| rng.random_range(i.lo..=i.hi);
    let uv = result.bound_uv();
    let size = uv.size();
    let padding = rng.random_range(0.0..0.5 * size.x.min(size.y));
    let max = uv.expanded_by_margin(-padding);
    let mut a = [sample(rng, max.x), sample(rng, max.y)];
    let mut b = [sample(rng, max.x), sample(rng, max.y)];
    if !result.is_leaf() {
        // The rectangle must meet two children of `result`, or one of them would be the answer.
        let center = result.center_uv();
        let (axis, center, max) = if rng.random::<bool>() {
            (0, center.x, max.x)
        } else {
            (1, center.y, max.y)
        };
        let shared = r1::Interval::new(center - padding, center + padding).intersection(max);
        let mid = sample(rng, shared);
        a[axis] = sample(rng, r1::Interval::new(max.lo, mid));
        b[axis] = sample(rng, r1::Interval::new(mid, max.hi));
    }
    let point = |p: [f64; 2]| r2::Point::new(p[0], p[1]);
    (r2::Rect::from_point_pair(point(a), point(b)), padding)
}

/// Upstream's test: start with the desired result and work backwards. It used to give the parent.
#[test]
fn shrink_to_fit_finds_the_smallest_cell() {
    let mut rng = StdRng::seed_from_u64(17);
    for _ in 0..2000 {
        let level = Level::new(rng.random_range(0..=30));
        let result = random_cell_id_at_level(&mut rng, level);
        let (rect, padding) = rect_that_fits(&mut rng, result);
        let ancestor = Level::new(rng.random_range(0..=u8::from(level)));
        let mut start = PaddedCell::from_cell_id(result.parent_at_level(ancestor), padding);
        assert_eq!(
            start.shrink_to_fit(rect),
            result,
            "{rect:?} from {ancestor:?}"
        );
    }
}

/// The result contains every child of the start cell that meets the rectangle, at every level, and
/// at least two of its own children do. Any smaller cell would miss one.
#[test]
fn shrink_to_fit_result_contains_all_that_meets_the_rect() {
    let mut rng = StdRng::seed_from_u64(18);
    for _ in 0..2000 {
        let level = Level::new(rng.random_range(0..30));
        let start = random_cell_id_at_level(&mut rng, level);
        let uv = start.bound_uv();
        let padding = 1e-15;
        // A random rectangle, often much smaller than the cell.
        let scale = 0.5_f64.powi(rng.random_range(0..20));
        let corner = r2::Point::new(
            rng.random_range(uv.x.lo..uv.x.hi),
            rng.random_range(uv.y.lo..uv.y.hi),
        );
        let other = r2::Point::new(
            corner.x + scale * (rng.random_range(uv.x.lo..uv.x.hi) - corner.x),
            corner.y + scale * (rng.random_range(uv.y.lo..uv.y.hi) - corner.y),
        );
        let rect = r2::Rect::from_point_pair(corner, other);
        let meets = |id: CellId| {
            PaddedCell::from_cell_id(id, padding)
                .bound()
                .intersects(rect)
        };

        let result = PaddedCell::from_cell_id(start, padding).shrink_to_fit(rect);
        assert!(start.contains(result));
        let mut id = result;
        while id != start {
            let parent = id.parent();
            for sibling in parent.children() {
                assert_eq!(meets(sibling), sibling == id, "{rect:?}: {sibling:?}");
            }
            id = parent;
        }
        if !result.is_leaf() {
            let n = result.children().iter().filter(|&&c| meets(c)).count();
            assert!(n >= 2, "{rect:?}: only {n} children of {result:?} meet it");
        }
    }
}
