//! SPORE-027: three-state adaptive homeostasis across five independent founders.
use crate::homeostasis::{allocate,Allocation};
use crate::resources::{Account,ResourceKind,RESOURCE_KINDS};
use crate::junctions::NETWORKS;
pub const SCENARIOS:usize=80;
pub const ENVIRONMENTS:usize=3;
pub const CLAIMANT_OBSERVATIONS:usize=NETWORKS*RESOURCE_KINDS*SCENARIOS*ENVIRONMENTS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Environment{Abundance,Scarcity,Recovery}
impl Environment{pub const ALL:[Self;3]=[Self::Abundance,Self::Scarcity,Self::Recovery];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PhaseScenario{pub environment:Environment,pub resource:ResourceKind,pub ordinal:u8,pub demands:[u16;5],pub pool:u32,pub priority:u8,pub accounts:[Account;5]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PhaseResult{pub scenario:PhaseScenario,pub allocation:Allocation,pub claimant_observations:u8}
pub fn scenario(environment:Environment,resource:ResourceKind,ordinal:u8)->PhaseScenario{
 let r=usize::from(ordinal);let k=resource as usize;
 let accounts=core::array::from_fn(|i|{
  let balance=60+((r*7+i*13+k*3)%61) as u16;
  Account{balances:[balance;RESOURCE_KINDS],reserves:[10;RESOURCE_KINDS],capacities:[200;RESOURCE_KINDS]}
 });
 let demands=core::array::from_fn(|i|{
  let base=((r*5+i*11+k*7)%41) as u16;
  match environment{
   Environment::Abundance=>base/2,
   Environment::Scarcity=>base.saturating_add(20),
   Environment::Recovery=>100u16.saturating_sub(accounts[i].balances[k]),
  }
 });
 let pool=match environment{
  Environment::Abundance=>60+(r%31) as u32,
  Environment::Scarcity=>(r%11) as u32,
  Environment::Recovery=>30+(r%21) as u32,
 };
 PhaseScenario{environment,resource,ordinal,demands,pool,priority:((r+k+environment as usize)%NETWORKS) as u8,accounts}
}
pub fn evaluate(s:PhaseScenario)->Result<PhaseResult,&'static str>{
 let allocation=allocate(s.accounts,s.resource,s.demands,s.pool,s.priority)?;
 let k=s.resource as usize;
 let before=s.accounts.iter().map(|a|u32::from(a.balances[k])).sum::<u32>()+s.pool;
 let after=allocation.accounts.iter().map(|a|u32::from(a.balances[k])).sum::<u32>()+allocation.pool_after;
 if before!=after{return Err("HOLD: phase conservation")}
 for i in 0..NETWORKS{
  if allocation.grants[i]>s.demands[i]{return Err("HOLD: demand overrun")}
  if allocation.accounts[i].balances[k]<allocation.accounts[i].reserves[k]{return Err("HOLD: reserve floor")}
  if allocation.accounts[i].balances[k]>allocation.accounts[i].capacities[k]{return Err("HOLD: capacity ceiling")}
  if s.environment==Environment::Recovery&&allocation.accounts[i].balances[k]<s.accounts[i].balances[k]{return Err("HOLD: recovery regressed balance")}
 }
 Ok(PhaseResult{scenario:s,allocation,claimant_observations:NETWORKS as u8})
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_six_thousand_claimant_observations(){
  let(mut observations,mut cases,mut conserved,mut reserve_ok,mut cap_ok,mut demand_ok,mut recovery_ok)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize);
  for env in Environment::ALL{for kind in ResourceKind::ALL{for ordinal in 0..SCENARIOS{
   let s=scenario(env,kind,ordinal as u8);let r=evaluate(s).unwrap();cases+=1;
   let k=kind as usize;
   let before=s.accounts.iter().map(|a|u32::from(a.balances[k])).sum::<u32>()+s.pool;
   let after=r.allocation.accounts.iter().map(|a|u32::from(a.balances[k])).sum::<u32>()+r.allocation.pool_after;
   assert_eq!(before,after);conserved+=1;
   for i in 0..NETWORKS{observations+=1;
    assert!(r.allocation.accounts[i].balances[k]>=r.allocation.accounts[i].reserves[k]);reserve_ok+=1;
    assert!(r.allocation.accounts[i].balances[k]<=r.allocation.accounts[i].capacities[k]);cap_ok+=1;
    assert!(r.allocation.grants[i]<=s.demands[i]);demand_ok+=1;
    if env==Environment::Recovery{assert!(r.allocation.accounts[i].balances[k]>=s.accounts[i].balances[k]);recovery_ok+=1;}
   }
   if env==Environment::Abundance{assert!(s.pool>=60);}
   if env==Environment::Scarcity{assert!(s.pool<=10);}
  }}}
  assert_eq!(cases,1200);assert_eq!(observations,6000);
  assert_eq!((conserved,reserve_ok,cap_ok,demand_ok),(1200,6000,6000,6000));
  assert_eq!(recovery_ok,2000);
 }
 #[test]fn scarcity_never_creates_resources(){
  for ordinal in 0..80{for kind in ResourceKind::ALL{
   let s=scenario(Environment::Scarcity,kind,ordinal);let r=evaluate(s).unwrap();
   assert!(r.allocation.grants.iter().map(|&v|u32::from(v)).sum::<u32>()<=s.pool);
  }}
 }
 #[test]fn recovery_is_non_decreasing_and_age_neutral(){
  for ordinal in 0..80{for kind in ResourceKind::ALL{
   let s=scenario(Environment::Recovery,kind,ordinal);let a=evaluate(s).unwrap();let b=evaluate(s).unwrap();
   assert_eq!(a.allocation.grants,b.allocation.grants);
   for i in 0..5{assert!(a.allocation.accounts[i].balances[kind as usize]>=s.accounts[i].balances[kind as usize]);}
  }}
 }
}
