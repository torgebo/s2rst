use s2rst::s2::region_coverer::RegionCoverer;
use s2rst::s2::polyline::Polyline;
use s2rst::s2::*;
use s2rst::{r1, r3, s1};
use std::collections::BTreeMap;
fn main() {
    let txt = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut st: BTreeMap<(String, &str), (usize, usize)> = BTreeMap::new();
    let mut shown = 0;
    for line in txt.lines() {
        let f: Vec<&str> = line.split('|').collect(); if f.len() != 2 { continue }
        let g: Vec<&str> = f[0].split_whitespace().collect(); let kind = g[0]; let n: usize = g[1].parse().unwrap();
        let v: Vec<u64> = g[2..].iter().map(|x| u64::from_str_radix(x, 16).unwrap()).collect();
        let d: Vec<f64> = v.iter().map(|&x| f64::from_bits(x)).collect();
        let pt = |i: usize| Point(r3::Vector::new(d[3*i], d[3*i+1], d[3*i+2]));
        let ring = |a: usize, b: usize| Loop::new((a..b).map(pt).collect());
        let ix: &'static shape_index::ShapeIndex = { let mut ix = shape_index::ShapeIndex::new(); if kind == "index" || kind == "buf" { for (a, b) in [(0, n), (n, 2*n)] { ix.add(Box::new(lax_polygon::LaxPolygon::from_loops_owned(vec![(a..b).map(pt).collect::<Vec<_>>()]))); } ix.build(); } Box::leak(Box::new(ix)) };
        let two = || -> Vec<Box<dyn Region>> { vec![Box::new(ring(0, n)), Box::new(Cap::from_center_chord_angle(pt(n), s1::ChordAngle::from_length2(d[3*n+3])))] };
        let r: Box<dyn Region> = match kind {
            "cell" => Box::new(Cell::from(CellId(v[0]))), "point" => Box::new(point_region::PointRegion::new(pt(0))),
            "union" => Box::new(region_union::RegionUnion::from_regions(two())), "inter" => Box::new(region_intersection::RegionIntersection::from_regions(two())),
            "index" => Box::new(shape_index_region::ShapeIndexRegion::new(ix)),
            "buf" => Box::new(shape_index_buffered_region::ShapeIndexBufferedRegion::new(ix, s1::ChordAngle::from_length2(d[6*n]))),
            "cap" => Box::new(Cap::from_center_chord_angle(pt(0), s1::ChordAngle::from_length2(d[3]))),
            "rect" => Box::new(Rect::new(r1::Interval::new(d[0], d[1]), s1::Interval::new(d[2], d[3]))),
            "loop" => Box::new(ring(0, n)), "poly" => Box::new(Polygon::from_loops(vec![ring(0, n)])),
            "hole" => Box::new(Polygon::from_loops(vec![ring(0, n), ring(n, 2*n)])),
            "line" => Box::new(Polyline::new((0..n).map(pt).collect())),
            _ => Box::new(CellUnion::from_cell_ids(v.iter().map(|&x| CellId(x)).collect())),
        };
        let w: Vec<u64> = f[1].split_whitespace().map(|x| u64::from_str_radix(x, 16).unwrap()).collect();
        let (c, t) = (r.cap_bound(), r.rect_bound());
        let gc = vec![c.center().0.x.to_bits(), c.center().0.y.to_bits(), c.center().0.z.to_bits(), c.chord_radius().length2().to_bits()];
        let gr = vec![t.lat.lo.to_bits(), t.lat.hi.to_bits(), t.lng.lo.to_bits(), t.lng.hi.to_bits()];
        for (op, g, w) in [("cap", &gc, &w[..4]), ("rect", &gr, &w[4..])] { let e = st.entry((kind.to_string(), op)).or_default(); e.0 += 1; if g[..] != *w { e.1 += 1;
            if shown < 14 && op == "rect" { shown += 1; eprintln!("{kind} {op} {:?} {:?}", g.iter().map(|x| f64::from_bits(*x)).collect::<Vec<_>>(), w.iter().map(|x| f64::from_bits(*x)).collect::<Vec<_>>()); } } }
    }
    let (mut a, mut b) = (0, 0);
    for ((k, o), (n, m)) in &st { print!("{k}/{o}:{m}/{n} "); a += n; b += m; } println!("\nTOTAL {b}/{a}");
}
