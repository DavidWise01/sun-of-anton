//! USD-006: synthetic aggregate sector revenue observations, no personal tracking.
//! All financial inputs and policy rates are external assertions.
use crate::symbiotic_ledger::Receipt;
use crate::symbiotic_dividend::Id;
use std::collections::BTreeSet;
pub const SECTORS:[&str;6]=["recommendation","entertainment","advertising","search","commerce","ai"];
pub const MAX_ROWS:usize=100_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observation{pub id:Id,pub sector:u8,pub cleared_cents:u64,pub direct_royalties_cents:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Summary{pub cleared:[u64;6],pub royalties:[u64;6],pub pool:[u64;6],pub remainder:[u64;6],pub receipts:Vec<Receipt>}
/// One sector per unique receipt. Royalties are reserved before applying the pool rate.
/// This is a quote of hypothetical revenue sharing, not proof of collection.
pub fn summarize(rows:&[Observation],rates:[u16;6])->Result<Summary,&'static str>{
 if rows.len()>MAX_ROWS||rates.iter().any(|&r|r>10_000){return Err("HOLD: bounds")}
 let mut s=Summary{cleared:[0;6],royalties:[0;6],pool:[0;6],remainder:[0;6],receipts:Vec::new()};
 let mut seen=BTreeSet::new();let mut total=0u64;
 for r in rows{
  let i=usize::from(r.sector);
  if i>=6||r.id==[0;16]||!seen.insert(r.id)||r.cleared_cents==0||r.direct_royalties_cents>r.cleared_cents{return Err("HOLD: invalid observation")}
  total=total.checked_add(r.cleared_cents).ok_or("HOLD: total overflow")?;
  let base=r.cleared_cents-r.direct_royalties_cents;
  let share=(u128::from(base)*u128::from(rates[i])/10_000) as u64;
  s.cleared[i]+=r.cleared_cents;s.royalties[i]+=r.direct_royalties_cents;s.pool[i]+=share;s.remainder[i]+=base-share;
  if share>0{s.receipts.push(Receipt{id:r.id,cents:share});}
 }
 s.receipts.sort_unstable_by_key(|r|r.id);
 Ok(s)
}
#[cfg(test)]mod tests{
 use super::*;
 fn row(id:u8,sector:u8,cleared:u64,royalties:u64)->Observation{Observation{id:[id;16],sector,cleared_cents:cleared,direct_royalties_cents:royalties}}
 #[test]fn all_sectors(){let rows:Vec<_>=(0..6).map(|i|row(i+1,i,100,20)).collect();let s=summarize(&rows,[2500;6]).unwrap();assert_eq!(s.pool,[20;6]);assert_eq!(s.royalties,[20;6]);assert_eq!(s.remainder,[60;6]);assert_eq!(s.receipts.len(),6);}
 #[test]fn permutation(){let a=[row(1,0,100,20),row(2,1,90,0)];assert_eq!(summarize(&a,[5000;6]),summarize(&[a[1],a[0]],[5000;6]));}
 #[test]fn invalid(){for a in [vec![row(0,0,1,0)],vec![row(1,6,1,0)],vec![row(1,0,0,0)],vec![row(1,0,1,2)],vec![row(1,0,1,0),row(1,1,1,0)],vec![row(1,0,u64::MAX,0),row(2,1,1,0)]]{assert!(summarize(&a,[100;6]).is_err());}assert!(summarize(&[],[10001;6]).is_err());}
 #[test]fn bounded_conservation(){for sector in 0..6{for gross in 1..=32{for royalty in 0..=gross{for rate in [0,1,2500,5000,9999,10000]{let s=summarize(&[row(1,sector,gross,royalty)],[rate;6]).unwrap();let i=sector as usize;assert_eq!(s.cleared[i],s.royalties[i]+s.pool[i]+s.remainder[i]);assert_eq!(s.royalties[i],royalty);assert_eq!(s.receipts.iter().map(|r|r.cents).sum::<u64>(),s.pool[i]);}}}}}
 #[test]fn maximum(){let s=summarize(&[row(1,0,u64::MAX,0)],[10000;6]).unwrap();assert_eq!(s.pool[0],u64::MAX);}
 #[test]fn no_positive_share(){let s=summarize(&[row(1,0,10,10)],[10000;6]).unwrap();assert!(s.receipts.is_empty());}
}
