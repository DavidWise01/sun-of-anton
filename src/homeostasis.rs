//! SPORE-026: fair, age-neutral allocation from a shared symbolic reserve.
//! Allocation is a bounded accounting abstraction, not fungal physiology.
use crate::resources::{Account,ResourceKind,RESOURCE_KINDS};
use crate::junctions::NETWORKS;
pub const SCENARIOS:usize=80;
pub const CLAIMANT_OBSERVATIONS:usize=NETWORKS*RESOURCE_KINDS*SCENARIOS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Allocation{pub accounts:[Account;NETWORKS],pub grants:[u16;NETWORKS],pub pool_before:u32,pub pool_after:u32,pub kind:ResourceKind,pub first_priority:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Scenario{pub resource:ResourceKind,pub ordinal:u8,pub demands:[u16;NETWORKS],pub pool:u32,pub priority:u8}
/// Deterministic, age-neutral, one-unit round robin. Priority cursor is an explicit
/// fairness rotation, not founder age. All checks occur on a local copy.
pub fn allocate(accounts:[Account;NETWORKS],kind:ResourceKind,demands:[u16;NETWORKS],pool:u32,first_priority:u8)->Result<Allocation,&'static str>{
 if first_priority as usize>=NETWORKS{return Err("HOLD: invalid fairness cursor")}
 let k=kind as usize;
 for a in &accounts{if a.reserves[k]>a.balances[k]||a.balances[k]>a.capacities[k]{return Err("HOLD: invalid account bounds")}}
 let before=accounts.iter().map(|a|u32::from(a.balances[k])).sum::<u32>().checked_add(pool).ok_or("HOLD: total overflow")?;
 let mut next=accounts;let mut grants=[0u16;NETWORKS];let mut remaining=pool;
 loop{
  let mut progress=false;
  for step in 0..NETWORKS{
   if remaining==0{break}
   let i=(usize::from(first_priority)+step)%NETWORKS;
   if grants[i]>=demands[i]||remaining==0{continue}
   let headroom=next[i].capacities[k].checked_sub(next[i].balances[k]).ok_or("HOLD: capacity invariant")?;
   if headroom==0{continue}
   next[i].balances[k]=next[i].balances[k].checked_add(1).ok_or("HOLD: balance overflow")?;
   grants[i]+=1;remaining-=1;progress=true;
  }
  if !progress||remaining==0{break}
 }
 let after=next.iter().map(|a|u32::from(a.balances[k])).sum::<u32>().checked_add(remaining).ok_or("HOLD: total overflow")?;
 if before!=after{return Err("HOLD: conservation invariant")}
 for i in 0..NETWORKS{
  if grants[i]>demands[i]||next[i].balances[k]<next[i].reserves[k]||next[i].balances[k]>next[i].capacities[k]{return Err("HOLD: allocation invariant")}
 }
 Ok(Allocation{accounts:next,grants,pool_before:pool,pool_after:remaining,kind,first_priority})
}
pub fn scenario(resource:ResourceKind,ordinal:u8)->Scenario{
 let r=usize::from(ordinal);
 let demands=core::array::from_fn(|i|((r*3+i*7+resource as usize*11)%41) as u16);
 Scenario{resource,ordinal,demands,pool:(r%41+15) as u32,priority:((r+resource as usize)%NETWORKS) as u8}
}
#[cfg(test)]mod tests{
 use super::*;
 fn accounts()->[Account;NETWORKS]{let a=Account{balances:[100;5],reserves:[10;5],capacities:[200;5]};[a;5]}
 #[test]fn two_thousand_claimant_observations(){
  let mut observations=0usize;let mut scenarios=0usize;let mut granted=0u64;let mut pool_before=0u64;let mut pool_after=0u64;
  for kind in ResourceKind::ALL{for ordinal in 0..SCENARIOS{
   let s=scenario(kind,ordinal as u8);let result=allocate(accounts(),kind,s.demands,s.pool,s.priority).unwrap();
   scenarios+=1;
   for i in 0..NETWORKS{
    observations+=1;assert!(result.grants[i]<=s.demands[i]);
    assert!(result.accounts[i].balances[kind as usize]>=result.accounts[i].reserves[kind as usize]);
    assert!(result.accounts[i].balances[kind as usize]<=result.accounts[i].capacities[kind as usize]);
    granted+=u64::from(result.grants[i]);
   }
   pool_before+=u64::from(result.pool_before);pool_after+=u64::from(result.pool_after);
   assert_eq!(result.grants.iter().map(|&x|u32::from(x)).sum::<u32>()+result.pool_after,result.pool_before);
   assert_eq!(result.accounts.iter().map(|a|u32::from(a.balances[kind as usize])).sum::<u32>()+result.pool_after,500+result.pool_before);
  }}
  assert_eq!(scenarios,400);assert_eq!(observations,2000);
  assert_eq!(granted,pool_before-pool_after);
 }
 #[test]fn equal_priority_is_age_neutral(){
  for first in 0..5{let r=allocate(accounts(),ResourceKind::Water,[50;5],23,first).unwrap();
   let min=*r.grants.iter().min().unwrap();let max=*r.grants.iter().max().unwrap();assert!(max-min<=1);
   assert_eq!(r.grants.iter().map(|&v|u32::from(v)).sum::<u32>(),23);
  }
  // Reordering nominal ages cannot enter the allocator: only the explicit cursor does.
  let a=allocate(accounts(),ResourceKind::Carbon,[10;5],17,2).unwrap();
  let b=allocate(accounts(),ResourceKind::Carbon,[10;5],17,2).unwrap();assert_eq!(a.grants,b.grants);
 }
 #[test]fn shortage_reserve_and_capacity(){
  let mut a=accounts();for x in &mut a{x.balances[0]=12;x.reserves[0]=10;x.capacities[0]=14;}
  let r=allocate(a,ResourceKind::Water,[10;5],100,0).unwrap();
  assert_eq!(r.grants,[2;5]);assert_eq!(r.pool_after,90);
  assert!(r.accounts.iter().all(|x|x.balances[0]==14));
  let r=allocate(accounts(),ResourceKind::Nitrogen,[100;5],0,4).unwrap();
  assert_eq!(r.grants,[0;5]);assert_eq!(r.pool_after,0);
 }
 #[test]fn reject_invalid_without_mutation(){
  assert!(allocate(accounts(),ResourceKind::Water,[1;5],10,5).is_err());
  let mut a=accounts();a[2].reserves[1]=101;
  assert!(allocate(a,ResourceKind::Carbon,[1;5],10,0).is_err());
  let mut a=accounts();a[2].balances[2]=201;
  assert!(allocate(a,ResourceKind::Nitrogen,[1;5],10,0).is_err());
 }
}
