"""USD-045: synthetic adaptive treasury; no real transfers or financial advice."""
from itertools import product
from dataclasses import dataclass, asdict
import json

PREDECESSOR = "e94761ac9ec2f654d72c65be2ef9969d4858e2b8"
OPENING = 6_880_000
# Inherited USD-043/044 modeled allocations, for 100 synthetic participant pairs.
SILICON = 100_000
FOUNDATION = 1_000_000
ENHANCEMENT = 750_000
DIVIDEND = 585_000
MANDATORY = SILICON + FOUNDATION
GOAL = 6 * MANDATORY
NAMES = ("silicon", "foundation", "enhancement", "dividend")
CAPS = (SILICON, FOUNDATION, ENHANCEMENT, DIVIDEND)

@dataclass(frozen=True)
class Epoch:
    opening: int
    revenue: int
    silicon: int
    foundation: int
    enhancement: int
    dividend: int
    closing: int
    mandatory_shortfall: int
    foundation_shortfall: int
    reserve_gap: int

def allocate(opening, revenue):
    if type(opening) is not int or type(revenue) is not int or min(opening,revenue)<0:
        raise ValueError("nonnegative integer cents required")
    cash=opening+revenue
    silicon=min(SILICON,cash); cash-=silicon
    foundation=min(FOUNDATION,cash); cash-=foundation
    enhancement=min(ENHANCEMENT,max(0,cash-GOAL));cash-=enhancement
    dividend=min(DIVIDEND,max(0,cash-GOAL));cash-=dividend
    return Epoch(opening,revenue,silicon,foundation,enhancement,dividend,cash,
                 MANDATORY-silicon-foundation,FOUNDATION-foundation,max(0,GOAL-cash))

def check(e):
    paid=tuple(getattr(e,n) for n in NAMES)
    supply=e.opening+e.revenue
    assert e.closing>=0
    assert all(0<=x<=c for x,c in zip(paid,CAPS))
    assert supply==e.closing+sum(paid)
    # Independent closed-form budget oracle per priority tier.
    assert e.silicon==min(SILICON,supply)
    assert e.foundation==min(FOUNDATION,max(0,supply-SILICON))
    discretionary=max(0,supply-MANDATORY-GOAL)
    assert e.enhancement==min(ENHANCEMENT,discretionary)
    assert e.dividend==min(DIVIDEND,max(0,discretionary-ENHANCEMENT))
    assert e.mandatory_shortfall==max(0,MANDATORY-supply)
    assert e.foundation_shortfall==FOUNDATION-e.foundation
    assert e.reserve_gap==max(0,GOAL-e.closing)
    if e.enhancement or e.dividend:
        assert e.mandatory_shortfall==0 and e.closing>=GOAL

def simulate(opening, revenues):
    cash=opening;records=[]
    for rev in revenues:
        e=allocate(cash,rev);check(e);records.append(e);cash=e.closing
    assert opening+sum(x.revenue for x in records)==cash+sum(sum(getattr(x,n) for n in NAMES) for x in records)
    assert all(x.closing==y.opening for x,y in zip(records,records[1:]))
    return records

def summary(rows):
    return {"opening":rows[0].opening,"closing":rows[-1].closing,
        "revenue":sum(r.revenue for r in rows),
        **{n:sum(getattr(r,n) for r in rows) for n in NAMES},
        "mandatory_shortfall":sum(r.mandatory_shortfall for r in rows),
        "foundation_shortfall":sum(r.foundation_shortfall for r in rows),
        "months_below_reserve_target":sum(r.reserve_gap>0 for r in rows)}

def main():
    levels=(0,500_000,1_100_000,2_000_000,3_000_000)
    starts=(0,100_000,GOAL,OPENING)
    paths=transitions=0
    for opening in starts:
        for seq in product(levels,repeat=5):
            rows=simulate(opening,seq)
            paths+=1;transitions+=len(rows)
    configs={
        "steady":[3_000_000]*12,
        "six_month_outage":[0]*6+[3_000_000]*6,
        "twelve_month_outage":[0]*12,
        "variable":[3_000_000,0,500_000,2_000_000,1_100_000,3_000_000]*2,
    }
    examples={}
    for name,rev in configs.items():
        rows=simulate(OPENING,rev)
        examples[name]={"summary":summary(rows),"epochs":[asdict(r)|{"month":i+1} for i,r in enumerate(rows)]}
    assert examples["steady"]["summary"]["closing"]==13_660_000
    assert examples["six_month_outage"]["summary"]["foundation_shortfall"]==0
    assert examples["twelve_month_outage"]["summary"]["foundation_shortfall"]==5_820_000
    report={"schema":"USD-045","synthetic":True,"predecessor_blob":PREDECESSOR,
        "opening_cents":OPENING,"mandatory_monthly_cents":MANDATORY,
        "liquid_reserve_goal_cents":GOAL,"monthly_full_allocation_cents":sum(CAPS),
        "history_paths":paths,"path_transition_checks":transitions,
        "annual_scenario_transition_checks":sum(len(x["epochs"]) for x in examples.values()),
        "examples":examples,"real_payments":0,"external_finality":"HOLD",
        "limitations":"Inherited 100-pair allocation-only sandbox; administration, taxes, BTC, custody and actual payments excluded. Silicon precedes carbon foundation as in USD-032; no unpaid amount automatically becomes arrears."}
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=="__main__":
    main()
