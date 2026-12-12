// INTERFERENCE-026R: permutation conjugacy and gauge covariance.
type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
fn mul(a:P,b:P)->P{b.map(|x|a[x as usize])}
fn inv(a:P)->P{let mut b=I;for i in 0..8{b[a[i] as usize]=i as u8;}b}
fn signature(p:P)->[u8;8]{let mut seen=[false;8];let mut out=[0;8];for i in 0..8{if seen[i]{continue}let mut j=i;let mut n=0;while !seen[j]{seen[j]=true;n+=1;j=p[j] as usize;}out[n-1]+=1;}out}
fn decode(mut n:usize)->P{let mut pool=I.to_vec();let mut p=I;for (i,w) in [5040,720,120,24,6,2,1,1].into_iter().enumerate(){p[i]=pool.remove(n/w);n%=w;}p}
fn loop3(q:&[[P;9];9],a:usize,b:usize,c:usize)->P{mul(mul(q[a][b],q[b][c]),q[c][a])}
#[test]
fn exhaustive_classes(){let mut classes=std::collections::BTreeSet::new();for rank in 0..40320{let p=decode(rank);let s=signature(p);assert_eq!(s.iter().enumerate().map(|(i,&c)|(i+1)*c as usize).sum::<usize>(),8);classes.insert(s);for j in 0..7{let mut g=I;g.swap(j,j+1);assert_eq!(s,signature(mul(mul(g,p),inv(g))));}}assert_eq!(classes.len(),22);}
#[test]
fn network_gauge_covariance(){for k in 0..256usize{let mut q=[[I;9];9];let mut qp=q;let g:[P;9]=std::array::from_fn(|i|decode((k*1777+i*7919)%40320));for a in 0..9{for b in a+1..9{q[a][b]=decode((k*3011+a*137+b*7919)%40320);q[b][a]=inv(q[a][b]);qp[a][b]=mul(mul(g[a],q[a][b]),inv(g[b]));qp[b][a]=inv(qp[a][b]);}}for a in 0..9{for b in a+1..9{for c in b+1..9{let p=loop3(&q,a,b,c);let p2=loop3(&qp,a,b,c);assert_eq!(p2,mul(mul(g[a],p),inv(g[a])));assert_eq!(signature(p),signature(p2));}}}}}
