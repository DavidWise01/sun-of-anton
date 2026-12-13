// INTERFERENCE-029: immutable prefix snapshots; recompute only changed suffix.
type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
fn inv(a:P)->P{let mut b=I;for i in 0..8{b[a[i] as usize]=i as u8;}b}
fn mul(a:P,b:P)->P{b.map(|x|a[x as usize])}
fn decode(mut n:usize)->P{let mut pool=I.to_vec();let mut p=I;for (i,w) in [5040,720,120,24,6,2,1,1].into_iter().enumerate(){p[i]=pool.remove(n/w);n%=w;}p}
struct Memory{input:[P;28],out:[P;28],sets:Vec<Vec<u16>>}
impl Memory{
fn new(input:[P;28])->Self{let mut m=Self{input,out:[I;28],sets:vec![(0..40320).collect()]};m.rebuild(0);m}
fn rebuild(&mut self,start:usize)->usize{self.sets.truncate(start+1);let mut work=0;for j in start..28{let mut best=[255;8];let mut next=Vec::new();for &rank in &self.sets[j]{let g=decode(rank as usize);let q=mul(mul(g,self.input[j]),inv(g));work+=1;if q<best{best=q;next.clear();}if q==best{next.push(rank);}}self.out[j]=best;self.sets.push(next);}work}
fn update(&mut self,input:[P;28])->(usize,usize){let start=self.input.iter().zip(input.iter()).position(|(a,b)|a!=b).unwrap_or(28);self.input=input;if start==28{return (28,0)}(start,self.rebuild(start))}
}
#[test]
fn every_mutation_boundary(){let base=std::array::from_fn(|i|decode((i*7919+123)%40320));let mut m=Memory::new(base);for j in 0..28{let mut f=base;f[j].swap(0,1);let before=m.sets[..=j].to_vec();let (start,w)=m.update(f);assert_eq!(start,j);assert_eq!(&m.sets[..=j],before.as_slice());assert!(w>0);let fresh=Memory::new(f);assert_eq!(m.out,fresh.out);assert_eq!(m.sets,fresh.sets);assert_eq!(m.update(f),(28,0));m.update(base);}}
#[test]
fn identity_ceiling(){let mut m=Memory::new([I;28]);assert_eq!(m.sets.iter().map(Vec::len).sum::<usize>(),29*40320);assert_eq!(m.update([I;28]),(28,0));}
