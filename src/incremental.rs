//! Linux/Unix cooperative, append-only publication laboratory.
use crate::{Element,organic::{Channel,Message,HISTORY_MAX,DualCheckpoint}};
pub const ARCHIVE_MAX:usize=3072*100;
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf}};
type R<T>=Result<T,String>;
fn err(e:std::io::Error)->String{format!("HOLD: {e}")}
fn bounded(p:&Path)->R<Vec<u8>>{let mut b=Vec::new();File::open(p).map_err(err)?.take((HISTORY_MAX+1) as u64).read_to_end(&mut b).map_err(err)?;if b.len()>HISTORY_MAX{return Err("HOLD: oversized".into())}Ok(b)}
fn sync_dir(p:&Path)->R<()>{File::open(p).map_err(err)?.sync_all().map_err(err)}
pub struct IncrementalStore{root:PathBuf,channel:Channel,ordinal:usize,poisoned:bool,_lock:File}
impl IncrementalStore{
 pub fn open(root:&Path,keys:[[u8;32];3],expected:[u8;32])->R<Self>{
 let lock=OpenOptions::new().write(true).create_new(true).open(root.join("writer.lock")).map_err(err)?;
 // A failed acquisition/reconciliation deliberately leaves the lock for inspection.
 let mut c=Channel::new(keys).map_err(str::to_owned)?;let mut ordinal=0;
 if root.join("stage").exists(){return Err("HOLD: interrupted publication".into())}
 let mut names=Vec::new();
 for e in fs::read_dir(root).map_err(err)?{let e=e.map_err(err)?;let n=e.file_name().into_string().map_err(|_|"HOLD: filename".to_owned())?;if n=="writer.lock"{continue}if !n.starts_with("delta-")||!n.ends_with(".bin"){return Err("HOLD: unknown file".into())}names.push(n);}
 if names.len()>3072{return Err("HOLD: capacity".into())}names.sort();
 for n in names{ordinal+=1;if n!=format!("delta-{ordinal:04}.bin"){return Err("HOLD: gap".into())}
 let bytes=bounded(&root.join(n))?;if bytes.len()!=100{return Err("HOLD: record length".into())}
 let sender=*crate::ELEMENTS.get(bytes[0] as usize).ok_or("HOLD: sender")?;let receiver=*crate::ELEMENTS.get(bytes[1] as usize).ok_or("HOLD: receiver")?;
 let m=Message{sender,receiver,ordinal:u16::from_be_bytes([bytes[2],bytes[3]]),payload:bytes[4..36].try_into().unwrap(),prior:bytes[36..68].try_into().unwrap(),tag:bytes[68..100].try_into().unwrap()};c.consume(&m).map_err(str::to_owned)?;}
 if c.checkpoint()!=expected{return Err("HOLD: retained checkpoint mismatch".into())}
 Ok(Self{root:root.to_owned(),channel:c,ordinal,poisoned:false,_lock:lock})
 }
 pub fn open_dual(root:&Path,keys:[[u8;32];3],expected:DualCheckpoint)->R<Self>{
 let s=Self::open(root,keys,expected.canonical)?;s.channel.verify_dual(expected).map_err(str::to_owned)?;Ok(s)
 }
 pub fn dual_checkpoint(&self)->DualCheckpoint{self.channel.dual_checkpoint()}
 pub fn snapshot(&self)->Vec<u8>{self.channel.snapshot()}
 pub fn checkpoint(&self)->[u8;32]{self.channel.checkpoint()}
 pub fn issue(&self,e:Element,p:[u8;32])->R<Message>{if self.poisoned{return Err("HOLD: poisoned".into())}self.channel.issue(e,p).map_err(str::to_owned)}
 pub fn rolling_checkpoint(&self)->[u8;32]{self.channel.rolling_checkpoint()}
 pub fn consume(&mut self,m:&Message)->R<[u8;32]>{self.consume_rolling(m)?;Ok(self.checkpoint())}
 pub fn consume_rolling(&mut self,m:&Message)->R<[u8;32]>{
 if self.poisoned{return Err("HOLD: poisoned".into())}
 self.channel.validate(m).map_err(str::to_owned)?;
 self.poisoned=true;let record=m.canonical_record();let bytes=record.as_slice();let stage=self.root.join("stage");let target=self.root.join(format!("delta-{:04}.bin",self.ordinal+1));
 let mut f=OpenOptions::new().write(true).create_new(true).open(&stage).map_err(err)?;f.write_all(bytes).map_err(err)?;f.sync_all().map_err(err)?;
 fs::hard_link(&stage,&target).map_err(err)?;sync_dir(&self.root)?;if bounded(&target)?.as_slice()!=bytes{return Err("HOLD: readback".into())}
 fs::remove_file(&stage).map_err(err)?;sync_dir(&self.root)?;self.channel.consume(m).map_err(str::to_owned)?;self.ordinal+=1;self.poisoned=false;Ok(self.rolling_checkpoint())
 }
 pub fn close(self)->R<()>{if self.poisoned{return Err("HOLD: poisoned".into())}fs::remove_file(self.root.join("writer.lock")).map_err(err)?;sync_dir(&self.root)}
}

#[cfg(test)]
mod tests{
use super::*;use crate::persistence::Store;
const K:[[u8;32];3]=[[1;32],[2;32],[3;32]];
fn fixture(s:&str)->PathBuf{let p=std::env::temp_dir().join(format!("anton-delta-{s}-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();p}
#[test]fn archive_parity(){let p=fixture("old");let q=fixture("new");let initial=Channel::new(K).unwrap().checkpoint();let mut old=Store::open(&p,K,initial).unwrap();let mut new=IncrementalStore::open(&q,K,initial).unwrap();let mut tip=initial;let mut last=None;for n in 0..27{for e in crate::ELEMENTS{let m=old.issue(e,[n;32]).unwrap();tip=old.consume(&m).unwrap();assert_eq!(new.consume(&m).unwrap(),tip);last=Some(m);}}assert_eq!(new.snapshot().len(),8110);old.close().unwrap();new.close().unwrap();let mut reopened=IncrementalStore::open(&q,K,tip).unwrap();assert!(reopened.consume(&last.unwrap()).is_err());assert_eq!(reopened.checkpoint(),tip);reopened.close().unwrap();let total:u64=fs::read_dir(&q).unwrap().map(|e|e.unwrap().metadata().unwrap().len()).sum();assert_eq!(total,8100);fs::remove_dir_all(p).unwrap();fs::remove_dir_all(q).unwrap();}
#[test]fn interrupted_and_gap(){let p=fixture("gap");fs::write(p.join("delta-0002.bin"),[0;100]).unwrap();assert!(IncrementalStore::open(&p,K,Channel::new(K).unwrap().checkpoint()).is_err());assert!(p.join("delta-0002.bin").exists());fs::remove_dir_all(p).unwrap();}
#[test]fn capacity_math(){assert_eq!(ARCHIVE_MAX,307200);assert_eq!(ARCHIVE_MAX+10,HISTORY_MAX);}
}

#[cfg(test)]
mod index_tests{
 use super::*;
 #[test]fn frontier_and_checkpoint_parity(){
 let mut c=Channel::new([[1;32],[2;32],[3;32]]).unwrap();
 use sha2::{Digest,Sha256};
 for n in 0..1024 {for e in crate::ELEMENTS {
 let m=c.issue(e,[(n%256) as u8;32]).unwrap();let before=c.checkpoint();
 assert!(c.validate(&m).is_ok());assert_eq!(before,c.checkpoint());c.consume(&m).unwrap();assert!(c.validate(&m).is_err());
 let bytes=c.snapshot();assert_eq!(&bytes[bytes.len()-100..],m.canonical_record().as_slice());
 let mut h=Sha256::new();h.update(b"ANTON/ORGANIC/HISTORY/2");h.update(&bytes);let expected:[u8;32]=h.finalize().into();assert_eq!(c.checkpoint(),expected);
 }}
 }
}

#[cfg(test)]
mod rolling_store_tests{
 use super::*;
 #[test]fn rolling_publication(){let p=std::env::temp_dir().join(format!("anton-roll-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();let k=[[1;32],[2;32],[3;32]];let mut c=Channel::new(k).unwrap();let mut s=IncrementalStore::open(&p,k,c.checkpoint()).unwrap();for e in crate::ELEMENTS{let m=c.issue(e,[9;32]).unwrap();c.consume(&m).unwrap();assert_eq!(s.consume_rolling(&m).unwrap(),c.rolling_checkpoint());}assert_eq!(s.checkpoint(),c.checkpoint());s.close().unwrap();let s=IncrementalStore::open(&p,k,c.checkpoint()).unwrap();assert_eq!(s.rolling_checkpoint(),c.rolling_checkpoint());s.close().unwrap();fs::remove_dir_all(p).unwrap();}
}

#[cfg(test)]
mod dual_store_tests{
 use super::*;
 #[test]fn dual_reopen_and_interruption(){
 let k=[[1;32],[2;32],[3;32]];let p=std::env::temp_dir().join(format!("anton-dual-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();
 let mut s=IncrementalStore::open_dual(&p,k,Channel::new(k).unwrap().dual_checkpoint()).unwrap();let m=s.issue(Element::Hydrogen,[3;32]).unwrap();s.consume_rolling(&m).unwrap();let tip=s.dual_checkpoint();s.close().unwrap();
 let s=IncrementalStore::open_dual(&p,k,tip).unwrap();s.close().unwrap();
 let mut bad=tip;bad.rolling[0]^=1;assert!(IncrementalStore::open_dual(&p,k,bad).is_err());assert!(p.join("writer.lock").exists());fs::remove_file(p.join("writer.lock")).unwrap();
 fs::write(p.join("stage"),b"interrupted").unwrap();assert!(IncrementalStore::open_dual(&p,k,tip).is_err());assert_eq!(fs::read(p.join("stage")).unwrap(),b"interrupted");fs::remove_dir_all(p).unwrap();
 }
}
