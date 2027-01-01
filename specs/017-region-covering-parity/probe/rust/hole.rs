use s2rst::s2::region_coverer::RegionCoverer;
use s2rst::s2::{Cell, CellId, LatLng, Level, Loop, Polygon, Region};
fn ring(c: LatLng, r: f64, n: usize) -> Loop { Loop::new((0..n).map(|i| { let a=2.0*std::f64::consts::PI*i as f64/n as f64;
  LatLng::from_degrees(c.lat.degrees()+r*a.sin(), c.lng.degrees()+r*a.cos()).to_point()}).collect()) }
fn main(){
  let id = CellId::from_lat_lng(&LatLng::from_degrees(20.0,30.0)).parent_at_level(Level::new(6));
  let c = Cell::from(id); let ll = LatLng::from_point(c.center());
  let pg = Polygon::from_loops(vec![ring(ll,5.0,64), ring(ll,0.1,64)]);
  println!("loops={} contains_center={} contains_cell={}", pg.num_loops(), pg.contains_point(&c.center()), pg.contains_cell(&c));
  let ic = RegionCoverer::new().max_cells(50).interior_covering(&pg);
  println!("interior_covering cells={} covers_hole_center={}", ic.len(), ic.contains_point(c.center()));
}
