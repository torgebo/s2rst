use s2rst::s2::region_coverer::RegionCoverer;

use s2rst::s2::polyline::Polyline;
use s2rst::s2::shape_index_region::ShapeIndexRegion;
use s2rst::s2::{LatLng, Loop, Point, Polygon, Region};
use std::hint::black_box;
use std::time::Instant;
fn pts(n: usize) -> Vec<Point> {
    (0..n).map(|i| { let a = 2.0*std::f64::consts::PI*i as f64/n as f64;
        let r = 5.0*(1.0+0.3*(5.0*a).sin());
        LatLng::from_degrees(20.0+r*a.sin(), 30.0+r*a.cos()).to_point() }).collect()
}
fn time<T>(mut f: impl FnMut() -> T) -> f64 {
    let mut best = f64::MAX; let t0 = Instant::now(); let mut k = 0;
    while k < 3 || (t0.elapsed().as_millis() < 150 && k < 100000) {
        let t = Instant::now(); black_box(f()); best = best.min(t.elapsed().as_secs_f64()*1e6); k += 1; }
    best
}
fn main() {
    for mc in [8usize, 100] {
    for n in [100usize, 1000, 10_000, 100_000] {
        let p = pts(n);
        let c = RegionCoverer::new().max_cells(mc);
        let build = { let t = Instant::now(); let x = Polygon::from_loops(vec![Loop::new(p.clone())]); let e = t.elapsed().as_secs_f64()*1e6; black_box(x); e };
        let lp = Loop::new(p.clone());
        let pg = Polygon::from_loops(vec![Loop::new(p.clone())]);
        let pl = Polyline::new(p.clone());
        let sr = ShapeIndexRegion::new(pg.shape_index());
        let run = |name: &str, r: &dyn Region| {
            let cells = c.covering(r).len();
            println!("rust mc={mc} n={n} {name} cells={cells} us={:.1}", time(|| c.covering(r)));
        };
        println!("rust mc={mc} n={n} construct us={build:.1}");
        run("polygon", &pg); run("loop", &lp); run("polyline", &pl); run("index_region", &sr);
    }}
}
