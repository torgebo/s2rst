use s2rst::s2::*;
fn main(){let c=Cell::from(CellId::from_face_pos_level(Face::F0,0,Level::new(10)));
 let r:Vec<(&str,Box<dyn Region>)>=vec![("loop full",Box::new(Loop::full())),("loop empty",Box::new(Loop::empty())),("polygon full",Box::new(Polygon::full())),("polygon empty",Box::new(Polygon::from_loops(vec![])))];
 for (n,r) in r{let cv=region_coverer::RegionCoverer::new();println!("{n} contains={} intersects={} cover={} interior={} fast={} bound={}",r.contains_cell(&c) as u8,r.intersects_cell(&c) as u8,cv.covering(&*r).num_cells(),cv.interior_covering(&*r).num_cells(),cv.fast_covering(&*r).num_cells(),r.cell_union_bound().len());}}
