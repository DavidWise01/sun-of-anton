//! SPORE-033: read-only evidence adjudication with immutable provenance.
//! Findings are non-binding interpretations. Original records are never rewritten.
pub const FOUNDERS:usize=5;
pub const CASES:usize=80;
pub const CONDITIONS:usize=4;
pub const REVIEW_OBSERVATIONS:usize=FOUNDERS*CASES*CONDITIONS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Condition{ConflictingClaims,DuplicateObservations,ChronologyDisagreement,IncompleteEvidence}
impl Condition{pub const ALL:[Self;4]=[Self::ConflictingClaims,Self::DuplicateObservations,Self::ChronologyDisagreement,Self::IncompleteEvidence];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Evidence{
 pub case_id:u8,pub founder:u8,pub event_sequence:u16,pub event_tick:u64,
 pub claim:u8,pub digest:u64,pub signed:bool,pub complete:bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Finding{MajoritySupportedClaim,DuplicateSetDetected,ChronologyHold,IncompleteEvidenceHold}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Review{
 pub sequence:u32,pub case_id:u8,pub reviewer:u8,pub condition:Condition,
 pub evidence_count:u8,pub distinct_claims:u8,pub leading_claim:u8,
 pub leading_support:u8,pub dissenting_support:u8,pub unique_digests:u8,
 pub duplicate_count:u8,pub chronology_conflicts:u8,pub incomplete_count:u8,
 pub finding:Finding,pub binding:bool,pub originals_mutated:bool,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct AdjudicationLedger{reviews:Vec<Review>}
pub fn evidence_set(case_id:u8,condition:Condition)->Result<[Evidence;5],&'static str>{
 if usize::from(case_id)>=CASES{return Err("HOLD: case bounds")}
 Ok(core::array::from_fn(|i|{
  let founder=(i+1) as u8;
  let claim=match condition{
   Condition::ConflictingClaims=>if i<3{if case_id%2==0{1}else{2}}else if case_id%2==0{2}else{1},
   _=>1,
  };
  let digest=match condition{
   Condition::DuplicateObservations=>0xA11CE000+u64::from(case_id),
   _=>0xB0000000+u64::from(case_id)*16+i as u64,
  };
  let event_tick=match condition{
   Condition::ChronologyDisagreement=>u64::from(case_id)*10,
   _=>u64::from(case_id)*10+u64::from(founder),
  };
  Evidence{case_id,founder,event_sequence:u16::from(case_id),event_tick,claim,digest,
   signed:true,complete:!(condition==Condition::IncompleteEvidence&&i==4)}
 }))
}
fn summarize(items:[Evidence;5],case_id:u8,condition:Condition,reviewer:u8)->Result<Review,&'static str>{
 if !(1..=5).contains(&reviewer){return Err("HOLD: reviewer identity")}
 if items.iter().any(|e|e.case_id!=case_id||!(1..=5).contains(&e.founder)){return Err("HOLD: evidence provenance")}
 let mut claims=[0u8;5];let mut claim_counts=[0u8;5];let mut unique_claims=0usize;
 for e in items{let ix=usize::from(e.claim);if ix>=5{return Err("HOLD: claim bounds")}if claim_counts[ix]==0{claims[unique_claims]=e.claim;unique_claims+=1;}claim_counts[ix]+=1;}
 let mut best=0u8;let mut leading=0u8;let mut ties=0u8;
 for claim in claims.iter().take(unique_claims){let count=claim_counts[usize::from(*claim)];if count>best{best=count;leading=*claim;ties=1}else if count==best{ties+=1;}}
 let mut unique_digests=0u8;let mut seen=[0u64;5];
 for e in items{if !seen[..usize::from(unique_digests)].contains(&e.digest){seen[usize::from(unique_digests)]=e.digest;unique_digests+=1;}}
 let chronology_conflicts=items.iter().filter(|e|e.event_tick<(u64::from(e.event_sequence)+1)*10).count() as u8;
 let incomplete_count=items.iter().filter(|e|!e.complete||!e.signed).count() as u8;
 let duplicate_count=5-unique_digests;
 let finding=match condition{
  Condition::ConflictingClaims=>if unique_claims>1&&ties==1{Finding::MajoritySupportedClaim}else{Finding::IncompleteEvidenceHold},
  Condition::DuplicateObservations=>if duplicate_count>0{Finding::DuplicateSetDetected}else{Finding::IncompleteEvidenceHold},
  Condition::ChronologyDisagreement=>if chronology_conflicts>0{Finding::ChronologyHold}else{Finding::IncompleteEvidenceHold},
  Condition::IncompleteEvidence=>if incomplete_count>0{Finding::IncompleteEvidenceHold}else{Finding::IncompleteEvidenceHold},
 };
 // No finding can overwrite or repair an original record. Weak evidence blocks a majority conclusion.
 let finding=if incomplete_count>0{Finding::IncompleteEvidenceHold}else if chronology_conflicts>0{Finding::ChronologyHold}else{finding};
 Ok(Review{sequence:0,case_id,reviewer,condition,evidence_count:5,distinct_claims:unique_claims as u8,
  leading_claim:if ties==1{leading}else{0},leading_support:if ties==1{best}else{0},
  dissenting_support:if ties==1{5-best}else{0},unique_digests,duplicate_count,
  chronology_conflicts,incomplete_count,finding,binding:false,originals_mutated:false})
}
impl AdjudicationLedger{
 pub fn records(&self)->&[Review]{&self.reviews}
 pub fn len(&self)->usize{self.reviews.len()}
 pub fn append_review(&mut self,reviewer:u8,case_id:u8,condition:Condition)->Result<Review,&'static str>{
  if self.reviews.iter().any(|r|r.reviewer==reviewer&&r.case_id==case_id&&r.condition==condition){return Err("HOLD: duplicate review")}
  let items=evidence_set(case_id,condition)?;
  let mut review=summarize(items,case_id,condition,reviewer)?;
  review.sequence=u32::try_from(self.reviews.len()).map_err(|_|"HOLD: sequence exhausted")?;
  self.reviews.push(review);Ok(review)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1600_independent_adjudication_reviews(){
  let mut l=AdjudicationLedger::default();let mut counts=[0usize;4];let mut nonbinding=0;let mut unchanged=0;
  let mut findings=[0usize;4];
  for reviewer in 1..=5{for case_id in 0..80{for condition in Condition::ALL{
   let r=l.append_review(reviewer,case_id as u8,condition).unwrap();
   assert_eq!(r.sequence,l.len() as u32-1);assert_eq!(r.reviewer,reviewer);
   assert_eq!(r.evidence_count,5);assert!(!r.binding);nonbinding+=1;
   assert!(!r.originals_mutated);unchanged+=1;counts[condition as usize]+=1;
   findings[match r.finding{Finding::MajoritySupportedClaim=>0,Finding::DuplicateSetDetected=>1,Finding::ChronologyHold=>2,Finding::IncompleteEvidenceHold=>3}]+=1;
   if condition==Condition::ConflictingClaims{assert_eq!((r.distinct_claims,r.leading_support,r.dissenting_support),(2,3,2));assert!(r.leading_claim==1||r.leading_claim==2);}
   if condition==Condition::DuplicateObservations{assert_eq!((r.unique_digests,r.duplicate_count),(1,4));assert_eq!(r.finding,Finding::DuplicateSetDetected);}
   if condition==Condition::ChronologyDisagreement{assert_eq!(r.chronology_conflicts,5);assert_eq!(r.finding,Finding::ChronologyHold);}
   if condition==Condition::IncompleteEvidence{assert_eq!(r.incomplete_count,1);assert_eq!(r.finding,Finding::IncompleteEvidenceHold);}
  }}}
  assert_eq!(l.len(),1600);assert_eq!(counts,[400;4]);assert_eq!((nonbinding,unchanged),(1600,1600));
  assert_eq!(findings,[400,400,400,400]);
 }
 #[test]fn majority_retains_dissent_and_never_rewrites_sources(){
  for case_id in 0..80{let items=evidence_set(case_id,Condition::ConflictingClaims).unwrap();let r=summarize(items,case_id,Condition::ConflictingClaims,1).unwrap();assert_eq!(r.leading_support,3);assert_eq!(r.dissenting_support,2);assert!(!r.binding);assert!(!r.originals_mutated);}
 }
 #[test]fn duplicate_collapsing_does_not_delete_originals(){
  for case_id in 0..80{let items=evidence_set(case_id,Condition::DuplicateObservations).unwrap();assert_eq!(items.len(),5);let r=summarize(items,case_id,Condition::DuplicateObservations,2).unwrap();assert_eq!(r.duplicate_count,4);assert_eq!(r.evidence_count,5);}
 }
 #[test]fn chronological_and_incomplete_evidence_hold(){
  for case_id in 0..80{
   let c=summarize(evidence_set(case_id,Condition::ChronologyDisagreement).unwrap(),case_id,Condition::ChronologyDisagreement,3).unwrap();assert_eq!(c.chronology_conflicts,5);assert_eq!(c.finding,Finding::ChronologyHold);
   let i=summarize(evidence_set(case_id,Condition::IncompleteEvidence).unwrap(),case_id,Condition::IncompleteEvidence,4).unwrap();assert_eq!(i.incomplete_count,1);assert_eq!(i.finding,Finding::IncompleteEvidenceHold);
  }
 }
 #[test]fn duplicate_and_invalid_reviews_are_atomic(){
  let mut l=AdjudicationLedger::default();l.append_review(2,5,Condition::ConflictingClaims).unwrap();let old=l.clone();
  assert!(l.append_review(2,5,Condition::ConflictingClaims).is_err());assert_eq!(l,old);
  assert!(l.append_review(0,5,Condition::ConflictingClaims).is_err());assert_eq!(l,old);
  assert!(l.append_review(2,80,Condition::ConflictingClaims).is_err());assert_eq!(l,old);
 }
}
