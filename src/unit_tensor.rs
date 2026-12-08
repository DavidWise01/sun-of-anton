//! INTERLEAVE-003: one native nested body with one periodic vector.
// Integer phase is canonical; floating point projection is display-only.
pub const PERIOD:u16=360;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Vector { phase:u16 }
impl Vector {
 pub fn phase(&self)->u16{self.phase}
 pub fn components(&self)->[f64;3]{let a=f64::from(self.phase).to_radians();[a.sin(),a.cos(),0.0]}
 pub fn origin(&self)->[i32;3]{[0;3]}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Voxel{pub vector:Vector}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Vogel{pub voxel:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Lattice{pub vogel:Vogel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Matrix{pub lattice:Lattice}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Row{pub matrix:Matrix}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct UnitTensor{row:Row}
impl Default for UnitTensor{fn default()->Self{Self::new(0).unwrap()}}
impl UnitTensor{
 pub fn new(phase:u16)->Option<Self>{
  if phase>=PERIOD{return None}
  Some(Self{row:Row{matrix:Matrix{lattice:Lattice{vogel:Vogel{voxel:Voxel{vector:Vector{phase}}}}}}})
 }
 pub fn row(&self)->&Row{&self.row}
 pub fn vector(&self)->&Vector{&self.row.matrix.lattice.vogel.voxel.vector}
 pub fn rotate(&mut self,delta:i32){let phase=(i32::from(self.vector().phase)+delta.rem_euclid(i32::from(PERIOD))).rem_euclid(i32::from(PERIOD)) as u16;*self=Self::new(phase).unwrap();}
 pub fn snapshot(&self)->[u8;10]{let mut raw=[0;10];raw[..8].copy_from_slice(b"UNITTN03");raw[8..].copy_from_slice(&self.vector().phase.to_be_bytes());raw}
 pub fn restore(raw:&[u8])->Option<Self>{if raw.len()!=10||&raw[..8]!=b"UNITTN03"{return None}Self::new(u16::from_be_bytes(raw[8..].try_into().ok()?))}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn all_phases_and_inverse(){
  let mut t=UnitTensor::default();
  for p in 0..PERIOD{
   assert_eq!(t.vector().phase(),p);
   assert_eq!(t.vector().origin(),[0;3]);
   let v=t.vector().components();assert!((v.iter().map(|x|x*x).sum::<f64>()-1.0).abs()<1e-12);
   assert_eq!(UnitTensor::restore(&t.snapshot()),Some(t));
   let mut inverse=t;inverse.rotate(1);inverse.rotate(-1);assert_eq!(inverse,t);
   t.rotate(1);
  }
  assert_eq!(t,UnitTensor::default());
  t.rotate(i32::MAX);t.rotate(-i32::MAX);assert_eq!(t,UnitTensor::default());
  t.rotate(i32::MIN);assert_eq!(i32::from(t.vector().phase()),i32::MIN.rem_euclid(360));
 }
 #[test]fn exact_canonical_domain(){
  let mut accepted=0;
  for p in 0..=u16::MAX{
   let mut b=UnitTensor::default().snapshot();b[8..].copy_from_slice(&p.to_be_bytes());
   assert_eq!(UnitTensor::restore(&b).is_some(),p<PERIOD);
   if UnitTensor::restore(&b).is_some(){accepted+=1;}
  }
  assert_eq!(accepted,360);
  let b=UnitTensor::default().snapshot();for i in 0..10{assert!(UnitTensor::restore(&b[..i]).is_none())}
  for i in 0..8{for bit in 0..8{let mut bad=b;bad[i]^=1<<bit;assert!(UnitTensor::restore(&bad).is_none())}}
 }
}

// INTERLEAVE-004: three canonical Euler parameters, one vector.
// Parameter addition is not arbitrary SO(3) composition.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AxialPhase([u16;3]);
impl AxialPhase{
 pub fn new(p:[u16;3])->Option<Self>{if p.iter().any(|&v|v>=PERIOD){return None}Some(Self(p))}
 pub fn phases(&self)->[u16;3]{self.0}
 pub fn rotate(&mut self,delta:[i32;3]){for(i,p) in self.0.iter_mut().enumerate(){*p=(i32::from(*p)+delta[i].rem_euclid(360)).rem_euclid(360) as u16;}}
 pub fn origin(&self)->[i32;3]{[0;3]}
 pub fn components(&self)->[f64;3]{
  // Active right-handed Rz(-gamma) Ry(beta) Rx(alpha) applied to +Y.
  let [a,b,c]=self.0.map(|v|f64::from(v).to_radians());
  let (sa,ca)=a.sin_cos();let (sb,cb)=b.sin_cos();let (sc,cc)=c.sin_cos();
  [cc*sb*sa+sc*ca,-sc*sb*sa+cc*ca,cb*sa]
 }
 pub fn snapshot(&self)->[u8;14]{let mut b=[0;14];b[..8].copy_from_slice(b"UNITAX04");for(i,p)in self.0.iter().enumerate(){b[8+2*i..10+2*i].copy_from_slice(&p.to_be_bytes())}b}
 pub fn restore(b:&[u8])->Option<Self>{if b.len()!=14||&b[..8]!=b"UNITAX04"{return None}Self::new(std::array::from_fn(|i|u16::from_be_bytes([b[8+2*i],b[9+2*i]])))}
 pub fn inherit(unit:&UnitTensor)->Self{Self([0,0,unit.vector().phase()])}
}
// The generic hierarchy fixes cardinality: a single axial state at the leaf.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialVoxel{pub vector:AxialPhase}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialVogel{pub voxel:AxialVoxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialLattice{pub vogel:AxialVogel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialMatrix{pub lattice:AxialLattice}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialRow{pub matrix:AxialMatrix}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AxialTensor{row:AxialRow}
impl AxialTensor{
 pub fn new(p:[u16;3])->Option<Self>{Some(Self{row:AxialRow{matrix:AxialMatrix{lattice:AxialLattice{vogel:AxialVogel{voxel:AxialVoxel{vector:AxialPhase::new(p)?}}}}}})}
 pub fn vector(&self)->&AxialPhase{&self.row.matrix.lattice.vogel.voxel.vector}
 pub fn rotate(&mut self,d:[i32;3]){self.row.matrix.lattice.vogel.voxel.vector.rotate(d)}
 pub fn snapshot(&self)->[u8;14]{self.vector().snapshot()}
 pub fn restore(b:&[u8])->Option<Self>{Self::new(AxialPhase::restore(b)?.phases())}
}
#[cfg(test)]
mod axial_tests{
 use super::*;
 #[test]fn inherited_plane_and_rotation(){
  for p in 0..360{
   let unit=UnitTensor::new(p).unwrap();let a=AxialPhase::inherit(&unit);
   assert_eq!(a.components(),unit.vector().components());
   let mut t=AxialTensor::new([p,p,p]).unwrap();let before=t.snapshot();
   assert_eq!(AxialTensor::restore(&before),Some(t));
   t.rotate([1,-1,360]);t.rotate([-1,1,-360]);assert_eq!(t.snapshot(),before);
   assert_eq!(t.vector().origin(),[0;3]);
  }
 }
 #[test]fn pairwise_axial_norm(){
  for a in 0..360{for b in 0..360{for p in [[a,b,0],[a,0,b],[0,a,b],[a,b,(a+b)%360]]{
   let v=AxialPhase::new(p).unwrap().components();
   assert!((v.iter().map(|x|x*x).sum::<f64>()-1.0).abs()<1e-12);
  }}}
 }
 #[test]fn field_domain_and_format(){
  let base=AxialTensor::new([0;3]).unwrap().snapshot();
  for i in 0..3{for p in 0..=u16::MAX{let mut b=base;b[8+2*i..10+2*i].copy_from_slice(&p.to_be_bytes());assert_eq!(AxialTensor::restore(&b).is_some(),p<360);}}
  for i in 0..14{assert!(AxialTensor::restore(&base[..i]).is_none())}
  for i in 0..8{for bit in 0..8{let mut b=base;b[i]^=1<<bit;assert!(AxialTensor::restore(&b).is_none())}}
  let mut a=AxialTensor::new([0;3]).unwrap();a.rotate([i32::MIN,i32::MAX,-1]);assert_eq!(a.vector().phases(),[i32::MIN.rem_euclid(360) as u16,i32::MAX.rem_euclid(360) as u16,359]);
 }
}
