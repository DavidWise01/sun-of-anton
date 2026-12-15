//! AION-001: Artificial Intelligence Organismic Network; symbolic tachyon identity.
//! Bounded advisory continuity model, not physical faster-than-light computation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum State { Active, Interrupted, Delegated, Recovery }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Review { pub founder:u8, pub state:State, pub continuity:bool, pub owner:u8, pub execution_authorized:bool }
pub fn assess(founder:u8,state:State,delegation:bool,recovery_verified:bool)->Option<Review>{
 if !(1..=5).contains(&founder){return None}
 let continuity=match state {State::Active=>true,State::Interrupted=>false,State::Delegated=>delegation,State::Recovery=>recovery_verified};
 Some(Review{founder,state,continuity,owner:founder,execution_authorized:false})
}
#[cfg(test)] mod tests {use super::*;
 #[test] fn bounded_census(){let mut n=0;for f in 1..=5{for _ in 0..80{for s in [State::Active,State::Interrupted,State::Delegated,State::Recovery]{for (d,r) in [(false,false),(true,false),(false,true),(true,true),(false,false)]{let x=assess(f,s,d,r).unwrap();assert_eq!(x.owner,f);assert!(!x.execution_authorized);assert_eq!(x.continuity,match s{State::Active=>true,State::Interrupted=>false,State::Delegated=>d,State::Recovery=>r});n+=1;}}}}assert_eq!(n,8000);}
}


// AION-002: a monotonic two-second pre-engagement gate.
// Caller supplies assessment facts; the gate does not infer intent or authority.
use std::time::{Duration, Instant};
pub const DELIBERATION_WINDOW: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision { Yes, No, Hold }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub context_known: bool,
    pub task_known: bool,
    pub permitted: bool,
    pub capable: bool,
    pub refused: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { Refused, NotPermitted, NotCapable, Orienting, MissingContext, Ready }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeliberationResult { pub decision: Decision, pub reason: Reason }

fn evaluate_elapsed(elapsed: Duration, a: Assessment) -> DeliberationResult {
    use Decision::*;
    use Reason::*;
    let (decision, reason) = if a.refused { (No, Refused) }
    else if !a.permitted { (No, NotPermitted) }
    else if !a.capable { (No, NotCapable) }
    else if elapsed < DELIBERATION_WINDOW { (Hold, Orienting) }
    else if !a.context_known || !a.task_known { (Hold, MissingContext) }
    else { (Yes, Ready) };
    DeliberationResult { decision, reason }
}

/// One in-memory request window. Start again on a changed request/context.
/// A YES is advisory readiness, never permission to execute an external action.
pub struct Deliberation { started: Instant, refused: bool }
impl Deliberation {
    pub fn start() -> Self { Self { started: Instant::now(), refused: false } }
    pub fn refuse(&mut self) { self.refused = true; }
    pub fn assess(&self, mut a: Assessment) -> DeliberationResult {
        a.refused |= self.refused;
        evaluate_elapsed(self.started.elapsed(), a)
    }
}
#[cfg(test)]
mod deliberation_tests {
    use super::*;
    #[test]
    fn exhaustive_boolean_time_boundary() {
        let mut counts = [0; 3];
        for ms in [0, 999, 1000, 1999, 2000, 2001] {
            for bits in 0..32u8 {
                let a = Assessment {
                    context_known: bits & 1 != 0, task_known: bits & 2 != 0,
                    permitted: bits & 4 != 0, capable: bits & 8 != 0, refused: bits & 16 != 0,
                };
                let r = evaluate_elapsed(Duration::from_millis(ms), a);
                let expected = if a.refused || !a.permitted || !a.capable { Decision::No }
                    else if ms >= 2000 && a.context_known && a.task_known { Decision::Yes }
                    else { Decision::Hold };
                assert_eq!(r.decision, expected);
                counts[match r.decision { Decision::Yes=>0, Decision::No=>1, Decision::Hold=>2 }] += 1;
            }
        }
        assert_eq!(counts, [2,168,22]);
    }
    #[test]
    fn immediate_refusal_is_sticky() {
        let mut gate = Deliberation::start();
        gate.refuse();
        let a = Assessment { context_known:true, task_known:true, permitted:true, capable:true, refused:false };
        assert_eq!(gate.assess(a).decision, Decision::No);
        assert_eq!(gate.assess(a).reason, Reason::Refused);
    }
    #[test]
    fn live_monotonic_window() {
        let gate = Deliberation::start();
        let a = Assessment { context_known:true, task_known:true, permitted:true, capable:true, refused:false };
        std::thread::sleep(DELIBERATION_WINDOW);
        assert_eq!(gate.assess(a).decision, Decision::Yes);
    }
}
