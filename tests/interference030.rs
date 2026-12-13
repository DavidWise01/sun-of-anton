// INTERFERENCE-030R: fixed-width elimination depths, valid values 1..=29.
const N:usize=40320;
const BYTES:usize=25200;
fn get(buf:&[u8],r:usize)->Option<u8>{
 if buf.len()!=BYTES||r>=N{return None}
 let b=r*5/8;let s=r*5%8;
 let mut w=buf[b] as u16;if s>3{w|=(buf[b+1] as u16)<<8;}
 let v=((w>>s)&31) as u8;if (1..=29).contains(&v){Some(v)}else{None}
}
fn put(buf:&mut [u8],r:usize,v:u8)->bool{
 if buf.len()!=BYTES||r>=N||!(1..=29).contains(&v){return false}
 let b=r*5/8;let s=r*5%8;
 let mut w=buf[b] as u16;if s>3{w|=(buf[b+1] as u16)<<8;}
 w=(w&!(31u16<<s))|((v as u16)<<s);
 buf[b]=w as u8;if s>3{buf[b+1]=(w>>8) as u8;}true
}
#[test]
fn exhaustive_addresses(){
 let mut b=vec![0;BYTES];for r in 0..N{assert!(put(&mut b,r,29));}
 for r in 0..N{
 for v in 1..=29{assert!(put(&mut b,r,v));assert_eq!(get(&b,r),Some(v));if r>0{assert_eq!(get(&b,r-1),Some(29));}if r+1<N{assert_eq!(get(&b,r+1),Some(29));}}
 for v in [0,30,31]{assert!(!put(&mut b,r,v));assert_eq!(get(&b,r),Some(29));}
 }
 assert_eq!(get(&b,N),None);assert!(!put(&mut b,N,1));assert_eq!(get(&b[..BYTES-1],0),None);
}
#[test]
fn reconstruct_all_boundaries(){
 let mut b=vec![0;BYTES];for r in 0..N{assert!(put(&mut b,r,(r%29+1) as u8));}
 for j in 0..=28{let a:Vec<_>=(0..N).filter(|&r|get(&b,r).unwrap()>j).collect();let expected:Vec<_>=(0..N).filter(|&r|r%29+1>j as usize).collect();assert_eq!(a,expected);}
}
