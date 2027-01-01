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
        let f: Vec<&str> = line.split('|').collect(); if f.len() != 7 { continue }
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
        let o: Vec<u8> = f[1].split_whitespace().map(|x| x.parse::<u32>().unwrap().min(255) as u8).collect();
        let mc: usize = f[1].split_whitespace().next().unwrap().parse().unwrap();
        let c = RegionCoverer::new().max_cells(mc).min_level(Level::new(o[1])).max_level(Level::new(o[2])).level_mod(LevelMod::new(o[3]));
        let ids = |s: &str| -> Vec<u64> { s.split_whitespace().map(|x| u64::from_str_radix(x, 16).unwrap()).collect() };
        let got = |c: CellUnion| -> Vec<u64> { c.cell_ids().iter().map(|x| x.0).collect() };
        let mut chk = |op: &'static str, a: Vec<u64>, b: Vec<u64>| { let e = st.entry((kind.to_string(), op)).or_default(); e.0 += 1;
            if a != b { e.1 += 1; if std::env::args().nth(2).is_some() && shown < 12 { shown += 1; eprintln!("{kind} {op} opts={} rust={} cpp={}", f[1], a.len(), b.len()); } } };
        chk("cover", got(c.covering(&*r)), ids(f[2]));
        if kind != "line" && kind != "point" { chk("interior", got(c.interior_covering(&*r)), ids(f[3])); }
        chk("fast", got(c.fast_covering(&*r)), ids(f[4]));
        chk("bound", r.cell_union_bound().iter().map(|x| x.0).collect(), ids(f[5]));
        let (mut g3, mut w3) = (vec![vec![]; 3], vec![vec![]; 3]);
        for t in f[6].split_whitespace() { let (a, b) = t.split_once(':').unwrap(); let id = CellId(u64::from_str_radix(a, 16).unwrap()); let c = Cell::from(id); let b: Vec<u64> = b.bytes().map(|x| (x - b'0') as u64).collect();
            for (i, x) in [r.contains_cell(&c), r.intersects_cell(&c), r.contains_point(&id.to_point())].into_iter().enumerate() { g3[i].push(x as u64); w3[i].push(b[i]); } }
        for (i, op) in ["t.contains", "t.intersects", "t.point"].into_iter().enumerate() { chk(op, g3[i].clone(), w3[i].clone()); }
        if kind == "buf" { let rad = s1::ChordAngle::from_length2(d[6*n]).to_angle().radians(); let cu = CellUnion::from_cell_ids(r.cell_union_bound()); let mut miss = false;
            for i in 0..2*n { let p = pt(i); let x = Point(p.0.ortho()); let y = Point(p.0.cross(x.0).normalize()); for k in 0..32 { let a = k as f64 * std::f64::consts::PI / 16.0; let t = x.0 * a.cos() + y.0 * a.sin(); let q = Point((p.0 * (rad*0.999).cos() + t * (rad*0.999).sin()).normalize()); if !cu.contains_point(q) { miss = true; } } }
            chk("UNSOUND", vec![miss as u64], vec![0]); }
    }
    let (mut a, mut b) = (0, 0);
    for ((k, o), (n, m)) in &st { print!("{k}/{o}:{m}/{n} "); a += n; b += m; } println!("\nTOTAL {b}/{a}");
}
