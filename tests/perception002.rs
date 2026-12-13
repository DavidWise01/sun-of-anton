// PERCEPTION-002: bounded deterministic internal regulation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum State { Unknown, Uncertain, Stable, Change }
#[derive(Clone,Debug,PartialEq,Eq)]
struct Anton { last:Option<i32>, prediction:Option<i32>, noise:i32, tick:u64 }
impl Anton {
 fn new()->Self{Self{last:None,prediction:None,noise:0,tick:0}}
 fn observe(&mut self, sample:Option<i32>)->State{
 self.tick+=1;
 let Some(x)=sample.filter(|x|(0..=1000).contains(x)) else{return State::Unknown};
 let Some(previous)=self.last else{self.last=Some(x);self.prediction=Some(x);return State::Uncertain};
 let error=(x-self.prediction.unwrap()).abs();
 let threshold=(3*self.noise+10).clamp(10,250);
 let state=if error>threshold{State::Change}else{State::Stable};
 // Regulation occurs after classification: no current-sample leakage.
 self.noise=(7*self.noise+(x-previous).abs())/8;
 self.prediction=Some((3*self.prediction.unwrap()+x)/4);
 self.last=Some(x);
 state
 }
}
#[test]
fn automatic_regulation(){let mut a=Anton::new();assert_eq!(a.observe(None),State::Unknown);assert_eq!(a.observe(Some(400)),State::Uncertain);for _ in 0..32{assert_eq!(a.observe(Some(400)),State::Stable);}assert_eq!(a.observe(Some(800)),State::Change);let prior=(a.last,a.prediction,a.noise);assert_eq!(a.observe(None),State::Unknown);assert_eq!((a.last,a.prediction,a.noise),prior);for _ in 0..128{a.observe(Some(800));}assert_eq!(a.observe(Some(800)),State::Stable);}
#[test]
fn deterministic_replay(){let mut a=Anton::new();let mut b=Anton::new();for t in 0..360{let x=if t%17==0{None}else{Some((t*73)%1001)};assert_eq!(a.observe(x),b.observe(x));assert_eq!(a,b);assert!((0..=1000).contains(&a.noise));}}
