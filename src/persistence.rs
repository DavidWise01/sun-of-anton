//! Linux/Unix cooperative, append-only publication laboratory.
use crate::{Element,organic::{Channel,Message,HISTORY_MAX}};
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf}};
type R<T>=Result<T,String>;
fn err(e:std::io::Error)->String{format!("HOLD: {e}")}
fn bounded(p:&Path)->R<Vec<u8>>{let mut b=Vec::new();File::open(p).map_err(err)?.take((HISTORY_MAX+1) as u64).read_to_end(&mut b).map_err(err)?;if b.len()>HISTORY_MAX{return Err("HOLD: oversized".into())}Ok(b)}
fn sync_dir(p:&Path)->R<()>{File::open(p).map_err(err)?.sync_all().map_err(err)}
pub struct Store{root:PathBuf,keys:[[u8;32];3],channel:Channel,ordinal:usize,poisoned:bool,_lock:File}
impl Store{
 pub fn open(root:&Path,keys:[[u8;32];3],expected:[u8;32])->R<Self>{
 let lock=OpenOptions::new().write(true).create_new(true).open(root.join("writer.lock")).map_err(err)?;
 // A failed acquisition/reconciliation deliberately leaves the lock for inspection.
 let mut c=Channel::new(keys).map_err(str::to_owned)?;let mut ordinal=0;
 if root.join("stage").exists(){return Err("HOLD: interrupted publication".into())}
 let mut names=Vec::new();
 for e in fs::read_dir(root).map_err(err)?{let e=e.map_err(err)?;let n=e.file_name().into_string().map_err(|_|"HOLD: filename".to_owned())?;if n=="writer.lock"{continue}if !n.starts_with("receipt-")||!n.ends_with(".bin"){return Err("HOLD: unknown file".into())}names.push(n);}
 if names.len()>3072{return Err("HOLD: capacity".into())}names.sort();
 for n in names{ordinal+=1;if n!=format!("receipt-{ordinal:04}.bin"){return Err("HOLD: gap".into())}
 let bytes=bounded(&root.join(n))?;let next=Channel::restore(keys,&bytes).map_err(str::to_owned)?;
 let prev=c.snapshot();if bytes.len()!=prev.len()+100||!bytes[10..].starts_with(&prev[10..]){return Err("HOLD: ancestry".into())}c=next;}
 if c.checkpoint()!=expected{return Err("HOLD: retained checkpoint mismatch".into())}
 Ok(Self{root:root.to_owned(),keys,channel:c,ordinal,poisoned:false,_lock:lock})
 }
 pub fn checkpoint(&self)->[u8;32]{self.channel.checkpoint()}
 pub fn issue(&self,e:Element,p:[u8;32])->R<Message>{if self.poisoned{return Err("HOLD: poisoned".into())}self.channel.issue(e,p).map_err(str::to_owned)}
 pub fn consume(&mut self,m:&Message)->R<[u8;32]>{
 if self.poisoned{return Err("HOLD: poisoned".into())}
 let mut next=Channel::restore(self.keys,&self.channel.snapshot()).map_err(str::to_owned)?;next.consume(m).map_err(str::to_owned)?;
 self.poisoned=true;let bytes=next.snapshot();let stage=self.root.join("stage");let target=self.root.join(format!("receipt-{:04}.bin",self.ordinal+1));
 let mut f=OpenOptions::new().write(true).create_new(true).open(&stage).map_err(err)?;f.write_all(&bytes).map_err(err)?;f.sync_all().map_err(err)?;
 fs::hard_link(&stage,&target).map_err(err)?;sync_dir(&self.root)?;if bounded(&target)?!=bytes{return Err("HOLD: readback".into())}
 fs::remove_file(&stage).map_err(err)?;sync_dir(&self.root)?;self.channel=next;self.ordinal+=1;self.poisoned=false;Ok(self.checkpoint())
 }
 pub fn close(self)->R<()>{if self.poisoned{return Err("HOLD: poisoned".into())}fs::remove_file(self.root.join("writer.lock")).map_err(err)?;sync_dir(&self.root)}
}
#[cfg(test)]
mod tests{
 use super::*;const K:[[u8;32];3]=[[1;32],[2;32],[3;32]];
 fn fixture()->PathBuf{let p=std::env::temp_dir().join(format!("anton-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();p}
 fn genesis()->[u8;32]{Channel::new(K).unwrap().checkpoint()}
 #[test]fn reopen_replay(){let p=fixture();let mut s=Store::open(&p,K,genesis()).unwrap();assert!(Store::open(&p,K,genesis()).is_err());let m=s.issue(Element::Hydrogen,[4;32]).unwrap();let tip=s.consume(&m).unwrap();s.close().unwrap();let mut s=Store::open(&p,K,tip).unwrap();assert!(s.consume(&m).is_err());s.close().unwrap();fs::remove_dir_all(p).unwrap();}
 #[test]fn stale_checkpoint(){let p=fixture();let mut s=Store::open(&p,K,genesis()).unwrap();let m=s.issue(Element::Oxygen,[4;32]).unwrap();s.consume(&m).unwrap();s.close().unwrap();assert!(Store::open(&p,K,genesis()).is_err());fs::remove_dir_all(p).unwrap();}
 #[test]fn interrupted_stage(){let p=fixture();fs::write(p.join("stage"),b"partial").unwrap();assert!(Store::open(&p,K,genesis()).is_err());assert_eq!(fs::read(p.join("stage")).unwrap(),b"partial");fs::remove_dir_all(p).unwrap();}
}
