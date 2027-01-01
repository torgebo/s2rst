// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Queries through a shape index give the answers of a search of all edges, whatever cells the
//! index has (specs/017-region-covering-parity, FR-008).

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use s2rst::s1::ChordAngle;
use s2rst::s2::closest_edge_query::{ClosestEdgeQuery, PointTarget};
use s2rst::s2::contains_point_query::{ContainsPointQuery, VertexModel};
use s2rst::s2::edge_distances::update_min_distance;
use s2rst::s2::shape_index::ShapeIndex;
use s2rst::s2::{LatLng, Loop, Point};

/// A star-shaped loop of `n` vertices around (`lat`, `lng`), all in degrees.
fn star(rng: &mut StdRng, lat: f64, lng: f64, radius: f64, n: usize) -> Loop {
    let phase = rng.random_range(0.0..std::f64::consts::TAU);
    let vertices = (0..n).map(|i| {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let r = radius * (1.0 + 0.3 * (5.0 * a + phase).sin());
        LatLng::from_degrees(lat + r * a.sin(), lng + r * a.cos()).to_point()
    });
    Loop::new(vertices.collect())
}

fn min_edge_distance(l: &Loop, p: Point) -> ChordAngle {
    let n = l.num_vertices();
    (0..n).fold(ChordAngle::INFINITY, |d, i| {
        update_min_distance(p, l.vertex(i), l.vertex((i + 1) % n), d).0
    })
}

#[test]
fn index_queries_match_a_search_of_all_edges() {
    let mut rng = StdRng::seed_from_u64(17);
    for _ in 0..300 {
        let radius = 10.0_f64.powf(rng.random_range(-4.0..1.4));
        let (lat, lng) = (
            rng.random_range(-50.0..50.0),
            rng.random_range(-170.0..170.0),
        );
        let n = rng.random_range(3..60);
        let l = star(&mut rng, lat, lng, radius, n);
        let mut index = ShapeIndex::new();
        index.add(Box::new(l.clone()));
        index.build();
        let mut contains = ContainsPointQuery::new(&index, VertexModel::SemiOpen);
        let closest = ClosestEdgeQuery::new(&index);
        for i in 0..20 {
            let p = if i == 0 {
                LatLng::from_degrees(
                    rng.random_range(-90.0..90.0),
                    rng.random_range(-180.0..180.0),
                )
                .to_point()
            } else {
                let mut offset = || rng.random_range(-2.0 * radius..2.0 * radius);
                LatLng::from_degrees(lat + offset(), lng + offset()).to_point()
            };
            let inside = l.brute_force_contains_point(p);
            assert_eq!(contains.contains(p), inside, "{p:?}");
            let distance = closest.get_distance(&PointTarget::new(p));
            // The distance to the interior is zero.
            let want = if inside {
                ChordAngle::ZERO
            } else {
                min_edge_distance(&l, p)
            };
            assert_eq!(distance, want, "{p:?}");
        }
    }
}
