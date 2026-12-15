//! SPORE-029: alternative repair strategies after bounded hyphal damage.
//! Symbolic lattice graph, not a biological regeneration model.
pub const NETWORKS:usize=5;
pub const CASES_PER_NETWORK:usize=80;
pub const REPAIR_STRATEGIES:usize=4;
pub const QUALIFICATIONS:usize=NETWORKS*CASES_PER_NETWORK*REPAIR_STRATEGIES;
const BASE_NODES:[u16;13]=[84,85,86,87,88,72,98,73,99,74,100,75,101];
const BASE_EDGES:[(u16,u16);12]=[(84,85),(85,86),(86,87),(87,88),(85,72),(85,98),(86,73),(86,99),(87,74),(87,100),(88,75),(88,101)];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observation{pub nodes:u8,pub segments:u8,pub components:u8,pub root_reachable:u8}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Network{pub founder:u8,pub born_at:u64,pub root:u16,nodes:Vec<u16>,edges:Vec<(u16,u16)>}
fn adjacent(a:u16,b:u16)->bool{let (ax,ay)=(a%13,a/13);let (bx,by)=(b%13,b/13);ax.abs_diff(bx)+ay.abs_diff(by)==1&&a<169&&b<169}
fn canonical(a:u16,b:u16)->(u16,u16){if a<b{(a,b)}else{(b,a)}}
impl Network{
 pub fn genesis(founder:u8,born_at:u64)->Result<Self,&'static str>{
  if !(1..=5).contains(&founder){return Err("HOLD: founder identity")}
  Ok(Self{founder,born_at,root:84,nodes:BASE_NODES.to_vec(),edges:BASE_EDGES.iter().map(|&(a,b)|canonical(a,b)).collect()})
 }
 pub fn observe(&self)->Observation{
  let mut seen=vec![self.root];let mut changed=true;
  while changed{changed=false;for &(a,b) in &self.edges{if seen.contains(&a)&&!seen.contains(&b){seen.push(b);changed=true}if seen.contains(&b)&&!seen.contains(&a){seen.push(a);changed=true}}}
  let mut remaining=self.nodes.clone();let mut components=0;
  while let Some(seed)=remaining.first().copied(){components+=1;let mut group=vec![seed];let mut grow=true;while grow{grow=false;for &(a,b) in &self.edges{if group.contains(&a)&&!group.contains(&b){group.push(b);grow=true}if group.contains(&b)&&!group.contains(&a){group.push(a);grow=true}}}remaining.retain(|x|!group.contains(x));}
  Observation{nodes:self.nodes.len() as u8,segments:self.edges.len() as u8,components,root_reachable:seen.len() as u8}
 }
 pub fn damage(&self,index:usize)->Result<Self,&'static str>{if index>=self.edges.len(){return Err("HOLD: damage index")}let mut x=self.clone();x.edges.remove(index);Ok(x)}
 pub fn direct_restore(&self,edge:(u16,u16))->Result<Self,&'static str>{
  let e=canonical(edge.0,edge.1);if self.edges.contains(&e)||!self.nodes.contains(&e.0)||!self.nodes.contains(&e.1){return Err("HOLD: original segment unavailable")}
  let mut x=self.clone();x.edges.push(e);Ok(x)
 }
 /// Build a three-segment detour with two new lattice cells; requires three repair units.
 pub fn alternative_path(&self,_edge:(u16,u16),budget:u8)->Result<Self,&'static str>{
  if budget<3{return Err("HOLD: alternative path requires at least three units")}
  let groups=self.groups();if groups.len()!=2{return Err("HOLD: expected two damage components")}
  let mut route=None;
  for &origin in &groups[0]{
   let mut queue=vec![vec![origin]];let mut seen=[false;338];seen[usize::from(origin)*2]=true;
   while !queue.is_empty(){
    let path=queue.remove(0);let current=*path.last().unwrap();
    let has_new=path.iter().any(|n|!self.nodes.contains(n));
    if groups[1].contains(&current)&&has_new&&path.len()>=4{route=Some(path);break}
    let x=current%13;let y=current/13;let mut next=Vec::new();
    if x>0{next.push(current-1)}if x<12{next.push(current+1)}
    if y>0{next.push(current-13)}if y<12{next.push(current+13)}
    for node in next{
     if path.contains(&node){continue}
     let new_flag=has_new||!self.nodes.contains(&node);let state=usize::from(node)*2+if new_flag{1}else{0};
     if seen[state]{continue}seen[state]=true;let mut p=path.clone();p.push(node);queue.push(p);
    }
   }
   if route.is_some(){break}
  }
  let path=route.ok_or("HOLD: no vacant alternative route")?;let mut next=self.clone();
  for &node in &path{if !next.nodes.contains(&node){next.nodes.push(node);}}
  let new_edges=path.windows(2).filter(|pair|!next.edges.contains(&canonical(pair[0],pair[1]))).count();
  if new_edges>usize::from(budget){return Err("HOLD: alternative path exceeds repair budget")}
  for pair in path.windows(2){let edge=canonical(pair[0],pair[1]);if !next.edges.contains(&edge){next.edges.push(edge);}}
  if next.observe().components!=1{return Err("HOLD: alternative route failed connectivity")}
  Ok(next)
 }
 /// Connect two already-existing adjacent nodes across the damaged cut.
 pub fn anastomose(&self,a:u16,b:u16,budget:u8)->Result<Self,&'static str>{
  if budget<1{return Err("HOLD: anastomosis requires one unit")}
  let e=canonical(a,b);if !adjacent(a,b)||!self.nodes.contains(&a)||!self.nodes.contains(&b)||self.edges.contains(&e){return Err("HOLD: no eligible existing branch junction")}
  let mut x=self.clone();x.edges.push(e);Ok(x)
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Strategy{DirectRestore,AlternativePath,Anastomosis,Denied}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ResultRow{pub founder:u8,pub ordinal:u8,pub damaged_segment:u8,pub strategy:Strategy,pub before:Observation,pub after:Observation,pub accepted:bool,pub repair_cost:u8,pub identity_preserved:bool}
pub fn evaluate(founder:u8,ordinal:u8,strategy:Strategy)->Result<ResultRow,&'static str>{
 if !(1..=5).contains(&founder)||usize::from(ordinal)>=CASES_PER_NETWORK{return Err("HOLD: scenario bounds")}
 let intact=Network::genesis(founder,founder as u64*10)?;let ix=(usize::from(ordinal)*7+usize::from(founder)*3)%12;let edge=BASE_EDGES[ix];let damaged=intact.damage(ix)?;let before=damaged.observe();
 let (after,accepted,cost)=match strategy{
  Strategy::DirectRestore=>(damaged.direct_restore(edge)?,true,1),
  Strategy::AlternativePath=>{let repaired=damaged.alternative_path(edge,5)?;let cost=(repaired.observe().segments-before.segments) as u8;(repaired,true,cost)},
  Strategy::Anastomosis=>{
   let mut candidate=None;
   for &a in &damaged.nodes{for &b in &damaged.nodes{if a>=b||!adjacent(a,b)||damaged.edges.contains(&canonical(a,b)){continue}
    let left=damaged.component_of(a);let right=damaged.component_of(b);if left!=right{candidate=Some((a,b));break}}
    if candidate.is_some(){break}}
   let (a,b)=candidate.ok_or("HOLD: no existing cross-cut adjacent endpoints")?;
   (damaged.anastomose(a,b,1)?,true,1)
  },
  Strategy::Denied=>{
   // A zero-unit repair budget is an explicit, valid denial condition.
   (damaged.clone(),false,0)
  }
 };
 let obs=after.observe();let intact_obs=intact.observe();
 if strategy!=Strategy::Denied&&obs.components!=1{return Err("HOLD: repair did not restore functional connectivity")}
 if strategy==Strategy::Denied&&(obs!=before||accepted){return Err("HOLD: denied repair mutated network")}
 if after.founder!=founder||after.born_at!=intact.born_at||after.root!=intact.root{return Err("HOLD: founder identity changed")}
 let identity_preserved=after.founder==intact.founder&&after.born_at==intact.born_at&&after.root==intact.root;
 let _=intact_obs;
 Ok(ResultRow{founder,ordinal,damaged_segment:ix as u8,strategy,before,after:obs,accepted,repair_cost:cost,identity_preserved})
}
impl Network{
 fn groups(&self)->Vec<Vec<u16>>{
  let mut remaining=self.nodes.clone();let mut groups=Vec::new();
  while let Some(seed)=remaining.first().copied(){
   let mut group=vec![seed];let mut changed=true;
   while changed{changed=false;for &(a,b) in &self.edges{
    if group.contains(&a)&&!group.contains(&b){group.push(b);changed=true}
    if group.contains(&b)&&!group.contains(&a){group.push(a);changed=true}
   }}
   remaining.retain(|n|!group.contains(n));groups.push(group);
  }groups
 }
 fn component_of(&self,start:u16)->u16{
  self.groups().into_iter().find(|g|g.contains(&start)).and_then(|g|g.iter().copied().min()).unwrap_or(start)
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exhaustive_1600_repair_qualifications(){
  let strategies=[Strategy::DirectRestore,Strategy::AlternativePath,Strategy::Anastomosis,Strategy::Denied];
  let(mut total,mut accepted,mut denied,mut connected,mut identity,mut alt_nodes,mut loops)=(0,0,0,0,0,0,0);
  for founder in 1..=5{for ordinal in 0..80{for strategy in strategies{
   let r=evaluate(founder,ordinal,strategy).unwrap();total+=1;assert_eq!(r.founder,founder);assert!(r.identity_preserved);identity+=1;
   assert_eq!((r.before.nodes,r.before.segments,r.before.components),(13,11,2));
   match strategy{
    Strategy::DirectRestore=>{assert!(r.accepted);assert_eq!((r.after.nodes,r.after.segments,r.after.components),(13,12,1));},
    Strategy::AlternativePath=>{assert!(r.accepted);assert!(r.after.nodes>13);assert!(r.after.segments>11);assert_eq!(r.after.components,1);alt_nodes+=usize::from(r.after.nodes-r.before.nodes);},
    Strategy::Anastomosis=>{assert!(r.accepted);assert_eq!((r.after.nodes,r.after.segments,r.after.components),(13,12,1));},
    Strategy::Denied=>{assert!(!r.accepted);assert_eq!(r.after,r.before);denied+=1;}
   }
   if r.accepted{accepted+=1;if r.after.components==1{connected+=1;}}
  }}}
  assert_eq!(total,1600);assert_eq!(accepted,1200);assert_eq!(denied,400);assert_eq!(connected,1200);assert_eq!(identity,1600);assert_eq!(alt_nodes,400);
 }
 #[test]fn all_damage_edges_have_valid_alternative_and_anastomosis(){
  for i in 0..12{let n=Network::genesis(1,0).unwrap();let d=n.damage(i).unwrap();let e=BASE_EDGES[i];
   let alt=d.alternative_path(e,5).unwrap();assert_eq!(alt.observe().components,1);
   let mut found=false;for &a in &d.nodes{for &b in &d.nodes{if a<b&&adjacent(a,b)&&!d.edges.contains(&canonical(a,b))&&d.component_of(a)!=d.component_of(b){assert_eq!(d.anastomose(a,b,1).unwrap().observe().components,1);found=true;break}}if found{break}}assert!(found);
  }
 }
 #[test]fn denial_and_budget_gates(){
  let d=Network::genesis(2,20).unwrap().damage(0).unwrap();assert!(d.alternative_path((84,85),0).is_err());
  assert_eq!(d.alternative_path((84,85),5).unwrap().observe().components,1);
  assert_eq!(d.alternative_path((84,85),5).unwrap().observe().components,1);
  assert_eq!(d.observe().components,2);
  let d2=d.clone();assert_eq!(d,d2);
 }
}
