//! Temporal memristor-inspired digital model; not an electronic device.
//! Three append-only lanes advance in one atomic in-memory cycle.
use sha2::{Digest,Sha256};
pub const CAPACITY:usize=1024;
pub const RECORD_BYTES:usize=162;
fn hash(parts:&[&[u8]])->[u8;32]{let mut h=Sha256::new();for p in parts{h.update(p)}h.finalize().into()}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Cycle{pub section:u16,pub prior:[u8;32],pub observation:[u8;32],pub past:[u8;32],pub present:[u8;32],pub future:[u8;32]}
impl Cycle{
 fn build(section:u16,prior:[u8;32],observation:[u8;32])->Self{
  let n=section.to_be_bytes();
  let past=hash(&[b"SOA/MEMRISTOR/001/READ\0",&n,&prior]);
  let present=hash(&[b"SOA/MEMRISTOR/001/LIVE\0",&n,&past,&observation]);
  let future=hash(&[b"SOA/MEMRISTOR/001/WRITE\0",&n,&present,&prior]);
  Self{section,prior,observation,past,present,future}
 }
 fn encode(&self,out:&mut Vec<u8>){out.extend_from_slice(&self.section.to_be_bytes());for v in [self.prior,self.observation,self.past,self.present,self.future]{out.extend_from_slice(&v)}}
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TemporalMemristor{history:Vec<Cycle>}
impl TemporalMemristor{
 pub fn genesis()->[u8;32]{hash(&[b"SOA/MEMRISTOR/001/GENESIS"])}
 pub fn history(&self)->&[Cycle]{&self.history}
 pub fn head(&self)->[u8;32]{self.history.last().map_or_else(Self::genesis,|r|r.future)}
 pub fn append(&mut self,expected:[u8;32],observation:[u8;32])->Option<&Cycle>{
  if expected!=self.head()||self.history.len()>=CAPACITY{return None}
  let next=Cycle::build((self.history.len()+1) as u16,expected,observation);
  self.history.push(next);self.history.last()
 }
 pub fn snapshot(&self)->Vec<u8>{let mut b=b"SOAMEM01".to_vec();b.extend_from_slice(&(self.history.len() as u16).to_be_bytes());for r in &self.history{r.encode(&mut b)}b}
 pub fn restore(raw:&[u8],expected:[u8;32])->Option<Self>{
  if raw.len()<10||&raw[..8]!=b"SOAMEM01"{return None}
  let n=u16::from_be_bytes([raw[8],raw[9]]) as usize;
  if n>CAPACITY||raw.len()!=10+n*RECORD_BYTES{return None}
  let mut result=Self::default();
  for b in raw[10..].chunks_exact(RECORD_BYTES){
   let mut canonical=Vec::new();let prior=result.head();
   result.append(prior,b[34..66].try_into().ok()?)?.encode(&mut canonical);
   if canonical!=b{return None}
  }
  if result.head()!=expected{return None}Some(result)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn append_only_cycles(){
  let mut r=TemporalMemristor::default();
  for i in 0..CAPACITY{
   let before=r.snapshot();let head=r.head();
   let c=r.append(head,[7;32]).unwrap();assert_eq!(c.section as usize,i+1);assert_eq!(c.prior,head);
   assert_eq!(&r.snapshot()[10..before.len()],&before[10..]);
  }
  let raw=r.snapshot();let head=r.head();assert_eq!(raw.len(),165898);
  assert_eq!(TemporalMemristor::restore(&raw,head),Some(r.clone()));
  assert!(r.append(head,[9;32]).is_none());assert_eq!(r.snapshot(),raw);
 }
 #[test]fn stale_and_mutated_history(){
  let mut r=TemporalMemristor::default();let g=r.head();
  r.append(g,[1;32]).unwrap();let h=r.head();assert!(r.append(g,[2;32]).is_none());
  r.append(h,[2;32]).unwrap();let raw=r.snapshot();let head=r.head();
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;assert!(TemporalMemristor::restore(&b,head).is_none())}assert!(TemporalMemristor::restore(&raw[..i],head).is_none())}
  assert!(TemporalMemristor::restore(&raw,h).is_none());assert_eq!(TemporalMemristor::restore(&raw,head),Some(r));
 }
}
