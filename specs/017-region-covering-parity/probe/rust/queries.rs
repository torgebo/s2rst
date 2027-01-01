use s2rst::s2::*; use s2rst::s2::contains_point_query::{ContainsPointQuery,VertexModel}; use s2rst::s2::closest_edge_query::{ClosestEdgeQuery,PointTarget,CellTarget};
struct L(u64); impl L{fn n(&mut self)->u64{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);self.0>>11} fn f(&mut self,a:f64,b:f64)->f64{a+(b-a)*(self.n() as f64)/((1u64<<53) as f64)}}
fn ring(g:&mut L,la:f64,ln:f64,r:f64,n:usize)->Loop{let ph=g.f(0.,6.);Loop::new((0..n).map(|i|{let a=2.*std::f64::consts::PI*i as f64/n as f64;let q=r*(1.+0.3*(5.*a+ph).sin());LatLng::from_degrees(la+q*a.sin(),ln+q*a.cos()).to_point()}).collect())}
fn main(){let mut g=L(42);let mut o=String::new(); let mut cells=0usize; let mut cellhash=0u64;
 for i in 0..1500{let r=(g.f((1e-3f64).ln(),(30f64).ln())).exp();let (la,ln)=(g.f(-50.,50.),g.f(-170.,170.));let na=3+(g.n()%60) as usize;let nb=3+(g.n()%60) as usize;
  let a=ring(&mut g,la,ln,r,na);let b=ring(&mut g,la+0.5*r,ln+0.3*r,r*0.8,nb);
  let (pa,pb)=(Polygon::from_loops(vec![a.clone()]),Polygon::from_loops(vec![b.clone()]));
  if std::env::var("PTS").is_ok(){for l in [&a,&b]{print!("{}",l.num_vertices());for i in 0..l.num_vertices(){let p=l.vertex(i).0;print!(" {:x} {:x} {:x}",p.x.to_bits(),p.y.to_bits(),p.z.to_bits());}print!(" ");}println!();} let ix=pa.shape_index(); let mut it=ix.iter(); it.begin(); while !it.done(){cells+=1;cellhash=cellhash.wrapping_mul(31).wrapping_add(it.cell_id().0);it.next();}
  let q=ClosestEdgeQuery::new(ix);
  let mut s=format!("{i}"); if a.validate().is_err()||b.validate().is_err(){s+="INVALID";}
  for _ in 0..30{let p=LatLng::from_degrees(la+g.f(-2.*r,2.*r),ln+g.f(-2.*r,2.*r)).to_point();
   s+=&format!(" {}{}{}",a.contains_point(&p) as u8,pa.contains_point(&p) as u8,ContainsPointQuery::new(ix,VertexModel::Closed).contains(p) as u8);
   s+=&format!(" {:x}",q.get_distance(&PointTarget::new(p)).length2().to_bits());
   let c=Cell::from(CellId::from_point(&p).parent_at_level(Level::new((g.n()%20) as u8)));s+=&format!(" {:x}",q.get_distance(&CellTarget::new(c)).length2().to_bits());}
  s+=&format!(" {} {} {}",a.contains_loop(&b) as u8,a.intersects_loop(&b) as u8,pa.intersects_polygon(&pb) as u8);
  let (mut m,mut n)=(pa.clone(),pb.clone()); for x in [Polygon::intersection(&mut m,&mut n),Polygon::union(&mut m,&mut n),Polygon::difference(&mut m,&mut n)]{s+=&format!(" {}:{:x}",x.num_loops(),x.area().to_bits());}
  o+=&s;o.push('\n');}
 if std::env::var("PTS").is_err(){print!("{o}");} eprintln!("index cells={cells} hash={cellhash:x}");}
