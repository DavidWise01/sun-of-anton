//! SPORE-016: read-only single-edge resilience of the five-spore model.
use crate::spore_015::{Network, EDGES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    pub original: u16,
    pub remaining: u16,
    pub edge: usize,
    pub active: bool,
    pub before: u8,
    pub after: u8,
}
impl Loss {
    pub fn bridge(self) -> bool { self.active && self.after > self.before }
}
pub fn observe(mask: u16, edge: usize) -> Option<Loss> {
    let n = Network::new(mask)?;
    if edge >= EDGES.len() { return None; }
    let bit = 1u16 << edge;
    let remaining = mask & !bit;
    Some(Loss { original: mask, remaining, edge, active: mask & bit != 0,
        before: n.components(), after: Network::new(remaining)?.components() })
}
pub fn resilient(mask: u16) -> Option<bool> {
    let n = Network::new(mask)?;
    Some(n.components() == 1 && (0..EDGES.len()).all(|i| !observe(mask,i).unwrap().bridge()))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn root(p: &[usize;5], mut i:usize)->usize {
        while p[i]!=i { i=p[i]; } i
    }
    fn independent(mask:u16)->u8 {
        let mut p=[0,1,2,3,4];
        for (i,&(a,b)) in EDGES.iter().enumerate() {
            if mask&(1<<i)!=0 { let x=root(&p,a); let y=root(&p,b); p[x]=y; }
        }
        (0..5).filter(|&i|p[i]==i).count() as u8
    }
    #[test]
    fn exhaustive_loss() {
        let (mut active,mut bridges,mut survive,mut fail,mut robust,mut fragile,mut disconnected,mut absent)=(0,0,0,0,0,0,0,0);
        for m in 0..1024 {
            let before=independent(m);
            for i in 0..10 {
                let r=observe(m,i).unwrap();
                assert_eq!(r.original,m);
                assert_eq!(r.before,before);
                assert_eq!(r.after,independent(r.remaining));
                assert!(r.after>=r.before && r.after<=r.before+1);
                if r.active {
                    active+=1;
                    assert_eq!(r.remaining.count_ones()+1,m.count_ones());
                    if r.bridge(){bridges+=1;}
                    if before==1 {if r.after==1 {survive+=1;} else {fail+=1;}}
                } else { absent+=1; assert_eq!(r.remaining,m); assert_eq!(r.after,before); }
            }
            if before!=1 {disconnected+=1;} else if resilient(m)==Some(true) {robust+=1;} else {fragile+=1;}
        }
        assert_eq!((active,bridges,survive,fail,robust,fragile,disconnected,absent),(5120,1500,3140,1000,253,475,296,5120));
        assert!(observe(1024,0).is_none());
        assert!(observe(0,10).is_none());
        assert_eq!(resilient(1024),None);
    }
}
