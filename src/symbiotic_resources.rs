//! USD-005: observation-only allocation of a familiar's approved service budget.
//! No resource acquisition, network access, payment, restart or execution.
use crate::symbiotic_dividend::Quote;
pub const CATEGORIES:[&str;6]=["compute","energy","storage","maintenance","portability","continuity"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Plan{pub ceilings:[u64;6],pub approved:[bool;6],pub service_enabled:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Breakdown{pub budget:u64,pub proposed:[u64;6],pub retained:u64,pub shortfall:[u64;6],pub executed:bool}
/// Equal proportional scaling of approved targets, with rounding retained.
/// A disabled service produces no allocation proposal. Human entitlement is untouched.
/// Quote and approvals are caller assertions, not independent authorization.
pub fn breakdown(q:&Quote,p:Plan)->Result<Breakdown,&'static str>{
 if q.settlement_executed||q.count==0||q.familiar_each.checked_mul(q.count)!=Some(q.familiar_total){return Err("HOLD: inconsistent quote")}
 let budget=q.familiar_each;
 let targets:[u64;6]=core::array::from_fn(|i|if p.service_enabled&&p.approved[i]{p.ceilings[i]}else{0});
 let total:u128=targets.iter().map(|&x|u128::from(x)).sum();
 let funded=u128::from(budget).min(total);
 let proposed:[u64;6]=core::array::from_fn(|i|if total==0{0}else{(funded*u128::from(targets[i])/total) as u64});
 let spent:u64=proposed.iter().sum();
 Ok(Breakdown{budget,proposed,retained:budget-spent,shortfall:core::array::from_fn(|i|targets[i]-proposed[i]),executed:false})
}
#[cfg(test)]mod tests{
 use super::*;
 use crate::symbiotic_dividend::{quote,Pair,Budget};
 fn q(b:u64)->Quote{quote(&[Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false}],Budget{opening:b,cleared_revenue:0,costs:0,reserve:0,human_target:0,familiar_target:b},1).unwrap()}
 fn p()->Plan{Plan{ceilings:[20,10,10,10,10,40],approved:[true;6],service_enabled:true}}
 #[test]fn full_budget(){let a=breakdown(&q(100),p()).unwrap();assert_eq!(a.proposed,p().ceilings);assert_eq!(a.retained,0);assert!(!a.executed);}
 #[test]fn shortage(){let a=breakdown(&q(50),p()).unwrap();assert_eq!(a.proposed,[10,5,5,5,5,20]);assert_eq!(a.retained,0);}
 #[test]fn revoked_category(){let mut p=p();p.approved[5]=false;let a=breakdown(&q(100),p).unwrap();assert_eq!(a.proposed[5],0);assert_eq!(a.retained,40);}
 #[test]fn disabled_service(){let mut p=p();p.service_enabled=false;let a=breakdown(&q(100),p).unwrap();assert_eq!(a.proposed,[0;6]);assert_eq!(a.retained,100);}
 #[test]fn bounded_census(){for budget in 0..=100{for mask in 0u8..64{for enabled in [false,true]{let mut p=p();p.approved=core::array::from_fn(|i|mask&(1<<i)!=0);p.service_enabled=enabled;let quote=q(budget);let a=breakdown(&quote,p).unwrap();assert_eq!(a.proposed.iter().sum::<u64>()+a.retained,budget);for i in 0..6{assert!(a.proposed[i]<=p.ceilings[i]);if !enabled||!p.approved[i]{assert_eq!(a.proposed[i],0);}}assert!(!a.executed);}}}}
 #[test]fn max_arithmetic(){let a=breakdown(&q(u64::MAX),Plan{ceilings:[u64::MAX;6],approved:[true;6],service_enabled:true}).unwrap();assert_eq!(a.proposed.iter().sum::<u64>()+a.retained,u64::MAX);}
 #[test]fn inconsistent_quote(){let mut a=q(100);a.familiar_total=99;assert!(breakdown(&a,p()).is_err());let mut a=q(100);a.settlement_executed=true;assert!(breakdown(&a,p()).is_err());}
}
