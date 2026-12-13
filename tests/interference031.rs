// INTERFERENCE-031R: fixed archive and externally pinned integrity.
use sha2::{Digest,Sha256};
const DOMAIN:&[u8;8]=b"SOAMEM31";
const BODY:usize=25656;
const SIZE:usize=25688;
fn digest(b:&[u8])->[u8;32]{Sha256::digest(b).into()}
fn valid_tuple(b:&[u8])->bool{b.len()==224&&b.chunks_exact(8).all(|p|{let mut m=0u16;for &x in p{if x>=8{return false}m|=1<<x;}m==255})}
fn valid_memory(b:&[u8])->bool{if b.len()!=25200{return false}for r in 0..40320{let i=r*5/8;let s=r*5%8;let mut w=b[i] as u16;if s>3{w|=(b[i+1] as u16)<<8;}if !(1..=29).contains(&((w>>s)&31)){return false}}true}
fn seal(i:&[u8],c:&[u8],m:&[u8])->Option<(Vec<u8>,[u8;32])>{if !valid_tuple(i)||!valid_tuple(c)||!valid_memory(m){return None}let mut b=Vec::with_capacity(SIZE);b.extend(DOMAIN);b.extend(i);b.extend(c);b.extend(m);let h=digest(&b);b.extend(h);Some((b,h))}
fn verify(b:&[u8],pin:&[u8;32])->bool{b.len()==SIZE&&&b[..8]==DOMAIN&&&b[BODY..]==pin&&digest(&b[..BODY])==*pin&&valid_tuple(&b[8..232])&&valid_tuple(&b[232..456])&&valid_memory(&b[456..BODY])}
fn fixture()->(Vec<u8>,[u8;32]){let p:Vec<u8>=(0..28).flat_map(|_|0..8u8).collect();let mut m=vec![0u8;25200];for r in 0..40320{for k in 0..5{if 29&(1<<k)!=0{let t=r*5+k;m[t/8]|=1<<(t%8);}}}seal(&p,&p,&m).unwrap()}
#[test]
fn all_archive_bit_mutations(){let (mut b,pin)=fixture();assert!(verify(&b,&pin));for bit in 0..SIZE*8{b[bit/8]^=1<<(bit%8);assert!(!verify(&b,&pin));b[bit/8]^=1<<(bit%8);}assert!(verify(&b,&pin));}
#[test]
fn substituted_commitment_and_lengths(){let(mut b,pin)=fixture();b[456]^=1;let h=digest(&b[..BODY]);b[BODY..].copy_from_slice(&h);assert!(!verify(&b,&pin));assert!(!verify(&b[..SIZE-1],&pin));b.push(0);assert!(!verify(&b,&pin));}
