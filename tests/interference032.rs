// INTERFERENCE-032: semantic reconstruction independent of retained memory.
use sha2::{Digest,Sha256};
type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
const BODY:usize=25656;
const SIZE:usize=25688;
fn hash(b:&[u8])->[u8;32]{Sha256::digest(b).into()}
fn decode(mut n:usize)->P{let mut pool=I.to_vec();let mut p=I;for (i,w) in [5040,720,120,24,6,2,1,1].into_iter().enumerate(){p[i]=pool.remove(n/w);n%=w;}p}
fn conj(p:P,g:P)->P{let mut q=I;for x in 0..8{q[g[x] as usize]=g[p[x] as usize];}q}
fn parse(b:&[u8])->Option<[P;28]>{if b.len()!=224{return None}let mut out=[I;28];for (i,p) in b.chunks_exact(8).enumerate(){let mut mask=0u16;for &x in p{if x>=8{return None}mask|=1<<x;}if mask!=255{return None}out[i].copy_from_slice(p);}Some(out)}
fn reconstruct(f:&[P;28])->([P;28],Vec<u8>){
 let mut best=[[255;8];28];
 // Independent full-tuple search, followed by first differing prefix analysis.
 for r in 0..40320{let g=decode(r);let q=f.map(|p|conj(p,g));if q<best{best=q;}}
 let mut packed=vec![0u8;25200];
 for r in 0..40320{let g=decode(r);let d=f.iter().zip(best.iter()).position(|(&p,&q)|conj(p,g)!=q).map(|i|i+1).unwrap_or(29);
 for k in 0..5{if d&(1<<k)!=0{let t=r*5+k;packed[t/8]|=1<<(t%8);}}}
 (best,packed)
}
fn seal(b:&mut Vec<u8>)->[u8;32]{b.truncate(BODY);let h=hash(b);b.extend(h);h}
fn fixture(f:[P;28])->(Vec<u8>,[u8;32]){let(c,m)=reconstruct(&f);let mut b=b"SOAMEM31".to_vec();b.extend(f.iter().flatten().copied());b.extend(c.iter().flatten().copied());b.extend(m);let h=seal(&mut b);(b,h)}
fn verify(b:&[u8],pin:&[u8;32])->bool{
 if b.len()!=SIZE||&b[..8]!=b"SOAMEM31"||&b[BODY..]!=pin||hash(&b[..BODY])!=*pin{return false}
 let Some(f)=parse(&b[8..232])else{return false};let Some(c)=parse(&b[232..456])else{return false};
 let (expected,m)=reconstruct(&f);c==expected&&b[456..BODY]==m[..]
}
#[test]
fn semantic_positive_controls(){let f=std::array::from_fn(|i|decode((i*7919+123)%40320));for input in [[I;28],f]{let(b,p)=fixture(input);assert!(verify(&b,&p));}}
#[test]
fn resealed_semantic_forgery(){let (b,p)=fixture([I;28]);let mut x=b.clone();x.swap(232,233);let h=seal(&mut x);assert!(!verify(&x,&h));assert!(!verify(&x,&p));
 let mut x=b.clone();x[456]^=1;let h=seal(&mut x);assert!(!verify(&x,&h));
 let mut x=b.clone();x.swap(8,9);let h=seal(&mut x);assert!(!verify(&x,&h));
 let mut x=b.clone();x[8]=8;let h=seal(&mut x);assert!(!verify(&x,&h));
 assert!(!verify(&b[..SIZE-1],&p));
}
