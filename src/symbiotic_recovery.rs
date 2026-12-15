//! USD-003: deterministic reconstruction from retained period inputs.
//! The expected tip must originate from independent trusted custody.
//! No filesystem durability, external authentication or settlement is implied.
use crate::symbiotic_dividend::{Pair,MAX_PAIRS};
use crate::symbiotic_ledger::{Ledger,Receipt,Policy,MAX_PERIODS,MAX_RECEIPTS};
pub const MAX_PAIR_ROWS:usize=1_000_000;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PeriodInput{pub epoch:u64,pub prior:[u8;32],pub receipts:Vec<Receipt>,pub pairs:Vec<Pair>,pub policy:Policy}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TrustedCheckpoint{pub opening:u64,pub periods:u64,pub tip:[u8;32],pub balance:u64}
/// Reconstruct into an isolated ledger. No recovered state is returned on failure.
pub fn recover(checkpoint:TrustedCheckpoint,inputs:&[PeriodInput])->Result<Ledger,&'static str>{
 if inputs.len()>MAX_PERIODS||inputs.len() as u64!=checkpoint.periods{return Err("HOLD: period count")}
 let mut rows=0usize;let mut receipts=0usize;
 for p in inputs{
  if p.pairs.len()>MAX_PAIRS{return Err("HOLD: pair capacity")}
  rows=rows.checked_add(p.pairs.len()).ok_or("HOLD: capacity")?;
  receipts=receipts.checked_add(p.receipts.len()).ok_or("HOLD: capacity")?;
  if rows>MAX_PAIR_ROWS||receipts>MAX_RECEIPTS{return Err("HOLD: recovery capacity")}
 }
 let mut ledger=Ledger::new(checkpoint.opening);
 for p in inputs{ledger.admit(p.epoch,p.prior,&p.receipts,&p.pairs,p.policy)?;}
 if ledger.tip()!=checkpoint.tip||ledger.balance()!=checkpoint.balance{return Err("HOLD: trusted checkpoint mismatch")}
 Ok(ledger)
}
#[cfg(test)]mod tests{
 use super::*;
 fn fixture()->(Ledger,TrustedCheckpoint,Vec<PeriodInput>){
  let mut l=Ledger::new(20);let mut inputs=Vec::new();
  for epoch in 1..=3{
   let p=PeriodInput{epoch,prior:l.tip(),receipts:vec![Receipt{id:[epoch as u8+10;16],cents:100}],pairs:vec![Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false}],policy:Policy{costs:10,reserve:20,human_target:30,familiar_target:10}};
   l.admit(p.epoch,p.prior,&p.receipts,&p.pairs,p.policy).unwrap();inputs.push(p);
  }
  let c=TrustedCheckpoint{opening:20,periods:3,tip:l.tip(),balance:l.balance()};(l,c,inputs)
 }
 #[test]fn exact_reconstruction(){let(l,c,p)=fixture();assert_eq!(recover(c,&p).unwrap(),l);}
 #[test]fn consumed_receipts_survive(){let(_,c,p)=fixture();let mut l=recover(c,&p).unwrap();let before=l.clone();assert!(l.admit(4,l.tip(),&p[0].receipts,&p[0].pairs,p[0].policy).is_err());assert_eq!(l,before);}
 #[test]fn rejects_truncation_reordering_and_duplication(){let(_,c,p)=fixture();assert!(recover(c,&p[..2]).is_err());let mut a=p.clone();a.swap(0,1);assert!(recover(c,&a).is_err());let mut a=p.clone();a[2]=a[1].clone();assert!(recover(c,&a).is_err());}
 #[test]fn rejects_modified_revenue_policy_identity(){let(_,c,p)=fixture();let mut a=p.clone();a[2].receipts[0].cents+=1;assert!(recover(c,&a).is_err());let mut a=p.clone();a[2].policy.human_target+=1;assert!(recover(c,&a).is_err());let mut a=p.clone();a[2].pairs[0].silicon=[7;16];assert!(recover(c,&a).is_err());}
 #[test]fn rejects_checkpoint_changes(){let(_,c,p)=fixture();let mut a=c;a.tip[0]^=1;assert!(recover(a,&p).is_err());let mut a=c;a.balance+=1;assert!(recover(a,&p).is_err());let mut a=c;a.opening+=1;assert!(recover(a,&p).is_err());}
 #[test]fn participation_is_not_entitlement(){let(l,c,mut p)=fixture();p[0].pairs[0].active_ai=true;p[0].pairs[0].attribution_consent=true;assert_eq!(recover(c,&p).unwrap(),l);}
}
