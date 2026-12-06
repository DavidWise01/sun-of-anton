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
