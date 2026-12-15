//! SPORE-028: bounded structural damage and identity-preserving repair.
 //! Symbolic five-founder lattice model; not a biological simulation.
use crate::branching::ROOT;
pub const NETWORKS:usize=5;
pub const SCENARIOS_PER_NETWORK:usize=80;
pub const SEGMENTS:usize=12;
pub const OBSERVATIONS:usize=NETWORKS*SCENARIOS_PER_NETWORK*3;
const EDGES:[(u16,u16);SEGMENTS]=[
 (84,85),(85,86),(86,87),(87,88),
 (85,72),(85,98),(86,73),(86,99),
 (87,74),(87,100),(88,75),(88,101),
];
const NODES:[u16;13]=[84,85,86,87,88,72,98,73,99,74,100,75,101];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observation{pub components:u8,pub reachable:u8,pub nodes:u8,pub segments:u8}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NetworkState{pub founder:u8,pub born_at:u64,pub root:u16,nodes:[u16;13],edges:Vec<(u16,u16)>}
impl NetworkState{
 pub fn genesis(founder:u8,born_at:u64)->Result<Self,&'static str>{
  if !(1..=5).contains(&founder){return Err("HOLD: founder identity")}
  Ok(Self{founder,born_at,root:ROOT,nodes:NODES,edges:EDGES.to_vec()})
 }
 pub fn segments(&self)->&[(u16,u16)]{&self.edges}
 pub fn observe(&self)->Observation{
  let mut reached=vec![self.root];let mut changed=true;
  while changed{changed=false;for &(a,b) in &self.edges{
   if reached.contains(&a)&&!reached.contains(&b){reached.push(b);changed=true}
   if reached.contains(&b)&&!reached.contains(&a){reached.push(a);changed=true}
  }}
  let mut remaining:Vec<u16>=self.nodes.iter().copied().collect();let mut components=0u8;
  while let Some(seed)=remaining.first().copied(){
   components+=1;let mut group=vec![seed];let mut grew=true;
   while grew{grew=false;for &(a,b) in &self.edges{
    if group.contains(&a)&&!group.contains(&b){group.push(b);grew=true}
    if group.contains(&b)&&!group.contains(&a){group.push(a);grew=true}
   }}
   remaining.retain(|n|!group.contains(n));
  }
  Observation{components,reachable:reached.len() as u8,nodes:self.nodes.len() as u8,segments:self.edges.len() as u8}
 }
 pub fn damage(&self,segment:usize)->Result<Self,&'static str>{
  if segment>=self.edges.len(){return Err("HOLD: segment index")}
  let mut next=self.clone();next.edges.remove(segment);Ok(next)
 }
 pub fn repair(&self,segment:usize,original:(u16,u16))->Result<Self,&'static str>{
  if segment>SEGMENTS||self.edges.contains(&original){return Err("HOLD: invalid repair position")}
  if !self.nodes.contains(&original.0)||!self.nodes.contains(&original.1){return Err("HOLD: repair endpoint missing")}
  let mut next=self.clone();next.edges.insert(segment,original);Ok(next)
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Case{pub founder:u8,pub ordinal:u8,pub damaged_segment:u8,pub original:(u16,u16)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CaseResult{pub case:Case,pub intact:Observation,pub damaged:Observation,pub regenerated:Observation}
pub fn case(founder:u8,ordinal:u8)->Result<CaseResult,&'static str>{
 if !(1..=5).contains(&founder)||usize::from(ordinal)>=SCENARIOS_PER_NETWORK{return Err("HOLD: scenario bounds")}
 let intact=NetworkState::genesis(founder,u64::from(founder)*10)?;
 let segment=(usize::from(ordinal)*7+usize::from(founder)*3)%SEGMENTS;
 let original=EDGES[segment];let damaged=intact.damage(segment)?;
 let regenerated=damaged.repair(segment,original)?;
 Ok(CaseResult{case:Case{founder,ordinal,damaged_segment:segment as u8,original},intact:intact.observe(),damaged:damaged.observe(),regenerated:regenerated.observe()})
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1200_stage_observations(){
  let(mut cases,mut observations,mut intact_ok,mut damage_split,mut regenerated_ok)=(0,0,0,0,0);
  for founder in 1..=5{for ordinal in 0..SCENARIOS_PER_NETWORK{
   let r=case(founder,ordinal as u8).unwrap();cases+=1;observations+=3;
   assert_eq!(r.case.founder,founder);assert_eq!(r.case.ordinal,ordinal as u8);
   assert_eq!((r.intact.nodes,r.intact.segments,r.intact.components,r.intact.reachable),(13,12,1,13));intact_ok+=1;
   assert_eq!(r.damaged.nodes,13);assert_eq!(r.damaged.segments,11);
   assert_eq!(r.damaged.components,2);assert!(r.damaged.reachable<13);damage_split+=1;
   assert_eq!(r.regenerated,r.intact);regenerated_ok+=1;
  }}
  assert_eq!(cases,400);assert_eq!(observations,1200);
  assert_eq!((intact_ok,damage_split,regenerated_ok),(400,400,400));
 }
 #[test]fn founder_identity_and_history_preserved(){
  for founder in 1..=5{let intact=NetworkState::genesis(founder,founder as u64*10).unwrap();let damaged=intact.damage(0).unwrap();let repaired=damaged.repair(0,EDGES[0]).unwrap();
   for n in [&damaged,&repaired]{assert_eq!(n.founder,founder);assert_eq!(n.born_at,intact.born_at);assert_eq!(n.root,intact.root);assert_eq!(n.nodes,intact.nodes);}
  }
 }
 #[test]fn reject_invalid_damage_and_repair(){
  let n=NetworkState::genesis(1,10).unwrap();
  assert!(n.damage(SEGMENTS).is_err());assert!(NetworkState::genesis(0,0).is_err());
  let d=n.damage(0).unwrap();assert!(d.repair(0,(84,85)).is_ok());
  assert!(d.repair(0,(85,86)).is_err());assert!(d.repair(99,(84,85)).is_err());
  let mut missing=d.clone();missing.nodes[0]=0;assert!(missing.repair(0,(84,85)).is_err());
 }
}
