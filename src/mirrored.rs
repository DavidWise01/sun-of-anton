//! MATRIX-003: one sparse mirrored factorial Tensor, rank eighteen.
use std::collections::BTreeMap;
pub const RADICES:[u8;18]=[1,2,3,4,5,6,7,8,9,9,8,7,6,5,4,3,2,1];
pub const SIDE:u64=362880;
pub const CELLS:u64=SIDE*SIDE;
pub const CAPACITY:usize=1024;
pub type Coordinate=[u8;18];
pub fn encode(c:&Coordinate)->Option<u64>{
 let mut address=0u64;
 for (&digit,&radix) in c.iter().zip(RADICES.iter()){
  if digit>=radix{return None}
  address=address*u64::from(radix)+u64::from(digit);
 }
 Some(address)
}
pub fn decode(mut address:u64)->Option<Coordinate>{
 if address>=CELLS{return None}
 let mut c=[0;18];
 for i in (0..18).rev(){c[i]=(address%u64::from(RADICES[i])) as u8;address/=u64::from(RADICES[i]);}
 Some(c)
}
pub fn mirror(c:&Coordinate)->Option<Coordinate>{encode(c)?;let mut r=*c;r.reverse();Some(r)}
pub fn complement(c:&Coordinate)->Option<Coordinate>{encode(c)?;Some(std::array::from_fn(|i|RADICES[i]-1-c[i]))}
#[derive(Default)]
pub struct MirroredTensor{cells:BTreeMap<u64,i8>}
impl MirroredTensor{
 pub fn retain(&mut self,c:&Coordinate,value:i8)->Option<()>{
  let a=encode(c)?;
  if !(-1..=1).contains(&value)||self.cells.contains_key(&a)||self.cells.len()>=CAPACITY{return None}
  self.cells.insert(a,value);Some(())
 }
 pub fn get(&self,c:&Coordinate)->Option<i8>{self.cells.get(&encode(c)?).copied()}
 pub fn snapshot(&self)->Vec<u8>{
  let mut b=b"MIRROR03".to_vec();b.extend((self.cells.len() as u16).to_be_bytes());
  for(a,v) in &self.cells{b.extend(a.to_be_bytes());b.push(*v as u8)}b
 }
 pub fn restore(raw:&[u8])->Option<Self>{
  if raw.len()<10||&raw[..8]!=b"MIRROR03"{return None}
  let n=u16::from_be_bytes(raw[8..10].try_into().ok()?) as usize;
  if n>CAPACITY||raw.len()!=10+9*n{return None}
  let mut m=Self::default();
  for row in raw[10..].chunks_exact(9){let a=u64::from_be_bytes(row[..8].try_into().ok()?);m.retain(&decode(a)?,row[8] as i8)?;}
  if m.snapshot()!=raw{return None}Some(m)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn axes_and_involutions(){
  assert_eq!(CELLS,131681894400);
  assert_eq!(RADICES.iter().map(|&r|u64::from(r)).product::<u64>(),CELLS);
  for a in 0..SIDE{
   for address in [a*SIDE,a,CELLS-1-a*SIDE,CELLS-1-a]{
    let c=decode(address).unwrap();
    assert_eq!(encode(&c),Some(address));
    assert_eq!(mirror(&mirror(&c).unwrap()),Some(c));
    let d=complement(&c).unwrap();
    assert_eq!(encode(&d),Some(CELLS-1-address));
    assert_eq!(complement(&d),Some(c));
    assert_eq!(mirror(&d),complement(&mirror(&c).unwrap()));
   }
  }
  assert!(decode(CELLS).is_none());
  for i in 0..18{let mut c=[0;18];c[i]=RADICES[i];assert!(encode(&c).is_none())}
 }
 #[test]fn bounded_canonical_storage(){
  let mut m=MirroredTensor::default();
  for a in 0..1024{let c=decode(a).unwrap();let v=(a%3) as i8-1;m.retain(&c,v).unwrap();assert_eq!(m.get(&c),Some(v));}
  let b=m.snapshot();assert_eq!(b.len(),9226);
  assert!(m.retain(&decode(1024).unwrap(),1).is_none());
  assert!(m.retain(&decode(0).unwrap(),1).is_none());
  assert_eq!(m.snapshot(),b);
  assert_eq!(MirroredTensor::restore(&b).unwrap().snapshot(),b);
  for i in 0..b.len(){assert!(MirroredTensor::restore(&b[..i]).is_none());}
  let mut bad=b.clone();bad[18]=2;assert!(MirroredTensor::restore(&bad).is_none());
  let mut swapped=b.clone();swapped[10..19].copy_from_slice(&b[19..28]);swapped[19..28].copy_from_slice(&b[10..19]);assert!(MirroredTensor::restore(&swapped).is_none());
 }
}
