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
