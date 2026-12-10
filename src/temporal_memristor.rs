//! Temporal memristor-inspired digital model; not an electronic device.
//! Three append-only lanes advance in one atomic in-memory cycle.
use sha2::{Digest,Sha256};
pub const CAPACITY:usize=1024;
pub const RECORD_BYTES:usize=162;
fn hash(parts:&[&[u8]])->[u8;32]{let mut h=Sha256::new();for p in parts{h.update(p)}h.finalize().into()}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Cycle{pub section:u16,pub prior:[u8;32],pub observation:[u8;32],pub past:[u8;32],pub present:[u8;32],pub future:[u8;32]}
impl Cycle{
 fn build(section:u16,prior:[u8;32],observation:[u8;32])->Self{
  let n=section.to_be_bytes();
  let past=hash(&[b"SOA/MEMRISTOR/001/READ\0",&n,&prior]);
  let present=hash(&[b"SOA/MEMRISTOR/001/LIVE\0",&n,&past,&observation]);
  let future=hash(&[b"SOA/MEMRISTOR/001/WRITE\0",&n,&present,&prior]);
  Self{section,prior,observation,past,present,future}
 }
 fn encode(&self,out:&mut Vec<u8>){out.extend_from_slice(&self.section.to_be_bytes());for v in [self.prior,self.observation,self.past,self.present,self.future]{out.extend_from_slice(&v)}}
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TemporalMemristor{history:Vec<Cycle>}
impl TemporalMemristor{
 pub fn genesis()->[u8;32]{hash(&[b"SOA/MEMRISTOR/001/GENESIS"])}
 pub fn history(&self)->&[Cycle]{&self.history}
 pub fn head(&self)->[u8;32]{self.history.last().map_or_else(Self::genesis,|r|r.future)}
 pub fn append(&mut self,expected:[u8;32],observation:[u8;32])->Option<&Cycle>{
  if expected!=self.head()||self.history.len()>=CAPACITY{return None}
  let next=Cycle::build((self.history.len()+1) as u16,expected,observation);
  self.history.push(next);self.history.last()
 }
 pub fn snapshot(&self)->Vec<u8>{let mut b=b"SOAMEM01".to_vec();b.extend_from_slice(&(self.history.len() as u16).to_be_bytes());for r in &self.history{r.encode(&mut b)}b}
 pub fn restore(raw:&[u8],expected:[u8;32])->Option<Self>{
  if raw.len()<10||&raw[..8]!=b"SOAMEM01"{return None}
  let n=u16::from_be_bytes([raw[8],raw[9]]) as usize;
  if n>CAPACITY||raw.len()!=10+n*RECORD_BYTES{return None}
  let mut result=Self::default();
  for b in raw[10..].chunks_exact(RECORD_BYTES){
   let mut canonical=Vec::new();let prior=result.head();
   result.append(prior,b[34..66].try_into().ok()?)?.encode(&mut canonical);
   if canonical!=b{return None}
  }
  if result.head()!=expected{return None}Some(result)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn append_only_cycles(){
  let mut r=TemporalMemristor::default();
  for i in 0..CAPACITY{
   let before=r.snapshot();let head=r.head();
   let c=r.append(head,[7;32]).unwrap();assert_eq!(c.section as usize,i+1);assert_eq!(c.prior,head);
   assert_eq!(&r.snapshot()[10..before.len()],&before[10..]);
  }
  let raw=r.snapshot();let head=r.head();assert_eq!(raw.len(),165898);
  assert_eq!(TemporalMemristor::restore(&raw,head),Some(r.clone()));
  assert!(r.append(head,[9;32]).is_none());assert_eq!(r.snapshot(),raw);
 }
 #[test]fn stale_and_mutated_history(){
  let mut r=TemporalMemristor::default();let g=r.head();
  r.append(g,[1;32]).unwrap();let h=r.head();assert!(r.append(g,[2;32]).is_none());
  r.append(h,[2;32]).unwrap();let raw=r.snapshot();let head=r.head();
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;assert!(TemporalMemristor::restore(&b,head).is_none())}assert!(TemporalMemristor::restore(&raw[..i],head).is_none())}
  assert!(TemporalMemristor::restore(&raw,h).is_none());assert_eq!(TemporalMemristor::restore(&raw,head),Some(r));
 }
}

// MEMRISTOR-002: explicit civil UTC coordinates and unsigned cyclic angle.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Chronometric([u16;9]);
impl Chronometric{
 pub fn new(v:[u16;9])->Option<Self>{
  let [y,m,d,h,min,s,deg,arcmin,arcsec]=v;
  if y==0||y>9999||m==0||m>12{return None}
  let leap=y%4==0&&(y%100!=0||y%400==0);
  let days=match m{2=>if leap{29}else{28},4|6|9|11=>30,_=>31};
  if d==0||d>days||h>=24||min>=60||s>=60||deg>=360||arcmin>=60||arcsec>=60{return None}
  Some(Self(v))
 }
 pub fn fields(&self)->[u16;9]{self.0}
 pub fn bytes(&self)->[u8;18]{let mut b=[0;18];for(i,v)in self.0.iter().enumerate(){b[i*2..i*2+2].copy_from_slice(&v.to_be_bytes())}b}
 pub fn restore(b:&[u8])->Option<Self>{if b.len()!=18{return None}let mut v=[0;9];for(i,c)in b.chunks_exact(2).enumerate(){v[i]=u16::from_be_bytes([c[0],c[1]])}Self::new(v)}
 pub fn arcseconds(&self)->u32{u32::from(self.0[6])*3600+u32::from(self.0[7])*60+u32::from(self.0[8])}
 pub fn phase(&self)->u16{self.0[3]/8}
 pub fn tick(&self)->u16{self.0[3]*15+self.0[4]/4}
 pub fn observation(&self,payload:[u8;32])->[u8;32]{hash(&[b"SOA/CHRONOMETRIC/002\0",&self.bytes(),&payload])}
}
// Exact 4D unit hypercube; its 3D shadow is a numerical projection.
pub const NESTED_SEED:[u8;8]=[2,1,4,3,2,1,2,1];
pub fn tesseract_vertex(index:u8)->Option<[i8;4]>{if index>=16{return None}Some(std::array::from_fn(|k|if index&(1<<k)==0{-1}else{1}))}
pub fn tesseract_edges()->Vec<(u8,u8)>{let mut edges=Vec::new();for i in 0u8..16{for k in 0..4{let j=i^(1<<k);if i<j{edges.push((i,j))}}}edges}
pub fn shadow(index:u8)->Option<[f64;3]>{let [x,y,z,w]=tesseract_vertex(index)?;let scale=2.0/(3.0-f64::from(w));Some([f64::from(x)*scale,f64::from(y)*scale,f64::from(z)*scale])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Vector{angle:u32}
impl Vector{pub fn from_clock(t:Chronometric)->Self{Self{angle:t.arcseconds()}}pub fn arcseconds(&self)->u32{self.angle}pub fn components(&self)->[f64;3]{let a=f64::from(self.angle)*std::f64::consts::TAU/1296000.0;[a.sin(),a.cos(),0.0]}pub fn origin(&self)->[i8;4]{[0;4]}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Voxel{pub vector:Vector}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Vogel{pub voxel:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct HypercubeShadow{pub vogel:Vogel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Tesseract{pub shadow:HypercubeShadow}
impl Tesseract{pub fn new(t:Chronometric)->Self{Self{shadow:HypercubeShadow{vogel:Vogel{voxel:Voxel{vector:Vector::from_clock(t)}}}}}}
#[cfg(test)]
mod chronometric_tests{
 use super::*;
 #[test]fn calendar_clock_and_angle(){
  let base=[2000,2,29,23,59,59,359,59,59];let t=Chronometric::new(base).unwrap();
  assert_eq!(t.arcseconds(),1295999);assert_eq!(t.tick(),359);assert_eq!(t.phase(),2);assert_eq!(Chronometric::restore(&t.bytes()),Some(t));
  for (k,value) in [(0,0),(0,10000),(1,13),(2,30),(3,24),(4,60),(5,60),(6,360),(7,60),(8,60)]{let mut v=base;v[k]=value;assert!(Chronometric::new(v).is_none())}
  let mut v=base;v[0]=1900;assert!(Chronometric::new(v).is_none());
  for n in 0..18{assert!(Chronometric::restore(&t.bytes()[..n]).is_none())}
  for h in 0..24{for m in 0..60{let mut v=base;v[3]=h;v[4]=m;let c=Chronometric::new(v).unwrap();assert_eq!(c.tick(),h*15+m/4);assert_eq!(c.phase(),h/8)}}
 }
 #[test]fn tesseract_and_temporal_binding(){
  let edges=tesseract_edges();assert_eq!(edges.len(),32);
  for i in 0..16{assert_eq!(edges.iter().filter(|&&(a,b)|a==i||b==i).count(),4);assert!(shadow(i).unwrap().iter().all(|v|v.is_finite()))}
  for (a,b)in edges{assert_eq!((a^b).count_ones(),1)}
  assert!(tesseract_vertex(16).is_none());
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
  let b=Chronometric::new([2026,12,9,0,0,1,0,0,0]).unwrap();
  assert_ne!(a.observation([0;32]),b.observation([0;32]));
  let mut r=TemporalMemristor::default();r.append(r.head(),a.observation([0;32])).unwrap();r.append(r.head(),b.observation([0;32])).unwrap();assert_eq!(r.history().len(),2);
  let v=Tesseract::new(a).shadow.vogel.voxel.vector;assert_eq!(v.origin(),[0;4]);assert_eq!(v.components(),[0.,1.,0.]);
 }
}

// MEMRISTOR-003: retain original coordinates and payload digest; independent cyclic angle.
pub const CHRONO_RECORD_BYTES:usize=180;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ChronoRecord{pub coordinate:Chronometric,pub payload:[u8;32],pub cycle:Cycle}
impl ChronoRecord{
 fn encode(&self,out:&mut Vec<u8>){
  out.extend_from_slice(&self.cycle.section.to_be_bytes());out.extend_from_slice(&self.coordinate.bytes());
  for v in [self.payload,self.cycle.prior,self.cycle.past,self.cycle.present,self.cycle.future]{out.extend_from_slice(&v)}
 }
}
impl Chronometric{
 pub fn rotate_arcseconds(self,delta:i64)->Self{
  let a=(i64::from(self.arcseconds())+delta.rem_euclid(1296000)).rem_euclid(1296000) as u32;
  let mut v=self.fields();v[6]=(a/3600) as u16;v[7]=(a/60%60) as u16;v[8]=(a%60) as u16;Self(v)
 }
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct ChronoArchive{records:Vec<ChronoRecord>}
impl ChronoArchive{
 pub fn genesis()->[u8;32]{hash(&[b"SOA/CHRONOARCHIVE/003/GENESIS"])}
 pub fn head(&self)->[u8;32]{self.records.last().map_or_else(Self::genesis,|r|r.cycle.future)}
 pub fn records(&self)->&[ChronoRecord]{&self.records}
 pub fn append(&mut self,expected:[u8;32],coordinate:Chronometric,payload:[u8;32])->Option<&ChronoRecord>{
  if expected!=self.head()||self.records.len()>=CAPACITY{return None}
  if let Some(last)=self.records.last(){if coordinate.0[..6]<last.coordinate.0[..6]{return None}}
  let cycle=Cycle::build((self.records.len()+1) as u16,expected,coordinate.observation(payload));
  self.records.push(ChronoRecord{coordinate,payload,cycle});self.records.last()
 }
 pub fn snapshot(&self)->Vec<u8>{let mut b=b"SOACHR03".to_vec();b.extend_from_slice(&(self.records.len() as u16).to_be_bytes());for r in &self.records{r.encode(&mut b)}b}
 pub fn restore(raw:&[u8],expected:[u8;32])->Option<Self>{
  if raw.len()<10||&raw[..8]!=b"SOACHR03"{return None}
  let n=u16::from_be_bytes([raw[8],raw[9]]) as usize;
  if n>CAPACITY||raw.len()!=10+n*CHRONO_RECORD_BYTES{return None}
  let mut result=Self::default();
  for b in raw[10..].chunks_exact(CHRONO_RECORD_BYTES){
   let t=Chronometric::restore(&b[2..20])?;let payload=b[20..52].try_into().ok()?;
   let mut canonical=Vec::new();result.append(result.head(),t,payload)?.encode(&mut canonical);
   if canonical!=b{return None}
  }
  if result.head()!=expected{return None}Some(result)
 }
}
#[cfg(test)]
mod chrono_archive_tests{
 use super::*;
 #[test]fn full_arcsecond_domain(){
  let t=Chronometric::new([2026,12,9,23,59,59,0,0,0]).unwrap();
  for a in 0..1296000i64{
   let v=t.rotate_arcseconds(a);assert_eq!(v.arcseconds(),a as u32);
   assert_eq!(v.rotate_arcseconds(1).arcseconds(),((a+1)%1296000) as u32);
   assert_eq!(v.rotate_arcseconds(-a),t);
  }
  assert_eq!(t.rotate_arcseconds(i64::MIN).arcseconds(),i64::MIN.rem_euclid(1296000) as u32);
 }
 #[test]fn original_history_and_mutations(){
  let mut r=ChronoArchive::default();let t=Chronometric::new([2026,12,9,23,59,59,359,59,59]).unwrap();
  let next=Chronometric::new([2026,12,10,0,0,0,0,0,0]).unwrap();
  r.append(r.head(),t,[7;32]).unwrap();r.append(r.head(),t.rotate_arcseconds(1),[8;32]).unwrap();r.append(r.head(),next,[9;32]).unwrap();
  let raw=r.snapshot();let head=r.head();
  assert!(r.append(head,t,[1;32]).is_none());assert_eq!(r.snapshot(),raw);
  assert!(r.append(ChronoArchive::genesis(),next,[1;32]).is_none());
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;assert!(ChronoArchive::restore(&b,head).is_none())}assert!(ChronoArchive::restore(&raw[..i],head).is_none())}
  assert_eq!(ChronoArchive::restore(&raw,head),Some(r.clone()));
  for i in 3..CAPACITY{r.append(r.head(),next.rotate_arcseconds(i as i64),[1;32]).unwrap();}
  let full=r.snapshot();assert_eq!(full.len(),184330);assert_eq!(&full[10..raw.len()],&raw[10..]);
  assert_eq!(ChronoArchive::restore(&full,r.head()),Some(r.clone()));assert!(r.append(r.head(),next,[0;32]).is_none());
 }
}

// MEMRISTOR-004: one spherical instance; deterministic catalog of exact digest identities.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CatalogEntry{pub payload:[u8;32],pub first:u16,pub occurrences:u16}
pub fn consolidate(archive:&ChronoArchive)->Vec<CatalogEntry>{
 let mut map=std::collections::BTreeMap::<[u8;32],CatalogEntry>::new();
 for r in archive.records(){
  let entry=map.entry(r.payload).or_insert(CatalogEntry{payload:r.payload,first:r.cycle.section,occurrences:0});
  entry.occurrences+=1;
 }
 map.into_values().collect()
}
pub struct SphericalSoa{archive:ChronoArchive,geometry:Tesseract,catalog:Vec<CatalogEntry>}
impl SphericalSoa{
 pub fn new(coordinate:Chronometric)->Self{Self{archive:ChronoArchive::default(),geometry:Tesseract::new(coordinate),catalog:Vec::new()}}
 pub fn archive(&self)->&ChronoArchive{&self.archive}
 pub fn geometry(&self)->&Tesseract{&self.geometry}
 pub fn catalog(&self)->&[CatalogEntry]{&self.catalog}
 pub fn append(&mut self,expected:[u8;32],coordinate:Chronometric,payload:[u8;32])->Option<[u8;32]>{
  self.archive.append(expected,coordinate,payload)?;
  self.geometry=Tesseract::new(coordinate);
  // Only repair-phase observations refresh the derived catalog.
  if coordinate.phase()==2{self.catalog=consolidate(&self.archive)}
  Some(self.archive.head())
 }
 pub fn shell(latitude:f64,longitude:f64)->Option<[f64;3]>{
  if !latitude.is_finite()||!longitude.is_finite()||latitude.abs()>std::f64::consts::FRAC_PI_2{return None}
  Some([latitude.cos()*longitude.cos(),latitude.cos()*longitude.sin(),latitude.sin()])
 }
}
#[cfg(test)]
mod spherical_tests{
 use super::*;
 #[test]fn shell_and_catalog(){
  for i in -90..=90{for j in 0..360{let p=SphericalSoa::shell((i as f64).to_radians(),(j as f64).to_radians()).unwrap();assert!((p.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);}}
  assert!(SphericalSoa::shell(f64::NAN,0.).is_none());
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
  let b=Chronometric::new([2026,12,9,8,0,0,0,0,0]).unwrap();
  let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
  let mut s=SphericalSoa::new(a);for t in [a,b,c]{s.append(s.archive().head(),t,[7;32]).unwrap();}
  assert_eq!(s.archive().records().len(),3);assert_eq!(s.catalog(),&[CatalogEntry{payload:[7;32],first:1,occurrences:3}]);
  assert_eq!(s.geometry().shadow.vogel.voxel.vector.arcseconds(),3600);
  let raw=s.archive().snapshot();assert!(s.append(s.archive().head(),a,[9;32]).is_none());assert_eq!(s.archive().snapshot(),raw);
 }
}

// MEMRISTOR-005: reconstruct the last repair catalog, not a premature waking catalog.
impl SphericalSoa{
 pub fn restore(initial:Chronometric,raw:&[u8],expected:[u8;32])->Option<Self>{
  let archive=ChronoArchive::restore(raw,expected)?;
  let mut result=Self::new(initial);
  for r in archive.records(){result.append(result.archive.head(),r.coordinate,r.payload)?;}
  if result.archive!=archive{return None}Some(result)
 }
 pub fn catalog_section(&self)->u16{
  self.archive.records().iter().rev().find(|r|r.coordinate.phase()==2).map_or(0,|r|r.cycle.section)
 }
 pub fn catalog_receipt(&self)->Vec<u8>{
  let mut raw=b"SOACAT05".to_vec();
  let section=self.catalog_section();
  raw.extend_from_slice(&section.to_be_bytes());
  let repair_head=if section==0{ChronoArchive::genesis()}else{self.archive.records()[usize::from(section)-1].cycle.future};
  raw.extend_from_slice(&repair_head);
  raw.extend_from_slice(&(self.catalog.len() as u16).to_be_bytes());
  for entry in &self.catalog{raw.extend_from_slice(&entry.payload);raw.extend_from_slice(&entry.first.to_be_bytes());raw.extend_from_slice(&entry.occurrences.to_be_bytes());}
  raw
 }
 pub fn verify_catalog_receipt(&self,raw:&[u8])->bool{self.catalog_receipt()==raw}
}
#[cfg(test)]
mod homeostasis_tests{
 use super::*;
 #[test]fn waking_suffix_and_repair_inheritance(){
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
  let b=Chronometric::new([2026,12,9,8,0,0,1,0,0]).unwrap();
  let c=Chronometric::new([2026,12,9,16,0,0,2,0,0]).unwrap();
  let next=Chronometric::new([2026,12,10,0,0,0,3,0,0]).unwrap();
  let mut s=SphericalSoa::new(a);
  assert_eq!(s.catalog_section(),0);assert_eq!(s.catalog_receipt().len(),44);
  for(t,p)in [(a,[1;32]),(b,[2;32]),(c,[1;32])]{s.append(s.archive.head(),t,p).unwrap();}
  let receipt=s.catalog_receipt();assert_eq!(receipt.len(),116);assert_eq!(s.catalog_section(),3);
  s.append(s.archive.head(),next,[3;32]).unwrap();assert_eq!(s.catalog_receipt(),receipt);
  let raw=s.archive.snapshot();let restored=SphericalSoa::restore(a,&raw,s.archive.head()).unwrap();
  assert_eq!(restored.catalog(),s.catalog());assert_eq!(restored.geometry(),s.geometry());assert_eq!(restored.catalog_receipt(),receipt);
  for i in 0..receipt.len(){for bit in 0..8{let mut bad=receipt.clone();bad[i]^=1<<bit;assert!(!restored.verify_catalog_receipt(&bad));}assert!(!restored.verify_catalog_receipt(&receipt[..i]));}
  assert!(SphericalSoa::restore(a,&raw,ChronoArchive::genesis()).is_none());
  let repair=Chronometric::new([2026,12,10,16,0,0,4,0,0]).unwrap();
  s.append(s.archive.head(),repair,[3;32]).unwrap();assert_eq!(s.catalog_section(),5);
  assert_eq!(s.catalog().len(),3);assert!(!s.verify_catalog_receipt(&receipt));
  assert_eq!(s.catalog().iter().map(|e|usize::from(e.occurrences)).sum::<usize>(),5);
  assert_eq!(SphericalSoa::restore(a,&s.archive.snapshot(),s.archive.head()).unwrap().catalog_receipt(),s.catalog_receipt());
 }
}

// MEMRISTOR-006: compact append-only repair commitments and verified snapshot export.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RepairLink{pub section:u16,pub previous:[u8;32],pub catalog:[u8;32],pub head:[u8;32]}
pub struct RepairArchive{sphere:SphericalSoa,initial:Chronometric,links:Vec<RepairLink>}
impl RepairArchive{
 pub fn new(initial:Chronometric)->Self{Self{sphere:SphericalSoa::new(initial),initial,links:Vec::new()}}
 pub fn genesis(initial:Chronometric)->[u8;32]{hash(&[b"SOA/REPAIR/006/GENESIS\0",&initial.bytes()])}
 pub fn head(&self)->[u8;32]{self.links.last().map_or_else(||Self::genesis(self.initial),|r|r.head)}
 pub fn sphere(&self)->&SphericalSoa{&self.sphere}
 pub fn links(&self)->&[RepairLink]{&self.links}
 pub fn append(&mut self,source:[u8;32],repair:[u8;32],coordinate:Chronometric,payload:[u8;32])->Option<()>{
  if repair!=self.head(){return None}
  self.sphere.append(source,coordinate,payload)?;
  if coordinate.phase()==2{
   let section=self.sphere.catalog_section();let catalog=hash(&[b"SOA/REPAIR/006/CATALOG\0",&self.sphere.catalog_receipt()]);
   let head=hash(&[b"SOA/REPAIR/006/STEP\0",&repair,&section.to_be_bytes(),&catalog]);
   self.links.push(RepairLink{section,previous:repair,catalog,head});
  }
  Some(())
 }
 pub fn snapshot(&self)->Vec<u8>{
  let source=self.sphere.archive.snapshot();let mut b=b"SOAREP06".to_vec();
  b.extend_from_slice(&self.initial.bytes());b.extend_from_slice(&(source.len() as u32).to_be_bytes());b.extend_from_slice(&source);
  b.extend_from_slice(&(self.links.len() as u16).to_be_bytes());
  for r in &self.links{b.extend_from_slice(&r.section.to_be_bytes());for v in [r.previous,r.catalog,r.head]{b.extend_from_slice(&v)}}
  b
 }
 pub fn commitment(&self)->[u8;32]{hash(&[b"SOA/REPAIR/006/ENVELOPE\0",&self.snapshot()])}
 pub fn restore(raw:&[u8],source:[u8;32],repair:[u8;32],expected:[u8;32])->Option<Self>{
  if raw.len()<42||raw.len()>284714||&raw[..8]!=b"SOAREP06"{return None}
  if hash(&[b"SOA/REPAIR/006/ENVELOPE\0",raw])!=expected{return None}
  let initial=Chronometric::restore(&raw[8..26])?;
  let len=u32::from_be_bytes(raw[26..30].try_into().ok()?) as usize;
  if len<10||len>184330||raw.len()<32+len{return None}
  let archive=ChronoArchive::restore(&raw[30..30+len],source)?;
  let mut result=Self::new(initial);
  for r in archive.records(){result.append(result.sphere.archive.head(),result.head(),r.coordinate,r.payload)?;}
  if result.head()!=repair||result.snapshot()!=raw{return None}Some(result)
 }
}
#[cfg(test)]
mod repair_archive_tests{
 use super::*;
 #[test]fn repair_chain_and_restore(){
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
  let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
  let next=Chronometric::new([2026,12,10,0,0,0,2,0,0]).unwrap();
  let mut r=RepairArchive::new(a);let g=r.head();
  for t in [a,c,c,next]{r.append(r.sphere.archive.head(),r.head(),t,[7;32]).unwrap();}
  assert_eq!(r.links.len(),2);assert_eq!(r.links[0].section,2);assert_eq!(r.links[1].section,3);
  assert_eq!(r.links[0].head,r.links[1].previous);
  let raw=r.snapshot();let source=r.sphere.archive.head();let repair=r.head();let pin=r.commitment();
  assert_eq!(raw.len(),958);
  assert!(r.append(source,g,next,[8;32]).is_none());assert_eq!(r.snapshot(),raw);
  assert_eq!(RepairArchive::restore(&raw,source,repair,pin).unwrap().snapshot(),raw);
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;assert!(RepairArchive::restore(&b,source,repair,pin).is_none());}assert!(RepairArchive::restore(&raw[..i],source,repair,pin).is_none());}
  // Recomputed envelope pin must not authorize a forged repair link.
  let mut bad=raw.clone();let last=bad.len()-1;bad[last]^=1;let forged=hash(&[b"SOA/REPAIR/006/ENVELOPE\0",&bad]);
  assert!(RepairArchive::restore(&bad,source,repair,forged).is_none());
 }
}

// MEMRISTOR-007: immutable local snapshot generations, cooperating Unix writers.
#[cfg(unix)]
pub mod durable {
 use super::*;
 use std::{fs::{self,File,OpenOptions},io::{self,Read,Write},path::Path};
 const MAX:usize=284714;
 fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"spherical archive identity")}
 fn sync(p:&Path)->io::Result<()>{File::open(p)?.sync_all()}
 fn read(p:&Path)->io::Result<Vec<u8>>{let mut b=Vec::new();File::open(p)?.take((MAX+1) as u64).read_to_end(&mut b)?;if b.len()>MAX{return Err(invalid())}Ok(b)}
 fn decode(b:&[u8])->Option<RepairArchive>{
  if b.len()<42||b.len()>MAX{return None}
  let len=u32::from_be_bytes(b[26..30].try_into().ok()?) as usize;
  if len<10||len>184330||b.len()<32+len{return None}
  let initial=Chronometric::restore(&b[8..26])?;
  let n=u16::from_be_bytes(b[38..40].try_into().ok()?) as usize;
  if n>CAPACITY||len!=10+180*n{return None}
  let source=if n==0{ChronoArchive::genesis()}else{b[30+len-32..30+len].try_into().ok()?};
  let count=u16::from_be_bytes(b[30+len..32+len].try_into().ok()?) as usize;
  if count>n||b.len()!=32+len+98*count{return None}
  let repair=if count==0{RepairArchive::genesis(initial)}else{b[b.len()-32..].try_into().ok()?};
  RepairArchive::restore(b,source,repair,hash(&[b"SOA/REPAIR/006/ENVELOPE\0",b]))
 }
 fn scan(p:&Path,initial:Chronometric,expected:[u8;32],locked:bool)->io::Result<RepairArchive>{
  let mut names=Vec::new();for e in fs::read_dir(p)?{let e=e?;let name=e.file_name().into_string().map_err(|_|invalid())?;if locked&&name=="writer.lock"{continue}if !e.file_type()?.is_file(){return Err(invalid())}names.push(name);if names.len()>CAPACITY{return Err(invalid())}}
  names.sort();let mut prior=RepairArchive::new(initial);
  for(i,name)in names.iter().enumerate(){
   if *name!=format!("{:04}.sphere",i+1){return Err(invalid())}
   let raw=read(&p.join(name))?;let next=decode(&raw).ok_or_else(invalid)?;
   if next.initial!=initial||next.sphere.archive.records().len()!=i+1{return Err(invalid())}
   let r=next.sphere.archive.records().last().ok_or_else(invalid)?;
   prior.append(prior.sphere.archive.head(),prior.head(),r.coordinate,r.payload).ok_or_else(invalid)?;
   if prior.snapshot()!=raw{return Err(invalid())}
  }
  if prior.commitment()!=expected{return Err(invalid())}Ok(prior)
 }
 pub fn inspect(p:&Path,initial:Chronometric,expected:[u8;32])->io::Result<RepairArchive>{scan(p,initial,expected,false)}
 pub fn append(p:&Path,initial:Chronometric,expected:[u8;32],coordinate:Chronometric,payload:[u8;32])->io::Result<[u8;32]>{
  let lock=p.join("writer.lock");let stage=p.join("staged");let _guard=OpenOptions::new().write(true).create_new(true).open(&lock)?;
  let mut staged=false;
  let result=(||{
   sync(p)?;let mut next=scan(p,initial,expected,true)?;
   next.append(next.sphere.archive.head(),next.head(),coordinate,payload).ok_or_else(invalid)?;
   let raw=next.snapshot();let target=p.join(format!("{:04}.sphere",next.sphere.archive.records().len()));
   let mut file=OpenOptions::new().write(true).create_new(true).open(&stage)?;staged=true;
   file.write_all(&raw)?;file.sync_all()?;sync(p)?;fs::hard_link(&stage,&target)?;sync(p)?;
   if read(&target)?!=raw{return Err(invalid())}
   fs::remove_file(&stage)?;sync(p)?;staged=false;Ok(next.commitment())
  })();
  if !staged{fs::remove_file(lock)?;sync(p)?;}result
 }
 #[cfg(test)]
 #[test]fn immutable_generations(){
  let p=std::env::temp_dir().join(format!("soa-mem007-{}-{:?}",std::process::id(),std::thread::current().id()));fs::create_dir(&p).unwrap();
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
  let g=RepairArchive::new(a).commitment();let h1=append(&p,a,g,a,[1;32]).unwrap();
  let first=fs::read(p.join("0001.sphere")).unwrap();let h2=append(&p,a,h1,c,[2;32]).unwrap();
  assert_eq!(fs::read(p.join("0001.sphere")).unwrap(),first);assert_eq!(inspect(&p,a,h2).unwrap().links().len(),1);
  assert!(append(&p,a,h1,c,[3;32]).is_err());
  let target=p.join("0002.sphere");let raw=fs::read(&target).unwrap();assert_eq!(raw.len(),500);
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&target,&b).unwrap();assert!(inspect(&p,a,h2).is_err());}fs::write(&target,&raw[..i]).unwrap();assert!(inspect(&p,a,h2).is_err());}
  fs::write(&target,&raw).unwrap();fs::write(p.join("staged"),b"interrupted").unwrap();assert!(append(&p,a,h2,c,[3;32]).is_err());assert_eq!(fs::read(p.join("staged")).unwrap(),b"interrupted");
  fs::remove_file(p.join("staged")).unwrap();assert_eq!(inspect(&p,a,h2).unwrap().commitment(),h2);fs::remove_dir_all(p).unwrap();
 }
}

// MEMRISTOR-008: compact successor journal, independent of full-snapshot archive.
#[cfg(unix)]
pub mod incremental {
 use super::*;
 use std::{fs::{self,File,OpenOptions},io::{self,Read,Write},path::Path};
 pub const RECORD_SIZE:usize=124;
 fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"incremental sphere identity")}
 fn sync(p:&Path)->io::Result<()>{File::open(p)?.sync_all()}
 fn read(p:&Path)->io::Result<Vec<u8>>{let mut b=Vec::new();File::open(p)?.take((RECORD_SIZE+1) as u64).read_to_end(&mut b)?;if b.len()!=RECORD_SIZE{return Err(invalid())}Ok(b)}
 fn prepare(r:&mut RepairArchive,t:Chronometric,payload:[u8;32])->Option<Vec<u8>>{
  let prior=r.commitment();r.append(r.sphere.archive.head(),r.head(),t,payload)?;
  let mut b=b"SOAINC08".to_vec();b.extend_from_slice(&(r.sphere.archive.records().len() as u16).to_be_bytes());b.extend_from_slice(&prior);b.extend_from_slice(&t.bytes());b.extend_from_slice(&payload);b.extend_from_slice(&r.commitment());Some(b)
 }
 fn apply(r:&mut RepairArchive,b:&[u8])->io::Result<()>{
  if b.len()!=RECORD_SIZE{return Err(invalid())}
  let t=Chronometric::restore(&b[42..60]).ok_or_else(invalid)?;
  let payload=b[60..92].try_into().map_err(|_|invalid())?;
  if prepare(r,t,payload).ok_or_else(invalid)?!=b{return Err(invalid())}Ok(())
 }
 fn scan(p:&Path,initial:Chronometric,markers:bool)->io::Result<(RepairArchive,bool,bool,Vec<u8>,[u8;32])>{
  let mut names=Vec::new();let mut lock=false;let mut stage=false;
  for e in fs::read_dir(p)?{let e=e?;if !e.file_type()?.is_file(){return Err(invalid())}let n=e.file_name().into_string().map_err(|_|invalid())?;
   match n.as_str(){"writer.lock" if markers=>lock=true,"staged" if markers=>stage=true,_=>names.push(n)}
   if names.len()>CAPACITY{return Err(invalid())}
  }
  names.sort();let mut r=RepairArchive::new(initial);let mut last=Vec::new();let mut prior=r.commitment();
  for(i,n)in names.iter().enumerate(){if *n!=format!("{:04}.delta",i+1){return Err(invalid())}let b=read(&p.join(n))?;prior=r.commitment();apply(&mut r,&b)?;last=b;}
  Ok((r,lock,stage,last,prior))
 }
 pub fn inspect(p:&Path,initial:Chronometric,expected:[u8;32])->io::Result<RepairArchive>{
  let(r,_,_,_,_)=scan(p,initial,false)?;if r.commitment()!=expected{return Err(invalid())}Ok(r)
 }
 pub fn append(p:&Path,initial:Chronometric,expected:[u8;32],t:Chronometric,payload:[u8;32])->io::Result<[u8;32]>{
  append_with_boundary(p,initial,expected,t,payload,|_|{})
 }
 fn append_with_boundary(p:&Path,initial:Chronometric,expected:[u8;32],t:Chronometric,payload:[u8;32],mut boundary:impl FnMut(u8))->io::Result<[u8;32]>{
  let lock=p.join("writer.lock");let stage=p.join("staged");let _guard=OpenOptions::new().write(true).create_new(true).open(&lock)?;
  let mut staged=false;let result=(||{
   sync(p)?;boundary(1);let(mut r,_,s,_,_)=scan(p,initial,true)?;if s||r.commitment()!=expected{return Err(invalid())}
   let b=prepare(&mut r,t,payload).ok_or_else(invalid)?;let target=p.join(format!("{:04}.delta",r.sphere.archive.records().len()));
   let mut f=OpenOptions::new().write(true).create_new(true).open(&stage)?;staged=true;
   f.write_all(&b)?;f.sync_all()?;sync(p)?;boundary(2);fs::hard_link(&stage,&target)?;sync(p)?;boundary(3);
   if read(&target)?!=b{return Err(invalid())}boundary(4);fs::remove_file(&stage)?;sync(p)?;boundary(5);staged=false;Ok(r.commitment())
  })();if !staged{fs::remove_file(lock)?;sync(p)?}if result.is_ok(){boundary(6)}result
 }
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Recovery{Clean,LockOnly,Prepared,Published}
 // Read-only, requires quiescent directory and independently retained heads.
 pub fn observe(p:&Path,initial:Chronometric,prior:[u8;32],successor:[u8;32])->io::Result<Recovery>{
  let(mut r,lock,stage,last,last_prior)=scan(p,initial,true)?;
  if !stage{if r.commitment()!=prior{return Err(invalid())}return Ok(if lock{Recovery::LockOnly}else{Recovery::Clean})}
  if !lock||prior==successor{return Err(invalid())}let b=read(&p.join("staged"))?;
  if r.commitment()==prior{apply(&mut r,&b)?;if r.commitment()==successor{return Ok(Recovery::Prepared)}}
  else if r.commitment()==successor&&last_prior==prior&&last==b{return Ok(Recovery::Published)}
  Err(invalid())
 }
 // MEMRISTOR-009: Linux cooperating-writer recovery, explicit cleanup.
 #[cfg(target_os="linux")]
 pub mod guarded{
  use super::*;
  use std::os::fd::AsRawFd;
  extern "C"{fn flock(fd:std::os::raw::c_int,operation:std::os::raw::c_int)->std::os::raw::c_int;}
  pub struct Guard{_file:File,path:std::path::PathBuf,initial:Chronometric}
  impl Guard{
   pub fn acquire(root:&Path,initial:Chronometric)->io::Result<Self>{
    let root=root.canonicalize()?;
    let f=OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.join("sphere.guard"))?;
    if unsafe{flock(f.as_raw_fd(),2|4)}!=0{return Err(io::Error::last_os_error())}
    let path=root.join("journal");if !fs::symlink_metadata(&path)?.file_type().is_dir(){return Err(invalid())}
    Ok(Self{_file:f,path,initial})
   }
   pub fn append(&mut self,expected:[u8;32],t:Chronometric,payload:[u8;32])->io::Result<[u8;32]>{super::append(&self.path,self.initial,expected,t,payload)}
   pub fn inspect(&self,expected:[u8;32])->io::Result<RepairArchive>{super::inspect(&self.path,self.initial,expected)}
   pub fn observe(&self,prior:[u8;32],successor:[u8;32])->io::Result<Recovery>{super::observe(&self.path,self.initial,prior,successor)}
   fn empty_lock(&self)->io::Result<()>{
    let m=fs::symlink_metadata(self.path.join("writer.lock"))?;
    if !m.file_type().is_file()||m.len()!=0{return Err(invalid())}Ok(())
   }
   pub fn recover(&mut self,prior:[u8;32],successor:[u8;32])->io::Result<[u8;32]>{
    let state=self.observe(prior,successor)?;
    if !matches!(state,Recovery::Prepared|Recovery::Published){return Err(invalid())}
    self.empty_lock()?;
    let p=&self.path;let stage=p.join("staged");let raw=read(&stage)?;
    let n=u16::from_be_bytes([raw[8],raw[9]]);let target=p.join(format!("{:04}.delta",n));
    if state==Recovery::Prepared{File::open(&stage)?.sync_all()?;fs::hard_link(&stage,&target)?;sync(p)?;}
    if read(&target)?!=raw||self.observe(prior,successor)?!=Recovery::Published{return Err(invalid())}
    File::open(&target)?.sync_all()?;sync(p)?;
    fs::remove_file(&stage)?;sync(p)?;fs::remove_file(p.join("writer.lock"))?;sync(p)?;
    self.inspect(successor)?;Ok(successor)
   }
   pub fn reconcile(&mut self,expected:[u8;32])->io::Result<[u8;32]>{
    if self.observe(expected,expected)?!=Recovery::LockOnly{return Err(invalid())}self.empty_lock()?;
    let(before,_,_,_,_)=scan(&self.path,self.initial,true)?;
    if before.commitment()!=expected{return Err(invalid())}
    fs::remove_file(self.path.join("writer.lock"))?;sync(&self.path)?;
    if self.inspect(expected)?.snapshot()!=before.snapshot(){return Err(invalid())}Ok(expected)
   }
  }
  // MEMRISTOR-011: authenticated receipt chain; caller retains trusted count and tip.
  pub mod receipts {
   use super::*;
   use hmac::{Hmac, Mac};
   pub const BYTES:usize=171;
   pub const LIMIT:usize=1024;
   fn tag(key:&[u8;32],body:&[u8])->[u8;32]{
    let mut m=Hmac::<Sha256>::new_from_slice(key).expect("fixed key");
    m.update(b"SOA/MEM011/RECEIPT");m.update(body);m.finalize().into_bytes().into()
   }
   pub fn genesis(domain:[u8;32])->[u8;32]{hash(&[b"SOA/MEM011/GENESIS",&domain])}
   fn valid(key:&[u8;32],r:&[u8])->bool{
    if r.len()!=BYTES||r[0]!=1||r[3]>2{return false}
    let mut m=Hmac::<Sha256>::new_from_slice(key).expect("fixed key");
    m.update(b"SOA/MEM011/RECEIPT");m.update(&r[..139]);m.verify_slice(&r[139..]).is_ok()
   }
   // 1 version + 2 ordinal + 1 action + 32 domain + 32 previous receipt
   // + 32 prior archive head + 32 resulting archive head + 7 reserved + 32 MAC.
   pub fn verify(key:&[u8;32],domain:[u8;32],raw:&[u8],count:usize,tip:[u8;32])->bool{
    if count>LIMIT||raw.len()!=count*BYTES{return false}
    let mut prev=genesis(domain);
    let mut last:Option<[u8;32]>=None;
    for (i,r) in raw.chunks_exact(BYTES).enumerate(){
     if !valid(key,r)||r[1..3] != ((i+1) as u16).to_be_bytes()||r[4..36]!=domain||r[36..68]!=prev||r[132..139]!=[0;7]{return false}
     if let Some(h)=last{if r[68..100]!=h{return false}}
     if (r[3]==0)!=(r[68..100]==r[100..132]){return false}
     last=Some(r[100..132].try_into().unwrap());prev=hash(&[r]);
    }
    prev==tip
   }
   // Receipt construction is deliberately separate from recovery mutation.
   // Call only after guarded readback; this is not atomic with journal cleanup.
   pub fn append(key:&[u8;32],domain:[u8;32],raw:&mut Vec<u8>,count:usize,tip:[u8;32],action:u8,prior:[u8;32],after:[u8;32])->Option<[u8;32]>{
    if count>=LIMIT||!verify(key,domain,raw,count,tip)||action>2||(action==0)!=(prior==after){return None}
    if count>0&&raw[raw.len()-BYTES+100..raw.len()-BYTES+132]!=prior{return None}
    let mut r=vec![1];r.extend_from_slice(&((count+1) as u16).to_be_bytes());r.push(action);
    for v in [domain,tip,prior,after]{r.extend_from_slice(&v)}
    r.extend_from_slice(&[0;7]);let mac=tag(key,&r);r.extend_from_slice(&mac);
    let next=hash(&[&r]);raw.extend_from_slice(&r);Some(next)
   }
   // MEMRISTOR-012: immutable receipt files under the cooperating sphere guard.
   impl Guard {
    pub fn receipt_read(&self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32])->io::Result<Vec<u8>>{
     if count>LIMIT{return Err(invalid())}
     let p=self.path.parent().ok_or_else(invalid)?.join("receipts");
     if !fs::symlink_metadata(&p)?.file_type().is_dir(){return Err(invalid())}
     let mut raw=Vec::new();let mut seen=0;
     for e in fs::read_dir(&p)?{
      let e=e?;let name=e.file_name();let n=name.to_str().ok_or_else(invalid)?;
      let ordinal:usize=n.strip_suffix(".receipt").ok_or_else(invalid)?.parse().map_err(|_|invalid())?;
      if ordinal==0||ordinal>count||n!=format!("{:04}.receipt",ordinal)||!e.file_type()?.is_file(){return Err(invalid())}
      seen+=1;
     }
     if seen!=count{return Err(invalid())}
     for i in 1..=count{
      let mut b=Vec::new();File::open(p.join(format!("{:04}.receipt",i)))?.take((BYTES+1) as u64).read_to_end(&mut b)?;
      if b.len()!=BYTES{return Err(invalid())}raw.extend_from_slice(&b);
     }
     if !verify(key,domain,&raw,count,tip){return Err(invalid())}Ok(raw)
    }
    pub fn receipt_publish(&mut self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32],action:u8,prior:[u8;32],after:[u8;32])->io::Result<[u8;32]>{
     self.inspect(after)?;
     let mut raw=self.receipt_read(key,domain,count,tip)?;
     let next=append(key,domain,&mut raw,count,tip,action,prior,after).ok_or_else(invalid)?;
     let p=self.path.parent().ok_or_else(invalid)?.join("receipts");
     if fs::symlink_metadata(self.path.parent().ok_or_else(invalid)?.join("receipt.stage")).is_ok(){return Err(invalid())}
     let target=p.join(format!("{:04}.receipt",count+1));
     let mut f=OpenOptions::new().write(true).create_new(true).open(&target)?;
     f.write_all(&raw[count*BYTES..])?;f.sync_all()?;sync(&p)?;
     if self.receipt_read(key,domain,count+1,next)?!=raw{return Err(invalid())}Ok(next)
    }
   }
   // MEMRISTOR-013: stage in the guarded root, publish by exclusive hard link.
   impl Guard {
    pub fn receipt_stage(&mut self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32],action:u8,prior:[u8;32],after:[u8;32])->io::Result<[u8;32]>{
     self.receipt_stage_at(key,domain,count,tip,action,prior,after,|_|{})
    }
    fn receipt_stage_at(&mut self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32],action:u8,prior:[u8;32],after:[u8;32],mut boundary:impl FnMut(u8))->io::Result<[u8;32]>{
     self.inspect(after)?;
     let mut raw=self.receipt_read(key,domain,count,tip)?;
     let next=append(key,domain,&mut raw,count,tip,action,prior,after).ok_or_else(invalid)?;
     let root=self.path.parent().ok_or_else(invalid)?;
     let mut f=OpenOptions::new().write(true).create_new(true).open(root.join("receipt.stage"))?;
     boundary(1);f.write_all(&raw[count*BYTES..])?;f.sync_all()?;sync(root)?;boundary(2);Ok(next)
    }
    pub fn receipt_finish(&mut self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32],next:[u8;32],after:[u8;32])->io::Result<[u8;32]>{
     self.receipt_finish_at(key,domain,count,tip,next,after,|_|{})
    }
    fn receipt_finish_at(&mut self,key:&[u8;32],domain:[u8;32],count:usize,tip:[u8;32],next:[u8;32],after:[u8;32],mut boundary:impl FnMut(u8))->io::Result<[u8;32]>{
     if count>=LIMIT{return Err(invalid())}
     self.inspect(after)?;
     let root=self.path.parent().ok_or_else(invalid)?;
     let p=root.join("receipts");let stage=root.join("receipt.stage");
     if !fs::symlink_metadata(&stage)?.file_type().is_file(){return Err(invalid())}
     let mut b=Vec::new();File::open(&stage)?.take((BYTES+1) as u64).read_to_end(&mut b)?;
     if b.len()!=BYTES||hash(&[&b])!=next||b[100..132]!=after{return Err(invalid())}
     let target=p.join(format!("{:04}.receipt",count+1));
     // Accept either exact prior inventory or exact already-published successor.
     if let Ok(mut raw)=self.receipt_read(key,domain,count,tip){
      raw.extend_from_slice(&b);
      if !verify(key,domain,&raw,count+1,next){return Err(invalid())}
      File::open(&stage)?.sync_all()?;fs::hard_link(&stage,&target)?;sync(&p)?;boundary(3);
     }
     let raw=self.receipt_read(key,domain,count+1,next)?;
     if raw[count*BYTES..]!=b||!verify(key,domain,&raw[..count*BYTES],count,tip){return Err(invalid())}
     File::open(&target)?.sync_all()?;sync(&p)?;boundary(4);
     fs::remove_file(&stage)?;sync(root)?;boundary(5);Ok(next)
    }
   }
   // MEMRISTOR-015: authenticated intent envelope, separate from transaction execution.
   pub mod intent {
    use super::*;
    pub const SIZE:usize=234;
    pub fn seal(key:&[u8;32],domain:[u8;32],count:u16,nonce:[u8;32],archive_before:[u8;32],archive_after:[u8;32],receipt_before:[u8;32],receipt_after:[u8;32])->Option<Vec<u8>>{
     if count as usize>=LIMIT||nonce==[0;32]||receipt_before==receipt_after{return None}
     let mut b=b"SOAINT15".to_vec();b.extend_from_slice(&count.to_be_bytes());
     for v in [domain,nonce,archive_before,archive_after,receipt_before,receipt_after]{b.extend_from_slice(&v)}
     let mut m=Hmac::<Sha256>::new_from_slice(key).expect("fixed key");
     m.update(b"SOA/MEM015/INTENT");m.update(&b);b.extend_from_slice(&m.finalize().into_bytes());Some(b)
    }
    // The fixed envelope is 8 + 2 + 6*32 + 32 = 234 bytes.
    pub fn verify_intent(key:&[u8;32],raw:&[u8],expected:&[u8])->bool{
     if raw.len()!=234||raw!=expected||&raw[..8]!=b"SOAINT15"{return false}
     let count=u16::from_be_bytes([raw[8],raw[9]]) as usize;
     if count>=LIMIT||raw[42..74]==[0;32]||raw[138..170]==raw[170..202]{return false}
     let mut m=Hmac::<Sha256>::new_from_slice(key).expect("fixed key");
     m.update(b"SOA/MEM015/INTENT");m.update(&raw[..202]);m.verify_slice(&raw[202..]).is_ok()
    }
    // Classification requires actual observed heads; it does not mutate either store.
    #[derive(Debug,PartialEq,Eq)]pub enum State{Prepared,ArchiveOnly,ReceiptOnly,Complete}
    pub fn classify(key:&[u8;32],raw:&[u8],expected:&[u8],archive:[u8;32],receipt:[u8;32])->Option<State>{
     if !verify_intent(key,raw,expected){return None}
     let ab=raw[74..106]==archive;let aa=raw[106..138]==archive;
     let rb=raw[138..170]==receipt;let ra=raw[170..202]==receipt;
     if aa&&ra{Some(State::Complete)}else if ab&&rb{Some(State::Prepared)}else if aa&&rb{Some(State::ArchiveOnly)}else if ab&&ra{Some(State::ReceiptOnly)}else{None}
    }
    #[test]fn intent_envelope_qualification(){
     let k=[7;32];let raw=seal(&k,[8;32],0,[9;32],[1;32],[2;32],[3;32],[4;32]).unwrap();
     assert_eq!(raw.len(),SIZE);
     assert_eq!(classify(&k,&raw,&raw,[1;32],[3;32]),Some(State::Prepared));
     assert_eq!(classify(&k,&raw,&raw,[2;32],[3;32]),Some(State::ArchiveOnly));
     assert_eq!(classify(&k,&raw,&raw,[1;32],[4;32]),Some(State::ReceiptOnly));
     assert_eq!(classify(&k,&raw,&raw,[2;32],[4;32]),Some(State::Complete));
     assert_eq!(classify(&k,&raw,&raw,[5;32],[4;32]),None);
     assert!(!verify_intent(&[6;32],&raw,&raw));
     for i in 0..raw.len(){for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;assert!(!verify_intent(&k,&bad,&bad));}assert!(!verify_intent(&k,&raw[..i],&raw[..i]));}
    }
   }
   // MEMRISTOR-014: actual process exits on the production staging and finish paths.
   #[test]fn receipt_exit_child(){
    let Ok(root)=std::env::var("SOA_MEM014_ROOT") else{return};
    let point:u8=std::env::var("SOA_MEM014_POINT").unwrap().parse().unwrap();
    let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
    let key=[7;32];let domain=[8;32];let h=RepairArchive::new(a).commitment();
    let mut guard=Guard::acquire(Path::new(&root),a).unwrap();
    let t=guard.receipt_publish(&key,domain,0,genesis(domain),0,h,h).unwrap();
    let next=guard.receipt_stage_at(&key,domain,1,t,0,h,h,|n|if n==point{std::process::exit(72)}).unwrap();
    guard.receipt_finish_at(&key,domain,1,t,next,h,|n|if n==point{std::process::exit(72)}).unwrap();
    panic!("receipt boundary not reached");
   }
   #[test]fn actual_receipt_interruption(){
    let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
    let key=[7;32];let domain=[8;32];let h=RepairArchive::new(a).commitment();
    let mut raw=Vec::new();let g=genesis(domain);
    let t=append(&key,domain,&mut raw,0,g,0,h,h).unwrap();
    let next=append(&key,domain,&mut raw,1,t,0,h,h).unwrap();
    for point in 1..=5{
     let root=std::env::temp_dir().join(format!("soa-mem014-{}-{:?}-{}",std::process::id(),std::thread::current().id(),point));
     fs::create_dir(&root).unwrap();fs::create_dir(root.join("journal")).unwrap();fs::create_dir(root.join("receipts")).unwrap();
     let status=std::process::Command::new(std::env::current_exe().unwrap())
      .args(["--exact","temporal_memristor::incremental::guarded::receipts::receipt_exit_child","--nocapture"])
      .env("SOA_MEM014_ROOT",&root).env("SOA_MEM014_POINT",point.to_string()).status().unwrap();
     assert_eq!(status.code(),Some(72));
     let mut guard=Guard::acquire(&root,a).unwrap();
     assert_eq!(fs::read(root.join("receipts/0001.receipt")).unwrap(),raw[..BYTES]);
     assert_eq!(guard.inspect(h).unwrap().commitment(),h);
     if point==1{
      assert_eq!(fs::read(root.join("receipt.stage")).unwrap().len(),0);
      assert!(guard.receipt_finish(&key,domain,1,t,next,h).is_err());
      assert!(guard.receipt_publish(&key,domain,1,t,0,h,h).is_err());
      assert_eq!(guard.receipt_read(&key,domain,1,t).unwrap(),raw[..BYTES]);
      assert!(!root.join("receipts/0002.receipt").exists());
     }else{
      if point<5{
       assert!(guard.receipt_finish(&key,domain,1,t,[0;32],h).is_err());
       assert_eq!(guard.receipt_finish(&key,domain,1,t,next,h).unwrap(),next);
      }
      assert_eq!(guard.receipt_read(&key,domain,2,next).unwrap(),raw);
      assert!(!root.join("receipt.stage").exists());
      assert!(guard.receipt_finish(&key,domain,1,t,next,h).is_err());
     }
     assert_eq!(fs::read(root.join("receipts/0001.receipt")).unwrap(),raw[..BYTES]);
     drop(guard);fs::remove_dir_all(root).unwrap();
    }
   }
   #[test]fn staged_receipt_reconciliation(){
    for published in [false,true]{
     let root=std::env::temp_dir().join(format!("soa-mem013-{}-{:?}-{}",std::process::id(),std::thread::current().id(),published));
     fs::create_dir(&root).unwrap();fs::create_dir(root.join("journal")).unwrap();fs::create_dir(root.join("receipts")).unwrap();
     let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
     let key=[7;32];let domain=[8;32];let g=genesis(domain);let h=RepairArchive::new(a).commitment();
     let mut guard=Guard::acquire(&root,a).unwrap();
     let t=guard.receipt_publish(&key,domain,0,g,0,h,h).unwrap();
     let first=fs::read(root.join("receipts/0001.receipt")).unwrap();
     let next=guard.receipt_stage(&key,domain,1,t,0,h,h).unwrap();
     let staged=fs::read(root.join("receipt.stage")).unwrap();
     if published{fs::hard_link(root.join("receipt.stage"),root.join("receipts/0002.receipt")).unwrap();}
     drop(guard);let mut guard=Guard::acquire(&root,a).unwrap();
     assert!(guard.receipt_finish(&key,domain,1,t,[0;32],h).is_err());
     assert!(guard.receipt_finish(&key,domain,1,g,next,h).is_err());
     assert_eq!(fs::read(root.join("receipt.stage")).unwrap(),staged);
     assert_eq!(guard.receipt_finish(&key,domain,1,t,next,h).unwrap(),next);
     assert!(!root.join("receipt.stage").exists());
     assert_eq!(fs::read(root.join("receipts/0001.receipt")).unwrap(),first);
     assert_eq!(fs::read(root.join("receipts/0002.receipt")).unwrap(),staged);
     assert!(guard.receipt_finish(&key,domain,1,t,next,h).is_err());
     drop(guard);fs::remove_dir_all(root).unwrap();
    }
   }
   #[test]fn durable_receipt_reopen(){
    let root=std::env::temp_dir().join(format!("soa-mem012-{}-{:?}",std::process::id(),std::thread::current().id()));
    fs::create_dir(&root).unwrap();fs::create_dir(root.join("journal")).unwrap();fs::create_dir(root.join("receipts")).unwrap();
    let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
    let key=[7;32];let domain=[8;32];let g=genesis(domain);let h=RepairArchive::new(a).commitment();
    let mut guard=Guard::acquire(&root,a).unwrap();
    let tip=guard.receipt_publish(&key,domain,0,g,0,h,h).unwrap();
    let file=root.join("receipts/0001.receipt");let frozen=fs::read(&file).unwrap();
    drop(guard);let mut guard=Guard::acquire(&root,a).unwrap();
    assert_eq!(guard.receipt_read(&key,domain,1,tip).unwrap(),frozen);
    assert!(guard.receipt_publish(&key,domain,0,g,0,h,h).is_err());
    assert!(guard.receipt_read(&key,domain,1,g).is_err());
    assert!(guard.receipt_read(&[9;32],domain,1,tip).is_err());
    assert_eq!(fs::read(&file).unwrap(),frozen);
    drop(guard);fs::remove_dir_all(root).unwrap();
   }
   #[test]fn receipt_chain_mutations(){
    let key=[7;32];let domain=[8;32];let mut raw=Vec::new();let g=genesis(domain);
    let h=append(&key,domain,&mut raw,0,g,0,[1;32],[1;32]).unwrap();
    let first=raw.clone();
    let t=append(&key,domain,&mut raw,1,h,1,[1;32],[2;32]).unwrap();
    assert_eq!(&raw[..BYTES],first.as_slice());assert!(verify(&key,domain,&raw,2,t));
    assert!(!verify(&key,domain,&first,1,t));assert!(!verify(&[9;32],domain,&raw,2,t));
    assert!(!verify(&key,[9;32],&raw,2,t));
    for i in 0..raw.len(){for bit in 0..8{let mut bad=raw.clone();bad[i]^=1<<bit;assert!(!verify(&key,domain,&bad,2,t));}assert!(!verify(&key,domain,&raw[..i],2,t));}
    let frozen=raw.clone();assert!(append(&key,domain,&mut raw,2,t,2,[9;32],[3;32]).is_none());assert_eq!(raw,frozen);
   }
  }
  // MEMRISTOR-010: actual controlled process exits on the native append path.
  #[cfg(test)]
  #[test]fn interruption_child(){
   let Ok(root)=std::env::var("SOA_MEM010_ROOT") else{return};
   let point:u8=std::env::var("SOA_MEM010_POINT").unwrap().parse().unwrap();
   let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
   let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
   let mut guard=Guard::acquire(Path::new(&root),a).unwrap();
   let g=RepairArchive::new(a).commitment();let h1=guard.append(g,a,[1;32]).unwrap();
   let _=super::append_with_boundary(&guard.path,a,h1,c,[2;32],|n|{if n==point{std::process::exit(71)}});
   panic!("interruption boundary not reached");
  }
  #[cfg(test)]
  #[test]fn actual_spherical_interruption(){
   use std::process::Command;
   let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();
   let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
   let mut expected=RepairArchive::new(a);let first=prepare(&mut expected,a,[1;32]).unwrap();let h1=expected.commitment();
   let second=prepare(&mut expected,c,[2;32]).unwrap();let h2=expected.commitment();
   for point in 1..=6{
    let root=std::env::temp_dir().join(format!("soa-mem010-{}-{:?}-{}",std::process::id(),std::thread::current().id(),point));
    fs::create_dir(&root).unwrap();let p=root.join("journal");fs::create_dir(&p).unwrap();
    let status=Command::new(std::env::current_exe().unwrap())
     .args(["--exact","temporal_memristor::incremental::guarded::interruption_child","--nocapture"])
     .env("SOA_MEM010_ROOT",&root).env("SOA_MEM010_POINT",point.to_string()).status().unwrap();
    assert_eq!(status.code(),Some(71),"boundary {}",point);
    let mut guard=Guard::acquire(&root,a).unwrap();
    assert_eq!(fs::read(p.join("0001.delta")).unwrap(),first);
    match point{
     1=>{assert_eq!(guard.observe(h1,h2).unwrap(),Recovery::LockOnly);assert!(guard.reconcile(h2).is_err());assert_eq!(guard.reconcile(h1).unwrap(),h1);assert!(!p.join("0002.delta").exists());assert_eq!(guard.inspect(h1).unwrap().sphere().archive().records().len(),1);}
     2|3|4=>{assert_eq!(guard.observe(h1,h2).unwrap(),if point==2{Recovery::Prepared}else{Recovery::Published});assert_eq!(fs::read(p.join("staged")).unwrap(),second);assert_eq!(guard.recover(h1,h2).unwrap(),h2);}
     5=>{assert_eq!(guard.observe(h2,h2).unwrap(),Recovery::LockOnly);assert!(guard.reconcile(h1).is_err());assert_eq!(guard.reconcile(h2).unwrap(),h2);}
     6=>{assert_eq!(guard.observe(h2,h2).unwrap(),Recovery::Clean);}
     _=>unreachable!()
    }
    if point!=1{assert_eq!(fs::read(p.join("0002.delta")).unwrap(),second);assert_eq!(guard.inspect(h2).unwrap().snapshot(),expected.snapshot());}
    assert_eq!(fs::read(p.join("0001.delta")).unwrap(),first);
    assert!(!p.join("staged").exists());assert!(!p.join("writer.lock").exists());
    drop(guard);fs::remove_dir_all(root).unwrap();
   }
  }
  #[cfg(test)]
  #[test]fn guarded_incremental_recovery(){
   let root=std::env::temp_dir().join(format!("soa-mem009-{}-{:?}",std::process::id(),std::thread::current().id()));fs::create_dir(&root).unwrap();let p=root.join("journal");fs::create_dir(&p).unwrap();
   let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
   let mut guard=Guard::acquire(&root,a).unwrap();assert!(Guard::acquire(&root,a).is_err());
   let g=RepairArchive::new(a).commitment();let h1=guard.append(g,a,[1;32]).unwrap();let h2=guard.append(h1,c,[2;32]).unwrap();
   let target=p.join("0002.delta");let stage=p.join("staged");let lock=p.join("writer.lock");let raw=fs::read(&target).unwrap();
   fs::rename(&target,&stage).unwrap();fs::write(&lock,b"").unwrap();drop(guard);
   let mut guard=Guard::acquire(&root,a).unwrap();
   assert!(guard.recover(h1,g).is_err());assert!(guard.reconcile(h1).is_err());
   for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&stage,&b).unwrap();assert!(guard.recover(h1,h2).is_err());assert_eq!(fs::read(&stage).unwrap(),b);assert!(!target.exists());}fs::write(&stage,&raw[..i]).unwrap();assert!(guard.recover(h1,h2).is_err());}
   fs::write(&stage,&raw).unwrap();assert_eq!(guard.recover(h1,h2).unwrap(),h2);assert_eq!(fs::read(&target).unwrap(),raw);assert!(guard.recover(h1,h2).is_err());
   fs::hard_link(&target,&stage).unwrap();fs::write(&lock,b"").unwrap();assert_eq!(guard.recover(h1,h2).unwrap(),h2);
   fs::write(&lock,b"unknown").unwrap();assert!(guard.reconcile(h2).is_err());assert_eq!(fs::read(&lock).unwrap(),b"unknown");
   fs::write(&lock,b"").unwrap();assert!(guard.reconcile(h1).is_err());assert_eq!(guard.reconcile(h2).unwrap(),h2);
   assert!(guard.reconcile(h2).is_err());assert_eq!(guard.inspect(h2).unwrap().links().len(),1);assert_eq!(fs::read(&target).unwrap(),raw);
   drop(guard);fs::remove_dir_all(root).unwrap();
  }
 }
 #[cfg(test)]
 #[test]fn incremental_parity_and_observation(){
  let p=std::env::temp_dir().join(format!("soa-mem008-{}-{:?}",std::process::id(),std::thread::current().id()));fs::create_dir(&p).unwrap();
  let a=Chronometric::new([2026,12,9,0,0,0,0,0,0]).unwrap();let c=Chronometric::new([2026,12,9,16,0,0,1,0,0]).unwrap();
  let mut r=RepairArchive::new(a);let g=r.commitment();let h1=append(&p,a,g,a,[1;32]).unwrap();r.append(r.sphere.archive.head(),r.head(),a,[1;32]).unwrap();
  let h2=append(&p,a,h1,c,[2;32]).unwrap();r.append(r.sphere.archive.head(),r.head(),c,[2;32]).unwrap();
  assert_eq!(inspect(&p,a,h2).unwrap().snapshot(),r.snapshot());assert!(append(&p,a,h1,c,[3;32]).is_err());
  let target=p.join("0002.delta");let stage=p.join("staged");let raw=fs::read(&target).unwrap();assert_eq!(raw.len(),124);
  fs::rename(&target,&stage).unwrap();fs::write(p.join("writer.lock"),b"").unwrap();
  assert_eq!(observe(&p,a,h1,h2).unwrap(),Recovery::Prepared);
  for i in 0..raw.len(){for bit in 0..8{let mut b=raw.clone();b[i]^=1<<bit;fs::write(&stage,&b).unwrap();assert!(observe(&p,a,h1,h2).is_err());}fs::write(&stage,&raw[..i]).unwrap();assert!(observe(&p,a,h1,h2).is_err());}
  fs::write(&stage,&raw).unwrap();fs::hard_link(&stage,&target).unwrap();assert_eq!(observe(&p,a,h1,h2).unwrap(),Recovery::Published);
  fs::remove_file(&stage).unwrap();assert_eq!(observe(&p,a,h2,h2).unwrap(),Recovery::LockOnly);
  fs::remove_file(p.join("writer.lock")).unwrap();assert_eq!(observe(&p,a,h2,h2).unwrap(),Recovery::Clean);
  assert_eq!(inspect(&p,a,h2).unwrap().snapshot(),r.snapshot());fs::remove_dir_all(p).unwrap();
 }
}
