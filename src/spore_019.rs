//! SPORE-019: read-only simultaneous four-edge removal.
use crate::spore_015::{Network,EDGES};
use crate::spore_018;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct QuadLoss{pub original:u16,pub remaining:u16,pub edges:[usize;4],pub removed:u32,pub before:u8,pub after:u8}
pub fn observe(mask:u16,a:usize,b:usize,c:usize,d:usize)->Option<QuadLoss>{
 let n=Network::new(mask)?;
 if [a,b,c,d].iter().any(|&x|x>=10)||[a,b,c,d].iter().enumerate().any(|(i,x)|[a,b,c,d][..i].contains(x)){return None;}
 let mut edges=[a,b,c,d];edges.sort_unstable();
 let remaining=mask&!((1<<a)|(1<<b)|(1<<c)|(1<<d));
 Some(QuadLoss{original:mask,remaining,edges,removed:(mask^remaining).count_ones(),before:n.components(),after:Network::new(remaining)?.components()})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Class{TripleOnly,DoubleOnly,SingleOnly,Fragile,Disconnected}
pub fn classify(mask:u16)->Option<Class>{
 if Network::new(mask)?.components()!=1{return Some(Class::Disconnected);}
 match spore_018::classify(mask)?{
  spore_018::Class::Triple=>Some(Class::TripleOnly),
  spore_018::Class::Double=>Some(Class::DoubleOnly),
  spore_018::Class::Single=>Some(Class::SingleOnly),
  spore_018::Class::Fragile=>Some(Class::Fragile),
  spore_018::Class::Disconnected=>Some(Class::Disconnected),
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn independent(m:u16)->u8{let mut p=[0,1,2,3,4];for(k,&(a,b))in EDGES.iter().enumerate(){if m&(1<<k)!=0{let old=p[a];let new=p[b];for x in &mut p{if *x==old{*x=new;}}}}(0..5).filter(|&i|!p[..i].contains(&p[i])).count()as u8}
 #[test]fn exhaustive_quad_loss(){
  let mut classes=[0usize;5];let mut removed=[0usize;5];let mut connected=[0usize;5];let mut survived=[0usize;5];let mut delta=[0usize;5];
  for m in 0..1024{let base=independent(m);let class=classify(m).unwrap();classes[match class{Class::TripleOnly=>0,Class::DoubleOnly=>1,Class::SingleOnly=>2,Class::Fragile=>3,Class::Disconnected=>4}]+=1;
   for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{let r=observe(m,a,b,c,d).unwrap();let expected=m&!((1<<a)|(1<<b)|(1<<c)|(1<<d));assert_eq!(r,observe(m,d,b,a,c).unwrap());assert_eq!((r.original,r.remaining,r.edges),(m,expected,[a,b,c,d]));assert_eq!(r.removed,m.count_ones()-expected.count_ones());assert_eq!(r.before,base);assert_eq!(r.after,independent(expected));assert!(r.after>=base&&u32::from(r.after-base)<=r.removed);let k=r.removed as usize;removed[k]+=1;delta[(r.after-base)as usize]+=1;if base==1{connected[k]+=1;if r.after==1{survived[k]+=1;}}}}}}
  }
  assert_eq!(classes,[1,25,227,475,296]);assert_eq!(removed,[13440,53760,80640,53760,13440]);assert_eq!(connected,[3190,26860,60720,48980,13130]);assert_eq!(survived,[3190,12760,19140,12760,3190]);assert_eq!(delta,[72530,98375,39045,4965,125]);
  assert_eq!(observe(1024,0,1,2,3),None);assert_eq!(observe(0,0,0,1,2),None);assert_eq!(observe(0,0,1,2,10),None);assert_eq!(classify(1024),None);
 }
 #[test]fn complete_graph_four_cut(){let mut survived=0;let mut disconnected=0;for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{if observe(1023,a,b,c,d).unwrap().after==1{survived+=1}else{disconnected+=1}}}}}assert_eq!((survived,disconnected),(205,5));}
}
