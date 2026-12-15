//! USD-004: verify signed economic checkpoints against an external exact pin.
//! No signing service, key acquisition, payment or autonomous recovery.
use ed25519_dalek::{Signature,VerifyingKey};
use crate::symbiotic_recovery::{TrustedCheckpoint,PeriodInput,recover};
use crate::symbiotic_ledger::Ledger;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Envelope{pub ledger_id:[u8;16],pub custodian_id:[u8;16],pub checkpoint:TrustedCheckpoint,pub signature:[u8;64]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Pin{pub ledger_id:[u8;16],pub custodian_id:[u8;16],pub key:[u8;32],pub checkpoint:TrustedCheckpoint}
pub fn canonical(e:&Envelope)->Vec<u8>{
 let mut b=b"ANTON/USD/CHECKPOINT/1".to_vec();
 b.extend_from_slice(&e.ledger_id);b.extend_from_slice(&e.custodian_id);
 b.extend_from_slice(&e.checkpoint.opening.to_be_bytes());
 b.extend_from_slice(&e.checkpoint.periods.to_be_bytes());
 b.extend_from_slice(&e.checkpoint.tip);
 b.extend_from_slice(&e.checkpoint.balance.to_be_bytes());b
}
pub fn verify_recovery(e:&Envelope,p:&Pin,inputs:&[PeriodInput])->Result<Ledger,&'static str>{
 if p.ledger_id==[0;16]||p.custodian_id==[0;16]||e.ledger_id!=p.ledger_id||e.custodian_id!=p.custodian_id||e.checkpoint!=p.checkpoint{return Err("HOLD: independent pin mismatch")}
 let key=VerifyingKey::from_bytes(&p.key).map_err(|_|"HOLD: invalid key")?;
 key.verify_strict(&canonical(e),&Signature::from_bytes(&e.signature)).map_err(|_|"HOLD: signature")?;
 recover(e.checkpoint,inputs)
}
#[cfg(test)]mod tests{
 use super::*;
 use ed25519_dalek::{Signer,SigningKey};
 fn fixture()->(Envelope,Pin,SigningKey){
 let l=Ledger::new(20);let checkpoint=TrustedCheckpoint{opening:20,periods:0,tip:l.tip(),balance:20};
 let k=SigningKey::from_bytes(&[7;32]);let mut e=Envelope{ledger_id:[1;16],custodian_id:[2;16],checkpoint,signature:[0;64]};
 e.signature=k.sign(&canonical(&e)).to_bytes();
 let p=Pin{ledger_id:e.ledger_id,custodian_id:e.custodian_id,key:k.verifying_key().to_bytes(),checkpoint};(e,p,k)
 }
 #[test]fn valid(){let(e,p,_)=fixture();assert_eq!(verify_recovery(&e,&p,&[]).unwrap().balance(),20);}
 #[test]fn signature_mutations(){let(e,p,_)=fixture();for bit in 0..512{let mut a=e;a.signature[bit/8]^=1<<(bit%8);assert!(verify_recovery(&a,&p,&[]).is_err());}}
 #[test]fn wrong_key(){let(e,mut p,_)=fixture();p.key=SigningKey::from_bytes(&[8;32]).verifying_key().to_bytes();assert!(verify_recovery(&e,&p,&[]).is_err());}
 #[test]fn signed_substitution(){let(mut e,p,k)=fixture();e.ledger_id=[3;16];e.signature=k.sign(&canonical(&e)).to_bytes();assert!(verify_recovery(&e,&p,&[]).is_err());}
 #[test]fn signed_wrong_checkpoint(){let(mut e,p,k)=fixture();e.checkpoint.balance+=1;e.signature=k.sign(&canonical(&e)).to_bytes();assert!(verify_recovery(&e,&p,&[]).is_err());}
 #[test]fn signature_not_sufficient(){let(mut e,mut p,k)=fixture();e.checkpoint.balance+=1;p.checkpoint=e.checkpoint;e.signature=k.sign(&canonical(&e)).to_bytes();assert!(verify_recovery(&e,&p,&[]).is_err());}
}
