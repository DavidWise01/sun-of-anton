//! SPORE-025: authorized, conserved resource transfers over admitted mycelial junctions.
//! Five symbolic resource lanes; this is a software accounting model, not fungal physiology.
use crate::junctions::{JunctionLedger,NETWORKS};
use crate::mycelium::Mycelium;
pub const RESOURCE_KINDS:usize=5;
pub const TRANSFER_OPPORTUNITIES:usize=80*RESOURCE_KINDS;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(usize)]
pub enum ResourceKind{Water=0,Carbon=1,Nitrogen=2,Phosphorus=3,TraceMinerals=4}
impl ResourceKind{pub const ALL:[Self;5]=[Self::Water,Self::Carbon,Self::Nitrogen,Self::Phosphorus,Self::TraceMinerals];}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TransferRequest{pub from:u8,pub to:u8,pub site:u16,pub kind:ResourceKind,pub amount:u16,pub consent:[bool;2],pub tick:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TransferReceipt{pub sequence:u32,pub from:u8,pub to:u8,pub site:u16,pub kind:ResourceKind,pub amount:u16,pub tick:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Account{pub balances:[u16;RESOURCE_KINDS],pub reserves:[u16;RESOURCE_KINDS],pub capacities:[u16;RESOURCE_KINDS]}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ResourceBook{accounts:[Account;NETWORKS],receipts:Vec<TransferReceipt>}
impl ResourceBook{
 pub fn new(accounts:[Account;NETWORKS])->Result<Self,&'static str>{
  for a in &accounts{for k in 0..RESOURCE_KINDS{
   if a.reserves[k]>a.balances[k]||a.balances[k]>a.capacities[k]{return Err("HOLD: invalid initial account bounds")}
  }}
  Ok(Self{accounts,receipts:Vec::new()})
 }
 pub fn standard()->Self{
  let a=Account{balances:[100;5],reserves:[10;5],capacities:[200;5]};
  Self::new([a;5]).expect("constant account satisfies bounds")
 }
 pub fn accounts(&self)->&[Account;NETWORKS]{&self.accounts}
 pub fn receipts(&self)->&[TransferReceipt]{&self.receipts}
 pub fn total(&self,kind:ResourceKind)->u32{self.accounts.iter().map(|a|u32::from(a.balances[kind as usize])).sum()}
 pub fn transfer(&mut self,networks:&[Mycelium;NETWORKS],junctions:&JunctionLedger,r:TransferRequest)->Result<TransferReceipt,&'static str>{
  if !(1..=5).contains(&r.from)||!(1..=5).contains(&r.to)||r.from==r.to{return Err("HOLD: distinct founder accounts required")}
  if r.amount==0{return Err("HOLD: zero transfer")}
  if r.consent!=[true,true]{return Err("HOLD: bilateral transfer consent required")}
  let (lo,hi)=if r.from<r.to{(r.from,r.to)}else{(r.to,r.from)};
  let source=networks.iter().find(|n|n.founder==r.from).ok_or("HOLD: donor network absent")?;
  let target=networks.iter().find(|n|n.founder==r.to).ok_or("HOLD: recipient network absent")?;
  if !source.has_node(r.site)||!target.has_node(r.site){return Err("HOLD: live junction endpoint absent")}
  if !junctions.records().iter().any(|j|j.founder_a==lo&&j.founder_b==hi&&j.site==r.site){return Err("HOLD: admitted junction absent")}
  let fi=usize::from(r.from-1);let ti=usize::from(r.to-1);let k=r.kind as usize;
  let donor=self.accounts[fi];let recipient=self.accounts[ti];
  let debit=donor.balances[k].checked_sub(r.amount).ok_or("HOLD: insufficient donor balance")?;
  if debit<donor.reserves[k]{return Err("HOLD: donor reserve protected")}
  let credit=recipient.balances[k].checked_add(r.amount).ok_or("HOLD: recipient balance overflow")?;
  if credit>recipient.capacities[k]{return Err("HOLD: recipient capacity exceeded")}
  let sequence=u32::try_from(self.receipts.len()).map_err(|_|"HOLD: receipt sequence exhausted")?;
  let receipt=TransferReceipt{sequence,from:r.from,to:r.to,site:r.site,kind:r.kind,amount:r.amount,tick:r.tick};
  // Mutate only after every authorization and accounting check succeeds.
  self.accounts[fi].balances[k]=debit;
  self.accounts[ti].balances[k]=credit;
  self.receipts.push(receipt);
  Ok(receipt)
 }
}
#[cfg(test)]mod tests{
 use super::*;use crate::{branching::execute,junctions::{JunctionLedger,Proposal,CONTACT_SITES}};
 fn fixtures()->([Mycelium;5],JunctionLedger){
  let networks=core::array::from_fn(|i|execute((i+1)as u8,(i as u64)*10,255).unwrap().network);
  let mut ledger=JunctionLedger::default();
  for a in 1..=5{for b in a+1..=5{for &site in &CONTACT_SITES{
   ledger.connect(&networks,Proposal{founder_a:a,founder_b:b,site,consent:[true,true]},100).unwrap();
  }}}
  (networks,ledger)
 }
 #[test]fn four_hundred_authorized_transfers_conserve_every_lane(){
  let (networks,junctions)=fixtures();let mut book=ResourceBook::standard();let initial=core::array::from_fn::<_,5,_>(|i|book.total(ResourceKind::ALL[i]));
  let mut accepted=0;
  for j in junctions.records(){for kind in ResourceKind::ALL{
   let r=TransferRequest{from:j.founder_a,to:j.founder_b,site:j.site,kind,amount:1,consent:[true,true],tick:200+accepted as u64};
   book.transfer(&networks,&junctions,r).unwrap();accepted+=1;
  }}
  assert_eq!(accepted,TRANSFER_OPPORTUNITIES);assert_eq!(book.receipts().len(),400);
  for (i,k) in ResourceKind::ALL.into_iter().enumerate(){assert_eq!(book.total(k),initial[i]);}
  for (i,r) in book.receipts().iter().enumerate(){assert_eq!(r.sequence,i as u32);assert_eq!(r.amount,1);}
  assert_eq!(networks[0].founder,1);assert_eq!(networks[4].founder,5);
 }
 #[test]fn denied_requests_are_atomic(){
  let (networks,junctions)=fixtures();let mut b=ResourceBook::standard();let before=b.clone();
  let base=TransferRequest{from:1,to:2,site:84,kind:ResourceKind::Water,amount:1,consent:[true,true],tick:1};
  for r in [
   TransferRequest{consent:[true,false],..base},
   TransferRequest{site:0,..base},
   TransferRequest{from:1,to:1,..base},
   TransferRequest{amount:0,..base},
   TransferRequest{from:0,..base},
  ]{assert!(b.transfer(&networks,&junctions,r).is_err());assert_eq!(b,before);}
 }
 #[test]fn reserve_capacity_overflow_and_missing_junction(){
  let (networks,junctions)=fixtures();
  let mut accounts=[Account{balances:[10;5],reserves:[10;5],capacities:[10;5]};5];
  let mut b=ResourceBook::new(accounts).unwrap();let before=b.clone();
  let q=TransferRequest{from:1,to:2,site:84,kind:ResourceKind::Water,amount:1,consent:[true,true],tick:1};
  assert!(b.transfer(&networks,&junctions,q).is_err());assert_eq!(b,before);
  accounts[0].balances=[20;5];accounts[0].reserves=[0;5];accounts[0].capacities=[30;5];accounts[1].balances=[10;5];
  let mut b=ResourceBook::new(accounts).unwrap();let before=b.clone();
  assert!(b.transfer(&networks,&junctions,q).is_err());assert_eq!(b,before);
  let mut b=ResourceBook::standard();let empty=JunctionLedger::default();
  assert!(b.transfer(&networks,&empty,q).is_err());assert_eq!(b.receipts().len(),0);
 }
 #[test]fn account_bounds_and_large_amount(){
  let bad=Account{balances:[5;5],reserves:[6;5],capacities:[10;5]};assert!(ResourceBook::new([bad;5]).is_err());
  let bad=Account{balances:[11;5],reserves:[0;5],capacities:[10;5]};assert!(ResourceBook::new([bad;5]).is_err());
  let (networks,junctions)=fixtures();let mut b=ResourceBook::standard();
  let r=TransferRequest{from:1,to:2,site:84,kind:ResourceKind::Water,amount:u16::MAX,consent:[true,true],tick:1};
  assert!(b.transfer(&networks,&junctions,r).is_err());assert_eq!(b.receipts().len(),0);
 }
}
