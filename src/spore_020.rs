//! SPORE-020: read-only simultaneous five-edge removal.
use crate::spore_015::{Network,EDGES};
use crate::spore_019;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PentaLoss{pub original:u16,pub remaining:u16,pub edges:[usize;5],pub removed:u32,pub before:u8,pub after:u8}
pub fn observe(mask:u16,a:usize,b:usize,c:usize,d:usize,e:usize)->Option<PentaLoss>{
 let n=Network::new(mask)?;let raw=[a,b,c,d,e];
 if raw.iter().any(|&x|x>=10)||raw.iter().enumerate().any(|(i,x)|raw[..i].contains(x)){return None;}
 let mut edges=raw;edges.sort_unstable();let remaining=mask&!((1<<a)|(1<<b)|(1<<c)|(1<<d)|(1<<e));
 Some(PentaLoss{original:mask,remaining,edges,removed:(mask^remaining).count_ones(),before:n.components(),after:Network::new(remaining)?.components()})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Class{TripleOnly,DoubleOnly,SingleOnly,Fragile,Disconnected}
pub fn classify(mask:u16)->Option<Class>{
 match spore_019::classify(mask)?{
  spore_019::Class::TripleOnly=>Some(Class::TripleOnly),
  spore_019::Class::DoubleOnly=>Some(Class::DoubleOnly),
  spore_019::Class::SingleOnly=>Some(Class::SingleOnly),
  spore_019::Class::Fragile=>Some(Class::Fragile),
  spore_019::Class::Disconnected=>Some(Class::Disconnected),
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn independent(m:u16)->u8{let mut p=[0,1,2,3,4];for(k,&(a,b))in EDGES.iter().enumerate(){if m&(1<<k)!=0{let old=p[a];let new=p[b];for x in &mut p{if *x==old{*x=new;}}}}(0..5).filter(|&i|!p[..i].contains(&p[i])).count()as u8}
 #[test]fn exhaustive_penta_loss(){
  let mut removed=[0usize;6];let mut connected=[0usize;6];let mut survived=[0usize;6];let mut delta=[0usize;5];let mut classes=[0usize;5];
  for m in 0..1024{let base=independent(m);let class=classify(m).unwrap();classes[match class{Class::TripleOnly=>0,Class::DoubleOnly=>1,Class::SingleOnly=>2,Class::Fragile=>3,Class::Disconnected=>4}]+=1;
   for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{for e in d+1..10{
    let r=observe(m,a,b,c,d,e).unwrap();let expected=m&!((1<<a)|(1<<b)|(1<<c)|(1<<d)|(1<<e));
    assert_eq!(r,observe(m,e,c,a,d,b).unwrap());assert_eq!((r.original,r.remaining,r.edges),(m,expected,[a,b,c,d,e]));
    assert_eq!(r.removed,m.count_ones()-expected.count_ones());assert_eq!(r.before,base);assert_eq!(r.after,independent(expected));
    assert!(r.after>=base&&u32::from(r.after-base)<=r.removed);
    let k=r.removed as usize;removed[k]+=1;delta[(r.after-base)as usize]+=1;if base==1{connected[k]+=1;if r.after==1{survived[k]+=1;}}
   }}}}}
  }
  assert_eq!(classes,[1,25,227,475,296]);
  assert_eq!(removed,[8064,40320,80640,80640,40320,8064]);
  assert_eq!(connected,[972,14280,52020,69420,38760,8004]);
  assert_eq!(survived,[972,4860,9720,9720,4860,972]);
  assert_eq!(delta,[47256,115770,76920,17130,972]);
  assert_eq!(observe(1024,0,1,2,3,4),None);assert_eq!(observe(0,0,0,1,2,3),None);assert_eq!(observe(0,0,1,2,3,10),None);assert_eq!(classify(1024),None);
 }
 #[test]fn complete_graph_boundary(){let(mut survived,mut fail)=(0,0);for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{for e in d+1..10{if observe(1023,a,b,c,d,e).unwrap().after==1{survived+=1}else{fail+=1}}}}}}assert_eq!((survived,fail),(222,30));}
}
