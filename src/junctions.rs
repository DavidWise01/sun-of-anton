//! SPORE-024: explicit cross-network anastomosis without merging founder identity.
//! Junctions are a separate relationship layer; this is a symbolic model, not biology.
use crate::mycelium::Mycelium;
pub const NETWORKS:usize=5;
pub const CONTACT_SITES:[u16;8]=[84,85,86,87,88,72,98,73];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Proposal{pub founder_a:u8,pub founder_b:u8,pub site:u16,pub consent:[bool;2]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Junction{pub founder_a:u8,pub founder_b:u8,pub site:u16,pub tick:u64}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct JunctionLedger{junctions:Vec<Junction>}
impl JunctionLedger{
 pub fn records(&self)->&[Junction]{&self.junctions}
 pub fn len(&self)->usize{self.junctions.len()}
 pub fn is_empty(&self)->bool{self.junctions.is_empty()}
 pub fn connect(&mut self,networks:&[Mycelium;NETWORKS],proposal:Proposal,tick:u64)->Result<Junction,&'static str>{
  let (a,b)=(proposal.founder_a,proposal.founder_b);
  if !(1..=5).contains(&a)||!(1..=5).contains(&b)||a==b{return Err("HOLD: distinct founder identities required")}
  if !CONTACT_SITES.contains(&proposal.site){return Err("HOLD: unqualified contact site")}
  if proposal.consent!=[true,true]{return Err("HOLD: bilateral consent required")}
  let na=networks.iter().find(|n|n.founder==a).ok_or("HOLD: founder A absent")?;
  let nb=networks.iter().find(|n|n.founder==b).ok_or("HOLD: founder B absent")?;
  if !na.has_node(proposal.site)||!nb.has_node(proposal.site){return Err("HOLD: both hyphal endpoints must exist")}
  let (lo,hi)=if a<b{(a,b)}else{(b,a)};
  if self.junctions.iter().any(|j|j.founder_a==lo&&j.founder_b==hi&&j.site==proposal.site){return Err("HOLD: duplicate junction")}
  let record=Junction{founder_a:lo,founder_b:hi,site:proposal.site,tick};
  self.junctions.push(record);Ok(record)
 }
 /// Count connected founder groups using only admitted cross-network junctions.
 pub fn founder_components(&self)->u8{
  let mut p=[1u8,2,3,4,5];
  fn root(p:&[u8;5],mut i:usize)->usize{while usize::from(p[i]-1)!=i{i=usize::from(p[i]-1)}i}
  for j in &self.junctions{let a=usize::from(j.founder_a-1);let b=usize::from(j.founder_b-1);let ra=root(&p,a);let rb=root(&p,b);p[ra]=p[rb];}
  (0..5).filter(|&i|(0..i).all(|k|root(&p,k)!=root(&p,i))).count() as u8
 }
}
#[cfg(test)]mod tests{
 use super::*;use crate::branching::execute;
 fn layers()->[Mycelium;5]{core::array::from_fn(|i|execute((i+1)as u8,(i as u64)*10,255).unwrap().network)}
 #[test]fn all_160_directed_pair_site_attempts(){
  let nets=layers();let mut ledger=JunctionLedger::default();let mut accepted=0;let mut duplicates=0;
  for a in 1..=5{for b in a+1..=5{for &site in &CONTACT_SITES{
   let p=Proposal{founder_a:a,founder_b:b,site,consent:[true,true]};
   assert!(ledger.connect(&nets,p,100+u64::from(site)).is_ok());accepted+=1;
  }}}
  assert_eq!(accepted,80);
  for a in 1..=5{for b in a+1..=5{for &site in &CONTACT_SITES{
   let p=Proposal{founder_a:b,founder_b:a,site,consent:[true,true]};
   assert!(ledger.connect(&nets,p,999).is_err());duplicates+=1;
  }}}
  assert_eq!(duplicates,80);assert_eq!(ledger.len(),80);
  assert_eq!(ledger.founder_components(),1);
 }
 #[test]fn consent_identity_and_endpoint_gates(){
  let nets=layers();let mut l=JunctionLedger::default();
  let p=Proposal{founder_a:1,founder_b:2,site:84,consent:[true,false]};
  assert!(l.connect(&nets,p,1).is_err());assert!(l.is_empty());
  assert!(l.connect(&nets,Proposal{consent:[true,true],..p},1).is_ok());
  assert!(l.connect(&nets,Proposal{founder_a:2,founder_b:1,site:84,consent:[true,true]},2).is_err());
  for p in [
   Proposal{founder_a:1,founder_b:1,site:84,consent:[true,true]},
   Proposal{founder_a:0,founder_b:2,site:84,consent:[true,true]},
   Proposal{founder_a:1,founder_b:2,site:999,consent:[true,true]},
  ]{assert!(l.connect(&nets,p,3).is_err());}
  assert_eq!(nets[0].founder,1);assert_eq!(nets[1].founder,2);
 }
 #[test]fn distinct_layers_and_missing_nodes(){
  let mut nets=layers();
  // A valid grid site that was not grown in either selected network.
  assert!(!nets[0].has_node(0));assert!(!nets[1].has_node(0));
  let mut ledger=JunctionLedger::default();
  let p=Proposal{founder_a:1,founder_b:2,site:0,consent:[true,true]};
  assert!(ledger.connect(&nets,p,10).is_err());
  nets[0].extend(0,1).unwrap_err(); // out-of-bounds adjacency is not admitted
  assert_eq!(ledger.len(),0);
 }
 #[test]fn junction_layer_does_not_mutate_mycelia(){
  let nets=layers();let before=nets.clone();let mut ledger=JunctionLedger::default();
  for a in 1..=5{for b in a+1..=5{for &site in &CONTACT_SITES{
   ledger.connect(&nets,Proposal{founder_a:a,founder_b:b,site,consent:[true,true]},site as u64).unwrap();
  }}}
  assert_eq!(nets,before);
  assert_eq!(ledger.len(),80);assert_eq!(ledger.founder_components(),1);
  assert_eq!(ledger.records().iter().filter(|j|j.founder_a<j.founder_b).count(),80);
 }
}
