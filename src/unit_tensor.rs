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

// INTERLEAVE-005: composed unit quaternions; numerical state, not exact arithmetic.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quaternion([f64;4]);
impl Quaternion{
 pub fn identity()->Self{Self([1.,0.,0.,0.])}
 pub fn new(mut q:[f64;4])->Option<Self>{
  if q.iter().any(|x|!x.is_finite()){return None}
  let scale=q.iter().fold(0.0_f64,|m,x|m.max(x.abs()));
  if scale==0.0{return None}
  for x in &mut q{*x/=scale}
  let norm=q.iter().map(|x|x*x).sum::<f64>().sqrt();
  for x in &mut q{*x/=norm}
  if q.iter().find(|&&x|x!=0.0).copied()?<0.0{for x in &mut q{*x= -*x}}
  for x in &mut q{if *x==0.0{*x=0.0}}
  Some(Self(q))
 }
 pub fn components(&self)->[f64;4]{self.0}
 pub fn axis(axis:usize,degrees:i32)->Option<Self>{
  if axis>=3{return None}
  let a=f64::from(degrees.rem_euclid(360)).to_radians()*0.5;
  let mut q=[0.;4];q[0]=a.cos();q[axis+1]=a.sin()*if axis==2{-1.}else{1.};Self::new(q)
 }
 pub fn compose(&self,rhs:&Self)->Self{
  let [w,x,y,z]=self.0;let [a,b,c,d]=rhs.0;
  Self::new([w*a-x*b-y*c-z*d,w*b+x*a+y*d-z*c,w*c-x*d+y*a+z*b,w*d+x*c-y*b+z*a]).unwrap()
 }
 pub fn inverse(&self)->Self{let [w,x,y,z]=self.0;Self::new([w,-x,-y,-z]).unwrap()}
 pub fn vector(&self)->[f64;3]{let [w,x,y,z]=self.0;[2.*(x*y-w*z),1.-2.*(x*x+z*z),2.*(y*z+w*x)]}
 pub fn origin(&self)->[i32;3]{[0;3]}
 pub fn inherit(p:&AxialPhase)->Self{let [a,b,c]=p.phases();Self::axis(2,i32::from(c)).unwrap().compose(&Self::axis(1,i32::from(b)).unwrap()).compose(&Self::axis(0,i32::from(a)).unwrap())}
}
// Exactly one leaf; generic wrappers preserve the seven nested unities.
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionVoxel{pub vector:Quaternion}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionVogel{pub voxel:QuaternionVoxel}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionLattice{pub vogel:QuaternionVogel}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionMatrix{pub lattice:QuaternionLattice}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionRow{pub matrix:QuaternionMatrix}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct QuaternionTensor{row:QuaternionRow}
impl QuaternionTensor{
 pub fn new(q:Quaternion)->Self{Self{row:QuaternionRow{matrix:QuaternionMatrix{lattice:QuaternionLattice{vogel:QuaternionVogel{voxel:QuaternionVoxel{vector:q}}}}}}}
 pub fn vector(&self)->&Quaternion{&self.row.matrix.lattice.vogel.voxel.vector}
 pub fn rotate(&mut self,axis:usize,degrees:i32)->Option<()>{let step=Quaternion::axis(axis,degrees)?;*self=Self::new(step.compose(self.vector()));Some(())}
}
#[cfg(test)]
mod quaternion_tests{
 use super::*;
 fn near(a:[f64;3],b:[f64;3]){for i in 0..3{assert!((a[i]-b[i]).abs()<1e-12)}}
 #[test]fn inheritance_and_norm(){
  for a in 0..360{for b in 0..360{for p in [[a,b,0],[a,0,b],[0,a,b],[a,b,(a+b)%360]]{
   let phase=AxialPhase::new(p).unwrap();let q=Quaternion::inherit(&phase);
   near(q.vector(),phase.components());let v=q.vector();assert!((v.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);
  }}}
 }
 #[test]fn inverse_and_noncommutativity(){
  for k in 0..3{for a in 0..360{let q=Quaternion::axis(k,a).unwrap();near(q.compose(&q.inverse()).vector(),[0.,1.,0.]);}}
  let x=Quaternion::axis(0,90).unwrap();let z=Quaternion::axis(2,90).unwrap();
  near(z.compose(&x).vector(),[0.,0.,1.]);near(x.compose(&z).vector(),[1.,0.,0.]);
  let mut t=QuaternionTensor::new(Quaternion::identity());
  for _ in 0..360{t.rotate(2,1).unwrap()}near(t.vector().vector(),[0.,1.,0.]);
  assert_eq!(t.vector().origin(),[0;3]);assert!(t.rotate(3,90).is_none());
 }
 #[test]fn sign_and_invalid_inputs(){
  assert_eq!(Quaternion::new([1.,2.,3.,4.]),Quaternion::new([-1.,-2.,-3.,-4.]));
  assert!(Quaternion::new([0.;4]).is_none());assert!(Quaternion::new([f64::NAN,0.,0.,0.]).is_none());
  assert!(Quaternion::new([f64::INFINITY,0.,0.,0.]).is_none());
  assert!(Quaternion::new([f64::MAX;4]).is_some());assert!(Quaternion::new([f64::MIN_POSITIVE;4]).is_some());
 }
}

// INTERLEAVE-006: exact ordered integer instructions; numerical replay only.
pub const ROTATION_CAPACITY:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RotationInstruction{axis:u8,degrees:u16}
impl RotationInstruction{
 pub fn new(axis:u8,degrees:i32)->Option<Self>{if axis>=3{return None}Some(Self{axis,degrees:degrees.rem_euclid(360) as u16})}
 pub fn bytes(&self)->[u8;3]{let [a,b]=self.degrees.to_be_bytes();[self.axis,a,b]}
 pub fn decode(b:&[u8])->Option<Self>{if b.len()!=3||b[0]>=3{return None}let degrees=u16::from_be_bytes([b[1],b[2]]);if degrees>=360{return None}Some(Self{axis:b[0],degrees})}
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct RotationRegister{instructions:Vec<RotationInstruction>}
impl RotationRegister{
 pub fn len(&self)->usize{self.instructions.len()}
 pub fn is_empty(&self)->bool{self.instructions.is_empty()}
 pub fn append(&mut self,axis:u8,degrees:i32)->Option<()>{if self.len()>=ROTATION_CAPACITY{return None}self.instructions.push(RotationInstruction::new(axis,degrees)?);Some(())}
 pub fn snapshot(&self)->Vec<u8>{let mut b=Vec::with_capacity(10+3*self.len());b.extend_from_slice(b"UNITRT06");b.extend_from_slice(&(self.len() as u16).to_be_bytes());for i in &self.instructions{b.extend_from_slice(&i.bytes())}b}
 pub fn restore(b:&[u8])->Option<Self>{
  if b.len()<10||&b[..8]!=b"UNITRT06"{return None}
  let n=u16::from_be_bytes([b[8],b[9]]) as usize;
  if n>ROTATION_CAPACITY||b.len()!=10+3*n{return None}
  let instructions=b[10..].chunks_exact(3).map(RotationInstruction::decode).collect::<Option<Vec<_>>>()?;
  Some(Self{instructions})
 }
 pub fn replay(&self)->QuaternionTensor{let mut t=QuaternionTensor::new(Quaternion::identity());for i in &self.instructions{t.rotate(i.axis as usize,i.degrees as i32).unwrap()}t}
}
#[cfg(test)]
mod rotation_register_tests{
 use super::*;
 #[test]fn exhaustive_instruction_domain(){
  let mut accepted=0;
  for axis in 0..=u8::MAX{for degrees in 0..=u16::MAX{
   let [a,b]=degrees.to_be_bytes();let raw=[axis,a,b];let result=RotationInstruction::decode(&raw);
   assert_eq!(result.is_some(),axis<3&&degrees<360);
   if let Some(i)=result{assert_eq!(i.bytes(),raw);accepted+=1}
  }}
  assert_eq!(accepted,1080);
 }
 #[test]fn capacity_and_replay(){
  let mut r=RotationRegister::default();let mut expected=QuaternionTensor::new(Quaternion::identity());
  for i in 0..ROTATION_CAPACITY{
   let axis=(i%3) as u8;let degrees=(i as i32)*17-8000;
   r.append(axis,degrees).unwrap();expected.rotate(axis as usize,degrees).unwrap();
   let raw=r.snapshot();assert_eq!(RotationRegister::restore(&raw).unwrap(),r);
  }
  assert_eq!(r.snapshot().len(),3082);assert_eq!(r.replay(),expected);
  let raw=r.snapshot();assert!(r.append(0,1).is_none());assert_eq!(r.snapshot(),raw);
  for n in 0..raw.len(){assert!(RotationRegister::restore(&raw[..n]).is_none())}
  let mut extra=raw.clone();extra.push(0);assert!(RotationRegister::restore(&extra).is_none());
  for i in 0..8{for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;assert!(RotationRegister::restore(&bad).is_none())}}
 }
 #[test]fn order_and_atomic_denial(){
  let mut a=RotationRegister::default();let mut b=a.clone();
  a.append(0,90).unwrap();a.append(2,90).unwrap();b.append(2,90).unwrap();b.append(0,90).unwrap();
  assert_ne!(a.snapshot(),b.snapshot());let x=a.replay().vector().vector();let y=b.replay().vector().vector();
  assert!((x[2]-1.).abs()<1e-12&&(y[0]-1.).abs()<1e-12);
  let old=a.clone();assert!(a.append(3,90).is_none());assert_eq!(a,old);
  assert_eq!(RotationInstruction::new(2,-15).unwrap().bytes(),[2,1,89]);
  assert_eq!(RotationRegister::restore(&RotationRegister::default().snapshot()),Some(RotationRegister::default()));
 }
}

// INTERLEAVE-007: domain-separated commitments over exact instruction ancestry.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RotationCommitment{register:RotationRegister,head:[u8;32]}
impl Default for RotationCommitment{fn default()->Self{Self{register:RotationRegister::default(),head:Self::genesis()}}}
impl RotationCommitment{
 pub fn genesis()->[u8;32]{crate::digest(b"SOA/ROTATION/007/GENESIS")}
 fn step(prior:[u8;32],ordinal:u16,instruction:RotationInstruction)->[u8;32]{
  use sha2::{Digest,Sha256};
  let mut h=Sha256::new();h.update(b"SOA/ROTATION/007/STEP\0");h.update(prior);h.update(ordinal.to_be_bytes());h.update(instruction.bytes());h.finalize().into()
 }
 pub fn head(&self)->[u8;32]{self.head}
 pub fn register(&self)->&RotationRegister{&self.register}
 pub fn qualify(register:RotationRegister)->Self{
  let mut head=Self::genesis();
  for (i,instruction) in register.instructions.iter().enumerate(){head=Self::step(head,(i+1) as u16,*instruction)}
  Self{register,head}
 }
 pub fn append(&mut self,expected:[u8;32],axis:u8,degrees:i32)->Option<[u8;32]>{
  if expected!=self.head{return None}
  let instruction=RotationInstruction::new(axis,degrees)?;
  if self.register.len()>=ROTATION_CAPACITY{return None}
  let head=Self::step(self.head,(self.register.len()+1) as u16,instruction);
  self.register.instructions.push(instruction);self.head=head;Some(head)
 }
 pub fn snapshot(&self)->Vec<u8>{let mut b=self.register.snapshot();b.extend_from_slice(&self.head);b}
 pub fn restore(raw:&[u8],expected:[u8;32])->Option<Self>{
  if raw.len()<42||raw.len()>3114{return None}
  let (body,head)=raw.split_at(raw.len()-32);
  if head!=expected.as_slice(){return None}
  let result=Self::qualify(RotationRegister::restore(body)?);
  if result.head!=expected{return None}Some(result)
 }
}
#[cfg(test)]
mod rotation_commitment_tests{
 use super::*;
 #[test]fn capacity_and_historical_parity(){
  let mut r=RotationCommitment::default();let genesis=r.head();
  for n in 0..ROTATION_CAPACITY{
   let old=r.head();let head=r.append(old,(n%3) as u8,(n as i32)*17-8000).unwrap();
   assert_ne!(old,head);assert_eq!(RotationCommitment::qualify(r.register().clone()).head(),head);
   assert_eq!(RotationCommitment::restore(&r.snapshot(),head),Some(r.clone()));
  }
  let frozen=r.clone();assert!(r.append(r.head(),0,1).is_none());assert_eq!(r,frozen);
  assert!(RotationCommitment::restore(&r.snapshot(),genesis).is_none());assert_eq!(r.snapshot().len(),3114);
 }
 #[test]fn exhaustive_frozen_mutations(){
  let mut r=RotationCommitment::default();
  for n in 0..ROTATION_CAPACITY{r.append(r.head(),(n%3) as u8,n as i32).unwrap();}
  let raw=r.snapshot();let head=r.head();
  for i in 0..raw.len(){for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;assert!(RotationCommitment::restore(&bad,head).is_none())}assert!(RotationCommitment::restore(&raw[..i],head).is_none())}
  assert_eq!(RotationCommitment::restore(&raw,head),Some(r));
 }
 #[test]fn distinct_history_and_stale_denial(){
  let mut a=RotationCommitment::default();let mut b=a.clone();let g=a.head();
  a.append(g,0,90).unwrap();let old=a.clone();assert!(a.append(g,2,90).is_none());assert_eq!(a,old);
  a.append(a.head(),2,90).unwrap();b.append(g,2,90).unwrap();b.append(b.head(),0,90).unwrap();assert_ne!(a.head(),b.head());
  let mut cycle=RotationCommitment::default();for _ in 0..360{cycle.append(cycle.head(),2,1).unwrap();}
  assert_ne!(cycle.head(),g);let v=cycle.register().replay().vector().vector();assert!((v[1]-1.).abs()<1e-12);
  assert_eq!(RotationCommitment::restore(&RotationCommitment::default().snapshot(),g),Some(RotationCommitment::default()));
 }
}

// INTERLEAVE-008: local cooperating-writer atomic publication on Unix.
#[cfg(unix)]
pub mod rotation_archive{
 use super::*;
 use std::{fs::{self,File,OpenOptions},io::{self,Read,Write},path::Path};
 pub const RECORD_SIZE:usize=77;
 fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"rotation archive identity")}
 fn sync(p:&Path)->io::Result<()>{File::open(p)?.sync_all()}
 fn inspect_inner(p:&Path,expected:[u8;32],locked:bool)->io::Result<RotationCommitment>{
  let mut names=Vec::new();
  for e in fs::read_dir(p)?{let e=e?;let name=e.file_name().into_string().map_err(|_|invalid())?;if locked&&name=="writer.lock"{continue}if !e.file_type()?.is_file(){return Err(invalid())}names.push(name);if names.len()>ROTATION_CAPACITY{return Err(invalid())}}
  names.sort();let mut r=RotationCommitment::default();
  for (i,name) in names.iter().enumerate(){
   if *name!=format!("{:04}.rot",i+1){return Err(invalid())}
   let mut b=Vec::new();File::open(p.join(name))?.take((RECORD_SIZE+1) as u64).read_to_end(&mut b)?;
   if b.len()!=RECORD_SIZE||&b[..8]!=b"UNITAR08"||b[8..10]!=((i+1) as u16).to_be_bytes()||b[10..42]!=r.head(){return Err(invalid())}
   let instruction=RotationInstruction::decode(&b[42..45]).ok_or_else(invalid)?;
   let head=r.append(r.head(),instruction.axis,i32::from(instruction.degrees)).ok_or_else(invalid)?;
   if b[45..77]!=head{return Err(invalid())}
  }
  if r.head()!=expected{return Err(invalid())}Ok(r)
 }
 pub fn inspect(p:&Path,expected:[u8;32])->io::Result<RotationCommitment>{inspect_inner(p,expected,false)}
 pub fn append(p:&Path,expected:[u8;32],axis:u8,degrees:i32)->io::Result<[u8;32]>{
  append_with_boundary(p,expected,axis,degrees,|_|{})
 }
 fn append_with_boundary(p:&Path,expected:[u8;32],axis:u8,degrees:i32,mut boundary:impl FnMut(u8))->io::Result<[u8;32]>{
  let lock=p.join("writer.lock");let stage=p.join("staged");
  let _lock=OpenOptions::new().write(true).create_new(true).open(&lock)?;
  // Once staging begins, failures retain both stage and lock for manual assessment.
  let mut staged=false;
  let result=(||{
   sync(p)?;boundary(1);
   let mut r=inspect_inner(p,expected,true)?;
   let instruction=RotationInstruction::new(axis,degrees).ok_or_else(invalid)?;
   let head=r.append(expected,axis,degrees).ok_or_else(invalid)?;
   let n=r.register().len();let target=p.join(format!("{:04}.rot",n));
   let mut b=Vec::with_capacity(RECORD_SIZE);b.extend_from_slice(b"UNITAR08");b.extend_from_slice(&(n as u16).to_be_bytes());b.extend_from_slice(&expected);b.extend_from_slice(&instruction.bytes());b.extend_from_slice(&head);
   let mut file=OpenOptions::new().write(true).create_new(true).open(&stage)?;staged=true;
   file.write_all(&b)?;file.sync_all()?;sync(p)?;boundary(2);fs::hard_link(&stage,&target)?;sync(p)?;boundary(3);
   let mut actual=Vec::new();File::open(&target)?.take((RECORD_SIZE+1) as u64).read_to_end(&mut actual)?;
   if actual!=b{return Err(invalid())}
   boundary(4);fs::remove_file(&stage)?;sync(p)?;boundary(5);staged=false;Ok(head)
  })();
  if !staged{fs::remove_file(lock)?;sync(p)?}if result.is_ok(){boundary(6)}result
 }
 // INTERLEAVE-010: kernel-backed exclusive guard on a separate archive domain.
 // Linux flock is released by the kernel when the last owning descriptor closes.
 // All writers and recovery callers must use this guard; legacy callers are not compatible.
 #[cfg(target_os="linux")]
 pub mod guarded {
  use super::*;
  use std::os::fd::AsRawFd;
  extern "C" { fn flock(fd:std::os::raw::c_int,operation:std::os::raw::c_int)->std::os::raw::c_int; }
  pub struct Guard{_file:File,path:std::path::PathBuf}
  impl Guard{
   pub fn acquire(root:&Path)->io::Result<Self>{
    let root=root.canonicalize()?;
    let file=OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.join("rotation.guard"))?;
    if unsafe{flock(file.as_raw_fd(),2|4)}!=0{return Err(io::Error::last_os_error())}
    let path=root.join("journal");
    if !fs::symlink_metadata(&path)?.file_type().is_dir(){return Err(invalid())}
    Ok(Self{_file:file,path})
   }
   pub fn append(&self,expected:[u8;32],axis:u8,degrees:i32)->io::Result<[u8;32]>{super::append(&self.path,expected,axis,degrees)}
   pub fn inspect(&self,expected:[u8;32])->io::Result<RotationCommitment>{super::inspect(&self.path,expected)}
   pub fn observe(&self,prior:[u8;32],successor:[u8;32])->io::Result<Recovery>{observe_recovery(&self.path,prior,successor)}
   // Exclusive guard establishes absence of another cooperating guard holder,
   // not proof of historical PID identity or permission against hostile writers.
   // INTERLEAVE-012: explicit administrative cleanup, never a rotation.
   pub fn reconcile_lock_only(&mut self,expected:[u8;32])->io::Result<[u8;32]>{
    let p=&self.path;
    if self.observe(expected,expected)?!=Recovery::LockOnly{return Err(invalid())}
    let before=inspect_inner(p,expected,true)?;
    let lock=p.join("writer.lock");
    let metadata=fs::symlink_metadata(&lock)?;
    if !metadata.file_type().is_file()||metadata.len()!=0{return Err(invalid())}
    fs::remove_file(&lock)?;sync(p)?;
    if self.inspect(expected)?!=before{return Err(invalid())}
    Ok(expected)
   }
   pub fn recover(&self,prior:[u8;32],successor:[u8;32])->io::Result<[u8;32]>{
    let p=&self.path;let state=self.observe(prior,successor)?;
    if !matches!(state,Recovery::Prepared|Recovery::Published){return Err(invalid())}
    let stage=p.join("staged");let raw=read_record(&stage)?;
    let n=u16::from_be_bytes([raw[8],raw[9]]);
    let target=p.join(format!("{:04}.rot",n));
    if state==Recovery::Prepared{File::open(&stage)?.sync_all()?;fs::hard_link(&stage,&target)?;sync(p)?;}
    if read_record(&target)?!=raw||self.observe(prior,successor)?!=Recovery::Published{return Err(invalid())}
    fs::remove_file(&stage)?;sync(p)?;fs::remove_file(p.join("writer.lock"))?;sync(p)?;
    self.inspect(successor)?;Ok(successor)
   }
  }
  // INTERLEAVE-011: terminate a real subprocess inside the same append path.
  #[cfg(test)]
  #[test]
  fn interruption_child(){
   let Ok(root)=std::env::var("SOA_ROTATION_011_ROOT") else{return};
   let point:u8=std::env::var("SOA_ROTATION_011_POINT").unwrap().parse().unwrap();
   let guard=Guard::acquire(Path::new(&root)).unwrap();
   let g=RotationCommitment::genesis();
   let _=super::append_with_boundary(&guard.path,g,2,15,|n|{
    if n==point{std::process::exit(71)}
   });
   panic!("expected interruption boundary not reached");
  }
  #[cfg(test)]
  #[test]
  fn actual_process_interruption(){
   use std::process::Command;
   let g=RotationCommitment::genesis();let mut expected=RotationCommitment::default();let head=expected.append(g,2,15).unwrap();
   for point in 1..=6{
    let root=std::env::temp_dir().join(format!("soa-rotation-011-{}-{:?}-{}",std::process::id(),std::thread::current().id(),point));
    fs::create_dir(&root).unwrap();let p=root.join("journal");fs::create_dir(&p).unwrap();
    let status=Command::new(std::env::current_exe().unwrap())
     .args(["--exact","unit_tensor::rotation_archive::guarded::interruption_child","--nocapture"])
     .env("SOA_ROTATION_011_ROOT",&root).env("SOA_ROTATION_011_POINT",point.to_string()).status().unwrap();
    assert_eq!(status.code(),Some(71),"boundary {}",point);
    let mut guard=Guard::acquire(&root).unwrap();
    match point{
     1=>{assert_eq!(guard.observe(g,head).unwrap(),Recovery::LockOnly);assert!(guard.recover(g,head).is_err());assert!(guard.reconcile_lock_only(head).is_err());assert_eq!(guard.reconcile_lock_only(g).unwrap(),g);assert!(guard.inspect(g).unwrap().register().is_empty());assert!(guard.reconcile_lock_only(g).is_err());}
     2|3|4=>{
      assert_eq!(guard.observe(g,head).unwrap(),if point==2{Recovery::Prepared}else{Recovery::Published});
      let raw=fs::read(p.join("staged")).unwrap();
      assert_eq!(guard.recover(g,head).unwrap(),head);
      assert_eq!(fs::read(p.join("0001.rot")).unwrap(),raw);
      assert_eq!(guard.inspect(head).unwrap(),expected);
     }
     5=>{assert_eq!(guard.observe(head,head).unwrap(),Recovery::LockOnly);assert!(guard.recover(g,head).is_err());let raw=fs::read(p.join("0001.rot")).unwrap();assert!(guard.reconcile_lock_only(g).is_err());assert_eq!(guard.reconcile_lock_only(head).unwrap(),head);assert_eq!(fs::read(p.join("0001.rot")).unwrap(),raw);assert_eq!(guard.inspect(head).unwrap(),expected);assert!(guard.reconcile_lock_only(head).is_err());}
     6=>{assert_eq!(guard.observe(head,head).unwrap(),Recovery::Clean);assert_eq!(guard.inspect(head).unwrap(),expected);}
     _=>unreachable!()
    }
    drop(guard);fs::remove_dir_all(root).unwrap();
   }
  }
  #[cfg(test)]
  #[test]
  fn lock_only_reconciliation_denials(){
   let root=std::env::temp_dir().join(format!("soa-rotation-012-{}-{:?}",std::process::id(),std::thread::current().id()));
   fs::create_dir(&root).unwrap();let p=root.join("journal");fs::create_dir(&p).unwrap();
   let mut guard=Guard::acquire(&root).unwrap();let g=RotationCommitment::genesis();
   let head=guard.append(g,0,90).unwrap();let target=p.join("0001.rot");let raw=fs::read(&target).unwrap();
   let lock=p.join("writer.lock");let stage=p.join("staged");
   assert!(guard.reconcile_lock_only(head).is_err());
   fs::write(&lock,b"unknown owner metadata").unwrap();assert!(guard.reconcile_lock_only(head).is_err());assert_eq!(fs::read(&lock).unwrap(),b"unknown owner metadata");
   fs::write(&lock,b"").unwrap();fs::write(&stage,b"partial").unwrap();assert!(guard.reconcile_lock_only(head).is_err());assert_eq!(fs::read(&stage).unwrap(),b"partial");fs::remove_file(&stage).unwrap();
   for i in 0..RECORD_SIZE{
    for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;fs::write(&target,&bad).unwrap();assert!(guard.reconcile_lock_only(head).is_err());assert!(lock.exists());assert_eq!(fs::read(&target).unwrap(),bad);}
    fs::write(&target,&raw[..i]).unwrap();assert!(guard.reconcile_lock_only(head).is_err());assert!(lock.exists());
   }
   fs::write(&target,&raw).unwrap();assert!(guard.reconcile_lock_only(g).is_err());assert!(lock.exists());
   assert_eq!(guard.reconcile_lock_only(head).unwrap(),head);assert_eq!(fs::read(&target).unwrap(),raw);
   assert!(guard.reconcile_lock_only(head).is_err());assert_eq!(guard.inspect(head).unwrap().register().len(),1);
   drop(guard);fs::remove_dir_all(root).unwrap();
  }
  #[cfg(test)]
  #[test]
  fn guarded_recovery(){
   let root=std::env::temp_dir().join(format!("soa-rotation-010-{}-{:?}",std::process::id(),std::thread::current().id()));
   fs::create_dir(&root).unwrap();let p=root.join("journal");fs::create_dir(&p).unwrap();
   let g=RotationCommitment::genesis();let guard=Guard::acquire(&root).unwrap();
   assert!(Guard::acquire(&root).is_err());
   let h1=guard.append(g,0,90).unwrap();let h2=guard.append(h1,2,15).unwrap();
   let target=p.join("0002.rot");let stage=p.join("staged");
   let raw=fs::read(&target).unwrap();fs::rename(&target,&stage).unwrap();fs::write(p.join("writer.lock"),b"").unwrap();
   drop(guard);let guard=Guard::acquire(&root).unwrap();
   assert!(guard.recover(h1,g).is_err());assert_eq!(fs::read(&stage).unwrap(),raw);
   assert_eq!(guard.recover(h1,h2).unwrap(),h2);assert_eq!(fs::read(&target).unwrap(),raw);
   assert!(guard.recover(h1,h2).is_err());
   fs::hard_link(&target,&stage).unwrap();fs::write(p.join("writer.lock"),b"").unwrap();
   assert_eq!(guard.recover(h1,h2).unwrap(),h2);
   assert_eq!(guard.inspect(h2).unwrap().register().len(),2);
   drop(guard);fs::remove_dir_all(root).unwrap();
  }
 }
 // INTERLEAVE-009: read-only recovery classification, never reclaim a live lock.
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]
 pub enum Recovery{Clean,Prepared,Published,LockOnly}
 pub fn observe_recovery(p:&Path,prior:[u8;32],successor:[u8;32])->io::Result<Recovery>{
  // Requires a quiescent directory; no mutation or ownership claim.
  let mut names=Vec::new();let mut lock=false;let mut stage=false;
  for e in fs::read_dir(p)?{let e=e?;if !e.file_type()?.is_file(){return Err(invalid())}
   let name=e.file_name().into_string().map_err(|_|invalid())?;
   match name.as_str(){"writer.lock"=>lock=true,"staged"=>stage=true,_=>names.push(name)}
   if names.len()>ROTATION_CAPACITY{return Err(invalid())}
  }
  names.sort();let mut r=RotationCommitment::default();let mut last=Vec::new();let mut last_prior=r.head();
  for(i,name)in names.iter().enumerate(){
   if *name!=format!("{:04}.rot",i+1){return Err(invalid())}
   let b=read_record(&p.join(name))?;last_prior=r.head();r=validate_record(r,&b)?;last=b;
  }
  if !stage{
   if r.head()!=prior{return Err(invalid())}
   return Ok(if lock{Recovery::LockOnly}else{Recovery::Clean})
  }
  if !lock||prior==successor{return Err(invalid())}
  let b=read_record(&p.join("staged"))?;
  if r.head()==prior{
   let next=validate_record(r,&b)?;
   if next.head()!=successor{return Err(invalid())}return Ok(Recovery::Prepared)
  }
  if r.head()==successor&&last_prior==prior&&b==last{return Ok(Recovery::Published)}
  Err(invalid())
 }
 fn read_record(p:&Path)->io::Result<Vec<u8>>{
  let mut b=Vec::new();File::open(p)?.take((RECORD_SIZE+1) as u64).read_to_end(&mut b)?;
  if b.len()!=RECORD_SIZE{return Err(invalid())}Ok(b)
 }
 fn validate_record(mut r:RotationCommitment,b:&[u8])->io::Result<RotationCommitment>{
  if b.len()!=RECORD_SIZE||&b[..8]!=b"UNITAR08"||b[8..10]!=((r.register().len()+1) as u16).to_be_bytes()||b[10..42]!=r.head(){return Err(invalid())}
  let i=RotationInstruction::decode(&b[42..45]).ok_or_else(invalid)?;
  let head=r.append(r.head(),i.axis,i32::from(i.degrees)).ok_or_else(invalid)?;
  if b[45..77]!=head{return Err(invalid())}Ok(r)
 }
 #[cfg(test)]
 #[test]
 fn recovery_observation(){
  let p=std::env::temp_dir().join(format!("soa-rotation-009-{}-{:?}",std::process::id(),std::thread::current().id()));
  fs::create_dir(&p).unwrap();let g=RotationCommitment::genesis();
  let h1=append(&p,g,0,90).unwrap();let h2=append(&p,h1,2,15).unwrap();
  let target=p.join("0002.rot");let stage=p.join("staged");let lock=p.join("writer.lock");
  let raw=fs::read(&target).unwrap();fs::rename(&target,&stage).unwrap();fs::write(&lock,b"").unwrap();
  assert_eq!(observe_recovery(&p,h1,h2).unwrap(),Recovery::Prepared);
  for i in 0..77{for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&stage,&b).unwrap();assert!(observe_recovery(&p,h1,h2).is_err());assert_eq!(fs::read(&stage).unwrap(),b)}
   fs::write(&stage,&raw[..i]).unwrap();assert!(observe_recovery(&p,h1,h2).is_err());}
  fs::write(&stage,&raw).unwrap();assert!(observe_recovery(&p,h1,g).is_err());
  fs::hard_link(&stage,&target).unwrap();assert_eq!(observe_recovery(&p,h1,h2).unwrap(),Recovery::Published);
  assert_eq!(fs::read(&stage).unwrap(),raw);assert_eq!(fs::read(&target).unwrap(),raw);
  fs::remove_file(&stage).unwrap();assert_eq!(observe_recovery(&p,h2,h2).unwrap(),Recovery::LockOnly);
  fs::remove_file(&lock).unwrap();assert_eq!(observe_recovery(&p,h2,h2).unwrap(),Recovery::Clean);
  assert_eq!(inspect(&p,h2).unwrap().register().len(),2);fs::remove_dir_all(p).unwrap();
 }
 #[cfg(test)]
 mod tests{
  use super::*;
  #[test]fn reopen_and_adversarial_records(){
   let p=std::env::temp_dir().join(format!("soa-rotation-008-{}-{:?}",std::process::id(),std::thread::current().id()));
   fs::create_dir(&p).unwrap();
   let g=RotationCommitment::genesis();let h1=append(&p,g,0,90).unwrap();let h2=append(&p,h1,2,-15).unwrap();
   let mut expected=RotationCommitment::default();expected.append(g,0,90).unwrap();expected.append(h1,2,-15).unwrap();
   assert_eq!(inspect(&p,h2).unwrap(),expected);assert!(append(&p,h1,1,1).is_err());
   let target=p.join("0002.rot");let raw=fs::read(&target).unwrap();assert_eq!(raw.len(),77);
   for i in 0..77{for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&target,b).unwrap();assert!(inspect(&p,h2).is_err())}fs::write(&target,&raw[..i]).unwrap();assert!(inspect(&p,h2).is_err())}
   fs::write(&target,&raw).unwrap();fs::write(p.join("staged"),b"interrupted").unwrap();assert!(append(&p,h2,1,1).is_err());assert_eq!(fs::read(p.join("staged")).unwrap(),b"interrupted");
   fs::remove_file(p.join("staged")).unwrap();fs::write(p.join("writer.lock"),b"").unwrap();assert!(append(&p,h2,1,1).is_err());fs::remove_file(p.join("writer.lock")).unwrap();
   assert_eq!(inspect(&p,h2).unwrap(),expected);fs::remove_dir_all(p).unwrap();
  }
 }
}
