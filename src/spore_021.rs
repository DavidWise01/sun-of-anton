//! SPORE-021: read-only simultaneous six-edge removal.
use crate::spore_015::{Network,EDGES};
use crate::spore_019;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HexLoss{pub original:u16,pub remaining:u16,pub edges:[usize;6],pub removed:u32,pub before:u8,pub after:u8}
pub fn observe(mask:u16,a:usize,b:usize,c:usize,d:usize,e:usize,f:usize)->Option<HexLoss>{
 let n=Network::new(mask)?;let raw=[a,b,c,d,e,f];
 if raw.iter().any(|&x|x>=10)||raw.iter().enumerate().any(|(i,x)|raw[..i].contains(x)){return None;}
 let mut edges=raw;edges.sort_unstable();let remaining=mask&!((1<<a)|(1<<b)|(1<<c)|(1<<d)|(1<<e)|(1<<f));
 Some(HexLoss{original:mask,remaining,edges,removed:(mask^remaining).count_ones(),before:n.components(),after:Network::new(remaining)?.components()})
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
 #[test]fn exhaustive_hex_loss(){
  let mut removed=[0usize;7];let mut connected=[0usize;7];let mut survived=[0usize;7];let mut delta=[0usize;5];let mut classes=[0usize;5];
  for m in 0..1024{let base=independent(m);let class=classify(m).unwrap();classes[match class{Class::TripleOnly=>0,Class::DoubleOnly=>1,Class::SingleOnly=>2,Class::Fragile=>3,Class::Disconnected=>4}]+=1;
   for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{for e in d+1..10{for f in e+1..10{
    let r=observe(m,a,b,c,d,e,f).unwrap();let expected=m&!((1<<a)|(1<<b)|(1<<c)|(1<<d)|(1<<e)|(1<<f));
    assert_eq!(r,observe(m,f,d,b,e,a,c).unwrap());assert_eq!((r.original,r.remaining,r.edges),(m,expected,[a,b,c,d,e,f]));
    assert_eq!(r.removed,m.count_ones()-expected.count_ones());assert_eq!(r.before,base);assert_eq!(r.after,independent(expected));
    assert!(r.after>=base&&u32::from(r.after-base)<=r.removed);
    let k=r.removed as usize;removed[k]+=1;delta[(r.after-base)as usize]+=1;if base==1{connected[k]+=1;if r.after==1{survived[k]+=1;}}
   }}}}}}
  }
  assert_eq!(classes,[1,25,227,475,296]);
  assert_eq!(removed,[3360,20160,50400,67200,50400,20160,3360]);
  assert_eq!(connected,[125,4110,25425,52800,47175,19890,3355]);
  assert_eq!(survived,[125,750,1875,2500,1875,750,125]);
  assert_eq!(delta,[15230,76680,87800,32140,3190]);
  assert_eq!(observe(1024,0,1,2,3,4,5),None);assert_eq!(observe(0,0,0,1,2,3,4),None);assert_eq!(observe(0,0,1,2,3,4,10),None);assert_eq!(classify(1024),None);
 }
 #[test]fn complete_graph_six_loss_boundary(){let(mut connected,mut disconnected)=(0,0);for a in 0..10{for b in a+1..10{for c in b+1..10{for d in c+1..10{for e in d+1..10{for f in e+1..10{if observe(1023,a,b,c,d,e,f).unwrap().after==1{connected+=1}else{disconnected+=1}}}}}}}assert_eq!((connected,disconnected),(125,85));}
}
