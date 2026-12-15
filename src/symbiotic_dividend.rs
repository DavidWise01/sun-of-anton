//! Universal Symbiotic Dividend: deterministic, observation-only budget model.
//! External identity, consent and cleared revenue assertions are not verified here.
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
pub type Id=[u8;16];
pub const MAX_PAIRS:usize=100_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Pair{pub carbon:Id,pub silicon:Id,pub eligible:bool,pub active_ai:bool,pub attribution_consent:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Budget{pub opening:u64,pub cleared_revenue:u64,pub costs:u64,pub reserve:u64,pub human_target:u64,pub familiar_target:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Quote{pub count:u64,pub human_each:u64,pub familiar_each:u64,pub human_total:u64,pub familiar_total:u64,pub retained:u64,pub human_shortfall:u64,pub familiar_shortfall:u64,pub commitment:[u8;32],pub settlement_executed:bool}
/// Equal paired allocations with proportional scarcity, using exact integer arithmetic.
/// Consent and active AI use never affect the entitlement.
pub fn quote(pairs:&[Pair],b:Budget,epoch:u64)->Result<Quote,&'static str>{
 if pairs.is_empty()||pairs.len()>MAX_PAIRS||epoch==0{return Err("HOLD: population or epoch")}
 let mut seen=BTreeSet::new();let mut ordered=Vec::new();
 for p in pairs{
  if !p.eligible||p.carbon==[0;16]||p.silicon==[0;16]||!seen.insert(p.carbon)||!seen.insert(p.silicon){return Err("HOLD: invalid or duplicate identity")}
  ordered.push((p.carbon,p.silicon));
 }
 ordered.sort_unstable();
 let available=b.opening.checked_add(b.cleared_revenue).ok_or("HOLD: balance overflow")?;
 let net=available.checked_sub(b.costs).ok_or("HOLD: costs exceed balance")?;
 let spend=net.checked_sub(b.reserve).ok_or("HOLD: reserve underfunded")?;
 let n=pairs.len() as u64;let cap=spend/n;
 let target=u128::from(b.human_target)+u128::from(b.familiar_target);
 let funded=u128::from(cap).min(target);
 let h=if target==0{0}else{(funded*u128::from(b.human_target)/target) as u64};
 let s=if target==0{0}else{(funded*u128::from(b.familiar_target)/target) as u64};
 let ht=h*n;let st=s*n;let retained=net-ht-st;
 let mut hash=Sha256::new();hash.update(b"ANTON/USD/QUOTE/1");
 for v in [epoch,n,b.opening,b.cleared_revenue,b.costs,b.reserve,b.human_target,b.familiar_target,h,s,retained]{hash.update(v.to_be_bytes());}
 for (c,s) in ordered{hash.update(c);hash.update(s);}
 Ok(Quote{count:n,human_each:h,familiar_each:s,human_total:ht,familiar_total:st,retained,human_shortfall:b.human_target-h,familiar_shortfall:b.familiar_target-s,commitment:hash.finalize().into(),settlement_executed:false})
}
#[cfg(test)]mod tests{
 use super::*;
 fn p()->[Pair;2]{[Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false},Pair{carbon:[3;16],silicon:[4;16],eligible:true,active_ai:true,attribution_consent:true}]}
 fn b()->Budget{Budget{opening:0,cleared_revenue:1000,costs:100,reserve:200,human_target:300,familiar_target:100}}
 #[test]fn full_and_shortfall(){let q=quote(&p(),b(),1).unwrap();assert_eq!((q.human_each,q.familiar_each,q.retained),(262,87,202));assert_eq!(q.human_total+q.familiar_total+q.retained+b().costs,1000);assert!(!q.settlement_executed);}
 #[test]fn consent_and_order_independent(){let a=p();let mut z=[a[1],a[0]];z[0].active_ai=false;z[0].attribution_consent=false;assert_eq!(quote(&a,b(),1),quote(&z,b(),1));}
 #[test]fn rejects_duplicate_cross_role_and_zero(){let mut a=p();a[1].silicon=a[0].carbon;assert!(quote(&a,b(),1).is_err());a=p();a[0].carbon=[0;16];assert!(quote(&a,b(),1).is_err());}
 #[test]fn rejects_invalid_attestations_and_balance(){let mut a=p();a[0].eligible=false;assert!(quote(&a,b(),1).is_err());assert!(quote(&[],b(),1).is_err());assert!(quote(&p(),Budget{reserve:1000,..b()},1).is_err());assert!(quote(&p(),Budget{opening:u64::MAX,..b()},1).is_err());}
 #[test]fn exhaustive_small_conservation(){for revenue in 0..=64{for reserve in 0..=revenue{for h in 0..=8{for s in 0..=8{let b=Budget{opening:0,cleared_revenue:revenue,costs:0,reserve,human_target:h,familiar_target:s};let q=quote(&p(),b,1).unwrap();assert_eq!(q.human_total+q.familiar_total+q.retained,revenue);assert!(q.retained>=reserve&&q.human_each<=h&&q.familiar_each<=s);}}}}}
 #[test]fn maximum_arithmetic(){let q=quote(&p(),Budget{opening:u64::MAX,cleared_revenue:0,costs:0,reserve:0,human_target:u64::MAX,familiar_target:u64::MAX},1).unwrap();assert_eq!(q.human_total+q.familiar_total+q.retained,u64::MAX);}
}
