//! SPORE-031: intergenerational knowledge sharing with retained provenance.
//! The source repair memory is read-only; this module stores attributed access receipts.
use crate::adaptive_regeneration::{evaluate,Strategy};
use crate::repair_memory::{RepairMemory,MemoryRecord,Facet};
pub const FOUNDERS:usize=5;
pub const CASES_PER_FOUNDER:usize=80;
pub const CONDITIONS:usize=4;
pub const OBSERVATIONS:usize=FOUNDERS*CASES_PER_FOUNDER*CONDITIONS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Condition{Private,ReadOnlyShared,AttributedInheritance,UnattributedInheritance}
impl Condition{pub const ALL:[Self;4]=[Self::Private,Self::ReadOnlyShared,Self::AttributedInheritance,Self::UnattributedInheritance];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AccessObservation{
 pub sequence:u32,pub receiver:u8,pub source_founder:u8,pub ordinal:u8,
 pub condition:Condition,pub source_sequence:u32,pub accepted:bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct InheritanceReceipt{
 pub sequence:u32,pub receiver:u8,pub original_founder:u8,
 pub original_sequence:u32,pub ordinal:u8,pub strategy:Strategy,pub facet:Facet,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct KnowledgeLedger{
 observations:Vec<AccessObservation>,
 inherited:Vec<InheritanceReceipt>,
}
impl KnowledgeLedger{
 pub fn observations(&self)->&[AccessObservation]{&self.observations}
 pub fn inherited(&self)->&[InheritanceReceipt]{&self.inherited}
 pub fn len(&self)->usize{self.observations.len()}
 pub fn inherited_len(&self)->usize{self.inherited.len()}
 fn source_record<'a>(memory:&'a RepairMemory,founder:u8,ordinal:u8,strategy:Strategy)->Option<&'a MemoryRecord>{
  memory.records().iter().find(|r|r.founder==founder&&r.ordinal==ordinal&&r.strategy==strategy&&r.facet==Facet::RepairOutcome)
 }
 /// Observe one source record under a policy. Attributed inheritance copies only
 /// a provenance receipt; it never changes the source memory or founder identity.
 pub fn observe(&mut self,memory:&RepairMemory,receiver:u8,ordinal:u8,condition:Condition)->Result<AccessObservation,&'static str>{
  if !(1..=5).contains(&receiver)||usize::from(ordinal)>=CASES_PER_FOUNDER{return Err("HOLD: receiver or case bounds")}
  let strategy=[Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied][usize::from(ordinal)%4];
  let source=match condition{
   Condition::Private=>receiver,
   Condition::ReadOnlyShared|Condition::UnattributedInheritance=>if receiver==1{2}else{1},
   Condition::AttributedInheritance=>{if receiver==1{return Err("HOLD: oldest founder has no older predecessor")}1},
  };
  let record=Self::source_record(memory,source,ordinal,strategy).ok_or("HOLD: source observation missing")?;
  if condition==Condition::UnattributedInheritance{return Err("HOLD: provenance-free inheritance forbidden")}
  if condition==Condition::Private&&source!=receiver{return Err("HOLD: private boundary")}
  let source_sequence=record.sequence;
  let sequence=u32::try_from(self.observations.len()).map_err(|_|"HOLD: observation sequence exhausted")?;
  let accepted=true;
  let observation=AccessObservation{sequence,receiver,source_founder:source,ordinal,condition,source_sequence,accepted};
  if condition==Condition::AttributedInheritance{
   let receipt_sequence=u32::try_from(self.inherited.len()).map_err(|_|"HOLD: inheritance sequence exhausted")?;
   self.inherited.push(InheritanceReceipt{sequence:receipt_sequence,receiver,original_founder:record.founder,original_sequence:record.sequence,ordinal,strategy:record.strategy,facet:record.facet});
  }
  self.observations.push(observation);
  Ok(observation)
 }
}
/// Build the SPORE-030 source memory in founder / case / strategy order.
pub fn source_memory()->Result<RepairMemory,&'static str>{
 let mut memory=RepairMemory::new();
 for founder in 1..=5{for ordinal in 0..CASES_PER_FOUNDER{
  for strategy in [Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied]{
   let row=evaluate(founder,ordinal as u8,strategy)?;
   memory.append_result(row,u64::from(founder)*10)?;
  }
 }}
 Ok(memory)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1600_knowledge_access_observations(){
  let memory=source_memory().unwrap();assert_eq!(memory.len(),8000);
  let mut ledger=KnowledgeLedger::default();
  let mut accepted=[0usize;4];let mut denied=0usize;
  for receiver in 1..=5{for condition in Condition::ALL{for ordinal in 0..80{
   let should_deny=condition==Condition::UnattributedInheritance||(condition==Condition::AttributedInheritance&&receiver==1);
   if should_deny{let before=ledger.clone();assert!(ledger.observe(&memory,receiver,ordinal as u8,condition).is_err());assert_eq!(ledger,before);denied+=1;}
   else{
    let inherited_before=ledger.inherited_len();
    let row=ledger.observe(&memory,receiver,ordinal as u8,condition).unwrap();assert!(row.accepted);accepted[condition as usize]+=1;
    let source=memory.records().iter().find(|r|r.sequence==row.source_sequence).unwrap();
    assert_eq!(source.founder,row.source_founder);assert_eq!(source.ordinal,ordinal as u8);
    if condition==Condition::Private{assert_eq!(row.source_founder,receiver);}
    if condition==Condition::ReadOnlyShared{assert_ne!(row.source_founder,receiver);assert_eq!(ledger.inherited_len(),inherited_before);}
    if condition==Condition::AttributedInheritance{assert!(row.source_founder<receiver);let receipt=ledger.inherited().last().unwrap();assert_eq!(receipt.receiver,receiver);assert_eq!(receipt.original_founder,row.source_founder);assert_eq!(receipt.original_sequence,row.source_sequence);}
   }
  }}}
  assert_eq!(accepted,[400,400,320,0]);assert_eq!(denied,480);
  assert_eq!(ledger.len(),1120);assert_eq!(ledger.inherited_len(),320);
  assert_eq!(memory.len(),8000);
 }
 #[test]fn attribution_cannot_be_erased_or_reassigned(){
  let memory=source_memory().unwrap();let mut ledger=KnowledgeLedger::default();
  let before=memory.records().to_vec();
  for f in 1..=5{for o in 0..80{
   if f==1{let prior=ledger.clone();assert!(ledger.observe(&memory,f,o,Condition::AttributedInheritance).is_err());assert_eq!(ledger,prior);}
   else{ledger.observe(&memory,f,o,Condition::AttributedInheritance).unwrap();}
  }}
  assert_eq!(memory.records(),before.as_slice());
  for r in ledger.inherited(){assert!(r.original_founder<r.receiver);assert!(r.original_founder>=1&&r.original_founder<=5);}
  assert_eq!(ledger.inherited_len(),320);
 }
 #[test]fn private_shared_and_invalid_boundaries(){
  let memory=source_memory().unwrap();let mut ledger=KnowledgeLedger::default();
  let a=ledger.observe(&memory,3,7,Condition::Private).unwrap();
  assert_eq!(a.source_founder,3);
  let b=ledger.observe(&memory,3,7,Condition::ReadOnlyShared).unwrap();
  assert_eq!(b.source_founder,1);
  assert!(ledger.observe(&memory,0,0,Condition::Private).is_err());
  assert!(ledger.observe(&memory,6,0,Condition::Private).is_err());
  assert!(ledger.observe(&memory,1,80,Condition::Private).is_err());
 }
}
