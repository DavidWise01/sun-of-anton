use crate::{Element,CAPACITY};
use hmac::{Hmac,Mac};
use sha2::Sha256;
type Tag=Hmac<Sha256>;
#[derive(Clone,Debug)]
pub struct Message { pub sender: Element,pub receiver: Element,pub ordinal:u16,pub payload:[u8;32],pub prior:[u8;32],pub tag:[u8;32] }
fn successor(e:Element)->Element { match e {Element::Hydrogen=>Element::Oxygen,Element::Oxygen=>Element::Nitrogen,Element::Nitrogen=>Element::Hydrogen} }
fn mac(key:&[u8;32],m:&Message)->Tag {
 let mut h=Tag::new_from_slice(key).expect("fixed key");h.update(b"ANTON/ORGANIC/1");h.update(&[m.sender.index() as u8,m.receiver.index() as u8]);h.update(&m.ordinal.to_be_bytes());h.update(&m.payload);h.update(&m.prior);h
}
pub struct Channel { keys:[[u8;32];3], next:[u16;3], heads:[[u8;32];3], history:Vec<Message>, rolling:[u8;32] }
impl Channel {
 pub fn new(keys:[[u8;32];3])->Result<Self,&'static str>{
 if keys.iter().any(|k|*k==[0;32])||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return Err("HOLD: keys")}
 Ok(Self{keys,next:[0;3],heads:[[0;32];3],history:Vec::new(),rolling:rolling_genesis()})
 }
 pub fn issue(&self,sender:Element,payload:[u8;32])->Result<Message,&'static str>{
 let i=sender.index();if self.next[i] as usize>=CAPACITY{return Err("HOLD: capacity")}
 let mut m=Message{sender,receiver:successor(sender),ordinal:self.next[i],payload,prior:self.heads[i],tag:[0;32]};
 m.tag=mac(&self.keys[i],&m).finalize().into_bytes().into();Ok(m)
 }
 pub fn validate(&self,m:&Message)->Result<(),&'static str>{
 let i=m.sender.index();
 if m.receiver!=successor(m.sender)||m.ordinal!=self.next[i]||m.ordinal as usize>=CAPACITY||m.prior!=self.heads[i]{return Err("HOLD: frontier")}
 mac(&self.keys[i],m).verify_slice(&m.tag).map_err(|_|"HOLD: authentication")?;
 Ok(())
 }
 pub fn consume(&mut self,m:&Message)->Result<(),&'static str>{
 self.validate(m)?;let i=m.sender.index();self.rolling=rolling_step(self.rolling,&m.canonical_record());self.history.push(m.clone());self.heads[i]=m.tag;self.next[i]+=1;Ok(())
 }
 pub fn consumed(&self,sender:Element)->u16{self.next[sender.index()]}
}
#[cfg(test)]
mod tests{
 use super::*; use crate::ELEMENTS;
 #[test]fn bounded_channels(){let mut c=Channel::new([[1;32],[2;32],[3;32]]).unwrap();for e in ELEMENTS{for _ in 0..CAPACITY{let m=c.issue(e,[7;32]).unwrap();assert!(c.consume(&m).is_ok());assert!(c.consume(&m).is_err());}assert!(c.issue(e,[7;32]).is_err());}}
 #[test]fn mutation(){let mut c=Channel::new([[1;32],[2;32],[3;32]]).unwrap();let m=c.issue(Element::Hydrogen,[7;32]).unwrap();for field in 0..6{let mut x=m.clone();match field{0=>x.receiver=Element::Nitrogen,1=>x.ordinal=1,2=>x.payload[0]^=1,3=>x.prior[0]^=1,4=>x.tag[0]^=1,_=>x.sender=Element::Oxygen};assert!(c.consume(&x).is_err());assert_eq!(c.consumed(Element::Hydrogen),0);}assert!(c.consume(&m).is_ok());}
 #[test]fn key_separation(){assert!(Channel::new([[1;32],[1;32],[3;32]]).is_err());assert!(Channel::new([[0;32],[2;32],[3;32]]).is_err());}
}

pub const RECORD_BYTES:usize=100;
pub const HISTORY_MAX:usize=10+3*CAPACITY*RECORD_BYTES;
impl Channel {
 pub fn snapshot(&self)->Vec<u8>{
 let mut out=b"ORGAN002".to_vec();out.extend_from_slice(&(self.history.len() as u16).to_be_bytes());
 for m in &self.history{out.extend_from_slice(&m.canonical_record());}
 out
 }
 pub fn restore(keys:[[u8;32];3],bytes:&[u8])->Result<Self,&'static str>{
 if bytes.len()<10||bytes.len()>HISTORY_MAX||&bytes[..8]!=b"ORGAN002"{return Err("HOLD: header")}
 let n=u16::from_be_bytes([bytes[8],bytes[9]]) as usize;
 if n>3*CAPACITY||bytes.len()!=10+n*RECORD_BYTES{return Err("HOLD: length")}
 let mut c=Self::new(keys)?;
 for r in bytes[10..].chunks_exact(RECORD_BYTES){
 let sender=*crate::ELEMENTS.get(r[0] as usize).ok_or("HOLD: sender")?;
 let receiver=*crate::ELEMENTS.get(r[1] as usize).ok_or("HOLD: receiver")?;
 let m=Message{sender,receiver,ordinal:u16::from_be_bytes([r[2],r[3]]),payload:r[4..36].try_into().unwrap(),prior:r[36..68].try_into().unwrap(),tag:r[68..100].try_into().unwrap()};
 c.consume(&m)?;
 } Ok(c)
 }
 pub fn checkpoint(&self)->[u8;32]{use sha2::Digest;let mut h=Sha256::new();h.update(b"ANTON/ORGANIC/HISTORY/2");h.update(b"ORGAN002");h.update((self.history.len() as u16).to_be_bytes());for m in &self.history{h.update(m.canonical_record());}h.finalize().into()}
 pub fn restore_checked(keys:[[u8;32];3],bytes:&[u8],expected:[u8;32])->Result<Self,&'static str>{
 let c=Self::restore(keys,bytes)?;if c.checkpoint()!=expected{return Err("HOLD: checkpoint")}Ok(c)
 }
}
#[cfg(test)]
mod history_tests{
 use super::*;use crate::ELEMENTS;
 const KEYS:[[u8;32];3]=[[1;32],[2;32],[3;32]];
 #[test]fn full_restore_and_replay(){
 let mut c=Channel::new(KEYS).unwrap();let mut messages=Vec::new();
 for n in 0..CAPACITY{for e in ELEMENTS{let m=c.issue(e,[(n%256) as u8;32]).unwrap();c.consume(&m).unwrap();messages.push(m);}}
 let bytes=c.snapshot();assert_eq!(bytes.len(),HISTORY_MAX);
 let mut r=Channel::restore_checked(KEYS,&bytes,c.checkpoint()).unwrap();
 for m in messages{assert!(r.consume(&m).is_err());}
 assert_eq!(r.snapshot(),bytes);
 }
 #[test]fn continuation(){let mut c=Channel::new(KEYS).unwrap();let m=c.issue(Element::Hydrogen,[4;32]).unwrap();c.consume(&m).unwrap();let mut r=Channel::restore(KEYS,&c.snapshot()).unwrap();assert!(r.consume(&m).is_err());let next=c.issue(Element::Hydrogen,[5;32]).unwrap();c.consume(&next).unwrap();r.consume(&next).unwrap();assert_eq!(r.snapshot(),c.snapshot());}
 #[test]fn tamper_and_truncation(){let mut c=Channel::new(KEYS).unwrap();let m=c.issue(Element::Hydrogen,[4;32]).unwrap();c.consume(&m).unwrap();let b=c.snapshot();for i in 0..b.len(){let mut x=b.clone();x[i]^=1;assert!(Channel::restore(KEYS,&x).is_err());assert!(Channel::restore(KEYS,&b[..i]).is_err());}assert!(Channel::restore_checked(KEYS,&b,[0;32]).is_err());assert!(Channel::restore([[9;32],[2;32],[3;32]],&b).is_err());}
}

impl Message {
 pub fn canonical_record(&self)->[u8;100]{
 let mut r=[0;100];r[0]=self.sender.index() as u8;r[1]=self.receiver.index() as u8;
 r[2..4].copy_from_slice(&self.ordinal.to_be_bytes());r[4..36].copy_from_slice(&self.payload);r[36..68].copy_from_slice(&self.prior);r[68..100].copy_from_slice(&self.tag);r
 }
}

pub fn rolling_genesis()->[u8;32]{use sha2::Digest;Sha256::digest(b"ANTON/ORGANIC/ROLLING/6/GENESIS").into()}
pub fn rolling_step(prior:[u8;32],record:&[u8;100])->[u8;32]{use sha2::Digest;let mut h=Sha256::new();h.update(b"ANTON/ORGANIC/ROLLING/6");h.update(prior);h.update(record);h.finalize().into()}
impl Channel {
 pub fn rolling_checkpoint(&self)->[u8;32]{self.rolling}
 pub fn verify_rolling(&self,expected:[u8;32])->Result<(),&'static str>{if self.rolling!=expected{return Err("HOLD: rolling checkpoint")}Ok(())}
}
#[cfg(test)]
mod rolling_tests {
 use super::*;const K:[[u8;32];3]=[[1;32],[2;32],[3;32]];
 #[test]fn full_frontier(){let mut c=Channel::new(K).unwrap();let mut r=rolling_genesis();for n in 0..CAPACITY{for e in crate::ELEMENTS{let m=c.issue(e,[(n%256)as u8;32]).unwrap();r=rolling_step(r,&m.canonical_record());c.consume(&m).unwrap();assert_eq!(c.rolling_checkpoint(),r);assert!(c.consume(&m).is_err());assert_eq!(c.rolling_checkpoint(),r);}}let restored=Channel::restore(K,&c.snapshot()).unwrap();assert_eq!(restored.rolling_checkpoint(),r);assert_eq!(restored.checkpoint(),c.checkpoint());}
 #[test]fn global_order(){let mut a=Channel::new(K).unwrap();let mut b=Channel::new(K).unwrap();let h=a.issue(Element::Hydrogen,[1;32]).unwrap();let o=a.issue(Element::Oxygen,[2;32]).unwrap();a.consume(&h).unwrap();a.consume(&o).unwrap();b.consume(&o).unwrap();b.consume(&h).unwrap();assert_ne!(a.rolling_checkpoint(),b.rolling_checkpoint());assert!(b.verify_rolling(a.rolling_checkpoint()).is_err());}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DualCheckpoint {pub count:u16,pub canonical:[u8;32],pub rolling:[u8;32]}
impl Channel {
 pub fn dual_checkpoint(&self)->DualCheckpoint{DualCheckpoint{count:self.history.len() as u16,canonical:self.checkpoint(),rolling:self.rolling_checkpoint()}}
 pub fn verify_dual(&self,expected:DualCheckpoint)->Result<(),&'static str>{
 if self.history.len()!=expected.count as usize{return Err("HOLD: count")}
 if self.checkpoint()!=expected.canonical{return Err("HOLD: canonical")}
 self.verify_rolling(expected.rolling)
 }
 pub fn restore_dual(keys:[[u8;32];3],bytes:&[u8],expected:DualCheckpoint)->Result<Self,&'static str>{
 let c=Self::restore(keys,bytes)?;c.verify_dual(expected)?;Ok(c)
 }
}
#[cfg(test)]
mod dual_tests{
 use super::*;const K:[[u8;32];3]=[[1;32],[2;32],[3;32]];
 #[test]fn bitwise_commitment_rejection(){
 let mut c=Channel::new(K).unwrap();for e in crate::ELEMENTS{let m=c.issue(e,[7;32]).unwrap();c.consume(&m).unwrap();}
 let bytes=c.snapshot();let d=c.dual_checkpoint();assert!(Channel::restore_dual(K,&bytes,d).is_ok());
 for bit in 0..256{let mut x=d;x.canonical[bit/8]^=1<<(bit%8);assert!(Channel::restore_dual(K,&bytes,x).is_err());let mut x=d;x.rolling[bit/8]^=1<<(bit%8);assert!(Channel::restore_dual(K,&bytes,x).is_err());}
 for bit in 0..16{let mut x=d;x.count^=1<<bit;assert!(Channel::restore_dual(K,&bytes,x).is_err());}
 }
 #[test]fn reordered_and_stale(){
 let mut a=Channel::new(K).unwrap();let mut b=Channel::new(K).unwrap();let empty=a.snapshot();let h=a.issue(Element::Hydrogen,[1;32]).unwrap();let o=a.issue(Element::Oxygen,[2;32]).unwrap();
 a.consume(&h).unwrap();let prefix=a.snapshot();let stale=a.dual_checkpoint();a.consume(&o).unwrap();b.consume(&o).unwrap();b.consume(&h).unwrap();
 let d=a.dual_checkpoint();assert!(Channel::restore_dual(K,&b.snapshot(),d).is_err());assert!(Channel::restore_dual(K,&prefix,d).is_err());assert!(Channel::restore_dual(K,&empty,d).is_err());assert!(Channel::restore_dual(K,&a.snapshot(),stale).is_err());
 }
}
