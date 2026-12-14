//! SPORE-017: read-only simultaneous two-edge removal.
use crate::spore_015::{Network, EDGES};
use crate::spore_016;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairLoss {
    pub original: u16,
    pub remaining: u16,
    pub edges: [usize;2],
    pub removed: u32,
    pub before: u8,
    pub after: u8,
}
pub fn observe(mask:u16, a:usize, b:usize)->Option<PairLoss>{
    let n=Network::new(mask)?;
    if a>=EDGES.len() || b>=EDGES.len() || a==b {return None;}
    let edges=[a.min(b),a.max(b)];
    let remaining=mask & !((1u16<<a)|(1u16<<b));
    Some(PairLoss{original:mask,remaining,edges,removed:(mask^remaining).count_ones(),
        before:n.components(),after:Network::new(remaining)?.components()})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Class { Double, Single, Fragile, Disconnected }
pub fn classify(mask:u16)->Option<Class>{
    if Network::new(mask)?.components()!=1{return Some(Class::Disconnected);}
    if !spore_016::resilient(mask)?{return Some(Class::Fragile);}
    for a in 0..10{for b in a+1..10{
        if observe(mask,a,b)?.after!=1{return Some(Class::Single);}
    }}
    Some(Class::Double)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn independent(mask:u16)->u8{
        let mut labels=[0,1,2,3,4];
        for (k,&(a,b)) in EDGES.iter().enumerate(){
            if mask&(1<<k)!=0 {
                let old=labels[a];let new=labels[b];
                for x in &mut labels {if *x==old{*x=new;}}
            }
        }
        (0..5).filter(|&i|!labels[..i].contains(&labels[i])).count() as u8
    }
    #[test]
    fn pair_census(){
        let mut classes=[0usize;4];let mut removed=[0usize;3];
        let mut connected=[0usize;3];let mut survived=[0usize;3];
        let mut delta=[0usize;3];let mut pair_cuts=0;
        for mask in 0..1024{
            let class=classify(mask).unwrap();
            classes[match class{Class::Double=>0,Class::Single=>1,Class::Fragile=>2,Class::Disconnected=>3}]+=1;
            let before=independent(mask);
            let single=before==1&&(0..10).all(|i|independent(mask&!(1<<i))==1);
            let mut double=before==1;
            for a in 0..10{for b in a+1..10{
                let r=observe(mask,a,b).unwrap();
                let expected=mask&!((1<<a)|(1<<b));
                assert_eq!(r,observe(mask,b,a).unwrap());
                assert_eq!((r.original,r.remaining,r.edges),(mask,expected,[a,b]));
                assert_eq!(r.removed,mask.count_ones()-expected.count_ones());
                assert_eq!(r.before,before);
                assert_eq!(r.after,independent(expected));
                assert!(r.after>=before&&u32::from(r.after-before)<=r.removed);
                let k=r.removed as usize;removed[k]+=1;delta[(r.after-before) as usize]+=1;
                if before==1{connected[k]+=1;if r.after==1{survived[k]+=1;}else{double=false;if single{pair_cuts+=1;}}}
            }}
            assert_eq!(class,if before!=1{Class::Disconnected}else if double{Class::Double}else if single{Class::Single}else{Class::Fragile});
        }
        assert_eq!(classes,[26,227,475,296]);assert_eq!(removed,[11520,23040,11520]);
        assert_eq!(connected,[5730,16800,10230]);assert_eq!(survived,[5730,11460,5730]);
        assert_eq!(delta,[31725,13080,1275]);assert_eq!(pair_cuts,690);
        assert!(observe(1024,0,1).is_none());assert!(observe(0,0,0).is_none());
        assert!(observe(0,0,10).is_none());assert!(observe(0,10,0).is_none());
        assert_eq!(classify(1024),None);
    }
}
