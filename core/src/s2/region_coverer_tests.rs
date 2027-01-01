// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original tests for [`super::RegionCoverer`]'s settings (specs/009-bounded-types). Written
//! for this crate, not ported from upstream S2.

#[cfg(feature = "serde")]
mod serde_tests {
    use super::super::*;

    /// The default coverer's serialised form, before spec 009 (CO-04).
    const DEFAULT_JSON: &str = r#"{"min_level":0,"max_level":30,"level_mod":1,"max_cells":8}"#;

    /// CO-02 (spec 009, B2): a coverer whose maximum level is out of range does not
    /// deserialise.
    #[test]
    fn max_level_out_of_range_is_rejected() {
        let text = r#"{"min_level":0,"max_level":31,"level_mod":1,"max_cells":8}"#;
        let err = serde_json::from_str::<RegionCoverer>(text).expect_err(text);
        assert!(err.to_string().contains("level must be in 0..=30"), "{err}");
    }

    /// CO-02 (spec 009, B5): a coverer whose level modulus is out of range does not
    /// deserialise. (A derived `u8` field accepted 7, and `covering` then panicked in
    /// `denormalize`.)
    #[test]
    fn level_mod_out_of_range_is_rejected() {
        for m in [0, 4, 7, 255] {
            let text = format!(r#"{{"min_level":0,"max_level":30,"level_mod":{m},"max_cells":8}}"#);
            let err = serde_json::from_str::<RegionCoverer>(&text).expect_err(&text);
            assert!(
                err.to_string().contains("level_mod must be in 1..=3"),
                "{m}: {err}"
            );
        }
    }

    /// CO-04 (spec 009): the default coverer keeps its serialised form, and reads back.
    #[test]
    fn default_form_is_unchanged() {
        let rc = RegionCoverer::default();
        assert_eq!(serde_json::to_string(&rc).unwrap(), DEFAULT_JSON);
        assert_eq!(
            serde_json::from_str::<RegionCoverer>(DEFAULT_JSON).unwrap(),
            rc
        );
    }
}

/// B12 (spec 009): a coverer whose `min_level` exceeds its `max_level` fails at once, in every
/// build, with a message naming both. Before, the check was a `debug_assert!`, `fast_covering`
/// had none, and a release build's `covering` did not finish (the Python extension, probed).
mod level_order_tests {
    use super::super::*;
    use crate::s1::Angle;
    use crate::s2::{Cap, LatLng, Level, LevelMod};

    fn reversed() -> RegionCoverer {
        RegionCoverer::new()
            .min_level(Level::new(10))
            .max_level(Level::new(5))
    }

    #[test]
    #[should_panic(expected = "min_level (10) must not exceed max_level (5)")]
    fn covering_rejects_reversed_levels() {
        drop(reversed().covering(&Cap::full()));
    }

    #[test]
    #[should_panic(expected = "min_level (10) must not exceed max_level (5)")]
    fn interior_covering_rejects_reversed_levels() {
        drop(reversed().interior_covering(&Cap::full()));
    }

    #[test]
    #[should_panic(expected = "min_level (10) must not exceed max_level (5)")]
    fn fast_covering_rejects_reversed_levels() {
        drop(reversed().fast_covering(&Cap::full()));
    }

    #[test]
    #[should_panic(expected = "min_level (10) must not exceed max_level (5)")]
    fn is_canonical_rejects_reversed_levels() {
        let _ = reversed().is_canonical(&[]);
    }

    #[test]
    fn equal_levels_cover() {
        let c = RegionCoverer::new()
            .min_level(Level::new(7))
            .max_level(Level::new(7))
            .level_mod(LevelMod::new(1));
        let center = LatLng::from_degrees(10.0, 10.0).to_point();
        let cap = Cap::from_center_angle(center, Angle::from_degrees(0.1));
        assert!(!c.covering(&cap).is_empty());
    }
}

/// Spec 017, FR-010: ports of upstream's `S2RegionCoverer.RandomCaps` and its `CheckCovering`, for
/// other regions and fast coverings too.
mod random_regions_tests {
    use super::super::*;
    use crate::s2::testing::{check_covering, make_regular_points, random_cap, skewed_int};
    use crate::s2::{Cell, Loop, Polygon};
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};

    fn check_options(rc: &RegionCoverer, covering: &CellUnion) {
        let ids = covering.cell_ids();
        for id in ids {
            assert!(id.level() >= rc.min_level && id.level() <= rc.max_level);
            assert!((id.level() - rc.min_level).is_multiple_of(rc.level_mod.get()));
        }
        if ids.len() > rc.max_cells {
            // Then no parent can take the place of several cells.
            let mut at_min_level: Vec<CellId> = ids
                .iter()
                .map(|id| id.parent_at_level(rc.min_level))
                .collect();
            at_min_level.dedup();
            assert_eq!(at_min_level.len(), ids.len());
        }
    }

    /// `S2CellUnion(covering)`: `check_covering` wants a parent in place of its four children.
    fn merged(covering: &CellUnion) -> CellUnion {
        let mut union = covering.clone();
        union.normalize();
        union
    }

    fn check_region(rc: &RegionCoverer, region: &dyn Region) {
        let covering = rc.covering(region);
        check_options(rc, &covering);
        check_covering(region, &merged(&covering), true, None);
        assert_eq!(rc.covering(region), covering);

        let interior = rc.interior_covering(region);
        check_options(rc, &interior);
        for &id in interior.cell_ids() {
            assert!(region.contains_cell(&Cell::from_cell_id(id)), "{id:?}");
        }

        // A fast covering need not be tight, but it has the options and no lost region.
        let fast = rc.fast_covering(region);
        check_options(rc, &fast);
        check_covering(region, &merged(&fast), false, None);
    }

    #[test]
    fn coverings_of_random_regions_are_valid() {
        let mut rng = StdRng::seed_from_u64(17);
        for i in 0..400 {
            let min_level = rng.random_range(0..=30);
            let mut rc = RegionCoverer::new()
                .min_level(Level::new(min_level))
                .max_level(Level::new(rng.random_range(min_level..=30)))
                .max_cells(skewed_int(&mut rng, 10) as usize);
            rc.level_mod = LevelMod::new(rng.random_range(1..=3));

            let area = Cell::average_area_for_level;
            let max_area = (3.0 * rc.max_cells as f64 + 1.0) * area(rc.min_level);
            let max_area = max_area.min(4.0 * std::f64::consts::PI);
            let cap = random_cap(&mut rng, 0.1 * area(Level::MAX), max_area);
            check_region(&rc, &cap);

            // A loop and a polygon with a hole in the place of the cap. Not at the smallest sizes,
            // where the vertices would coincide, nor larger than a hemisphere.
            let radius = cap.angle_radius();
            if (1e-7..1.5).contains(&radius.radians()) {
                let ring = |r, n| Loop::new(make_regular_points(cap.center(), radius * r, n));
                let shell = ring(1.0, rng.random_range(3..30));
                if i % 2 == 0 {
                    check_region(&rc, &shell);
                } else {
                    check_region(&rc, &Polygon::from_loops(vec![shell, ring(0.3, 7)]));
                }
            }
        }
    }
}

/// Spec 017, FR-017: a polyline contains no cell, so its interior covering needs no search. With
/// one, the first test did not finish.
mod polyline_tests {
    use super::super::*;
    use crate::s2::polyline::Polyline;
    use crate::s2::{LatLng, Level};

    /// About 1,000 km along a parallel, with a vertex every kilometre.
    fn line() -> Polyline {
        let vertex = |i: u32| LatLng::from_degrees(45.0, f64::from(i) * 0.0127).to_point();
        Polyline::new((0..=1000).map(vertex).collect())
    }

    #[test]
    fn interior_covering_of_a_long_line_is_empty() {
        assert!(RegionCoverer::new().interior_covering(&line()).is_empty());
        assert!(!RegionCoverer::new().covering(&line()).is_empty());
    }

    /// The options are checked first, as for other regions.
    #[test]
    #[should_panic(expected = "min_level (10) must not exceed max_level (5)")]
    fn interior_covering_of_a_line_rejects_reversed_levels() {
        let coverer = RegionCoverer::new()
            .min_level(Level::new(10))
            .max_level(Level::new(5));
        drop(coverer.interior_covering(&line()));
    }
}
