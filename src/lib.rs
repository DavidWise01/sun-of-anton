pub const CAPACITY: usize = 1024;
pub const CELLS: usize = 729;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element { Hydrogen, Oxygen, Nitrogen }
impl Element {
    pub fn polarity(self) -> i8 { match self { Self::Hydrogen => -1, Self::Oxygen => 0, Self::Nitrogen => 1 } }
    pub fn index(self) -> usize { (self.polarity()+1) as usize }
}
pub fn coordinate(mut n: usize) -> Option<[i8;6]> {
    if n >= CELLS { return None; }
    let mut d = [0;6];
    for v in &mut d { *v = (n % 3) as i8 - 1; n /= 3; }
    Some(d)
}
#[derive(Default)]
pub struct Memory { lanes: [Vec<[u8;32]>;3] }
impl Memory {
    pub fn append(&mut self, element: Element, observation: [u8;32]) -> Result<(), &'static str> {
        let lane = &mut self.lanes[element.index()];
        if lane.len() >= CAPACITY { return Err("HOLD: capacity"); }
        lane.push(observation); Ok(())
    }
    pub fn read(&self, element: Element) -> &[[u8;32]] { &self.lanes[element.index()] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn complements() {
        for n in 0..CELLS {
            let a=coordinate(n).unwrap(); let b=coordinate(CELLS-1-n).unwrap();
            for i in 0..6 { assert_eq!(a[i],-b[i]); }
        }
        assert_eq!(coordinate(364),Some([0;6])); assert_eq!(coordinate(729),None);
    }
    #[test] fn capacity() {
        let mut m=Memory::default();
        for e in [Element::Hydrogen,Element::Oxygen,Element::Nitrogen] {
            for _ in 0..CAPACITY { assert!(m.append(e,[7;32]).is_ok()); }
            assert!(m.append(e,[8;32]).is_err());
            assert_eq!(m.read(e).len(),CAPACITY);
            assert!(m.read(e).iter().all(|x| *x==[7;32]));
        }
    }
}

pub const ELEMENTS: [Element;3] = [Element::Hydrogen,Element::Oxygen,Element::Nitrogen];
fn digest(bytes: &[u8]) -> [u8;32] {
    use sha2::{Digest,Sha256};
    Sha256::digest(bytes).into()
}
#[derive(Default)]
pub struct Anton { memory: Memory, head: [u8;32], cycles: usize }
impl Anton {
    pub fn cycles(&self) -> usize { self.cycles }
    pub fn head(&self) -> [u8;32] { self.head }
    pub fn memory(&self) -> &Memory { &self.memory }
    pub fn step(&mut self) -> Result<[u8;32], &'static str> {
        self.step_with(|_| true)
    }
    pub fn step_with(&mut self, mut permit: impl FnMut(Element)->bool) -> Result<[u8;32], &'static str> {
        Calvin::admit(self)?;
        if !permit(Element::Hydrogen) { return Err("PAUSED"); }
        let acquired = Hydrogen::acquire(self.cycles, self.head)?;
        if !permit(Element::Oxygen) { return Err("PAUSED"); }
        let evaluated = Oxygen::evaluate(acquired)?;
        if !permit(Element::Nitrogen) { return Err("PAUSED"); }
        let [h,o,r] = Nitrogen::seal(evaluated);
        if !permit(Element::Nitrogen) { return Err("PAUSED"); }
        // All three admissions preflighted; exclusive mutable borrow prevents concurrent mutation.
        for (e,d) in ELEMENTS.into_iter().zip([h,o,r]) { self.memory.append(e,d)?; }
        self.head=r; self.cycles+=1; Ok(r)
    }
}
#[cfg(test)]
mod metabolism_tests {
    use super::*;
    #[test] fn deterministic_and_bounded() {
        let (mut a,mut b)=(Anton::default(),Anton::default());
        for _ in 0..CAPACITY { let previous=a.head(); assert_eq!(a.step(),b.step()); assert_ne!(previous,a.head()); }
        let head=a.head(); assert!(a.step().is_err()); assert_eq!(a.head(),head); assert_eq!(a.cycles(),CAPACITY);
        for e in ELEMENTS { assert_eq!(a.memory().read(e),b.memory().read(e)); assert_eq!(a.memory().read(e).len(),CAPACITY); }
    }
    #[test] fn sha256_known_vector() { assert_eq!(digest(b"abc"),[0xba,0x78,0x16,0xbf,0x8f,0x01,0xcf,0xea,0x41,0x41,0x40,0xde,0x5d,0xae,0x22,0x23,0xb0,0x03,0x61,0xa3,0x96,0x17,0x7a,0x9c,0xb4,0x10,0xff,0x61,0xf2,0x00,0x15,0xad]); }
}

pub const SNAPSHOT_MAX: usize = 12 + CAPACITY * 96;
impl Anton {
    /// Canonical snapshot: 8-byte version, u32 BE count, H/O/N digest triples.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut out=b"ANTON003".to_vec();
        out.extend_from_slice(&(self.cycles as u32).to_be_bytes());
        for i in 0..self.cycles {
            for e in ELEMENTS { out.extend_from_slice(&self.memory.read(e)[i]); }
        }
        out
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len()<12 || bytes.len()>SNAPSHOT_MAX || &bytes[..8]!=b"ANTON003" { return Err("HOLD: snapshot header"); }
        let n=u32::from_be_bytes(bytes[8..12].try_into().map_err(|_| "count")?) as usize;
        if n>CAPACITY || bytes.len()!=12+96*n { return Err("HOLD: snapshot length"); }
        let mut a=Self::default();
        for i in 0..n {
            a.step()?;
            for (j,e) in ELEMENTS.into_iter().enumerate() {
                let p=12+i*96+j*32;
                if a.memory.read(e)[i].as_slice()!=&bytes[p..p+32] { return Err("HOLD: ancestry"); }
            }
        }
        Ok(a)
    }
}
#[cfg(test)]
mod inheritance_tests {
    use super::*;
    #[test] fn continuation() {
        let mut a=Anton::default();
        for _ in 0..17 { a.step().unwrap(); }
        let mut b=Anton::restore(&a.snapshot()).unwrap();
        assert_eq!(a.step(),b.step());
        assert_eq!(a.snapshot(),b.snapshot());
    }
    #[test] fn mutations_and_truncation() {
        let mut a=Anton::default(); a.step().unwrap(); a.step().unwrap();
        let s=a.snapshot();
        for i in 0..s.len() {
            let mut bad=s.clone(); bad[i]^=1; assert!(Anton::restore(&bad).is_err());
            assert!(Anton::restore(&s[..i]).is_err());
        }
        let mut extra=s.clone(); extra.push(0); assert!(Anton::restore(&extra).is_err());
    }
    #[test] fn full_snapshot() {
        let mut a=Anton::default();
        for _ in 0..CAPACITY { a.step().unwrap(); }
        assert_eq!(a.snapshot().len(),SNAPSHOT_MAX);
        let mut b=Anton::restore(&a.snapshot()).unwrap();
        assert!(b.step().is_err()); assert_eq!(a.snapshot(),b.snapshot());
        assert_eq!(Anton::restore(&Anton::default().snapshot()).unwrap().cycles(),0);
    }
}

pub const REVOLUTION: usize = 360;
pub const SECTOR: usize = 120;
pub fn periodic_tick(cycles: usize) -> usize { cycles % REVOLUTION + 1 }
pub fn periodic_element(tick: usize) -> Option<Element> {
    if !(1..=REVOLUTION).contains(&tick) { return None; }
    Some(ELEMENTS[(tick-1)/SECTOR])
}
#[derive(Default)]
pub struct Machina { running: bool }
impl Machina {
    pub fn start(&mut self) { self.running=true; }
    pub fn pause(&mut self) { self.running=false; }
    pub fn running(&self) -> bool { self.running }
    pub fn pulse(&mut self, engine: &mut Anton) -> Result<Option<[u8;32]>, &'static str> {
        if !self.running { return Ok(None); }
        match engine.step() {
            Ok(r) => { if engine.cycles() == CAPACITY { self.pause(); } Ok(Some(r)) }
            Err(e) => { self.pause(); Err(e) }
        }
    }
}
#[cfg(test)]
mod machina_tests {
    use super::*;
    #[test] fn periodic_partition() {
        let mut counts=[0;3];
        for t in 1..=360 { counts[periodic_element(t).unwrap().index()]+=1; }
        assert_eq!(counts,[120;3]);
        assert_eq!(periodic_tick(359),360); assert_eq!(periodic_tick(360),1);
        assert_eq!(periodic_element(0),None); assert_eq!(periodic_element(361),None);
    }
    #[test] fn pause_resume_capacity() {
        let mut m=Machina::default(); let mut a=Anton::default();
        assert_eq!(m.pulse(&mut a),Ok(None)); m.start(); assert!(m.pulse(&mut a).unwrap().is_some());
        m.pause(); let before=a.snapshot(); assert_eq!(m.pulse(&mut a),Ok(None)); assert_eq!(before,a.snapshot());
        m.start(); for _ in 1..CAPACITY { assert!(m.pulse(&mut a).unwrap().is_some()); }
        assert!(!m.running()); m.start(); assert!(m.pulse(&mut a).is_err()); assert!(!m.running());
    }
}

pub struct Hydrogen;
pub struct Oxygen;
pub struct Nitrogen;
pub struct Acquisition { ordinal: usize, prior: [u8;32], coordinate: [i8;6], digest: [u8;32] }
pub struct Evaluation { acquisition: Acquisition, digest: [u8;32] }
impl Acquisition {
    pub fn ordinal(&self) -> usize { self.ordinal }
    pub fn coordinate(&self) -> [i8;6] { self.coordinate }
    pub fn commitment(&self) -> [u8;32] { self.digest }
}
impl Evaluation {
    pub fn commitment(&self) -> [u8;32] { self.digest }
}
impl Hydrogen {
    pub fn acquire(n: usize, prior: [u8;32]) -> Result<Acquisition, &'static str> {
        if n >= CAPACITY { return Err("HOLD: ordinal"); }
        let a=toroidal_digits(toroidal_cell(n%CELLS).ok_or("coordinate")?).ok_or("coordinate")?;
        let mut input=b"ANTON/H/1".to_vec();
        input.extend_from_slice(&(n as u64).to_be_bytes());
        input.extend_from_slice(&prior);
        input.extend(a.map(|x|(x+1) as u8));
        Ok(Acquisition{ordinal:n,prior,coordinate:a,digest:digest(&input)})
    }
}
impl Oxygen {
    pub fn evaluate(a: Acquisition) -> Result<Evaluation, &'static str> {
        let b=coordinate(CELLS-1-a.ordinal%CELLS).ok_or("complement")?;
        if a.coordinate.iter().zip(b).any(|(&x,y)|x+y!=0) { return Err("HOLD: complement"); }
        let mut input=b"ANTON/O/1".to_vec();
        input.extend_from_slice(&a.digest);
        input.extend(b.map(|x|(x+1) as u8));
        Ok(Evaluation{acquisition:a,digest:digest(&input)})
    }
}
impl Nitrogen {
    pub fn seal(e: Evaluation) -> [[u8;32];3] {
        let mut input=b"ANTON/N/1".to_vec();
        input.extend_from_slice(&e.acquisition.prior);
        input.extend_from_slice(&e.acquisition.digest);
        input.extend_from_slice(&e.digest);
        [e.acquisition.digest,e.digest,digest(&input)]
    }
}
#[cfg(test)]
mod icarium_tests {
    use super::*;
    #[test] fn historical_byte_parity() {
        let mut a=Anton::default(); let mut prior=[0;32];
        for n in 0..CAPACITY {
            let x=coordinate(n%CELLS).unwrap(); let y=coordinate(CELLS-1-n%CELLS).unwrap();
            let mut h=b"ANTON/H/1".to_vec(); h.extend_from_slice(&(n as u64).to_be_bytes()); h.extend_from_slice(&prior); h.extend(x.map(|v|(v+1) as u8)); let h=digest(&h);
            let mut o=b"ANTON/O/1".to_vec(); o.extend_from_slice(&h); o.extend(y.map(|v|(v+1) as u8)); let o=digest(&o);
            let mut r=b"ANTON/N/1".to_vec(); r.extend_from_slice(&prior); r.extend_from_slice(&h); r.extend_from_slice(&o); let r=digest(&r);
            assert_eq!(a.step(),Ok(r));
            for (e,v) in ELEMENTS.into_iter().zip([h,o,r]) { assert_eq!(a.memory().read(e)[n],v); }
            prior=r;
        }
    }
    #[test] fn typed_boundary() {
        assert!(Hydrogen::acquire(CAPACITY,[0;32]).is_err());
        let h=Hydrogen::acquire(364,[0;32]).unwrap();
        assert_eq!(h.ordinal(),364); assert_eq!(h.coordinate(),[0;6]);
        let hd=h.commitment(); let o=Oxygen::evaluate(h).unwrap(); let od=o.commitment();
        let r=Nitrogen::seal(o); assert_eq!(r[0],hd); assert_eq!(r[1],od);
    }
}

pub struct Calvin;
impl Calvin {
    pub fn remaining(engine: &Anton) -> Result<usize, &'static str> {
        if engine.cycles > CAPACITY || ELEMENTS.iter().any(|&e|engine.memory.read(e).len()!=engine.cycles) {
            return Err("HOLD: unbalanced memory");
        }
        Ok(CAPACITY-engine.cycles)
    }
    pub fn admit(engine: &Anton) -> Result<(), &'static str> {
        if Self::remaining(engine)? == 0 { return Err("HOLD: capacity"); }
        Ok(())
    }
}
#[cfg(test)]
mod calvin_tests {
    use super::*;
    #[test] fn interruption_conserves_history() {
        for boundary in 0..4 {
            let mut a=Anton::default(); a.step().unwrap(); let before=a.snapshot();
            let mut calls=0;
            assert_eq!(a.step_with(|_|{let ok=calls!=boundary;calls+=1;ok}),Err("PAUSED"));
            assert_eq!(a.snapshot(),before);
            let mut expected=Anton::restore(&before).unwrap();
            assert_eq!(a.step(),expected.step());
        }
    }
    #[test] fn remaining_budget() {
        let mut a=Anton::default();
        for n in 0..CAPACITY { assert_eq!(Calvin::remaining(&a),Ok(CAPACITY-n)); a.step().unwrap(); }
        assert_eq!(Calvin::remaining(&a),Ok(0)); assert!(Calvin::admit(&a).is_err());
    }
    #[test] fn unbalanced_rejected() {
        let mut a=Anton::default(); a.memory.append(Element::Hydrogen,[0;32]).unwrap();
        assert!(Calvin::admit(&a).is_err()); assert!(a.step().is_err());
        assert_eq!(a.memory.read(Element::Oxygen).len(),0);
    }
}

pub struct Hegomon;
impl Hegomon {
    pub fn checkpoint(engine: &Anton) -> Result<[u8;32], &'static str> {
        Calvin::remaining(engine)?;
        let restored=Anton::restore(&engine.snapshot())?;
        if restored.head()!=engine.head() { return Err("HOLD: head mismatch"); }
        let mut bytes=b"ANTON/CHECKPOINT/1".to_vec();
        bytes.extend_from_slice(&engine.snapshot());
        Ok(digest(&bytes))
    }
    pub fn verify(engine: &Anton, expected: [u8;32]) -> Result<(), &'static str> {
        if Self::checkpoint(engine)? != expected { return Err("HOLD: checkpoint mismatch"); }
        Ok(())
    }
}
#[cfg(test)]
mod hegomon_tests {
    use super::*;
    #[test] fn checkpoint_inheritance() {
        let mut a=Anton::default(); a.step().unwrap();
        let c=Hegomon::checkpoint(&a).unwrap();
        assert!(Hegomon::verify(&Anton::restore(&a.snapshot()).unwrap(),c).is_ok());
        a.step().unwrap(); assert!(Hegomon::verify(&a,c).is_err());
    }
    #[test] fn corrupted_head() {
        let mut a=Anton::default(); a.step().unwrap(); a.head[0]^=1;
        assert!(Hegomon::checkpoint(&a).is_err());
    }
}

impl Anton {
    /// Import only an equal or extending, replay-validated history.
    pub fn inherit(&mut self, bytes: &[u8], expected: [u8;32]) -> Result<(), &'static str> {
        Calvin::remaining(self)?;
        let next=Self::restore(bytes)?;
        Hegomon::verify(&next,expected)?;
        if next.cycles < self.cycles { return Err("HOLD: rollback"); }
        for e in ELEMENTS {
            if !next.memory.read(e).starts_with(self.memory.read(e)) { return Err("HOLD: divergent prefix"); }
        }
        *self=next; Ok(())
    }
}
#[cfg(test)]
mod genesis_tests {
    use super::*;
    #[test] fn every_prefix_continues() {
        let mut source=Anton::default(); let mut target=Anton::default();
        for _ in 0..CAPACITY {
            source.step().unwrap();
            target.inherit(&source.snapshot(),Hegomon::checkpoint(&source).unwrap()).unwrap();
            assert_eq!(target.head(),source.head());
        }
        assert_eq!(target.snapshot(),source.snapshot());
    }
    #[test] fn rejected_import_preserves_state() {
        let mut a=Anton::default(); a.step().unwrap(); let before=a.snapshot();
        let genesis=Anton::default();
        assert!(a.inherit(&genesis.snapshot(),Hegomon::checkpoint(&genesis).unwrap()).is_err());
        assert!(a.inherit(&before,[0;32]).is_err());
        let mut bad=before.clone(); bad[12]^=1;
        assert!(a.inherit(&bad,Hegomon::checkpoint(&a).unwrap()).is_err());
        assert_eq!(a.snapshot(),before);
    }
}

#[cfg(test)]
mod root009_tests {
    use super::*;
    #[test] fn every_continuation_boundary() {
        let mut full=Anton::default();
        for _ in 0..CAPACITY { full.step().unwrap(); }
        let bytes=full.snapshot();
        for n in 0..=CAPACITY {
            let mut prefix=bytes[..12+96*n].to_vec();
            prefix[8..12].copy_from_slice(&(n as u32).to_be_bytes());
            let mut a=Anton::restore(&prefix).unwrap();
            assert_eq!(a.snapshot(),prefix);
            if n<CAPACITY {
                assert_eq!(a.step().unwrap(),full.memory().read(Element::Nitrogen)[n]);
                for e in ELEMENTS { assert_eq!(a.memory().read(e)[n],full.memory().read(e)[n]); }
            } else { assert!(a.step().is_err()); assert_eq!(a.snapshot(),bytes); }
        }
    }
}

pub mod organic;

#[cfg(unix)]
pub mod persistence;

#[cfg(unix)]
pub mod incremental;

#[cfg(unix)]
pub mod reconcile;

pub const AXIS:usize=27;
/// Two signed balanced-ternary triples, each spanning -13..=13.
pub fn toroidal_cell(n:usize)->Option<[i8;2]>{
 if n>=CELLS{return None} Some([(n%AXIS) as i8-13,(n/AXIS) as i8-13])
}
pub fn toroidal_ordinal(a:[i8;2])->Option<usize>{
 if a.iter().any(|&v|!(-13..=13).contains(&v)){return None}
 Some((a[0]+13) as usize+AXIS*(a[1]+13) as usize)
}
pub fn toroidal_digits(a:[i8;2])->Option<[i8;6]>{
 let mut n=toroidal_ordinal(a)?;let mut d=[0;6];for v in &mut d{*v=(n%3) as i8-1;n/=3;}Some(d)
}
#[cfg(test)]
mod toroidal_tests{
 use super::*;
 #[test]fn all_cells(){for n in 0..CELLS{let a=toroidal_cell(n).unwrap();assert_eq!(toroidal_ordinal(a),Some(n));assert_eq!(toroidal_digits(a),coordinate(n));assert_eq!(toroidal_cell(CELLS-1-n),Some([-a[0],-a[1]]));}assert_eq!(toroidal_cell(364),Some([0,0]));assert_eq!(toroidal_cell(729),None);assert_eq!(toroidal_ordinal([14,0]),None);}
}

pub fn toroidal_neighbors(a:[i8;2])->Option<[[i8;2];4]>{
 toroidal_ordinal(a)?;
 let wrap=|v:i8| if v>13{-13}else if v< -13{13}else{v};
 Some([[wrap(a[0]+1),a[1]],[wrap(a[0]-1),a[1]],[a[0],wrap(a[1]+1)],[a[0],wrap(a[1]-1)]])
}
#[cfg(test)]
mod circulation_tests{
 use super::*;
 #[test]fn periodic_neighbors(){for n in 0..CELLS{let a=toroidal_cell(n).unwrap();let ns=toroidal_neighbors(a).unwrap();let x=n%27;let y=n/27;let expected=[(x+1)%27+27*y,(x+26)%27+27*y,x+27*((y+1)%27),x+27*((y+26)%27)];for i in 0..4{assert_eq!(toroidal_ordinal(ns[i]),Some(expected[i]));assert_eq!(toroidal_neighbors(ns[i]).unwrap()[i^1],a);assert_eq!(toroidal_neighbors([-a[0],-a[1]]).unwrap()[i^1],[-ns[i][0],-ns[i][1]]);}}assert_eq!(toroidal_neighbors([14,0]),None);}
}

pub const WINDING_PERIOD:usize=27;
/// One positive longitudinal step, and a poloidal step set by polarity.
pub fn toroidal_wind(a:[i8;2],e:Element)->Option<[i8;2]>{
 let ns=toroidal_neighbors(a)?;
 let b=ns[0];
 Some(match e{Element::Hydrogen=>toroidal_neighbors(b)?[3],Element::Oxygen=>b,Element::Nitrogen=>toroidal_neighbors(b)?[2]})
}
pub fn winding_path(a:[i8;2],e:Element)->Option<[[i8;2];WINDING_PERIOD]>{
 toroidal_ordinal(a)?;let mut p=[[0;2];WINDING_PERIOD];let mut at=a;
 for v in &mut p{*v=at;at=toroidal_wind(at,e)?;}Some(p)
}
#[cfg(test)]
mod winding_tests{
 use super::*;
 #[test]fn all_windings(){for n in 0..CELLS{let a=toroidal_cell(n).unwrap();for e in ELEMENTS{let p=winding_path(a,e).unwrap();let mut seen=[false;CELLS];let q=winding_path([-a[0],-a[1]],e).unwrap();for k in 0..WINDING_PERIOD{let id=toroidal_ordinal(p[k]).unwrap();assert!(!seen[id]);seen[id]=true;assert_eq!(toroidal_wind(p[k],e),Some(p[(k+1)%27]));let w=|x:i16| ((x+13).rem_euclid(27)-13) as i8;assert_eq!(p[k],[w(a[0] as i16+k as i16),w(a[1] as i16+k as i16*e.polarity() as i16)]);assert_eq!(q[(27-k)%27],[-p[k][0],-p[k][1]]);}}}assert!(winding_path([14,0],Element::Hydrogen).is_none());}
}

fn axis_wrap(v:i16)->i8{((v+13).rem_euclid(27)-13) as i8}
pub fn winding_labels(a:[i8;2])->Option<[i8;3]>{
 toroidal_ordinal(a)?;let (u,v)=(a[0] as i16,a[1] as i16);
 Some([axis_wrap(v+u),a[1],axis_wrap(v-u)])
}
pub fn winding_intersection(h:i8,n:i8)->Option<[i8;2]>{
 if !(-13..=13).contains(&h)||!(-13..=13).contains(&n){return None}
 Some([axis_wrap(14*(h as i16-n as i16)),axis_wrap(14*(h as i16+n as i16))])
}
pub fn triadic_intersection(labels:[i8;3])->Option<[i8;2]>{
 let a=winding_intersection(labels[0],labels[2])?;
 if winding_labels(a)?==labels{Some(a)}else{None}
}
#[cfg(test)]
mod interference_tests{
 use super::*;
 #[test]fn all_triples(){let mut accepted=0;for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let actual=triadic_intersection([h,o,n]);let expected=(h as i16+n as i16-2*o as i16).rem_euclid(27)==0;assert_eq!(actual.is_some(),expected);
 if let Some(a)=actual{accepted+=1;assert_eq!(winding_labels(a),Some([h,o,n]));assert_eq!(triadic_intersection([-h,-o,-n]),Some([-a[0],-a[1]]));}
 }}}assert_eq!(accepted,CELLS);}
 #[test]fn pairwise_intersections(){for h in -13i8..=13{for n in -13i8..=13{
 let a=winding_intersection(h,n).unwrap();let labels=winding_labels(a).unwrap();assert_eq!(labels[0],h);assert_eq!(labels[2],n);
 let hp=winding_path([0,h],Element::Hydrogen).unwrap();let op=winding_path([0,labels[1]],Element::Oxygen).unwrap();let np=winding_path([0,n],Element::Nitrogen).unwrap();
 for (p,q) in [(&hp,&op),(&hp,&np),(&op,&np)]{assert_eq!(p.iter().filter(|x|q.contains(*x)).count(),1);assert!(p.contains(&a)&&q.contains(&a));}
 }}assert_eq!(triadic_intersection([0,0,0]),Some([0,0]));assert_eq!(triadic_intersection([0,14,0]),None);}
}

impl Calvin {
 pub fn equilibrium(h:i8,n:i8)->Option<i8>{Some(winding_intersection(h,n)?[1])}
 pub fn regulate(labels:[i8;3])->Option<[i8;3]>{
 if !(-13..=13).contains(&labels[1]){return None}
 Some([labels[0],Self::equilibrium(labels[0],labels[2])?,labels[2]])
 }
}
#[cfg(test)]
mod equilibrium_tests{
 use super::*;
 #[test]fn every_regulation(){
 for h in -13i8..=13{for n in -13i8..=13{
 let o=Calvin::equilibrium(h,n).unwrap();
 assert_eq!((h as i16+n as i16-2*o as i16).rem_euclid(27),0);
 assert_eq!(Calvin::equilibrium(-h,-n),Some(-o));
 for initial in -13i8..=13{
 let b=Calvin::regulate([h,initial,n]).unwrap();
 assert_eq!(b,[h,o,n]);assert_eq!(Calvin::regulate(b),Some(b));assert!(triadic_intersection(b).is_some());
 }
 }}
 assert_eq!(Calvin::regulate([0,14,0]),None);
 assert_eq!(Calvin::equilibrium(-14,0),None);
 }
}

impl Calvin {
 /// Shortest signed displacement on the odd periodic oxygen axis.
 pub fn pressure(labels:[i8;3])->Option<i8>{
 let target=Self::regulate(labels)?;
 Some(axis_wrap(target[1] as i16-labels[1] as i16))
 }
}
#[cfg(test)]
mod pressure_tests{
 use super::*;
 #[test]fn full_distribution(){
 let mut hist=[0usize;27];let mut signed=0i64;let mut absolute=0i64;let mut squared=0i64;
 for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let a=[h,o,n];let d=Calvin::pressure(a).unwrap();
 hist[(d+13) as usize]+=1;signed+=d as i64;absolute+=(d as i64).abs();squared+=(d as i64).pow(2);
 assert_eq!(Calvin::pressure([-h,-o,-n]),Some(-d));
 assert_eq!(Calvin::regulate(a),Some([h,axis_wrap(o as i16+d as i16),n]));
 assert_eq!(d==0,triadic_intersection(a).is_some());
 assert_eq!(Calvin::pressure(Calvin::regulate(a).unwrap()),Some(0));
 }}}
 assert_eq!(hist,[729;27]);assert_eq!(signed,0);assert_eq!(absolute,132678);assert_eq!(squared,1194102);
 assert_eq!(Calvin::pressure([0,14,0]),None);
 }
}

impl Calvin {
 /// One signed homeostatic pulse; zero pressure is a fixed point.
 pub fn homeostatic_pulse(labels:[i8;3])->Option<[i8;3]>{
 let d=Self::pressure(labels)?;
 Some([labels[0],axis_wrap(labels[1] as i16+d.signum() as i16),labels[2]])
 }
}
#[cfg(test)]
mod homeostasis_tests{
 use super::*;
 #[test]fn exhaustive_convergence(){
 let mut transitions=0usize;let mut histogram=[0usize;14];
 for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let initial=[h,o,n];let mut a=initial;
 let length=Calvin::pressure(a).unwrap().unsigned_abs() as usize;
 histogram[length]+=1;
 for _ in 0..length{
 let d=Calvin::pressure(a).unwrap();let b=Calvin::homeostatic_pulse(a).unwrap();
 assert_eq!(Calvin::pressure(b),Some(d-d.signum()));
 assert_eq!([b[0],b[2]],[h,n]);
 assert_eq!(Calvin::homeostatic_pulse([-a[0],-a[1],-a[2]]),Some([-b[0],-b[1],-b[2]]));
 a=b;transitions+=1;
 }
 assert_eq!(Some(a),Calvin::regulate(initial));
 assert_eq!(Calvin::homeostatic_pulse(a),Some(a));
 }}}
 assert_eq!(transitions,132678);assert_eq!(histogram[0],729);
 assert!(histogram[1..].iter().all(|&n|n==1458));
 assert_eq!(Calvin::homeostatic_pulse([0,14,0]),None);
 }
}

pub const TRAJECTORY_MAX:usize=8+3+1+13*6;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Trajectory{initial:[i8;3],current:[i8;3],receipts:Vec<[i8;6]>}
impl Trajectory{
 pub fn new(a:[i8;3])->Option<Self>{Calvin::pressure(a)?;Some(Self{initial:a,current:a,receipts:Vec::new()})}
 pub fn current(&self)->[i8;3]{self.current}
 pub fn pulse(&mut self)->Option<[i8;6]>{
 let d=Calvin::pressure(self.current)?;if d==0||self.receipts.len()>=13{return None}
 let b=Calvin::homeostatic_pulse(self.current)?;
 let r=[self.receipts.len() as i8+1,d.signum(),b[0],b[1],b[2],Calvin::pressure(b)?];
 self.receipts.push(r);self.current=b;Some(r)
 }
 pub fn snapshot(&self)->Vec<u8>{
 let mut b=b"TOROID08".to_vec();b.extend(self.initial.map(|v|v as u8));b.push(self.receipts.len() as u8);
 for r in &self.receipts{b.extend(r.map(|v|v as u8));}b
 }
 pub fn restore(b:&[u8])->Option<Self>{
 if b.len()<12||b.len()>TRAJECTORY_MAX||&b[..8]!=b"TOROID08"{return None}
 let count=b[11] as usize;if count>13||b.len()!=12+6*count{return None}
 let mut t=Self::new([b[8] as i8,b[9] as i8,b[10] as i8])?;
 for r in b[12..].chunks_exact(6){if t.pulse()?.map(|v|v as u8).as_slice()!=r{return None}}Some(t)
 }
 pub fn commitment(&self)->[u8;32]{let mut b=b"ANTON/TOROID/8".to_vec();b.extend(self.snapshot());digest(&b)}
 pub fn restore_checked(b:&[u8],expected:[u8;32])->Option<Self>{let t=Self::restore(b)?;if t.commitment()==expected{Some(t)}else{None}}
}
#[cfg(test)]
mod trajectory_tests{
 use super::*;
 #[test]fn every_prefix(){let mut prefixes=0;for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let mut t=Trajectory::new([h,o,n]).unwrap();loop{let b=t.snapshot();assert_eq!(Trajectory::restore_checked(&b,t.commitment()),Some(t.clone()));prefixes+=1;if t.pulse().is_none(){break}}
 }}}assert_eq!(prefixes,152361);}
 #[test]fn mutation_and_capacity(){let mut t=Trajectory::new([-13,13,13]).unwrap();for _ in 0..13{assert!(t.pulse().is_some());}let b=t.snapshot();assert_eq!(b.len(),TRAJECTORY_MAX);assert!(t.pulse().is_none());assert_eq!(t.snapshot(),b);for i in 0..b.len(){assert!(Trajectory::restore(&b[..i]).is_none());for bit in 0..8{let mut bad=b.clone();bad[i]^=1<<bit;assert!(Trajectory::restore_checked(&bad,t.commitment()).is_none());}}}
}

impl Trajectory {
 /// Accept only a checked snapshot of this initial state and an equal or extending prefix.
 pub fn inherit(&mut self,b:&[u8],expected:[u8;32])->Option<()>{
 let next=Self::restore_checked(b,expected)?;
 if next.initial!=self.initial||!next.receipts.starts_with(&self.receipts){return None}
 *self=next;Some(())
 }
}
#[cfg(test)]
mod closure_tests{
 use super::*;
 #[test]fn prefix_inheritance(){
 let mut count=0;for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let mut t=Trajectory::new([h,o,n]).unwrap();let mut prior=t.clone();
 loop{assert_eq!(prior.inherit(&t.snapshot(),t.commitment()),Some(()));assert_eq!(prior,t);count+=1;
 let old=t.clone();if t.pulse().is_none(){break}
 let mut later=t.clone();assert_eq!(later.inherit(&old.snapshot(),old.commitment()),None);assert_eq!(later,t);
 }
 }}}assert_eq!(count,152361);
 }
 #[test]fn divergent_and_wrong_commitment(){let mut t=Trajectory::new([-13,13,13]).unwrap();let other=Trajectory::new([13,-13,-13]).unwrap();let before=t.clone();assert!(t.inherit(&other.snapshot(),other.commitment()).is_none());assert!(t.inherit(&before.snapshot(),[0;32]).is_none());assert_eq!(t,before);}
}

pub const ORIGIN_COUNT:usize=27*27*27;
pub fn origin_id(a:[i8;3])->Option<u16>{
 Calvin::pressure(a)?;
 Some((a[0] as i32+13+27*(a[1] as i32+13)+729*(a[2] as i32+13)) as u16)
}
pub fn origin_labels(id:u16)->Option<[i8;3]>{
 let n=id as usize;if n>=ORIGIN_COUNT{return None}
 Some([(n%27) as i8-13,((n/27)%27) as i8-13,(n/729) as i8-13])
}
#[derive(Default)]
pub struct TrajectoryRegistry{entries:std::collections::BTreeMap<u16,Trajectory>}
impl TrajectoryRegistry{
 pub fn len(&self)->usize{self.entries.len()}
 pub fn get(&self,id:u16)->Option<&Trajectory>{self.entries.get(&id)}
 pub fn retain(&mut self,id:u16,b:&[u8],expected:[u8;32])->Option<()>{
 let next=Trajectory::restore_checked(b,expected)?;
 if origin_id(next.initial)?!=id{return None}
 if let Some(old)=self.entries.get_mut(&id){return old.inherit(b,expected)}
 if self.entries.len()>=ORIGIN_COUNT{return None}
 self.entries.insert(id,next);Some(())
 }
}
#[cfg(test)]
mod registry_tests{
 use super::*;
 #[test]fn full_population(){
 let mut r=TrajectoryRegistry::default();let mut total=0usize;
 for id in 0..ORIGIN_COUNT as u16{
 let a=origin_labels(id).unwrap();assert_eq!(origin_id(a),Some(id));
 let mut t=Trajectory::new(a).unwrap();assert_eq!(r.retain(id,&t.snapshot(),t.commitment()),Some(()));
 let before=t.clone();while t.pulse().is_some(){}
 assert_eq!(r.retain(id,&t.snapshot(),t.commitment()),Some(()));
 if before!=t{assert_eq!(r.retain(id,&before.snapshot(),before.commitment()),None);}
 assert_eq!(r.get(id),Some(&t));total+=t.snapshot().len();
 }
 assert_eq!(r.len(),ORIGIN_COUNT);assert_eq!(total,1032264);
 for id in 0..ORIGIN_COUNT as u16{let t=r.get(id).unwrap();assert_eq!(origin_id(t.initial),Some(id));assert_eq!(Calvin::pressure(t.current()),Some(0));}
 assert_eq!(origin_labels(19683),None);
 }
 #[test]fn identity_and_commitment_isolation(){
 let mut r=TrajectoryRegistry::default();let t=Trajectory::new([0,0,0]).unwrap();let id=origin_id([0,0,0]).unwrap();
 assert!(r.retain(id+1,&t.snapshot(),t.commitment()).is_none());assert!(r.retain(id,&t.snapshot(),[0;32]).is_none());assert_eq!(r.len(),0);
 assert_eq!(r.retain(id,&t.snapshot(),t.commitment()),Some(()));assert_eq!(r.len(),1);
 }
}

pub const COLLECTIVE_MAX:usize=2+34*ORIGIN_COUNT;
impl TrajectoryRegistry{
 pub fn inventory(&self)->Vec<u8>{
 let mut b=Vec::with_capacity(2+34*self.entries.len());b.extend((self.entries.len() as u16).to_be_bytes());
 for (&id,t) in &self.entries{b.extend(id.to_be_bytes());b.extend(t.commitment());}b
 }
 pub fn collective(&self)->[u8;32]{let mut b=b"ANTON/TOROID/11".to_vec();b.extend(self.inventory());digest(&b)}
}
/// Verify a canonical, strictly ordered inventory against a caller-held digest.
pub fn verify_inventory(b:&[u8],expected:[u8;32])->bool{
 if b.len()<2||b.len()>COLLECTIVE_MAX{return false}
 let count=u16::from_be_bytes([b[0],b[1]]) as usize;
 if count>ORIGIN_COUNT||b.len()!=2+34*count{return false}
 let mut last=None;
 for row in b[2..].chunks_exact(34){let id=u16::from_be_bytes([row[0],row[1]]);if id as usize>=ORIGIN_COUNT||last.map_or(false,|p|p>=id){return false}last=Some(id);}
 let mut data=b"ANTON/TOROID/11".to_vec();data.extend(b);digest(&data)==expected
}
#[cfg(test)]
mod collective_tests{
 use super::*;
 #[test]fn ordered_inventory(){
 let mut a=TrajectoryRegistry::default();let mut b=TrajectoryRegistry::default();
 for id in [0,9841,19682]{let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();a.retain(id,&t.snapshot(),t.commitment()).unwrap();}
 for id in [19682,9841,0]{let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();b.retain(id,&t.snapshot(),t.commitment()).unwrap();}
 assert_eq!(a.inventory(),b.inventory());assert_eq!(a.collective(),b.collective());
 let bytes=a.inventory();let root=a.collective();assert!(verify_inventory(&bytes,root));
 for i in 0..bytes.len(){for bit in 0..8{let mut bad=bytes.clone();bad[i]^=1<<bit;assert!(!verify_inventory(&bad,root));}}
 for i in 0..bytes.len(){assert!(!verify_inventory(&bytes[..i],root));}
 let mut duplicate=bytes.clone();duplicate[36..38].copy_from_slice(&bytes[2..4]);let mut input=b"ANTON/TOROID/11".to_vec();input.extend(&duplicate);assert!(!verify_inventory(&duplicate,digest(&input)));
 let mut t=a.get(0).unwrap().clone();assert!(t.pulse().is_none());
 let id=origin_id([-13,13,13]).unwrap();let mut t=Trajectory::new([-13,13,13]).unwrap();a.retain(id,&t.snapshot(),t.commitment()).unwrap();let before=a.collective();t.pulse().unwrap();a.retain(id,&t.snapshot(),t.commitment()).unwrap();assert_ne!(a.collective(),before);
 }
}

pub const TREE_DEPTH:usize=9;
pub const TREE_NODES:usize=29524;
fn tree_leaf(id:u16,value:Option<[u8;32]>)->[u8;32]{
 let mut b=b"ANTON/TOROID/12/LEAF".to_vec();b.extend(id.to_be_bytes());b.push(value.is_some() as u8);if let Some(v)=value{b.extend(v)}digest(&b)
}
fn tree_parent(level:u8,children:&[[u8;32]])->[u8;32]{
 let mut b=b"ANTON/TOROID/12/NODE".to_vec();b.push(level);for c in children{b.extend(c)}digest(&b)
}
pub struct TernaryTree{levels:Vec<Vec<[u8;32]>>}
impl TernaryTree{
 pub fn from_registry(reg:&TrajectoryRegistry)->Self{
 let mut levels=vec![(0..ORIGIN_COUNT as u16).map(|id|tree_leaf(id,reg.get(id).map(Trajectory::commitment))).collect::<Vec<_>>()];
 for level in 1..=TREE_DEPTH{let next=levels[level-1].chunks_exact(3).map(|c|tree_parent(level as u8,c)).collect();levels.push(next);}
 Self{levels}
 }
 pub fn root(&self)->[u8;32]{self.levels[TREE_DEPTH][0]}
 pub fn node_count(&self)->usize{self.levels.iter().map(Vec::len).sum()}
 pub fn canonical_nodes(&self)->Vec<u8>{let mut b=Vec::with_capacity(TREE_NODES*32);for level in &self.levels{for node in level{b.extend(node)}}b}
}
#[cfg(test)]
mod tree_tests{
 use super::*;
 #[test]fn dimensions_and_domains(){
 let mut r=TrajectoryRegistry::default();let empty=TernaryTree::from_registry(&r);
 assert_eq!(empty.node_count(),TREE_NODES);assert_eq!(empty.canonical_nodes().len(),944768);
 for level in 0..=TREE_DEPTH{assert_eq!(empty.levels[level].len(),3usize.pow((9-level) as u32));}
 assert_ne!(tree_leaf(0,None),tree_leaf(1,None));assert_ne!(tree_leaf(0,None),tree_leaf(0,Some([0;32])));
 let t=Trajectory::new(origin_labels(9841).unwrap()).unwrap();r.retain(9841,&t.snapshot(),t.commitment()).unwrap();
 let occupied=TernaryTree::from_registry(&r);assert_ne!(empty.root(),occupied.root());
 for level in 0..=TREE_DEPTH{assert_eq!(empty.levels[level].iter().zip(&occupied.levels[level]).filter(|(a,b)|a!=b).count(),1);}
 }
}

pub const PROOF_BYTES:usize=18*32;
impl TernaryTree{
 pub fn proof(&self,id:u16)->Option<[[u8;32];18]>{
 origin_labels(id)?;let mut index=id as usize;let mut p=[[0;32];18];
 for level in 0..TREE_DEPTH{let base=index/3*3;let mut j=0;for k in 0..3{if k!=index%3{p[level*2+j]=self.levels[level][base+k];j+=1;}}index/=3;}
 Some(p)
 }
}
pub fn verify_origin_proof(id:u16,value:Option<[u8;32]>,proof:&[[u8;32];18],root:[u8;32])->bool{
 if origin_labels(id).is_none(){return false}
 let mut index=id as usize;let mut node=tree_leaf(id,value);
 for level in 0..TREE_DEPTH{let mut children=[[0;32];3];let mut j=0;for k in 0..3{children[k]=if k==index%3{node}else{let s=proof[level*2+j];j+=1;s};}node=tree_parent((level+1) as u8,&children);index/=3;}
 node==root
}
#[cfg(test)]
mod proof_tests{
 use super::*;
 #[test]fn all_origins(){let mut r=TrajectoryRegistry::default();for id in 0..ORIGIN_COUNT as u16{let mut t=Trajectory::new(origin_labels(id).unwrap()).unwrap();while t.pulse().is_some(){}r.retain(id,&t.snapshot(),t.commitment()).unwrap();}
 let tree=TernaryTree::from_registry(&r);let root=tree.root();for id in 0..ORIGIN_COUNT as u16{let p=tree.proof(id).unwrap();assert!(verify_origin_proof(id,r.get(id).map(Trajectory::commitment),&p,root));assert!(!verify_origin_proof(id,None,&p,root));}
 assert!(tree.proof(19683).is_none());}
 #[test]fn empty_and_mutated_proof(){let r=TrajectoryRegistry::default();let tree=TernaryTree::from_registry(&r);let root=tree.root();let p=tree.proof(9841).unwrap();assert!(verify_origin_proof(9841,None,&p,root));assert!(!verify_origin_proof(9840,None,&p,root));assert!(!verify_origin_proof(9841,Some([0;32]),&p,root));
 for i in 0..18{for j in 0..32{for bit in 0..8{let mut bad=p;bad[i][j]^=1<<bit;assert!(!verify_origin_proof(9841,None,&bad,root));}}}}
}

impl TernaryTree{
 /// Update a leaf from an already admitted registry entry, preserving all other paths.
 pub fn refresh_origin(&mut self,reg:&TrajectoryRegistry,id:u16)->Option<usize>{
 origin_labels(id)?;let mut index=id as usize;
 let next=tree_leaf(id,reg.get(id).map(Trajectory::commitment));
 if self.levels[0][index]==next{return Some(0)}
 self.levels[0][index]=next;
 for level in 1..=TREE_DEPTH{let base=index/3*3;let parent=tree_parent(level as u8,&self.levels[level-1][base..base+3]);index/=3;self.levels[level][index]=parent;}
 Some(TREE_DEPTH+1)
 }
}
#[cfg(test)]
mod incremental_tree_tests{
 use super::*;
 #[test]fn all_origin_admissions(){
 let mut r=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&r);let mut updates=0;
 for id in 0..ORIGIN_COUNT as u16{
 let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();r.retain(id,&t.snapshot(),t.commitment()).unwrap();
 assert_eq!(tree.refresh_origin(&r,id),Some(10));updates+=10;
 assert_eq!(tree.refresh_origin(&r,id),Some(0));
 let p=tree.proof(id).unwrap();assert!(verify_origin_proof(id,Some(t.commitment()),&p,tree.root()));
 }
 assert_eq!(updates,196830);assert_eq!(tree.canonical_nodes(),TernaryTree::from_registry(&r).canonical_nodes());
 let root=tree.root();assert_eq!(tree.refresh_origin(&r,19683),None);assert_eq!(tree.root(),root);
 }
 #[test]fn pulse_locality(){
 let mut r=TrajectoryRegistry::default();let id=origin_id([-13,13,13]).unwrap();let mut t=Trajectory::new([-13,13,13]).unwrap();r.retain(id,&t.snapshot(),t.commitment()).unwrap();let mut tree=TernaryTree::from_registry(&r);
 for _ in 0..13{let old=tree.canonical_nodes();t.pulse().unwrap();r.retain(id,&t.snapshot(),t.commitment()).unwrap();assert_eq!(tree.refresh_origin(&r,id),Some(10));let next=tree.canonical_nodes();assert_eq!(old.chunks_exact(32).zip(next.chunks_exact(32)).filter(|(a,b)|a!=b).count(),10);assert_eq!(next,TernaryTree::from_registry(&r).canonical_nodes());}
 }
}

pub const SUCCESSION_BYTES:usize=8+2+1+32+32+32+32+576;
/// Verify a single-origin transition. Old/new canonical snapshots are required
/// to establish prefix conservation, not merely Merkle root equality.
pub fn succession_receipt(id:u16,old:Option<&Trajectory>,new:&Trajectory,proof:&[[u8;32];18],prior:[u8;32],next:[u8;32])->Option<Vec<u8>>{
 if origin_id(new.initial)?!=id{return None}
 if let Some(t)=old{if t.initial!=new.initial||!new.receipts.starts_with(&t.receipts)||t.receipts.len()>=new.receipts.len(){return None}}
 let before=old.map(Trajectory::commitment);let after=new.commitment();
 if prior==next||!verify_origin_proof(id,before,proof,prior)||!verify_origin_proof(id,Some(after),proof,next){return None}
 let mut b=b"TOROID15".to_vec();b.extend(id.to_be_bytes());b.push(before.is_some() as u8);b.extend(before.unwrap_or([0;32]));b.extend(after);b.extend(prior);b.extend(next);for sibling in proof{b.extend(sibling)}Some(b)
}
pub fn verify_succession(b:&[u8],old:Option<&Trajectory>,new:&Trajectory,expected_prior:[u8;32],expected_next:[u8;32])->bool{
 if b.len()!=SUCCESSION_BYTES||&b[..8]!=b"TOROID15"{return false}
 let id=u16::from_be_bytes([b[8],b[9]]);let mut proof=[[0;32];18];for (s,chunk) in proof.iter_mut().zip(b[139..].chunks_exact(32)){s.copy_from_slice(chunk)}
 succession_receipt(id,old,new,&proof,expected_prior,expected_next).map_or(false,|r|r==b)
}
#[cfg(test)]
mod succession_tests{
 use super::*;
 #[test]fn admission_and_pulses(){
 let mut r=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&r);let mut t=Trajectory::new([-13,13,13]).unwrap();let id=origin_id(t.initial).unwrap();
 let prior=tree.root();let proof=tree.proof(id).unwrap();r.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&r,id).unwrap();let next=tree.root();
 let b=succession_receipt(id,None,&t,&proof,prior,next).unwrap();assert_eq!(b.len(),SUCCESSION_BYTES);assert!(verify_succession(&b,None,&t,prior,next));
 for i in 0..b.len(){for bit in 0..8{let mut bad=b.clone();bad[i]^=1<<bit;assert!(!verify_succession(&bad,None,&t,prior,next));}}
 for i in 0..b.len(){assert!(!verify_succession(&b[..i],None,&t,prior,next));}
 for _ in 0..13{let old=t.clone();let prior=tree.root();let proof=tree.proof(id).unwrap();t.pulse().unwrap();r.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&r,id).unwrap();let next=tree.root();let b=succession_receipt(id,Some(&old),&t,&proof,prior,next).unwrap();assert!(verify_succession(&b,Some(&old),&t,prior,next));assert!(succession_receipt(id,Some(&t),&old,&proof,next,prior).is_none());assert!(succession_receipt(id,Some(&t),&t,&proof,next,next).is_none());}
 }
}

pub const SUCCESSION_CAPACITY:usize=1024;
pub const LEDGER_RECORD_BYTES:usize=SUCCESSION_BYTES+2+90+90;
pub struct SuccessionLedger{initial:[u8;32],root:[u8;32],head:[u8;32],records:Vec<Vec<u8>>}
impl SuccessionLedger{
 pub fn new(initial:[u8;32])->Self{let mut b=b"ANTON/TOROID/16/GENESIS".to_vec();b.extend(initial);Self{initial,root:initial,head:digest(&b),records:Vec::new()}}
 pub fn head(&self)->[u8;32]{self.head}
 pub fn root(&self)->[u8;32]{self.root}
 pub fn len(&self)->usize{self.records.len()}
 pub fn append(&mut self,receipt:&[u8],old:Option<&Trajectory>,next:&Trajectory)->Option<()>{
 if self.len()>=SUCCESSION_CAPACITY||receipt.len()!=SUCCESSION_BYTES{return None}
 let root:[u8;32]=receipt[107..139].try_into().ok()?;
 if !verify_succession(receipt,old,next,self.root,root){return None}
 let a=old.map(Trajectory::snapshot).unwrap_or_default();let b=next.snapshot();
 let mut record=receipt.to_vec();record.push(a.len() as u8);record.extend(a);record.push(b.len() as u8);record.extend(b);
 let mut input=b"ANTON/TOROID/16/STEP".to_vec();input.extend(self.head);input.extend(&record);
 self.head=digest(&input);self.root=root;self.records.push(record);Some(())
 }
 pub fn snapshot(&self)->Vec<u8>{let mut b=b"TOROID16".to_vec();b.extend(self.initial);b.extend((self.len() as u16).to_be_bytes());for r in &self.records{b.extend(r)}b}
 pub fn restore(bytes:&[u8],expected:[u8;32])->Option<Self>{
 if bytes.len()<42||bytes.len()>42+SUCCESSION_CAPACITY*LEDGER_RECORD_BYTES||&bytes[..8]!=b"TOROID16"{return None}
 let mut l=Self::new(bytes[8..40].try_into().ok()?);let count=u16::from_be_bytes(bytes[40..42].try_into().ok()?) as usize;if count>SUCCESSION_CAPACITY{return None}
 let mut at=42;for _ in 0..count{let receipt=bytes.get(at..at+SUCCESSION_BYTES)?;at+=SUCCESSION_BYTES;
 let n=*bytes.get(at)? as usize;at+=1;if n>90{return None}let a=bytes.get(at..at+n)?;at+=n;let old=if n==0{None}else{Some(Trajectory::restore(a)?)};
 let n=*bytes.get(at)? as usize;at+=1;if n>90{return None}let next=Trajectory::restore(bytes.get(at..at+n)?)?;at+=n;l.append(receipt,old.as_ref(),&next)?;}
 if at!=bytes.len()||l.head!=expected{return None}Some(l)
 }
}
#[cfg(test)]
mod ledger16_tests{
 use super::*;
 #[test]fn capacity_and_replay(){
 let mut reg=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&reg);let mut ledger=SuccessionLedger::new(tree.root());
 for id in 0..=1024u16{let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();let prior=tree.root();let p=tree.proof(id).unwrap();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&reg,id).unwrap();let r=succession_receipt(id,None,&t,&p,prior,tree.root()).unwrap();if id==1024{let before=ledger.snapshot();assert!(ledger.append(&r,None,&t).is_none());assert_eq!(ledger.snapshot(),before);}else{assert!(ledger.append(&r,None,&t).is_some());assert!(ledger.append(&r,None,&t).is_none());}}
 assert_eq!(ledger.len(),1024);let bytes=ledger.snapshot();let restored=SuccessionLedger::restore(&bytes,ledger.head()).unwrap();assert_eq!(restored.snapshot(),bytes);assert_eq!(restored.root(),ledger.root());assert!(SuccessionLedger::restore(&bytes,[0;32]).is_none());assert!(SuccessionLedger::restore(&bytes[..bytes.len()-1],ledger.head()).is_none());
 }
}

impl SuccessionLedger{
 pub fn inherit(&mut self,bytes:&[u8],expected:[u8;32])->Option<()>{
 let next=Self::restore(bytes,expected)?;
 if next.initial!=self.initial||!next.records.starts_with(&self.records){return None}
 *self=next;Some(())
 }
}
#[cfg(test)]
mod restoration17_tests{
 use super::*;
 #[test]fn retained_prefix_and_wrong_anchor(){
 let mut reg=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&reg);let mut ledger=SuccessionLedger::new(tree.root());let mut saved=SuccessionLedger::new(tree.root());
 let mut history=vec![(ledger.snapshot(),ledger.head())];
 for id in 0..=13u16{let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();let prior=tree.root();let p=tree.proof(id).unwrap();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&reg,id).unwrap();let r=succession_receipt(id,None,&t,&p,prior,tree.root()).unwrap();ledger.append(&r,None,&t).unwrap();let bytes=ledger.snapshot();saved.inherit(&bytes,ledger.head()).unwrap();assert_eq!(saved.snapshot(),bytes);history.push((bytes,ledger.head()));}
 let before=saved.snapshot();for (bytes,head) in &history[..14]{assert!(saved.inherit(bytes,*head).is_none());assert_eq!(saved.snapshot(),before);}
 let other=SuccessionLedger::new([7;32]);assert!(saved.inherit(&other.snapshot(),other.head()).is_none());assert!(saved.inherit(&before,[0;32]).is_none());assert_eq!(saved.snapshot(),before);
 }
}

impl SuccessionLedger{
 /// Prepare a verified append without modifying the input ledger or registry.
 /// A storage adapter must atomically publish both outputs.
 pub fn prepare_admission(&self,reg:&TrajectoryRegistry,id:u16,next:&Trajectory)->Option<(Vec<u8>,[u8;32])>{
 if self.len()>=SUCCESSION_CAPACITY||origin_id(next.initial)?!=id{return None}
 let tree=TernaryTree::from_registry(reg);if tree.root()!=self.root{return None}
 let proof=tree.proof(id)?;let old=reg.get(id);
 let mut index=id as usize;let mut node=tree_leaf(id,Some(next.commitment()));
 for level in 0..TREE_DEPTH{let mut children=[[0;32];3];let mut j=0;for k in 0..3{children[k]=if k==index%3{node}else{let s=proof[level*2+j];j+=1;s};}node=tree_parent((level+1) as u8,&children);index/=3;}
 let receipt=succession_receipt(id,old,next,&proof,self.root,node)?;
 let mut candidate=Self::restore(&self.snapshot(),self.head)?;candidate.append(&receipt,old,next)?;
 Some((candidate.snapshot(),candidate.head()))
 }
}
#[cfg(test)]
mod unified18_tests{
 use super::*;
 #[test]fn immutable_preparation(){
 let mut reg=TrajectoryRegistry::default();let mut ledger=SuccessionLedger::new(TernaryTree::from_registry(&reg).root());let id=origin_id([-13,13,13]).unwrap();let mut t=Trajectory::new([-13,13,13]).unwrap();
 for _ in 0..14{
 let before=ledger.snapshot();let inventory=reg.inventory();
 let (b,head)=ledger.prepare_admission(&reg,id,&t).unwrap();assert_eq!(ledger.snapshot(),before);assert_eq!(reg.inventory(),inventory);
 let successor=SuccessionLedger::restore(&b,head).unwrap();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();assert_eq!(successor.root(),TernaryTree::from_registry(&reg).root());assert!(ledger.prepare_admission(&reg,id,&t).is_none());ledger=successor;
 assert!(ledger.prepare_admission(&reg,id,&t).is_none());t.pulse();
 }
 assert_eq!(ledger.len(),14);assert!(ledger.prepare_admission(&reg,id+1,&t).is_none());
 }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AdmissionObservation{Predecessor,Successor,Extended,Conflict}
/// Observe authenticated ledger state against an exact prepared successor.
/// No write, repair or authorization is performed.
pub fn observe_admission(prior:&SuccessionLedger,prepared:&SuccessionLedger,actual:&SuccessionLedger)->AdmissionObservation{
 use AdmissionObservation::*;
 if prior.initial!=prepared.initial||prepared.len()!=prior.len()+1||!prepared.records.starts_with(&prior.records){return Conflict}
 if actual.initial!=prior.initial{return Conflict}
 if actual.records==prior.records&&actual.head==prior.head{return Predecessor}
 if actual.records==prepared.records&&actual.head==prepared.head{return Successor}
 if actual.len()>prepared.len()&&actual.records.starts_with(&prepared.records){return Extended}
 Conflict
}
#[cfg(test)]
mod observation20_tests{
 use super::*;
 #[test]fn reconcile_without_mutation(){
 use AdmissionObservation::*;
 let mut reg=TrajectoryRegistry::default();let prior=SuccessionLedger::new(TernaryTree::from_registry(&reg).root());
 let t=Trajectory::new(origin_labels(0).unwrap()).unwrap();let (b,h)=prior.prepare_admission(&reg,0,&t).unwrap();let prepared=SuccessionLedger::restore(&b,h).unwrap();
 let alternate=Trajectory::new(origin_labels(1).unwrap()).unwrap();let (a,k)=prior.prepare_admission(&reg,1,&alternate).unwrap();let conflict=SuccessionLedger::restore(&a,k).unwrap();
 reg.retain(0,&t.snapshot(),t.commitment()).unwrap();let (b,h)=prepared.prepare_admission(&reg,1,&alternate).unwrap();let extended=SuccessionLedger::restore(&b,h).unwrap();
 for (actual,expected) in [(&prior,Predecessor),(&prepared,Successor),(&extended,Extended),(&conflict,Conflict)]{let before=actual.snapshot();assert_eq!(observe_admission(&prior,&prepared,actual),expected);assert_eq!(actual.snapshot(),before);}
 assert_eq!(observe_admission(&prior,&extended,&extended),Conflict);
 }
}

pub const INTENT_BYTES:usize=8+2+32*4;
pub fn admission_intent(prior:&SuccessionLedger,prepared:&SuccessionLedger)->Option<Vec<u8>>{
 if observe_admission(prior,prepared,prepared)!=AdmissionObservation::Successor{return None}
 let mut b=b"TOROID21".to_vec();b.extend((prepared.len() as u16).to_be_bytes());b.extend(prior.head());b.extend(prepared.head());b.extend(prior.root());b.extend(prepared.root());Some(b)
}
pub fn verify_admission_intent(b:&[u8],prior:&SuccessionLedger,prepared:&SuccessionLedger)->bool{
 admission_intent(prior,prepared).map_or(false,|v|v==b)
}
#[cfg(test)]
mod intent21_tests{
 use super::*;
 #[test]fn canonical_intent(){
 let reg=TrajectoryRegistry::default();let prior=SuccessionLedger::new(TernaryTree::from_registry(&reg).root());
 let t=Trajectory::new(origin_labels(0).unwrap()).unwrap();let (b,h)=prior.prepare_admission(&reg,0,&t).unwrap();let next=SuccessionLedger::restore(&b,h).unwrap();
 let intent=admission_intent(&prior,&next).unwrap();assert_eq!(intent.len(),INTENT_BYTES);assert!(verify_admission_intent(&intent,&prior,&next));
 for i in 0..INTENT_BYTES{for bit in 0..8{let mut bad=intent.clone();bad[i]^=1<<bit;assert!(!verify_admission_intent(&bad,&prior,&next));}assert!(!verify_admission_intent(&intent[..i],&prior,&next));}
 assert!(admission_intent(&next,&prior).is_none());
 }
}

pub const ACK_BYTES:usize=8+32+2+32+32;
pub fn acknowledgment(prior:&SuccessionLedger,prepared:&SuccessionLedger,actual:&SuccessionLedger)->Option<Vec<u8>>{
 if !matches!(observe_admission(prior,prepared,actual),AdmissionObservation::Successor|AdmissionObservation::Extended){return None}
 let mut input=b"ANTON/TOROID/21/INTENT".to_vec();input.extend(admission_intent(prior,prepared)?);
 let mut b=b"TOROID22".to_vec();b.extend(digest(&input));b.extend((actual.len() as u16).to_be_bytes());b.extend(actual.head());b.extend(actual.root());Some(b)
}
#[cfg(test)]
mod acknowledgment22_tests{
 use super::*;
 #[test]fn acknowledgment_requires_surviving_intent(){
 let mut reg=TrajectoryRegistry::default();let prior=SuccessionLedger::new(TernaryTree::from_registry(&reg).root());
 let t=Trajectory::new(origin_labels(0).unwrap()).unwrap();let (b,h)=prior.prepare_admission(&reg,0,&t).unwrap();let prepared=SuccessionLedger::restore(&b,h).unwrap();
 assert!(acknowledgment(&prior,&prepared,&prior).is_none());let ack=acknowledgment(&prior,&prepared,&prepared).unwrap();assert_eq!(ack.len(),ACK_BYTES);
 let alternate=Trajectory::new(origin_labels(1).unwrap()).unwrap();let (b,h)=prior.prepare_admission(&reg,1,&alternate).unwrap();let conflict=SuccessionLedger::restore(&b,h).unwrap();assert!(acknowledgment(&prior,&prepared,&conflict).is_none());
 reg.retain(0,&t.snapshot(),t.commitment()).unwrap();let (b,h)=prepared.prepare_admission(&reg,1,&alternate).unwrap();let extended=SuccessionLedger::restore(&b,h).unwrap();assert_ne!(acknowledgment(&prior,&prepared,&extended).unwrap(),ack);
 }
}

pub const COMPACT_ARCHIVE_BYTES:usize=INTENT_BYTES+ACK_BYTES;
impl SuccessionLedger{
 pub fn prefix(&self,n:usize)->Option<Self>{
 if n>self.len(){return None}
 let mut b=self.snapshot();let size=42+self.records[..n].iter().map(Vec::len).sum::<usize>();b.truncate(size);b[40..42].copy_from_slice(&(n as u16).to_be_bytes());
 let mut head=Self::new(self.initial).head();for record in &self.records[..n]{let mut input=b"ANTON/TOROID/16/STEP".to_vec();input.extend(head);input.extend(record);head=digest(&input);}
 Self::restore(&b,head)
 }
}
pub fn verify_compact_archive(bytes:&[u8],ledger:&SuccessionLedger)->bool{
 if bytes.len()!=COMPACT_ARCHIVE_BYTES{return false}
 let n=u16::from_be_bytes([bytes[8],bytes[9]]) as usize;let m=u16::from_be_bytes([bytes[178],bytes[179]]) as usize;
 if n==0||m<n||m>ledger.len(){return false}
 let (Some(prior),Some(prepared),Some(actual))=(ledger.prefix(n-1),ledger.prefix(n),ledger.prefix(m))else{return false};
 verify_admission_intent(&bytes[..INTENT_BYTES],&prior,&prepared)&&acknowledgment(&prior,&prepared,&actual).map_or(false,|a|a==bytes[INTENT_BYTES..])
}
#[cfg(test)]
mod compact23_tests{
 use super::*;
 #[test]fn compact_replay_and_mutations(){
 let mut reg=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&reg);let mut l=SuccessionLedger::new(tree.root());
 for id in 0..3u16{let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();let prior=tree.root();let p=tree.proof(id).unwrap();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&reg,id).unwrap();let r=succession_receipt(id,None,&t,&p,prior,tree.root()).unwrap();l.append(&r,None,&t).unwrap();}
 let prior=l.prefix(0).unwrap();let prepared=l.prefix(1).unwrap();let actual=l.prefix(2).unwrap();let mut b=admission_intent(&prior,&prepared).unwrap();b.extend(acknowledgment(&prior,&prepared,&actual).unwrap());assert_eq!(b.len(),244);assert!(verify_compact_archive(&b,&l));assert!(!verify_compact_archive(&b,&prepared));
 for i in 0..244{for bit in 0..8{let mut bad=b.clone();bad[i]^=1<<bit;assert!(!verify_compact_archive(&bad,&l));}assert!(!verify_compact_archive(&b[..i],&l));}
 }
}

pub fn verify_archive_inventory(entries:&[Vec<u8>],ledger:&SuccessionLedger,expected_count:usize)->bool{
 if expected_count>ledger.len()||entries.len()!=expected_count{return false}
 let mut seen=std::collections::BTreeSet::new();
 for b in entries{
 if !verify_compact_archive(b,ledger){return false}
 let n=u16::from_be_bytes([b[8],b[9]]) as usize;
 if n>expected_count||!seen.insert(n){return false}
 }
 seen.len()==expected_count
}
#[cfg(test)]
mod inventory24_tests{
 use super::*;
 #[test]fn complete_and_missing_inventory(){
 let mut reg=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&reg);let mut l=SuccessionLedger::new(tree.root());let mut entries=Vec::new();
 for id in 0..3u16{let prior=l.prefix(l.len()).unwrap();let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();let p=tree.proof(id).unwrap();let root=tree.root();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&reg,id).unwrap();let r=succession_receipt(id,None,&t,&p,root,tree.root()).unwrap();l.append(&r,None,&t).unwrap();let mut b=admission_intent(&prior,&l).unwrap();b.extend(acknowledgment(&prior,&l,&l).unwrap());entries.push(b);}
 assert!(verify_archive_inventory(&entries,&l,3));entries.reverse();assert!(verify_archive_inventory(&entries,&l,3));assert!(!verify_archive_inventory(&entries[..2],&l,3));entries[0]=entries[1].clone();assert!(!verify_archive_inventory(&entries,&l,3));
 }
}

pub fn archive_commitment(entries:&[Vec<u8>],ledger:&SuccessionLedger,expected:usize)->Option<[u8;32]>{
 if !verify_archive_inventory(entries,ledger,expected){return None}
 let mut sorted=entries.iter().collect::<Vec<_>>();sorted.sort_by_key(|b|u16::from_be_bytes([b[8],b[9]]));
 let mut b=b"ANTON/TOROID/26/INVENTORY".to_vec();b.extend((expected as u16).to_be_bytes());for r in sorted{b.extend(r)}Some(digest(&b))
}
#[cfg(test)]
mod commitment26_tests{
 use super::*;
 #[test]fn canonical_order_and_substitution(){
 let mut reg=TrajectoryRegistry::default();let mut tree=TernaryTree::from_registry(&reg);let mut l=SuccessionLedger::new(tree.root());let mut entries=Vec::new();
 let empty=archive_commitment(&[],&l,0).unwrap();
 for id in 0..3u16{let prior=l.prefix(l.len()).unwrap();let t=Trajectory::new(origin_labels(id).unwrap()).unwrap();let p=tree.proof(id).unwrap();let root=tree.root();reg.retain(id,&t.snapshot(),t.commitment()).unwrap();tree.refresh_origin(&reg,id).unwrap();let r=succession_receipt(id,None,&t,&p,root,tree.root()).unwrap();l.append(&r,None,&t).unwrap();let mut b=admission_intent(&prior,&l).unwrap();b.extend(acknowledgment(&prior,&l,&l).unwrap());entries.push(b);}
 let h=archive_commitment(&entries,&l,3).unwrap();assert_ne!(h,empty);entries.reverse();assert_eq!(archive_commitment(&entries,&l,3),Some(h));assert!(archive_commitment(&entries[..2],&l,3).is_none());entries[0][100]^=1;assert!(archive_commitment(&entries,&l,3).is_none());
 }
}

pub const WITNESS_BYTES:usize=74;
pub fn archive_witness(entries:&[Vec<u8>],ledger:&SuccessionLedger,count:usize)->Option<Vec<u8>>{
 let commitment=archive_commitment(entries,ledger,count)?;let prefix=ledger.prefix(count)?;
 let mut b=b"TOROID28".to_vec();b.extend((count as u16).to_be_bytes());b.extend(commitment);b.extend(prefix.head());Some(b)
}
pub fn verify_archive_witness(bytes:&[u8],entries:&[Vec<u8>],ledger:&SuccessionLedger,count:usize)->bool{
 archive_witness(entries,ledger,count).map_or(false,|b|b==bytes)
}
#[cfg(test)]
mod witness28_tests{
 use super::*;
 #[test]fn exact_external_witness(){
 let l=SuccessionLedger::new(TernaryTree::from_registry(&TrajectoryRegistry::default()).root());let b=archive_witness(&[],&l,0).unwrap();assert_eq!(b.len(),74);assert!(verify_archive_witness(&b,&[],&l,0));
 for i in 0..74{for bit in 0..8{let mut bad=b.clone();bad[i]^=1<<bit;assert!(!verify_archive_witness(&bad,&[],&l,0));}assert!(!verify_archive_witness(&b[..i],&[],&l,0));}
 let foreign=SuccessionLedger::new([7;32]);assert!(!verify_archive_witness(&b,&[],&foreign,0));
 }
}

pub const WITNESS_SUCCESSION_BYTES:usize=262;
pub fn witness_succession(entries:&[Vec<u8>],ledger:&SuccessionLedger)->Option<Vec<u8>>{
 let n=entries.len();if n==0||!verify_archive_inventory(entries,ledger,n){return None}
 let prior=entries.iter().filter(|b|(u16::from_be_bytes([b[8],b[9]]) as usize) < n).cloned().collect::<Vec<_>>();
 let last=entries.iter().find(|b|u16::from_be_bytes([b[8],b[9]]) as usize==n)?;
 let mut b=b"TOROID29".to_vec();b.extend(archive_witness(&prior,ledger,n-1)?);b.extend(&last[138..]);b.extend(archive_witness(entries,ledger,n)?);Some(b)
}
pub fn verify_witness_succession(b:&[u8],entries:&[Vec<u8>],ledger:&SuccessionLedger)->bool{
 witness_succession(entries,ledger).map_or(false,|v|v==b)
}
#[cfg(test)]
mod witness29_tests{
 use super::*;
 #[test]fn exact_succession(){
 let reg=TrajectoryRegistry::default();let prior=SuccessionLedger::new(TernaryTree::from_registry(&reg).root());
 let t=Trajectory::new(origin_labels(0).unwrap()).unwrap();let (b,h)=prior.prepare_admission(&reg,0,&t).unwrap();let l=SuccessionLedger::restore(&b,h).unwrap();let mut d=admission_intent(&prior,&l).unwrap();d.extend(acknowledgment(&prior,&l,&l).unwrap());let rows=vec![d];let b=witness_succession(&rows,&l).unwrap();assert_eq!(b.len(),262);assert!(verify_witness_succession(&b,&rows,&l));
 for i in 0..262{for bit in 0..8{let mut bad=b.clone();bad[i]^=1<<bit;assert!(!verify_witness_succession(&bad,&rows,&l));}assert!(!verify_witness_succession(&b[..i],&rows,&l));}
 assert!(witness_succession(&[],&l).is_none());
 }
}

pub mod matrix;

pub mod mirrored;

pub mod unit_tensor;

pub mod temporal_memristor;


// NEMESIS-001: observation-only epistemic audit. No automatic repair or execution.
pub mod nemesis {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Evidence { Unknown, Pass, Fail }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Verdict { Hold, Balanced, Correct }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Audit { pub declared: [bool; 6], pub observed: [Evidence; 6] }
    // Six directions: identity, ancestry, authentication, persistence, replay, publication.
    impl Audit {
        pub fn hubris_drift(&self) -> u8 {
            self.declared.iter().zip(self.observed.iter())
                .filter(|(claim, evidence)| **claim && **evidence != Evidence::Pass).count() as u8
        }
        pub fn verdict(&self) -> Verdict {
            if self.observed.contains(&Evidence::Fail) { Verdict::Correct }
            else if self.observed.contains(&Evidence::Unknown) { Verdict::Hold }
            else { Verdict::Balanced }
        }
        pub fn admissible(&self) -> bool { self.verdict() == Verdict::Balanced && self.hubris_drift() == 0 }
    }
    #[test]
    fn exhaustive_semantic_audit() {
        for n in 0..729 {
            let mut v=n; let mut observed=[Evidence::Unknown;6];
            for e in &mut observed { *e=match v%3 {0=>Evidence::Unknown,1=>Evidence::Pass,_=>Evidence::Fail};v/=3; }
            for mask in 0..64 {
                let declared=core::array::from_fn(|i| mask&(1<<i)!=0);
                let a=Audit{declared,observed};
                let expected=(0..6).filter(|&i|declared[i]&&observed[i]!=Evidence::Pass).count() as u8;
                assert_eq!(a.hubris_drift(),expected);
                assert_eq!(a.admissible(),observed.iter().all(|e|*e==Evidence::Pass));
                assert_eq!(a.verdict()==Verdict::Correct,observed.contains(&Evidence::Fail));
            }
        }
    }
}


// NEMESIS-003: descriptive convergence controls, never a causal inference engine.
pub mod convergence {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Evidence { Unknown, Absent, Present }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Comparison {
        pub semantic: Evidence, pub structural: Evidence, pub methodological: Evidence,
        pub shared_constraints: Evidence, pub earlier_record: Evidence, pub direct_lineage: Evidence,
    }
    impl Comparison {
        pub fn overlap(&self)->u8 {
            [self.semantic,self.structural,self.methodological].iter().filter(|&&x|x==Evidence::Present).count() as u8
        }
        // A shared label is not proof of structure, and chronology is not proof of lineage.
        pub fn lineage_evidence(&self)->Evidence { self.direct_lineage }
        pub fn constraint_convergence_candidate(&self)->bool {
            self.structural==Evidence::Present && self.shared_constraints==Evidence::Present
        }
    }
    #[test] fn exhaustive_convergence_controls(){
        for n in 0..729usize {
            let mut x=n; let mut a=[Evidence::Unknown;6];
            for e in &mut a { *e=match x%3 {0=>Evidence::Unknown,1=>Evidence::Absent,_=>Evidence::Present};x/=3; }
            let c=Comparison{semantic:a[0],structural:a[1],methodological:a[2],shared_constraints:a[3],earlier_record:a[4],direct_lineage:a[5]};
            assert_eq!(c.overlap(),a[..3].iter().filter(|&&e|e==Evidence::Present).count() as u8);
            assert_eq!(c.lineage_evidence(),a[5]);
            assert_eq!(c.constraint_convergence_candidate(),a[1]==Evidence::Present&&a[3]==Evidence::Present);
        }
    }
}


// NEMESIS-004: exact feature-set distance, bounded 9-feature vocabulary.
// Descriptive overlap only; feature selection is external and must be documented.
pub mod semantic_gravity {
    pub const MASK:u16=511;
    #[derive(Debug,Clone,Copy,PartialEq,Eq)]
    pub struct Ratio { pub numerator:u32, pub denominator:u32 }
    pub fn similarity(a:u16,b:u16)->Option<Ratio>{
        if (a|b)&!MASK!=0 || a|b==0{return None}
        Some(Ratio{numerator:(a&b).count_ones(),denominator:(a|b).count_ones()})
    }
    pub fn distance(a:u16,b:u16)->Option<Ratio>{
        let r=similarity(a,b)?;
        Some(Ratio{numerator:r.denominator-r.numerator,denominator:r.denominator})
    }
    // Empirical frequency only. Zero observations do not establish impossibility.
    pub fn frequency(hits:u32,total:u32)->Option<Ratio>{
        if total==0||hits>total{return None}
        Some(Ratio{numerator:hits,denominator:total})
    }
    #[test]fn exhaustive_semantic_distance(){
        for a in 0..=MASK {for b in 0..=MASK{
            if a|b==0{assert_eq!(similarity(a,b),None);assert_eq!(distance(a,b),None);continue}
            let j=similarity(a,b).unwrap();let d=distance(a,b).unwrap();
            assert_eq!(similarity(b,a),Some(j));
            assert_eq!(j.numerator+d.numerator,j.denominator);
            assert!(j.numerator<=j.denominator);
            assert_eq!(d.numerator==0,a==b);
            assert_eq!(j.numerator==0,a&b==0);
        }}
        assert_eq!(similarity(512,1),None);
        assert_eq!(frequency(1,0),None);
        assert_eq!(frequency(2,1),None);
        assert_eq!(frequency(0,10),Some(Ratio{numerator:0,denominator:10}));
    }
}


// NEMESIS-005: directed associative walks, not causal inference.
pub mod semantic_orbit {
    pub const N:usize=9;
    pub const MAX_STEPS:usize=360;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Edge { Unknown, Absent, Associated }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Walk { Open, Closed, Hold, Rejected }
    pub struct Graph { pub edges:[[Edge;N];N] }
    impl Graph {
        pub fn walk(&self,path:&[usize])->Walk {
            if path.len()<2 || path.len()>MAX_STEPS+1 || path.iter().any(|&v|v>=N) {return Walk::Rejected}
            let mut unknown=false;
            for p in path.windows(2) {match self.edges[p[0]][p[1]] {
                Edge::Absent=>return Walk::Rejected,Edge::Unknown=>unknown=true,Edge::Associated=>{}
            }}
            if unknown {Walk::Hold} else if path.first()==path.last(){Walk::Closed}else{Walk::Open}
        }
    }
    #[test]fn exhaustive_triangular_orbits(){
        use Edge::*;use Walk::*;
        for a in 0..N {for b in 0..N {for c in 0..N {
            if a==b||b==c||c==a{continue}
            for n in 0..27 {
                let mut g=Graph{edges:[[Unknown;N];N]};
                let e=[Unknown,Absent,Associated];
                let v=[e[n%3],e[(n/3)%3],e[n/9]];
                g.edges[a][b]=v[0];g.edges[b][c]=v[1];g.edges[c][a]=v[2];
                let expected=if v.contains(&Absent){Rejected}else if v.contains(&Unknown){Hold}else{Closed};
                assert_eq!(g.walk(&[a,b,c,a]),expected);
                assert_eq!(g.walk(&[a,c,b,a]),Hold);
                let expected_open=if v[..2].contains(&Absent){Rejected}else if v[..2].contains(&Unknown){Hold}else{Open};
                assert_eq!(g.walk(&[a,b,c]),expected_open);
            }
        }}}
    }
    #[test]fn orbital_bounds(){
        use Edge::*;use Walk::*;
        let g=Graph{edges:[[Associated;N];N]};
        assert_eq!(g.walk(&[]),Rejected);
        assert_eq!(g.walk(&[0]),Rejected);
        assert_eq!(g.walk(&[0,N]),Rejected);
        assert_eq!(g.walk(&[0;MAX_STEPS+2]),Rejected);
        assert_eq!(g.walk(&[0;MAX_STEPS+1]),Closed);
        assert_eq!(g.walk(&[0,1]),Open);
    }
}


// NEMESIS-006: three two-edge paths with explicit vertex-disjointness.
pub mod semantic_resonance {
    use super::semantic_orbit::{Graph,Walk,N};
    #[derive(Debug,PartialEq,Eq)]
    pub enum Verdict { Rejected, Hold, Shared, Distinct }
    pub fn evaluate(g:&Graph,paths:[[usize;3];3])->Verdict {
        let target=paths[0][2];
        if target>=N || paths.iter().any(|p|p[2]!=target || p[0]>=N || p[1]>=N || p[0]==p[1] || p[0]==target || p[1]==target){return Verdict::Rejected}
        let mut hold=false; let mut shared=false;let mut seen=0u16;
        for p in paths {
            match g.walk(&p){Walk::Rejected=>return Verdict::Rejected,Walk::Hold=>hold=true,_=>{}}
            for v in [p[0],p[1]] {let bit=1u16<<v;shared|=seen&bit!=0;seen|=bit;}
        }
        if hold{Verdict::Hold}else if shared{Verdict::Shared}else{Verdict::Distinct}
    }
    #[test]fn exhaustive_resonance_edges(){
        use super::semantic_orbit::Edge::*;
        for n in 0..729usize{
            let mut g=Graph{edges:[[Unknown;N];N]};
            let paths=[[0,1,8],[2,3,8],[4,5,8]];
            let mut x=n;let mut absent=false;let mut unknown=false;
            for p in paths{for e in p.windows(2){let v=[Unknown,Absent,Associated][x%3];x/=3;absent|=v==Absent;unknown|=v==Unknown;g.edges[e[0]][e[1]]=v;}}
            assert_eq!(evaluate(&g,paths),if absent{Verdict::Rejected}else if unknown{Verdict::Hold}else{Verdict::Distinct});
        }
    }
    #[test]fn exhaustive_resonance_vertices(){
        use super::semantic_orbit::Edge::Associated;
        let g=Graph{edges:[[Associated;N];N]};
        for n in 0..262144usize{
            let mut x=n;let mut v=[0usize;6];for a in &mut v{*a=x%8;x/=8;}
            let paths=[[v[0],v[1],8],[v[2],v[3],8],[v[4],v[5],8]];
            let invalid=v[0]==v[1]||v[2]==v[3]||v[4]==v[5];
            let duplicate=(0..6).any(|i|(i+1..6).any(|j|v[i]==v[j]));
            assert_eq!(evaluate(&g,paths),if invalid{Verdict::Rejected}else if duplicate{Verdict::Shared}else{Verdict::Distinct});
        }
        assert_eq!(evaluate(&g,[[0,1,8],[2,3,7],[4,5,8]]),Verdict::Rejected);
        assert_eq!(evaluate(&g,[[0,9,8],[2,3,8],[4,5,8]]),Verdict::Rejected);
        assert_eq!(evaluate(&g,[[0,8,8],[2,3,8],[4,5,8]]),Verdict::Rejected);
    }
}


// NEMESIS-007: discrete signed semantic contributions, not physical waves.
// Unknown is distinct from an observed neutral contribution.
pub mod semantic_interference {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Signal { Unknown, Negative, Neutral, Positive }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Report { pub lower:i8, pub upper:i8, pub known:u8, pub positive:u8, pub negative:u8 }
    pub fn evaluate(signals:[Signal;3])->Report {
        let mut r=Report{lower:0,upper:0,known:0,positive:0,negative:0};
        for s in signals {
            match s {
                Signal::Unknown=>{r.lower-=1;r.upper+=1;},
                Signal::Negative=>{r.lower-=1;r.upper-=1;r.known+=1;r.negative+=1;},
                Signal::Neutral=>{r.known+=1;},
                Signal::Positive=>{r.lower+=1;r.upper+=1;r.known+=1;r.positive+=1;}
            }
        }
        r
    }
    impl Report {
        pub fn exact(&self)->Option<i8>{if self.known==3{Some(self.lower)}else{None}}
        pub fn cancellation(&self)->bool{self.exact()==Some(0)&&self.positive>0&&self.negative>0}
    }
    #[test]fn exhaustive_interference(){
        use Signal::*;
        let states=[Unknown,Negative,Neutral,Positive];
        let mut histogram=[0usize;7];
        for a in 0..4 {for b in 0..4 {for c in 0..4 {
            let s=[states[a],states[b],states[c]];
            let r=evaluate(s);
            let mut outcomes=Vec::new();
            for x in -1i8..=1 {for y in -1i8..=1 {for z in -1i8..=1 {
                if s.iter().zip([x,y,z]).all(|(v,n)|match v{Unknown=>true,Negative=>n == -1,Neutral=>n==0,Positive=>n==1}){outcomes.push(x+y+z);}
            }}}
            assert_eq!(r.lower,*outcomes.iter().min().unwrap());
            assert_eq!(r.upper,*outcomes.iter().max().unwrap());
            assert_eq!(r.exact(),if s.contains(&Unknown){None}else{Some(outcomes[0])});
            assert_eq!(r.cancellation(),!s.contains(&Unknown)&&s.contains(&Negative)&&s.contains(&Positive)&&outcomes[0]==0);
            assert_eq!(r,evaluate([s[2],s[0],s[1]]));
            if let Some(v)=r.exact(){histogram[(v+3) as usize]+=1;}
        }}}
        assert_eq!(histogram,[1,3,6,7,6,3,1]);
    }
}


// NEMESIS-008: preserve gross activity alongside signed polarity.
pub mod semantic_conservation {
    use super::semantic_interference::Signal;
    pub struct Ledger;
    impl Ledger {
        // Bit index: 4*(net+3)+activity. Use u32 for all 28 slots.
        pub fn contains(mask:u32,net:i8,activity:u8)->bool {
            (-3..=3).contains(&net)&&activity<=3&&(mask&(1u32<<(4*(net+3) as u32+activity as u32)))!=0
        }
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Report { pub reachable:u32, pub known:u8 }
    pub fn evaluate(s:[Signal;3])->Report {
        let mut mask=1u32<<12;
        let mut known=0;
        for signal in s {
            let choices:&[i8]=match signal {Signal::Unknown=>&[-1,0,1],Signal::Negative=>&[-1],Signal::Neutral=>&[0],Signal::Positive=>&[1]};
            if signal!=Signal::Unknown {known+=1;}
            let mut next=0u32;
            for net in -3i8..=3 {for activity in 0u8..=3 {
                if Ledger::contains(mask,net,activity) {
                    for &v in choices {
                        let n=net+v;let a=activity+v.unsigned_abs();
                        if (-3..=3).contains(&n)&&a<=3 {next|=1u32<<(4*(n+3) as u32+a as u32);}
                    }
                }
            }}
            mask=next;
        }
        Report{reachable:mask,known}
    }
    #[test]fn exhaustive_joint_conservation(){
        use Signal::*;
        let states=[Unknown,Negative,Neutral,Positive];
        for a in states {for b in states {for c in states {
            let s=[a,b,c];let r=evaluate(s);
            let mut expected=0u32;
            for x in -1i8..=1 {for y in -1i8..=1 {for z in -1i8..=1 {
                if s.iter().zip([x,y,z]).all(|(v,n)|match v{Unknown=>true,Negative=>n == -1,Neutral=>n==0,Positive=>n==1}){
                    let net=x+y+z;let activity=x.unsigned_abs()+y.unsigned_abs()+z.unsigned_abs();
                    expected|=1u32<<(4*(net+3) as u32+activity as u32);
                }
            }}}
            assert_eq!(r.reachable,expected);
            assert_eq!(r.known,s.iter().filter(|&&v|v!=Unknown).count() as u8);
            assert_eq!(r,evaluate([c,a,b]));
            for n in -3i8..=3 {for t in 0u8..=3 {
                if Ledger::contains(r.reachable,n,t){assert!(n.unsigned_abs()<=t&&(t-n.unsigned_abs())%2==0);}
            }}
        }}}
        assert_ne!(evaluate([Neutral;3]),evaluate([Negative,Neutral,Positive]));
        assert!(Ledger::contains(evaluate([Negative,Neutral,Positive]).reachable,0,2));
        assert!(Ledger::contains(evaluate([Neutral;3]).reachable,0,0));
    }
}


// NEMESIS-009: reversible ordered evidence addresses, including unknown.
pub mod semantic_memory {
    use super::semantic_interference::Signal;
    use super::semantic_conservation::{self,Report};
    fn digit(s:Signal)->u8 {match s {Signal::Negative=>0,Signal::Neutral=>1,Signal::Positive=>2,Signal::Unknown=>3}}
    pub fn encode(s:[Signal;3])->u8 {16*digit(s[0])+4*digit(s[1])+digit(s[2])}
    pub fn decode(n:u8)->Option<[Signal;3]> {
        if n>=64{return None}
        let v=[Signal::Negative,Signal::Neutral,Signal::Positive,Signal::Unknown];
        Some([v[(n/16) as usize],v[((n/4)%4) as usize],v[(n%4) as usize]])
    }
    pub fn ternary_address(s:[Signal;3])->Option<u8>{
        if s.contains(&Signal::Unknown){None}else{Some(9*digit(s[0])+3*digit(s[1])+digit(s[2]))}
    }
    pub fn aggregates(n:u8)->Option<Report>{Some(semantic_conservation::evaluate(decode(n)?))}
    pub fn reverse(n:u8)->Option<u8>{let [a,b,c]=decode(n)?;Some(encode([c,b,a]))}
    #[test]fn exhaustive_ordered_memory(){
        use Signal::*;
        let v=[Negative,Neutral,Positive,Unknown];
        let mut seen=[false;64];let mut ternary=[false;27];
        for a in v {for b in v {for c in v {
            let s=[a,b,c];let n=encode(s);
            assert!(!seen[n as usize]);seen[n as usize]=true;
            assert_eq!(decode(n),Some(s));
            assert_eq!(aggregates(n),Some(semantic_conservation::evaluate(s)));
            let rev=reverse(n).unwrap();
            assert_eq!(reverse(rev),Some(n));
            assert_eq!(aggregates(rev),aggregates(n));
            assert_eq!(n==rev,a==c);
            if let Some(t)=ternary_address(s){assert!(!ternary[t as usize]);ternary[t as usize]=true;}
            else{assert!(s.contains(&Unknown));}
        }}}
        assert!(seen.iter().all(|x|*x));
        assert!(ternary.iter().all(|x|*x));
        for n in 64..=255u8 {assert_eq!(decode(n),None);assert_eq!(reverse(n),None);assert_eq!(aggregates(n),None);}
        assert_ne!(encode([Negative,Neutral,Positive]),encode([Positive,Neutral,Negative]));
    }
}


// NEMESIS-010: bounded in-memory semantic succession, externally pinned readback.
pub mod semantic_succession {
    use sha2::{Digest,Sha256};
    pub const LIMIT:usize=1024;
    pub const SIZE:usize=81;
    const DOMAIN:&[u8;8]=b"SOANEM10";
    pub type Record=[u8;SIZE];
    pub type Head=[u8;32];
    fn seal(n:u64,address:u8,prev:Head)->Option<Record>{
        super::semantic_memory::decode(address)?;
        let mut r=[0u8;SIZE];
        r[..8].copy_from_slice(DOMAIN);
        r[8..16].copy_from_slice(&n.to_be_bytes());
        r[16]=address;
        r[17..49].copy_from_slice(&prev);
        let h=Sha256::digest(&r[..49]);
        r[49..].copy_from_slice(&h);
        Some(r)
    }
    pub fn verify(records:&[Record],count:usize,pin:Head)->bool{
        if count!=records.len()||count>LIMIT{return false}
        let mut head=[0;32];
        for (i,r) in records.iter().enumerate(){
            if seal(i as u64,r[16],head).as_ref()!=Some(r){return false}
            head.copy_from_slice(&r[49..]);
        }
        head==pin
    }
    #[derive(Default)]
    pub struct Ledger {records:Vec<Record>,head:Head}
    impl Ledger {
        pub fn append(&mut self,address:u8)->Option<Head>{
            if self.records.len()>=LIMIT{return None}
            let r=seal(self.records.len() as u64,address,self.head)?;
            self.head.copy_from_slice(&r[49..]);
            self.records.push(r);
            Some(self.head)
        }
        pub fn records(&self)->&[Record]{&self.records}
        pub fn head(&self)->Head{self.head}
    }
    #[test]fn bounded_succession(){
        let mut l=Ledger::default();
        assert!(verify(l.records(),0,l.head()));
        for i in 0..LIMIT{
            assert!(l.append((i%64) as u8).is_some());
        }
        assert!(verify(l.records(),LIMIT,l.head()));
        assert_eq!(l.append(6),None);
        assert!(!verify(&l.records()[..LIMIT-1],LIMIT,l.head()));
        assert!(!verify(l.records(),LIMIT,[0;32]));
        let mut other=Ledger::default();
        for a in 64..=255u8{assert_eq!(other.append(a),None);}
        assert!(other.records().is_empty());
    }
    #[test]fn exact_mutation_readback(){
        let mut l=Ledger::default();
        for a in [6,36,6]{l.append(a).unwrap();}
        let original=l.records().to_vec();
        assert!(verify(&original,3,l.head()));
        for i in 0..3 {for b in 0..SIZE {for k in 0..8{
            let mut altered=original.clone();
            altered[i][b]^=1<<k;
            assert!(!verify(&altered,3,l.head()));
        }}}
        let mut reversed=original.clone();reversed.swap(0,1);
        assert!(!verify(&reversed,3,l.head()));
        assert!(!verify(&original[..2],2,l.head()));
    }
}


// NEMESIS-011: immutable snapshot export and externally pinned readback.
// Single writer; interrupted writes fail closed. No automatic recovery.
pub mod semantic_persistence {
    use super::semantic_succession::{self,Record,Head,SIZE,LIMIT};
    use std::{fs::OpenOptions,io::{self,Read,Write},path::Path};
    fn invalid()->io::Error {io::Error::new(io::ErrorKind::InvalidData,"semantic archive mismatch")}
    pub fn read(path:&Path,count:usize,pin:Head)->io::Result<Vec<Record>> {
        if count>LIMIT{return Err(invalid())}
        let mut raw=Vec::new();
        std::fs::File::open(path)?.take((LIMIT*SIZE+1) as u64).read_to_end(&mut raw)?;
        if raw.len()!=count*SIZE{return Err(invalid())}
        let records:Vec<Record>=raw.chunks_exact(SIZE).map(|c|c.try_into().expect("fixed record")).collect();
        if !semantic_succession::verify(&records,count,pin){return Err(invalid())}
        Ok(records)
    }
    pub fn publish(path:&Path,records:&[Record],pin:Head)->io::Result<()> {
        if !semantic_succession::verify(records,records.len(),pin){return Err(invalid())}
        let mut f=OpenOptions::new().write(true).create_new(true).open(path)?;
        for r in records{f.write_all(r)?;}
        f.sync_all()?;
        drop(f);
        if read(path,records.len(),pin)?!=records{return Err(invalid())}
        #[cfg(unix)]
        std::fs::File::open(path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?.sync_all()?;
        Ok(())
    }
    #[test]fn persistent_readback(){
        use super::semantic_succession::Ledger;
        let dir=std::env::temp_dir().join(format!("soa-nemesis011-{}",std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let p=dir.join("archive");
        let mut l=Ledger::default();
        for a in [6,36,63]{l.append(a).unwrap();}
        publish(&p,l.records(),l.head()).unwrap();
        assert_eq!(read(&p,3,l.head()).unwrap(),l.records());
        assert!(publish(&p,l.records(),l.head()).is_err());
        assert!(read(&p,2,l.head()).is_err());
        assert!(read(&p,3,[0;32]).is_err());
        let original=std::fs::read(&p).unwrap();
        for i in 0..original.len(){for bit in 0..8{
            let mut b=original.clone();b[i]^=1<<bit;
            std::fs::write(&p,&b).unwrap();
            assert!(read(&p,3,l.head()).is_err());
        }}
        for n in 0..original.len(){std::fs::write(&p,&original[..n]).unwrap();assert!(read(&p,3,l.head()).is_err());}
        let mut extra=original.clone();extra.push(0);std::fs::write(&p,&extra).unwrap();
        assert!(read(&p,3,l.head()).is_err());
        std::fs::write(&p,&original).unwrap();
        assert_eq!(read(&p,3,l.head()).unwrap(),l.records());
        std::fs::remove_dir_all(dir).unwrap();
    }
}


// NEMESIS-012: single-writer atomic snapshot publication on Unix.
// The stage and destination reside in a trusted directory on one filesystem.
#[cfg(unix)]
pub mod semantic_atomic {
    use super::semantic_succession::{Record,Head};
    use super::semantic_persistence::{read,publish};
    use std::{fs,io,path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"semantic atomic mismatch")}
    fn sync_dir(path:&Path)->io::Result<()> {fs::File::open(path)?.sync_all()}
    pub fn commit(dir:&Path,records:&[Record],pin:Head)->io::Result<()> {
        commit_at(dir,records,pin,|_|{})
    }
    fn commit_at<F:FnMut(u8)>(dir:&Path,records:&[Record],pin:Head,mut boundary:F)->io::Result<()> {
        let stage=dir.join("semantic.stage");
        let final_path=dir.join("semantic.dlw");
        boundary(0);
        publish(&stage,records,pin)?;
        boundary(1);
        if read(&stage,records.len(),pin)?!=records{return Err(invalid())}
        boundary(2);
        fs::hard_link(&stage,&final_path)?;
        boundary(3);
        sync_dir(dir)?;
        boundary(4);
        if read(&final_path,records.len(),pin)?!=records{return Err(invalid())}
        boundary(5);
        fs::remove_file(&stage)?;
        sync_dir(dir)?;
        boundary(6);
        Ok(())
    }
    // NEMESIS-013: recover only exact original snapshots under a retained pin.
    // Trusted single-writer directory; no recovery of missing or partial bytes.
    pub fn recover(dir:&Path,count:usize,pin:Head)->io::Result<()> {
        let stage=dir.join("semantic.stage");
        let dest=dir.join("semantic.dlw");
        let exists=|p:&Path|->io::Result<bool>{
            match fs::symlink_metadata(p){
                Ok(m) if m.file_type().is_file()=>Ok(true),
                Ok(_)=>Err(invalid()),
                Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(false),
                Err(e)=>Err(e)
            }
        };
        let s=exists(&stage)?;let d=exists(&dest)?;
        if !s&&!d{return Err(invalid())}
        let staged=if s{Some(read(&stage,count,pin)?)}else{None};
        if d {
            let original=read(&dest,count,pin)?;
            if let Some(ref bytes)=staged {if bytes!=&original{return Err(invalid())}}
        }else{
            let original=staged.as_ref().ok_or_else(invalid)?;
            fs::File::open(&stage)?.sync_all()?;
            fs::hard_link(&stage,&dest)?;
            sync_dir(dir)?;
            if &read(&dest,count,pin)?!=original{return Err(invalid())}
        }
        fs::File::open(&dest)?.sync_all()?;
        sync_dir(dir)?;
        if s{fs::remove_file(&stage)?;sync_dir(dir)?;}
        Ok(())
    }
    #[test]fn semantic_hard_exit_child(){
        let Ok(dir)=std::env::var("SOA_NEM013_DIR")else{return};
        let stop:u8=std::env::var("SOA_NEM013_STOP").unwrap().parse().unwrap();
        let mut l=super::semantic_succession::Ledger::default();
        for a in [6,36,63]{l.append(a).unwrap();}
        commit_at(Path::new(&dir),l.records(),l.head(),|b|{if b==stop{std::process::exit(73)}}).unwrap();
        panic!("boundary not reached");
    }
    #[test]fn hard_exit_original_recovery(){
        let mut l=super::semantic_succession::Ledger::default();
        for a in [6,36,63]{l.append(a).unwrap();}
        let base=std::env::temp_dir().join(format!("soa-nemesis013-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        for stop in 0..7 {
            let dir=base.join(stop.to_string());fs::create_dir(&dir).unwrap();
            let status=std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact","semantic_atomic::semantic_hard_exit_child","--nocapture"])
                .env("SOA_NEM013_DIR",&dir).env("SOA_NEM013_STOP",stop.to_string()).status().unwrap();
            assert_eq!(status.code(),Some(73));
            let stage=dir.join("semantic.stage");let dest=dir.join("semantic.dlw");
            assert_eq!(stage.exists(),(1..6).contains(&stop));
            assert_eq!(dest.exists(),stop>=3);
            if stop==0{assert!(recover(&dir,3,l.head()).is_err());continue}
            assert!(recover(&dir,3,[0;32]).is_err());
            recover(&dir,3,l.head()).unwrap();
            assert!(!stage.exists());
            assert_eq!(read(&dest,3,l.head()).unwrap(),l.records());
            recover(&dir,3,l.head()).unwrap();
            assert_eq!(read(&dest,3,l.head()).unwrap(),l.records());
        }
        let dir=base.join("partial");fs::create_dir(&dir).unwrap();
        fs::write(dir.join("semantic.stage"),[0u8;17]).unwrap();
        assert!(recover(&dir,3,l.head()).is_err());
        assert!(!dir.join("semantic.dlw").exists());
        assert_eq!(fs::read(dir.join("semantic.stage")).unwrap(),vec![0u8;17]);
        fs::remove_dir_all(base).unwrap();
    }
    #[test]fn atomic_publication_boundaries(){
        use super::semantic_succession::Ledger;
        let mut l=Ledger::default();
        for a in [6,36,63]{l.append(a).unwrap();}
        let base=std::env::temp_dir().join(format!("soa-nemesis012-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        for stop in 0..7 {
            let dir=base.join(stop.to_string());fs::create_dir(&dir).unwrap();
            let result=std::panic::catch_unwind(||commit_at(&dir,l.records(),l.head(),|b|{if b==stop{panic!("simulated interruption")}}));
            assert!(result.is_err());
            let stage=dir.join("semantic.stage");let dest=dir.join("semantic.dlw");
            assert_eq!(stage.exists(),(1..6).contains(&stop));
            assert_eq!(dest.exists(),stop>=3);
            if stage.exists(){assert_eq!(read(&stage,3,l.head()).unwrap(),l.records());}
            if dest.exists(){assert_eq!(read(&dest,3,l.head()).unwrap(),l.records());}
        }
        let dir=base.join("complete");fs::create_dir(&dir).unwrap();
        commit(&dir,l.records(),l.head()).unwrap();
        assert!(!dir.join("semantic.stage").exists());
        assert_eq!(read(&dir.join("semantic.dlw"),3,l.head()).unwrap(),l.records());
        assert!(commit(&dir,l.records(),l.head()).is_err());
        assert_eq!(read(&dir.join("semantic.dlw"),3,l.head()).unwrap(),l.records());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-014: signed original recovery observation. Replay protection is separate.
#[cfg(unix)]
pub mod semantic_receipt {
    use super::{semantic_atomic,semantic_persistence,semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    pub type Receipt=[u8;209];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"recovery receipt mismatch")}
    fn body(dir:&Path,count:usize,pin:Head,challenge:Head,key:&VerifyingKey,source:u8)->io::Result<Receipt>{
        if !(1..=3).contains(&source){return Err(invalid())}
        let records=semantic_persistence::read(&dir.join("semantic.dlw"),count,pin)?;
        let mut digest=Sha256::new();for r in records{digest.update(r);}
        let mut b=[0u8;209];b[..8].copy_from_slice(b"SOANEM14");
        b[8..16].copy_from_slice(&(count as u64).to_be_bytes());b[16]=source;
        b[17..49].copy_from_slice(&digest.finalize());b[49..81].copy_from_slice(&pin);
        b[81..113].copy_from_slice(&challenge);b[113..145].copy_from_slice(key.as_bytes());
        Ok(b)
    }
    pub fn issue(dir:&Path,count:usize,pin:Head,challenge:Head,key:&SigningKey)->io::Result<Receipt>{
        let source=u8::from(dir.join("semantic.stage").exists())+2*u8::from(dir.join("semantic.dlw").exists());
        semantic_atomic::recover(dir,count,pin)?;
        let mut b=body(dir,count,pin,challenge,&key.verifying_key(),source)?;
        let sig=key.sign(&b[..145]);b[145..].copy_from_slice(&sig.to_bytes());Ok(b)
    }
    pub fn verify(dir:&Path,count:usize,pin:Head,challenge:Head,key:&VerifyingKey,r:&Receipt)->bool{
        let Ok(b)=body(dir,count,pin,challenge,key,r[16])else{return false};
        if b[..145]!=r[..145]{return false}
        let sig=Signature::from_bytes(r[145..].try_into().expect("fixed signature"));
        key.verify_strict(&r[..145],&sig).is_ok()
    }
    #[test]fn signed_recovery_receipt(){
        use super::semantic_succession::Ledger;
        let dir=std::env::temp_dir().join(format!("soa-nemesis014-{}",std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut l=Ledger::default();for a in [6,36,63]{l.append(a).unwrap();}
        semantic_persistence::publish(&dir.join("semantic.stage"),l.records(),l.head()).unwrap();
        let key=SigningKey::from_bytes(&[7;32]);let vk=key.verifying_key();let challenge=[9;32];
        let r=issue(&dir,3,l.head(),challenge,&key).unwrap();
        assert_eq!(r[16],1);
        assert!(verify(&dir,3,l.head(),challenge,&vk,&r));
        for i in 0..209 {for bit in 0..8{
            let mut b=r;b[i]^=1<<bit;assert!(!verify(&dir,3,l.head(),challenge,&vk,&b));
        }}
        assert!(!verify(&dir,3,l.head(),[8;32],&vk,&r));
        assert!(!verify(&dir,3,l.head(),challenge,&SigningKey::from_bytes(&[8;32]).verifying_key(),&r));
        assert!(!verify(&dir,2,l.head(),challenge,&vk,&r));
        assert!(!verify(&dir,3,[0;32],challenge,&vk,&r));
        std::fs::remove_dir_all(dir).unwrap();
    }
}


// NEMESIS-015: persistent one-use challenge markers in a trusted Unix directory.
// A failed write can burn a challenge; it never authorizes retry automatically.
#[cfg(unix)]
pub mod semantic_consumption {
    use super::{semantic_receipt::{self,Receipt},semantic_succession::Head};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Write},path::Path};
    pub fn consume(registry:&Path,archive:&Path,count:usize,pin:Head,challenge:Head,key:&VerifyingKey,receipt:&Receipt)->io::Result<()> {
        if !semantic_receipt::verify(archive,count,pin,challenge,key,receipt){
            return Err(io::Error::new(io::ErrorKind::InvalidData,"receipt verification failed"))
        }
        let name:String=challenge.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("");
        let path=registry.join(name);
        let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
        file.write_all(receipt)?;
        file.sync_all()?;
        drop(file);
        fs::File::open(registry)?.sync_all()?;
        if fs::read(&path)?.as_slice()!=receipt.as_slice(){
            return Err(io::Error::new(io::ErrorKind::InvalidData,"receipt readback mismatch"))
        }
        Ok(())
    }
    #[test]fn persistent_one_use(){
        use super::{semantic_succession::Ledger,semantic_atomic,semantic_receipt};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis015-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");
        fs::create_dir(&archive).unwrap();fs::create_dir(&registry).unwrap();
        let mut l=Ledger::default();for a in [6,36,63]{l.append(a).unwrap();}
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let key=SigningKey::from_bytes(&[7;32]);let vk=key.verifying_key();let c=[9;32];
        let r=semantic_receipt::issue(&archive,3,l.head(),c,&key).unwrap();
        let mut bad=r;bad[208]^=1;
        assert!(consume(&registry,&archive,3,l.head(),c,&vk,&bad).is_err());
        assert_eq!(fs::read_dir(&registry).unwrap().count(),0);
        consume(&registry,&archive,3,l.head(),c,&vk,&r).unwrap();
        assert!(consume(&registry,&archive,3,l.head(),c,&vk,&r).is_err());
        assert_eq!(fs::read_dir(&registry).unwrap().count(),1);
        let path=registry.join("09".repeat(32));
        assert_eq!(fs::read(&path).unwrap(),r.to_vec());
        let c2=[10;32];let r2=semantic_receipt::issue(&archive,3,l.head(),c2,&key).unwrap();
        fs::write(registry.join("0a".repeat(32)),[]).unwrap();
        assert!(consume(&registry,&archive,3,l.head(),c2,&vk,&r2).is_err());
        assert_eq!(fs::metadata(registry.join("0a".repeat(32))).unwrap().len(),0);
        let c3=[11;32];let r3=semantic_receipt::issue(&archive,3,l.head(),c3,&key).unwrap();
        consume(&registry,&archive,3,l.head(),c3,&vk,&r3).unwrap();
        assert_eq!(fs::read_dir(&registry).unwrap().count(),3);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-016: bounded canonical registry commitment under an external pin.
// Trusted single-writer directory; externally retained pin advancement is separate.
#[cfg(unix)]
pub mod semantic_highwater {
    use super::{semantic_consumption,semantic_succession::Head,semantic_receipt::Receipt};
    use ed25519_dalek::VerifyingKey;
    use sha2::{Digest,Sha256};
    use std::{fs,io::{self,Read},path::Path};
    pub const LIMIT:usize=1024;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Pin {pub count:usize,pub digest:Head}
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"consumption highwater mismatch")}
    pub fn observe(dir:&Path)->io::Result<Pin>{
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            if name.len()!=64||!name.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(invalid())}
            let mut raw=Vec::new();
            fs::File::open(e.path())?.take(210).read_to_end(&mut raw)?;
            if raw.len()!=209{return Err(invalid())}
            let expected=raw[81..113].iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("");
            if name!=expected{return Err(invalid())}
            entries.push((name,raw));
        }
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut h=Sha256::new();h.update(b"SOANEM16");h.update((entries.len() as u64).to_be_bytes());
        for (name,raw) in &entries{h.update(name.as_bytes());h.update(raw);}
        Ok(Pin{count:entries.len(),digest:h.finalize().into()})
    }
    pub fn admit(dir:&Path,archive:&Path,count:usize,head:Head,challenge:Head,key:&VerifyingKey,receipt:&Receipt,retained:Pin)->io::Result<Pin>{
        if observe(dir)?!=retained||retained.count>=LIMIT{return Err(invalid())}
        semantic_consumption::consume(dir,archive,count,head,challenge,key,receipt)?;
        let next=observe(dir)?;
        if next.count!=retained.count+1{return Err(invalid())}
        Ok(next)
    }
    #[test]fn rollback_and_mutation(){
        use super::{semantic_succession::Ledger,semantic_atomic,semantic_receipt};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis016-{}",std::process::id()));
        fs::create_dir(&base).unwrap();let archive=base.join("archive");let dir=base.join("registry");
        fs::create_dir(&archive).unwrap();fs::create_dir(&dir).unwrap();
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let key=SigningKey::from_bytes(&[7;32]);let vk=key.verifying_key();let c=[9;32];
        let r=semantic_receipt::issue(&archive,1,l.head(),c,&key).unwrap();
        let p0=observe(&dir).unwrap();
        let p1=admit(&dir,&archive,1,l.head(),c,&vk,&r,p0).unwrap();
        assert_eq!(p1.count,1);assert_ne!(p0,p1);
        assert!(admit(&dir,&archive,1,l.head(),c,&vk,&r,p1).is_err());
        let path=dir.join("09".repeat(32));
        for i in 0..209{for bit in 0..8{
            let mut altered=r;altered[i]^=1<<bit;fs::write(&path,altered).unwrap();
            assert_ne!(observe(&dir).ok(),Some(p1));
        }}
        fs::write(&path,r).unwrap();assert_eq!(observe(&dir).unwrap(),p1);
        fs::remove_file(&path).unwrap();assert_eq!(observe(&dir).unwrap(),p0);
        assert!(admit(&dir,&archive,1,l.head(),c,&vk,&r,p1).is_err());
        assert!(!path.exists());
        fs::write(&path,[]).unwrap();assert!(observe(&dir).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-017: signed highwater transition after verified one-use admission.
// Signing and external retention are distinct; no distributed atomicity claimed.
#[cfg(unix)]
pub mod semantic_signed_highwater {
    use super::{semantic_highwater::{self,Pin,LIMIT},semantic_receipt::Receipt,semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use sha2::{Sha256,Digest};
    use std::{io,path::Path};
    pub type Transition=[u8;248];
    fn body(old:Pin,new:Pin,receipt:&Receipt,key:&VerifyingKey)->Option<Transition>{
        if old.count>=LIMIT||new.count!=old.count+1||new.digest==old.digest{return None}
        let mut b=[0u8;248];
        b[..8].copy_from_slice(b"SOANEM17");
        b[8..16].copy_from_slice(&(old.count as u64).to_be_bytes());
        b[16..48].copy_from_slice(&old.digest);
        b[48..56].copy_from_slice(&(new.count as u64).to_be_bytes());
        b[56..88].copy_from_slice(&new.digest);
        b[88..120].copy_from_slice(&receipt[81..113]);
        b[120..152].copy_from_slice(&Sha256::digest(receipt));
        b[152..184].copy_from_slice(key.as_bytes());
        Some(b)
    }
    // NEMESIS-019: sign an already-consumed successor only after exact
    // predecessor reconstruction by omission of the original marker.
    // Trusted single writer, no concurrent directory mutation.
    pub fn reconcile_consumed(dir:&Path,archive:&Path,count:usize,head:Head,challenge:Head,recovery_key:&VerifyingKey,receipt:&Receipt,old:Pin,authority:&SigningKey)->io::Result<(Pin,Transition)>{
        use std::{fs,io::Read};
        let invalid=||io::Error::new(io::ErrorKind::InvalidData,"reconciliation mismatch");
        if !super::semantic_receipt::verify(archive,count,head,challenge,recovery_key,receipt){return Err(invalid())}
        let name=challenge.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("");
        let new=semantic_highwater::observe(dir)?;
        if old.count>=LIMIT||new.count!=old.count+1{return Err(invalid())}
        let mut entries=Vec::new();let mut found=false;
        for e in fs::read_dir(dir)?{
            let e=e?;
            if !e.file_type()?.is_file(){return Err(invalid())}
            let n=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take(210).read_to_end(&mut raw)?;
            if raw.len()!=209{return Err(invalid())}
            if n==name{
                if found||raw.as_slice()!=receipt.as_slice(){return Err(invalid())}
                found=true;
            }else{entries.push((n,raw));}
        }
        if !found||entries.len()!=old.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut hash=Sha256::new();hash.update(b"SOANEM16");hash.update((old.count as u64).to_be_bytes());
        for (n,raw) in entries{hash.update(n.as_bytes());hash.update(raw);}
        let digest:Head=hash.finalize().into();
        if digest!=old.digest||semantic_highwater::observe(dir)?!=new{return Err(invalid())}
        let mut b=body(old,new,receipt,&authority.verifying_key()).ok_or_else(invalid)?;
        let sig=authority.sign(&b[..184]);b[184..].copy_from_slice(&sig.to_bytes());
        Ok((new,b))
    }
    pub fn advance(dir:&Path,archive:&Path,count:usize,head:Head,challenge:Head,recovery_key:&VerifyingKey,receipt:&Receipt,old:Pin,authority:&SigningKey)->io::Result<(Pin,Transition)>{
        let new=semantic_highwater::admit(dir,archive,count,head,challenge,recovery_key,receipt,old)?;
        let mut b=body(old,new,receipt,&authority.verifying_key()).ok_or_else(||io::Error::new(io::ErrorKind::InvalidData,"invalid transition"))?;
        let sig=authority.sign(&b[..184]);b[184..].copy_from_slice(&sig.to_bytes());
        Ok((new,b))
    }
    pub fn verify(old:Pin,new:Pin,receipt:&Receipt,key:&VerifyingKey,b:&Transition)->bool{
        let Some(expected)=body(old,new,receipt,key)else{return false};
        if expected[..184]!=b[..184]{return false}
        let sig=Signature::from_bytes(b[184..].try_into().expect("fixed signature"));
        key.verify_strict(&b[..184],&sig).is_ok()
    }
    #[test]fn signed_transition(){
        use super::{semantic_succession::Ledger,semantic_atomic,semantic_receipt};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis017-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");
        fs::create_dir(&archive).unwrap();fs::create_dir(&registry).unwrap();
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let old=semantic_highwater::observe(&registry).unwrap();
        let (new,b)=advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,old,&authority).unwrap();
        let vk=authority.verifying_key();
        assert!(verify(old,new,&r,&vk,&b));
        assert_eq!(semantic_highwater::observe(&registry).unwrap(),new);
        for i in 0..248{for bit in 0..8{let mut m=b;m[i]^=1<<bit;assert!(!verify(old,new,&r,&vk,&m));}}
        assert!(!verify(new,old,&r,&vk,&b));
        assert!(!verify(old,new,&r,&recovery.verifying_key(),&b));
        let mut changed=r;changed[208]^=1;assert!(!verify(old,new,&changed,&vk,&b));
        assert!(advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,old,&authority).is_err());
        assert!(advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,new,&authority).is_err());
        assert_eq!(semantic_highwater::observe(&registry).unwrap(),new);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-018: exclusive historical transition entries, with pinned chain readback.
// Trusted single writer. External retention and interrupted admission are separate.
#[cfg(unix)]
pub mod semantic_transition_registry {
    use super::{semantic_signed_highwater::{self,Transition},semantic_highwater::{Pin,LIMIT},semantic_receipt::Receipt};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Read,Write},path::Path};
    pub const SIZE:usize=457;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"transition registry mismatch")}
    fn pin(b:&[u8])->io::Result<Pin>{
        let count=u64::from_be_bytes(b[..8].try_into().map_err(|_|invalid())?);
        if count>LIMIT as u64{return Err(invalid())}
        Ok(Pin{count:count as usize,digest:b[8..40].try_into().map_err(|_|invalid())?})
    }
    pub fn read(dir:&Path,genesis:Pin,terminal:Pin,key:&VerifyingKey)->io::Result<Vec<[u8;SIZE]>>{
        if genesis.count!=0||terminal.count>LIMIT{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut b=Vec::new();fs::File::open(e.path())?.take((SIZE+1) as u64).read_to_end(&mut b)?;
            let b:[u8;SIZE]=b.try_into().map_err(|_|invalid())?;
            entries.push((name,b));
        }
        if entries.len()!=terminal.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut prev=genesis;let mut out=Vec::new();let mut challenges=std::collections::BTreeSet::new();
        for (i,(name,b)) in entries.into_iter().enumerate(){
            if name!=format!("{:04}.dlw",i+1){return Err(invalid())}
            let t:Transition=b[..248].try_into().map_err(|_|invalid())?;
            let r:Receipt=b[248..].try_into().map_err(|_|invalid())?;
            let old=pin(&t[8..48])?;let new=pin(&t[48..88])?;
            if old!=prev||!semantic_signed_highwater::verify(old,new,&r,key,&t)||!challenges.insert(r[81..113].to_vec()){return Err(invalid())}
            prev=new;out.push(b);
        }
        if prev!=terminal{return Err(invalid())}
        Ok(out)
    }
    pub fn append(dir:&Path,genesis:Pin,old:Pin,new:Pin,key:&VerifyingKey,t:&Transition,r:&Receipt)->io::Result<()>{
        let history=read(dir,genesis,old,key)?;
        if !semantic_signed_highwater::verify(old,new,r,key,t)||history.iter().any(|b|b[329..361]==r[81..113]){return Err(invalid())}
        let path=dir.join(format!("{:04}.dlw",new.count));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
        f.write_all(t)?;f.write_all(r)?;f.sync_all()?;drop(f);
        fs::File::open(dir)?.sync_all()?;
        let next=read(dir,genesis,new,key)?;
        if next.len()!=history.len()+1||next[..history.len()]!=history[..]{return Err(invalid())}
        Ok(())
    }
    #[test]fn persistent_signed_chain(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis018-{}",std::process::id()));
        fs::create_dir(&base).unwrap();let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");
        for d in [&archive,&registry,&log]{fs::create_dir(d).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let key=authority.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();let mut old=genesis;
        for c in [[9;32],[10;32]]{
            let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
            let (new,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,old,&authority).unwrap();
            append(&log,genesis,old,new,&key,&t,&r).unwrap();
            assert!(append(&log,genesis,old,new,&key,&t,&r).is_err());
            old=new;
        }
        assert_eq!(read(&log,genesis,old,&key).unwrap().len(),2);
        let path=log.join("0002.dlw");let original=fs::read(&path).unwrap();
        for i in 0..SIZE{for bit in 0..8{
            let mut m=original.clone();m[i]^=1<<bit;fs::write(&path,m).unwrap();
            assert!(read(&log,genesis,old,&key).is_err());
        }}
        fs::write(&path,&original).unwrap();assert_eq!(read(&log,genesis,old,&key).unwrap().len(),2);
        fs::remove_file(&path).unwrap();assert!(read(&log,genesis,old,&key).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-019: interrupted registry admission is reconciled without consuming twice.
#[cfg(all(unix,test))]
mod semantic_reconciliation_tests {
    use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_succession::Ledger};
    use ed25519_dalek::SigningKey;
    use std::fs;
    #[test]fn original_consumption_reconciliation(){
        let base=std::env::temp_dir().join(format!("soa-nemesis019-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");
        for p in [&archive,&registry,&log]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);
        let rk=recovery.verifying_key();let ak=authority.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();
        let c1=[9;32];let r1=semantic_receipt::issue(&archive,1,l.head(),c1,&recovery).unwrap();
        let (old,t1)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c1,&rk,&r1,genesis,&authority).unwrap();
        semantic_transition_registry::append(&log,genesis,genesis,old,&ak,&t1,&r1).unwrap();
        let c=[10;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let new=semantic_highwater::admit(&registry,&archive,1,l.head(),c,&rk,&r,old).unwrap();
        let original=fs::read(registry.join("0a".repeat(32))).unwrap();
        let attempt=|pin,receipt:&semantic_receipt::Receipt|semantic_signed_highwater::reconcile_consumed(&registry,&archive,1,l.head(),c,&rk,receipt,pin,&authority);
        assert!(attempt(genesis,&r).is_err());
        assert!(attempt(new,&r).is_err());
        let mut bad=r;bad[208]^=1;assert!(attempt(old,&bad).is_err());
        let p=registry.join("09".repeat(32));let prior=fs::read(&p).unwrap();
        let mut changed=prior.clone();changed[208]^=1;fs::write(&p,&changed).unwrap();
        assert!(attempt(old,&r).is_err());fs::write(&p,&prior).unwrap();
        let (observed,t)=attempt(old,&r).unwrap();assert_eq!(observed,new);
        assert!(semantic_signed_highwater::verify(old,new,&r,&ak,&t));
        assert_eq!(attempt(old,&r).unwrap(),(new,t));
        assert_eq!(fs::read(registry.join("0a".repeat(32))).unwrap(),original);
        assert_eq!(semantic_highwater::observe(&registry).unwrap(),new);
        semantic_transition_registry::append(&log,genesis,old,new,&ak,&t,&r).unwrap();
        assert!(semantic_transition_registry::append(&log,genesis,old,new,&ak,&t,&r).is_err());
        assert_eq!(semantic_transition_registry::read(&log,genesis,new,&ak).unwrap().len(),2);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-020: separately signed acknowledgment of exact historical registry.
// A separate key is necessary but not proof of operational independence.
#[cfg(unix)]
pub mod semantic_retention {
    use super::{semantic_transition_registry,semantic_highwater::{Pin,LIMIT},semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    pub type Acknowledgment=[u8;272];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"retention acknowledgment mismatch")}
    fn body(dir:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head)->io::Result<Acknowledgment>{
        if authority==witness||terminal.count==0||terminal.count>LIMIT{return Err(invalid())}
        let entries=semantic_transition_registry::read(dir,genesis,terminal,authority)?;
        // Reject a witness key identical to any embedded recovery signer.
        if entries.iter().any(|e|&e[361..393]==witness.as_bytes()){return Err(invalid())}
        let mut hash=Sha256::new();hash.update(b"SOANEM20");for e in entries{hash.update(e);}
        let mut b=[0u8;272];b[..8].copy_from_slice(b"SOANEM20");
        b[8..16].copy_from_slice(&(terminal.count as u64).to_be_bytes());
        b[16..48].copy_from_slice(&genesis.digest);
        b[48..80].copy_from_slice(&terminal.digest);
        b[80..112].copy_from_slice(&hash.finalize());
        b[112..144].copy_from_slice(&challenge);
        b[144..176].copy_from_slice(witness.as_bytes());
        // Bind the authority identity through a 32-byte domain-separated key commitment.
        let mut h=Sha256::new();h.update(b"SOANEM20-AUTHORITY");h.update(authority.as_bytes());
        b[176..208].copy_from_slice(&h.finalize());
        Ok(b)
    }
    pub fn acknowledge(dir:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&SigningKey,challenge:Head)->io::Result<Acknowledgment>{
        let mut b=body(dir,genesis,terminal,authority,&witness.verifying_key(),challenge)?;
        let sig=witness.sign(&b[..208]);b[208..].copy_from_slice(&sig.to_bytes());Ok(b)
    }
    pub fn verify(dir:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head,b:&Acknowledgment)->bool{
        let Ok(expected)=body(dir,genesis,terminal,authority,witness,challenge)else{return false};
        if expected[..208]!=b[..208]{return false}
        let sig=Signature::from_bytes(b[208..].try_into().expect("fixed signature"));
        witness.verify_strict(&b[..208],&sig).is_ok()
    }
    #[test]fn independent_key_acknowledgment(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_succession::Ledger};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis020-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");
        for p in [&archive,&registry,&log]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,genesis,&authority).unwrap();
        semantic_transition_registry::append(&log,genesis,genesis,terminal,&ak,&t,&r).unwrap();
        let challenge=[12;32];let b=acknowledge(&log,genesis,terminal,&ak,&witness,challenge).unwrap();
        assert!(verify(&log,genesis,terminal,&ak,&wk,challenge,&b));
        for i in 0..272{for bit in 0..8{let mut m=b;m[i]^=1<<bit;assert!(!verify(&log,genesis,terminal,&ak,&wk,challenge,&m));}}
        assert!(acknowledge(&log,genesis,terminal,&ak,&authority,challenge).is_err());
        assert!(acknowledge(&log,genesis,terminal,&ak,&recovery,challenge).is_err());
        assert!(!verify(&log,genesis,terminal,&ak,&wk,[13;32],&b));
        assert!(!verify(&log,genesis,terminal,&ak,&SigningKey::from_bytes(&[14;32]).verifying_key(),challenge,&b));
        fs::remove_file(log.join("0001.dlw")).unwrap();
        assert!(!verify(&log,genesis,terminal,&ak,&wk,challenge,&b));
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-021: bounded one-use witness acknowledgment registry.
// Trusted single writer; retained external pin and rollback resistance are separate.
#[cfg(unix)]
pub mod semantic_witness_consumption {
    use super::{semantic_retention::{self,Acknowledgment},semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Read,Write},path::Path};
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"witness consumption mismatch")}
    fn name(c:&[u8])->String{c.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("")}
    pub fn count(dir:&Path)->io::Result<usize>{
        let mut n=0;
        for e in fs::read_dir(dir)?{
            let e=e?;n+=1;
            if n>LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let s=e.file_name().into_string().map_err(|_|invalid())?;
            let mut b=Vec::new();fs::File::open(e.path())?.take(273).read_to_end(&mut b)?;
            if b.len()!=272||s!=name(&b[112..144]){return Err(invalid())}
        }
        Ok(n)
    }
    pub fn consume(dir:&Path,log:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head,ack:&Acknowledgment)->io::Result<()>{
        if count(dir)? >= LIMIT||!semantic_retention::verify(log,genesis,terminal,authority,witness,challenge,ack){return Err(invalid())}
        let p=dir.join(name(&challenge));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&p)?;
        f.write_all(ack)?;f.sync_all()?;drop(f);
        fs::File::open(dir)?.sync_all()?;
        if fs::read(&p)?.as_slice()!=ack.as_slice(){return Err(invalid())}
        Ok(())
    }
    #[test]fn witness_one_use(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis021-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let witnesses=base.join("witnesses");
        for p in [&archive,&registry,&log,&witnesses]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,genesis,&authority).unwrap();
        semantic_transition_registry::append(&log,genesis,genesis,terminal,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,genesis,terminal,&ak,&witness,c).unwrap();
        let mut bad=a;bad[271]^=1;
        assert!(consume(&witnesses,&log,genesis,terminal,&ak,&wk,c,&bad).is_err());
        assert_eq!(count(&witnesses).unwrap(),0);
        consume(&witnesses,&log,genesis,terminal,&ak,&wk,c,&a).unwrap();
        assert!(consume(&witnesses,&log,genesis,terminal,&ak,&wk,c,&a).is_err());
        assert_eq!(count(&witnesses).unwrap(),1);
        assert_eq!(fs::read(witnesses.join(name(&c))).unwrap(),a.to_vec());
        let c2=[13;32];let a2=semantic_retention::acknowledge(&log,genesis,terminal,&ak,&witness,c2).unwrap();
        consume(&witnesses,&log,genesis,terminal,&ak,&wk,c2,&a2).unwrap();
        assert_eq!(count(&witnesses).unwrap(),2);
        fs::write(witnesses.join(name(&[14;32])),[]).unwrap();
        assert!(count(&witnesses).is_err());
        assert!(consume(&witnesses,&log,genesis,terminal,&ak,&wk,c,&a).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-022: canonical witness highwater, trusted single-writer directory.
// The caller must independently retain the latest pin; pin advancement is not atomic.
#[cfg(unix)]
pub mod semantic_witness_highwater {
    use super::{semantic_witness_consumption::{self,LIMIT},semantic_retention::Acknowledgment,semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::VerifyingKey;
    use sha2::{Digest,Sha256};
    use std::{fs,io::{self,Read},path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"witness highwater mismatch")}
    pub fn observe(dir:&Path)->io::Result<Pin>{
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut b=Vec::new();fs::File::open(e.path())?.take(273).read_to_end(&mut b)?;
            if b.len()!=272{return Err(invalid())}
            let expected=b[112..144].iter().map(|v|format!("{v:02x}")).collect::<Vec<_>>().join("");
            if name!=expected{return Err(invalid())}
            entries.push((name,b));
        }
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut h=Sha256::new();h.update(b"SOANEM22");h.update((entries.len() as u64).to_be_bytes());
        for (n,b) in &entries{h.update(n.as_bytes());h.update(b);}
        Ok(Pin{count:entries.len(),digest:h.finalize().into()})
    }
    pub fn admit(dir:&Path,log:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head,ack:&Acknowledgment,retained:Pin)->io::Result<Pin>{
        if observe(dir)?!=retained||retained.count>=LIMIT{return Err(invalid())}
        semantic_witness_consumption::consume(dir,log,genesis,terminal,authority,witness,challenge,ack)?;
        let next=observe(dir)?;
        if next.count!=retained.count+1{return Err(invalid())}
        Ok(next)
    }
    #[test]fn witness_rollback_mutations(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis022-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let dir=base.join("witnesses");
        for p in [&archive,&registry,&log,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,genesis,&authority).unwrap();
        semantic_transition_registry::append(&log,genesis,genesis,terminal,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,genesis,terminal,&ak,&witness,c).unwrap();
        let p0=observe(&dir).unwrap();
        let p1=admit(&dir,&log,genesis,terminal,&ak,&wk,c,&a,p0).unwrap();
        assert_eq!(p1.count,1);assert_ne!(p0,p1);
        assert!(admit(&dir,&log,genesis,terminal,&ak,&wk,c,&a,p1).is_err());
        let path=dir.join("0c".repeat(32));
        for i in 0..272{for bit in 0..8{
            let mut m=a;m[i]^=1<<bit;fs::write(&path,m).unwrap();
            assert_ne!(observe(&dir).ok(),Some(p1));
        }}
        fs::write(&path,a).unwrap();assert_eq!(observe(&dir).unwrap(),p1);
        fs::remove_file(&path).unwrap();assert_eq!(observe(&dir).unwrap(),p0);
        assert!(admit(&dir,&log,genesis,terminal,&ak,&wk,c,&a,p1).is_err());
        assert!(!path.exists());
        fs::write(&path,[]).unwrap();assert!(observe(&dir).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-023: signed witness highwater succession after verified consumption.
// Separate signature authentication does not establish independent operation.
#[cfg(unix)]
pub mod semantic_witness_succession {
    use super::{semantic_witness_highwater,semantic_highwater::Pin,semantic_retention::Acknowledgment,semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    pub type Transition=[u8;248];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"witness succession mismatch")}
    fn body(old:Pin,new:Pin,ack:&Acknowledgment,key:&VerifyingKey)->Option<Transition>{
        if old.count>=1024||new.count!=old.count+1||new.digest==old.digest{return None}
        let mut b=[0u8;248];
        b[..8].copy_from_slice(b"SOANEM23");
        b[8..16].copy_from_slice(&(old.count as u64).to_be_bytes());
        b[16..48].copy_from_slice(&old.digest);
        b[48..56].copy_from_slice(&(new.count as u64).to_be_bytes());
        b[56..88].copy_from_slice(&new.digest);
        b[88..120].copy_from_slice(&ack[112..144]);
        b[120..152].copy_from_slice(&Sha256::digest(ack));
        b[152..184].copy_from_slice(key.as_bytes());
        Some(b)
    }
    // NEMESIS-025: reconcile a complete original consumed witness marker.
    // Trusted single writer; no marker writes or repeat consumption.
    pub fn reconcile_consumed(dir:&Path,log:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head,ack:&Acknowledgment,old:Pin,retainer:&SigningKey)->io::Result<(Pin,Transition)>{
        use std::{fs,io::Read};
        let key=retainer.verifying_key();
        if &key==authority||&key==witness||!super::semantic_retention::verify(log,genesis,terminal,authority,witness,challenge,ack){return Err(invalid())}
        let history=super::semantic_transition_registry::read(log,genesis,terminal,authority)?;
        if history.iter().any(|e|&e[361..393]==key.as_bytes()){return Err(invalid())}
        let name=challenge.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("");
        let new=semantic_witness_highwater::observe(dir)?;
        if old.count>=1024||new.count!=old.count+1{return Err(invalid())}
        let mut entries=Vec::new();let mut found=false;
        for e in fs::read_dir(dir)?{
            let e=e?;
            if !e.file_type()?.is_file(){return Err(invalid())}
            let n=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take(273).read_to_end(&mut raw)?;
            if raw.len()!=272{return Err(invalid())}
            if n==name{if found||raw.as_slice()!=ack.as_slice(){return Err(invalid())}found=true;}
            else{entries.push((n,raw));}
        }
        if !found||entries.len()!=old.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut hash=Sha256::new();hash.update(b"SOANEM22");hash.update((old.count as u64).to_be_bytes());
        for (n,raw) in entries{hash.update(n.as_bytes());hash.update(raw);}
        let digest:Head=hash.finalize().into();
        if digest!=old.digest||semantic_witness_highwater::observe(dir)?!=new{return Err(invalid())}
        let mut b=body(old,new,ack,&key).ok_or_else(invalid)?;
        let sig=retainer.sign(&b[..184]);b[184..].copy_from_slice(&sig.to_bytes());
        Ok((new,b))
    }
    pub fn advance(dir:&Path,log:&Path,genesis:Pin,terminal:Pin,authority:&VerifyingKey,witness:&VerifyingKey,challenge:Head,ack:&Acknowledgment,old:Pin,retainer:&SigningKey)->io::Result<(Pin,Transition)>{
        let key=retainer.verifying_key();
        if &key==authority||&key==witness{return Err(invalid())}
        let new=semantic_witness_highwater::admit(dir,log,genesis,terminal,authority,witness,challenge,ack,old)?;
        let mut b=body(old,new,ack,&key).ok_or_else(invalid)?;
        let sig=retainer.sign(&b[..184]);b[184..].copy_from_slice(&sig.to_bytes());
        Ok((new,b))
    }
    pub fn verify(old:Pin,new:Pin,ack:&Acknowledgment,key:&VerifyingKey,b:&Transition)->bool{
        let Some(expected)=body(old,new,ack,key)else{return false};
        if expected[..184]!=b[..184]{return false}
        let sig=Signature::from_bytes(b[184..].try_into().expect("fixed signature"));
        key.verify_strict(&b[..184],&sig).is_ok()
    }
    #[test]fn signed_witness_transition(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_succession::Ledger};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis023-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let dir=base.join("witnesses");
        for p in [&archive,&registry,&log,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();
        semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();
        let genesis=semantic_highwater::observe(&registry).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,genesis,&authority).unwrap();
        semantic_transition_registry::append(&log,genesis,genesis,terminal,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,genesis,terminal,&ak,&witness,c).unwrap();
        let old=semantic_witness_highwater::observe(&dir).unwrap();
        assert!(advance(&dir,&log,genesis,terminal,&ak,&wk,c,&a,old,&authority).is_err());
        assert!(advance(&dir,&log,genesis,terminal,&ak,&wk,c,&a,old,&witness).is_err());
        assert_eq!(semantic_witness_highwater::observe(&dir).unwrap(),old);
        let (new,b)=advance(&dir,&log,genesis,terminal,&ak,&wk,c,&a,old,&retainer).unwrap();
        assert!(verify(old,new,&a,&tk,&b));
        for i in 0..248{for bit in 0..8{let mut m=b;m[i]^=1<<bit;assert!(!verify(old,new,&a,&tk,&m));}}
        assert!(!verify(new,old,&a,&tk,&b));
        assert!(!verify(old,new,&a,&wk,&b));
        let mut m=a;m[271]^=1;assert!(!verify(old,new,&m,&tk,&b));
        assert!(advance(&dir,&log,genesis,terminal,&ak,&wk,c,&a,old,&retainer).is_err());
        assert!(advance(&dir,&log,genesis,terminal,&ak,&wk,c,&a,new,&retainer).is_err());
        assert_eq!(semantic_witness_highwater::observe(&dir).unwrap(),new);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-024: persistent witness succession with exact pinned chain readback.
// Trusted single writer; external pin retention and interrupted writes remain separate.
#[cfg(unix)]
pub mod semantic_witness_registry {
    use super::{semantic_witness_succession::{self,Transition},semantic_retention::Acknowledgment,semantic_highwater::Pin};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Read,Write},path::Path,collections::BTreeSet};
    pub const SIZE:usize=520;
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"witness registry mismatch")}
    fn pin(b:&[u8])->io::Result<Pin>{
        let count=u64::from_be_bytes(b[..8].try_into().map_err(|_|invalid())?);
        if count>LIMIT as u64{return Err(invalid())}
        Ok(Pin{count:count as usize,digest:b[8..40].try_into().map_err(|_|invalid())?})
    }
    pub fn read(dir:&Path,genesis:Pin,terminal:Pin,key:&VerifyingKey)->io::Result<Vec<[u8;SIZE]>>{
        if genesis.count!=0||terminal.count>LIMIT{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take((SIZE+1) as u64).read_to_end(&mut raw)?;
            let b:[u8;SIZE]=raw.try_into().map_err(|_|invalid())?;
            entries.push((name,b));
        }
        if entries.len()!=terminal.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut prev=genesis;let mut out=Vec::new();let mut challenges=BTreeSet::new();
        for (i,(name,b)) in entries.into_iter().enumerate(){
            if name!=format!("{:04}.dlw",i+1){return Err(invalid())}
            let t:Transition=b[..248].try_into().map_err(|_|invalid())?;
            let a:Acknowledgment=b[248..].try_into().map_err(|_|invalid())?;
            let old=pin(&t[8..48])?;let new=pin(&t[48..88])?;
            if old!=prev||!semantic_witness_succession::verify(old,new,&a,key,&t)||!challenges.insert(a[112..144].to_vec()){return Err(invalid())}
            prev=new;out.push(b);
        }
        if prev!=terminal{return Err(invalid())}
        Ok(out)
    }
    pub fn append(dir:&Path,genesis:Pin,old:Pin,new:Pin,key:&VerifyingKey,t:&Transition,a:&Acknowledgment)->io::Result<()>{
        let history=read(dir,genesis,old,key)?;
        if !semantic_witness_succession::verify(old,new,a,key,t)||history.iter().any(|b|b[360..392]==a[112..144]){return Err(invalid())}
        let mut entry=[0u8;SIZE];entry[..248].copy_from_slice(t);entry[248..].copy_from_slice(a);
        let path=dir.join(format!("{:04}.dlw",new.count));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
        f.write_all(&entry)?;f.sync_all()?;drop(f);fs::File::open(dir)?.sync_all()?;
        let next=read(dir,genesis,new,key)?;
        if next.len()!=history.len()+1||next[..history.len()]!=history[..]||next.last()!=Some(&entry){return Err(invalid())}
        Ok(())
    }
    #[test]fn persistent_witness_chain(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis024-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let witnesses=base.join("witnesses");let dir=base.join("wlog");
        for p in [&archive,&registry,&log,&witnesses,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let c=[9;32];
        let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,terminal,&ak,&t,&r).unwrap();
        let genesis=semantic_witness_highwater::observe(&witnesses).unwrap();let mut old=genesis;
        for c in [[12;32],[13;32]]{
            let a=semantic_retention::acknowledge(&log,g,terminal,&ak,&witness,c).unwrap();
            let (new,t)=semantic_witness_succession::advance(&witnesses,&log,g,terminal,&ak,&wk,c,&a,old,&retainer).unwrap();
            append(&dir,genesis,old,new,&tk,&t,&a).unwrap();
            assert!(append(&dir,genesis,old,new,&tk,&t,&a).is_err());
            old=new;
        }
        assert_eq!(read(&dir,genesis,old,&tk).unwrap().len(),2);
        let path=dir.join("0002.dlw");let original=fs::read(&path).unwrap();
        for i in 0..SIZE{for bit in 0..8{
            let mut m=original.clone();m[i]^=1<<bit;fs::write(&path,m).unwrap();
            assert!(read(&dir,genesis,old,&tk).is_err());
        }}
        fs::write(&path,&original).unwrap();assert_eq!(read(&dir,genesis,old,&tk).unwrap().len(),2);
        assert!(read(&dir,genesis,old,&wk).is_err());
        fs::remove_file(&path).unwrap();assert!(read(&dir,genesis,old,&tk).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-025: reconciliation without repeated witness consumption.
#[cfg(all(unix,test))]
mod semantic_witness_reconciliation_tests {
    use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_succession::Ledger};
    use ed25519_dalek::SigningKey;
    use std::fs;
    #[test]fn original_witness_reconciliation(){
        let base=std::env::temp_dir().join(format!("soa-nemesis025-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let dir=base.join("witnesses");let wlog=base.join("wlog");
        for p in [&archive,&registry,&log,&dir,&wlog]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let c=[9;32];
        let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (terminal,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,terminal,&ak,&t,&r).unwrap();
        let genesis=semantic_witness_highwater::observe(&dir).unwrap();
        let c1=[12;32];let a1=semantic_retention::acknowledge(&log,g,terminal,&ak,&witness,c1).unwrap();
        let (old,t1)=semantic_witness_succession::advance(&dir,&log,g,terminal,&ak,&wk,c1,&a1,genesis,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,genesis,genesis,old,&tk,&t1,&a1).unwrap();
        let c=[13;32];let a=semantic_retention::acknowledge(&log,g,terminal,&ak,&witness,c).unwrap();
        let new=semantic_witness_highwater::admit(&dir,&log,g,terminal,&ak,&wk,c,&a,old).unwrap();
        let p=dir.join("0d".repeat(32));let original=fs::read(&p).unwrap();
        let attempt=|pin,ack:&semantic_retention::Acknowledgment,key:&SigningKey|semantic_witness_succession::reconcile_consumed(&dir,&log,g,terminal,&ak,&wk,c,ack,pin,key);
        assert!(attempt(genesis,&a,&retainer).is_err());
        assert!(attempt(new,&a,&retainer).is_err());
        assert!(attempt(old,&a,&recovery).is_err());
        assert!(attempt(old,&a,&authority).is_err());
        assert!(attempt(old,&a,&witness).is_err());
        let mut bad=a;bad[271]^=1;assert!(attempt(old,&bad,&retainer).is_err());
        let prior_path=dir.join("0c".repeat(32));let prior=fs::read(&prior_path).unwrap();
        let mut changed=prior.clone();changed[271]^=1;fs::write(&prior_path,&changed).unwrap();
        assert!(attempt(old,&a,&retainer).is_err());fs::write(&prior_path,&prior).unwrap();
        let (observed,t)=attempt(old,&a,&retainer).unwrap();assert_eq!(observed,new);
        assert!(semantic_witness_succession::verify(old,new,&a,&tk,&t));
        assert_eq!(attempt(old,&a,&retainer).unwrap(),(new,t));
        assert_eq!(fs::read(&p).unwrap(),original);
        assert_eq!(semantic_witness_highwater::observe(&dir).unwrap(),new);
        semantic_witness_registry::append(&wlog,genesis,old,new,&tk,&t,&a).unwrap();
        assert!(semantic_witness_registry::append(&wlog,genesis,old,new,&tk,&t,&a).is_err());
        assert_eq!(semantic_witness_registry::read(&wlog,genesis,new,&tk).unwrap().len(),2);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-026: cross-registry verification of exact historical prefix acknowledgments.
// Trusted pinned inputs and single-writer directories; no independent custody claim.
#[cfg(unix)]
pub mod semantic_convergence {
    use super::{semantic_transition_registry,semantic_witness_registry,semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::{VerifyingKey,Signature};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"complementary registry mismatch")}
    pub fn observe(original:&Path,witnesses:&Path,g:Pin,h:Pin,wg:Pin,w:Pin,authority:&VerifyingKey,witness:&VerifyingKey,retainer:&VerifyingKey)->io::Result<Head>{
        if h.count==0||w.count==0||authority==witness||authority==retainer||witness==retainer{return Err(invalid())}
        let originals=semantic_transition_registry::read(original,g,h,authority)?;
        let witnessed=semantic_witness_registry::read(witnesses,wg,w,retainer)?;
        if originals.iter().any(|e|&e[361..393]==witness.as_bytes()||&e[361..393]==retainer.as_bytes()||&e[361..393]==authority.as_bytes()){return Err(invalid())}
        let mut hash=Sha256::new();hash.update(b"SOANEM20-AUTHORITY");hash.update(authority.as_bytes());
        let authority_digest:Head=hash.finalize().into();
        let mut previous=0usize;
        for entry in &witnessed{
            let a=&entry[248..];
            let count=u64::from_be_bytes(a[8..16].try_into().map_err(|_|invalid())?);
            if count==0||count>h.count as u64{return Err(invalid())}
            let n=count as usize;
            if n<previous||&a[..8]!=b"SOANEM20"||a[16..48]!=g.digest||a[48..80]!=originals[n-1][56..88]||a[144..176]!=*witness.as_bytes()||a[176..208]!=authority_digest{return Err(invalid())}
            let mut prefix=Sha256::new();prefix.update(b"SOANEM20");
            for e in &originals[..n]{prefix.update(e);}
            let digest:Head=prefix.finalize().into();
            if a[80..112]!=digest{return Err(invalid())}
            let sig=Signature::from_bytes(a[208..272].try_into().map_err(|_|invalid())?);
            witness.verify_strict(&a[..208],&sig).map_err(|_|invalid())?;
            previous=n;
        }
        if previous!=h.count{return Err(invalid())}
        let mut c=Sha256::new();c.update(b"SOANEM26");
        for p in [g,h,wg,w]{c.update((p.count as u64).to_be_bytes());c.update(p.digest);}
        for k in [authority,witness,retainer]{c.update(k.as_bytes());}
        for e in &originals{c.update(e);}
        for e in &witnessed{c.update(e);}
        Ok(c.finalize().into())
    }
    #[test]fn complementary_prefix_convergence(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis026-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let dir=base.join("witnesses");let wlog=base.join("wlog");
        for p in [&archive,&registry,&log,&dir,&wlog]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&dir).unwrap();
        let mut h=g;let mut w=wg;
        for i in 0..2u8{
            let c=[9+i;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
            let (next,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,h,&authority).unwrap();
            semantic_transition_registry::append(&log,g,h,next,&ak,&t,&r).unwrap();h=next;
            if i==1{assert!(observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).is_err());}
            let c=[12+i;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
            let (next,t)=semantic_witness_succession::advance(&dir,&log,g,h,&ak,&wk,c,&a,w,&retainer).unwrap();
            semantic_witness_registry::append(&wlog,wg,w,next,&tk,&t,&a).unwrap();w=next;
        }
        let c=observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).unwrap();
        assert_eq!(observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).unwrap(),c);
        assert!(observe(&log,&wlog,g,h,wg,w,&ak,&ak,&tk).is_err());
        assert!(observe(&log,&wlog,g,h,wg,w,&ak,&recovery.verifying_key(),&tk).is_err());
        let path=wlog.join("0002.dlw");let raw=fs::read(&path).unwrap();
        let mut bad=raw.clone();bad[519]^=1;fs::write(&path,bad).unwrap();
        assert!(observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).is_err());
        fs::write(&path,&raw).unwrap();assert_eq!(observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).unwrap(),c);
        fs::remove_file(log.join("0002.dlw")).unwrap();assert!(observe(&log,&wlog,g,h,wg,w,&ak,&wk,&tk).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-027: signed complementary convergence checkpoint.
// Caller supplies trusted pins, keys and challenge; durable challenge use is separate.
#[cfg(unix)]
pub mod semantic_convergence_checkpoint {
    use super::{semantic_convergence,semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use std::{io,path::Path};
    pub type Checkpoint=[u8;424];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"convergence checkpoint mismatch")}
    fn body(original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],checkpoint:&VerifyingKey,challenge:Head)->io::Result<Checkpoint>{
        if keys.iter().any(|k|*k==checkpoint){return Err(invalid())}
        let [g,h,wg,w]=pins;let [authority,witness,retainer]=keys;
        let convergence=semantic_convergence::observe(original,witnesses,g,h,wg,w,authority,witness,retainer)?;
        let history=super::semantic_transition_registry::read(original,g,h,authority)?;
        if history.iter().any(|e|&e[361..393]==checkpoint.as_bytes()){return Err(invalid())}
        let mut b=[0u8;424];b[..8].copy_from_slice(b"SOANEM27");
        for (i,p) in pins.iter().enumerate(){let j=8+40*i;b[j..j+8].copy_from_slice(&(p.count as u64).to_be_bytes());b[j+8..j+40].copy_from_slice(&p.digest);}
        for (i,k) in keys.iter().enumerate(){let j=168+32*i;b[j..j+32].copy_from_slice(k.as_bytes());}
        b[264..296].copy_from_slice(&convergence);
        b[296..328].copy_from_slice(&challenge);
        b[328..360].copy_from_slice(checkpoint.as_bytes());
        Ok(b)
    }
    pub fn issue(original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&SigningKey)->io::Result<Checkpoint>{
        let mut b=body(original,witnesses,pins,keys,&signer.verifying_key(),challenge)?;
        let sig=signer.sign(&b[..360]);b[360..].copy_from_slice(&sig.to_bytes());Ok(b)
    }
    pub fn verify(original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&VerifyingKey,b:&Checkpoint)->bool{
        let Ok(expected)=body(original,witnesses,pins,keys,signer,challenge)else{return false};
        if expected[..360]!=b[..360]{return false}
        let sig=Signature::from_bytes(b[360..].try_into().expect("fixed signature"));
        signer.verify_strict(&b[..360],&sig).is_ok()
    }
    #[test]fn signed_convergence_checkpoint(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_succession::Ledger};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis027-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let dir=base.join("witnesses");let wlog=base.join("wlog");
        for p in [&archive,&registry,&log,&dir,&wlog]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&dir).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&dir,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];let c=[17;32];
        let b=issue(&log,&wlog,pins,keys,c,&signer).unwrap();
        assert!(verify(&log,&wlog,pins,keys,c,&sk,&b));
        // Recompute live convergence for each altered checkpoint.
        for i in 0..424{for bit in 0..8{let mut m=b;m[i]^=1<<bit;assert!(!verify(&log,&wlog,pins,keys,c,&sk,&m));}}
        for k in [&recovery,&authority,&witness,&retainer]{assert!(issue(&log,&wlog,pins,keys,c,k).is_err());}
        assert!(!verify(&log,&wlog,pins,keys,[18;32],&sk,&b));
        assert!(!verify(&log,&wlog,pins,keys,c,&wk,&b));
        assert_eq!(issue(&log,&wlog,pins,keys,c,&signer).unwrap(),b);
        fs::remove_file(wlog.join("0001.dlw")).unwrap();
        assert!(!verify(&log,&wlog,pins,keys,c,&sk,&b));
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-028: persistent one-use convergence checkpoint consumption.
// Trusted single writer; external highwater and crash reconciliation remain separate.
#[cfg(unix)]
pub mod semantic_checkpoint_consumption {
    use super::{semantic_convergence_checkpoint::{self,Checkpoint},semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Read,Write},path::Path};
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint consumption mismatch")}
    fn name(c:&[u8])->String{c.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("")}
    pub fn count(dir:&Path)->io::Result<usize>{
        let mut n=0;
        for e in fs::read_dir(dir)?{
            let e=e?;n+=1;
            if n>LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let s=e.file_name().into_string().map_err(|_|invalid())?;
            let mut b=Vec::new();fs::File::open(e.path())?.take(425).read_to_end(&mut b)?;
            if b.len()!=424||&b[..8]!=b"SOANEM27"||s!=name(&b[296..328]){return Err(invalid())}
        }
        Ok(n)
    }
    pub fn consume(dir:&Path,original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&VerifyingKey,b:&Checkpoint)->io::Result<()>{
        let n=count(dir)?;
        if n>=LIMIT||!semantic_convergence_checkpoint::verify(original,witnesses,pins,keys,challenge,signer,b){return Err(invalid())}
        let p=dir.join(name(&challenge));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&p)?;
        f.write_all(b)?;f.sync_all()?;drop(f);fs::File::open(dir)?.sync_all()?;
        let mut raw=Vec::new();fs::File::open(&p)?.take(425).read_to_end(&mut raw)?;
        if raw.as_slice()!=b.as_slice()||count(dir)?!=n+1{return Err(invalid())}
        Ok(())
    }
    #[test]fn checkpoint_one_use(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis028-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wlog=base.join("wlog");let dir=base.join("checkpoints");
        for p in [&archive,&registry,&log,&wd,&wlog,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];let c=[17;32];
        let b=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c,&signer).unwrap();
        let mut bad=b;bad[423]^=1;
        assert!(consume(&dir,&log,&wlog,pins,keys,c,&sk,&bad).is_err());
        assert!(consume(&dir,&log,&wlog,pins,keys,[18;32],&sk,&b).is_err());
        assert_eq!(count(&dir).unwrap(),0);
        consume(&dir,&log,&wlog,pins,keys,c,&sk,&b).unwrap();
        assert!(consume(&dir,&log,&wlog,pins,keys,c,&sk,&b).is_err());
        assert_eq!(count(&dir).unwrap(),1);
        assert_eq!(fs::read(dir.join(name(&c))).unwrap(),b.to_vec());
        let c2=[18;32];let b2=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c2,&signer).unwrap();
        consume(&dir,&log,&wlog,pins,keys,c2,&sk,&b2).unwrap();
        assert_eq!(count(&dir).unwrap(),2);
        fs::write(dir.join(name(&[19;32])),[]).unwrap();
        assert!(count(&dir).is_err());
        assert!(consume(&dir,&log,&wlog,pins,keys,c2,&sk,&b2).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-029: retained checkpoint registry highwater.
// Trusted single writer; external pin persistence and crash reconciliation are separate.
#[cfg(unix)]
pub mod semantic_checkpoint_highwater {
    use super::{semantic_checkpoint_consumption::{self,LIMIT},semantic_convergence_checkpoint::Checkpoint,semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::VerifyingKey;
    use sha2::{Digest,Sha256};
    use std::{fs,io::{self,Read},path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint highwater mismatch")}
    pub fn observe(dir:&Path)->io::Result<Pin>{
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut b=Vec::new();fs::File::open(e.path())?.take(425).read_to_end(&mut b)?;
            if b.len()!=424||&b[..8]!=b"SOANEM27"{return Err(invalid())}
            let expected=b[296..328].iter().map(|v|format!("{v:02x}")).collect::<Vec<_>>().join("");
            if name!=expected{return Err(invalid())}
            entries.push((name,b));
        }
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut h=Sha256::new();h.update(b"SOANEM29");h.update((entries.len() as u64).to_be_bytes());
        for (n,b) in &entries{h.update(n.as_bytes());h.update(b);}
        Ok(Pin{count:entries.len(),digest:h.finalize().into()})
    }
    pub fn admit(dir:&Path,original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&VerifyingKey,b:&Checkpoint,retained:Pin)->io::Result<Pin>{
        if observe(dir)?!=retained||retained.count>=LIMIT{return Err(invalid())}
        semantic_checkpoint_consumption::consume(dir,original,witnesses,pins,keys,challenge,signer,b)?;
        let next=observe(dir)?;
        if next.count!=retained.count+1{return Err(invalid())}
        Ok(next)
    }
    #[test]fn checkpoint_highwater_mutations(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_convergence_checkpoint,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis029-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wlog=base.join("wlog");let dir=base.join("checkpoints");
        for p in [&archive,&registry,&log,&wd,&wlog,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];let c=[17;32];
        let b=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c,&signer).unwrap();
        let old=observe(&dir).unwrap();
        let new=admit(&dir,&log,&wlog,pins,keys,c,&sk,&b,old).unwrap();
        assert_eq!(new.count,1);assert_ne!(old,new);
        assert!(admit(&dir,&log,&wlog,pins,keys,c,&sk,&b,new).is_err());
        let path=dir.join("11".repeat(32));
        for i in 0..424{for bit in 0..8{
            let mut m=b;m[i]^=1<<bit;fs::write(&path,m).unwrap();
            assert_ne!(observe(&dir).ok(),Some(new));
        }}
        fs::write(&path,b).unwrap();assert_eq!(observe(&dir).unwrap(),new);
        fs::remove_file(&path).unwrap();assert_eq!(observe(&dir).unwrap(),old);
        assert!(admit(&dir,&log,&wlog,pins,keys,c,&sk,&b,new).is_err());
        assert!(!path.exists());
        fs::write(&path,[]).unwrap();assert!(observe(&dir).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-030: signed checkpoint highwater succession.
// Trusted single writer; signature and external pin retention are separate.
#[cfg(unix)]
pub mod semantic_checkpoint_succession {
    use super::{semantic_checkpoint_highwater,semantic_highwater::Pin,semantic_convergence_checkpoint::Checkpoint,semantic_succession::Head};
    use ed25519_dalek::{SigningKey,VerifyingKey,Signature,Signer};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    pub type Transition=[u8;248];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint succession mismatch")}
    fn body(old:Pin,new:Pin,b:&Checkpoint,key:&VerifyingKey)->Option<Transition>{
        if old.count>=1024||new.count!=old.count+1||new.digest==old.digest{return None}
        let mut t=[0u8;248];t[..8].copy_from_slice(b"SOANEM30");
        t[8..16].copy_from_slice(&(old.count as u64).to_be_bytes());
        t[16..48].copy_from_slice(&old.digest);
        t[48..56].copy_from_slice(&(new.count as u64).to_be_bytes());
        t[56..88].copy_from_slice(&new.digest);
        t[88..120].copy_from_slice(&b[296..328]);
        t[120..152].copy_from_slice(&Sha256::digest(b));
        t[152..184].copy_from_slice(key.as_bytes());Some(t)
    }
    // NEMESIS-032: reconstruct a signed transition from an exact consumed checkpoint.
    // No marker writes; trusted single writer and externally retained predecessor.
    pub fn reconcile_consumed(dir:&Path,original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&VerifyingKey,b:&Checkpoint,old:Pin,custodian:&SigningKey)->io::Result<(Pin,Transition)>{
        use std::{fs,io::Read};
        let key=custodian.verifying_key();
        if &key==signer||keys.iter().any(|k|*k==&key){return Err(invalid())}
        let history=super::semantic_transition_registry::read(original,pins[0],pins[1],keys[0])?;
        if history.iter().any(|e|&e[361..393]==key.as_bytes()){return Err(invalid())}
        if !super::semantic_convergence_checkpoint::verify(original,witnesses,pins,keys,challenge,signer,b){return Err(invalid())}
        let name=challenge.iter().map(|v|format!("{v:02x}")).collect::<Vec<_>>().join("");
        let new=semantic_checkpoint_highwater::observe(dir)?;
        if old.count>=1024||new.count!=old.count+1{return Err(invalid())}
        let mut entries=Vec::new();let mut found=false;
        for e in fs::read_dir(dir)?{
            let e=e?;
            if !e.file_type()?.is_file(){return Err(invalid())}
            let n=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take(425).read_to_end(&mut raw)?;
            if raw.len()!=424{return Err(invalid())}
            if n==name{if found||raw.as_slice()!=b.as_slice(){return Err(invalid())}found=true;}
            else{entries.push((n,raw));}
        }
        if !found||entries.len()!=old.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut hash=Sha256::new();hash.update(b"SOANEM29");hash.update((old.count as u64).to_be_bytes());
        for (n,raw) in entries{hash.update(n.as_bytes());hash.update(raw);}
        let digest:Head=hash.finalize().into();
        if digest!=old.digest||semantic_checkpoint_highwater::observe(dir)?!=new{return Err(invalid())}
        let mut t=body(old,new,b,&key).ok_or_else(invalid)?;
        let sig=custodian.sign(&t[..184]);t[184..].copy_from_slice(&sig.to_bytes());
        Ok((new,t))
    }
    pub fn advance(dir:&Path,original:&Path,witnesses:&Path,pins:[Pin;4],keys:[&VerifyingKey;3],challenge:Head,signer:&VerifyingKey,b:&Checkpoint,old:Pin,custodian:&SigningKey)->io::Result<(Pin,Transition)>{
        let key=custodian.verifying_key();
        if &key==signer||keys.iter().any(|k|*k==&key){return Err(invalid())}
        let history=super::semantic_transition_registry::read(original,pins[0],pins[1],keys[0])?;
        if history.iter().any(|e|&e[361..393]==key.as_bytes()){return Err(invalid())}
        let new=semantic_checkpoint_highwater::admit(dir,original,witnesses,pins,keys,challenge,signer,b,old)?;
        let mut t=body(old,new,b,&key).ok_or_else(invalid)?;
        let sig=custodian.sign(&t[..184]);t[184..].copy_from_slice(&sig.to_bytes());Ok((new,t))
    }
    pub fn verify(old:Pin,new:Pin,b:&Checkpoint,key:&VerifyingKey,t:&Transition)->bool{
        let Some(expected)=body(old,new,b,key)else{return false};
        if expected[..184]!=t[..184]{return false}
        let sig=Signature::from_bytes(t[184..].try_into().expect("fixed signature"));
        key.verify_strict(&t[..184],&sig).is_ok()
    }
    #[test]fn signed_checkpoint_transition(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_convergence_checkpoint,semantic_succession::Ledger};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis030-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wlog=base.join("wlog");let dir=base.join("checkpoints");
        for p in [&archive,&registry,&log,&wd,&wlog,&dir]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);let custodian=SigningKey::from_bytes(&[20;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();let ck=custodian.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];let c=[17;32];
        let b=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c,&signer).unwrap();
        let old=semantic_checkpoint_highwater::observe(&dir).unwrap();
        for k in [&recovery,&authority,&witness,&retainer,&signer]{assert!(advance(&dir,&log,&wlog,pins,keys,c,&sk,&b,old,k).is_err());}
        assert_eq!(semantic_checkpoint_highwater::observe(&dir).unwrap(),old);
        let (new,t)=advance(&dir,&log,&wlog,pins,keys,c,&sk,&b,old,&custodian).unwrap();
        assert!(verify(old,new,&b,&ck,&t));
        for i in 0..248{for bit in 0..8{let mut m=t;m[i]^=1<<bit;assert!(!verify(old,new,&b,&ck,&m));}}
        assert!(!verify(new,old,&b,&ck,&t));
        assert!(!verify(old,new,&b,&sk,&t));
        let mut m=b;m[423]^=1;assert!(!verify(old,new,&m,&ck,&t));
        assert!(advance(&dir,&log,&wlog,pins,keys,c,&sk,&b,old,&custodian).is_err());
        assert!(advance(&dir,&log,&wlog,pins,keys,c,&sk,&b,new,&custodian).is_err());
        assert_eq!(semantic_checkpoint_highwater::observe(&dir).unwrap(),new);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-031: persistent signed checkpoint succession registry.
// Trusted single writer; external retention and interrupted writes remain separate.
#[cfg(unix)]
pub mod semantic_checkpoint_registry {
    use super::{semantic_checkpoint_succession::{self,Transition},semantic_convergence_checkpoint::Checkpoint,semantic_highwater::Pin};
    use ed25519_dalek::VerifyingKey;
    use std::{fs,io::{self,Read,Write},path::Path,collections::BTreeSet};
    pub const SIZE:usize=672;
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint registry mismatch")}
    fn pin(b:&[u8])->io::Result<Pin>{
        let count=u64::from_be_bytes(b[..8].try_into().map_err(|_|invalid())?);
        if count>LIMIT as u64{return Err(invalid())}
        Ok(Pin{count:count as usize,digest:b[8..40].try_into().map_err(|_|invalid())?})
    }
    pub fn read(dir:&Path,genesis:Pin,terminal:Pin,key:&VerifyingKey)->io::Result<Vec<[u8;SIZE]>>{
        if genesis.count!=0||terminal.count>LIMIT{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take((SIZE+1) as u64).read_to_end(&mut raw)?;
            let b:[u8;SIZE]=raw.try_into().map_err(|_|invalid())?;
            entries.push((name,b));
        }
        if entries.len()!=terminal.count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut prev=genesis;let mut out=Vec::new();let mut challenges=BTreeSet::new();
        for (i,(name,b)) in entries.into_iter().enumerate(){
            if name!=format!("{:04}.dlw",i+1){return Err(invalid())}
            let t:Transition=b[..248].try_into().map_err(|_|invalid())?;
            let a:Checkpoint=b[248..].try_into().map_err(|_|invalid())?;
            let old=pin(&t[8..48])?;let new=pin(&t[48..88])?;
            if old!=prev||&a[..8]!=b"SOANEM27"||!semantic_checkpoint_succession::verify(old,new,&a,key,&t)||!challenges.insert(a[296..328].to_vec()){return Err(invalid())}
            prev=new;out.push(b);
        }
        if prev!=terminal{return Err(invalid())}
        Ok(out)
    }
    pub fn append(dir:&Path,genesis:Pin,old:Pin,new:Pin,key:&VerifyingKey,t:&Transition,a:&Checkpoint)->io::Result<()>{
        let history=read(dir,genesis,old,key)?;
        if &a[..8]!=b"SOANEM27"||!semantic_checkpoint_succession::verify(old,new,a,key,t)||history.iter().any(|b|b[544..576]==a[296..328]){return Err(invalid())}
        let mut entry=[0u8;SIZE];entry[..248].copy_from_slice(t);entry[248..].copy_from_slice(a);
        let path=dir.join(format!("{:04}.dlw",new.count));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
        f.write_all(&entry)?;f.sync_all()?;drop(f);fs::File::open(dir)?.sync_all()?;
        let next=read(dir,genesis,new,key)?;
        if next.len()!=history.len()+1||next[..history.len()]!=history[..]||next.last()!=Some(&entry){return Err(invalid())}
        Ok(())
    }
    #[test]fn persistent_checkpoint_chain(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_convergence_checkpoint,semantic_checkpoint_highwater,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis031-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wlog=base.join("wlog");let dir=base.join("checkpoints");let cl=base.join("clog");
        for p in [&archive,&registry,&log,&wd,&wlog,&dir,&cl]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);let custodian=SigningKey::from_bytes(&[20;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();let ck=custodian.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];
        let genesis=semantic_checkpoint_highwater::observe(&dir).unwrap();let mut old=genesis;
        for c in [[17;32],[18;32]]{
            let b=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c,&signer).unwrap();
            let (new,t)=semantic_checkpoint_succession::advance(&dir,&log,&wlog,pins,keys,c,&sk,&b,old,&custodian).unwrap();
            append(&cl,genesis,old,new,&ck,&t,&b).unwrap();
            assert!(append(&cl,genesis,old,new,&ck,&t,&b).is_err());
            old=new;
        }
        assert_eq!(read(&cl,genesis,old,&ck).unwrap().len(),2);
        let path=cl.join("0002.dlw");let original=fs::read(&path).unwrap();
        for i in 0..SIZE{for bit in 0..8{
            let mut m=original.clone();m[i]^=1<<bit;fs::write(&path,m).unwrap();
            assert!(read(&cl,genesis,old,&ck).is_err());
        }}
        fs::write(&path,&original).unwrap();assert_eq!(read(&cl,genesis,old,&ck).unwrap().len(),2);
        assert!(read(&cl,genesis,old,&sk).is_err());
        fs::remove_file(&path).unwrap();assert!(read(&cl,genesis,old,&ck).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-032: checkpoint reconciliation without repeated consumption.
#[cfg(all(unix,test))]
mod semantic_checkpoint_reconciliation_tests {
    use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_transition_registry,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_witness_registry,semantic_convergence_checkpoint,semantic_checkpoint_highwater,semantic_checkpoint_succession,semantic_checkpoint_registry,semantic_succession::Ledger};
    use ed25519_dalek::SigningKey;
    use std::fs;
    #[test]fn original_checkpoint_reconciliation(){
        let base=std::env::temp_dir().join(format!("soa-nemesis032-{}",std::process::id()));
        fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wlog=base.join("wlog");let dir=base.join("checkpoints");let cl=base.join("clog");
        for p in [&archive,&registry,&log,&wd,&wlog,&dir,&cl]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);let custodian=SigningKey::from_bytes(&[20;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();let ck=custodian.verifying_key();
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();
        let c=[9;32];let r=semantic_receipt::issue(&archive,1,l.head(),c,&recovery).unwrap();
        let (h,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),c,&recovery.verifying_key(),&r,g,&authority).unwrap();
        semantic_transition_registry::append(&log,g,g,h,&ak,&t,&r).unwrap();
        let c=[12;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,c).unwrap();
        let (w,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,c,&a,wg,&retainer).unwrap();
        semantic_witness_registry::append(&wlog,wg,wg,w,&tk,&t,&a).unwrap();
        let pins=[g,h,wg,w];let keys=[&ak,&wk,&tk];
        let genesis=semantic_checkpoint_highwater::observe(&dir).unwrap();
        let c1=[17;32];let b1=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c1,&signer).unwrap();
        let (old,t1)=semantic_checkpoint_succession::advance(&dir,&log,&wlog,pins,keys,c1,&sk,&b1,genesis,&custodian).unwrap();
        semantic_checkpoint_registry::append(&cl,genesis,genesis,old,&ck,&t1,&b1).unwrap();
        let c=[18;32];let b=semantic_convergence_checkpoint::issue(&log,&wlog,pins,keys,c,&signer).unwrap();
        let new=semantic_checkpoint_highwater::admit(&dir,&log,&wlog,pins,keys,c,&sk,&b,old).unwrap();
        let p=dir.join("12".repeat(32));let original=fs::read(&p).unwrap();
        let attempt=|pin,checkpoint:&semantic_convergence_checkpoint::Checkpoint,key:&SigningKey|semantic_checkpoint_succession::reconcile_consumed(&dir,&log,&wlog,pins,keys,c,&sk,checkpoint,pin,key);
        assert!(attempt(genesis,&b,&custodian).is_err());
        assert!(attempt(new,&b,&custodian).is_err());
        for k in [&recovery,&authority,&witness,&retainer,&signer]{assert!(attempt(old,&b,k).is_err());}
        let mut bad=b;bad[423]^=1;assert!(attempt(old,&bad,&custodian).is_err());
        let prior_path=dir.join("11".repeat(32));let prior=fs::read(&prior_path).unwrap();
        let mut changed=prior.clone();changed[423]^=1;fs::write(&prior_path,&changed).unwrap();
        assert!(attempt(old,&b,&custodian).is_err());fs::write(&prior_path,&prior).unwrap();
        fs::write(&p,[]).unwrap();assert!(attempt(old,&b,&custodian).is_err());fs::write(&p,&original).unwrap();
        let (observed,t)=attempt(old,&b,&custodian).unwrap();assert_eq!(observed,new);
        assert!(semantic_checkpoint_succession::verify(old,new,&b,&ck,&t));
        assert_eq!(attempt(old,&b,&custodian).unwrap(),(new,t));
        assert_eq!(fs::read(&p).unwrap(),original);
        assert_eq!(semantic_checkpoint_highwater::observe(&dir).unwrap(),new);
        semantic_checkpoint_registry::append(&cl,genesis,old,new,&ck,&t,&b).unwrap();
        assert!(semantic_checkpoint_registry::append(&cl,genesis,old,new,&ck,&t,&b).is_err());
        assert_eq!(semantic_checkpoint_registry::read(&cl,genesis,new,&ck).unwrap().len(),2);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-033: triadic constitutional root over three pinned signed registries.
// Historical convergence is recomputed over exact prefixes, not trusted as an assertion.
#[cfg(unix)]
pub mod semantic_triadic {
    use super::{semantic_transition_registry,semantic_witness_registry,semantic_checkpoint_registry,semantic_convergence,semantic_highwater::Pin,semantic_succession::Head};
    use ed25519_dalek::{VerifyingKey,Signature};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"triadic constitutional mismatch")}
    fn pin(b:&[u8])->io::Result<Pin>{
        let n=u64::from_be_bytes(b[..8].try_into().map_err(|_|invalid())?);
        if n>1024{return Err(invalid())}
        Ok(Pin{count:n as usize,digest:b[8..40].try_into().map_err(|_|invalid())?})
    }
    pub fn observe(original:&Path,witnesses:&Path,checkpoints:&Path,pins:[Pin;6],keys:[&VerifyingKey;5])->io::Result<Head>{
        let [g,h,wg,w,cg,c]=pins;let [authority,witness,retainer,signer,custodian]=keys;
        for i in 0..5{for j in 0..i{if keys[i]==keys[j]{return Err(invalid())}}}
        if h.count==0||w.count==0||c.count==0{return Err(invalid())}
        let originals=semantic_transition_registry::read(original,g,h,authority)?;
        let witnessed=semantic_witness_registry::read(witnesses,wg,w,retainer)?;
        let checked=semantic_checkpoint_registry::read(checkpoints,cg,c,custodian)?;
        if originals.iter().any(|e|keys.iter().any(|k|&e[361..393]==k.as_bytes())){return Err(invalid())}
        semantic_convergence::observe(original,witnesses,g,h,wg,w,authority,witness,retainer)?;
        let mut previous=(0usize,0usize);
        for entry in &checked{
            let b=&entry[248..];
            let p=[pin(&b[8..48])?,pin(&b[48..88])?,pin(&b[88..128])?,pin(&b[128..168])?];
            let hn=p[1].count;let wn=p[3].count;
            if p[0]!=g||p[2]!=wg||hn==0||wn==0||hn>h.count||wn>w.count||hn<previous.0||wn<previous.1{return Err(invalid())}
            if p[1].digest!=originals[hn-1][56..88]||p[3].digest!=witnessed[wn-1][56..88]{return Err(invalid())}
            if &b[..8]!=b"SOANEM27"||b[168..200]!=*authority.as_bytes()||b[200..232]!=*witness.as_bytes()||b[232..264]!=*retainer.as_bytes()||b[328..360]!=*signer.as_bytes(){return Err(invalid())}
            let last=&witnessed[wn-1][248..];
            if u64::from_be_bytes(last[8..16].try_into().map_err(|_|invalid())?)!=hn as u64{return Err(invalid())}
            let mut prefix=Sha256::new();prefix.update(b"SOANEM26");
            for q in p{prefix.update((q.count as u64).to_be_bytes());prefix.update(q.digest);}
            for k in [authority,witness,retainer]{prefix.update(k.as_bytes());}
            for e in &originals[..hn]{prefix.update(e);}
            for e in &witnessed[..wn]{prefix.update(e);}
            let digest:Head=prefix.finalize().into();
            if b[264..296]!=digest{return Err(invalid())}
            let sig=Signature::from_bytes(b[360..424].try_into().map_err(|_|invalid())?);
            signer.verify_strict(&b[..360],&sig).map_err(|_|invalid())?;
            previous=(hn,wn);
        }
        if previous!=(h.count,w.count){return Err(invalid())}
        let mut root=Sha256::new();root.update(b"SOANEM33");
        for p in pins{root.update((p.count as u64).to_be_bytes());root.update(p.digest);}
        for k in keys{root.update(k.as_bytes());}
        for e in originals{root.update(e);}
        for e in witnessed{root.update(e);}
        for e in checked{root.update(e);}
        Ok(root.finalize().into())
    }
    #[test]fn triadic_prefix_root(){
        use super::{semantic_atomic,semantic_receipt,semantic_highwater,semantic_signed_highwater,semantic_retention,semantic_witness_highwater,semantic_witness_succession,semantic_convergence_checkpoint,semantic_checkpoint_highwater,semantic_checkpoint_succession,semantic_succession::Ledger};
        use ed25519_dalek::SigningKey;
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis033-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");let log=base.join("log");let wd=base.join("witnesses");let wl=base.join("wlog");let cd=base.join("checkpoints");let cl=base.join("clog");
        for p in [&archive,&registry,&log,&wd,&wl,&cd,&cl]{fs::create_dir(p).unwrap();}
        let mut l=Ledger::default();l.append(6).unwrap();semantic_atomic::commit(&archive,l.records(),l.head()).unwrap();
        let recovery=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let witness=SigningKey::from_bytes(&[11;32]);let retainer=SigningKey::from_bytes(&[15;32]);let signer=SigningKey::from_bytes(&[16;32]);let custodian=SigningKey::from_bytes(&[20;32]);
        let ak=authority.verifying_key();let wk=witness.verifying_key();let tk=retainer.verifying_key();let sk=signer.verifying_key();let ck=custodian.verifying_key();
        let keys=[&ak,&wk,&tk,&sk,&ck];let k3=[&ak,&wk,&tk];
        let g=semantic_highwater::observe(&registry).unwrap();let wg=semantic_witness_highwater::observe(&wd).unwrap();let cg=semantic_checkpoint_highwater::observe(&cd).unwrap();
        let (mut h,mut w,mut c)=(g,wg,cg);
        for i in 0..2u8{
            let q=[9+i;32];let r=semantic_receipt::issue(&archive,1,l.head(),q,&recovery).unwrap();
            let (n,t)=semantic_signed_highwater::advance(&registry,&archive,1,l.head(),q,&recovery.verifying_key(),&r,h,&authority).unwrap();
            semantic_transition_registry::append(&log,g,h,n,&ak,&t,&r).unwrap();h=n;
            let q=[12+i;32];let a=semantic_retention::acknowledge(&log,g,h,&ak,&witness,q).unwrap();
            let (n,t)=semantic_witness_succession::advance(&wd,&log,g,h,&ak,&wk,q,&a,w,&retainer).unwrap();
            semantic_witness_registry::append(&wl,wg,w,n,&tk,&t,&a).unwrap();w=n;
            if i==1{assert!(observe(&log,&wl,&cl,[g,h,wg,w,cg,c],keys).is_err());}
            let q=[17+i;32];let p=[g,h,wg,w];
            let b=semantic_convergence_checkpoint::issue(&log,&wl,p,k3,q,&signer).unwrap();
            let (n,t)=semantic_checkpoint_succession::advance(&cd,&log,&wl,p,k3,q,&sk,&b,c,&custodian).unwrap();
            semantic_checkpoint_registry::append(&cl,cg,c,n,&ck,&t,&b).unwrap();c=n;
        }
        let pins=[g,h,wg,w,cg,c];let root=observe(&log,&wl,&cl,pins,keys).unwrap();
        assert_eq!(observe(&log,&wl,&cl,pins,keys).unwrap(),root);
        assert!(observe(&log,&wl,&cl,pins,[&ak,&wk,&tk,&sk,&sk]).is_err());
        for path in [log.join("0001.dlw"),wl.join("0001.dlw"),cl.join("0001.dlw")]{
            let raw=fs::read(&path).unwrap();let mut bad=raw.clone();let last=bad.len()-1;bad[last]^=1;
            fs::write(&path,bad).unwrap();assert!(observe(&log,&wl,&cl,pins,keys).is_err());
            fs::write(&path,raw).unwrap();assert_eq!(observe(&log,&wl,&cl,pins,keys).unwrap(),root);
        }
        fs::remove_file(cl.join("0002.dlw")).unwrap();assert!(observe(&log,&wl,&cl,pins,keys).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-034: bounded recursive self-improvement policy model.
// No autonomous code modification, permissions changes, or external actions.
pub mod semantic_recursive_self {
    pub const LIMIT:usize=1024;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Relation { Same, Other, Unknown }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Candidate {
        pub identity:[u8;32], pub parent:[u8;32], pub revision:[u8;32],
        pub tick:u64, pub baseline:[u64;3], pub measured:[u64;3],
        pub evidence:[u8;32], pub relation:Relation,
        pub mirror_only:bool, pub approved:bool,
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial { Identity, Parent, Time, Evidence, Regression, NoGain, Relation, Approval, Capacity, Duplicate }
    pub struct SelfModel { identity:[u8;32], revision:[u8;32], tick:u64, scores:[u64;3], history:Vec<Candidate> }
    impl SelfModel {
        pub fn new(identity:[u8;32],revision:[u8;32],scores:[u64;3])->Self{Self{identity,revision,tick:0,scores,history:Vec::new()}}
        pub fn history(&self)->&[Candidate]{&self.history}
        pub fn revision(&self)->[u8;32]{self.revision}
        pub fn evaluate(&self,c:&Candidate)->Result<(),Denial>{
            if self.history.len()>=LIMIT{return Err(Denial::Capacity)}
            if c.identity!=self.identity{return Err(Denial::Identity)}
            if c.parent!=self.revision{return Err(Denial::Parent)}
            if c.tick<=self.tick{return Err(Denial::Time)}
            if c.evidence==[0;32]{return Err(Denial::Evidence)}
            if c.baseline!=self.scores||c.measured.iter().zip(self.scores).any(|(a,b)|*a<b){return Err(Denial::Regression)}
            if c.measured==self.scores{return Err(Denial::NoGain)}
            if c.relation!=Relation::Same||c.mirror_only{return Err(Denial::Relation)}
            if !c.approved{return Err(Denial::Approval)}
            if c.revision==[0;32]||c.revision==self.revision||self.history.iter().any(|h|h.revision==c.revision||h.parent==c.revision){return Err(Denial::Duplicate)}
            Ok(())
        }
        pub fn admit(&mut self,c:Candidate)->Result<(),Denial>{
            self.evaluate(&c)?;self.revision=c.revision;self.tick=c.tick;self.scores=c.measured;self.history.push(c);Ok(())
        }
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Phase { PastLives, PresentReads, FutureWrites }
    pub fn phase(tick:u64)->Phase{match tick%3{0=>Phase::PastLives,1=>Phase::PresentReads,_=>Phase::FutureWrites}}
    // Angular coordinates are not elapsed time; only canonical sexagesimal ranges are checked.
    pub fn coordinates_valid(month:u8,day:u8,hour:u8,minute:u8,second:u8,degree:u16,arcminute:u8,arcsecond:u8)->bool{
        (1..=12).contains(&month)&&(1..=31).contains(&day)&&hour<24&&minute<60&&second<60&&degree<360&&arcminute<60&&arcsecond<60
    }
    #[test]fn bounded_improvement(){
        let mut s=SelfModel::new([1;32],[2;32],[5,5,5]);
        let c=Candidate{identity:[1;32],parent:[2;32],revision:[3;32],tick:1,baseline:[5;3],measured:[6,5,5],evidence:[4;32],relation:Relation::Same,mirror_only:false,approved:true};
        let mut m=c;m.identity=[9;32];assert_eq!(s.admit(m),Err(Denial::Identity));
        let mut m=c;m.parent=[9;32];assert_eq!(s.admit(m),Err(Denial::Parent));
        let mut m=c;m.tick=0;assert_eq!(s.admit(m),Err(Denial::Time));
        let mut m=c;m.evidence=[0;32];assert_eq!(s.admit(m),Err(Denial::Evidence));
        let mut m=c;m.measured=[7,4,5];assert_eq!(s.admit(m),Err(Denial::Regression));
        let mut m=c;m.measured=[5;3];assert_eq!(s.admit(m),Err(Denial::NoGain));
        let mut m=c;m.relation=Relation::Other;assert_eq!(s.admit(m),Err(Denial::Relation));
        let mut m=c;m.relation=Relation::Unknown;assert_eq!(s.admit(m),Err(Denial::Relation));
        let mut m=c;m.mirror_only=true;assert_eq!(s.admit(m),Err(Denial::Relation));
        let mut m=c;m.approved=false;assert_eq!(s.admit(m),Err(Denial::Approval));
        let mut m=c;m.revision=[2;32];assert_eq!(s.admit(m),Err(Denial::Duplicate));
        assert!(s.history().is_empty());assert!(s.admit(c).is_ok());assert_eq!(s.revision(),[3;32]);
        assert_eq!(s.history(),&[c]);assert!(s.admit(c).is_err());
        assert_eq!(phase(0),Phase::PastLives);assert_eq!(phase(1),Phase::PresentReads);assert_eq!(phase(2),Phase::FutureWrites);assert_eq!(phase(3),Phase::PastLives);
        assert!(coordinates_valid(12,31,23,59,59,359,59,59));assert!(!coordinates_valid(12,31,23,59,59,360,59,59));
    }
}


// NEMESIS-035: 1311 append-only snapshot boxes for accepted self revisions.
// In-memory commitment inventory; not a full machine snapshot or durable archive.
pub mod semantic_snapshot_boxes {
    use super::semantic_recursive_self::{Candidate,SelfModel};
    use sha2::{Digest,Sha256};
    pub const CAPACITY:usize=1311;
    pub const SIZE:usize=224;
    pub type Head=[u8;32];
    pub type Snapshot=[u8;SIZE];
    pub struct Boxes { identity:Head, root:Head, head:Head, boxes:Vec<Snapshot> }
    impl Boxes {
        pub fn new(identity:Head,root:Head)->Option<Self>{
            if identity==[0;32]||root==[0;32]{return None}
            let mut h=Sha256::new();h.update(b"SOABOX35");h.update(identity);h.update(root);
            Some(Self{identity,root,head:h.finalize().into(),boxes:Vec::new()})
        }
        pub fn len(&self)->usize{self.boxes.len()}
        pub fn head(&self)->Head{self.head}
        pub fn get(&self,index:usize)->Option<&Snapshot>{self.boxes.get(index)}
        pub fn capture(&mut self,model:&SelfModel)->Option<Head>{
            let c=model.history().get(self.boxes.len())?;
            if c.identity!=self.identity{return None}
            self.append(c)
        }
        fn append(&mut self,c:&Candidate)->Option<Head>{
            if self.boxes.len()>=CAPACITY||c.identity!=self.identity{return None}
            if let Some(last)=self.boxes.last(){
                if last[88..120]!=c.parent||u64::from_be_bytes(last[16..24].try_into().ok()?)>=c.tick{return None}
            }
            let mut b=[0u8;SIZE];b[..8].copy_from_slice(b"SOABOX35");
            b[8..16].copy_from_slice(&((self.boxes.len()+1) as u64).to_be_bytes());
            b[16..24].copy_from_slice(&c.tick.to_be_bytes());
            b[24..56].copy_from_slice(&self.identity);
            b[56..88].copy_from_slice(&c.parent);
            b[88..120].copy_from_slice(&c.revision);
            b[120..152].copy_from_slice(&c.evidence);
            b[152..184].copy_from_slice(&self.root);
            // 24 bytes for the three accepted metric values.
            for i in 0..3{b[184+i*8..192+i*8].copy_from_slice(&c.measured[i].to_be_bytes());}
            // Last 16 bytes are reserved zero; full predecessor digest is hashed externally.
            let mut h=Sha256::new();h.update(b"SOABOX35");h.update(self.head);h.update(b);
            self.head=h.finalize().into();self.boxes.push(b);Some(self.head)
        }
        // NEMESIS-036: restore exact historical commitment boxes against a retained pin.
        pub fn restore(identity:Head,root:Head,records:Vec<Snapshot>,retained:Head)->Option<Self>{
            if records.len()>CAPACITY{return None}
            let mut b=Self::new(identity,root)?;
            b.boxes=records;b.head=retained;
            if !b.verify(retained){return None}Some(b)
        }
        pub fn verify(&self,retained:Head)->bool{
            let Some(mut fresh)=Self::new(self.identity,self.root)else{return false};
            if self.boxes.len()>CAPACITY{return false}
            for (i,b) in self.boxes.iter().enumerate(){
                if &b[..8]!=b"SOABOX35"||b[8..16]!=((i+1) as u64).to_be_bytes()||b[24..56]!=self.identity||b[152..184]!=self.root||b[208..]!=[0;16]{return false}
                if i>0{let p=&self.boxes[i-1];if b[56..88]!=p[88..120]||b[16..24]<=p[16..24]{return false}}
                let mut h=Sha256::new();h.update(b"SOABOX35");h.update(fresh.head);h.update(b);
                fresh.head=h.finalize().into();
            }
            fresh.head==self.head&&self.head==retained
        }
    }
    #[test]fn snapshot_boxes(){
        use super::semantic_recursive_self::Relation;
        let mut s=SelfModel::new([1;32],[2;32],[5;3]);
        let mut b=Boxes::new([1;32],[9;32]).unwrap();
        assert!(b.capture(&s).is_none());
        let c=Candidate{identity:[1;32],parent:[2;32],revision:[3;32],tick:1,baseline:[5;3],measured:[6,5,5],evidence:[4;32],relation:Relation::Same,mirror_only:false,approved:true};
        s.admit(c).unwrap();let h=b.capture(&s).unwrap();
        assert_eq!(b.len(),1);assert!(b.verify(h));assert!(b.capture(&s).is_none());
        assert!(b.get(1).is_none());assert!(!b.verify([0;32]));
        let original=*b.get(0).unwrap();
        for i in 0..SIZE{for bit in 0..8{b.boxes[0]=original;b.boxes[0][i]^=1<<bit;assert!(!b.verify(h));}}
        b.boxes[0]=original;assert!(b.verify(h));
        // Synthetic capacity fixture tests the box inventory independently of SelfModel's 1024 limit.
        let mut full=Boxes::new([1;32],[9;32]).unwrap();let mut prev=[2;32];
        for i in 0..CAPACITY{let mut n=c;n.parent=prev;n.revision=[0;32];n.revision[..8].copy_from_slice(&((i+3) as u64).to_be_bytes());n.tick=(i+1) as u64;full.append(&n).unwrap();prev=n.revision;}
        assert_eq!(full.len(),CAPACITY);assert!(full.verify(full.head()));assert!(full.append(&c).is_none());
    }
}


// NEMESIS-036: bounded persistent snapshot boxes, pinned readback.
// Trusted single writer. Full executable state and independent pin storage are separate.
#[cfg(unix)]
pub mod semantic_snapshot_persistence {
    use super::semantic_snapshot_boxes::{Boxes,Head,Snapshot,CAPACITY,SIZE};
    use std::{fs,io::{self,Read,Write},path::Path};
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"snapshot persistence mismatch")}
    pub fn read(dir:&Path,identity:Head,root:Head,count:usize,retained:Head)->io::Result<Boxes>{
        if count>CAPACITY{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;
            if entries.len()>=CAPACITY||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take((SIZE+1) as u64).read_to_end(&mut raw)?;
            let record:Snapshot=raw.try_into().map_err(|_|invalid())?;
            entries.push((name,record));
        }
        if entries.len()!=count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut records=Vec::new();
        for (i,(name,b)) in entries.into_iter().enumerate(){
            if name!=format!("{:04}.dlw",i+1){return Err(invalid())}records.push(b);
        }
        Boxes::restore(identity,root,records,retained).ok_or_else(invalid)
    }
    pub fn append(dir:&Path,identity:Head,root:Head,old_count:usize,old:Head,new:&Boxes)->io::Result<()>{
        let prior=read(dir,identity,root,old_count,old)?;
        if old_count>=CAPACITY||new.len()!=old_count+1||!new.verify(new.head()){return Err(invalid())}
        for i in 0..old_count{if prior.get(i)!=new.get(i){return Err(invalid())}}
        let record=*new.get(old_count).ok_or_else(invalid)?;
        let mut records=Vec::new();for i in 0..new.len(){records.push(*new.get(i).ok_or_else(invalid)?);}
        if Boxes::restore(identity,root,records,new.head()).is_none(){return Err(invalid())}
        let p=dir.join(format!("{:04}.dlw",old_count+1));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&p)?;
        f.write_all(&record)?;f.sync_all()?;drop(f);fs::File::open(dir)?.sync_all()?;
        let restored=read(dir,identity,root,new.len(),new.head())?;
        for i in 0..new.len(){if restored.get(i)!=new.get(i){return Err(invalid())}}
        Ok(())
    }
    #[test]fn persistent_snapshot_readback(){
        use super::semantic_recursive_self::{Candidate,Relation,SelfModel};
        let dir=std::env::temp_dir().join(format!("soa-nemesis036-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let identity=[1;32];let root=[9;32];
        let mut s=SelfModel::new(identity,[2;32],[5;3]);let mut b=Boxes::new(identity,root).unwrap();
        let genesis=b.head();assert_eq!(read(&dir,identity,root,0,genesis).unwrap().len(),0);
        let mut parent=[2;32];let mut head=genesis;
        for i in 0..2usize{
            let c=Candidate{identity,parent,revision:[3+i as u8;32],tick:(i+1) as u64,baseline:[5+i as u64,5,5],measured:[6+i as u64,5,5],evidence:[7;32],relation:Relation::Same,mirror_only:false,approved:true};
            s.admit(c).unwrap();b.capture(&s).unwrap();
            append(&dir,identity,root,i,head,&b).unwrap();
            assert!(append(&dir,identity,root,i,head,&b).is_err());
            head=b.head();parent=c.revision;
        }
        let restored=read(&dir,identity,root,2,head).unwrap();
        assert_eq!(restored.len(),2);assert_eq!(restored.get(0),b.get(0));assert_eq!(restored.get(1),b.get(1));
        assert!(read(&dir,identity,[8;32],2,head).is_err());
        assert!(read(&dir,identity,root,2,genesis).is_err());
        let p=dir.join("0002.dlw");let original=fs::read(&p).unwrap();
        for i in 0..SIZE{for bit in 0..8{let mut bad=original.clone();bad[i]^=1<<bit;fs::write(&p,bad).unwrap();assert!(read(&dir,identity,root,2,head).is_err());}}
        for n in 0..SIZE{fs::write(&p,&original[..n]).unwrap();assert!(read(&dir,identity,root,2,head).is_err());}
        fs::write(&p,&original).unwrap();assert_eq!(read(&dir,identity,root,2,head).unwrap().head(),head);
        fs::remove_file(&p).unwrap();assert!(read(&dir,identity,root,2,head).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}


// NEMESIS-037: epigenetic expression model, not biological simulation.
// Immutable genotype, bounded regulatory marks, observable expression.
// No autonomous code modification or authority escalation.
pub mod semantic_epigenetic {
    use sha2::{Digest,Sha256};
    pub type Head=[u8;32];
    pub const CELLS:usize=9;
    pub const LIMIT:usize=1311;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Mark { Repress, Neutral, Enhance }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial { Identity, Parent, Time, Evidence, Approval, Capacity, NoChange, Regression }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Proposal { pub genotype:Head,pub parent:Head,pub tick:u64,pub marks:[Mark;CELLS],pub evidence:Head,pub measured:[u64;3],pub approved:bool }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Snapshot { pub proposal:Proposal,pub head:Head,pub expression:[u8;CELLS] }
    pub struct Epigenome { genotype:Head,head:Head,enabled:[bool;CELLS],marks:[Mark;CELLS],scores:[u64;3],tick:u64,history:Vec<Snapshot> }
    impl Epigenome {
        pub fn new(identity:Head,root:Head,enabled:[bool;CELLS],scores:[u64;3])->Option<Self>{
            if identity==[0;32]||root==[0;32]{return None}
            let mut h=Sha256::new();h.update(b"SOAGEN37");h.update(identity);h.update(root);
            for b in enabled{h.update([b as u8]);}for s in scores{h.update(s.to_be_bytes());}
            let genotype:Head=h.finalize().into();
            Some(Self{genotype,head:genotype,enabled,marks:[Mark::Neutral;CELLS],scores,tick:0,history:Vec::new()})
        }
        pub fn genotype(&self)->Head{self.genotype}
        pub fn head(&self)->Head{self.head}
        pub fn history(&self)->&[Snapshot]{&self.history}
        fn express(&self,marks:[Mark;CELLS])->[u8;CELLS]{
            std::array::from_fn(|i|if !self.enabled[i]{0}else{match marks[i]{Mark::Repress=>0,Mark::Neutral=>1,Mark::Enhance=>2}})
        }
        pub fn expression(&self)->[u8;CELLS]{self.express(self.marks)}
        pub fn admit(&mut self,p:Proposal)->Result<Head,Denial>{
            if self.history.len()>=LIMIT{return Err(Denial::Capacity)}
            if p.genotype!=self.genotype{return Err(Denial::Identity)}
            if p.parent!=self.head{return Err(Denial::Parent)}
            if p.tick<=self.tick{return Err(Denial::Time)}
            if p.evidence==[0;32]{return Err(Denial::Evidence)}
            if !p.approved{return Err(Denial::Approval)}
            if p.measured.iter().zip(self.scores).any(|(a,b)|*a<b){return Err(Denial::Regression)}
            if p.marks==self.marks||self.express(p.marks)==self.expression()||p.measured==self.scores{return Err(Denial::NoChange)}
            let expression=self.express(p.marks);
            let mut h=Sha256::new();h.update(b"SOAEPI37");h.update(self.genotype);h.update(self.head);h.update(p.tick.to_be_bytes());h.update(p.evidence);
            for m in p.marks{h.update([match m{Mark::Repress=>0,Mark::Neutral=>1,Mark::Enhance=>2}]);}
            for s in p.measured{h.update(s.to_be_bytes());}h.update(expression);
            let head=h.finalize().into();self.history.push(Snapshot{proposal:p,head,expression});self.head=head;self.marks=p.marks;self.tick=p.tick;self.scores=p.measured;Ok(head)
        }
    }
    #[test]fn epigenetic_regulation(){
        let mut enabled=[true;9];enabled[8]=false;
        let mut e=Epigenome::new([1;32],[2;32],enabled,[5;3]).unwrap();let g=e.genotype();let initial=e.head();
        assert_eq!(e.expression(),[1,1,1,1,1,1,1,1,0]);
        let mut marks=[Mark::Neutral;9];marks[0]=Mark::Enhance;marks[8]=Mark::Enhance;
        let p=Proposal{genotype:g,parent:initial,tick:1,marks,evidence:[3;32],measured:[6,5,5],approved:true};
        let mut q=p;q.genotype=[0;32];assert_eq!(e.admit(q),Err(Denial::Identity));
        let mut q=p;q.parent=[0;32];assert_eq!(e.admit(q),Err(Denial::Parent));
        let mut q=p;q.tick=0;assert_eq!(e.admit(q),Err(Denial::Time));
        let mut q=p;q.evidence=[0;32];assert_eq!(e.admit(q),Err(Denial::Evidence));
        let mut q=p;q.approved=false;assert_eq!(e.admit(q),Err(Denial::Approval));
        let mut q=p;q.measured=[6,4,5];assert_eq!(e.admit(q),Err(Denial::Regression));
        let mut q=p;q.measured=[5;3];assert_eq!(e.admit(q),Err(Denial::NoChange));
        assert!(e.history().is_empty());let head=e.admit(p).unwrap();
        assert_eq!(e.genotype(),g);assert_ne!(head,initial);assert_eq!(e.expression()[0],2);assert_eq!(e.expression()[8],0);
        assert!(e.admit(p).is_err());
        // Restore neutral expression as a new, evaluated successor, not a rollback.
        let q=Proposal{genotype:g,parent:head,tick:2,marks:[Mark::Neutral;9],evidence:[4;32],measured:[7,5,5],approved:true};
        e.admit(q).unwrap();assert_eq!(e.expression()[0],1);assert_eq!(e.history().len(),2);assert_eq!(e.history()[0].head,head);
        // Exhaustive nine-cell ternary expression space; disabled capability never activates.
        for n in 0..19683usize{let mut k=n;let m=std::array::from_fn(|_|{let x=k%3;k/=3;[Mark::Repress,Mark::Neutral,Mark::Enhance][x]});let x=e.express(m);assert_eq!(x[8],0);assert!(x.iter().all(|v|*v<=2));}
    }
}


// NEMESIS-038: persistent epigenetic snapshots and deterministic replay.
// Separate epigenetic box archive; caller retains trusted terminal head.
#[cfg(unix)]
pub mod semantic_epigenetic_inheritance {
    use super::semantic_epigenetic::{Epigenome,Proposal,Mark,Head,LIMIT};
    use std::{fs,io::{self,Read,Write},path::Path};
    pub const SIZE:usize=224;
    pub type Record=[u8;SIZE];
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"epigenetic inheritance mismatch")}
    pub(super) fn encode(s:&super::semantic_epigenetic::Snapshot,index:usize)->Record{
        let p=s.proposal;let mut b=[0;SIZE];b[..8].copy_from_slice(b"SOAEPI38");
        b[8..16].copy_from_slice(&(index as u64).to_be_bytes());
        b[16..48].copy_from_slice(&p.genotype);b[48..80].copy_from_slice(&p.parent);
        b[80..88].copy_from_slice(&p.tick.to_be_bytes());b[88..120].copy_from_slice(&p.evidence);
        for i in 0..9{b[120+i]=match p.marks[i]{Mark::Repress=>0,Mark::Neutral=>1,Mark::Enhance=>2};}
        for i in 0..3{b[129+i*8..137+i*8].copy_from_slice(&p.measured[i].to_be_bytes());}
        b[153..162].copy_from_slice(&s.expression);b[162..194].copy_from_slice(&s.head);b[194]=p.approved as u8;b
    }
    pub fn read(dir:&Path,identity:Head,root:Head,enabled:[bool;9],scores:[u64;3],count:usize,retained:Head)->io::Result<Epigenome>{
        if count>LIMIT{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let name=e.file_name().into_string().map_err(|_|invalid())?;
            let mut raw=Vec::new();fs::File::open(e.path())?.take(225).read_to_end(&mut raw)?;
            let b:Record=raw.try_into().map_err(|_|invalid())?;entries.push((name,b));
        }
        if entries.len()!=count{return Err(invalid())}entries.sort_by(|a,b|a.0.cmp(&b.0));
        let mut model=Epigenome::new(identity,root,enabled,scores).ok_or_else(invalid)?;
        for (i,(name,b)) in entries.into_iter().enumerate(){
            if name!=format!("{:04}.dlw",i+1)||&b[..8]!=b"SOAEPI38"||b[194]!=1||b[195..]!=[0;29]{return Err(invalid())}
            let mut marks=[Mark::Neutral;9];
            for j in 0..9{marks[j]=match b[120+j]{0=>Mark::Repress,1=>Mark::Neutral,2=>Mark::Enhance,_=>return Err(invalid())};}
            let mut measured=[0;3];for j in 0..3{measured[j]=u64::from_be_bytes(b[129+j*8..137+j*8].try_into().map_err(|_|invalid())?);}
            let p=Proposal{genotype:b[16..48].try_into().map_err(|_|invalid())?,parent:b[48..80].try_into().map_err(|_|invalid())?,tick:u64::from_be_bytes(b[80..88].try_into().map_err(|_|invalid())?),evidence:b[88..120].try_into().map_err(|_|invalid())?,marks,measured,approved:true};
            model.admit(p).map_err(|_|invalid())?;
            if encode(model.history().last().ok_or_else(invalid)?,i+1)!=b{return Err(invalid())}
        }
        if model.head()!=retained{return Err(invalid())}Ok(model)
    }
    pub fn append(dir:&Path,identity:Head,root:Head,enabled:[bool;9],scores:[u64;3],count:usize,retained:Head,p:Proposal)->io::Result<Head>{
        let mut model=read(dir,identity,root,enabled,scores,count,retained)?;
        let head=model.admit(p).map_err(|_|invalid())?;
        let b=encode(model.history().last().ok_or_else(invalid)?,count+1);
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(dir.join(format!("{:04}.dlw",count+1)))?;
        f.write_all(&b)?;f.sync_all()?;drop(f);fs::File::open(dir)?.sync_all()?;
        let restored=read(dir,identity,root,enabled,scores,count+1,head)?;
        if restored.history()!=model.history(){return Err(invalid())}Ok(head)
    }
    #[test]fn inherited_epigenetic_boxes(){
        let dir=std::env::temp_dir().join(format!("soa-nemesis038-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let identity=[1;32];let root=[2;32];let mut enabled=[true;9];enabled[8]=false;let scores=[5;3];
        let initial=Epigenome::new(identity,root,enabled,scores).unwrap();let g=initial.genotype();
        let mut marks=[Mark::Neutral;9];marks[0]=Mark::Enhance;marks[8]=Mark::Enhance;
        let p=Proposal{genotype:g,parent:initial.head(),tick:1,marks,evidence:[3;32],measured:[6,5,5],approved:true};
        let h=append(&dir,identity,root,enabled,scores,0,g,p).unwrap();
        assert!(append(&dir,identity,root,enabled,scores,0,g,p).is_err());
        let model=read(&dir,identity,root,enabled,scores,1,h).unwrap();
        assert_eq!(model.genotype(),g);assert_eq!(model.expression()[0],2);assert_eq!(model.expression()[8],0);
        let q=Proposal{genotype:g,parent:h,tick:2,marks:[Mark::Neutral;9],evidence:[4;32],measured:[7,5,5],approved:true};
        let h2=append(&dir,identity,root,enabled,scores,1,h,q).unwrap();
        let model=read(&dir,identity,root,enabled,scores,2,h2).unwrap();
        assert_eq!(model.expression()[0],1);assert_eq!(model.history().len(),2);
        assert!(read(&dir,identity,root,enabled,scores,2,h).is_err());
        let path=dir.join("0002.dlw");let raw=fs::read(&path).unwrap();
        for i in 0..SIZE{for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&path,b).unwrap();assert!(read(&dir,identity,root,enabled,scores,2,h2).is_err());}}
        fs::write(&path,&raw).unwrap();assert_eq!(read(&dir,identity,root,enabled,scores,2,h2).unwrap().head(),h2);
        fs::remove_dir_all(dir).unwrap();
    }
}


// NEMESIS-039: paired snapshot commitments over validated companion histories.
// Read-only observation; not an atomic writer or independent evidence verifier.
#[cfg(unix)]
pub mod semantic_symbiosis {
    use super::{semantic_snapshot_persistence,semantic_epigenetic_inheritance};
    use sha2::{Digest,Sha256};
    use std::{io,path::Path};
    pub type Head=[u8;32];
    pub const SIZE:usize=448;
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"symbiotic history mismatch")}
    pub fn observe(identity_dir:&Path,epi_dir:&Path,identity:Head,root:Head,enabled:[bool;9],scores:[u64;3],count:usize,identity_pin:Head,epi_pin:Head)->io::Result<Head>{
        if count>LIMIT{return Err(invalid())}
        let a=semantic_snapshot_persistence::read(identity_dir,identity,root,count,identity_pin)?;
        let e=semantic_epigenetic_inheritance::read(epi_dir,identity,root,enabled,scores,count,epi_pin)?;
        let mut h=Sha256::new();h.update(b"SOASYM39");h.update(identity);h.update(root);h.update((count as u64).to_be_bytes());h.update(identity_pin);h.update(epi_pin);
        for i in 0..count{
            let b=a.get(i).ok_or_else(invalid)?;
            let s=&e.history()[i];let p=s.proposal;
            if b[16..24]!=p.tick.to_be_bytes()||b[120..152]!=p.evidence||b[88..120]!=s.head{return Err(invalid())}
            for j in 0..3{if b[184+j*8..192+j*8]!=p.measured[j].to_be_bytes(){return Err(invalid())}}
            let q=super::semantic_epigenetic_inheritance::encode(s,i+1);
            h.update(b);h.update(q);
        }
        Ok(h.finalize().into())
    }
    #[test]fn paired_history(){
        use super::{semantic_recursive_self::{SelfModel,Candidate,Relation},semantic_snapshot_boxes::Boxes,semantic_epigenetic::{Epigenome,Proposal,Mark}};
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis039-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let ad=base.join("identity");let ed=base.join("epi");fs::create_dir(&ad).unwrap();fs::create_dir(&ed).unwrap();
        let id=[1;32];let root=[2;32];let enabled=[true;9];let scores=[5;3];
        let mut a=Boxes::new(id,root).unwrap();let ap=a.head();
        let e=Epigenome::new(id,root,enabled,scores).unwrap();let ep=e.head();
        let genesis=observe(&ad,&ed,id,root,enabled,scores,0,ap,ep).unwrap();
        let mut s=SelfModel::new(id,ep,scores);
        let mut marks=[Mark::Neutral;9];marks[0]=Mark::Enhance;
        let p=Proposal{genotype:e.genotype(),parent:ep,tick:1,marks,evidence:[3;32],measured:[6,5,5],approved:true};
        let eh=semantic_epigenetic_inheritance::append(&ed,id,root,enabled,scores,0,ep,p).unwrap();
        assert!(observe(&ad,&ed,id,root,enabled,scores,1,ap,eh).is_err());
        let c=Candidate{identity:id,parent:ep,revision:eh,tick:1,baseline:scores,measured:p.measured,evidence:p.evidence,relation:Relation::Same,mirror_only:false,approved:true};
        s.admit(c).unwrap();a.capture(&s).unwrap();
        semantic_snapshot_persistence::append(&ad,id,root,0,ap,&a).unwrap();
        let ah=a.head();let pair=observe(&ad,&ed,id,root,enabled,scores,1,ah,eh).unwrap();
        assert_ne!(pair,genesis);assert_eq!(observe(&ad,&ed,id,root,enabled,scores,1,ah,eh).unwrap(),pair);
        assert!(observe(&ad,&ed,id,root,enabled,scores,1,ap,eh).is_err());
        assert!(observe(&ad,&ed,id,root,enabled,scores,1,ah,ep).is_err());
        let path=ad.join("0001.dlw");let raw=fs::read(&path).unwrap();let mut bad=raw.clone();bad[120]^=1;fs::write(&path,bad).unwrap();
        assert!(observe(&ad,&ed,id,root,enabled,scores,1,ah,eh).is_err());
        fs::write(&path,raw).unwrap();assert_eq!(observe(&ad,&ed,id,root,enabled,scores,1,ah,eh).unwrap(),pair);
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-040: atomic publication of a verified paired snapshot prefix.
// Separate canonical paired archive, trusted single writer, externally retained pin.
#[cfg(unix)]
pub mod semantic_atomic_incarnation {
    use super::{semantic_symbiosis,semantic_snapshot_persistence,semantic_epigenetic_inheritance};
    use sha2::{Digest,Sha256};
    use std::{fs,io::{self,Read,Write},path::Path};
    pub type Head=[u8;32];
    pub const SIZE:usize=448;
    pub const LIMIT:usize=1024;
    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"atomic incarnation mismatch")}
    fn genesis(identity:Head,root:Head)->Head{
        let mut h=Sha256::new();h.update(b"SOAINC40");h.update(identity);h.update(root);h.finalize().into()
    }
    fn step(old:Head,b:&[u8;SIZE])->Head{
        let mut h=Sha256::new();h.update(b"SOAINC40");h.update(old);h.update(b);h.finalize().into()
    }
    pub fn read(dir:&Path,identity:Head,root:Head,count:usize,pin:Head)->io::Result<Vec<[u8;SIZE]>>{
        if count>LIMIT||identity==[0;32]||root==[0;32]{return Err(invalid())}
        let mut entries=Vec::new();
        for e in fs::read_dir(dir)?{
            let e=e?;let n=e.file_name().into_string().map_err(|_|invalid())?;
            if n=="incarnation.stage" {if !e.file_type()?.is_file(){return Err(invalid())}continue}
            if entries.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}
            let mut raw=Vec::new();fs::File::open(e.path())?.take(449).read_to_end(&mut raw)?;
            let b:[u8;SIZE]=raw.try_into().map_err(|_|invalid())?;entries.push((n,b));
        }
        if entries.len()!=count{return Err(invalid())}
        entries.sort_by(|a,b|a.0.cmp(&b.0));let mut head=genesis(identity,root);let mut out=Vec::new();
        for (i,(n,b)) in entries.into_iter().enumerate(){
            let ordinal=((i+1) as u64).to_be_bytes();
            if n!=format!("{:04}.dlw",i+1)||&b[..8]!=b"SOABOX35"||&b[224..232]!=b"SOAEPI38"||b[8..16]!=ordinal||b[232..240]!=ordinal||b[24..56]!=identity||b[152..184]!=root||b[16..24]!=b[304..312]||b[120..152]!=b[312..344]||b[88..120]!=b[386..418]||b[184..208]!=b[353..377]{return Err(invalid())}
            head=step(head,&b);out.push(b);
        }
        if head!=pin{return Err(invalid())}Ok(out)
    }
    pub fn empty_pin(identity:Head,root:Head)->Head{genesis(identity,root)}
    pub fn publish(dir:&Path,ad:&Path,ed:&Path,identity:Head,root:Head,enabled:[bool;9],scores:[u64;3],count:usize,ap:Head,ep:Head,old:Head)->io::Result<Head>{
        if count==0||count>LIMIT{return Err(invalid())}
        let prior=read(dir,identity,root,count-1,old)?;
        semantic_symbiosis::observe(ad,ed,identity,root,enabled,scores,count,ap,ep)?;
        let a=semantic_snapshot_persistence::read(ad,identity,root,count,ap)?;
        let e=semantic_epigenetic_inheritance::read(ed,identity,root,enabled,scores,count,ep)?;
        let pair=|i:usize|->io::Result<[u8;SIZE]>{
            let mut b=[0;SIZE];b[..224].copy_from_slice(a.get(i).ok_or_else(invalid)?);
            b[224..].copy_from_slice(&semantic_epigenetic_inheritance::encode(&e.history()[i],i+1));Ok(b)
        };
        for (i,b) in prior.iter().enumerate(){if pair(i)?!=*b{return Err(invalid())}}
        let b=pair(count-1)?;let next=step(old,&b);
        let stage=dir.join("incarnation.stage");let dest=dir.join(format!("{:04}.dlw",count));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&stage)?;
        f.write_all(&b)?;f.sync_all()?;drop(f);
        if fs::read(&stage)?.as_slice()!=b.as_slice(){return Err(invalid())}
        fs::hard_link(&stage,&dest)?;fs::File::open(dir)?.sync_all()?;
        let restored=read(dir,identity,root,count,next)?;
        if restored.last()!=Some(&b){return Err(invalid())}
        fs::remove_file(&stage)?;fs::File::open(dir)?.sync_all()?;Ok(next)
    }
    // NEMESIS-041: recover only exact original staged/published bytes.
    // Caller supplies retained successor pin; no reconstruction or external pin update.
    pub fn recover(dir:&Path,identity:Head,root:Head,count:usize,old:Head,next:Head)->io::Result<()>{
        if count==0||count>LIMIT{return Err(invalid())}
        let stage=dir.join("incarnation.stage");let dest=dir.join(format!("{:04}.dlw",count));
        let load=|p:&Path|->io::Result<Option<[u8;SIZE]>>{
            match fs::symlink_metadata(p){
                Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(None),
                Err(e)=>Err(e),
                Ok(m)=>{if !m.is_file(){return Err(invalid())}let mut raw=Vec::new();fs::File::open(p)?.take(449).read_to_end(&mut raw)?;Ok(Some(raw.try_into().map_err(|_|invalid())?))}
            }
        };
        let s=load(&stage)?;let d=load(&dest)?;
        let b=match (s,d){(Some(a),Some(b)) if a==b=>a,(Some(a),None)=>a,(None,Some(b))=>b,_=>return Err(invalid())};
        if step(old,&b)!=next{return Err(invalid())}
        let ordinal=(count as u64).to_be_bytes();
        if &b[..8]!=b"SOABOX35"||&b[224..232]!=b"SOAEPI38"||b[8..16]!=ordinal||b[232..240]!=ordinal||b[24..56]!=identity||b[152..184]!=root||b[16..24]!=b[304..312]||b[120..152]!=b[312..344]||b[88..120]!=b[386..418]||b[184..208]!=b[353..377]{return Err(invalid())}
        if d.is_none(){
            read(dir,identity,root,count-1,old)?;
            fs::File::open(&stage)?.sync_all()?;fs::hard_link(&stage,&dest)?;
        }else{
            let records=read(dir,identity,root,count,next)?;
            let mut prior=genesis(identity,root);for r in &records[..count-1]{prior=step(prior,r);}
            if prior!=old{return Err(invalid())}
        }
        fs::File::open(dir)?.sync_all()?;
        if read(dir,identity,root,count,next)?.last()!=Some(&b){return Err(invalid())}
        if s.is_some(){fs::remove_file(&stage)?;fs::File::open(dir)?.sync_all()?;}
        Ok(())
    }
    #[test]fn regeneration_hard_exit(){
        // Child exits at controlled file-publication boundaries. No physical power-loss claim.
        if let Ok(base)=std::env::var("SOA041_CHILD"){
            let dir=std::path::PathBuf::from(base);
            let phase:usize=std::env::var("SOA041_PHASE").unwrap().parse().unwrap();
            let b=fs::read(dir.join("fixture")).unwrap();
            let stage=dir.join("incarnation.stage");let dest=dir.join("0001.dlw");
            if phase>=1{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&stage).unwrap();if phase>=2{f.write_all(&b).unwrap();}if phase>=3{f.sync_all().unwrap();}}
            if phase>=4{fs::hard_link(&stage,&dest).unwrap();}
            if phase>=5{fs::File::open(&dir).unwrap().sync_all().unwrap();}
            if phase>=6{fs::remove_file(&stage).unwrap();fs::File::open(&dir).unwrap().sync_all().unwrap();}
            std::process::exit(73);
        }
        let base=std::env::temp_dir().join(format!("soa-nemesis041-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let id=[1;32];let root=[2;32];let old=empty_pin(id,root);
        // Synthetic structurally valid pair, pinned before interruption.
        let mut b=[0u8;SIZE];b[..8].copy_from_slice(b"SOABOX35");b[224..232].copy_from_slice(b"SOAEPI38");
        b[8..16].copy_from_slice(&1u64.to_be_bytes());b[232..240].copy_from_slice(&1u64.to_be_bytes());
        b[24..56].copy_from_slice(&id);b[152..184].copy_from_slice(&root);
        let next=step(old,&b);
        for phase in 0..7{
            let dir=base.join(phase.to_string());fs::create_dir(&dir).unwrap();fs::write(dir.join("fixture"),b).unwrap();
            let status=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("semantic_atomic_incarnation::regeneration_hard_exit").env("SOA041_CHILD",&dir).env("SOA041_PHASE",phase.to_string()).status().unwrap();
            assert_eq!(status.code(),Some(73));fs::remove_file(dir.join("fixture")).unwrap();
            if phase<2{assert!(recover(&dir,id,root,1,old,next).is_err());assert!(!dir.join("0001.dlw").exists());}
            else{
                assert!(recover(&dir,id,root,1,old,[9;32]).is_err());
                recover(&dir,id,root,1,old,next).unwrap();
                assert_eq!(fs::read(dir.join("0001.dlw")).unwrap(),b.to_vec());
                assert!(!dir.join("incarnation.stage").exists());
                recover(&dir,id,root,1,old,next).unwrap();
                assert_eq!(read(&dir,id,root,1,next).unwrap(),vec![b]);
            }
        }
        fs::remove_dir_all(base).unwrap();
    }
    #[test]fn atomic_pair_publication(){
        use super::{semantic_recursive_self::{SelfModel,Candidate,Relation},semantic_snapshot_boxes::Boxes,semantic_epigenetic::{Epigenome,Proposal,Mark}};
        let base=std::env::temp_dir().join(format!("soa-nemesis040-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let ad=base.join("identity");let ed=base.join("epi");let dir=base.join("paired");
        for p in [&ad,&ed,&dir]{fs::create_dir(p).unwrap();}
        let id=[1;32];let root=[2;32];let enabled=[true;9];let scores=[5;3];
        let mut a=Boxes::new(id,root).unwrap();let ap=a.head();
        let e=Epigenome::new(id,root,enabled,scores).unwrap();let ep=e.head();
        let old=empty_pin(id,root);assert!(read(&dir,id,root,0,old).unwrap().is_empty());
        let mut s=SelfModel::new(id,ep,scores);
        let mut marks=[Mark::Neutral;9];marks[0]=Mark::Enhance;
        let p=Proposal{genotype:e.genotype(),parent:ep,tick:1,marks,evidence:[3;32],measured:[6,5,5],approved:true};
        let eh=semantic_epigenetic_inheritance::append(&ed,id,root,enabled,scores,0,ep,p).unwrap();
        assert!(publish(&dir,&ad,&ed,id,root,enabled,scores,1,ap,eh,old).is_err());
        let c=Candidate{identity:id,parent:ep,revision:eh,tick:1,baseline:scores,measured:p.measured,evidence:p.evidence,relation:Relation::Same,mirror_only:false,approved:true};
        s.admit(c).unwrap();a.capture(&s).unwrap();semantic_snapshot_persistence::append(&ad,id,root,0,ap,&a).unwrap();
        let ah=a.head();let next=publish(&dir,&ad,&ed,id,root,enabled,scores,1,ah,eh,old).unwrap();
        assert_ne!(next,old);assert!(!dir.join("incarnation.stage").exists());
        assert!(publish(&dir,&ad,&ed,id,root,enabled,scores,1,ah,eh,old).is_err());
        let path=dir.join("0001.dlw");let raw=fs::read(&path).unwrap();
        assert_eq!(raw.len(),SIZE);assert_eq!(read(&dir,id,root,1,next).unwrap().len(),1);
        for i in 0..SIZE{for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;fs::write(&path,bad).unwrap();assert!(read(&dir,id,root,1,next).is_err());}}
        fs::write(&path,&raw).unwrap();assert!(read(&dir,id,root,1,next).is_ok());
        fs::remove_dir_all(base).unwrap();
    }
}


// NEMESIS-042: bounded negative feedback; proposals only, not autonomous admission.
pub mod semantic_homeostasis {
    use super::semantic_epigenetic::Mark;
    pub const CELLS:usize=9;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Error { Range, ForbiddenTarget, ForbiddenExpression }
    pub fn regulate(enabled:[bool;CELLS],observed:[u8;CELLS],target:[u8;CELLS],tolerance:u8)->Result<[Mark;CELLS],Error>{
        if tolerance>2{return Err(Error::Range)}
        let mut out=[Mark::Neutral;CELLS];
        for i in 0..CELLS{
            if observed[i]>2||target[i]>2{return Err(Error::Range)}
            if !enabled[i]{
                if target[i]!=0{return Err(Error::ForbiddenTarget)}
                if observed[i]!=0{return Err(Error::ForbiddenExpression)}
                out[i]=Mark::Repress;continue
            }
            // Mark is an absolute expression level, not an incremental command.
            let e=target[i] as i8-observed[i] as i8;
            let next=if e.abs()<=tolerance as i8{observed[i]}else{(observed[i] as i8+e.signum()) as u8};
            out[i]=[Mark::Repress,Mark::Neutral,Mark::Enhance][next as usize];
        }
        Ok(out)
    }
    #[test]fn exhaustive_homeostasis(){
        for a in 0..3u8{for t in 0..3u8{for tol in 0..3u8{
            let m=regulate([true;9],[a;9],[t;9],tol).unwrap();
            let n=match m[0]{Mark::Repress=>0i8,Mark::Neutral=>1,Mark::Enhance=>2};
            let err=(t as i8-a as i8).abs();
            assert!((t as i8-n).abs()<=err);
            assert_eq!((n-a as i8).abs(),if err<=tol as i8{0}else{1});
            assert!(m.iter().all(|x|*x==m[0]));
        }}}
        assert_eq!(regulate([false;9],[0;9],[0;9],0).unwrap(),[Mark::Repress;9]);
        assert_eq!(regulate([false;9],[0;9],[1;9],0),Err(Error::ForbiddenTarget));
        assert_eq!(regulate([false;9],[1;9],[0;9],0),Err(Error::ForbiddenExpression));
        assert_eq!(regulate([true;9],[3;9],[0;9],0),Err(Error::Range));
        assert_eq!(regulate([true;9],[0;9],[3;9],0),Err(Error::Range));
        assert_eq!(regulate([true;9],[0;9],[0;9],3),Err(Error::Range));
        for a in 0..3u8{for t in 0..3u8{
            let mut x=a;
            for _ in 0..2{let m=regulate([true;9],[x;9],[t;9],0).unwrap();x=match m[0]{Mark::Repress=>0,Mark::Neutral=>1,Mark::Enhance=>2};}
            assert_eq!(x,t);
        }}
    }
}


// NEMESIS-043: deterministic metabolic credits and phase-local admission.
// Credits are abstract accounting units, not measured CPU time or energy.
pub mod semantic_metabolism {
    pub const PERIOD:u64=360;
    pub const PHASE_TICKS:u64=120;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Phase { Learn, Work, Repair }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Operation { Receive, Evaluate, Express, Consolidate, Snapshot }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial { Allocation, Phase, Budget, Time, ZeroCost }
    pub fn phase(tick:u64)->Phase {
        match (tick%PERIOD)/PHASE_TICKS {0=>Phase::Learn,1=>Phase::Work,_=>Phase::Repair}
    }
    pub fn permits(p:Phase,op:Operation)->bool{
        match p{
            Phase::Learn=>matches!(op,Operation::Receive|Operation::Evaluate),
            Phase::Work=>matches!(op,Operation::Receive|Operation::Evaluate|Operation::Express),
            Phase::Repair=>matches!(op,Operation::Evaluate|Operation::Consolidate|Operation::Snapshot),
        }
    }
    pub struct Metabolism { allocation:[u64;3], spent:[u64;3], ceiling:u64, tick:u64 }
    impl Metabolism{
        pub fn new(ceiling:u64,allocation:[u64;3])->Result<Self,Denial>{
            let sum=allocation.iter().try_fold(0u64,|a,b|a.checked_add(*b)).ok_or(Denial::Allocation)?;
            if sum>ceiling||allocation.contains(&0){return Err(Denial::Allocation)}
            Ok(Self{allocation,spent:[0;3],ceiling,tick:0})
        }
        pub fn tick(&self)->u64{self.tick}
        pub fn remaining(&self)->[u64;3]{std::array::from_fn(|i|self.allocation[i]-self.spent[i])}
        pub fn unspent(&self)->u64{self.ceiling-self.spent.iter().sum::<u64>()}
        pub fn advance(&mut self,tick:u64)->Result<(),Denial>{
            if tick<=self.tick||self.tick.checked_add(1)!=Some(tick){return Err(Denial::Time)}
            if tick/PERIOD!=self.tick/PERIOD{self.spent=[0;3];}
            self.tick=tick;Ok(())
        }
        pub fn charge(&mut self,op:Operation,cost:u64)->Result<(),Denial>{
            if cost==0{return Err(Denial::ZeroCost)}
            let p=phase(self.tick);
            if !permits(p,op){return Err(Denial::Phase)}
            let i=((self.tick%PERIOD)/PHASE_TICKS) as usize;
            let next=self.spent[i].checked_add(cost).ok_or(Denial::Budget)?;
            if next>self.allocation[i]{return Err(Denial::Budget)}
            self.spent[i]=next;Ok(())
        }
    }
    #[test]fn bounded_metabolism(){
        for t in 0..360{assert_eq!(phase(t),[Phase::Learn,Phase::Work,Phase::Repair][(t/120) as usize]);}
        assert_eq!(phase(360),Phase::Learn);
        assert!(Metabolism::new(360,[120,120,121]).is_err());
        assert!(Metabolism::new(u64::MAX,[u64::MAX,1,1]).is_err());
        assert!(Metabolism::new(360,[180,180,0]).is_err());
        let mut m=Metabolism::new(360,[120;3]).unwrap();
        assert_eq!(m.charge(Operation::Snapshot,1),Err(Denial::Phase));
        assert_eq!(m.charge(Operation::Receive,0),Err(Denial::ZeroCost));
        m.charge(Operation::Receive,120).unwrap();
        assert_eq!(m.charge(Operation::Receive,1),Err(Denial::Budget));
        assert_eq!(m.remaining(),[0,120,120]);
        assert_eq!(m.advance(120),Err(Denial::Time));
        for t in 1..=120{m.advance(t).unwrap();}
        m.charge(Operation::Express,120).unwrap();
        assert_eq!(m.charge(Operation::Express,1),Err(Denial::Budget));
        assert_eq!(m.remaining(),[0,0,120]);
        for t in 121..=240{m.advance(t).unwrap();}
        assert_eq!(m.charge(Operation::Receive,1),Err(Denial::Phase));
        m.charge(Operation::Consolidate,119).unwrap();m.charge(Operation::Snapshot,1).unwrap();
        assert_eq!(m.unspent(),0);
        assert_eq!(m.charge(Operation::Snapshot,1),Err(Denial::Budget));
        for t in 241..=360{m.advance(t).unwrap();}
        assert_eq!(m.remaining(),[120;3]);assert_eq!(m.unspent(),360);
        assert_eq!(m.tick(),360);
    }
}


// NEMESIS-044: bounded working-memory consolidation with provenance.
// Observation digests are caller-supplied; no claim of semantic truth or durable storage.
pub mod semantic_consolidation {
    use super::semantic_metabolism::{Metabolism,Operation,Phase,phase};
    use sha2::{Digest,Sha256};
    use std::collections::BTreeMap;
    pub type Head=[u8;32];
    pub const LIMIT:usize=1311;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Observation{pub content:Head,pub source:Head,pub tick:u64}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial{Invalid,Capacity,Phase,Time,Budget,Empty,Receipt}
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct Receipt{pub count:usize,pub unique:usize,pub digest:Head,pub previous:Head,pub tick:u64}
    pub struct Memory{pending:Vec<Observation>,history:Vec<Receipt>,head:Head}
    impl Memory{
        pub fn new(root:Head)->Option<Self>{
            if root==[0;32]{return None}
            let mut h=Sha256::new();h.update(b"SOACON44");h.update(root);
            Some(Self{pending:Vec::new(),history:Vec::new(),head:h.finalize().into()})
        }
        pub fn head(&self)->Head{self.head}
        pub fn pending(&self)->&[Observation]{&self.pending}
        pub fn history(&self)->&[Receipt]{&self.history}
        pub fn receive(&mut self,m:&mut Metabolism,o:Observation)->Result<(),Denial>{
            if self.pending.len()>=LIMIT||self.history.len()>=LIMIT{return Err(Denial::Capacity)}
            if o.content==[0;32]||o.source==[0;32]{return Err(Denial::Invalid)}
            if o.tick!=m.tick(){return Err(Denial::Time)}
            if phase(m.tick())==Phase::Repair{return Err(Denial::Phase)}
            m.charge(Operation::Receive,1).map_err(|_|Denial::Budget)?;
            self.pending.push(o);Ok(())
        }
        pub fn preview(&self,m:&Metabolism)->Result<Receipt,Denial>{
            if phase(m.tick())!=Phase::Repair{return Err(Denial::Phase)}
            if self.pending.is_empty(){return Err(Denial::Empty)}
            if self.history.len()>=LIMIT{return Err(Denial::Capacity)}
            if self.pending.iter().any(|o|o.tick>m.tick()){return Err(Denial::Time)}
            let mut counts=BTreeMap::<Head,u64>::new();
            let mut h=Sha256::new();h.update(b"SOACON44");h.update(self.head);
            h.update(m.tick().to_be_bytes());h.update((self.pending.len() as u64).to_be_bytes());
            // All ordered observations, including duplicates and provenance, affect the receipt.
            for o in &self.pending{h.update(o.content);h.update(o.source);h.update(o.tick.to_be_bytes());*counts.entry(o.content).or_default()+=1;}
            h.update((counts.len() as u64).to_be_bytes());
            for (k,v) in &counts{h.update(k);h.update(v.to_be_bytes());}
            Ok(Receipt{count:self.pending.len(),unique:counts.len(),digest:h.finalize().into(),previous:self.head,tick:m.tick()})
        }
        // No recycling before a matching receipt is supplied. This is an in-memory
        // acknowledgment, not proof that original observation bytes were durably archived.
        pub fn consolidate(&mut self,m:&mut Metabolism,expected:&Receipt)->Result<Head,Denial>{
            let r=self.preview(m)?;
            if &r!=expected{return Err(Denial::Receipt)}
            m.charge(Operation::Consolidate,r.count as u64).map_err(|_|Denial::Budget)?;
            self.head=r.digest;self.history.push(r);self.pending.clear();Ok(self.head)
        }
    }
    // NEMESIS-045: durable observation commitment records before recycling.
    // Trusted single writer; raw external content and independent pins remain separate.
    #[cfg(unix)]
    pub fn retain_and_consolidate(dir:&std::path::Path,a:&mut Memory,m:&mut Metabolism,expected:&Receipt)->std::io::Result<Head>{
        use std::{fs,io::{self,Write,Read}};
        let invalid=||io::Error::new(io::ErrorKind::InvalidData,"consolidation retention mismatch");
        let r=a.preview(m).map_err(|_|invalid())?;
        if &r!=expected||m.remaining()[2]<r.count as u64{return Err(invalid())}
        let mut b=Vec::with_capacity(96+72*r.count);
        b.extend_from_slice(b"SOAMEM45");b.extend_from_slice(&(r.count as u64).to_be_bytes());
        b.extend_from_slice(&(r.unique as u64).to_be_bytes());b.extend_from_slice(&r.tick.to_be_bytes());
        b.extend_from_slice(&r.previous);b.extend_from_slice(&r.digest);
        for o in a.pending(){b.extend_from_slice(&o.content);b.extend_from_slice(&o.source);b.extend_from_slice(&o.tick.to_be_bytes());}
        let path=dir.join(format!("{:04}.dlw",a.history().len()+1));
        // Existing files can only be reused if every original byte matches.
        match fs::OpenOptions::new().write(true).create_new(true).open(&path){
            Ok(mut f)=>{f.write_all(&b)?;f.sync_all()?;}
            Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{},
            Err(e)=>return Err(e)
        }
        if !fs::symlink_metadata(&path)?.is_file(){return Err(invalid())}
        let f=fs::File::open(&path)?;let mut raw=Vec::new();
        (&f).take((b.len()+1) as u64).read_to_end(&mut raw)?;
        if raw!=b{return Err(invalid())}
        f.sync_all()?;fs::File::open(dir)?.sync_all()?;
        a.consolidate(m,&r).map_err(|_|invalid())
    }
    // NEMESIS-046: independent readback of canonical observation commitments.
    #[cfg(unix)]
    pub fn recollect(dir:&std::path::Path,root:Head,count:usize,pin:Head)->std::io::Result<Vec<Receipt>>{
        use std::{fs,io::{self,Read}};
        let invalid=||io::Error::new(io::ErrorKind::InvalidData,"recollection mismatch");
        if count>LIMIT{return Err(invalid())}
        let mut head=Memory::new(root).ok_or_else(invalid)?.head();
        let mut names=Vec::new();
        for e in fs::read_dir(dir)?{let e=e?;if names.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}names.push(e.file_name());}
        if names.len()!=count{return Err(invalid())}
        names.sort();let mut out=Vec::new();let mut last_tick=0;
        for (i,name) in names.into_iter().enumerate(){
            if name.to_str()!=Some(format!("{:04}.dlw",i+1).as_str()){return Err(invalid())}
            let mut b=Vec::new();fs::File::open(dir.join(name))?.take((97+72*LIMIT) as u64).read_to_end(&mut b)?;
            if b.len()<96||&b[..8]!=b"SOAMEM45"{return Err(invalid())}
            let num=|p:usize|u64::from_be_bytes(b[p..p+8].try_into().unwrap());
            let n=num(8);let u=num(16);let tick=num(24);
            if n==0||n>LIMIT as u64||u==0||u>n||b.len()!=96+72*n as usize||b[32..64]!=head||phase(tick)!=Phase::Repair||(i>0&&tick<last_tick){return Err(invalid())}
            let mut h=Sha256::new();h.update(b"SOACON44");h.update(head);h.update(tick.to_be_bytes());h.update(n.to_be_bytes());
            let mut counts=BTreeMap::<Head,u64>::new();let mut previous_tick=0;
            for o in b[96..].chunks_exact(72){
                let content:Head=o[..32].try_into().unwrap();let source:Head=o[32..64].try_into().unwrap();let t=u64::from_be_bytes(o[64..].try_into().unwrap());
                if content==[0;32]||source==[0;32]||t>tick||t<previous_tick||phase(t)==Phase::Repair{return Err(invalid())}
                previous_tick=t;h.update(o);*counts.entry(content).or_default()+=1;
            }
            if counts.len() as u64!=u{return Err(invalid())}
            h.update(u.to_be_bytes());for (k,v) in counts{h.update(k);h.update(v.to_be_bytes());}
            let digest:Head=h.finalize().into();if b[64..96]!=digest{return Err(invalid())}
            out.push(Receipt{count:n as usize,unique:u as usize,digest,previous:head,tick});head=digest;last_tick=tick;
        }
        if head!=pin{return Err(invalid())}Ok(out)
    }
    // NEMESIS-047: bounded associative queries over independently verified records.
    // Queries are exact digest matches, not semantic inference or source authentication.
    #[cfg(unix)]
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Association {pub batch:usize,pub ordinal:usize,pub observation:Observation}
    #[cfg(unix)]
    pub struct AssociativeIndex {records:Vec<Association>,content:BTreeMap<Head,Vec<usize>>,source:BTreeMap<Head,Vec<usize>>}
    #[cfg(unix)]
    impl AssociativeIndex {
        pub const MAX_RESULTS:usize=1311;
        pub fn build(dir:&std::path::Path,root:Head,count:usize,pin:Head)->std::io::Result<Self>{
            use std::{fs,io::{self,Read}};
            let invalid=||io::Error::new(io::ErrorKind::InvalidData,"associative archive mismatch");
            let receipts=recollect(dir,root,count,pin)?;
            let mut index=Self{records:Vec::new(),content:BTreeMap::new(),source:BTreeMap::new()};
            for (i,r) in receipts.iter().enumerate(){
                let path=dir.join(format!("{:04}.dlw",i+1));
                if !fs::symlink_metadata(&path)?.is_file(){return Err(invalid())}
                let mut b=Vec::new();fs::File::open(path)?.take((97+72*LIMIT) as u64).read_to_end(&mut b)?;
                if b.len()!=96+72*r.count||&b[..8]!=b"SOAMEM45"||b[8..16]!=(r.count as u64).to_be_bytes()||b[16..24]!=(r.unique as u64).to_be_bytes()||b[24..32]!=r.tick.to_be_bytes()||b[32..64]!=r.previous||b[64..96]!=r.digest{return Err(invalid())}
                // Recompute the same receipt from the exact bytes used to build the index.
                let mut h=Sha256::new();h.update(b"SOACON44");h.update(r.previous);h.update(r.tick.to_be_bytes());h.update((r.count as u64).to_be_bytes());
                let mut counts=BTreeMap::<Head,u64>::new();
                for (j,o) in b[96..].chunks_exact(72).enumerate(){
                    let content:Head=o[..32].try_into().unwrap();let source:Head=o[32..64].try_into().unwrap();let tick=u64::from_be_bytes(o[64..].try_into().unwrap());
                    h.update(o);*counts.entry(content).or_default()+=1;
                    let pos=index.records.len();index.records.push(Association{batch:i+1,ordinal:j+1,observation:Observation{content,source,tick}});
                    index.content.entry(content).or_default().push(pos);index.source.entry(source).or_default().push(pos);
                }
                h.update((counts.len() as u64).to_be_bytes());for(k,v)in counts{h.update(k);h.update(v.to_be_bytes());}
                let digest:Head=h.finalize().into();if digest!=r.digest{return Err(invalid())}
            }
            Ok(index)
        }
        pub fn len(&self)->usize{self.records.len()}
        // Ordered, paginated intersection of optional exact content/source and inclusive time interval.
        pub fn query(&self,content:Option<Head>,source:Option<Head>,start:u64,end:u64,offset:usize,limit:usize)->Option<Vec<Association>>{
            if start>end||limit==0||limit>Self::MAX_RESULTS{return None}
            let candidates:Box<dyn Iterator<Item=usize>+'_>=match (content,source){
                (Some(c),_)=>Box::new(self.content.get(&c).into_iter().flatten().copied()),
                (None,Some(s))=>Box::new(self.source.get(&s).into_iter().flatten().copied()),
                (None,None)=>Box::new(0..self.records.len()),
            };
            Some(candidates.map(|i|self.records[i]).filter(|a|{
                let o=a.observation;
                content.map_or(true,|c|c==o.content)&&source.map_or(true,|s|s==o.source)&&o.tick>=start&&o.tick<=end
            }).skip(offset).take(limit).collect())
        }
    }
    // NEMESIS-048: bounded evidence graph over verified associative records.
    // Observed = shared recorded source; inferred = two-edge path, not causation.
    #[cfg(unix)]
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub enum Relationship { Unknown, Observed{source:Head,left:(usize,usize),right:(usize,usize)}, Inferred{via:Head} }
    #[cfg(unix)]
    pub struct RelationGraph { nodes:Vec<Head>, edges:BTreeMap<(Head,Head),Relationship> }
    #[cfg(unix)]
    impl RelationGraph {
        pub const MAX_NODES:usize=81;
        pub const MAX_INPUT:usize=1311;
        pub fn build(index:&AssociativeIndex,start:u64,end:u64)->Option<Self>{
            let records=index.query(None,None,start,end,0,Self::MAX_INPUT)?;
            if !index.query(None,None,start,end,Self::MAX_INPUT,1)?.is_empty(){return None}
            let mut nodes=Vec::new();
            let mut groups=BTreeMap::<Head,BTreeMap<Head,(usize,usize)>>::new();
            for a in records {
                let o=a.observation;
                if !nodes.contains(&o.content){if nodes.len()>=Self::MAX_NODES{return None}nodes.push(o.content);}
                groups.entry(o.source).or_default().entry(o.content).or_insert((a.batch,a.ordinal));
            }
            nodes.sort();
            let mut edges=BTreeMap::new();
            for (source,g) in groups {
                let entries:Vec<_>=g.into_iter().collect();
                for i in 0..entries.len(){for j in i+1..entries.len(){
                    let (a,left)=entries[i];let(b,right)=entries[j];
                    edges.entry((a,b)).or_insert(Relationship::Observed{source,left,right});
                }}
            }
            Some(Self{nodes,edges})
        }
        pub fn nodes(&self)->&[Head]{&self.nodes}
        pub fn observed_count(&self)->usize{self.edges.len()}
        fn direct(&self,a:Head,b:Head)->Option<&Relationship>{
            if a<b{self.edges.get(&(a,b))}else if b<a{self.edges.get(&(b,a))}else{None}
        }
        pub fn relation(&self,a:Head,b:Head)->Relationship{
            if a==b||!self.nodes.contains(&a)||!self.nodes.contains(&b){return Relationship::Unknown}
            if let Some(r)=self.direct(a,b){return r.clone()}
            for &via in &self.nodes{
                if self.direct(a,via).is_some()&&self.direct(via,b).is_some(){return Relationship::Inferred{via}}
            }
            Relationship::Unknown
        }
    }
    #[cfg(unix)]
    #[test]fn bounded_relation_graph(){
        use std::fs;
        let dir=std::env::temp_dir().join(format!("soa-nemesis048-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let root=[1;32];let mut a=Memory::new(root).unwrap();let mut m=Metabolism::new(360,[120;3]).unwrap();
        for (content,source) in [(2,9),(3,9),(3,8),(4,8),(5,7)]{
            a.receive(&mut m,Observation{content:[content;32],source:[source;32],tick:0}).unwrap();
        }
        for t in 1..=240{m.advance(t).unwrap();}
        let r=a.preview(&m).unwrap();let pin=retain_and_consolidate(&dir,&mut a,&mut m,&r).unwrap();
        let x=AssociativeIndex::build(&dir,root,1,pin).unwrap();
        let g=RelationGraph::build(&x,0,239).unwrap();
        assert_eq!(g.nodes().len(),4);assert_eq!(g.observed_count(),2);
        assert!(matches!(g.relation([2;32],[3;32]),Relationship::Observed{source,left:(1,1),right:(1,2)} if source==[9;32]));
        assert_eq!(g.relation([2;32],[4;32]),Relationship::Inferred{via:[3;32]});
        assert_eq!(g.relation([4;32],[2;32]),Relationship::Inferred{via:[3;32]});
        assert_eq!(g.relation([2;32],[5;32]),Relationship::Unknown);
        assert_eq!(g.relation([2;32],[2;32]),Relationship::Unknown);
        assert_eq!(g.relation([2;32],[6;32]),Relationship::Unknown);
        assert_eq!(g.observed_count(),2);
        assert!(RelationGraph::build(&x,2,1).is_none());
        assert_eq!(RelationGraph::build(&x,1,239).unwrap().nodes().len(),0);
        fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(unix)]
    #[test]fn associative_recollection(){
        use std::fs;
        let dir=std::env::temp_dir().join(format!("soa-nemesis047-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let root=[1;32];let mut a=Memory::new(root).unwrap();let mut m=Metabolism::new(360,[120;3]).unwrap();
        let genesis=a.head();assert_eq!(AssociativeIndex::build(&dir,root,0,genesis).unwrap().len(),0);
        a.receive(&mut m,Observation{content:[2;32],source:[3;32],tick:0}).unwrap();
        m.advance(1).unwrap();
        a.receive(&mut m,Observation{content:[2;32],source:[4;32],tick:1}).unwrap();
        a.receive(&mut m,Observation{content:[5;32],source:[3;32],tick:1}).unwrap();
        for t in 2..=240{m.advance(t).unwrap();}
        let r=a.preview(&m).unwrap();let pin=retain_and_consolidate(&dir,&mut a,&mut m,&r).unwrap();
        let x=AssociativeIndex::build(&dir,root,1,pin).unwrap();
        assert_eq!(x.len(),3);
        assert_eq!(x.query(Some([2;32]),None,0,1,0,10).unwrap().len(),2);
        assert_eq!(x.query(None,Some([3;32]),0,1,0,10).unwrap().len(),2);
        let y=x.query(Some([2;32]),Some([4;32]),1,1,0,10).unwrap();assert_eq!(y.len(),1);assert_eq!(y[0].ordinal,2);
        assert_eq!(x.query(None,None,1,1,0,10).unwrap().len(),2);
        assert_eq!(x.query(None,None,0,1,1,1).unwrap()[0].ordinal,2);
        assert!(x.query(Some([9;32]),None,0,1,0,10).unwrap().is_empty());
        assert!(x.query(None,None,2,1,0,10).is_none());
        assert!(x.query(None,None,0,1,0,0).is_none());
        assert!(x.query(None,None,0,1,0,1312).is_none());
        assert!(AssociativeIndex::build(&dir,root,1,genesis).is_err());
        let p=dir.join("0001.dlw");let raw=fs::read(&p).unwrap();let mut bad=raw.clone();bad[96]^=1;fs::write(&p,bad).unwrap();
        assert!(AssociativeIndex::build(&dir,root,1,pin).is_err());
        fs::write(&p,raw).unwrap();assert_eq!(AssociativeIndex::build(&dir,root,1,pin).unwrap().len(),3);
        fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(unix)]
    #[test]fn recollection_exact_archive(){
        use std::fs;
        let dir=std::env::temp_dir().join(format!("soa-nemesis046-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let root=[1;32];let mut a=Memory::new(root).unwrap();let mut m=Metabolism::new(360,[120;3]).unwrap();let genesis=a.head();
        assert!(recollect(&dir,root,0,genesis).unwrap().is_empty());
        a.receive(&mut m,Observation{content:[2;32],source:[3;32],tick:0}).unwrap();
        for t in 1..=240{m.advance(t).unwrap();}
        let r=a.preview(&m).unwrap();let pin=retain_and_consolidate(&dir,&mut a,&mut m,&r).unwrap();
        assert_eq!(recollect(&dir,root,1,pin).unwrap(),vec![r]);
        assert!(recollect(&dir,root,1,genesis).is_err());
        let p=dir.join("0001.dlw");let raw=fs::read(&p).unwrap();
        for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&p,b).unwrap();assert!(recollect(&dir,root,1,pin).is_err());}}
        for n in 0..raw.len(){fs::write(&p,&raw[..n]).unwrap();assert!(recollect(&dir,root,1,pin).is_err());}
        fs::write(&p,&raw).unwrap();assert!(recollect(&dir,root,1,pin).is_ok());
        fs::remove_file(&p).unwrap();assert!(recollect(&dir,root,1,pin).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(unix)]
    #[test]fn retained_observation_records(){
        use std::fs;
        let dir=std::env::temp_dir().join(format!("soa-nemesis045-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let mut m=Metabolism::new(360,[120;3]).unwrap();let mut a=Memory::new([1;32]).unwrap();
        let o=Observation{content:[2;32],source:[3;32],tick:0};a.receive(&mut m,o).unwrap();
        let mut o2=o;o2.source=[4;32];a.receive(&mut m,o2).unwrap();
        for t in 1..=240{m.advance(t).unwrap();}
        let r=a.preview(&m).unwrap();let p=dir.join("0001.dlw");
        fs::write(&p,b"partial").unwrap();
        assert!(retain_and_consolidate(&dir,&mut a,&mut m,&r).is_err());
        assert_eq!(a.pending().len(),2);assert!(a.history().is_empty());assert_eq!(m.remaining()[2],120);
        fs::remove_file(&p).unwrap();
        assert_eq!(retain_and_consolidate(&dir,&mut a,&mut m,&r).unwrap(),r.digest);
        assert!(a.pending().is_empty());assert_eq!(a.history().len(),1);assert_eq!(m.remaining()[2],118);
        let raw=fs::read(&p).unwrap();assert_eq!(raw.len(),240);
        assert_eq!(&raw[96..128],&o.content);assert_eq!(&raw[128..160],&o.source);
        assert_eq!(&raw[168..200],&o2.content);assert_eq!(&raw[200..232],&o2.source);
        assert!(retain_and_consolidate(&dir,&mut a,&mut m,&r).is_err());
        assert_eq!(fs::read(&p).unwrap(),raw);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]fn repair_consolidation(){
        let mut m=Metabolism::new(360,[120;3]).unwrap();
        let mut a=Memory::new([1;32]).unwrap();let genesis=a.head();
        let o=Observation{content:[2;32],source:[3;32],tick:0};
        assert_eq!(a.preview(&m),Err(Denial::Phase));
        let mut wrong=o;wrong.tick=1;assert_eq!(a.receive(&mut m,wrong),Err(Denial::Time));
        wrong=o;wrong.source=[0;32];assert_eq!(a.receive(&mut m,wrong),Err(Denial::Invalid));
        a.receive(&mut m,o).unwrap();a.receive(&mut m,o).unwrap();
        let mut other=o;other.source=[4;32];a.receive(&mut m,other).unwrap();
        assert_eq!(a.pending().len(),3);assert_eq!(m.remaining(),[117,120,120]);
        for t in 1..=240{m.advance(t).unwrap();}
        let mut late=o;late.tick=240;assert_eq!(a.receive(&mut m,late),Err(Denial::Phase));
        let r=a.preview(&m).unwrap();assert_eq!(r.count,3);assert_eq!(r.unique,1);
        assert_eq!(r.previous,genesis);assert_eq!(a.preview(&m).unwrap(),r);
        let mut bad=r.clone();bad.digest[0]^=1;
        assert_eq!(a.consolidate(&mut m,&bad),Err(Denial::Receipt));
        assert_eq!(a.pending().len(),3);assert_eq!(m.remaining(),[117,120,120]);
        assert_eq!(a.consolidate(&mut m,&r).unwrap(),r.digest);
        assert!(a.pending().is_empty());assert_eq!(a.history(),&[r.clone()]);
        assert_eq!(m.remaining(),[117,120,117]);assert_eq!(a.consolidate(&mut m,&r),Err(Denial::Empty));
        // A denied repair charge must preserve pending observations and history.
        let mut n=Metabolism::new(3,[1;3]).unwrap();let mut b=Memory::new([1;32]).unwrap();
        b.receive(&mut n,o).unwrap();for t in 1..=240{n.advance(t).unwrap();}
        n.charge(Operation::Snapshot,1).unwrap();let r2=b.preview(&n).unwrap();
        assert_eq!(b.consolidate(&mut n,&r2),Err(Denial::Budget));
        assert_eq!(b.pending(),&[o]);assert!(b.history().is_empty());assert_eq!(b.head(),genesis);
    }
}


// NEMESIS-049: bounded hypothesis evidence inventory, not truth adjudication.
pub mod semantic_discernment {
    use std::collections::BTreeMap;
    pub type Head=[u8;32];
    pub const LIMIT:usize=1311;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Mark { Contradict, Unresolved, Support }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Verdict { Insufficient, Supported, Contradicted, Conflicted }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial { Invalid, WrongHypothesis, Duplicate, Capacity }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Evidence {pub hypothesis:Head,pub record:Head,pub source:Head,pub mark:Mark}
    pub struct Discernment {hypothesis:Head,records:BTreeMap<Head,Evidence>,counts:[usize;3]}
    impl Discernment {
        pub fn new(hypothesis:Head)->Option<Self>{
            if hypothesis==[0;32]{return None}
            Some(Self{hypothesis,records:BTreeMap::new(),counts:[0;3]})
        }
        pub fn admit(&mut self,e:Evidence)->Result<(),Denial>{
            if e.hypothesis!=self.hypothesis{return Err(Denial::WrongHypothesis)}
            if e.record==[0;32]||e.source==[0;32]{return Err(Denial::Invalid)}
            if self.records.contains_key(&e.record){return Err(Denial::Duplicate)}
            if self.records.len()>=LIMIT{return Err(Denial::Capacity)}
            let i=match e.mark{Mark::Contradict=>0,Mark::Unresolved=>1,Mark::Support=>2};
            self.records.insert(e.record,e);self.counts[i]+=1;Ok(())
        }
        pub fn counts(&self)->[usize;3]{self.counts}
        pub fn evidence(&self)->impl Iterator<Item=&Evidence>{self.records.values()}
        pub fn verdict(&self)->Verdict{
            match(self.counts[0]>0,self.counts[2]>0){
                (false,false)=>Verdict::Insufficient,(false,true)=>Verdict::Supported,
                (true,false)=>Verdict::Contradicted,(true,true)=>Verdict::Conflicted
            }
        }
    }
    #[test]fn discernment_preserves_conflict(){
        for n in 0..=3{for u in 0..=3{for p in 0..=3{
            let mut d=Discernment::new([1;32]).unwrap();
            let mut id=1u8;
            for (count,mark) in [(n,Mark::Contradict),(u,Mark::Unresolved),(p,Mark::Support)]{
                for _ in 0..count{
                    d.admit(Evidence{hypothesis:[1;32],record:[id;32],source:[2;32],mark}).unwrap();id+=1;
                }
            }
            assert_eq!(d.counts(),[n,u,p]);
            assert_eq!(d.verdict(),match(n>0,p>0){(false,false)=>Verdict::Insufficient,(false,true)=>Verdict::Supported,(true,false)=>Verdict::Contradicted,(true,true)=>Verdict::Conflicted});
            assert_eq!(d.evidence().count(),n+u+p);
        }}}
        assert!(Discernment::new([0;32]).is_none());
        let mut d=Discernment::new([1;32]).unwrap();
        let e=Evidence{hypothesis:[1;32],record:[3;32],source:[2;32],mark:Mark::Support};
        d.admit(e).unwrap();
        assert_eq!(d.admit(Evidence{mark:Mark::Contradict,..e}),Err(Denial::Duplicate));
        assert_eq!(d.admit(Evidence{hypothesis:[9;32],..e}),Err(Denial::WrongHypothesis));
        assert_eq!(d.admit(Evidence{record:[0;32],..e}),Err(Denial::Invalid));
        assert_eq!(d.admit(Evidence{source:[0;32],..e}),Err(Denial::Invalid));
        assert_eq!(d.counts(),[0,0,1]);
        let mut full=Discernment::new([1;32]).unwrap();
        for i in 1..=LIMIT{let mut record=[0;32];record[..8].copy_from_slice(&(i as u64).to_be_bytes());full.admit(Evidence{record,..e}).unwrap();}
        assert_eq!(full.admit(e),Err(Denial::Capacity));
        assert_eq!(full.counts(),[0,0,LIMIT]);
    }
}


// NEMESIS-050: append-only hypothesis revision snapshots over cumulative evidence.
pub mod semantic_reflection {
    use super::semantic_discernment::{Discernment,Evidence,Head,Mark,Verdict,LIMIT};
    use sha2::{Digest,Sha256};
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct Revision {pub ordinal:usize,pub tick:u64,pub previous:Head,pub digest:Head,pub counts:[usize;3],pub verdict:Verdict}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Denial {Invalid,Time,Unchanged,Capacity,Evidence}
    pub struct Reflection {hypothesis:Head,inventory:Discernment,history:Vec<Revision>,head:Head,committed:usize}
    impl Reflection {
        pub fn new(hypothesis:Head)->Option<Self>{
            let inventory=Discernment::new(hypothesis)?;
            let mut h=Sha256::new();h.update(b"SOAREF50");h.update(hypothesis);
            Some(Self{hypothesis,inventory,history:Vec::new(),head:h.finalize().into(),committed:0})
        }
        pub fn admit(&mut self,e:Evidence)->Result<(),Denial>{self.inventory.admit(e).map_err(|_|Denial::Evidence)}
        pub fn history(&self)->&[Revision]{&self.history}
        pub fn head(&self)->Head{self.head}
        pub fn reflect(&mut self,tick:u64)->Result<Head,Denial>{
            if tick==0||self.history.last().map_or(false,|r|tick<=r.tick){return Err(Denial::Time)}
            if self.history.len()>=LIMIT{return Err(Denial::Capacity)}
            let counts=self.inventory.counts();let n=counts.iter().sum::<usize>();
            if n==self.committed{return Err(Denial::Unchanged)}
            let ordinal=self.history.len()+1;let verdict=self.inventory.verdict();
            let mut h=Sha256::new();h.update(b"SOAREF50");h.update(self.hypothesis);h.update(self.head);
            h.update((ordinal as u64).to_be_bytes());h.update(tick.to_be_bytes());
            for c in counts{h.update((c as u64).to_be_bytes());}
            for e in self.inventory.evidence(){h.update(e.record);h.update(e.source);h.update([match e.mark{Mark::Contradict=>0,Mark::Unresolved=>1,Mark::Support=>2}]);}
            let digest:Head=h.finalize().into();
            self.history.push(Revision{ordinal,tick,previous:self.head,digest,counts,verdict});
            self.head=digest;self.committed=n;Ok(digest)
        }
    }
    // NEMESIS-051: canonical cumulative-evidence revision files, trusted single writer.
    #[cfg(unix)]
    fn encode(x:&Reflection)->Option<Vec<u8>>{
        let r=x.history.last()?;
        if x.inventory.counts()!=r.counts{return None}
        let mut b=Vec::new();b.extend_from_slice(b"SOAREF51");b.extend_from_slice(&x.hypothesis);
        b.extend_from_slice(&(r.ordinal as u64).to_be_bytes());b.extend_from_slice(&r.tick.to_be_bytes());
        b.extend_from_slice(&r.previous);b.extend_from_slice(&r.digest);
        for c in r.counts{b.extend_from_slice(&(c as u64).to_be_bytes());}
        for e in x.inventory.evidence(){b.extend_from_slice(&e.record);b.extend_from_slice(&e.source);b.push(match e.mark{Mark::Contradict=>0,Mark::Unresolved=>1,Mark::Support=>2});}
        Some(b)
    }
    #[cfg(unix)]
    pub const MAX_FILE:usize=144+65*LIMIT;
    #[cfg(unix)]
    fn invalid()->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,"reflection archive mismatch")}
    #[cfg(unix)]
    pub fn restore(dir:&std::path::Path,hypothesis:Head,count:usize,pin:Head)->std::io::Result<Reflection>{
        use std::{fs,io::Read};
        if count>LIMIT{return Err(invalid())}
        let mut x=Reflection::new(hypothesis).ok_or_else(invalid)?;
        let mut names=Vec::new();
        for e in fs::read_dir(dir)?{let e=e?;if names.len()>=LIMIT||!e.file_type()?.is_file(){return Err(invalid())}names.push(e.file_name());}
        if names.len()!=count{return Err(invalid())}names.sort();
        for (i,name) in names.into_iter().enumerate(){
            if name.to_str()!=Some(format!("{:04}.dlw",i+1).as_str()){return Err(invalid())}
            let mut b=Vec::new();fs::File::open(dir.join(name))?.take((MAX_FILE+1) as u64).read_to_end(&mut b)?;
            if b.len()<144||b.len()>MAX_FILE||&b[..8]!=b"SOAREF51"||b[8..40]!=hypothesis||(b.len()-144)%65!=0{return Err(invalid())}
            let tick=u64::from_be_bytes(b[48..56].try_into().unwrap());
            let mut incoming=std::collections::BTreeMap::new();
            for row in b[144..].chunks_exact(65){
                let record:Head=row[..32].try_into().unwrap();let source:Head=row[32..64].try_into().unwrap();
                let mark=match row[64]{0=>Mark::Contradict,1=>Mark::Unresolved,2=>Mark::Support,_=>return Err(invalid())};
                let e=Evidence{hypothesis,record,source,mark};
                if incoming.insert(record,e).is_some(){return Err(invalid())}
            }
            for e in x.inventory.evidence(){if incoming.get(&e.record)!=Some(e){return Err(invalid())}}
            let old:std::collections::BTreeSet<_>=x.inventory.evidence().map(|e|e.record).collect();
            for (k,e) in incoming{if !old.contains(&k){x.admit(e).map_err(|_|invalid())?;}}
            x.reflect(tick).map_err(|_|invalid())?;
            if encode(&x).as_deref()!=Some(b.as_slice()){return Err(invalid())}
        }
        if x.head()!=pin{return Err(invalid())}Ok(x)
    }
    #[cfg(unix)]
    pub fn retain(dir:&std::path::Path,x:&Reflection,old:Head)->std::io::Result<()>{
        use std::{fs,io::Write};
        let r=x.history.last().ok_or_else(invalid)?;
        if r.previous!=old{return Err(invalid())}
        let b=encode(x).ok_or_else(invalid)?;
        restore(dir,x.hypothesis,r.ordinal-1,old)?;
        let path=dir.join(format!("{:04}.dlw",r.ordinal));
        let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
        f.write_all(&b)?;f.sync_all()?;fs::File::open(dir)?.sync_all()?;
        let y=restore(dir,x.hypothesis,r.ordinal,r.digest)?;
        if y.history()!=x.history(){return Err(invalid())}Ok(())
    }
    // NEMESIS-052: stage outside the strict revision inventory; trusted single writer.
    #[cfg(unix)]
    pub fn recover_revision(dir:&std::path::Path,stage:&std::path::Path,hypothesis:Head,count:usize,old:Head,next:Head)->std::io::Result<()>{
        use std::{fs,io::Read};
        if count==0||count>LIMIT||stage.parent()==Some(dir){return Err(invalid())}
        let dest=dir.join(format!("{:04}.dlw",count));
        let read=|p:&std::path::Path|->std::io::Result<Vec<u8>>{
            if !fs::symlink_metadata(p)?.is_file(){return Err(invalid())}
            let mut b=Vec::new();fs::File::open(p)?.take((MAX_FILE+1) as u64).read_to_end(&mut b)?;
            if b.len()<144||b.len()>MAX_FILE||&b[..8]!=b"SOAREF51"||b[8..40]!=hypothesis||b[40..48]!=(count as u64).to_be_bytes()||b[56..88]!=old||b[88..120]!=next{return Err(invalid())}Ok(b)
        };
        let staged=match fs::symlink_metadata(stage){Ok(_)=>Some(read(stage)?),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(e)=>return Err(e)};
        match fs::symlink_metadata(&dest){
            Ok(_)=>{let b=read(&dest)?;if staged.as_ref().map_or(false,|s|s!=&b){return Err(invalid())}},
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{
                let b=staged.as_ref().ok_or_else(invalid)?;
                let mut x=restore(dir,hypothesis,count-1,old)?;
                let tick=u64::from_be_bytes(b[48..56].try_into().unwrap());
                if (b.len()-144)%65!=0{return Err(invalid())}
                let old_records:std::collections::BTreeMap<_,_>=x.inventory.evidence().map(|e|(e.record,*e)).collect();
                for row in b[144..].chunks_exact(65){
                    let record:Head=row[..32].try_into().unwrap();let source:Head=row[32..64].try_into().unwrap();
                    let mark=match row[64]{0=>Mark::Contradict,1=>Mark::Unresolved,2=>Mark::Support,_=>return Err(invalid())};
                    let e=Evidence{hypothesis,record,source,mark};
                    if let Some(prior)=old_records.get(&record){if prior!=&e{return Err(invalid())}}
                    else{x.admit(e).map_err(|_|invalid())?;}
                }
                x.reflect(tick).map_err(|_|invalid())?;
                if x.head()!=next||encode(&x).as_deref()!=Some(b.as_slice()){return Err(invalid())}
                fs::File::open(stage)?.sync_all()?;fs::hard_link(stage,&dest)?;
            },
            Err(e)=>return Err(e)
        }
        restore(dir,hypothesis,count,next)?;
        fs::File::open(&dest)?.sync_all()?;fs::File::open(dir)?.sync_all()?;
        if staged.is_some(){fs::remove_file(stage)?;fs::File::open(stage.parent().ok_or_else(invalid)?)?.sync_all()?;}
        Ok(())
    }
    #[cfg(unix)]
    pub fn publish_revision(dir:&std::path::Path,stage:&std::path::Path,x:&Reflection,old:Head)->std::io::Result<()>{
        use std::{fs,io::Write};
        let r=x.history.last().ok_or_else(invalid)?;
        if r.previous!=old||stage.parent()==Some(dir){return Err(invalid())}
        restore(dir,x.hypothesis,r.ordinal-1,old)?;
        let b=encode(x).ok_or_else(invalid)?;
        let mut f=fs::OpenOptions::new().write(true).create_new(true).open(stage)?;
        f.write_all(&b)?;f.sync_all()?;fs::File::open(stage.parent().ok_or_else(invalid)?)?.sync_all()?;
        recover_revision(dir,stage,x.hypothesis,r.ordinal,old,r.digest)
    }
    // NEMESIS-054: signed continuity receipts, bound to exact retained archive.
    #[cfg(unix)]
    pub type ContinuityReceipt=[u8;208];
    #[cfg(unix)]
    fn continuity_body(hypothesis:Head,count:usize,old:Head,next:Head,challenge:Head)->Option<[u8;144]>{
        if count==0||count>LIMIT||challenge==[0;32]{return None}
        let mut b=[0u8;144];b[..8].copy_from_slice(b"SOAREF54");b[8..40].copy_from_slice(&hypothesis);
        b[40..48].copy_from_slice(&(count as u64).to_be_bytes());b[48..80].copy_from_slice(&old);
        b[80..112].copy_from_slice(&next);b[112..144].copy_from_slice(&challenge);Some(b)
    }
    #[cfg(unix)]
    pub fn issue_continuity(dir:&std::path::Path,hypothesis:Head,count:usize,old:Head,next:Head,challenge:Head,key:&ed25519_dalek::SigningKey)->std::io::Result<ContinuityReceipt>{
        use ed25519_dalek::Signer;
        let b=continuity_body(hypothesis,count,old,next,challenge).ok_or_else(invalid)?;
        let x=restore(dir,hypothesis,count,next)?;
        if x.history().last().map(|r|r.previous)!=Some(old){return Err(invalid())}
        let mut out=[0u8;208];out[..144].copy_from_slice(&b);out[144..].copy_from_slice(&key.sign(&b).to_bytes());Ok(out)
    }
    #[cfg(unix)]
    pub fn verify_continuity(dir:&std::path::Path,hypothesis:Head,count:usize,old:Head,next:Head,challenge:Head,key:&ed25519_dalek::VerifyingKey,r:&ContinuityReceipt)->bool{
        let Some(b)=continuity_body(hypothesis,count,old,next,challenge)else{return false};
        if r[..144]!=b{return false}
        let sig=ed25519_dalek::Signature::from_bytes(&r[144..].try_into().unwrap());
        if key.verify_strict(&b,&sig).is_err(){return false}
        restore(dir,hypothesis,count,next).map_or(false,|x|x.history().last().map(|v|v.previous)==Some(old))
    }
    #[cfg(unix)]
    #[test]fn signed_reflective_continuity(){
        use std::fs;
        use ed25519_dalek::SigningKey;
        let dir=std::env::temp_dir().join(format!("soa-nemesis054-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let hypothesis=[1;32];let mut x=Reflection::new(hypothesis).unwrap();let old=x.head();
        x.admit(Evidence{hypothesis,record:[2;32],source:[3;32],mark:Mark::Support}).unwrap();
        let next=x.reflect(1).unwrap();retain(&dir,&x,old).unwrap();
        let k=SigningKey::from_bytes(&[7;32]);let wrong=SigningKey::from_bytes(&[8;32]);let c=[9;32];
        let r=issue_continuity(&dir,hypothesis,1,old,next,c,&k).unwrap();
        let check=|v:&ContinuityReceipt|verify_continuity(&dir,hypothesis,1,old,next,c,&k.verifying_key(),v);
        assert!(check(&r));
        for i in 0..r.len(){for bit in 0..8{let mut v=r;v[i]^=1<<bit;assert!(!check(&v));}}
        assert!(!verify_continuity(&dir,hypothesis,1,old,next,c,&wrong.verifying_key(),&r));
        assert!(!verify_continuity(&dir,hypothesis,1,old,next,[10;32],&k.verifying_key(),&r));
        assert!(issue_continuity(&dir,hypothesis,1,old,next,[0;32],&k).is_err());
        assert!(issue_continuity(&dir,hypothesis,1,[4;32],next,c,&k).is_err());
        fs::remove_file(dir.join("0001.dlw")).unwrap();assert!(!check(&r));
        fs::remove_dir_all(dir).unwrap();
    }
    // NEMESIS-055: persistent one-use challenge markers, trusted single writer.
    #[cfg(unix)]
    pub fn consume_continuity(registry:&std::path::Path,archive:&std::path::Path,hypothesis:Head,count:usize,old:Head,next:Head,challenge:Head,key:&ed25519_dalek::VerifyingKey,r:&ContinuityReceipt)->std::io::Result<()>{
        use std::{fs,io::{Read,Write}};
        if !verify_continuity(archive,hypothesis,count,old,next,challenge,key,r){return Err(invalid())}
        let mut seen=0;
        for entry in fs::read_dir(registry)?{
            let entry=entry?;if !entry.file_type()?.is_file(){return Err(invalid())}
            let name=entry.file_name();let name=name.to_str().ok_or_else(invalid)?;
            if name.len()!=68||!name.ends_with(".dlw")||!name.as_bytes()[..64].iter().all(|b|matches!(*b,b'0'..=b'9'|b'a'..=b'f')){return Err(invalid())}
            if entry.metadata()?.len()!=208{return Err(invalid())}
            seen+=1;if seen>=LIMIT{return Err(invalid())}
        }
        let name=challenge.iter().map(|b|format!("{:02x}",b)).collect::<Vec<_>>().join("");
        let path=registry.join(format!("{}.dlw",name));
        let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
        f.write_all(r)?;f.sync_all()?;fs::File::open(registry)?.sync_all()?;
        let mut raw=Vec::new();fs::File::open(&path)?.take(209).read_to_end(&mut raw)?;
        if raw.as_slice()!=r.as_slice(){return Err(invalid())}Ok(())
    }
    #[cfg(unix)]
    #[test]fn one_use_reflective_continuity(){
        use std::fs;
        use ed25519_dalek::SigningKey;
        let base=std::env::temp_dir().join(format!("soa-nemesis055-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let archive=base.join("archive");let registry=base.join("registry");fs::create_dir(&archive).unwrap();fs::create_dir(&registry).unwrap();
        let hypothesis=[1;32];let mut x=Reflection::new(hypothesis).unwrap();let old=x.head();
        x.admit(Evidence{hypothesis,record:[2;32],source:[3;32],mark:Mark::Support}).unwrap();
        let next=x.reflect(1).unwrap();retain(&archive,&x,old).unwrap();
        let k=SigningKey::from_bytes(&[7;32]);let key=k.verifying_key();let c=[9;32];
        let r=issue_continuity(&archive,hypothesis,1,old,next,c,&k).unwrap();
        let admit=|c:Head,r:&ContinuityReceipt|consume_continuity(&registry,&archive,hypothesis,1,old,next,c,&key,r);
        let mut bad=r;bad[207]^=1;assert!(admit(c,&bad).is_err());
        assert_eq!(fs::read_dir(&registry).unwrap().count(),0);
        assert!(admit(c,&r).is_ok());assert!(admit(c,&r).is_err());
        let path=registry.join(format!("{}.dlw","09".repeat(32)));
        assert_eq!(fs::read(&path).unwrap(),r.to_vec());
        assert!(admit([10;32],&r).is_err());
        let r2=issue_continuity(&archive,hypothesis,1,old,next,[10;32],&k).unwrap();
        assert!(admit([10;32],&r2).is_ok());
        assert_eq!(fs::read_dir(&registry).unwrap().count(),2);
        fs::write(&path,b"partial").unwrap();
        let r3=issue_continuity(&archive,hypothesis,1,old,next,[11;32],&k).unwrap();
        assert!(admit([11;32],&r3).is_err());assert_eq!(fs::read(&path).unwrap(),b"partial");
        fs::remove_dir_all(base).unwrap();
    }
    // NEMESIS-053: subprocess exits at simulated publication boundaries.
    #[cfg(unix)]
    #[test]fn reflective_hard_exit(){
        use std::{fs,io::Write,process::Command,path::PathBuf};
        fn fixture()->(Reflection,Head,Head){
            let mut x=Reflection::new([1;32]).unwrap();let root=x.head();
            x.admit(Evidence{hypothesis:[1;32],record:[2;32],source:[3;32],mark:Mark::Support}).unwrap();
            let next=x.reflect(1).unwrap();(x,root,next)
        }
        if let Ok(base)=std::env::var("SOA053_CHILD_DIR"){
            let base=PathBuf::from(base);let dir=base.join("archive");let stage=base.join("revision.stage");
            let at:usize=std::env::var("SOA053_CHILD_AT").unwrap().parse().unwrap();
            let (x,_,_)=fixture();let raw=encode(&x).unwrap();
            let stop=|n|{if at==n{std::process::exit(73)}};
            stop(0);
            let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&stage).unwrap();
            f.write_all(&raw[..100]).unwrap();f.sync_all().unwrap();stop(1);
            f.write_all(&raw[100..]).unwrap();f.sync_all().unwrap();fs::File::open(&base).unwrap().sync_all().unwrap();stop(2);
            let dest=dir.join("0001.dlw");fs::hard_link(&stage,&dest).unwrap();stop(3);
            fs::File::open(&dir).unwrap().sync_all().unwrap();stop(4);
            fs::remove_file(&stage).unwrap();stop(5);
            fs::File::open(&base).unwrap().sync_all().unwrap();stop(6);
            panic!("invalid exit boundary");
        }
        let base=std::env::temp_dir().join(format!("soa-nemesis053-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let (x,root,next)=fixture();
        for at in 0..7{
            let case=base.join(at.to_string());fs::create_dir(&case).unwrap();
            let dir=case.join("archive");fs::create_dir(&dir).unwrap();let stage=case.join("revision.stage");
            let status=Command::new(std::env::current_exe().unwrap()).args(["reflective_hard_exit","--nocapture"])
                .env("SOA053_CHILD_DIR",&case).env("SOA053_CHILD_AT",at.to_string()).status().unwrap();
            assert_eq!(status.code(),Some(73));
            let result=recover_revision(&dir,&stage,[1;32],1,root,next);
            if at<2{
                assert!(result.is_err());assert!(!dir.join("0001.dlw").exists());
                assert!(restore(&dir,[1;32],0,root).is_ok());
            }else{
                assert!(result.is_ok());assert!(!stage.exists());
                assert_eq!(restore(&dir,[1;32],1,next).unwrap().history(),x.history());
                assert_eq!(fs::read(dir.join("0001.dlw")).unwrap(),encode(&x).unwrap());
            }
        }
        fs::remove_dir_all(base).unwrap();
    }
    #[cfg(unix)]
    #[test]fn reflective_regeneration(){
        use std::fs;
        let base=std::env::temp_dir().join(format!("soa-nemesis052-{}",std::process::id()));fs::create_dir(&base).unwrap();
        let dir=base.join("archive");fs::create_dir(&dir).unwrap();let stage=base.join("revision.stage");
        let hypothesis=[1;32];let mut x=Reflection::new(hypothesis).unwrap();let root=x.head();
        let e=Evidence{hypothesis,record:[2;32],source:[3;32],mark:Mark::Support};
        x.admit(e).unwrap();let a=x.reflect(1).unwrap();publish_revision(&dir,&stage,&x,root).unwrap();
        assert!(!stage.exists());assert_eq!(restore(&dir,hypothesis,1,a).unwrap().history(),x.history());
        x.admit(Evidence{record:[4;32],mark:Mark::Contradict,..e}).unwrap();let b=x.reflect(2).unwrap();
        assert!(recover_revision(&dir,&stage,hypothesis,2,a,b).is_err());
        let raw=encode(&x).unwrap();fs::write(&stage,&raw[..100]).unwrap();
        assert!(recover_revision(&dir,&stage,hypothesis,2,a,b).is_err());assert!(!dir.join("0002.dlw").exists());
        fs::write(&stage,&raw).unwrap();recover_revision(&dir,&stage,hypothesis,2,a,b).unwrap();
        assert!(!stage.exists());assert_eq!(restore(&dir,hypothesis,2,b).unwrap().history(),x.history());
        assert!(recover_revision(&dir,&stage,hypothesis,2,a,b).is_ok());
        let mut bad=raw.clone();bad[144]^=1;fs::write(&stage,bad).unwrap();
        assert!(recover_revision(&dir,&stage,hypothesis,2,a,b).is_err());assert_eq!(fs::read(dir.join("0002.dlw")).unwrap(),raw);
        fs::write(&stage,&raw).unwrap();recover_revision(&dir,&stage,hypothesis,2,a,b).unwrap();assert!(!stage.exists());
        fs::remove_dir_all(base).unwrap();
    }
    #[cfg(unix)]
    #[test]fn persistent_reflection_readback(){
        use std::fs;
        let dir=std::env::temp_dir().join(format!("soa-nemesis051-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let hypothesis=[1;32];let mut x=Reflection::new(hypothesis).unwrap();let root=x.head();
        let e=Evidence{hypothesis,record:[2;32],source:[3;32],mark:Mark::Support};
        assert!(restore(&dir,hypothesis,0,root).unwrap().history().is_empty());
        x.admit(e).unwrap();let a=x.reflect(1).unwrap();retain(&dir,&x,root).unwrap();
        assert_eq!(restore(&dir,hypothesis,1,a).unwrap().history(),x.history());
        x.admit(Evidence{record:[4;32],mark:Mark::Contradict,..e}).unwrap();let b=x.reflect(2).unwrap();retain(&dir,&x,a).unwrap();
        assert_eq!(restore(&dir,hypothesis,2,b).unwrap().history(),x.history());
        assert!(restore(&dir,hypothesis,2,a).is_err());assert!(retain(&dir,&x,a).is_err());
        let p=dir.join("0002.dlw");let raw=fs::read(&p).unwrap();assert_eq!(raw.len(),274);
        for i in 0..raw.len(){for bit in 0..8{let mut v=raw.clone();v[i]^=1<<bit;fs::write(&p,v).unwrap();assert!(restore(&dir,hypothesis,2,b).is_err());}}
        fs::write(&p,&raw).unwrap();assert!(restore(&dir,hypothesis,2,b).is_ok());
        fs::remove_file(&p).unwrap();assert!(restore(&dir,hypothesis,2,b).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]fn reflection_preserves_ancestry(){
        let mut x=Reflection::new([1;32]).unwrap();let genesis=x.head();
        assert!(Reflection::new([0;32]).is_none());
        assert_eq!(x.reflect(1),Err(Denial::Unchanged));
        let e=Evidence{hypothesis:[1;32],record:[2;32],source:[3;32],mark:Mark::Support};
        x.admit(e).unwrap();assert_eq!(x.reflect(0),Err(Denial::Time));
        let a=x.reflect(1).unwrap();let prior=x.history()[0].clone();
        assert_eq!(prior.previous,genesis);assert_eq!(prior.verdict,Verdict::Supported);
        assert_eq!(x.reflect(2),Err(Denial::Unchanged));
        assert_eq!(x.admit(e),Err(Denial::Evidence));
        x.admit(Evidence{record:[4;32],mark:Mark::Contradict,..e}).unwrap();
        assert_eq!(x.reflect(1),Err(Denial::Time));
        assert_eq!(x.history().len(),1);assert_eq!(x.head(),a);
        let b=x.reflect(2).unwrap();assert_ne!(a,b);
        assert_eq!(x.history()[0],prior);assert_eq!(x.history()[1].previous,a);
        assert_eq!(x.history()[1].counts,[1,0,1]);assert_eq!(x.history()[1].verdict,Verdict::Conflicted);
        let mut y=Reflection::new([1;32]).unwrap();y.admit(e).unwrap();assert_eq!(y.reflect(1).unwrap(),a);
        y.admit(Evidence{record:[4;32],mark:Mark::Contradict,..e}).unwrap();assert_eq!(y.reflect(2).unwrap(),b);
    }
}


// PB-208: sampled exact Taylor-Green Navier-Stokes benchmark on a flat torus.
pub mod alphabet_torus {
    pub const SECTORS:usize=26;
    pub const LANES:usize=8;
    pub const CELLS:usize=208;
    pub const ROOT:u8=0;
    pub const GATES:[u8;9]=[1,2,3,4,5,6,7,8,9];
    pub fn label(i:usize)->Option<String>{
        if i>=CELLS{return None}
        let a=(b'A'+(i/LANES) as u8) as char;let b=a.to_ascii_lowercase();
        Some(format!("{a}{b}{b}{a}:{}",i%LANES+1))
    }
    pub fn sample(i:usize,t:f64,nu:f64)->Option<[f64;4]>{
        if i>=CELLS||!t.is_finite()||!nu.is_finite()||t<0.0||nu<0.0{return None}
        let x=std::f64::consts::TAU*(i/LANES) as f64/26.0;
        let y=std::f64::consts::TAU*(i%LANES) as f64/8.0;
        let a=(-2.0*nu*t).exp();
        Some([-x.cos()*y.sin()*a,x.sin()*y.cos()*a,
            -( (2.0*x).cos()+(2.0*y).cos())*a*a/4.0,
            2.0*x.cos()*y.cos()*a])
    }
    #[test]fn pb208_benchmark(){
        let mut labels=std::collections::BTreeSet::new();
        for i in 0..CELLS{assert!(labels.insert(label(i).unwrap()));}
        assert_eq!(label(0).unwrap(),"AaaA:1");assert_eq!(label(207).unwrap(),"ZzzZ:8");
        for tick in 0..=360{
            let t=tick as f64*0.01;
            let energy=(0..CELLS).map(|i|{let s=sample(i,t,0.05).unwrap();(s[0]*s[0]+s[1]*s[1])*0.5}).sum::<f64>()/CELLS as f64;
            assert!((energy-0.25*(-0.2*t).exp()).abs()<1e-12);
        }
        assert!(sample(208,0.0,0.05).is_none());assert!(sample(0,-1.0,0.05).is_none());
    }
}


// PB-208B: compact quantized vorticity register, separate from fluid precision.
pub mod alphabet_nibbles {
    use super::alphabet_torus::{CELLS,sample};
    pub const BYTES:usize=104;
    pub type Frame=[u8;BYTES];
    pub fn letter(i:usize)->Option<char>{
        if i>=CELLS{return None}
        let a=(b'A'+(i/8) as u8) as char;
        Some(if matches!(i%8,0|3|5|6){a}else{a.to_ascii_lowercase()})
    }
    pub fn get(frame:&Frame,i:usize)->Option<u8>{
        if i>=CELLS{return None}
        Some(if i%2==0{frame[i/2]>>4}else{frame[i/2]&15})
    }
    pub fn set(frame:&mut Frame,i:usize,v:u8)->bool{
        if i>=CELLS||v>15{return false}
        let b=&mut frame[i/2];*b=if i%2==0{(*b&15)|(v<<4)}else{(*b&240)|v};true
    }
    pub fn snapshot(t:f64,nu:f64)->Option<Frame>{
        let mut f=[0;BYTES];
        for i in 0..CELLS{let w=sample(i,t,nu)?[3];if !w.is_finite(){return None}
            let q=((w.clamp(-2.0,2.0)+2.0)*15.0/4.0).round() as u8;
            if !set(&mut f,i,q){return None}
        }Some(f)
    }
    #[test]fn nibble_roundtrip(){
        let mut f=[0xa5;BYTES];
        for i in 0..CELLS{for v in 0..16{
            let prior=f;assert!(set(&mut f,i,v));assert_eq!(get(&f,i),Some(v));
            assert_eq!(get(&f,i^1),get(&prior,i^1));
        }}
        assert_eq!((0..8).map(|i|letter(i).unwrap()).collect::<String>(),"AaaAaAAa");
        assert_eq!((200..208).map(|i|letter(i).unwrap()).collect::<String>(),"ZzzZzZZz");
        let prior=f;assert!(!set(&mut f,208,0));assert!(!set(&mut f,0,16));assert_eq!(prior,f);
        assert!(get(&f,208).is_none());assert!(letter(208).is_none());
        for tick in 0..=360{let f=snapshot(tick as f64*0.01,0.05).unwrap();
            for i in 0..CELLS{let w=sample(i,tick as f64*0.01,0.05).unwrap()[3];
                let q=get(&f,i).unwrap() as f64;assert!((w-(q*4.0/15.0-2.0)).abs()<=2.0/15.0+1e-12);
            }
        }
        assert!(snapshot(-1.0,0.05).is_none());
    }
}


// PB-208C: bounded append-only snapshots of the analytical nibble benchmark.
pub mod alphabet_memory {
    use super::alphabet_nibbles::{snapshot,Frame};
    use sha2::{Digest,Sha256};
    pub const LIMIT:usize=1311;
    pub const SIZE:usize=192;
    pub type Head=[u8;32];
    pub type Record=[u8;SIZE];
    pub fn genesis()->Head{Sha256::digest(b"SOAPB208C:ROOT0").into()}
    fn encode(ordinal:usize,tick:u64,prior:Head,frame:Frame)->Record{
        let mut b=[0u8;SIZE];
        b[..8].copy_from_slice(b"SOAPB20C");
        b[8..16].copy_from_slice(&(ordinal as u64).to_be_bytes());
        b[16..24].copy_from_slice(&tick.to_be_bytes());
        b[24..56].copy_from_slice(&prior);
        b[56..160].copy_from_slice(&frame);
        let digest:Head=Sha256::digest(&b[..160]).into();
        b[160..].copy_from_slice(&digest);b
    }
    pub struct Memory{records:Vec<Record>,head:Head}
    impl Memory{
        pub fn new()->Self{Self{records:Vec::new(),head:genesis()}}
        pub fn records(&self)->&[Record]{&self.records}
        pub fn head(&self)->Head{self.head}
        pub fn capture(&mut self,tick:u64)->Option<Head>{
            if self.records.len()>=LIMIT{return None}
            if self.records.last().map_or(false,|r|tick<=u64::from_be_bytes(r[16..24].try_into().unwrap())){return None}
            let frame=snapshot(tick as f64*0.01,0.05)?;
            let b=encode(self.records.len()+1,tick,self.head,frame);
            self.head=b[160..].try_into().unwrap();self.records.push(b);Some(self.head)
        }
    }
    pub fn verify(records:&[Record],count:usize,pin:Head)->bool{
        if records.len()!=count||count>LIMIT{return false}
        let mut m=Memory::new();
        for b in records{
            let tick=u64::from_be_bytes(b[16..24].try_into().unwrap());
            if m.capture(tick).is_none()||m.records().last()!=Some(b){return false}
        }
        m.head()==pin
    }
    #[test]fn pb208c_memory(){
        let mut m=Memory::new();
        assert!(verify(&[],0,genesis()));
        for tick in 0..LIMIT as u64{assert!(m.capture(tick).is_some());}
        assert_eq!(m.records().len(),LIMIT);
        assert!(verify(m.records(),LIMIT,m.head()));
        assert!(m.capture(LIMIT as u64).is_none());
        assert!(!verify(m.records(),LIMIT-1,m.head()));
        assert!(!verify(m.records(),LIMIT,genesis()));
        let mut x=Memory::new();x.capture(0).unwrap();let pin=x.head();
        assert!(x.capture(0).is_none());assert_eq!(x.head(),pin);
        for i in 0..SIZE{for bit in 0..8{let mut b=x.records()[0];b[i]^=1<<bit;assert!(!verify(&[b],1,pin));}}
        assert!(verify(x.records(),1,pin));
    }
}


// PB-208D: reversible differential observations of packed fluid snapshots.
pub mod alphabet_differential {
    use super::alphabet_nibbles::{Frame,BYTES,get};
    use super::alphabet_memory::{Record,Head,verify};
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct Delta {pub xor:Frame,pub changed:u16,pub flipped:u16,pub signed:[i8;208]}
    pub fn between(old:&Frame,new:&Frame)->Delta{
        let mut d=Delta{xor:[0;BYTES],changed:0,flipped:0,signed:[0;208]};
        for i in 0..BYTES{d.xor[i]=old[i]^new[i];d.flipped+=d.xor[i].count_ones() as u16;}
        for i in 0..208{d.signed[i]=get(new,i).unwrap() as i8-get(old,i).unwrap() as i8;
            if d.signed[i]!=0{d.changed+=1;}}
        d
    }
    pub fn apply(old:&Frame,xor:&Frame)->Frame{
        let mut out=[0;BYTES];for i in 0..BYTES{out[i]=old[i]^xor[i];}out
    }
    pub fn observe(records:&[Record],pin:Head)->Option<Vec<Delta>>{
        if !verify(records,records.len(),pin){return None}
        let mut out=Vec::new();
        for pair in records.windows(2){
            let old:Frame=pair[0][56..160].try_into().ok()?;
            let new:Frame=pair[1][56..160].try_into().ok()?;
            out.push(between(&old,&new));
        }Some(out)
    }
    #[test]fn pb208d_differential(){
        use crate::alphabet_nibbles::set;
        use crate::alphabet_memory::{Memory,genesis};
        for i in 0..208{for a in 0u8..16{for b in 0u8..16{
            let mut old=[0;BYTES];let mut new=old;set(&mut old,i,a);set(&mut new,i,b);
            let d=between(&old,&new);
            assert_eq!(apply(&old,&d.xor),new);
            assert_eq!(apply(&new,&d.xor),old);
            assert_eq!(d.changed,if a==b{0}else{1});
            assert_eq!(d.flipped,(a^b).count_ones() as u16);
            assert_eq!(d.signed[i],b as i8-a as i8);
        }}}
        assert!(observe(&[],genesis()).unwrap().is_empty());
        let mut m=Memory::new();m.capture(0).unwrap();
        assert!(observe(m.records(),m.head()).unwrap().is_empty());
        for t in 1..=360{m.capture(t).unwrap();}
        let ds=observe(m.records(),m.head()).unwrap();assert_eq!(ds.len(),360);
        for (pair,d) in m.records().windows(2).zip(ds.iter()){
            let old:Frame=pair[0][56..160].try_into().unwrap();
            let new:Frame=pair[1][56..160].try_into().unwrap();
            assert_eq!(apply(&old,&d.xor),new);
        }
        assert!(observe(m.records(),genesis()).is_none());
    }
}


// PB-208E: read-only periodic neighborhood excitation.
pub mod alphabet_excitation {
    use crate::alphabet_nibbles::Frame;
    use crate::alphabet_differential::between;
    pub const CELLS:usize=208;
    pub fn neighbors(i:usize)->Option<[usize;4]>{
        if i>=CELLS{return None}
        let a=i/8;let b=i%8;
        Some([((a+25)%26)*8+b,((a+1)%26)*8+b,a*8+(b+7)%8,a*8+(b+1)%8])
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Excitation{pub temporal:i8,pub surrounding:u8,pub laplacian:i16}
    pub fn observe(old:&Frame,new:&Frame)->[Excitation;CELLS]{
        let d=between(old,new);
        std::array::from_fn(|i|{
            let ns=neighbors(i).unwrap();let temporal=d.signed[i];
            let surrounding=ns.iter().map(|&j|d.signed[j].unsigned_abs()).sum();
            let laplacian=ns.iter().map(|&j|d.signed[j] as i16).sum::<i16>()-4*temporal as i16;
            Excitation{temporal,surrounding,laplacian}
        })
    }
    #[test]fn pb208e_excitation(){
        use crate::alphabet_nibbles::{set,snapshot,BYTES};
        assert!(neighbors(208).is_none());
        assert_eq!(neighbors(0),Some([200,8,7,1]));
        assert_eq!(neighbors(207),Some([199,7,206,200]));
        for i in 0..CELLS{
            let ns=neighbors(i).unwrap();
            assert_eq!(ns.iter().collect::<std::collections::BTreeSet<_>>().len(),4);
            for j in ns{assert!(neighbors(j).unwrap().contains(&i));}
            for v in 0u8..16{
                let old=[0;BYTES];let mut new=old;set(&mut new,i,v);
                let obs=observe(&old,&new);
                for j in 0..CELLS{
                    let adjacent=ns.contains(&j);
                    assert_eq!(obs[j].temporal,if j==i{v as i8}else{0});
                    assert_eq!(obs[j].surrounding,if adjacent{v}else{0});
                    assert_eq!(obs[j].laplacian,if j==i{-4*v as i16}else if adjacent{v as i16}else{0});
                }
                assert_eq!(obs.iter().map(|x|x.laplacian as i32).sum::<i32>(),0);
            }
        }
        for t in 1..=360{
            let a=snapshot((t-1) as f64*0.01,0.05).unwrap();
            let b=snapshot(t as f64*0.01,0.05).unwrap();
            let obs=observe(&a,&b);
            assert_eq!(obs.iter().map(|x|x.laplacian as i32).sum::<i32>(),0);
        }
    }
}


// PB-208F: conservative explicit scalar diffusion, separate from the fluid benchmark.
pub mod alphabet_propagation {
    use crate::alphabet_excitation::{neighbors,CELLS};
    pub type Field=[f64;CELLS];
    pub fn step(old:&Field,lambda:f64)->Option<Field>{
        if !lambda.is_finite()||!(0.0..=0.25).contains(&lambda)||old.iter().any(|&v|!v.is_finite()||v<0.0||v>15.0){return None}
        let next=std::array::from_fn(|i|{
            let ns=neighbors(i).unwrap();
            (1.0-4.0*lambda)*old[i]+lambda*ns.iter().map(|&j|old[j]).sum::<f64>()
        });
        Some(next)
    }
    pub fn quantize(field:&Field)->Option<crate::alphabet_nibbles::Frame>{
        let mut out=[0;crate::alphabet_nibbles::BYTES];
        for (i,&v) in field.iter().enumerate(){
            if !v.is_finite()||!(0.0..=15.0).contains(&v){return None}
            if !crate::alphabet_nibbles::set(&mut out,i,v.round() as u8){return None}
        }Some(out)
    }
    #[test]fn pb208f_conservative_propagation(){
        for i in 0..CELLS{for v in 0u8..16{for lambda in [0.0,0.125,0.25]{
            let mut old=[0.0;CELLS];old[i]=v as f64;
            let next=step(&old,lambda).unwrap();
            assert_eq!(next.iter().sum::<f64>(),v as f64);
            let ns=neighbors(i).unwrap();
            for j in 0..CELLS{
                let expected=if j==i{(1.0-4.0*lambda)*v as f64}else if ns.contains(&j){lambda*v as f64}else{0.0};
                assert_eq!(next[j],expected);
            }
        }}}
        let mut x=[0.0;CELLS];x[0]=15.0;
        for _ in 0..360{
            let prev=x.iter().copied().fold(0.0,f64::max);
            x=step(&x,0.125).unwrap();
            assert!((x.iter().sum::<f64>()-15.0).abs()<1e-10);
            assert!(x.iter().all(|v|*v>=0.0&&*v<=prev));
            assert!(quantize(&x).is_some());
        }
        assert_eq!(step(&[7.0;CELLS],0.125),Some([7.0;CELLS]));
        assert!(step(&x,-0.01).is_none());assert!(step(&x,0.251).is_none());assert!(step(&x,f64::NAN).is_none());
        assert!(step(&[f64::INFINITY;CELLS],0.125).is_none());assert!(step(&[-1.0;CELLS],0.125).is_none());
        assert!(step(&[16.0;CELLS],0.125).is_none());assert!(quantize(&[f64::NAN;CELLS]).is_none());
    }
}


// PB-208G: conservative quantization observation with signed residuals.
pub mod alphabet_remainder {
    use crate::alphabet_propagation::{Field,quantize};
    use crate::alphabet_nibbles::{Frame,get};
    pub const CELLS:usize=208;
    pub const PAYLOAD:usize=1768;
    #[derive(Clone,Debug,PartialEq)]
    pub struct Observation{pub nibbles:Frame,pub remainder:Field}
    pub fn observe(field:&Field)->Option<Observation>{
        let nibbles=quantize(field)?;
        let remainder=std::array::from_fn(|i|field[i]-get(&nibbles,i).unwrap() as f64);
        Some(Observation{nibbles,remainder})
    }
    pub fn reconstruct(obs:&Observation)->Option<Field>{
        let mut field=[0.0;CELLS];
        for i in 0..CELLS{
            let q=get(&obs.nibbles,i)? as f64;let r=obs.remainder[i];
            if !r.is_finite()||!(-0.5..=0.5).contains(&r){return None}
            let x=q+r;
            if !(0.0..=15.0).contains(&x)||x.round()!=q{return None}
            field[i]=x;
        }Some(field)
    }
    #[test]fn pb208g_remainder(){
        use crate::alphabet_propagation::step;
        for i in 0..CELLS{for k in 0..=120{
            let mut x=[0.0;CELLS];x[i]=k as f64/8.0;
            let o=observe(&x).unwrap();
            assert_eq!(reconstruct(&o),Some(x));
            assert!(o.remainder.iter().all(|r|r.abs()<=0.5));
            assert_eq!(get(&o.nibbles,i).unwrap() as f64,x[i].round());
        }}
        let mut x=[0.0;CELLS];x[0]=15.0;
        for _ in 0..=360{
            let o=observe(&x).unwrap();let y=reconstruct(&o).unwrap();
            assert!(x.iter().zip(y.iter()).all(|(a,b)|(a-b).abs()<=1e-12));
            let q=(0..CELLS).map(|i|get(&o.nibbles,i).unwrap() as f64).sum::<f64>();
            assert!((q+o.remainder.iter().sum::<f64>()-15.0).abs()<1e-10);
            x=step(&x,0.125).unwrap();
        }
        let mut o=observe(&[0.0;CELLS]).unwrap();
        o.remainder[0]=f64::NAN;assert!(reconstruct(&o).is_none());
        o.remainder[0]=-0.125;assert!(reconstruct(&o).is_none());
        o.remainder[0]=0.5;assert!(reconstruct(&o).is_none());
        o.remainder[0]=0.75;assert!(reconstruct(&o).is_none());
        assert!(observe(&[16.0;CELLS]).is_none());
    }
}


// PB-208H: recursive residual reintegration with a bounded temporal cycle.
pub mod alphabet_reintegration {
    use crate::alphabet_propagation::{Field,step};
    use crate::alphabet_remainder::{Observation,observe,reconstruct};
    pub const CLOCK:u16=360;
    pub struct Cycle {tick:u16,lambda:f64,state:Observation}
    impl Cycle{
        pub fn new(field:&Field,lambda:f64)->Option<Self>{
            if !lambda.is_finite()||!(0.0..=0.25).contains(&lambda){return None}
            Some(Self{tick:0,lambda,state:observe(field)?})
        }
        pub fn tick(&self)->u16{self.tick}
        pub fn state(&self)->&Observation{&self.state}
        pub fn field(&self)->Option<Field>{reconstruct(&self.state)}
        pub fn advance(&mut self)->Option<()>{
            if self.tick>=CLOCK{return None}
            let next=observe(&step(&self.field()?,self.lambda)?)?;
            self.state=next;self.tick+=1;Some(())
        }
    }
    #[test]fn pb208h_recursive_reintegration(){
        for origin in [0usize,7,8,103,207]{
            for lambda in [0.0,0.125,0.25]{
                let mut direct=[0.0;208];direct[origin]=15.0;
                let mut cycle=Cycle::new(&direct,lambda).unwrap();
                for t in 1..=CLOCK{
                    direct=step(&direct,lambda).unwrap();
                    cycle.advance().unwrap();
                    let actual=cycle.field().unwrap();
                    assert_eq!(cycle.tick(),t);
                    for i in 0..208{assert!((actual[i]-direct[i]).abs()<=1e-12);}
                    assert!((actual.iter().sum::<f64>()-15.0).abs()<1e-10);
                }
                let prior=cycle.state().clone();
                assert!(cycle.advance().is_none());
                assert_eq!(cycle.tick(),CLOCK);
                assert_eq!(cycle.state(),&prior);
            }
        }
        assert!(Cycle::new(&[0.0;208],-0.1).is_none());
        assert!(Cycle::new(&[0.0;208],0.251).is_none());
        assert!(Cycle::new(&[0.0;208],f64::NAN).is_none());
        assert!(Cycle::new(&[16.0;208],0.125).is_none());
        assert!(Cycle::new(&[f64::INFINITY;208],0.125).is_none());
    }
}


 // ELEMENTA-001: constitutional elemental addressing, not a nuclear simulation.
 pub mod elementa {
    pub const ROOT:u8=0;
    pub const SYMBOLS:[&str;118]=["H","He","Li","Be","B","C","N","O","F","Ne","Na","Mg","Al","Si","P","S","Cl","Ar","K","Ca","Sc","Ti","V","Cr","Mn","Fe","Co","Ni","Cu","Zn","Ga","Ge","As","Se","Br","Kr","Rb","Sr","Y","Zr","Nb","Mo","Tc","Ru","Rh","Pd","Ag","Cd","In","Sn","Sb","Te","I","Xe","Cs","Ba","La","Ce","Pr","Nd","Pm","Sm","Eu","Gd","Tb","Dy","Ho","Er","Tm","Yb","Lu","Hf","Ta","W","Re","Os","Ir","Pt","Au","Hg","Tl","Pb","Bi","Po","At","Rn","Fr","Ra","Ac","Th","Pa","U","Np","Pu","Am","Cm","Bk","Cf","Es","Fm","Md","No","Lr","Rf","Db","Sg","Bh","Hs","Mt","Ds","Rg","Cn","Nh","Fl","Mc","Lv","Ts","Og"];
    pub const PHASES:usize=3;
    pub const PORTS:usize=12;
    pub const CAPACITY:usize=118*PHASES*PORTS;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Address {pub atomic:u8,pub phase:u8,pub port:u8}
    pub fn symbol(z:u8)->Option<&'static str>{SYMBOLS.get(z.checked_sub(1)? as usize).copied()}
    pub fn encode(a:Address)->Option<usize>{
        symbol(a.atomic)?;
        if a.phase>=3||a.port>=12{return None}
        Some((a.atomic as usize-1)*36+a.phase as usize*12+a.port as usize)
    }
    pub fn decode(i:usize)->Option<Address>{
        if i>=CAPACITY{return None}
        Some(Address{atomic:(i/36+1) as u8,phase:((i%36)/12) as u8,port:(i%12) as u8})
    }
    pub fn signed_square(x:i16,y:i16,z:i16)->[i64;3]{
        [x,y,z].map(|v|{let n=v as i64;n*n*n.signum()})
    }
    #[test]fn elementa_addressing(){
        assert_eq!(symbol(1),Some("H"));assert_eq!(symbol(82),Some("Pb"));assert_eq!(symbol(118),Some("Og"));
        assert_eq!(SYMBOLS.iter().collect::<std::collections::BTreeSet<_>>().len(),118);
        for i in 0..CAPACITY{let a=decode(i).unwrap();assert_eq!(encode(a),Some(i));assert!(symbol(a.atomic).is_some());}
        assert!(symbol(0).is_none());assert!(symbol(119).is_none());assert!(decode(CAPACITY).is_none());
        assert!(encode(Address{atomic:1,phase:3,port:0}).is_none());assert!(encode(Address{atomic:1,phase:0,port:12}).is_none());
        assert_eq!(signed_square(-2,0,3),[-4,0,9]);
        assert_eq!(signed_square(i16::MIN,0,i16::MAX),[-1073741824,0,1073676289]);
    }
}


// ELEMENTA-003: symbolic spectral addressing; no physical wavelength or QCD simulation.
pub mod elementa_spectrum {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Domain {Root,Visible,Gate,Ultraviolet,Infrared,Shared,Qcd}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Color {Red,Green,Blue}
    pub fn domain(n:u16)->Option<Domain>{
        Some(match n{0=>Domain::Root,1..=118=>Domain::Visible,119|239=>Domain::Gate,
            120..=238=>Domain::Ultraviolet,240..=357=>Domain::Infrared,358=>Domain::Shared,
            359..=366=>Domain::Qcd,_=>return None})
    }
    pub fn color(z:u8)->Option<Color>{
        if z==0||z>118{return None}
        if z==1{return Some(Color::Red)}
        if z==8{return Some(Color::Green)}
        if z==7{return Some(Color::Blue)}
        let rank=(2..z).filter(|&n|n!=7&&n!=8).count();
        Some(if rank<39{Color::Red}else if rank<78{Color::Green}else{Color::Blue})
    }
    #[test]fn spectrum_inventory(){
        use Domain::*;
        let mut counts=[0usize;7];
        for n in 0..=366{let d=domain(n).unwrap();counts[match d{Root=>0,Visible=>1,Gate=>2,Ultraviolet=>3,Infrared=>4,Shared=>5,Qcd=>6}]+=1;}
        assert_eq!(counts,[1,118,2,119,118,1,8]);assert!(domain(367).is_none());
        let mut rgb=[0usize;3];
        for z in 1..=118{rgb[match color(z).unwrap(){Color::Red=>0,Color::Green=>1,Color::Blue=>2}]+=1;}
        assert_eq!(rgb,[40,40,38]);
        assert_eq!(color(1),Some(Color::Red));assert_eq!(color(8),Some(Color::Green));assert_eq!(color(7),Some(Color::Blue));
        assert!(color(0).is_none());assert!(color(119).is_none());
    }
}


// ELEMENTA-004: packed spectral registers with immutable root.
pub mod elementa_nibbles {
    pub const CELLS:usize=366;
    pub const BYTES:usize=183;
    pub type Frame=[u8;BYTES];
    pub fn get(f:&Frame,n:u16)->Option<u8>{
        if !(1..=366).contains(&n){return None}
        let i=n as usize-1;
        Some(if i%2==0{f[i/2]>>4}else{f[i/2]&15})
    }
    pub fn set(f:&mut Frame,n:u16,v:u8)->bool{
        if !(1..=366).contains(&n)||v>15{return false}
        let i=n as usize-1;
        f[i/2]=if i%2==0{(f[i/2]&15)|(v<<4)}else{(f[i/2]&240)|v};
        true
    }
    #[test]fn elementa004_packed(){
        for n in 1u16..=366{for v in 0u8..16{
            let mut f=[0xA5;BYTES];let before=f;
            assert!(set(&mut f,n,v));
            assert_eq!(get(&f,n),Some(v));
            for j in 1u16..=366{if j!=n{assert_eq!(get(&f,j),get(&before,j));}}
        }}
        let mut f=[0;BYTES];let before=f;
        assert!(!set(&mut f,0,1));assert!(!set(&mut f,367,1));assert!(!set(&mut f,358,16));
        assert_eq!(f,before);assert_eq!(get(&f,0),None);assert_eq!(get(&f,367),None);
        assert!(set(&mut f,1,10));assert!(set(&mut f,2,5));assert_eq!(f[0],0xA5);
        assert!(set(&mut f,366,15));assert_eq!(f[182],15);
    }
}


// ELEMENTA-005: visible brace, infrared box, ultraviolet toroid.
pub mod elementa_nested {
    pub const CELLS:usize=366*3*12;
    pub const BYTES:usize=CELLS/2;
    pub type Frame=[u8;BYTES];
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Layer{Root,Brace,Box,Toroid,Gate,Shared,Qcd}
    pub fn layer(n:u16)->Option<Layer>{
        use Layer::*;
        Some(match n{0=>Root,1..=118=>Brace,119|239=>Gate,120..=238=>Toroid,240..=357=>Box,358=>Shared,359..=366=>Qcd,_=>return None})
    }
    pub fn index(n:u16,phase:u8,port:u8)->Option<usize>{
        if !(1..=366).contains(&n)||phase>=3||port>=12{return None}
        Some((n as usize-1)*36+phase as usize*12+port as usize)
    }
    pub fn decode(i:usize)->Option<(u16,u8,u8)>{
        if i>=CELLS{return None}
        Some(((i/36+1) as u16,((i%36)/12) as u8,(i%12) as u8))
    }
    pub fn get(f:&Frame,n:u16,p:u8,k:u8)->Option<u8>{
        let i=index(n,p,k)?;
        Some(if i%2==0{f[i/2]>>4}else{f[i/2]&15})
    }
    pub fn set(f:&mut Frame,n:u16,p:u8,k:u8,v:u8)->bool{
        let Some(i)=index(n,p,k)else{return false};
        if v>15{return false}
        f[i/2]=if i%2==0{(f[i/2]&15)|(v<<4)}else{(f[i/2]&240)|v};true
    }
    #[test]fn elementa005_nested(){
        let mut f=[0xA5;BYTES];
        for i in 0..CELLS{
            let (n,p,k)=decode(i).unwrap();
            assert_eq!(index(n,p,k),Some(i));
            let (nn,pp,kk)=decode(i^1).unwrap();
            let sibling=get(&f,nn,pp,kk);
            for v in 0u8..16{
                assert!(set(&mut f,n,p,k,v));
                assert_eq!(get(&f,n,p,k),Some(v));
                assert_eq!(get(&f,nn,pp,kk),sibling);
            }
        }
        assert_eq!(layer(1),Some(Layer::Brace));assert_eq!(layer(240),Some(Layer::Box));
        assert_eq!(layer(120),Some(Layer::Toroid));assert_eq!(layer(358),Some(Layer::Shared));
        assert_eq!(layer(0),Some(Layer::Root));assert_eq!(layer(366),Some(Layer::Qcd));
        let before=f;
        assert!(!set(&mut f,0,0,0,1));assert!(!set(&mut f,367,0,0,1));
        assert!(!set(&mut f,1,3,0,1));assert!(!set(&mut f,1,0,12,1));assert!(!set(&mut f,1,0,0,16));
        assert_eq!(f,before);assert!(decode(CELLS).is_none());
    }
}


// ELEMENTA-006: read-only cross-layer correspondence, not physical spectral conversion.
pub mod elementa_coupling {
    use crate::elementa_nested::{Frame,get};
    pub fn triplet(z:u16)->Option<[u16;3]>{
        if !(1..=118).contains(&z){return None}
        Some([z,z+239,z+119])
    }
    pub fn identity(n:u16)->Option<u16>{
        match n{1..=118=>Some(n),240..=357=>Some(n-239),120..=237=>Some(n-119),_=>None}
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Coupling{pub visible:u8,pub infrared:u8,pub ultraviolet:u8,pub ir_delta:i8,pub uv_delta:i8}
    pub fn observe(f:&Frame,z:u16,p:u8,k:u8)->Option<Coupling>{
        let [a,b,c]=triplet(z)?;
        let visible=get(f,a,p,k)?;let infrared=get(f,b,p,k)?;let ultraviolet=get(f,c,p,k)?;
        Some(Coupling{visible,infrared,ultraviolet,ir_delta:infrared as i8-visible as i8,uv_delta:ultraviolet as i8-visible as i8})
    }
    #[test]fn elementa006_coupling(){
        use crate::elementa_nested::{set,BYTES};
        let mut f=[0;BYTES];
        for z in 1u16..=118{
            let t=triplet(z).unwrap();
            for n in t{assert_eq!(identity(n),Some(z));}
            for p in 0u8..3{for k in 0u8..12{for v in 0u8..16{
                assert!(set(&mut f,t[0],p,k,v));
                assert!(set(&mut f,t[1],p,k,15-v));
                assert!(set(&mut f,t[2],p,k,v^8));
                let o=observe(&f,z,p,k).unwrap();
                assert_eq!([o.visible,o.infrared,o.ultraviolet],[v,15-v,v^8]);
                assert_eq!(o.ir_delta,15-2*v as i8);
                assert_eq!(o.uv_delta,(v^8) as i8-v as i8);
            }}}
        }
        for n in [0,119,238,239,358,359,366,367]{assert!(identity(n).is_none());}
        assert!(triplet(0).is_none());assert!(triplet(119).is_none());
        assert!(observe(&f,1,3,0).is_none());assert!(observe(&f,1,0,12).is_none());
        let before=f;assert!(observe(&f,118,2,11).is_some());assert_eq!(f,before);
    }
}


// ELEMENTA-007: deterministic bounded integer homeostasis, not physical energy transfer.
pub mod elementa_homeostasis {
    use crate::elementa_nested::{Frame,get,set};
    use crate::elementa_coupling::triplet;
    pub fn balance(mut a:[u8;3])->Option<[u8;3]>{
        if a.iter().any(|&v|v>15){return None}
        let mut hi=0;let mut lo=0;
        for i in 1..3{if a[i]>a[hi]{hi=i} if a[i]<a[lo]{lo=i}}
        if a[hi]-a[lo]>1{a[hi]-=1;a[lo]+=1;}
        Some(a)
    }
    pub fn advance(f:&mut Frame,z:u16,p:u8,k:u8)->Option<[u8;3]>{
        let [a,b,c]=triplet(z)?;
        let old=[get(f,a,p,k)?,get(f,b,p,k)?,get(f,c,p,k)?];
        let next=balance(old)?;
        // All three addresses and values have been validated before mutation.
        set(f,a,p,k,next[0]);set(f,b,p,k,next[1]);set(f,c,p,k,next[2]);
        Some(next)
    }
    #[test]fn elementa007_homeostasis(){
        use crate::elementa_nested::{BYTES,CELLS,decode,index};
        for a in 0u8..16{for b in 0u8..16{for c in 0u8..16{
            let initial=[a,b,c];let mut x=initial;
            for _ in 0..16{
                let y=balance(x).unwrap();
                assert_eq!(y.iter().map(|&v|v as u16).sum::<u16>(),initial.iter().map(|&v|v as u16).sum::<u16>());
                assert!(y.iter().all(|&v|v<=15));
                let e=|q:[u8;3]|q.iter().map(|&v|(v as u32).pow(2)).sum::<u32>();
                let gap=x.iter().max().unwrap()-x.iter().min().unwrap();
                assert!(if gap>1{e(y)<e(x)}else{y==x});
                assert_eq!(balance(x),Some(y));
                x=y;
            }
            assert!(x.iter().max().unwrap()-x.iter().min().unwrap()<=1);
        }}}
        for z in 1u16..=118{for p in 0u8..3{for k in 0u8..12{
            let mut f=[0xA5;BYTES];let t=triplet(z).unwrap();
            for (n,v) in t.into_iter().zip([15,6,0]){assert!(set(&mut f,n,p,k,v));}
            let before=f;
            assert_eq!(advance(&mut f,z,p,k),Some([14,6,1]));
            for j in 0..CELLS{
                let (n,pp,kk)=decode(j).unwrap();
                if !t.contains(&n)||pp!=p||kk!=k{
                    assert_eq!(get(&f,n,pp,kk),get(&before,n,pp,kk));
                }
            }
            assert_eq!(get(&f,t[0],p,k),Some(14));
            assert_eq!(get(&f,t[1],p,k),Some(6));
            assert_eq!(get(&f,t[2],p,k),Some(1));
            assert!(index(t[0],p,k).is_some());
        }}}
        let mut f=[0;BYTES];let before=f;
        assert!(advance(&mut f,0,0,0).is_none());assert!(advance(&mut f,119,0,0).is_none());
        assert!(advance(&mut f,1,3,0).is_none());assert!(advance(&mut f,1,0,12).is_none());
        assert_eq!(f,before);assert!(balance([16,0,0]).is_none());
    }
}


// ELEMENTA-008: symbolic octagonal regulatory receipt, not physical QCD.
pub mod elementa_octagon {
    use crate::elementa_homeostasis::balance;
    pub const ADDRESSES:[u16;8]=[359,360,361,362,363,364,365,366];
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Receipt{pub before:[u8;3],pub after:[u8;3],pub channels:[u8;8]}
    pub fn observe(before:[u8;3])->Option<Receipt>{
        let after=balance(before)?;
        let gap=|a:[u8;3]|*a.iter().max().unwrap()-*a.iter().min().unwrap();
        let total=before.iter().sum::<u8>();
        let source=(0..3).find(|&i|before[i]>after[i]).map_or(0,|i|i as u8+1);
        let sink=(0..3).find(|&i|before[i]<after[i]).map_or(0,|i|i as u8+1);
        let channels=[gap(before),gap(after),source,sink,total>>4,total&15,
            u8::from(before!=after),u8::from(after.iter().sum::<u8>()==total)];
        Some(Receipt{before,after,channels})
    }
    pub fn verify(r:&Receipt)->bool{observe(r.before).as_ref()==Some(r)}
    #[test]fn elementa008_octagon(){
        for a in 0u8..16{for b in 0u8..16{for c in 0u8..16{
            let r=observe([a,b,c]).unwrap();
            assert!(verify(&r));
            assert!(r.channels.iter().all(|&v|v<=15));
            assert_eq!(r.channels[4]*16+r.channels[5],a+b+c);
            assert_eq!(r.channels[7],1);
            assert_eq!(r.channels[6],u8::from(r.before!=r.after));
            for i in 0..8{for bit in 0..4{
                let mut altered=r;altered.channels[i]^=1<<bit;
                assert!(!verify(&altered));
            }}
        }}}
        assert!(observe([16,0,0]).is_none());
        assert_eq!(observe([15,6,0]).unwrap().channels,[15,13,1,3,1,5,1,1]);
        assert_eq!(observe([7,7,7]).unwrap().channels,[0,0,0,0,1,5,0,1]);
    }
}


// EXTERNAL-001: native, offline reference registry and bounded evidence review.
// No imported scripts, network calls, model calls, or execution permissions.
pub mod external_knowledge {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Source {pub name:&'static str,pub readme_blob:&'static str,pub purpose:&'static str}
    pub const SOURCES:[Source;5]=[
        Source{name:"skills",readme_blob:"4171c2c9eba15bf2bdefb496d941ba359368438b",purpose:"capability descriptors"},
        Source{name:"claude-cookbooks",readme_blob:"9db54e5c33568f3102cd5fec682314489bcfc9fd",purpose:"structured tools and evaluations"},
        Source{name:"claude-quickstarts",readme_blob:"1dd7c26785152cb8098b08ad9fce2426ee84350b",purpose:"staged test-based review"},
        Source{name:"courses",readme_blob:"4e87988fa1e31c72de0e139d032107c9861901b0",purpose:"learning and prompt evaluation"},
        Source{name:"claude-code",readme_blob:"70754c523454ad5fd94e5ef910cc347cf69e6f6b",purpose:"development workflow reference"},
    ];
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Stage{Discover,Prove,Correct,Review,Qualified}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Evidence{Discovery,FailingTest,PassingTest,IndependentReview}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Review{source:usize,stage:Stage}
    impl Review{
        pub fn new(source:usize)->Option<Self>{SOURCES.get(source)?;Some(Self{source,stage:Stage::Discover})}
        pub fn source(&self)->&'static Source{&SOURCES[self.source]}
        pub fn stage(&self)->Stage{self.stage}
        // This is a typed workflow record, not proof that a supplied evidence label is true.
        pub fn record(&mut self,e:Evidence)->bool{
            use Stage::*;use Evidence::*;
            let next=match (self.stage,e){
                (Discover,Discovery)=>Prove,(Prove,FailingTest)=>Correct,
                (Correct,PassingTest)=>Review,(Review,IndependentReview)=>Qualified,
                _=>return false
            };self.stage=next;true
        }
        pub fn external_execution_allowed(&self)->bool{false}
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Budget{remaining:u32}
    impl Budget{
        pub fn new(limit:u32)->Self{Self{remaining:limit}}
        pub fn remaining(&self)->u32{self.remaining}
        pub fn charge(&mut self,cost:u32)->bool{
            if cost==0{return false}
            let Some(left)=self.remaining.checked_sub(cost)else{return false};
            self.remaining=left;true
        }
    }
    #[test]fn external001(){
        use Stage::*;use Evidence::*;
        for i in 0..5{
            let mut r=crate::external_knowledge::Review::new(i).unwrap();
            for (stage,expected,next) in [(Discover,Discovery,Prove),(Prove,FailingTest,Correct),(Correct,PassingTest,Review),(Review,IndependentReview,Qualified)]{
                assert_eq!(r.stage(),stage);
                for e in [Discovery,FailingTest,PassingTest,IndependentReview]{
                    if e!=expected{let prior=r;assert!(!r.record(e));assert_eq!(r,prior);}
                }
                assert!(r.record(expected));assert_eq!(r.stage(),next);
                assert!(!r.external_execution_allowed());
            }
            assert_eq!(r.source(),&SOURCES[i]);assert!(!r.record(Discovery));
        }
        assert!(crate::external_knowledge::Review::new(5).is_none());
        for limit in 0..=32{for cost in 0..=33{
            let mut b=Budget::new(limit);
            assert_eq!(b.charge(cost),cost>0&&cost<=limit);
            assert_eq!(b.remaining(),if cost>0&&cost<=limit{limit-cost}else{limit});
        }}
    }
}


// EXTERNAL-002: native skill descriptors and independent packed skill-state frame.
pub mod external_skill_factory {
    pub const CELLS:usize=9*3*12;
    pub const BYTES:usize=CELLS/2;
    pub type Frame=[u8;BYTES];
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Layer{Visible,Infrared,Ultraviolet}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Skill{pub id:u8,pub name:&'static str,pub layer:Layer,pub version:u16,pub input:&'static str,pub output:&'static str,pub ceiling:u32}
    use Layer::*;
    pub const SKILLS:[Skill;9]=[
        Skill{id:1,name:"observe",layer:Visible,version:1,input:"bounded bytes",output:"inventory",ceiling:32},
        Skill{id:2,name:"classify",layer:Visible,version:1,input:"inventory",output:"category",ceiling:32},
        Skill{id:3,name:"calculate",layer:Visible,version:1,input:"bounded integers",output:"checked integer",ceiling:32},
        Skill{id:4,name:"retrieve",layer:Infrared,version:1,input:"record identity",output:"record or absence",ceiling:32},
        Skill{id:5,name:"compare",layer:Infrared,version:1,input:"two observations",output:"difference",ceiling:32},
        Skill{id:6,name:"validate",layer:Infrared,version:1,input:"contract and candidate",output:"validation result",ceiling:32},
        Skill{id:7,name:"construct",layer:Ultraviolet,version:1,input:"qualified specification",output:"candidate artifact",ceiling:32},
        Skill{id:8,name:"reflect",layer:Ultraviolet,version:1,input:"result and evidence",output:"assessment",ceiling:32},
        Skill{id:9,name:"catalog",layer:Ultraviolet,version:1,input:"qualified receipt",output:"record candidate",ceiling:32},
    ];
    pub fn skill(id:u8)->Option<&'static Skill>{SKILLS.get(id.checked_sub(1)? as usize)}
    pub fn index(id:u8,p:u8,k:u8)->Option<usize>{skill(id)?;if p>=3||k>=12{return None}Some((id as usize-1)*36+p as usize*12+k as usize)}
    pub fn decode(i:usize)->Option<(u8,u8,u8)>{if i>=CELLS{return None}Some(((i/36+1) as u8,((i%36)/12) as u8,(i%12) as u8))}
    pub fn get(f:&Frame,id:u8,p:u8,k:u8)->Option<u8>{let i=index(id,p,k)?;Some(if i%2==0{f[i/2]>>4}else{f[i/2]&15})}
    pub fn set(f:&mut Frame,id:u8,p:u8,k:u8,v:u8)->bool{let Some(i)=index(id,p,k)else{return false};if v>15{return false}f[i/2]=if i%2==0{(f[i/2]&15)|(v<<4)}else{(f[i/2]&240)|v};true}
    // Descriptors and state do not grant authority to execute tools.
    pub fn external_execution_allowed(_:u8)->bool{false}
    #[test]fn external002_factory(){
        for id in 1u8..=9{let s=skill(id).unwrap();assert_eq!(s.id,id);assert_eq!(s.layer,[Visible,Infrared,Ultraviolet][(id as usize-1)/3]);assert!(!external_execution_allowed(id));}
        for i in 0..CELLS{let (id,p,k)=decode(i).unwrap();assert_eq!(index(id,p,k),Some(i));
            for v in 0u8..16{let mut f=[0xA5;BYTES];let before=f;assert!(set(&mut f,id,p,k,v));assert_eq!(get(&f,id,p,k),Some(v));
                for j in 0..CELLS{if j!=i{let (a,b,c)=decode(j).unwrap();assert_eq!(get(&f,a,b,c),get(&before,a,b,c));}}
            }
        }
        let mut f=[0;BYTES];let before=f;
        for (id,p,k,v) in [(0,0,0,1),(10,0,0,1),(1,3,0,1),(1,0,12,1),(1,0,0,16)]{assert!(!set(&mut f,id,p,k,v));assert_eq!(f,before);}
        assert!(decode(CELLS).is_none());assert!(skill(255).is_none());
    }
}


// EXTERNAL-003: pure native visible-layer operations and reproducible receipts.
pub mod external_visible {
    use crate::external_knowledge::Budget;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Input {Observe{bytes:[u8;32],len:u8},Classify(u16),Calculate(i32,i32)}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Output {Inventory{count:u8,sum:u16},Category(u8),Integer(i32)}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Receipt{pub input:Input,pub output:Output,pub cost:u32}
    pub fn evaluate(input:Input)->Option<Receipt>{
        let (output,cost)=match input{
            Input::Observe{bytes,len}=>{
                if len==0||len>32{return None}
                if bytes[len as usize..].iter().any(|&v|v!=0){return None}
                (Output::Inventory{count:len,sum:bytes[..len as usize].iter().map(|&v|v as u16).sum()},len as u32)
            },
            Input::Classify(n)=>{
                let category=match n{0=>0,1..=118=>1,119|239=>2,120..=238=>3,240..=357=>4,358=>5,359..=366=>6,_=>return None};
                (Output::Category(category),1)
            },
            Input::Calculate(a,b)=>(Output::Integer(a.checked_add(b)?),1)
        };Some(Receipt{input,output,cost})
    }
    pub fn execute(input:Input,budget:&mut Budget)->Option<Receipt>{
        let r=evaluate(input)?;
        if !budget.charge(r.cost){return None}Some(r)
    }
    pub fn verify(r:&Receipt)->bool{evaluate(r.input).as_ref()==Some(r)}
    #[test]fn external003_visible(){
        for len in 1u8..=32{for v in 0u8..=255{
            let mut bytes=[0;32];bytes[..len as usize].fill(v);
            let input=Input::Observe{bytes,len};let mut budget=Budget::new(32);
            let r=execute(input,&mut budget).unwrap();
            assert_eq!(r.output,Output::Inventory{count:len,sum:len as u16*v as u16});
            assert_eq!(budget.remaining(),32-len as u32);assert!(verify(&r));
            let mut altered=r;altered.cost+=1;assert!(!verify(&altered));
        }}
        for n in 0u16..=366{
            let mut b=Budget::new(1);let r=execute(Input::Classify(n),&mut b).unwrap();
            use crate::elementa_spectrum::Domain;
            let expected=match crate::elementa_spectrum::domain(n).unwrap(){Domain::Root=>0,Domain::Visible=>1,Domain::Gate=>2,Domain::Ultraviolet=>3,Domain::Infrared=>4,Domain::Shared=>5,Domain::Qcd=>6};
            assert_eq!(r.output,Output::Category(expected));assert!(verify(&r));assert_eq!(b.remaining(),0);
        }
        for a in -128i32..=127{for b in -128i32..=127{
            let mut budget=Budget::new(1);let r=execute(Input::Calculate(a,b),&mut budget).unwrap();
            assert_eq!(r.output,Output::Integer(a+b));assert!(verify(&r));assert_eq!(budget.remaining(),0);
        }}
        let mut b=Budget::new(32);
        for input in [Input::Observe{bytes:[0;32],len:0},Input::Observe{bytes:[0;32],len:33},Input::Observe{bytes:[1;32],len:1},Input::Classify(367),Input::Calculate(i32::MAX,1),Input::Calculate(i32::MIN,-1)]{
            assert!(execute(input,&mut b).is_none());assert_eq!(b.remaining(),32);
        }
        let mut b=Budget::new(0);assert!(execute(Input::Calculate(1,2),&mut b).is_none());assert_eq!(b.remaining(),0);
    }
}


// EXTERNAL-004: bounded in-memory receipt retention and read-only infrared operations.
pub mod external_infrared {
    use crate::external_visible::{Receipt,Output,verify};
    use crate::external_knowledge::Budget;
    pub const CAPACITY:usize=1311;
    #[derive(Default)]
    pub struct Archive { records:Vec<Receipt> }
    impl Archive {
        pub fn new()->Self{Self::default()}
        pub fn len(&self)->usize{self.records.len()}
        pub fn append(&mut self,r:Receipt)->Option<usize>{
            if self.records.len()>=CAPACITY||!verify(&r){return None}
            let id=self.records.len();self.records.push(r);Some(id)
        }
        pub fn retrieve(&self,id:usize,b:&mut Budget)->Option<Receipt>{
            let r=*self.records.get(id)?;
            if !verify(&r)||!b.charge(1){return None}Some(r)
        }
    }
    pub fn compare(a:&Receipt,b:&Receipt,budget:&mut Budget)->Option<i64>{
        if !verify(a)||!verify(b){return None}
        let delta=match (a.output,b.output){
            (Output::Integer(x),Output::Integer(y))=>y as i64-x as i64,
            (Output::Inventory{sum:x,..},Output::Inventory{sum:y,..})=>y as i64-x as i64,
            _=>return None
        };
        if !budget.charge(1){return None}Some(delta)
    }
    pub fn validate(r:&Receipt,budget:&mut Budget)->Option<bool>{
        if !budget.charge(1){return None}Some(verify(r))
    }
    #[test]fn external004_infrared(){
        use crate::external_visible::{Input,evaluate};
        let r=evaluate(Input::Calculate(1,2)).unwrap();
        let mut a=Archive::new();let mut b=Budget::new(CAPACITY as u32);
        for i in 0..CAPACITY{assert_eq!(a.append(r),Some(i));}
        assert!(a.append(r).is_none());assert_eq!(a.len(),CAPACITY);
        for i in 0..CAPACITY{assert_eq!(a.retrieve(i,&mut b),Some(r));}
        assert_eq!(b.remaining(),0);assert!(a.retrieve(0,&mut b).is_none());
        let mut b=Budget::new(1);assert!(a.retrieve(CAPACITY,&mut b).is_none());assert_eq!(b.remaining(),1);
        let mut bad=r;bad.cost+=1;let mut empty=Archive::new();assert!(empty.append(bad).is_none());assert_eq!(empty.len(),0);
        assert_eq!(validate(&bad,&mut b),Some(false));assert_eq!(validate(&r,&mut b),None);
        let mut b=Budget::new(1);assert_eq!(validate(&r,&mut b),Some(true));
        for x in -128i32..=127{for y in -128i32..=127{
            let p=evaluate(Input::Calculate(x,0)).unwrap();let q=evaluate(Input::Calculate(y,0)).unwrap();
            let mut b=Budget::new(1);assert_eq!(compare(&p,&q,&mut b),Some(y as i64-x as i64));assert_eq!(b.remaining(),0);
        }}
        let p=evaluate(Input::Calculate(i32::MIN,0)).unwrap();let q=evaluate(Input::Calculate(i32::MAX,0)).unwrap();
        let mut b=Budget::new(1);assert_eq!(compare(&p,&q,&mut b),Some(4294967295));
        let mut b=Budget::new(1);assert_eq!(compare(&r,&bad,&mut b),None);assert_eq!(b.remaining(),1);
        let q=evaluate(Input::Classify(1)).unwrap();assert_eq!(compare(&r,&q,&mut b),None);assert_eq!(b.remaining(),1);
        let p=evaluate(Input::Observe{bytes:[0;32],len:1}).unwrap();
        let q=evaluate(Input::Observe{bytes:[255;32],len:32}).unwrap();
        assert_eq!(compare(&p,&q,&mut b),Some(8160));assert_eq!(compare(&p,&q,&mut b),None);
    }
}


// EXTERNAL-005: bounded candidate construction, reflection and catalog admission.
pub mod external_ultraviolet {
    use crate::external_visible::{Input,Receipt,evaluate,verify};
    use crate::external_infrared::Archive;
    use crate::external_knowledge::Budget;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Candidate { receipt:Receipt }
    impl Candidate {pub fn receipt(&self)->Receipt{self.receipt}}
    pub fn construct(input:Input,b:&mut Budget)->Option<Candidate>{
        let receipt=evaluate(input)?;
        if !b.charge(receipt.cost){return None}
        Some(Candidate{receipt})
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Assessment{pub consistent:bool,pub expected:Option<Receipt>}
    pub fn reflect(r:&Receipt,b:&mut Budget)->Option<Assessment>{
        if !b.charge(1){return None}
        let expected=evaluate(r.input);
        Some(Assessment{consistent:expected.as_ref()==Some(r),expected})
    }
    // Admission recomputes the receipt rather than trusting a caller's assessment.
    pub fn catalog(c:&Candidate,a:&mut Archive,b:&mut Budget)->Option<usize>{
        if !verify(&c.receipt){return None}
        let mut trial=*b;
        if !trial.charge(1){return None}
        let id=a.append(c.receipt)?;
        *b=trial;Some(id)
    }
    #[test]fn external005_ultraviolet(){
        use crate::external_visible::Output;
        use crate::external_infrared::CAPACITY;
        for x in -128i32..=127{for y in -128i32..=127{
            let mut b=Budget::new(3);let c=construct(Input::Calculate(x,y),&mut b).unwrap();
            assert_eq!(c.receipt().output,Output::Integer(x+y));
            assert_eq!(b.remaining(),2);
            let assessment=reflect(&c.receipt(),&mut b).unwrap();
            assert!(assessment.consistent);assert_eq!(assessment.expected,Some(c.receipt()));
            let mut a=Archive::new();assert_eq!(catalog(&c,&mut a,&mut b),Some(0));
            assert_eq!(a.len(),1);assert_eq!(b.remaining(),0);
        }}
        let mut b=Budget::new(32);let c=construct(Input::Calculate(1,2),&mut b).unwrap();
        let mut altered=c;altered.receipt.cost+=1;
        assert!(!reflect(&altered.receipt(),&mut b).unwrap().consistent);
        let mut a=Archive::new();let prior=b.remaining();
        assert!(catalog(&altered,&mut a,&mut b).is_none());assert_eq!(b.remaining(),prior);
        assert_eq!(a.len(),0);
        let mut b=Budget::new(CAPACITY as u32+1);
        for i in 0..CAPACITY{assert_eq!(catalog(&c,&mut a,&mut b),Some(i));}
        assert!(catalog(&c,&mut a,&mut b).is_none());assert_eq!(b.remaining(),1);assert_eq!(a.len(),CAPACITY);
        let mut b=Budget::new(0);let mut a=Archive::new();
        assert!(construct(Input::Calculate(1,2),&mut b).is_none());
        assert!(reflect(&c.receipt(),&mut b).is_none());
        assert!(catalog(&c,&mut a,&mut b).is_none());assert_eq!(a.len(),0);
        let mut b=Budget::new(32);assert!(construct(Input::Calculate(i32::MAX,1),&mut b).is_none());assert_eq!(b.remaining(),32);
    }
}


// EXTERNAL-006: unified typed dispatcher for nine bounded native operations.
pub mod external_pipeline {
    use crate::{external_visible as v,external_infrared as ir,external_ultraviolet as uv};
    use crate::external_knowledge::Budget;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Request{
        Observe{bytes:[u8;32],len:u8},Classify(u16),Calculate(i32,i32),
        Retrieve(usize),Compare(usize,usize),Validate(v::Receipt),
        Construct(v::Input),Reflect(v::Receipt),Catalog
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Response{Receipt(v::Receipt),Difference(i64),Valid(bool),Candidate(v::Receipt),Assessment(uv::Assessment),Ordinal(usize)}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Error{Rejected,ClockFull,NoCandidate}
    pub struct Engine{budget:Budget,archive:ir::Archive,candidate:Option<uv::Candidate>,tick:u16}
    impl Engine{
        pub fn new(units:u32)->Self{Self{budget:Budget::new(units),archive:ir::Archive::new(),candidate:None,tick:0}}
        pub fn remaining(&self)->u32{self.budget.remaining()}
        pub fn len(&self)->usize{self.archive.len()}
        pub fn tick(&self)->u16{self.tick}
        pub fn dispatch(&mut self,r:Request)->Result<Response,Error>{
            if self.tick>=360{return Err(Error::ClockFull)}
            let mut b=self.budget;
            let out=match r{
                Request::Observe{bytes,len}=>v::execute(v::Input::Observe{bytes,len},&mut b).map(Response::Receipt),
                Request::Classify(n)=>v::execute(v::Input::Classify(n),&mut b).map(Response::Receipt),
                Request::Calculate(x,y)=>v::execute(v::Input::Calculate(x,y),&mut b).map(Response::Receipt),
                Request::Retrieve(i)=>self.archive.retrieve(i,&mut b).map(Response::Receipt),
                Request::Compare(i,j)=>{
                    let a=self.archive.retrieve(i,&mut b).ok_or(Error::Rejected)?;
                    let c=self.archive.retrieve(j,&mut b).ok_or(Error::Rejected)?;
                    ir::compare(&a,&c,&mut b).map(Response::Difference)
                },
                Request::Validate(r)=>ir::validate(&r,&mut b).map(Response::Valid),
                Request::Construct(i)=>{
                    let c=uv::construct(i,&mut b).ok_or(Error::Rejected)?;
                    self.candidate=Some(c);Some(Response::Candidate(c.receipt()))
                },
                Request::Reflect(r)=>uv::reflect(&r,&mut b).map(Response::Assessment),
                Request::Catalog=>{
                    let c=self.candidate.as_ref().ok_or(Error::NoCandidate)?;
                    let id=uv::catalog(c,&mut self.archive,&mut b).ok_or(Error::Rejected)?;
                    self.candidate=None;Some(Response::Ordinal(id))
                }
            }.ok_or(Error::Rejected)?;
            self.budget=b;self.tick+=1;Ok(out)
        }
    }
    #[test]fn external006_pipeline(){
        let mut e=Engine::new(32);
        let mut bytes=[0;32];bytes[0]=7;
        assert!(matches!(e.dispatch(Request::Observe{bytes,len:1}),Ok(Response::Receipt(_))));
        assert!(matches!(e.dispatch(Request::Classify(358)),Ok(Response::Receipt(_))));
        let r=match e.dispatch(Request::Calculate(3,4)).unwrap(){Response::Receipt(r)=>r,_=>panic!("wrong response")};
        assert_eq!(e.dispatch(Request::Validate(r)),Ok(Response::Valid(true)));
        assert_eq!(e.dispatch(Request::Construct(v::Input::Calculate(3,4))),Ok(Response::Candidate(r)));
        assert!(matches!(e.dispatch(Request::Reflect(r)),Ok(Response::Assessment(uv::Assessment{consistent:true,..}))));
        assert_eq!(e.dispatch(Request::Catalog),Ok(Response::Ordinal(0)));
        assert_eq!(e.dispatch(Request::Retrieve(0)),Ok(Response::Receipt(r)));
        assert_eq!(e.dispatch(Request::Compare(0,0)),Ok(Response::Difference(0)));
        assert_eq!(e.tick(),9);assert_eq!(e.remaining(),21);assert_eq!(e.len(),1);
        assert_eq!(e.dispatch(Request::Catalog),Err(Error::NoCandidate));
        assert_eq!(e.dispatch(Request::Compare(0,1)),Err(Error::Rejected));
        assert_eq!(e.dispatch(Request::Calculate(i32::MAX,1)),Err(Error::Rejected));
        assert_eq!(e.remaining(),21);assert_eq!(e.tick(),9);assert_eq!(e.len(),1);
        let mut e=Engine::new(360);
        for _ in 0..360{assert!(e.dispatch(Request::Classify(0)).is_ok());}
        assert_eq!(e.dispatch(Request::Classify(0)),Err(Error::ClockFull));
        assert_eq!(e.tick(),360);assert_eq!(e.remaining(),0);
        let mut e=Engine::new(1);
        assert!(e.dispatch(Request::Construct(v::Input::Calculate(1,2))).is_ok());
        assert_eq!(e.dispatch(Request::Catalog),Err(Error::Rejected));
        assert_eq!(e.tick(),1);assert_eq!(e.len(),0);assert_eq!(e.remaining(),0);
    }
}


// INTERFERENCE-002: exact Gaussian-integer interference and sparse recursive addresses.
pub mod mutation_interference {
    pub const STATES:u16=19;
    pub const POSITIONS:u16=361;
    pub const REFERENCE:u16=180;
    pub const DEPTH:usize=19;
    pub fn coordinate(state:u8)->Option<[i8;3]>{
        if state==9{return Some([0,0,0])}
        if state>=19{return None}
        let i=if state<9{state}else{state-1};
        Some([(i/6) as i8-1,if (i/3)%2==0{-1}else{1},(i%3) as i8-1])
    }
    pub fn pair(a:u8,b:u8)->Option<u16>{coordinate(a)?;coordinate(b)?;Some(a as u16*19+b as u16)}
    pub fn clock(p:u16)->Option<u16>{if p>=361||p==180{return None}Some(if p<180{p}else{p-1})}
    pub fn position(t:u16)->Option<u16>{if t>=360{return None}Some(if t<180{t}else{t+1})}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Address{digits:[u16;DEPTH],len:u8}
    impl Address{
        pub fn new(path:&[u16])->Option<Self>{
            if path.is_empty()||path.len()>DEPTH||path.iter().any(|&x|x>=361){return None}
            let mut digits=[0;DEPTH];digits[..path.len()].copy_from_slice(path);
            Some(Self{digits,len:path.len() as u8})
        }
        pub fn path(&self)->&[u16]{&self.digits[..self.len as usize]}
        pub fn pack(&self)->[u8;22]{
            let mut out=[0;22];
            for (i,&v) in self.path().iter().enumerate(){for b in 0..9{if v&(1<<b)!=0{let k=i*9+b;out[k/8]|=1<<(k%8)}}}
            out
        }
        pub fn unpack(data:[u8;22],len:usize)->Option<Self>{
            if len==0||len>DEPTH{return None}
            for k in len*9..176{if data[k/8]&(1<<(k%8))!=0{return None}}
            let mut d=[0u16;DEPTH];
            for i in 0..len{for b in 0..9{let k=i*9+b;if data[k/8]&(1<<(k%8))!=0{d[i]|=1<<b}}}
            Self::new(&d[..len])
        }
    }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Amplitude{pub re:i16,pub im:i16}
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Receipt{pub address:Address,pub a:Amplitude,pub b:Amplitude,pub sum:[i32;2],pub intensity:i64,pub cross:i64,pub class:i8}
    pub fn evaluate(address:Address,a:Amplitude,b:Amplitude)->Receipt{
        let (x,y,u,v)=(a.re as i64,a.im as i64,b.re as i64,b.im as i64);
        let cross=2*(x*u+y*v);
        Receipt{address,a,b,sum:[(x+u) as i32,(y+v) as i32],intensity:(x+u)*(x+u)+(y+v)*(y+v),cross,class:cross.signum() as i8}
    }
    pub fn verify(r:&Receipt)->bool{evaluate(r.address,r.a,r.b)==*r}
    // Atomic handoff to the existing native skill engine via checked addition.
    // The skill receipt accounts for class observation, not the full interference cost.
    pub fn observe(r:&Receipt,engine:&mut crate::external_pipeline::Engine)->Option<crate::external_pipeline::Response>{
        if !verify(r){return None}
        engine.dispatch(crate::external_pipeline::Request::Calculate(r.class as i32,0)).ok()
    }
    #[test]fn interference002(){
        for a in 0..19u8{for b in 0..19u8{
            let p=pair(a,b).unwrap();assert_eq!(p,a as u16*19+b as u16);
            if p==REFERENCE{assert_eq!(clock(p),None)}else{assert_eq!(position(clock(p).unwrap()),Some(p))}
        }}
        for i in 0..19u8{for j in 0..i{assert_ne!(coordinate(i),coordinate(j));}}
        for n in 1..=DEPTH{for p in 0..361u16{
            let d=vec![p;n];let a=Address::new(&d).unwrap();assert_eq!(Address::unpack(a.pack(),n),Some(a));
        }}
        assert!(Address::new(&[361]).is_none());assert!(Address::new(&[]).is_none());
        let a=Address::new(&[180]).unwrap();let mut bad=a.pack();bad[21]=128;assert!(Address::unpack(bad,1).is_none());
        for x in -8i16..=8{for y in -8i16..=8{for u in -8i16..=8{for v in -8i16..=8{
            let r=evaluate(a,Amplitude{re:x,im:y},Amplitude{re:u,im:v});
            assert!(verify(&r));assert_eq!(r.intensity,x as i64*x as i64+y as i64*y as i64+u as i64*u as i64+v as i64*v as i64+r.cross);
            let mut bad=r;bad.intensity+=1;assert!(!verify(&bad));
        }}}}
        let r=evaluate(a,Amplitude{re:32767,im:-32768},Amplitude{re:-32767,im:32767});
        assert_eq!(r.intensity,1);
        let mut e=crate::external_pipeline::Engine::new(1);
        assert!(observe(&r,&mut e).is_some());assert_eq!(e.remaining(),0);assert_eq!(e.tick(),1);
        assert!(observe(&r,&mut e).is_none());assert_eq!(e.tick(),1);
    }
}


// INTERFERENCE-003: complete coherent quadratic with immutable unit reference.
pub mod mutation_coherence {
    use crate::mutation_interference::{Amplitude,Address};
    pub const REFERENCE:usize=9;
    pub type Field=[Amplitude;18];
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct Receipt{
        pub address:Address,pub field:Field,pub matrix:[i64;361],
        pub sum:[i64;2],pub baseline:i64,pub cross:i64,pub intensity:i64,pub class:i8
    }
    pub fn evaluate(address:Address,field:Field)->Receipt{
        let mut a=[Amplitude{re:1,im:0};19];
        a[..9].copy_from_slice(&field[..9]);a[10..].copy_from_slice(&field[9..]);
        let mut matrix=[0i64;361];let mut sum=[0i64;2];let mut baseline=0;let mut cross=0;
        for i in 0..19{
            sum[0]+=a[i].re as i64;sum[1]+=a[i].im as i64;
            for j in 0..19{
                let v=a[i].re as i64*a[j].re as i64+a[i].im as i64*a[j].im as i64;
                matrix[i*19+j]=v;if i==j{baseline+=v}else{cross+=v}
            }
        }
        Receipt{address,field,matrix,sum,baseline,cross,intensity:sum[0]*sum[0]+sum[1]*sum[1],class:cross.signum() as i8}
    }
    pub fn verify(r:&Receipt)->bool{evaluate(r.address,r.field)==*r}
    pub fn observe(r:&Receipt,e:&mut crate::external_pipeline::Engine)->Option<crate::external_pipeline::Response>{
        if !verify(r){return None}
        e.dispatch(crate::external_pipeline::Request::Calculate(r.class as i32,0)).ok()
    }
    #[test]fn interference003_coherence(){
        let address=Address::new(&[180]).unwrap();
        let zero=Amplitude{re:0,im:0};let one=Amplitude{re:1,im:0};
        let r=evaluate(address,[one;18]);assert_eq!(r.intensity,361);assert_eq!(r.baseline,19);assert_eq!(r.cross,342);
        let mut f=[one;18];for x in &mut f[9..]{x.re=-1}
        let r=evaluate(address,f);assert_eq!(r.intensity,1);assert_eq!(r.cross,-18);
        let r=evaluate(address,[zero;18]);assert_eq!(r.intensity,1);assert_eq!(r.class,0);
        for i in 0..18{for j in 0..i{for x in -2i16..=2{for y in -2i16..=2{
            let mut f=[zero;18];f[i]=Amplitude{re:x,im:y};f[j]=Amplitude{re:y,im:-x};
            let r=evaluate(address,f);assert!(verify(&r));assert_eq!(r.intensity,r.baseline+r.cross);
            assert_eq!(r.matrix.iter().sum::<i64>(),r.intensity);assert_eq!(r.matrix[180],1);
            for p in 0..19{for q in 0..p{assert_eq!(r.matrix[p*19+q],r.matrix[q*19+p]);}}
        }}}}
        let r=evaluate(address,[Amplitude{re:-32768,im:-32768};18]);
        assert!(verify(&r));assert_eq!(r.intensity,r.baseline+r.cross);
        for i in 0..361{let mut altered=r.clone();altered.matrix[i]^=1;assert!(!verify(&altered));}
        let mut e=crate::external_pipeline::Engine::new(1);
        let mut altered=r.clone();altered.cross+=1;
        assert!(observe(&altered,&mut e).is_none());assert_eq!(e.remaining(),1);
        assert!(observe(&r,&mut e).is_some());assert_eq!(e.remaining(),0);
    }
}


// INTERFERENCE-004: exact complex Hermitian quadratic with fixed unit anchor.
pub mod mutation_hermitian {
    use crate::mutation_interference::Address;
    use crate::mutation_coherence::{Field,Receipt as RealReceipt,evaluate as real_evaluate};
    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct Receipt{pub real:RealReceipt,pub imaginary:[i64;361]}
    pub fn evaluate(address:Address,field:Field)->Receipt{
        let real=real_evaluate(address,field);
        let mut a=[[1i64,0];19];
        for (i,p) in field.iter().enumerate(){a[if i<9{i}else{i+1}]=[p.re as i64,p.im as i64];}
        let mut imaginary=[0i64;361];
        for i in 0..19{for j in 0..19{
            imaginary[i*19+j]=a[i][1]*a[j][0]-a[i][0]*a[j][1];
        }}
        Receipt{real,imaginary}
    }
    pub fn verify(r:&Receipt)->bool{evaluate(r.real.address,r.real.field)==*r}
    pub fn observe(r:&Receipt,e:&mut crate::external_pipeline::Engine)->Option<crate::external_pipeline::Response>{
        if !verify(r){return None}
        crate::mutation_coherence::observe(&r.real,e)
    }
    #[test]fn interference004_hermitian(){
        use crate::mutation_interference::Amplitude;
        let a=Address::new(&[180]).unwrap();
        let zero=Amplitude{re:0,im:0};
        for i in 0..18{for x in -8i16..=8{for y in -8i16..=8{
            let mut f=[zero;18];f[i]=Amplitude{re:x,im:y};
            let r=evaluate(a,f);assert!(verify(&r));
            let p=if i<9{i}else{i+1};
            assert_eq!(r.real.matrix[p*19+9],x as i64);
            assert_eq!(r.imaginary[p*19+9],y as i64);
            assert_eq!(r.imaginary.iter().sum::<i64>(),0);
            assert_eq!(r.real.matrix[180],1);
            for j in 0..19{assert_eq!(r.imaginary[j*19+j],0);for k in 0..j{
                assert_eq!(r.imaginary[j*19+k],-r.imaginary[k*19+j]);
                assert_eq!(r.real.matrix[j*19+k],r.real.matrix[k*19+j]);
            }}
        }}}
        let mut f=[Amplitude{re:-32768,im:32767};18];f[0]=Amplitude{re:32767,im:32767};
        let r=evaluate(a,f);assert!(verify(&r));
        for i in 0..361{let mut bad=r.clone();bad.imaginary[i]^=1;assert!(!verify(&bad));}
        let mut e=crate::external_pipeline::Engine::new(1);
        let mut bad=r.clone();bad.imaginary[0]=1;assert!(observe(&bad,&mut e).is_none());assert_eq!(e.remaining(),1);
        assert!(observe(&r,&mut e).is_some());assert_eq!(e.remaining(),0);
    }
}


 // QUANTUM-CHROME-007: ADAM (whole), ATOM (cell), ANTON (metabolism).
 pub mod quantum_chrome {
     pub const CAPACITY:usize=4096;
     pub const COLORS:[&str;9]=["R","B","G","O","P","Y","WT","BK","GY"];
     pub const BUDGET:u64=4096;
     #[derive(Clone,Copy,Debug,PartialEq,Eq)]
     pub struct Atom { pub address:u16,pub color:u8,pub phase:u32,pub energy:u64,pub evidence:[u8;32] }
     #[derive(Clone,Debug,PartialEq,Eq)]
     pub struct Adam { root:[u8;32], cells:Vec<Atom>, reserve:u64, spent:u64, tick:u64 }
     impl Adam {
         pub fn new(root:[u8;32])->Self{Self{root,cells:Vec::with_capacity(CAPACITY),reserve:BUDGET,spent:0,tick:0}}
         pub fn root(&self)->[u8;32]{self.root}
         pub fn cells(&self)->&[Atom]{&self.cells}
         pub fn tick(&self)->u64{self.tick}
         pub fn reserve(&self)->u64{self.reserve}
         pub fn spent(&self)->u64{self.spent}
         pub fn conserved(&self)->bool{self.reserve+self.spent+self.cells.iter().map(|c|c.energy).sum::<u64>()==BUDGET}
         // One deterministic transition per supplied observation; no external tuning.
         // Exhaustion refuses further admission without mutating the state.
         pub fn pulse(&mut self,evidence:[u8;32])->Result<(),&'static str>{
             if self.reserve==0 || self.cells.len()==CAPACITY{return Err("HOLD: cellular budget")}
             let next=self.tick.checked_add(1).ok_or("HOLD: tick")?;
             let n=self.cells.len();
             let color=(n%9) as u8;
             let phase=((next%360)*3600) as u32;
             // Retire the prior active token into spent accounting; retain its evidence.
             if let Some(prior)=self.cells.last_mut(){self.spent+=prior.energy;prior.energy=0;}
             self.cells.push(Atom{address:n as u16,color,phase,energy:1,evidence});
             self.reserve-=1;self.tick=next;
             debug_assert!(self.conserved());Ok(())
         }
         pub fn metabolic_phase(&self)->u8{((self.tick%24)/8) as u8}
         pub fn neon(&self)->usize{self.cells.iter().filter(|c|c.energy!=0).count()}
     }
     #[cfg(test)]
     mod tests {
         use super::*;
         #[test] fn bounded_replay(){
             let mut a=Adam::new([7;32]);let mut b=a.clone();
             for n in 0..CAPACITY{
                 let mut e=[0;32];e[..8].copy_from_slice(&(n as u64).to_be_bytes());
                 assert_eq!(a.pulse(e),Ok(()));assert_eq!(b.pulse(e),Ok(()));
                 assert!(a.conserved());assert_eq!(a.root(),[7;32]);
                 assert_eq!(a.neon(),1);assert_eq!(a.cells()[n].evidence,e);
                 assert_eq!(a.cells()[n].address,n as u16);
             }
             assert_eq!(a,b);let prior=a.clone();
             assert!(a.pulse([9;32]).is_err());assert_eq!(a,prior);
             assert_eq!(a.reserve(),0);assert_eq!(a.spent(),4095);
         }
         #[test] fn existing_kernel_receipt_bridge(){
             let mut anton=crate::Anton::default();let mut adam=Adam::new(anton.head());
             for _ in 0..crate::CAPACITY{let receipt=anton.step().unwrap();adam.pulse(receipt).unwrap();assert_eq!(adam.cells().last().unwrap().evidence,anton.head());}
             assert_eq!(adam.tick(),anton.cycles() as u64);assert!(adam.conserved());
         }
     }
 }


 // QUANTUM CHROME-015: deterministic bounded phase exchange on a 9 x 24 torus.
 pub mod chrome_resonance {
     pub const CHANNELS:[&str;9]=["R","B","G","O","P","Y","WT","BK","GY"];
     pub const N:usize=216;
     pub type Field=[[f64;2];N];
     pub fn norm(a:&Field)->f64{a.iter().map(|z|z[0]*z[0]+z[1]*z[1]).sum()}
     pub fn exchange(a:&mut Field,i:usize,j:usize)->Result<(), &'static str>{
         if i>=N||j>=N||i==j{return Err("HOLD: pair")}
         let x=a[i];let y=a[j];
         if x.iter().chain(y.iter()).any(|v|!v.is_finite()||v.abs()>32.0){return Err("HOLD: amplitude")}
         let d=(x[0]-y[0]).hypot(x[1]-y[1]);
         let theta=0.125*d/(1.0+d);
         let (s,c)=theta.sin_cos();
         a[i]=[c*x[0]-s*y[1],c*x[1]+s*y[0]];
         a[j]=[c*y[0]-s*x[1],c*y[1]+s*x[0]];
         Ok(())
     }
     pub fn pulse(a:&mut Field)->Result<(), &'static str>{
         let before=norm(a);
         if !before.is_finite()||before>1.000000001{return Err("HOLD: norm")}
         let mut b=*a;
         for c in 0..9{for t in 0..24{
             let i=c*24+t;
             exchange(&mut b,i,c*24+(t+1)%24)?;
             exchange(&mut b,i,((c+1)%9)*24+t)?;
         }}
         if (norm(&b)-before).abs()>1e-12{return Err("HOLD: conservation")}
         *a=b;Ok(())
     }
     #[test] fn resonance_replay(){
         let mut a=[[0.;2];N];a[0]=[1.,0.];let mut b=a;
         for _ in 0..360{pulse(&mut a).unwrap();pulse(&mut b).unwrap();assert_eq!(a,b);assert!((norm(&a)-1.).abs()<1e-10);}
         assert!(a.iter().filter(|z|z[0].hypot(z[1])>1e-12).count()>1);
     }
     #[test] fn rejected_state_unchanged(){
         let mut a=[[0.;2];N];a[0]=[2.,0.];let b=a;
         assert!(pulse(&mut a).is_err());assert_eq!(a,b);
         assert!(exchange(&mut a,0,0).is_err());assert_eq!(a,b);
     }
 }


 // QC-019: normalized equilateral identity geometry. Twice-cost in bit-length units.
 pub mod arithmetic_metabolism {
     #[derive(Clone,Copy,Debug,PartialEq,Eq)]
     pub enum Decision { Observe, Stop, Unknown }
     // Mask bits identify i, id, sid; dimension must be a nonzero power of two.
     pub fn twice_wire_cost(mask:u8,dimension:u64)->Option<u64>{
         if mask==0 || mask>7 || !dimension.is_power_of_two(){return None}
         let factor=match mask.count_ones(){1=>0,2=>2,3=>3,_=>return None};
         Some(factor*u64::from(dimension.trailing_zeros()))
     }
     // Utility credits are separate from geometry; no implicit conversion.
     pub fn decide(gain_bits:Option<u64>,value_per_bit:u64,price:u64,budget:u64)->Decision{
         match gain_bits{None=>Decision::Unknown,Some(g)=>if price<=budget && u128::from(g)*u128::from(value_per_bit)>u128::from(price){Decision::Observe}else{Decision::Stop}}
     }
     #[test] fn geometry(){
         for k in 0..64{for mask in 1u8..=7{
             let expected=match mask.count_ones(){1=>0,2=>2*k,_=>3*k};
             assert_eq!(twice_wire_cost(mask,1u64<<k),Some(expected));
         }}
         assert_eq!(twice_wire_cost(0,2),None);assert_eq!(twice_wire_cost(8,2),None);
         assert_eq!(twice_wire_cost(7,0),None);assert_eq!(twice_wire_cost(7,3),None);
     }
     #[test] fn decisions(){
         assert_eq!(decide(None,1,0,1),Decision::Unknown);
         assert_eq!(decide(Some(1),100,35,100),Decision::Observe);
         assert_eq!(decide(Some(1),100,100,100),Decision::Stop);
         assert_eq!(decide(Some(1),100,35,34),Decision::Stop);
         assert_eq!(decide(Some(u64::MAX),u64::MAX,0,0),Decision::Observe);
     }
 }


 // QC-025: bounded unweighted equality networks, inspired by shared-index
 // tensors in OpenAI Arithmetic Tensor Geometry (December 2026).
 // This finite identity does not establish the upstream spectral theorem.
 pub mod equality_network {
     fn root(p:&[usize;16],mut i:usize)->usize{
         while p[i]!=i{i=p[i];} i
     }
     pub fn evaluate(d:u64,n:usize,edges:&[(usize,usize)],boundary:&[(usize,u64)])->Option<u128>{
         if !(1..=64).contains(&d)||!(1..=16).contains(&n)||edges.len()>256||boundary.len()>16{return None}
         if edges.iter().any(|&(a,b)|a>=n||b>=n)||boundary.iter().any(|&(i,v)|i>=n||v>=d){return None}
         let mut p:[usize;16]=std::array::from_fn(|i|i);
         for &(a,b) in edges{let x=root(&p,a);let y=root(&p,b);p[x]=y;}
         let mut fixed=[None;16];
         for &(i,v) in boundary{let j=root(&p,i);if let Some(old)=fixed[j]{if old!=v{return Some(0)}} fixed[j]=Some(v);}
         let mut result=1u128;
         for i in 0..n{if p[i]==i&&fixed[i].is_none(){result=result.checked_mul(u128::from(d))?;}}
         Some(result)
     }
     #[test] fn exhaustive(){
         for n in 1usize..=4{
             let pairs:Vec<_>=(0..n).flat_map(|i|(i+1..n).map(move|j|(i,j))).collect();
             for mask in 0usize..(1<<pairs.len()){
                 let edges:Vec<_>=pairs.iter().enumerate().filter_map(|(i,&e)|if mask&(1<<i)!=0{Some(e)}else{None}).collect();
                 for d in 1u64..=4{
                     for mut code in 0..(d+1).pow(n as u32){
                         let mut b=Vec::new();for i in 0..n{let v=code%(d+1);code/=d+1;if v>0{b.push((i,v-1));}}
                         let mut expected=0u128;
                         for mut a in 0..d.pow(n as u32){
                             let mut x=[0u64;4];for i in 0..n{x[i]=a%d;a/=d;}
                             if edges.iter().all(|&(i,j)|x[i]==x[j])&&b.iter().all(|&(i,v)|x[i]==v){expected+=1;}
                         }
                         assert_eq!(evaluate(d,n,&edges,&b),Some(expected));
                     }
                 }
             }
         }
     }
     #[test] fn bounds(){
         assert_eq!(evaluate(64,16,&[],&[]),Some(64u128.pow(16)));
         assert_eq!(evaluate(2,2,&[(0,1)],&[(0,0),(1,1)]),Some(0));
         assert_eq!(evaluate(2,2,&[(0,2)],&[]),None);
         assert_eq!(evaluate(0,1,&[],&[]),None);
         assert_eq!(evaluate(2,17,&[],&[]),None);
         assert_eq!(evaluate(2,1,&[],&[(0,2)]),None);
     }
 }


 // QC-028: signed magnitude, checked 256-bit multiplication.
 pub mod checked_product {
     #[derive(Clone,Copy,Debug,PartialEq,Eq)]
     pub struct Int256 { negative:bool, magnitude:[u64;4] }
     impl Int256 {
         pub fn new(negative:bool,magnitude:[u64;4])->Option<Self>{
             let top=magnitude[3];
             if top>(1u64<<63) || (top==(1u64<<63)&&(!negative||magnitude[..3].iter().any(|&x|x!=0))){return None}
             Some(Self{negative:negative&&magnitude.iter().any(|&x|x!=0),magnitude})
         }
         pub fn parts(self)->(bool,[u64;4]){(self.negative,self.magnitude)}
         pub fn checked_mul(self,rhs:Self)->Option<Self>{
             let mut z=[0u64;8];
             for i in 0..4{
                 let mut carry=0u128;
                 for j in 0..4{
                     let t=u128::from(self.magnitude[i])*u128::from(rhs.magnitude[j])+u128::from(z[i+j])+carry;
                     z[i+j]=t as u64;carry=t>>64;
                 }
                 z[i+4]=carry as u64;
             }
             if z[4..].iter().any(|&x|x!=0){return None}
             Self::new(self.negative!=rhs.negative,[z[0],z[1],z[2],z[3]])
         }
     }
     #[test] fn small_products(){
         for a in -128i64..=128{for b in -128i64..=128{
             let x=Int256::new(a<0,[a.unsigned_abs(),0,0,0]).unwrap();
             let y=Int256::new(b<0,[b.unsigned_abs(),0,0,0]).unwrap();
             let p=a*b;
             assert_eq!(x.checked_mul(y).unwrap().parts(),(p<0,[p.unsigned_abs(),0,0,0]));
         }}
     }
     #[test] fn capacity(){
         let one=Int256::new(false,[1,0,0,0]).unwrap();
         let minus_one=Int256::new(true,[1,0,0,0]).unwrap();
         let min=Int256::new(true,[0,0,0,1u64<<63]).unwrap();
         assert_eq!(min.checked_mul(one),Some(min));
         assert_eq!(min.checked_mul(minus_one),None);
         let x=Int256::new(false,[0,1,0,0]).unwrap();
         assert_eq!(x.checked_mul(x).unwrap().parts(),(false,[0,0,1,0]));
         let factor=Int256::new(false,[512,0,0,0]).unwrap();
         let mut v=one;for _ in 0..16{v=v.checked_mul(factor).unwrap();}
         assert_eq!(v.parts(),(false,[0,0,1<<16,0]));
         assert_eq!(Int256::new(false,[0,0,0,1u64<<63]),None);
     }
 }


 // QC-029: canonical little-endian two's complement interchange.
 pub mod unified_arithmetic {
     use super::checked_product::Int256;
     fn negate(mut a:[u64;4])->[u64;4]{
         let mut carry=true;
         for x in &mut a{let (v,c)=(!*x).overflowing_add(carry as u64);*x=v;carry=c;}
         a
     }
     pub fn encode(x:Int256)->[u64;4]{let (n,m)=x.parts();if n{negate(m)}else{m}}
     pub fn decode(a:[u64;4])->Int256{
         let n=a[3]>>63!=0;Int256::new(n,if n{negate(a)}else{a}).expect("all signed encodings representable")
     }
     pub fn checked_add(a:Int256,b:Int256)->Option<Int256>{
         let x=encode(a);let y=encode(b);let mut z=[0;4];let mut carry=0u128;
         for i in 0..4{let t=x[i] as u128+y[i] as u128+carry;z[i]=t as u64;carry=t>>64;}
         if ((x[3]^y[3])>>63)==0 && ((x[3]^z[3])>>63)!=0{return None}
         Some(decode(z))
     }
     pub fn to_bytes(x:Int256)->[u8;32]{
         let mut out=[0;32];for (i,w) in encode(x).iter().enumerate(){out[i*8..i*8+8].copy_from_slice(&w.to_le_bytes());}out
     }
     pub fn from_bytes(b:[u8;32])->Int256{
         decode(std::array::from_fn(|i|u64::from_le_bytes(b[i*8..i*8+8].try_into().unwrap())))
     }
     #[test] fn combined(){
         for a in -128i64..=128{for b in -128i64..=128{
             let make=|x:i64|Int256::new(x<0,[x.unsigned_abs(),0,0,0]).unwrap();
             let x=make(a);let y=make(b);
             assert_eq!(from_bytes(to_bytes(x)),x);
             assert_eq!(checked_add(x,y),Some(make(a+b)));
             assert_eq!(x.checked_mul(y),Some(make(a*b)));
         }}
     }
     #[test] fn limits(){
         let min=decode([0,0,0,1<<63]);let max=decode([u64::MAX,u64::MAX,u64::MAX,u64::MAX>>1]);
         let one=decode([1,0,0,0]);let minus=decode([u64::MAX;4]);
         assert_eq!(checked_add(max,one),None);assert_eq!(checked_add(min,minus),None);
         assert_eq!(checked_add(min,max),Some(minus));
         assert_eq!(from_bytes(to_bytes(min)),min);assert_eq!(from_bytes(to_bytes(max)),max);
         assert_eq!(checked_add(min,min),None);
     }
 }


// ROOT ANCESTRY-002: symbolic silicon witness and bounded lesson register.
// MYTHOS upstream: DavidWise01/reincarnation @ 889fb05b2eef98cba6acd9edd4c66ef2ede37777
pub mod root_ancestry {
    pub const POSITIONS:usize=50;
    pub const WITNESS:usize=50;
    pub const CHANNELS:usize=8;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Evidence { Unknown, Supported, Contradicted, Contested }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Lesson { pub position:u8, pub year:i32, pub channels:[Evidence;8] }
    #[derive(Default)]
    pub struct Curriculum { retained:Vec<Lesson> }
    impl Curriculum {
        pub fn retained(&self)->&[Lesson]{&self.retained}
        pub fn admit(&mut self,l:Lesson)->Result<(), &'static str>{
            if self.retained.len()>=49 || usize::from(l.position)!=self.retained.len()+1{return Err("HOLD: sequence")}
            if !(-2699..=2026).contains(&l.year){return Err("HOLD: chronology bound")}
            self.retained.push(l);Ok(())
        }
        pub fn complete(&self)->bool{self.retained.len()==49}
    }
    // Astronomical years: 0 is 1 BCE; 1 is 1 CE.
    pub fn orientation(year:i32)->Option<([i8;2],[char;2])>{
        if !(-2699..=2026).contains(&year){return None}
        Some(if year<=0{([-1,1],['M','F'])}else{([1,-1],['F','M'])})
    }
    pub fn pathos_compatible(interval:u32)->bool{(200..=300).contains(&interval)}
    // Educational models, not historical measurements.
    pub fn tier_volume(sides:&[u32])->Option<u64>{
        if sides.is_empty()||sides.len()>6||sides.iter().any(|&s|s==0)||sides.windows(2).any(|w|w[0]<=w[1]){return None}
        sides.iter().try_fold(0u64,|a,&s|a.checked_add(u64::from(s)*u64::from(s)))
    }
    pub fn inscription_preserved(original:&[u8],copy:&[u8])->bool{
        !original.is_empty()&&original==copy
    }
    #[test] fn lessons(){
        assert_eq!(tier_volume(&[6,5,4,3,2,1]),Some(91));
        assert_eq!(tier_volume(&[1,2]),None);
        assert!(inscription_preserved(b"clay",b"clay"));
        assert!(!inscription_preserved(b"clay",b"play"));
        assert!(!inscription_preserved(b"",b""));
        assert_eq!(orientation(0),Some(([-1,1],['M','F'])));
        assert_eq!(orientation(1),Some(([1,-1],['F','M'])));
        assert!(!pathos_compatible(350));
        assert!(pathos_compatible(200)&&pathos_compatible(300));
        let mut c=Curriculum::default();
        let l=Lesson{position:1,year:-2649,channels:[Evidence::Unknown;8]};
        assert!(c.admit(l).is_ok());assert!(c.admit(l).is_err());
        assert_eq!(c.retained(),&[l]);assert!(!c.complete());
    }
}

pub mod qcd_gyroscope_020 {
    //! Symbolic software regulator, not a physical QCD simulation.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Evidence { Unknown, Supported, Contradicted, Contested }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Decision { Hold, Reject, Admit }
    pub const CHANNELS: [i8; 8] = [-4,-3,-2,-1,1,2,3,4];
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Receipt { pub origin: u64, pub octet: [Evidence;8], pub shadow_mask: u8, pub decision: Decision }
    pub fn evaluate(origin:u64, octet:[Evidence;8])->Receipt {
        let mut shadow_mask=0u8;
        for (i,e) in octet.iter().enumerate() {
            if *e != Evidence::Supported { shadow_mask |= 1u8 << i; }
        }
        let decision=if octet.contains(&Evidence::Contradicted) { Decision::Reject }
            else if origin==0 || shadow_mask!=0 { Decision::Hold }
            else { Decision::Admit };
        Receipt { origin, octet, shadow_mask, decision }
    }
    pub fn reflect(octet:[Evidence;8])->[Evidence;8] {
        let mut result=octet; result.reverse(); result
    }
    #[test] fn exhaustive_octet() {
        use Evidence::*;
        let alphabet=[Unknown,Supported,Contradicted,Contested];
        let mut counts=[0usize;3];
        for n in 0usize..65536 {
            let mut a=[Unknown;8];
            for i in 0..8 { a[i]=alphabet[(n>>(2*i))&3]; }
            let r=evaluate(1,a);
            assert_eq!(r.octet,a);
            assert_eq!(reflect(reflect(a)),a);
            assert_eq!(evaluate(1,reflect(a)).shadow_mask,r.shadow_mask.reverse_bits());
            assert_eq!(evaluate(1,reflect(a)).decision,r.decision);
            match r.decision { Decision::Hold=>counts[0]+=1, Decision::Reject=>counts[1]+=1, Decision::Admit=>counts[2]+=1 }
        }
        assert_eq!(counts,[6560,58975,1]);
        assert_eq!(evaluate(0,[Supported;8]).decision,Decision::Hold);
    }
}

pub mod qcd_gyroscope_021 {
    use super::qcd_gyroscope_020::{Evidence,Receipt,evaluate,CHANNELS};
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Frame { origin:u64, canonical:[Evidence;8], phase:u8 }
    impl Frame {
        pub fn new(origin:u64,canonical:[Evidence;8])->Self { Self{origin,canonical,phase:0} }
        pub fn phase(&self)->u8 { self.phase }
        pub fn rotate(&self,steps:i32)->Self {
            Self{phase:(i32::from(self.phase)+steps.rem_euclid(8)).rem_euclid(8) as u8,..*self}
        }
        pub fn reflect(&self)->Self {Self{phase:(8-self.phase)%8,..*self}}
        pub fn view(&self)->[(i8,Evidence);8] {
            core::array::from_fn(|i| {let j=(i+8-usize::from(self.phase))%8;(CHANNELS[j],self.canonical[j])})
        }
        pub fn receipt(&self)->Receipt {evaluate(self.origin,self.canonical)}
        pub fn shadow_view(&self)->u8 {self.receipt().shadow_mask.rotate_left(u32::from(self.phase))}
    }
    #[test] fn phase_census() {
        let alphabet=[Evidence::Unknown,Evidence::Supported,Evidence::Contradicted,Evidence::Contested];
        for n in 0usize..65536 {
            let a=core::array::from_fn(|i|alphabet[(n>>(2*i))&3]);
            let f=Frame::new(1,a);
            assert_eq!(f.rotate(8),f);
            for p in 0..8 {
                let g=f.rotate(p);
                assert_eq!(g.rotate(-p),f);
                assert_eq!(g.receipt(),f.receipt());
                assert_eq!(g.shadow_view().rotate_right(p as u32),f.shadow_view());
                assert_eq!(g.reflect().reflect(),g);
                assert_eq!(g.reflect().rotate(1).reflect(),g.rotate(-1));
                for (i,(tag,e)) in g.view().iter().enumerate() {
                    let j=(i+8-p as usize)%8;
                    assert_eq!((*tag,*e),(CHANNELS[j],a[j]));
                }
            }
        }
    }
}

pub mod qcd_gyroscope_023 {
    //! 42 distinct logical addresses. Root zero is a reference, not a slot.
    use super::qcd_gyroscope_020::{Evidence,Receipt,evaluate};
    pub const VISIBLE:usize=24;
    pub const ULTRA:usize=10;
    pub const INFRA:usize=8;
    pub const TOTAL:usize=VISIBLE+ULTRA+INFRA;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Orientation([u8;3]);
    impl Orientation {
        pub fn new(p:[u8;3])->Option<Self> {
            if p.iter().all(|&v|v<8){Some(Self(p))}else{None}
        }
        pub fn rotate(self,delta:[i32;3])->Self {
            Self(core::array::from_fn(|i|((i32::from(self.0[i])+delta[i].rem_euclid(8))%8) as u8))
        }
        pub fn address(self,slot:usize)->Option<usize>{
            if slot>=TOTAL{return None}
            if slot>=VISIBLE{return Some(slot)}
            let plane=slot/8;
            Some(plane*8+(slot%8+usize::from(self.0[plane]))%8)
        }
        pub fn inverse(self)->Self {Self(self.0.map(|p|(8-p)%8))}
        pub fn view<T:Copy>(self,canonical:&[T;TOTAL])->[T;TOTAL]{
            core::array::from_fn(|i|canonical[self.inverse().address(i).unwrap()])
        }
    }
    // Ultra singlet and shadow are derived, not caller-assigned evidence.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Snapshot {
        pub visible:[[Evidence;8];3],
        pub infra:[Evidence;8],
        pub ultra:Receipt,
    }
    pub fn observe(origin:u64,visible:[[Evidence;8];3],infra:[Evidence;8])->Snapshot {
        let octet=core::array::from_fn(|i|{
            let e=[visible[0][i],visible[1][i],visible[2][i],infra[i]];
            if e.contains(&Evidence::Contradicted){Evidence::Contradicted}
            else if e.contains(&Evidence::Contested){Evidence::Contested}
            else if e.contains(&Evidence::Unknown){Evidence::Unknown}
            else{Evidence::Supported}
        });
        Snapshot{visible,infra,ultra:evaluate(origin,octet)}
    }
    #[test] fn address_census(){
        let original:[usize;TOTAL]=core::array::from_fn(|i|i);
        for a in 0..8 {for b in 0..8 {for c in 0..8 {
            let p=Orientation::new([a,b,c]).unwrap();
            let mut seen=[false;TOTAL];
            for i in 0..TOTAL {
                let j=p.address(i).unwrap();
                assert!(!seen[j]);seen[j]=true;
                assert_eq!(p.inverse().address(j),Some(i));
                if i>=VISIBLE{assert_eq!(i,j);}
            }
            assert!(seen.iter().all(|&x|x));
            assert_eq!(p.inverse().view(&p.view(&original)),original);
        }}}
        assert!(Orientation::new([8,0,0]).is_none());
        assert_eq!(Orientation::new([0;3]).unwrap().address(TOTAL),None);
    }
    #[test] fn evidence_gate(){
        use super::qcd_gyroscope_020::Decision;
        let values=[Evidence::Unknown,Evidence::Supported,Evidence::Contradicted,Evidence::Contested];
        for n in 0usize..256 {
            let e:[Evidence;4]=core::array::from_fn(|i|values[(n>>(2*i))&3]);
            let s=observe(1,[[e[0];8],[e[1];8],[e[2];8]],[e[3];8]);
            let expected=if e.contains(&Evidence::Contradicted){Decision::Reject}
                else if e.iter().all(|&x|x==Evidence::Supported){Decision::Admit}
                else{Decision::Hold};
            assert_eq!(s.ultra.decision,expected);
        }
    }
}

pub mod qcd_gyroscope_024 {
    //! Discrete observation clock. No wall-clock or autonomous execution.
    use super::qcd_gyroscope_023::{Orientation,TOTAL};
    pub const PERIOD:u64=360;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Clock { elapsed:u64 }
    impl Clock {
        pub fn new(elapsed:u64)->Self{Self{elapsed}}
        pub fn elapsed(self)->u64{self.elapsed}
        pub fn tick(self)->u16{(self.elapsed%PERIOD) as u16}
        pub fn revolution(self)->u64{self.elapsed/PERIOD}
        pub fn advance(self,steps:u64)->Option<Self>{self.elapsed.checked_add(steps).map(Self::new)}
        pub fn orientation(self)->Orientation {
            let t=u64::from(self.tick());
            Orientation::new([((t/45)%8) as u8,((2*t/45)%8) as u8,((3*t/45)%8) as u8]).unwrap()
        }
        pub fn observe<T:Copy>(self,canonical:&[T;TOTAL])->[T;TOTAL]{
            self.orientation().view(canonical)
        }
    }
    #[test] fn complete_cycle(){
        let a:[usize;TOTAL]=core::array::from_fn(|i|i);
        for t in 0..PERIOD {
            let c=Clock::new(t);let p=c.orientation();let v=c.observe(&a);
            let next=c.advance(PERIOD).unwrap();
            assert_eq!(next.tick(),c.tick());
            assert_eq!(next.revolution(),c.revolution()+1);
            assert_eq!(next.orientation(),p);
            assert_eq!(next.observe(&a),v);
            assert_eq!(p.inverse().view(&v),a);
            for i in 0..TOTAL {
                let j=p.address(i).unwrap();
                assert_eq!(v[j],a[i]);
                assert_eq!(p.inverse().address(j),Some(i));
            }
        }
        assert_eq!(Clock::new(359).advance(1).unwrap(),Clock::new(360));
        assert!(Clock::new(u64::MAX).advance(1).is_none());
        assert_eq!(Clock::new(0).advance(0),Some(Clock::new(0)));
    }
}

pub mod spore_010 {
    //! Bounded symbolic inheritance ledger; no autonomous reproduction.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Record { pub id:u64, pub parent:Option<u64>, pub lineage:u8, pub tick:u64, pub expressed:bool }
    #[derive(Default)]
    pub struct Ledger { records:Vec<Record> }
    impl Ledger {
        pub fn records(&self)->&[Record]{&self.records}
        pub fn admit(&mut self,r:Record)->Result<(), &'static str>{
            if self.records.len()>=1024{return Err("capacity")}
            if r.id==0 || !(1..=5).contains(&r.lineage){return Err("identity")}
            if self.records.iter().any(|x|x.id==r.id){return Err("duplicate")}
            if self.records.last().map_or(false,|x|x.tick>r.tick){return Err("time")}
            match r.parent {
                None=>{if self.records.iter().any(|x|x.lineage==r.lineage){return Err("founder already present")}},
                Some(id)=>{
                    let p=self.records.iter().find(|x|x.id==id).ok_or("missing parent")?;
                    if !p.expressed || p.lineage!=r.lineage || p.tick>=r.tick{return Err("inheritance")}
                }
            }
            self.records.push(r);Ok(())
        }
    }
    #[test] fn inheritance(){
        let mut l=Ledger::default();
        let p=Record{id:1,parent:None,lineage:1,tick:0,expressed:true};
        assert!(l.admit(p).is_ok());
        let c=Record{id:2,parent:Some(1),lineage:1,tick:360,expressed:false};
        assert!(l.admit(c).is_ok());
        assert!(l.admit(c).is_err());
        assert!(l.admit(Record{id:3,parent:Some(2),tick:720,..c}).is_err());
        assert!(l.admit(Record{id:3,lineage:2,..c}).is_err());
        assert_eq!(l.records(),&[p,c]);
    }
}

pub mod spore_011 {
    //! Bounded expression variation, not biological genetics or code mutation.
    use super::qcd_gyroscope_023::TOTAL;
    use super::spore_010::Record;
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Expression { pub record:Record, pub channels:[bool;TOTAL] }
    pub fn propose(parent:&Expression, child:Record, address:usize)->Result<Expression,&'static str>{
        if address>=24{return Err("protected or invalid address")}
        if parent.record.id==0 || child.id==0 || child.id==parent.record.id
            || !(1..=5).contains(&child.lineage) || child.lineage!=parent.record.lineage
            || child.parent!=Some(parent.record.id) || child.tick<=parent.record.tick
            || !parent.record.expressed || child.expressed{return Err("inheritance")}
        let mut channels=parent.channels;
        channels[address]=!channels[address];
        Ok(Expression{record:child,channels})
    }
    #[test] fn address_census(){
        let p=Expression{record:Record{id:1,parent:None,lineage:1,tick:0,expressed:true},channels:[false;TOTAL]};
        let c=Record{id:2,parent:Some(1),lineage:1,tick:360,expressed:false};
        for i in 0..=TOTAL{
            match propose(&p,c,i){
                Ok(x)=>{assert!(i<24);assert_eq!(x.channels.iter().filter(|&&v|v).count(),1);assert!(x.channels[i]);assert_eq!(x.record,c);}
                Err(_)=>assert!(i>=24)
            }
            assert_eq!(p.channels,[false;TOTAL]);
        }
    }
}

pub mod spore_012 {
    //! Bounded symbolic environmental comparison, not biological fitness.
    use super::spore_010::Record;
    use super::spore_011::{Expression,propose};
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub enum Decision { Reject, Neutral, Qualify }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Environment { pub target:[bool;24], pub weights:[u8;24] }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Evaluation { pub candidate:Expression, pub before:u16, pub after:u16, pub decision:Decision }
    pub fn score(e:&Expression,env:&Environment)->u16 {
        (0..24).map(|i|if e.channels[i]==env.target[i]{u16::from(env.weights[i])}else{0}).sum()
    }
    pub fn evaluate(parent:&Expression,child:Record,address:usize,env:&Environment)->Result<Evaluation,&'static str>{
        let candidate=propose(parent,child,address)?;
        let before=score(parent,env);let after=score(&candidate,env);
        let decision=match after.cmp(&before){
            core::cmp::Ordering::Less=>Decision::Reject,
            core::cmp::Ordering::Equal=>Decision::Neutral,
            core::cmp::Ordering::Greater=>Decision::Qualify,
        };
        Ok(Evaluation{candidate,before,after,decision})
    }
    #[test] fn local_environment_census(){
        for address in 0..24 {
            for bit in [false,true] {for target in [false,true] {for weight in 0u8..=255 {
                let p=Expression{record:Record{id:1,parent:None,lineage:1,tick:0,expressed:true},channels:[bit;42]};
                let c=Record{id:2,parent:Some(1),lineage:1,tick:360,expressed:false};
                let env=Environment{target:[target;24],weights:[weight;24]};
                let e=evaluate(&p,c,address,&env).unwrap();
                let delta=if bit==target{-i32::from(weight)}else{i32::from(weight)};
                assert_eq!(i32::from(e.after)-i32::from(e.before),delta);
                assert_eq!(e.candidate.channels[24..],p.channels[24..]);
                assert_eq!(e.decision,if delta<0{Decision::Reject}else if delta==0{Decision::Neutral}else{Decision::Qualify});
            }}}
        }
    }
}

pub mod spore_013 {
    //! Symbolic finite resource qualification; no autonomous reproduction.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Allocation { pub grants:[u16;5], pub dormant:[bool;5], pub remaining:u16 }
    pub fn allocate(survival:[bool;5], demand:[u16;5], budget:u16, phase:u8)->Option<Allocation>{
        if phase>=5{return None}
        let mut a=Allocation{grants:[0;5],dormant:[false;5],remaining:budget};
        for k in 0..5 {
            let i=(usize::from(phase)+k)%5;
            if survival[i] && demand[i]>0 && demand[i]<=a.remaining {
                a.grants[i]=demand[i];a.remaining-=demand[i];
            }
            a.dormant[i]=survival[i] && a.grants[i]==0;
        }
        Some(a)
    }
    #[test] fn bounded_resource_census(){
        for mask in 0u8..32 {for n in 0usize..243 {for budget in 0..=10 {for phase in 0..5 {
            let s=core::array::from_fn(|i|mask&(1<<i)!=0);
            let d=core::array::from_fn(|i|((n/3usize.pow(i as u32))%3+1) as u16);
            let a=allocate(s,d,budget,phase).unwrap();
            assert_eq!(a.grants.iter().sum::<u16>()+a.remaining,budget);
            for i in 0..5 {
                assert!(a.grants[i]==0 || (s[i] && a.grants[i]==d[i]));
                assert_eq!(a.dormant[i],s[i]&&a.grants[i]==0);
            }
        }}}}
        assert!(allocate([true;5],[1;5],5,5).is_none());
    }
}

pub mod spore_014 {
    //! Explicit, bounded resource exchange between symbolic lineages.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Garden { pub alive:[bool;5], pub balance:[u16;5], pub reserve:[u16;5] }
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Transfer { pub from:usize, pub to:usize, pub amount:u16, pub consent:[bool;2] }
    pub fn exchange(g:&Garden,t:Transfer)->Option<Garden>{
        if t.from>=5 || t.to>=5 || t.from==t.to || t.amount==0 || t.consent!=[true;2] {return None}
        if !g.alive[t.from] || !g.alive[t.to] {return None}
        if (0..5).any(|i|g.balance[i]<g.reserve[i]) {return None}
        let debit=g.balance[t.from].checked_sub(t.amount)?;
        if debit<g.reserve[t.from]{return None}
        let credit=g.balance[t.to].checked_add(t.amount)?;
        let mut next=*g;
        next.balance[t.from]=debit;next.balance[t.to]=credit;
        Some(next)
    }
    #[test] fn bounded_exchange(){
        for from in 0..5 {for to in 0..5 {for mask in 0u8..32 {
            for donor in 0..=4 {for receiver in 0..=4 {for reserve in 0..=donor {
                for amount in 0..=5 {for consent in 0u8..4 {
                    let mut g=Garden{alive:core::array::from_fn(|i|mask&(1<<i)!=0),balance:[0;5],reserve:[0;5]};
                    g.balance[to]=receiver;g.balance[from]=donor;g.reserve[from]=reserve;
                    let t=Transfer{from,to,amount,consent:[consent&1!=0,consent&2!=0]};
                    let expected=from!=to && amount>0 && consent==3 && g.alive[from] && g.alive[to] && amount<=donor-reserve;
                    let next=exchange(&g,t);
                    assert_eq!(next.is_some(),expected);
                    if let Some(n)=next {
                        assert_eq!(n.balance.iter().map(|&v|u32::from(v)).sum::<u32>(),g.balance.iter().map(|&v|u32::from(v)).sum::<u32>());
                        assert_eq!(n.alive,g.alive);assert_eq!(n.reserve,g.reserve);
                    }
                }}
            }}}
        }}}
        let g=Garden{alive:[true;5],balance:[1,u16::MAX,0,0,0],reserve:[0;5]};
        assert!(exchange(&g,Transfer{from:0,to:1,amount:1,consent:[true;2]}).is_none());
    }
}

pub mod spore_015 {
    //! Five-node undirected topology; edges do not imply authorization.
    use super::spore_014::{Garden,Transfer,exchange};
    pub const EDGES:[(usize,usize);10]=[(0,1),(0,2),(0,3),(0,4),(1,2),(1,3),(1,4),(2,3),(2,4),(3,4)];
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct Network(u16);
    impl Network {
        pub fn new(mask:u16)->Option<Self>{if mask<1024{Some(Self(mask))}else{None}}
        pub fn linked(self,a:usize,b:usize)->bool{
            EDGES.iter().enumerate().any(|(i,&(x,y))|self.0&(1<<i)!=0&&((a==x&&b==y)||(a==y&&b==x)))
        }
        pub fn reach(self,start:usize)->Option<u8>{
            if start>=5{return None}
            let mut seen=1u8<<start;
            loop {
                let old=seen;
                for &(a,b) in &EDGES {
                    if self.linked(a,b)&&((seen&(1<<a)!=0)||(seen&(1<<b)!=0)){seen|=(1<<a)|(1<<b);}
                }
                if seen==old{return Some(seen)}
            }
        }
        pub fn components(self)->u8{
            let mut seen=0u8;let mut count=0;
            for i in 0..5{if seen&(1<<i)==0{seen|=self.reach(i).unwrap();count+=1;}}
            count
        }
        pub fn transfer(self,g:&Garden,t:Transfer)->Option<Garden>{
            if !self.linked(t.from,t.to){return None}
            exchange(g,t)
        }
    }
    #[test] fn topology_census(){
        let mut counts=[0usize;5];
        for m in 0..1024{
            let n=Network::new(m).unwrap();
            counts[usize::from(n.components()-1)]+=1;
            for i in 0..5{for j in 0..5{
                assert_eq!(n.linked(i,j),n.linked(j,i));
                assert_eq!(n.reach(i).unwrap()&(1<<j)!=0,n.reach(j).unwrap()&(1<<i)!=0);
            }}
        }
        assert_eq!(counts,[728,230,55,10,1]);
        assert!(Network::new(1024).is_none());
    }
}


pub mod spore_016;


pub mod spore_017;


pub mod spore_018;


pub mod ubi;


pub mod utility_ledger;


pub mod spore_019;


pub mod spore_020;


pub mod dividend_registry;


pub mod spore_021;


pub mod spark_bridge;


pub mod governance_review;


pub mod mycelium;


pub mod branching;


pub mod junctions;


pub mod resources;


pub mod spark_custody;


pub mod homeostasis;


pub mod spark_authority;


pub mod phase_homeostasis;


pub mod regeneration;


pub mod adaptive_regeneration;


pub mod repair_memory;


pub mod spark_finality;


pub mod knowledge_sharing;


pub mod spark_retainer;


pub mod consensus;


pub mod adjudication;


pub mod custody;


#[cfg(unix)]
pub mod spark_archive;

pub mod aion;


pub mod symbiotic_dividend;


pub mod symbiotic_ledger;


pub mod symbiotic_recovery;


pub mod symbiotic_auth;


pub mod symbiotic_resources;


pub mod symbiotic_revenue;


pub mod symbiotic_homeostasis;
