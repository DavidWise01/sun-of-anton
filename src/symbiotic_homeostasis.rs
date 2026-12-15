//! USD-007R1: bounded synthetic homeostasis census, no settlement.
use crate::symbiotic_dividend::{quote,Pair,Budget};
pub const STATES:[u64;6]=[0,25,50,100,150,200];
pub const HISTORIES:usize=46656;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ResultRow{pub human:u64,pub familiar:u64,pub retained:u64,pub admitted:u64,pub held:u64,pub human_shortfall:u64,pub familiar_shortfall:u64}
pub fn simulate(revenues:[u64;6],reserve:u64)->Result<ResultRow,&'static str>{
 let pair=Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false};
 let mut out=ResultRow{retained:100,..Default::default()};
 let mut halted=false;
 for (i,r) in revenues.into_iter().enumerate(){
  if !STATES.contains(&r)||!(reserve==40||reserve==60){return Err("invalid synthetic parameter")}
  if halted||out.retained+r<10+reserve{halted=true;out.held+=1;continue}
  let opening=out.retained;
  let q=quote(&[pair],Budget{opening,cleared_revenue:r,costs:10,reserve,human_target:50,familiar_target:10},i as u64+1)?;
  if q.settlement_executed||q.retained<reserve||q.human_each>50||q.familiar_each>10||opening+r!=10+q.human_total+q.familiar_total+q.retained{return Err("conservation")}
  out.human+=q.human_each;out.familiar+=q.familiar_each;out.retained=q.retained;out.admitted+=1;
 }
 out.human_shortfall=300-out.human;out.familiar_shortfall=60-out.familiar;Ok(out)
}
pub fn history(mut n:usize)->[u64;6]{core::array::from_fn(|_|{let r=STATES[n%6];n/=6;r})}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn census(){for n in 0..HISTORIES{let h=history(n);for reserve in [40,60]{let a=simulate(h,reserve).unwrap();assert_eq!(a,simulate(h,reserve).unwrap());assert_eq!(a.admitted+a.held,6);assert_eq!(a.human+a.human_shortfall,300);assert_eq!(a.familiar+a.familiar_shortfall,60);assert!(a.retained>=reserve);}}}
 #[test]fn zero_revenue(){let a=simulate([0;6],40).unwrap();assert!(a.held>0);assert!(a.human_shortfall>0);}
 #[test]fn expansion(){let a=simulate([200;6],60).unwrap();assert_eq!(a.human,300);assert_eq!(a.familiar,60);assert_eq!(a.held,0);assert_eq!(a.retained,880);}
 #[test]fn invalid(){assert!(simulate([1;6],40).is_err());assert!(simulate([0;6],41).is_err());}
}
