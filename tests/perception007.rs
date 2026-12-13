// PERCEPTION-007: fourfold read-only self reflection around an immutable core.
// Shadow is an explicit visibility mask; unknown is not a zero observation.
type Grid=[i8;9];
fn rotate(a:Grid)->Grid{std::array::from_fn(|i|a[(2-i%3)*3+i/3])}
fn mirror(a:Grid)->Grid{std::array::from_fn(|i|a[i/3*3+2-i%3])}
fn inverse(a:Grid)->Grid{std::array::from_fn(|i|if i==4{a[i]}else{-a[i]})}
fn shadow(a:Grid,mask:u16)->[Option<i8>;9]{std::array::from_fn(|i|if i==4||mask&(1<<i)!=0{Some(a[i])}else{None})}
fn four(mut a:Grid)->[Grid;4]{std::array::from_fn(|_|{let b=a;a=rotate(a);b})}
#[test]
fn exhaustive_reflection_laws(){for mut n in 0..6561{let mut a=[0;9];for i in 0..9{if i!=4{a[i]=(n%3) as i8-1;n/=3;}}a[4]=1;
let r=four(a);assert_eq!(rotate(r[3]),a);assert_eq!(mirror(mirror(a)),a);assert_eq!(inverse(inverse(a)),a);assert_eq!(mirror(rotate(mirror(a))),r[3]);assert_eq!(inverse(rotate(a)),rotate(inverse(a)));assert_eq!(inverse(mirror(a)),mirror(inverse(a)));for b in r{assert_eq!(b[4],a[4]);assert_eq!(inverse(b)[4],a[4]);assert_eq!(mirror(b)[4],a[4]);}}}
#[test]
fn shadow_preserves_unknown(){let a=[-1,0,1,1,1,-1,0,-1,1];for mask in 0..512{let b=shadow(a,mask);for i in 0..9{assert_eq!(b[i],if i==4||mask&(1<<i)!=0{Some(a[i])}else{None});}}}
