//! SPORE-032: founder-independent evaluation and non-binding collective recommendations.
pub const FOUNDERS:usize=5;
pub const CASES:usize=80;
pub const CONDITIONS:usize=4;
pub const OBSERVATIONS:usize=FOUNDERS*CASES*CONDITIONS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Vote{Support,Oppose,Abstain}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Condition{Independent,Majority,Unanimity,ConflictAbstention}
impl Condition{pub const ALL:[Self;4]=[Self::Independent,Self::Majority,Self::Unanimity,Self::ConflictAbstention];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Recommendation{Support,Oppose,NoRecommendation}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Proposal{pub case_id:u8,pub origin_founder:u8,pub votes:[Vote;5]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observation{
 pub sequence:u32,pub case_id:u8,pub founder:u8,pub condition:Condition,
 pub own_vote:Vote,pub votes:[Vote;5],pub recommendation:Recommendation,
 pub binding:bool,pub founder_authority_preserved:bool,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct ConsensusLedger{records:Vec<Observation>}
fn recommendation(votes:[Vote;5],condition:Condition)->Recommendation{
 let yes=votes.iter().filter(|&&v|v==Vote::Support).count();
 let no=votes.iter().filter(|&&v|v==Vote::Oppose).count();
 let abstain=votes.iter().filter(|&&v|v==Vote::Abstain).count();
 match condition{
  Condition::Independent=>Recommendation::NoRecommendation,
  Condition::Majority=>if yes>=3{Recommendation::Support}else if no>=3{Recommendation::Oppose}else{Recommendation::NoRecommendation},
  Condition::Unanimity=>if yes==5{Recommendation::Support}else if no==5{Recommendation::Oppose}else{Recommendation::NoRecommendation},
  Condition::ConflictAbstention=>if abstain>0|| (yes>0&&no>0){Recommendation::NoRecommendation}else if yes==5{Recommendation::Support}else if no==5{Recommendation::Oppose}else{Recommendation::NoRecommendation},
 }
}
impl ConsensusLedger{
 pub fn records(&self)->&[Observation]{&self.records}
 pub fn len(&self)->usize{self.records.len()}
 /// Append one founder's evaluation. A recommendation is informational only:
 /// it does not alter any vote, repair authority, or founder state.
 pub fn append(&mut self,proposal:Proposal,founder:u8,condition:Condition)->Result<Observation,&'static str>{
  if !(1..=5).contains(&founder)||usize::from(proposal.case_id)>=CASES||!(1..=5).contains(&proposal.origin_founder){return Err("HOLD: proposal or founder bounds")}
  let sequence=u32::try_from(self.records.len()).map_err(|_|"HOLD: sequence exhausted")?;
  if self.records.iter().any(|r|r.case_id==proposal.case_id&&r.founder==founder&&r.condition==condition){return Err("HOLD: duplicate evaluation")}
  let own_vote=proposal.votes[usize::from(founder-1)];
  let rec=recommendation(proposal.votes,condition);
  let row=Observation{sequence,case_id:proposal.case_id,founder,condition,own_vote,votes:proposal.votes,recommendation:rec,binding:false,founder_authority_preserved:true};
  self.records.push(row);Ok(row)
 }
}
pub fn proposal(case_id:u8)->Proposal{
 let pattern=(case_id%4) as usize;
 let votes=match pattern{
  0=>[Vote::Support,Vote::Support,Vote::Support,Vote::Oppose,Vote::Abstain],
  1=>[Vote::Support,Vote::Support,Vote::Oppose,Vote::Oppose,Vote::Abstain],
  2=>[Vote::Support;5],
  _=>[Vote::Oppose;5],
 };
 Proposal{case_id,origin_founder:(case_id%5)+1,votes}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1600_independent_governance_observations(){
  let mut ledger=ConsensusLedger::default();let mut individual=0;let mut majority=0;let mut unanimous=0;let mut conflict=0;
  for case_id in 0..80{let p=proposal(case_id);for condition in Condition::ALL{for founder in 1..=5{
   let r=ledger.append(p,founder,condition).unwrap();assert_eq!(r.sequence,ledger.len() as u32-1);
   assert_eq!(r.own_vote,p.votes[(founder-1)as usize]);assert_eq!(r.votes,p.votes);
   assert!(!r.binding);assert!(r.founder_authority_preserved);
   match condition{Condition::Independent=>{assert_eq!(r.recommendation,Recommendation::NoRecommendation);individual+=1;},Condition::Majority=>{assert_eq!(r.recommendation,recommendation(p.votes,condition));majority+=1;},Condition::Unanimity=>{assert_eq!(r.recommendation,recommendation(p.votes,condition));unanimous+=1;},Condition::ConflictAbstention=>{assert_eq!(r.recommendation,recommendation(p.votes,condition));conflict+=1;}}
  }}}
  assert_eq!(ledger.len(),1600);assert_eq!((individual,majority,unanimous,conflict),(400,400,400,400));
  let mut counts=[[0usize;3];3];
  for r in ledger.records().iter().filter(|r|r.condition!=Condition::Independent){
   let group=match r.condition{Condition::Majority=>0,Condition::Unanimity=>1,Condition::ConflictAbstention=>2,_=>unreachable!()};
   let outcome=match r.recommendation{Recommendation::Support=>0,Recommendation::Oppose=>1,Recommendation::NoRecommendation=>2};counts[group][outcome]+=1;
  }
  assert_eq!(counts,[[200,100,100],[100,100,200],[100,100,200]]);
 }
 #[test]fn majority_and_unanimity_are_distinct(){
  assert_eq!(recommendation([Vote::Support,Vote::Support,Vote::Support,Vote::Oppose,Vote::Abstain],Condition::Majority),Recommendation::Support);
  assert_eq!(recommendation([Vote::Support,Vote::Support,Vote::Support,Vote::Oppose,Vote::Abstain],Condition::Unanimity),Recommendation::NoRecommendation);
  assert_eq!(recommendation([Vote::Support;5],Condition::Unanimity),Recommendation::Support);
  assert_eq!(recommendation([Vote::Oppose;5],Condition::Unanimity),Recommendation::Oppose);
 }
 #[test]fn abstention_and_conflict_do_not_become_fake_consensus(){
  assert_eq!(recommendation([Vote::Support,Vote::Support,Vote::Support,Vote::Support,Vote::Abstain],Condition::ConflictAbstention),Recommendation::NoRecommendation);
  assert_eq!(recommendation([Vote::Support,Vote::Support,Vote::Oppose,Vote::Oppose,Vote::Abstain],Condition::Majority),Recommendation::NoRecommendation);
 }
 #[test]fn duplicate_and_invalid_evaluations_are_atomic(){
  let mut l=ConsensusLedger::default();let p=proposal(4);l.append(p,2,Condition::Majority).unwrap();let before=l.clone();
  assert!(l.append(p,2,Condition::Majority).is_err());assert_eq!(l,before);
  assert!(l.append(p,0,Condition::Majority).is_err());assert_eq!(l,before);
  assert!(l.append(Proposal{case_id:80,..p},1,Condition::Majority).is_err());assert_eq!(l,before);
 }
}
