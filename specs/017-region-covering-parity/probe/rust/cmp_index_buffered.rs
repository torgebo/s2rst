use s2rst::s2::*; use s2rst::{r3, s1};
fn main(){ let t=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
 let (mut di,mut de,mut db,mut db_same,mut dbuf,mut dbuf_only,mut uns,mut uns_cpp,mut n_)=(0,0,0,0,0,0,0,0,0); let mut shown=0;
 for l in t.lines(){ n_+=1; let f:Vec<&str>=l.split('|').collect(); let g:Vec<&str>=f[0].split_whitespace().collect(); let n:usize=g[0].parse().unwrap();
  let d:Vec<f64>=g[1..].iter().map(|x|f64::from_bits(u64::from_str_radix(x,16).unwrap())).collect(); let pt=|i:usize|Point(r3::Vector::new(d[3*i],d[3*i+1],d[3*i+2]));
  let mut ix=shape_index::ShapeIndex::new(); ix.add(Box::new(lax_polygon::LaxPolygon::from_loops_owned(vec![(0..n).map(pt).collect()]))); ix.build();
  let mut it=ix.iter(); it.begin(); let (mut a,mut b)=(vec![],vec![]); while !it.done(){a.push(it.cell_id().0); b.push(it.index_cell().unwrap().shapes.iter().map(|s|s.num_edges()).sum::<usize>()); it.next();}
  let c:Vec<(u64,usize)>=f[1].split_whitespace().map(|x|{let (p,q)=x.split_once(':').unwrap();(u64::from_str_radix(p,16).unwrap(),q.parse().unwrap())}).collect();
  let ids=|s:&str|->Vec<u64>{s.split_whitespace().map(|x|u64::from_str_radix(x,16).unwrap()).collect()};
  let isame=a==c.iter().map(|x|x.0).collect::<Vec<_>>(); if !isame{di+=1} else if b!=c.iter().map(|x|x.1).collect::<Vec<_>>(){de+=1}
  let bd:Vec<u64>=shape_index_region::ShapeIndexRegion::new(&ix).cell_union_bound().iter().map(|x|x.0).collect(); let bs=bd==ids(f[2]);
  if !bs{db+=1; if isame{db_same+=1; }}
  if !isame && shown<4 {shown+=1; let cc:Vec<u64>=c.iter().map(|x|x.0).collect(); let show=|x:&Vec<u64>,y:&Vec<u64>|x.iter().filter(|q|!y.contains(q)).take(5).map(|q|{let i=CellId(*q);format!("{:?}",i)}).collect::<Vec<_>>(); eprintln!("n={n} rust {} cpp {} only_rust {:?} only_cpp {:?}",a.len(),cc.len(),show(&a,&cc),show(&cc,&a));}
  let ca=s1::ChordAngle::from_length2(d[3*n]); let rad=ca.to_angle().radians(); let buf=shape_index_buffered_region::ShapeIndexBufferedRegion::new(&ix,ca).cell_union_bound(); let cb=ids(f[3]);
  let same=buf.iter().map(|x|x.0).collect::<Vec<_>>()==cb; if !same{dbuf+=1; if bs{dbuf_only+=1}}
  let un=|cu:CellUnion|{ for i in 0..n{let p=pt(i);let x=Point(p.0.ortho());let y=Point(p.0.cross(x.0).normalize());for k in 0..16{let t=k as f64*std::f64::consts::PI/8.0;let v=x.0*t.cos()+y.0*t.sin();let q=Point((p.0*(rad*0.999).cos()+v*(rad*0.999).sin()).normalize());if !cu.contains_point(q){return true}}} false};
  if un(CellUnion::from_cell_ids(buf)){uns+=1} if un(CellUnion::from_cell_ids(cb.iter().map(|&x|CellId(x)).collect())){uns_cpp+=1}
 }
 println!("n={n_} index cells differ={di} same cells/diff edges={de} | region bound differ={db} (of which index same={db_same}) | buffered differ={dbuf} (region bound same={dbuf_only}) | misses region: rust={uns} cpp={uns_cpp}"); }
