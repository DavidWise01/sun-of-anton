//! SPORE-034: five-check provenance and custody verification for adjudication evidence.
//! Checks bind synthetic review evidence to retained repair-memory source records.
//! This is not a cryptographic signature verifier or independent external custody service.
use crate::adjudication::{evidence_set,Condition,Evidence};
use crate::adaptive_regeneration::Strategy;
use crate::repair_memory::{RepairMemory,Facet};
pub const FOUNDERS:usize=5;
pub const CASES:usize=80;
pub const CONDITIONS:usize=4;
pub const CHECKS_PER_REVIEW:usize=5;
pub const REVIEWS:usize=FOUNDERS*CASES*CONDITIONS;
pub const CHECK_OBSERVATIONS:usize=REVIEWS*CHECKS_PER_REVIEW;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CheckKind{AuthorIdentity,EventChronology,FingerprintIntegrity,Completeness,OriginalRecordLinkage}
impl CheckKind{pub const ALL:[Self;5]=[Self::AuthorIdentity,Self::EventChronology,Self::FingerprintIntegrity,Self::Completeness,Self::OriginalRecordLinkage];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CheckResult{Pass,DuplicateDetected,Hold}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Check{pub kind:CheckKind,pub result:CheckResult,pub examined:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CustodyReceipt{
 pub sequence:u32,pub reviewer:u8,pub case_id:u8,pub condition:Condition,
 pub source_founders:[u8;5],pub source_sequences:[u32;5],
 pub evidence_digests:[u64;5],pub checks:[Check;5],
 pub binding:bool,pub originals_mutated:bool,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct CustodyLedger{receipts:Vec<CustodyReceipt>}
fn source_sequence(memory:&RepairMemory,e:&Evidence)->Result<u32,&'static str>{
 let strategy=[Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied][usize::from(e.case_id)%4];
 let row=memory.records().iter().find(|r|r.founder==e.founder&&r.ordinal==e.case_id&&r.strategy==strategy&&r.facet==Facet::RepairOutcome).ok_or("HOLD: original repair record missing")?;
 if row.born_at!=u64::from(e.founder)*10{return Err("HOLD: source birth provenance mismatch")}
 Ok(row.sequence)
}
pub fn verify_evidence(memory:&RepairMemory,reviewer:u8,case_id:u8,condition:Condition)->Result<CustodyReceipt,&'static str>{
 if !(1..=5).contains(&reviewer)||usize::from(case_id)>=CASES{return Err("HOLD: reviewer or case bounds")}
 let evidence=evidence_set(case_id,condition)?;
 let mut founders=[0u8;5];let mut refs=[0u32;5];let mut digests=[0u64;5];
 let mut author_ok=true;let mut chronology_ok=true;let mut complete_ok=true;let mut linked=true;
 let mut unique=0usize;let mut seen=[0u64;5];
 for (i,e) in evidence.iter().enumerate(){
  founders[i]=e.founder;digests[i]=e.digest;
  if !(1..=5).contains(&e.founder)||!e.signed{author_ok=false}
  if e.event_tick<u64::from(e.event_sequence)*10+1{chronology_ok=false}
  if !e.complete{complete_ok=false}
  match source_sequence(memory,e){Ok(s)=>refs[i]=s,Err(_)=>linked=false}
  if !seen[..unique].contains(&e.digest){seen[unique]=e.digest;unique+=1;}
 }
 if !linked{return Err("HOLD: original repair record missing or invalid")}
 let duplicate=unique<5;
 let checks=[
  Check{kind:CheckKind::AuthorIdentity,result:if author_ok{CheckResult::Pass}else{CheckResult::Hold},examined:5},
  Check{kind:CheckKind::EventChronology,result:if chronology_ok{CheckResult::Pass}else{CheckResult::Hold},examined:5},
  Check{kind:CheckKind::FingerprintIntegrity,result:if duplicate{CheckResult::DuplicateDetected}else{CheckResult::Pass},examined:5},
  Check{kind:CheckKind::Completeness,result:if complete_ok{CheckResult::Pass}else{CheckResult::Hold},examined:5},
  Check{kind:CheckKind::OriginalRecordLinkage,result:if linked{CheckResult::Pass}else{CheckResult::Hold},examined:5},
 ];
 Ok(CustodyReceipt{sequence:0,reviewer,case_id,condition,source_founders:founders,source_sequences:refs,evidence_digests:digests,checks,binding:false,originals_mutated:false})
}
impl CustodyLedger{
 pub fn receipts(&self)->&[CustodyReceipt]{&self.receipts}
 pub fn len(&self)->usize{self.receipts.len()}
 pub fn append(&mut self,memory:&RepairMemory,reviewer:u8,case_id:u8,condition:Condition)->Result<CustodyReceipt,&'static str>{
  if self.receipts.iter().any(|r|r.reviewer==reviewer&&r.case_id==case_id&&r.condition==condition){return Err("HOLD: duplicate custody receipt")}
  let mut r=verify_evidence(memory,reviewer,case_id,condition)?;
  r.sequence=u32::try_from(self.receipts.len()).map_err(|_|"HOLD: custody sequence exhausted")?;
  self.receipts.push(r);Ok(r)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 use crate::knowledge_sharing::source_memory;
 #[test]fn exhaustive_8000_custody_check_observations(){
  let memory=source_memory().unwrap();assert_eq!(memory.len(),8000);
  let mut ledger=CustodyLedger::default();let mut checks=[0usize;5];let mut results=[[0usize;3];5];
  for reviewer in 1..=5{for case_id in 0..80{for condition in Condition::ALL{
   let r=ledger.append(&memory,reviewer,case_id as u8,condition).unwrap();
   assert_eq!(r.sequence,ledger.len() as u32-1);assert!(!r.binding);assert!(!r.originals_mutated);
   for (i,c) in r.checks.iter().enumerate(){assert_eq!(c.kind,CheckKind::ALL[i]);assert_eq!(c.examined,5);checks[i]+=1;results[i][match c.result{CheckResult::Pass=>0,CheckResult::DuplicateDetected=>1,CheckResult::Hold=>2}]+=1;}
   assert_eq!(r.source_founders,[1,2,3,4,5]);
   for i in 0..5{let source=memory.records().iter().find(|m|m.sequence==r.source_sequences[i]).unwrap();assert_eq!(source.founder,r.source_founders[i]);assert_eq!(source.ordinal,case_id as u8);assert_eq!(source.facet,Facet::RepairOutcome);}
   if condition==Condition::DuplicateObservations{assert_eq!(r.checks[2].result,CheckResult::DuplicateDetected);}
   if condition==Condition::ChronologyDisagreement{assert_eq!(r.checks[1].result,CheckResult::Hold);}
   if condition==Condition::IncompleteEvidence{assert_eq!(r.checks[3].result,CheckResult::Hold);}
   if condition==Condition::ConflictingClaims{assert!(r.checks.iter().all(|c|c.result==CheckResult::Pass));}
  }}}
  assert_eq!(ledger.len(),1600);assert_eq!(checks,[1600;5]);
  assert_eq!(results,[[1600,0,0],[1200,0,400],[1200,400,0],[1200,0,400],[1600,0,0]]);
 }
 #[test]fn source_records_are_never_modified(){
  let memory=source_memory().unwrap();let snapshot=memory.records().to_vec();let mut ledger=CustodyLedger::default();
  for reviewer in 1..=5{ledger.append(&memory,reviewer,17,Condition::DuplicateObservations).unwrap();}
  assert_eq!(memory.records(),snapshot.as_slice());assert_eq!(ledger.len(),5);
 }
 #[test]fn missing_sources_and_duplicate_receipts_hold_atomically(){
  let memory=source_memory().unwrap();let mut ledger=CustodyLedger::default();
  ledger.append(&memory,1,4,Condition::ConflictingClaims).unwrap();let prior=ledger.clone();
  assert!(ledger.append(&memory,1,4,Condition::ConflictingClaims).is_err());assert_eq!(ledger,prior);
  assert!(verify_evidence(&memory,0,0,Condition::ConflictingClaims).is_err());
  assert!(verify_evidence(&memory,1,80,Condition::ConflictingClaims).is_err());
  let empty=RepairMemory::new();assert!(verify_evidence(&empty,1,0,Condition::ConflictingClaims).is_err());
 }
}
