type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
fn mul(a:P,b:P)->P { b.map(|x|a[x as usize]) }
fn inv(a:P)->P {let mut b=I;for i in 0..8{b[a[i] as usize]=i as u8;}b}
fn perm(seed:&mut u64)->P {let mut p=I;for i in (1..8).rev(){*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);p.swap(i,(*seed>>32) as usize%(i+1));}p}
fn basis(q:&[[P;9];9])->[[P;9];9]{let mut f=[[I;9];9];for a in 1..9{for b in a+1..9{f[a][b]=mul(mul(q[0][a],q[a][b]),q[b][0]);f[b][a]=inv(f[a][b]);}}f}
#[test]
fn reconstruction_and_flatness(){let mut seed=25u64;
for k in 0..256 {let mut q=[[I;9];9];let v:[P;9]=std::array::from_fn(|_|perm(&mut seed));
for a in 0..9{for b in a+1..9{q[a][b]=if k%2==0{mul(v[a],inv(v[b]))}else{perm(&mut seed)};q[b][a]=inv(q[a][b]);}}
let f=basis(&q);for a in 0..9{for b in 0..9{assert_eq!(q[a][b],mul(mul(q[a][0],f[a][b]),q[0][b]));}}
let mut flat=true;for a in 0..9{for b in a+1..9{for c in b+1..9{flat &= mul(mul(q[a][b],q[b][c]),q[c][a])==I;}}}
assert_eq!(flat,f.iter().flatten().all(|p|*p==I));}}
#[test]
fn every_single_edge_mutation_detected(){for a in 0..9{for b in a+1..9{let mut q=[[I;9];9];let mut p=I;p.swap(0,1);q[a][b]=p;q[b][a]=p;assert!(!basis(&q).iter().flatten().all(|x|*x==I));}}}
