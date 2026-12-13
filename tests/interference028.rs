// INTERFERENCE-028R: lexicographic prefix refinement and stabilizer order.
type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
fn inv(a:P)->P{let mut b=I;for i in 0..8{b[a[i] as usize]=i as u8;}b}
fn mul(a:P,b:P)->P{b.map(|x|a[x as usize])}
fn decode(mut n:usize)->P{let mut pool=I.to_vec();let mut p=I;for (i,w) in [5040,720,120,24,6,2,1,1].into_iter().enumerate(){p[i]=pool.remove(n/w);n%=w;}p}
fn conj(p:P,g:P,h:P)->P{mul(mul(g,p),h)}
fn exhaustive(f:&[P;28])->[P;28]{(0..40320).map(|n|{let g=decode(n);let h=inv(g);f.map(|p|conj(p,g,h))}).min().unwrap()}
fn refine(f:&[P;28])->([P;28],usize,usize){
 let mut candidates:Vec<(P,P)>=(0..40320).map(|n|{let g=decode(n);(g,inv(g))}).collect();
 let mut out=[I;28];let mut work=0;
 for (i,&p) in f.iter().enumerate(){
  let mut best=[255;8];let mut next=Vec::new();
  for &(g,h) in &candidates{let q=conj(p,g,h);work+=1;if q<best{best=q;next.clear();}if q==best{next.push((g,h));}}
  out[i]=best;candidates=next;
 }
 (out,candidates.len(),work)
}
#[test]
fn exact_parity_and_stabilizer(){
 let mut t=I;t.swap(0,1);let mut u=I;u.swap(2,3);
 let mut a=[I;28];a[0]=t;
 let mut b=a;b[1]=u;
 let mut c=[I;28];c[0]=[1,2,3,4,5,6,7,0];c[1]=t;
 for (f,expected) in [([I;28],40320),(a,1440),(b,96),(c,1)]{
  let (q,s,w)=refine(&f);assert_eq!(q,exhaustive(&f));assert_eq!(s,expected);
  assert_eq!(40320%s,0);assert!(w<=1128960);
 }
}
#[test]
fn generated_tuple_parity(){for k in 0..8{let f=std::array::from_fn(|i|decode((k*3011+i*7919+123)%40320));let (q,s,w)=refine(&f);assert_eq!(q,exhaustive(&f));assert_eq!(40320%s,0);assert!(w<=1128960);}}
