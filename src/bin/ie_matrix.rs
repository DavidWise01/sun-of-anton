//! I-E-002: bounded batch bridge to the native append-only matrix.
use std::io::{self,Read,Write};
use sun_of_anton::matrix::{MatrixPrimitive,TensorRegistry,TensorBody,BodyKind,RANK,CAPACITY};
fn bridge(raw:&[u8])->Option<Vec<u8>>{
 if raw.len()<12||&raw[..8]!=b"IEMAT002"{return None}
 let n=u16::from_be_bytes(raw[8..10].try_into().ok()?);
 let count=u16::from_be_bytes(raw[10..12].try_into().ok()?) as usize;
 if count==0||count>CAPACITY||raw.len()!=12+104*count{return None}
 let mut registry=TensorRegistry::new();
 for (id,parent,kind) in [(0,None,BodyKind::Brace),(1,Some(0),BodyKind::Box),(2,Some(1),BodyKind::Toroid)]{registry.retain(TensorBody{id,parent,kind})?;}
 let mut matrix=MatrixPrimitive::new(n)?;
 for row in raw[12..].chunks_exact(104){
  let owner=u16::from_be_bytes(row[0..2].try_into().ok()?);
  let executor=u16::from_be_bytes(row[2..4].try_into().ok()?);
  if owner!=1||executor!=2||registry.path(executor)?!=vec![0,1,2]{return None}
  let mut c=[0;RANK];for (i,x) in c.iter_mut().enumerate(){*x=u16::from_be_bytes(row[4+2*i..6+2*i].try_into().ok()?);}
  let result=i32::from_be_bytes(row[100..104].try_into().ok()?);
  if !(-1_000_000..=1_000_000).contains(&result){return None}
  matrix.retain(c,result.signum() as i8)?;
 }
 Some(matrix.snapshot())
}
fn inherit(raw:&[u8])->Option<Vec<u8>>{
 use sha2::{Digest,Sha256};
 if raw.len()<44||&raw[..8]!=b"IEMAT003"{return None}
 let len=u32::from_be_bytes(raw[8..12].try_into().ok()?) as usize;
 if len>99340||raw.len()!=44+len+104{return None}
 let prior=&raw[44..44+len];
 if Sha256::digest(prior).as_slice()!=&raw[12..44]{return None}
 let mut m=MatrixPrimitive::restore(prior)?;
 let mut req=b"IEMAT002".to_vec();req.extend(m.dimension().to_be_bytes());req.extend(1u16.to_be_bytes());req.extend(&raw[44+len..]);
 let single=bridge(&req)?;
 let mut c=[0;RANK];for(i,x)in c.iter_mut().enumerate(){*x=u16::from_be_bytes(single[12+2*i..14+2*i].try_into().ok()?);}
 m.retain(c,single[108] as i8)?;Some(m.snapshot())
}
fn main()->io::Result<()>{
 let mut raw=Vec::new();io::stdin().take((12+104*CAPACITY+1) as u64).read_to_end(&mut raw)?;
 let bytes=(if raw.starts_with(b"IEMAT003"){inherit(&raw)}else{bridge(&raw)}).ok_or_else(||io::Error::new(io::ErrorKind::InvalidData,"I-E matrix admission denied"))?;
 io::stdout().write_all(&bytes)
}
#[cfg(test)]mod tests{use super::*;
 fn row(n:u16,result:i32)->Vec<u8>{let mut b=b"IEMAT002".to_vec();b.extend(n.to_be_bytes());b.extend(1u16.to_be_bytes());b.extend(1u16.to_be_bytes());b.extend(2u16.to_be_bytes());b.extend([0u8;96]);b.extend(result.to_be_bytes());b}
 #[test]fn exact_signs(){for (x,v) in [(-9,255),(0,0),(9,1)]{let b=bridge(&row(1,x)).unwrap();assert_eq!(b.len(),109);assert_eq!(b[108],v);}}
 #[test]fn rejects_invalid(){let b=row(1,7);for i in 0..b.len(){assert!(bridge(&b[..i]).is_none())}let mut bad=b.clone();bad[13]=2;assert!(bridge(&bad).is_none());let mut bad=b.clone();bad[17]=1;assert!(bridge(&bad).is_none());assert!(bridge(&row(0,7)).is_none());assert!(bridge(&row(1,1000001)).is_none());let mut dup=b.clone();dup[11]=2;dup.extend(&b[12..]);assert!(bridge(&dup).is_none());}
}
