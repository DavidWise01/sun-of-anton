//! SPORE-022: five age-ranked, identity-preserving mycelial networks.
//! A bounded symbolic lattice model, not a biological simulation.
pub const SIDE:usize=13;
pub const CELLS:usize=SIDE*SIDE;
pub const HORIZONTAL:usize=SIDE*(SIDE-1);
pub const EDGES:usize=HORIZONTAL+(SIDE-1)*SIDE;
pub const NETWORKS:usize=5;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Stats{pub nodes:u16,pub segments:u16,pub branch_points:u16,pub cycles:u16}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Mycelium{
 pub founder:u8,pub born_at:u64,pub root:u16,
 nodes:[bool;CELLS],edges:[bool;EDGES],nodes_count:u16,segments:u16,extensions:u16,children:[u8;CELLS],anastomoses:u16,
}
impl Mycelium{
 pub fn new(founder:u8,born_at:u64,root:u16)->Option<Self>{
  if !(1..=5).contains(&founder)||usize::from(root)>=CELLS{return None}
  let mut nodes=[false;CELLS];nodes[usize::from(root)]=true;
  Some(Self{founder,born_at,root,nodes,edges:[false;EDGES],nodes_count:1,segments:0,extensions:0,children:[0;CELLS],anastomoses:0})
 }
 pub fn has_node(&self,cell:u16)->bool{usize::from(cell)<CELLS&&self.nodes[usize::from(cell)]}
 pub fn has_segment(&self,a:u16,b:u16)->bool{edge_index(a,b).map_or(false,|i|self.edges[i])}
 pub fn extensions(&self)->u16{self.extensions}
 pub fn stats(&self)->Stats{
  let mut degree=[0u8;CELLS];
  for y in 0..SIDE{for x in 0..SIDE{let a=(y*SIDE+x) as u16;
   if x+1<SIDE&&self.has_segment(a,a+1){degree[usize::from(a)]+=1;degree[usize::from(a+1)]+=1;}
   if y+1<SIDE&&self.has_segment(a,a+SIDE as u16){degree[usize::from(a)]+=1;degree[usize::from(a)+SIDE]+=1;}
  }}
  let growth_splits=self.children.iter().filter(|&&count|count>=2).count() as u16;
  let branch_points=growth_splits.saturating_add(self.anastomoses);
  Stats{nodes:self.nodes_count,segments:self.segments,branch_points,cycles:self.segments.saturating_add(1).saturating_sub(self.nodes_count)}
 }
 /// Add one new hyphal segment, extending the network by one previously empty cell.
 pub fn extend(&mut self,from:u16,to:u16)->Result<(), &'static str>{
  let i=edge_index(from,to).ok_or("HOLD: non-adjacent or out-of-bounds cells")?;
  if !self.nodes[usize::from(from)]{return Err("HOLD: extension origin absent")}
  if self.nodes[usize::from(to)]||self.edges[i]{return Err("HOLD: duplicate cell or segment")}
  let next_extensions=self.extensions.checked_add(1).ok_or("HOLD: event capacity")?;
  let next_children=self.children[usize::from(from)].checked_add(1).ok_or("HOLD: child count overflow")?;
  self.nodes[usize::from(to)]=true;self.edges[i]=true;
  self.nodes_count+=1;self.segments+=1;self.extensions=next_extensions;
  self.children[usize::from(from)]=next_children;
  Ok(())
 }
 /// Join two existing adjacent hyphae in this same network; this can create a loop.
 pub fn anastomose(&mut self,a:u16,b:u16)->Result<(), &'static str>{
  let i=edge_index(a,b).ok_or("HOLD: non-adjacent or out-of-bounds junction")?;
  if !self.nodes[usize::from(a)]||!self.nodes[usize::from(b)]{return Err("HOLD: missing junction endpoint")}
  if self.edges[i]{return Err("HOLD: duplicate junction")}
  let next_anastomoses=self.anastomoses.checked_add(1).ok_or("HOLD: junction capacity")?;
  self.edges[i]=true;self.segments+=1;self.anastomoses=next_anastomoses;Ok(())
 }
}
fn edge_index(a:u16,b:u16)->Option<usize>{
 if usize::from(a)>=CELLS||usize::from(b)>=CELLS||a==b{return None}
 let (x1,y1)=(usize::from(a)%SIDE,usize::from(a)/SIDE);
 let (x2,y2)=(usize::from(b)%SIDE,usize::from(b)/SIDE);
 if y1==y2&&x1.abs_diff(x2)==1{Some(y1*(SIDE-1)+x1.min(x2))}
 else if x1==x2&&y1.abs_diff(y2)==1{Some(HORIZONTAL+y1.min(y2)*SIDE+x1)}
 else{None}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MycelialCollective{networks:[Mycelium;NETWORKS]}
impl MycelialCollective{
 /// Founders are supplied in creation-event order; birth ticks must be unique.
 pub fn genesis(born_at:[u64;5],roots:[u16;5])->Option<Self>{
  for i in 0..5{for j in 0..i{if born_at[i]==born_at[j]||roots[i]==roots[j]{return None}}}
  Some(Self{networks:core::array::from_fn(|i|Mycelium::new((i+1) as u8,born_at[i],roots[i]).unwrap())})
 }
 pub fn networks(&self)->&[Mycelium;5]{&self.networks}
 pub fn network(&self,founder:usize)->Option<&Mycelium>{self.networks.get(founder)}
 pub fn network_mut(&mut self,founder:usize)->Option<&mut Mycelium>{self.networks.get_mut(founder)}
 /// Returns founder-array indices, oldest first. The clock cannot precede any birth.
 pub fn age_order(&self,now:u64)->Option<[usize;5]>{
  if self.networks.iter().any(|n|now<n.born_at){return None}
  let mut order=[0,1,2,3,4];
  order.sort_by_key(|&i|core::cmp::Reverse(now-self.networks[i].born_at));
  Some(order)
 }
 /// Each layer retains its own cells and segments. No implicit cross-network fusion.
 pub fn total_stats(&self)->Stats{
  self.networks.iter().fold(Stats{nodes:0,segments:0,branch_points:0,cycles:0},|a,n|{
   let s=n.stats();Stats{nodes:a.nodes+s.nodes,segments:a.segments+s.segments,
    branch_points:a.branch_points+s.branch_points,cycles:a.cycles+s.cycles}
  })
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn five_age_ranked_origins(){
  let m=MycelialCollective::genesis([40,10,50,20,30],[14,18,150,158,84]).unwrap();
  assert_eq!(m.age_order(100),Some([1,3,4,0,2]));
  assert_eq!(m.age_order(20),None);
  assert_eq!(m.networks().iter().map(|n|n.founder).collect::<Vec<_>>(),vec![1,2,3,4,5]);
  assert!(MycelialCollective::genesis([1,1,2,3,4],[1,2,3,4,5]).is_none());
  assert!(MycelialCollective::genesis([1,2,3,4,5],[1,2,3,4,4]).is_none());
 }
 #[test]fn branching_and_reconnection(){
  let mut n=Mycelium::new(1,0,84).unwrap(); // (6,6)
  n.extend(84,85).unwrap(); // east
  n.extend(85,72).unwrap(); // north
  n.extend(84,71).unwrap(); // north branch
  assert_eq!(n.stats(),Stats{nodes:4,segments:3,branch_points:1,cycles:0});
  n.anastomose(72,71).unwrap();
  assert_eq!(n.stats(),Stats{nodes:4,segments:4,branch_points:2,cycles:1});
  assert!(n.anastomose(72,71).is_err());
  assert!(n.extend(72,71).is_err());
 }
 #[test]fn boundaries_and_identity(){
  let mut n=Mycelium::new(5,77,0).unwrap();
  assert!(n.extend(0,1).is_ok());assert!(n.extend(1,2).is_ok());
  let prior=n.clone();assert!(n.extend(2,16).is_err());assert!(n.extend(2,3).is_ok());
  assert_eq!(n.founder,5);assert_eq!(n.born_at,77);assert_eq!(n.root,0);
  assert_eq!(prior.stats().nodes,3);
  assert!(Mycelium::new(6,0,0).is_none());assert!(Mycelium::new(1,0,169).is_none());
 }
 #[test]fn layers_are_independent(){
  let mut m=MycelialCollective::genesis([0,10,20,30,40],[84,14,18,150,158]).unwrap();
  m.network_mut(0).unwrap().extend(84,85).unwrap();
  assert_eq!(m.network(0).unwrap().stats().nodes,2);
  assert_eq!(m.network(1).unwrap().stats().nodes,1);
  assert_eq!(m.total_stats().nodes,6);
 }
}
