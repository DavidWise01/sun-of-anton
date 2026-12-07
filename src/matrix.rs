//! MATRIX-001: sparse tensor-product coordinates, never dense allocation.
use std::collections::BTreeMap;
pub const RANK:usize=48;
pub const CAPACITY:usize=1024;
pub type Coordinate=[u16;RANK];
pub struct MatrixPrimitive{n:u16,cells:BTreeMap<Coordinate,i8>}
impl MatrixPrimitive{
 pub fn new(n:u16)->Option<Self>{if !(1..=27).contains(&n){return None}Some(Self{n,cells:BTreeMap::new()})}
 pub fn valid(&self,c:&Coordinate)->bool{c.iter().all(|&v|v<self.n)}
 pub fn complement(&self,c:&Coordinate)->Option<Coordinate>{if !self.valid(c){return None}Some(c.map(|v|self.n-1-v))}
 pub fn retain(&mut self,c:Coordinate,value:i8)->Option<()>{if !self.valid(&c)||!(-1..=1).contains(&value)||self.cells.contains_key(&c)||self.cells.len()>=CAPACITY{return None}self.cells.insert(c,value);Some(())}
 pub fn len(&self)->usize{self.cells.len()}
 pub fn get(&self,c:&Coordinate)->Option<i8>{self.cells.get(c).copied()}
 pub fn snapshot(&self)->Vec<u8>{let mut b=b"MATRIX01".to_vec();b.extend(self.n.to_be_bytes());b.extend((self.len() as u16).to_be_bytes());for(c,v)in &self.cells{for x in c{b.extend(x.to_be_bytes())}b.push(*v as u8)}b}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn singleton_and_complement(){let mut m=MatrixPrimitive::new(1).unwrap();let c=[0;RANK];assert_eq!(m.complement(&c),Some(c));assert!(m.retain(c,0).is_some());assert!(m.retain(c,1).is_none());assert!(m.retain([1;RANK],0).is_none());assert_eq!(m.snapshot().len(),109);}
 #[test]fn sparse_capacity(){let mut m=MatrixPrimitive::new(27).unwrap();for i in 0..1024{let mut c=[0;RANK];c[0]=(i%27)as u16;c[1]=(i/27%27)as u16;c[2]=(i/729)as u16;assert_eq!(m.complement(&m.complement(&c).unwrap()),Some(c));assert!(m.retain(c,0).is_some())}let before=m.snapshot();assert!(m.retain([26;RANK],1).is_none());assert_eq!(m.snapshot(),before);assert_eq!(before.len(),99340);}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum BodyKind{Brace,Box,Toroid}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TensorBody{pub id:u16,pub parent:Option<u16>,pub kind:BodyKind}
pub struct TensorRegistry{bodies:BTreeMap<u16,TensorBody>}
impl TensorRegistry{
 pub fn new()->Self{Self{bodies:BTreeMap::new()}}
 pub fn retain(&mut self,body:TensorBody)->Option<()>{
 if self.bodies.len()>=CAPACITY||self.bodies.contains_key(&body.id){return None}
 match body.parent{None=>{if !self.bodies.is_empty()||body.kind!=BodyKind::Brace{return None}},Some(p)=>{if !self.bodies.contains_key(&p){return None}}}
 self.bodies.insert(body.id,body);Some(())
 }
 pub fn get(&self,id:u16)->Option<&TensorBody>{self.bodies.get(&id)}
 pub fn len(&self)->usize{self.bodies.len()}
 pub fn path(&self,id:u16)->Option<Vec<u16>>{let mut result=Vec::new();let mut at=Some(id);while let Some(i)=at{let body=self.get(i)?;result.push(i);at=body.parent;}result.reverse();Some(result)}
}
#[cfg(test)]mod body_tests{use super::*;
 #[test]fn distinct_nested_bodies(){let mut r=TensorRegistry::new();assert!(r.retain(TensorBody{id:0,parent:None,kind:BodyKind::Brace}).is_some());assert!(r.retain(TensorBody{id:1,parent:Some(0),kind:BodyKind::Box}).is_some());assert!(r.retain(TensorBody{id:2,parent:Some(1),kind:BodyKind::Toroid}).is_some());assert_eq!(r.path(2),Some(vec![0,1,2]));assert!(r.retain(TensorBody{id:2,parent:Some(0),kind:BodyKind::Brace}).is_none());assert!(r.retain(TensorBody{id:3,parent:Some(9),kind:BodyKind::Box}).is_none());assert_eq!(r.len(),3);}
}

impl MatrixPrimitive {
 pub fn restore(raw:&[u8])->Option<Self>{
  if raw.len()<12||&raw[..8]!=b"MATRIX01"{return None}
  let n=u16::from_be_bytes(raw[8..10].try_into().ok()?);
  let count=u16::from_be_bytes(raw[10..12].try_into().ok()?) as usize;
  if count>CAPACITY||raw.len()!=12+97*count{return None}
  let mut m=Self::new(n)?;
  for row in raw[12..].chunks_exact(97){
   let mut c=[0;RANK];for(i,x)in c.iter_mut().enumerate(){*x=u16::from_be_bytes(row[2*i..2*i+2].try_into().ok()?);}
   m.retain(c,row[96] as i8)?;
  }
  if m.snapshot()!=raw{return None}Some(m)
 }
 pub fn dimension(&self)->u16{self.n}
}
#[cfg(test)]mod inheritance_tests{use super::*;
 #[test]fn canonical_restoration(){let mut m=MatrixPrimitive::new(3).unwrap();m.retain([0;RANK],-1).unwrap();m.retain([2;RANK],1).unwrap();let b=m.snapshot();let mut r=MatrixPrimitive::restore(&b).unwrap();assert_eq!(r.snapshot(),b);assert!(r.retain([0;RANK],0).is_none());r.retain([1;RANK],0).unwrap();assert_eq!(r.len(),3);for i in 0..b.len(){assert!(MatrixPrimitive::restore(&b[..i]).is_none())}let mut bad=b.clone();bad[108]=2;assert!(MatrixPrimitive::restore(&bad).is_none());let mut swapped=b[..12].to_vec();swapped.extend(&b[109..]);swapped.extend(&b[12..109]);assert!(MatrixPrimitive::restore(&swapped).is_none());}
}
