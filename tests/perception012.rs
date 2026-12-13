// Symbolic identity labels, separate from physical QCD color.
const DOMAINS:[[&str;3];3]=[["R","B","G"],["O","P","Y"],["WT","BK","GY"]];
type Mat=[[i32;3];3];
fn mul(a:Mat,b:Mat)->Mat{std::array::from_fn(|i|std::array::from_fn(|j|(0..3).map(|k|a[i][k]*b[k][j]).sum()))}
fn transpose(a:Mat)->Mat{std::array::from_fn(|i|std::array::from_fn(|j|a[j][i]))}
fn trace(a:Mat)->i32{(0..3).map(|i|a[i][i]).sum()}
fn basis(i:usize,j:usize)->Mat{std::array::from_fn(|r|std::array::from_fn(|c|i32::from(r==i&&c==j)))}
fn sub(a:Mat,b:Mat)->Mat{std::array::from_fn(|i|std::array::from_fn(|j|a[i][j]-b[i][j]))}
#[test]fn identity_labels(){let mut labels=std::collections::BTreeSet::new();for d in DOMAINS{for c in d{assert!(labels.insert(c));}}assert_eq!(labels.len(),9);}
#[test]fn color_anticolor_pairing(){for i in 0..3{for j in 0..3{let e=basis(i,j);assert_eq!(transpose(e),basis(j,i));assert_eq!(trace(e),i32::from(i==j));for k in 0..3{for l in 0..3{assert_eq!(mul(e,basis(k,l)),if j==k{basis(i,l)}else{[[0;3];3]});}}}}}
#[test]fn singlet_octet_split(){let id=[[1,0,0],[0,1,0],[0,0,1]];for i in 0..3{for j in 0..3{let a=basis(i,j);let t=trace(a);let oct=sub(a.map(|r|r.map(|x|3*x)),id.map(|r|r.map(|x|t*x)));assert_eq!(trace(oct),0);}}}
