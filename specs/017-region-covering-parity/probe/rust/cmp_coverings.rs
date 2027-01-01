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
        let f: Vec<&str> = line.split('|').collect(); if f.len() != 6 && f.len() != 5 { continue }
        let g: Vec<&str> = f[0].split_whitespace().collect(); let kind = g[0]; let n: usize = g[1].parse().unwrap();
        let v: Vec<u64> = g[2..].iter().map(|x| u64::from_str_radix(x, 16).unwrap()).collect();
        let d: Vec<f64> = v.iter().map(|&x| f64::from_bits(x)).collect();
        let pt = |i: usize| Point(r3::Vector::new(d[3*i], d[3*i+1], d[3*i+2]));
        let ring = |a: usize, b: usize| Loop::new((a..b).map(pt).collect());
        let r: Box<dyn Region> = match kind {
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
        if kind != "line" { chk("interior", got(c.interior_covering(&*r)), ids(f[3])); }
        chk("fast", got(c.fast_covering(&*r)), ids(f[4]));
    }
    let (mut a, mut b) = (0, 0);
    for ((k, o), (n, m)) in &st { print!("{k}/{o}:{m}/{n} "); a += n; b += m; } println!("\nTOTAL {b}/{a}");
}
