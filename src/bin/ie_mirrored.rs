use std::io::{self,Read,Write};
use sha2::{Sha256,Digest};
use sun_of_anton::mirrored::{MirroredTensor,Coordinate};
fn run(b:&[u8])->Option<Vec<u8>>{
 if b.len()<66||&b[..8]!=b"MIRJIT04"{return None}
 let n=u32::from_be_bytes(b[8..12].try_into().ok()?) as usize;
 if n>9226||b.len()!=66+n{return None}
 let prior=&b[44..44+n];
 if Sha256::digest(prior).as_slice()!=&b[12..44]{return None}
 let mut m=MirroredTensor::restore(prior)?;
 let c:Coordinate=b[44+n..62+n].try_into().ok()?;
 let v=i32::from_be_bytes(b[62+n..66+n].try_into().ok()?);
 if !(-1000000..=1000000).contains(&v){return None}
 m.retain(&c,v.signum() as i8)?;
 Some(m.snapshot())
}
fn main(){
 let mut b=Vec::new();
 if io::stdin().take(9293).read_to_end(&mut b).is_err(){std::process::exit(2)}
 match run(&b){Some(x)=>{if io::stdout().write_all(&x).is_err(){std::process::exit(2)}},None=>std::process::exit(1)}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn exact_ingress(){
 let p=MirroredTensor::default().snapshot();
 let mut b=b"MIRJIT04".to_vec();b.extend((p.len() as u32).to_be_bytes());b.extend(Sha256::digest(&p));b.extend(p);b.extend([0;18]);b.extend((-1i32).to_be_bytes());
 let r=run(&b).unwrap();assert_eq!(r.len(),19);assert_eq!(r[18],255);
 for i in 0..b.len(){assert!(run(&b[..i]).is_none())}
 b[12]^=1;assert!(run(&b).is_none());
 }
}
