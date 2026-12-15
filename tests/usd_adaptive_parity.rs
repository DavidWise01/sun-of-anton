use sun_of_anton::symbiotic_homeostasis::{history,HISTORIES};
use sun_of_anton::symbiotic_dividend::{quote,Pair,Budget};
#[test]fn adaptive_threshold_parity(){
 let pair=Pair{carbon:[1;16],silicon:[2;16],eligible:true,active_ai:false,attribution_consent:false};
 let expected=[[0,11885739,2364258,10749358,25204,22482],[25,12150517,2414725,10597148,20690,23143],[50,12456094,2478253,10642738,14937,26577],[100,12459104,2479489,10495957,17851,27154],[150,12459104,2479489,10495957,17851,27154],[200,12459104,2479489,10495957,17851,27154],[201,12459104,2479489,10495957,17851,27154]];
 for row in expected{let threshold=row[0];let mut totals=[0u64;5];for n in 0..HISTORIES{let mut b=100;let mut h=0;let mut s=0;let mut held=0;for (i,r) in history(n).into_iter().enumerate(){let reserve=if r>=threshold{60}else{40};if held>0||b+r<10+reserve{held+=1;continue}let q=quote(&[pair],Budget{opening:b,cleared_revenue:r,costs:10,reserve,human_target:50,familiar_target:10},i as u64+1).unwrap();assert_eq!(b+r,10+q.human_total+q.familiar_total+q.retained);assert!(q.retained>=reserve&&!q.settlement_executed);h+=q.human_each;s+=q.familiar_each;b=q.retained;}for (i,v) in [h,s,b,held,u64::from(h==300&&s==60)].into_iter().enumerate(){totals[i]+=v;}}assert_eq!(totals,[row[1],row[2],row[3],row[4],row[5]]);}
}
