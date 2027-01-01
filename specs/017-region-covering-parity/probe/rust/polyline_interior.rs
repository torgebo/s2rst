use s2rst::s2::*; use std::time::Instant;
fn main(){let l=polyline::Polyline::new((0..5).map(|i|LatLng::from_degrees(0.0,i as f64*0.0001).to_point()).collect());
 for m in [8u8,12,16,18,20,22]{let c=region_coverer::RegionCoverer::new().max_cells(8).max_level(Level::new(m));let t=Instant::now();let n=c.interior_covering(&l).num_cells();println!("polyline 44 m, max_level={m} cells={n} {:?}",t.elapsed());}
 let p=point_region::PointRegion::new(LatLng::from_degrees(1.0,2.0).to_point());let t=Instant::now();let n=region_coverer::RegionCoverer::new().interior_covering(&p).num_cells();println!("point max_level=30 cells={n} {:?}",t.elapsed());}
