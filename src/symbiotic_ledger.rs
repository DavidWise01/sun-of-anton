//! USD-002: bounded, in-memory, observation-only temporal revenue reconciliation.
//! Receipts and authority are external assertions, not authenticated bank records.
use crate::symbiotic_dividend::{self,Pair,Budget,Quote,Id};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
pub const MAX_RECEIPTS:usize=100_000;
pub const MAX_PERIODS:usize=10_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Receipt{pub id:Id,pub cents:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Policy{pub costs:u64,pub reserve:u64,pub human_target:u64,pub familiar_target:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Record{pub epoch:u64,pub prior:[u8;32],pub tip:[u8;32],pub revenue:u64,pub quote:Quote}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Ledger{opening:u64,balance:u64,tip:[u8;32],used:BTreeSet<Id>,history:Vec<Record>}
impl Ledger{
 pub fn new(opening:u64)->Self{let mut h=Sha256::new();h.update(b"ANTON/USD/GENESIS/1");h.update(opening.to_be_bytes());Self{opening,balance:opening,tip:h.finalize().into(),used:BTreeSet::new(),history:Vec::new()}}
 pub fn tip(&self)->[u8;32]{self.tip}
 pub fn balance(&self)->u64{self.balance}
 pub fn history(&self)->&[Record]{&self.history}
 /// All checks precede mutation. No external payment or persistent write.
 pub fn admit(&mut self,epoch:u64,prior:[u8;32],receipts:&[Receipt],pairs:&[Pair],p:Policy)->Result<Record,&'static str>{
  if self.history.len()>=MAX_PERIODS||epoch!=self.history.len() as u64+1||prior!=self.tip{return Err("HOLD: period or predecessor")}
  if receipts.len()>MAX_RECEIPTS||self.used.len().saturating_add(receipts.len())>MAX_RECEIPTS{return Err("HOLD: receipt capacity")}
  let mut ids=BTreeSet::new();let mut ordered=Vec::new();let mut revenue=0u64;
  for r in receipts{if r.id==[0;16]||r.cents==0||self.used.contains(&r.id)||!ids.insert(r.id){return Err("HOLD: invalid or repeated receipt")}
   revenue=revenue.checked_add(r.cents).ok_or("HOLD: revenue overflow")?;ordered.push((r.id,r.cents));}
  ordered.sort_unstable();
  let q=symbiotic_dividend::quote(pairs,Budget{opening:self.balance,cleared_revenue:revenue,costs:p.costs,reserve:p.reserve,human_target:p.human_target,familiar_target:p.familiar_target},epoch)?;
  let mut h=Sha256::new();h.update(b"ANTON/USD/PERIOD/1");h.update(prior);h.update(epoch.to_be_bytes());h.update(q.commitment);h.update((ordered.len() as u64).to_be_bytes());
  for (id,cents) in ordered{h.update(id);h.update(cents.to_be_bytes());}
  let record=Record{epoch,prior,tip:h.finalize().into(),revenue,quote:q};
  self.used.extend(ids);self.balance=record.quote.retained;self.tip=record.tip;self.history.push(record.clone());Ok(record)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn pairs()->[Pair;1]{[Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false}]}
 fn policy()->Policy{Policy{costs:10,reserve:20,human_target:30,familiar_target:10}}
 fn receipt(id:u8,cents:u64)->Receipt{Receipt{id:[id;16],cents}}
 #[test]fn sequential_conservation(){let mut l=Ledger::new(20);let a=l.admit(1,l.tip(),&[receipt(3,100)],&pairs(),policy()).unwrap();assert_eq!(a.quote.retained,70);let b=l.admit(2,l.tip(),&[receipt(4,40)],&pairs(),policy()).unwrap();assert_eq!(b.prior,a.tip);assert_eq!(l.balance(),60);assert_eq!(l.history().len(),2);}
 #[test]fn replay_and_wrong_predecessor_are_atomic(){let mut l=Ledger::new(20);let genesis=l.tip();l.admit(1,genesis,&[receipt(3,100)],&pairs(),policy()).unwrap();let before=l.clone();assert!(l.admit(1,l.tip(),&[],&pairs(),policy()).is_err());assert!(l.admit(2,genesis,&[],&pairs(),policy()).is_err());assert!(l.admit(2,l.tip(),&[receipt(3,100)],&pairs(),policy()).is_err());assert_eq!(l,before);}
 #[test]fn invalid_batch_does_not_consume_receipt(){let mut l=Ledger::new(0);let before=l.clone();assert!(l.admit(1,l.tip(),&[receipt(3,10)],&pairs(),policy()).is_err());assert_eq!(l,before);assert!(l.admit(1,l.tip(),&[receipt(3,100)],&pairs(),policy()).is_ok());}
 #[test]fn order_and_amount_commitment(){let mut a=Ledger::new(20);let mut b=a.clone();let mut c=a.clone();let r=[receipt(3,60),receipt(4,40)];let x=a.admit(1,a.tip(),&r,&pairs(),policy()).unwrap();let y=b.admit(1,b.tip(),&[r[1],r[0]],&pairs(),policy()).unwrap();let z=c.admit(1,c.tip(),&[receipt(3,40),receipt(4,60)],&pairs(),policy()).unwrap();assert_eq!(x,y);assert_ne!(x.tip,z.tip);}
 #[test]fn rejects_zero_duplicate_and_overflow(){let mut l=Ledger::new(20);let before=l.clone();for r in [vec![receipt(0,1)],vec![receipt(3,0)],vec![receipt(3,1),receipt(3,2)],vec![receipt(3,u64::MAX),receipt(4,1)]]{assert!(l.admit(1,l.tip(),&r,&pairs(),policy()).is_err());assert_eq!(l,before);}}
}
