// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original tests for [`super::ShapeIndexBufferedRegion`] (specs/017-region-covering-parity, F4).
//! Written for this crate, not ported from upstream S2.

use super::*;
use crate::s1::Angle;
use crate::s2::lax_polyline::LaxPolyline;
use crate::s2::testing::{random_point, sample_point_from_cap};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// No point of the region is outside its cell bound. The bound used cells narrower than the radius,
/// so that the neighbours of a vertex did not reach the far side of the buffer.
#[test]
fn cell_union_bound_contains_the_buffer() {
    let mut rng = StdRng::seed_from_u64(17);
    let cap = |center, radians| Cap::from_center_angle(center, Angle::from_radians(radians));
    let mut inside = 0;
    for case in 0..2000 {
        let near = cap(
            random_point(&mut rng),
            10.0_f64.powf(rng.random_range(-9.0..0.0)),
        );
        let vertices: Vec<Point> = (0..rng.random_range(1..5))
            .map(|_| sample_point_from_cap(&mut rng, &near))
            .collect();
        let radius = match case % 20 {
            0 => 0.0,
            1 => std::f64::consts::PI,
            2 => rng.random_range(1.0..3.2),
            _ => 10.0_f64.powf(rng.random_range(-9.0..0.0)),
        };
        let mut index = ShapeIndex::new();
        if vertices.len() == 1 {
            index.add(Box::new(crate::s2::point_vector::PointVector::new(
                vertices.clone(),
            )));
        } else {
            index.add(Box::new(LaxPolyline::new(vertices.clone())));
        }
        index.build();

        let region = ShapeIndexBufferedRegion::from_angle(&index, Angle::from_radians(radius));
        let bound = region.cell_union_bound();
        for v in vertices {
            for _ in 0..20 {
                let p = sample_point_from_cap(&mut rng, &cap(v, radius));
                if region.contains_point(&p) {
                    inside += 1;
                    assert!(
                        bound
                            .iter()
                            .any(|&id| Cell::from_cell_id(id).contains_point(p)),
                        "case {case}: {p:?} is within {radius} of {v:?} and outside {bound:?}"
                    );
                }
            }
        }
    }
    assert!(inside > 50_000, "only {inside} points are in a region");
}
