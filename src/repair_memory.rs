//! SPORE-030: append-only memory for five-facet repair observations.
//! This is an in-memory symbolic evidence ledger, not durable storage or biological learning.
use crate::adaptive_regeneration::{evaluate,ResultRow,Strategy,NETWORKS,CASES_PER_NETWORK};
pub const FACETS_PER_RESULT:usize=5;
pub const RESULT_CASES:usize=NETWORKS*CASES_PER_NETWORK*4;
pub const EXPECTED_RECORDS:usize=RESULT_CASES*FACETS_PER_RESULT;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Facet{DamageSnapshot,RepairOutcome,RepairCost,ConnectivityOutcome,FounderProvenance}
impl Facet{pub const ALL:[Self;5]=[Self::DamageSnapshot,Self::RepairOutcome,Self::RepairCost,Self::ConnectivityOutcome,Self::FounderProvenance];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MemoryRecord{
 pub sequence:u32,pub founder:u8,pub born_at:u64,pub ordinal:u8,
 pub damaged_segment:u8,pub strategy:Strategy,pub facet:Facet,pub value:u64,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct StrategySummary{pub strategy:Strategy,pub samples:u16,pub successful:u16,pub total_repair_cost:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct RepairMemory{records:Vec<MemoryRecord>}
impl RepairMemory{
 pub fn new()->Self{Self{records:Vec::new()}}
 pub fn records(&self)->&[MemoryRecord]{&self.records}
 pub fn len(&self)->usize{self.records.len()}
 pub fn is_empty(&self)->bool{self.records.is_empty()}
 /// Append exactly five ordered facets for one already-qualified result.
 /// Duplicate case keys and inconsistent result identities are rejected atomically.
 pub fn append_result(&mut self,row:ResultRow,born_at:u64)->Result<[u32;5],&'static str>{
  if !(1..=5).contains(&row.founder)||usize::from(row.ordinal)>=CASES_PER_NETWORK{return Err("HOLD: founder or scenario bounds")}
  if born_at!=u64::from(row.founder)*10||!row.identity_preserved{return Err("HOLD: founder provenance mismatch")}
  if row.before.nodes!=13||row.before.segments!=11||row.before.components!=2{return Err("HOLD: unexpected damaged baseline")}
  let expected=match row.strategy{Strategy::Denied=>!row.accepted, _=>row.accepted};
  if !expected{return Err("HOLD: strategy outcome inconsistent")}
  if self.records.iter().any(|r|r.founder==row.founder&&r.ordinal==row.ordinal&&r.strategy==row.strategy){return Err("HOLD: duplicate repair result")}
  match row.strategy{
   Strategy::Denied=>if row.after!=row.before||row.repair_cost!=0{return Err("HOLD: denial mutated state")},
   _=>if row.after.components!=1{return Err("HOLD: accepted repair is not connected")},
  }
  if row.strategy==Strategy::AlternativePath&&row.after.nodes<=row.before.nodes{return Err("HOLD: detour has no new node")}
  if row.strategy!=Strategy::AlternativePath&&row.strategy!=Strategy::Denied&&row.after.nodes!=13{return Err("HOLD: unexpected node mutation")}
  let key=(u64::from(row.before.nodes)<<24)|(u64::from(row.before.segments)<<16)|(u64::from(row.before.components)<<8)|u64::from(row.before.root_reachable);
  let topology=(u64::from(row.after.nodes)<<24)|(u64::from(row.after.segments)<<16)|(u64::from(row.after.components)<<8)|u64::from(row.after.root_reachable);
  let values=[key,u64::from(row.accepted),u64::from(row.repair_cost),topology,born_at];
  let start=u32::try_from(self.records.len()).map_err(|_|"HOLD: sequence exhausted")?;
  let mut sequences=[0u32;5];
  for (i,facet) in Facet::ALL.into_iter().enumerate(){
   let sequence=start.checked_add(i as u32).ok_or("HOLD: sequence overflow")?;
   self.records.push(MemoryRecord{sequence,founder:row.founder,born_at,ordinal:row.ordinal,damaged_segment:row.damaged_segment,strategy:row.strategy,facet,value:values[i]});
   sequences[i]=sequence;
  }
  Ok(sequences)
 }
 /// Read-only strategy ranking by mean repair cost; denied proposals are excluded.
 /// Ties use a fixed strategy order, never founder age or network size.
 pub fn rank_strategies(&self,founder:u8)->Result<Vec<StrategySummary>,&'static str>{
  if !(1..=5).contains(&founder){return Err("HOLD: founder identity")}
  let mut out=Vec::new();
  for strategy in [Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis]{
   let mut summary=StrategySummary{strategy,samples:0,successful:0,total_repair_cost:0};
   for r in self.records.iter().filter(|r|r.founder==founder&&r.strategy==strategy&&r.facet==Facet::RepairCost){
    summary.samples+=1;summary.total_repair_cost=summary.total_repair_cost.checked_add(r.value as u32).ok_or("HOLD: aggregate overflow")?;
   }
   for r in self.records.iter().filter(|r|r.founder==founder&&r.strategy==strategy&&r.facet==Facet::RepairOutcome){if r.value==1{summary.successful+=1;}}
   if summary.samples>0{out.push(summary)}
  }
  out.sort_by(|a,b|{
   let left=u64::from(a.total_repair_cost)*u64::from(b.samples);
   let right=u64::from(b.total_repair_cost)*u64::from(a.samples);
   left.cmp(&right).then_with(||strategy_rank(a.strategy).cmp(&strategy_rank(b.strategy)))
  });
  Ok(out)
 }
}
fn strategy_rank(s:Strategy)->u8{match s{Strategy::DirectRestore=>0,Strategy::AlternativePath=>1,Strategy::Anastomosis=>2,Strategy::Denied=>3}}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_eight_thousand_append_only_observations(){
  let mut memory=RepairMemory::new();let strategies=[Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied];
  let mut appended=0usize;
  for founder in 1..=5{for ordinal in 0..CASES_PER_NETWORK{for strategy in strategies{
   let row=evaluate(founder,ordinal as u8,strategy).unwrap();let start=memory.len() as u32;
   let seq=memory.append_result(row,u64::from(founder)*10).unwrap();
   assert_eq!(seq,[start,start+1,start+2,start+3,start+4]);
   for (i,facet) in Facet::ALL.into_iter().enumerate(){let r=&memory.records()[start as usize+i];assert_eq!(r.sequence,seq[i]);assert_eq!(r.facet,facet);assert_eq!(r.founder,founder);assert_eq!(r.ordinal,ordinal as u8);assert_eq!(r.strategy,strategy);assert_eq!(r.born_at,u64::from(founder)*10);}
   appended+=5;
  }}}
  assert_eq!(appended,EXPECTED_RECORDS);assert_eq!(memory.len(),8000);
  for founder in 1..=5{let ranked=memory.rank_strategies(founder).unwrap();assert_eq!(ranked.len(),3);assert_eq!(ranked[0].strategy,Strategy::DirectRestore);assert_eq!(ranked[1].strategy,Strategy::Anastomosis);assert_eq!(ranked[2].strategy,Strategy::AlternativePath);assert_eq!(ranked.iter().map(|x|x.samples).sum::<u16>(),240);}
 }
 #[test]fn duplicate_and_invalid_records_are_atomic(){
  let mut m=RepairMemory::new();let r=evaluate(1,0,Strategy::DirectRestore).unwrap();
  m.append_result(r,10).unwrap();let before=m.clone();
  assert!(m.append_result(r,10).is_err());assert_eq!(m,before);
  let mut bad=r;bad.identity_preserved=false;assert!(m.append_result(bad,10).is_err());assert_eq!(m,before);
  assert!(m.append_result(r,11).is_err());assert_eq!(m,before);
  let mut bad=r;bad.accepted=false;assert!(m.append_result(bad,10).is_err());assert_eq!(m,before);
 }
 #[test]fn founder_memories_remain_separate(){
  let mut m=RepairMemory::new();
  for ordinal in 0..80{for strategy in [Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied]{
   let r=evaluate(1,ordinal,strategy).unwrap();m.append_result(r,10).unwrap();
  }}
  assert_eq!(m.rank_strategies(1).unwrap().iter().map(|s|s.samples).sum::<u16>(),240);
  assert!(m.rank_strategies(2).unwrap().is_empty());
  assert!(m.rank_strategies(0).is_err());
 }
}
