//! SPORE-018: read-only simultaneous three-edge removal.
use crate::spore_015::{Network, EDGES};
use crate::spore_017;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TripleLoss {
    pub original:u16, pub remaining:u16, pub edges:[usize;3],
    pub removed:u32, pub before:u8, pub after:u8,
}
pub fn observe(mask:u16,a:usize,b:usize,c:usize)->Option<TripleLoss>{
    let n=Network::new(mask)?;
    if a>=10||b>=10||c>=10||a==b||a==c||b==c{return None;}
    let mut edges=[a,b,c];edges.sort_unstable();
    let remaining=mask&!((1<<a)|(1<<b)|(1<<c));
    Some(TripleLoss{original:mask,remaining,edges,removed:(mask^remaining).count_ones(),
        before:n.components(),after:Network::new(remaining)?.components()})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Class { Triple, Double, Single, Fragile, Disconnected }
pub fn classify(mask:u16)->Option<Class>{
    if Network::new(mask)?.components()!=1{return Some(Class::Disconnected);}
    // Preserve the predecessor's complete resilience tier. A graph that
    // survives single-edge loss but not every pair remains Single, not Fragile.
    match spore_017::classify(mask)? {
        spore_017::Class::Single => return Some(Class::Single),
        spore_017::Class::Fragile => return Some(Class::Fragile),
        spore_017::Class::Disconnected => return Some(Class::Disconnected),
        spore_017::Class::Double => {}
    }
    for a in 0..10{for b in a+1..10{for c in b+1..10{
        if observe(mask,a,b,c)?.after!=1{return Some(Class::Double);}
    }}}
    Some(Class::Triple)
}
#[cfg(test)]
mod tests{
 use super::*;
 fn independent(mask:u16)->u8{
    let mut p=[0,1,2,3,4];
    for (k,&(a,b)) in EDGES.iter().enumerate(){if mask&(1<<k)!=0{
        let old=p[a];let new=p[b];for v in &mut p{if *v==old{*v=new;}}
    }}
    (0..5).filter(|&i|!p[..i].contains(&p[i])).count() as u8
 }
 #[test] fn exhaustive_triple_loss(){
    let mut classes=[0usize;5];let mut removed=[0usize;4];
    let mut connected=[0usize;4];let mut survived=[0usize;4];let mut delta=[0usize;4];
    for mask in 0..1024{
      let base=independent(mask);let class=classify(mask).unwrap();
      classes[match class{Class::Triple=>0,Class::Double=>1,Class::Single=>2,Class::Fragile=>3,Class::Disconnected=>4}]+=1;
      let mut triple=base==1;
      for a in 0..10{for b in a+1..10{for c in b+1..10{
        let r=observe(mask,a,b,c).unwrap();let expected=mask&!((1<<a)|(1<<b)|(1<<c));
        assert_eq!(r,observe(mask,c,a,b).unwrap());
        assert_eq!((r.original,r.remaining,r.edges),(mask,expected,[a,b,c]));
        assert_eq!(r.removed,mask.count_ones()-expected.count_ones());
        assert_eq!(r.before,base);assert_eq!(r.after,independent(expected));
        assert!(r.after>=base&&u32::from(r.after-base)<=r.removed);
        let k=r.removed as usize;removed[k]+=1;delta[(r.after-base) as usize]+=1;
        if base==1{connected[k]+=1;if r.after==1{survived[k]+=1;}else{triple=false;}}
      }}}
      assert_eq!(class,if base!=1{Class::Disconnected}else if triple{Class::Triple}else{
        match spore_017::classify(mask).unwrap(){spore_017::Class::Double=>Class::Double,
        spore_017::Class::Single=>Class::Single,spore_017::Class::Fragile=>Class::Fragile,
        spore_017::Class::Disconnected=>unreachable!()}});
    }
    assert_eq!(classes,[1,25,227,475,296]);
    assert_eq!(removed,[15360,46080,46080,15360]);
    assert_eq!(connected,[5660,28860,38340,14500]);
    assert_eq!(survived,[5660,16980,16980,5660]);
    assert_eq!(delta,[62920,48530,10820,610]);
    assert_eq!(observe(1024,0,1,2),None);assert_eq!(observe(0,0,0,1),None);
    assert_eq!(observe(0,0,1,10),None);assert_eq!(classify(1024),None);
    assert_eq!(classify(1023),Some(Class::Triple));
    assert_eq!(classify(894),Some(Class::Double));
 }
}
