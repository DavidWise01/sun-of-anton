//! SPORE-023: exhaustive bounded branching across five age-ranked mycelial layers.
//! Symbolic lattice model only; not a biological growth simulation.
use crate::mycelium::{Mycelium,Stats};

pub const NETWORKS:usize=5;
pub const BRANCH_SLOTS:usize=8;
pub const MASKS:usize=1<<BRANCH_SLOTS;
pub const ROOT:u16=84; // lattice coordinate (6,6)
const TRUNK:[(u16,u16);4]=[(84,85),(85,86),(86,87),(87,88)];
const BRANCHES:[(u16,u16);8]=[
 (85,72),(85,98),(86,73),(86,99),
 (87,74),(87,100),(88,75),(88,101),
];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ExtensionEvent{pub founder:u8,pub slot:u8,pub tick:u64,pub from:u16,pub to:u16}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BranchExperiment{pub network:Mycelium,pub mask:u8,pub events:Vec<ExtensionEvent>}
impl BranchExperiment{
 pub fn stats(&self)->Stats{self.network.stats()}
 pub fn event_count(&self)->usize{self.events.len()}
}
/// Establish a common four-segment trunk, then apply the selected age-ordered
/// branch opportunities. Each selected slot adds one new cell and one segment.
pub fn execute(founder:u8,born_at:u64,mask:u16)->Result<BranchExperiment,&'static str>{
 if mask>=MASKS as u16{return Err("HOLD: branch mask exceeds eight slots")}
 let mut network=Mycelium::new(founder,born_at,ROOT).ok_or("HOLD: founder or root")?;
 for (a,b) in TRUNK{network.extend(a,b)?;}
 let mut events=Vec::new();
 for (slot,(from,to)) in BRANCHES.iter().copied().enumerate(){
  if mask&(1<<slot)==0{continue}
  let tick=born_at.checked_add(slot as u64+1).ok_or("HOLD: event clock overflow")?;
  network.extend(from,to)?;
  events.push(ExtensionEvent{founder,slot:slot as u8,tick,from,to});
 }
 Ok(BranchExperiment{network,mask:mask as u8,events})
}
/// Founder identifiers, oldest first. Every birth tick must be unique.
pub fn age_order(births:[u64;NETWORKS],now:u64)->Option<[u8;NETWORKS]>{
 if births.iter().any(|&t|t>now){return None}
 for i in 0..NETWORKS{for j in 0..i{if births[i]==births[j]{return None}}}
 let mut indices=[0,1,2,3,4];
 indices.sort_by_key(|&i|core::cmp::Reverse(now-births[i]));
 Some(indices.map(|i|(i+1) as u8))
}
/// Execute one mask for each independent founder. No cross-layer edges exist.
pub fn five_networks(births:[u64;NETWORKS],masks:[u8;NETWORKS])->Result<[BranchExperiment;NETWORKS],&'static str>{
 if age_order(births,*births.iter().max().unwrap()).is_none(){return Err("HOLD: birth chronology")}
 let mut out=Vec::with_capacity(NETWORKS);
 for i in 0..NETWORKS{out.push(execute((i+1) as u8,births[i],u16::from(masks[i]))?);}
 out.try_into().map_err(|_|"HOLD: network count")
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1280_branch_configurations(){
  let mut scenarios=0usize;let mut branch_events=0usize;let mut nodes=0usize;let mut segments=0usize;let mut branch_points=0usize;
  for founder in 1..=5{for mask in 0..MASKS{
   let r=execute(founder,100+u64::from(founder),mask as u16).unwrap();
   let selected=mask.count_ones() as usize;let s=r.stats();
   assert_eq!(r.network.founder,founder);assert_eq!(r.network.born_at,100+u64::from(founder));
   assert_eq!(r.network.root,ROOT);assert_eq!(r.mask,mask as u8);
   assert_eq!(r.event_count(),selected);
   assert_eq!(s.nodes,5+selected as u16);assert_eq!(s.segments,4+selected as u16);assert_eq!(s.cycles,0);
   for (ordinal,event) in r.events.iter().enumerate(){
    assert_eq!(event.founder,founder);assert!(mask&(1<<event.slot)!=0);
    assert_eq!(event.tick,101+u64::from(founder)+u64::from(event.slot));
    if ordinal>0{assert!(r.events[ordinal-1].tick<event.tick);}
    assert!(r.network.has_segment(event.from,event.to));
   }
   let expected=(0..3).filter(|&i|mask&(3<<(2*i))!=0).count()+if mask&0xc0==0xc0{1}else{0};
   assert_eq!(s.branch_points,expected as u16);
   scenarios+=1;branch_events+=selected;nodes+=s.nodes as usize;segments+=s.segments as usize;branch_points+=s.branch_points as usize;
  }}
  assert_eq!(scenarios,1280);assert_eq!(branch_events,5120);
  assert_eq!(nodes,11520);assert_eq!(segments,10240);assert_eq!(branch_points,3200);
 }
 #[test]fn birth_age_order_and_independence(){
  let births=[0,10,20,30,40];
  assert_eq!(age_order(births,50),Some([1,2,3,4,5]));
  assert_eq!(age_order(births,20),None);
  assert_eq!(age_order([0,10,10,30,40],50),None);
  let layers=five_networks(births,[255,2,2,4,8]).unwrap();
  assert_eq!([layers[0].network.founder,layers[1].network.founder,layers[2].network.founder,layers[3].network.founder,layers[4].network.founder],[1,2,3,4,5]);
  assert_eq!([layers[0].stats().nodes,layers[1].stats().nodes,layers[2].stats().nodes,layers[3].stats().nodes,layers[4].stats().nodes],[13,6,6,6,6]);
  assert_eq!(layers[0].network.has_node(72),true);
  assert_eq!(layers[1].network.has_node(72),false);
  assert_eq!(layers[0].events.len(),8);assert_eq!(layers[1].events.len(),1);
 }
 #[test]fn anastomosis_creates_loop_without_new_identity(){
  let mut r=execute(3,20,255).unwrap();let before=r.stats();
  r.network.anastomose(72,73).unwrap();let after=r.stats();
  assert_eq!(before.nodes,after.nodes);assert_eq!(after.segments,before.segments+1);
  assert_eq!(after.cycles,1);assert_eq!(r.network.founder,3);assert_eq!(r.network.born_at,20);
  assert!(r.network.anastomose(72,73).is_err());
 }
 #[test]fn invalid_masks_and_boundaries_hold(){
  assert!(execute(0,0,0).is_err());assert!(execute(6,0,0).is_err());
  assert!(execute(1,0,256).is_err());assert!(five_networks([0,0,2,3,4],[0;5]).is_err());
 }
}
