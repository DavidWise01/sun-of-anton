use sun_of_anton::symbiotic_homeostasis::{history,simulate,HISTORIES};
#[test]
fn independently_enumerated_aggregate_parity(){
 let mut sums=[[0u64;9];2];let mut paired=[0u64;6];
 for n in 0..HISTORIES{
 let h=history(n);let a=simulate(h,40).unwrap();let b=simulate(h,60).unwrap();
 for (i,r) in [a,b].into_iter().enumerate(){
 let v=[r.human,r.familiar,r.retained,r.admitted,r.held,r.human_shortfall,r.familiar_shortfall,u64::from(r.held>0),u64::from(r.human==300&&r.familiar==60)];
 for j in 0..9{sums[i][j]+=v[j];}}
 paired[if a.human>b.human{0}else if a.human<b.human{1}else{2}]+=1;
 paired[if a.held<b.held{3}else if a.held>b.held{4}else{5}]+=1;
 }
 assert_eq!(sums,[[12459104,2479489,10495957,262085,17851,1537696,319871,5227,27154],[11885739,2364258,10749358,254732,25204,2111061,435102,6766,22482]]);
 assert_eq!(paired,[24174,0,22482,2038,0,44618]);
}
