//! Observation-only inspection of a quiescent, trusted incremental archive.
//! No lock acquisition, reclamation, publication or deletion.
use crate::{organic::{Channel,DualCheckpoint,Message},ELEMENTS,CAPACITY};
use std::{fs::{self,File},io::Read,path::Path};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Stage {Absent,Partial,Oversized,DuplicateTip,ValidSuccessor,Conflict}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Anchor {Exact,Extended,Conflict}
#[derive(Debug,PartialEq,Eq)]
pub struct Observation {pub lock_present:bool,pub published:DualCheckpoint,pub anchor:Anchor,pub stage:Stage}
type R<T>=Result<T,String>;
fn read(p:&Path)->R<Vec<u8>>{
 if !fs::symlink_metadata(p).map_err(|e|e.to_string())?.file_type().is_file(){return Err("HOLD: nonregular evidence".into())}
 let mut b=Vec::new();File::open(p).map_err(|e|e.to_string())?.take(101).read_to_end(&mut b).map_err(|e|e.to_string())?;Ok(b)
}
fn decode(r:&[u8])->R<Message>{
 if r.len()!=100{return Err("HOLD: record length".into())}
 Ok(Message{sender:*ELEMENTS.get(r[0] as usize).ok_or("HOLD: sender")?,receiver:*ELEMENTS.get(r[1] as usize).ok_or("HOLD: receiver")?,ordinal:u16::from_be_bytes([r[2],r[3]]),payload:r[4..36].try_into().unwrap(),prior:r[36..68].try_into().unwrap(),tag:r[68..100].try_into().unwrap()})
}
pub fn inspect(root:&Path,keys:[[u8;32];3],expected:DualCheckpoint)->R<Observation>{
 let mut names=Vec::new();let mut lock=false;let mut staged=false;
 for entry in fs::read_dir(root).map_err(|e|e.to_string())?{
 let e=entry.map_err(|e|e.to_string())?;let name=e.file_name().into_string().map_err(|_|"HOLD: filename")?;
 if !e.file_type().map_err(|e|e.to_string())?.is_file(){return Err("HOLD: nonregular evidence".into())}
 match name.as_str(){"writer.lock"=>lock=true,"stage"=>staged=true,_=>{if !name.starts_with("delta-")||!name.ends_with(".bin"){return Err("HOLD: unknown evidence".into())}names.push(name);if names.len()>3*CAPACITY{return Err("HOLD: capacity".into())}}}
 }
 names.sort();let mut c=Channel::new(keys).map_err(str::to_owned)?;
 let mut anchored=expected.count==0&&c.verify_dual(expected).is_ok();let mut last=Vec::new();
 for (i,name) in names.iter().enumerate(){if *name!=format!("delta-{:04}.bin",i+1){return Err("HOLD: ordinal gap".into())}
 last=read(&root.join(name))?;c.consume(&decode(&last)?).map_err(str::to_owned)?;
 if i+1==expected.count as usize{anchored=c.verify_dual(expected).is_ok();}
 }
 let published=c.dual_checkpoint();
 let anchor=if !anchored{Anchor::Conflict}else if published==expected{Anchor::Exact}else{Anchor::Extended};
 let stage=if !staged{Stage::Absent}else{let b=read(&root.join("stage"))?;match b.len(){0..=99=>Stage::Partial,101.. =>Stage::Oversized,_=>{if !last.is_empty()&&b==last{Stage::DuplicateTip}else if decode(&b).and_then(|m|c.validate(&m).map_err(str::to_owned)).is_ok(){Stage::ValidSuccessor}else{Stage::Conflict}}}};
 Ok(Observation{lock_present:lock,published,anchor,stage})
}
#[cfg(test)]
mod tests{
 use super::*;use crate::Element;
 const K:[[u8;32];3]=[[1;32],[2;32],[3;32]];
 fn fixture()->std::path::PathBuf{let p=std::env::temp_dir().join(format!("anton-inspect-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();p}
 #[test]fn stage_classifications(){let p=fixture();let mut c=Channel::new(K).unwrap();let old=c.dual_checkpoint();let m=c.issue(Element::Hydrogen,[1;32]).unwrap();let r=m.canonical_record();assert_eq!(inspect(&p,K,old).unwrap().stage,Stage::Absent);
 for n in 0..100{fs::write(p.join("stage"),&r[..n]).unwrap();assert_eq!(inspect(&p,K,old).unwrap().stage,Stage::Partial);assert_eq!(fs::read(p.join("stage")).unwrap(),r[..n]);}
 fs::write(p.join("stage"),[0;101]).unwrap();assert_eq!(inspect(&p,K,old).unwrap().stage,Stage::Oversized);
 fs::write(p.join("stage"),r).unwrap();assert_eq!(inspect(&p,K,old).unwrap().stage,Stage::ValidSuccessor);
 fs::write(p.join("delta-0001.bin"),r).unwrap();c.consume(&m).unwrap();let tip=c.dual_checkpoint();let o=inspect(&p,K,old).unwrap();assert_eq!(o.anchor,Anchor::Extended);assert_eq!(o.stage,Stage::DuplicateTip);assert_eq!(o.published,tip);
 let mut bad=r;bad[99]^=1;fs::write(p.join("stage"),bad).unwrap();fs::write(p.join("writer.lock"),b"retained").unwrap();let o=inspect(&p,K,tip).unwrap();assert_eq!(o.stage,Stage::Conflict);assert_eq!(o.anchor,Anchor::Exact);assert!(o.lock_present);assert_eq!(fs::read(p.join("writer.lock")).unwrap(),b"retained");assert_eq!(fs::read(p.join("stage")).unwrap(),bad);fs::remove_dir_all(p).unwrap();}
 #[test]fn stale_anchor_and_gap(){let p=fixture();let c=Channel::new(K).unwrap();let mut d=c.dual_checkpoint();d.rolling[0]^=1;assert_eq!(inspect(&p,K,d).unwrap().anchor,Anchor::Conflict);fs::write(p.join("delta-0002.bin"),[0;100]).unwrap();assert!(inspect(&p,K,d).is_err());assert!(!p.join("writer.lock").exists());fs::remove_dir_all(p).unwrap();}
}
