// Compares the output of nesting.cc (argument 1) with the library.
use s2rst::s2::*;
fn poly(f:&str)->Polygon{Polygon::from_loops(f.split('/').map(|l|Loop::new(l.split(';').map(|i|CellId(u64::from_str_radix(i,16).unwrap()).to_point()).collect())).collect())}
fn show(p:&Polygon)->String{(0..p.num_loops()).map(|i|{let l=p.loop_at(i);let m=(0..l.num_vertices()).map(|j|CellId::from_point(&l.vertex(j)).0).min().unwrap();format!("{m:016x}:{}:{}:{}",l.depth(),p.parent(i).map_or(-1,|x|x as i64),p.last_descendant(i))}).collect::<Vec<_>>().join(";")}
fn sorted(s:&str)->Vec<String>{let mut v:Vec<_>=s.split(';').map(|x|x.splitn(3,':').take(2).collect::<Vec<_>>().join(":")).collect();v.sort();v}
fn main(){let t=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();let mut d=[0;5];let mut dd=[0;5];let mut n=0;
 for row in t.lines(){n+=1;let f:Vec<&str>=row.split('|').collect();let (x,y)=f[0].split_once(',').unwrap();let (mut a,mut b)=(poly(x),poly(y));
  let i=Polygon::intersection(&mut a,&mut b);let u=Polygon::union(&mut a,&mut b);let e=Polygon::difference(&mut a,&mut b);let s=show(&a);a.invert();
  for (k,g) in [s,show(&i),show(&u),show(&e),show(&a)].iter().enumerate(){if g!=f[k+1]{d[k]+=1;if sorted(g)!=sorted(f[k+1]){dd[k]+=1;}}}}
 println!("rows {n}; [built,intersection,union,difference,inverted] order/hierarchy differs {d:?}; loops or depths differ {dd:?}");}
