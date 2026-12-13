// INTERFERENCE-027: exact simultaneous conjugacy of ordered S8 tuples.
type P=[u8;8];
const I:P=[0,1,2,3,4,5,6,7];
fn inv(a:P)->P{let mut b=I;for i in 0..8{b[a[i] as usize]=i as u8;}b}
fn mul(a:P,b:P)->P{b.map(|x|a[x as usize])}
fn decode(mut n:usize)->P{let mut pool=I.to_vec();let mut p=I;for (i,w) in [5040,720,120,24,6,2,1,1].into_iter().enumerate(){p[i]=pool.remove(n/w);n%=w;}p}
fn conjugate(f:&[P;28],g:P)->[P;28]{let h=inv(g);f.map(|p|mul(mul(g,p),h))}
fn canonical(f:&[P;28])->[P;28]{let mut best=*f;for n in 0..40320{let candidate=conjugate(f,decode(n));if candidate<best{best=candidate;}}best}
#[test]
fn joint_identity(){let f=std::array::from_fn(|i|decode((i*7919+123)%40320));let c=canonical(&f);assert_eq!(canonical(&c),c);for n in [0,1,137,5040,20160,40319]{assert_eq!(canonical(&conjugate(&f,decode(n))),c);}}
#[test]
fn individual_classes_are_insufficient(){let mut a=[I;28];let mut b=a;let mut x=I;x.swap(0,1);let mut y=I;y.swap(2,3);a[0]=x;a[1]=x;b[0]=x;b[1]=y;assert_ne!(canonical(&a),canonical(&b));}
