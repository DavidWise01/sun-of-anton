"""USD-032: integrated synthetic monthly distribution; all amounts integer cents.
No real identities, payment instructions, custody verification or financial transfers.
"""
from pathlib import Path
from hashlib import sha256
from itertools import product
from collections import defaultdict
import json

ROOT=Path(__file__).resolve().parent
PINS={"usd-029":"1f5e58d8ac6b24ece6cf4bf12993675cef0141352ed859a4fd118184b2242207",
      "usd-030":"1c2bf3e3bd9a2daeb56901ae6e8853d73357b8a913705b22913223b76ee46d7d",
      "usd-031":"00f43ca27e339b379435182a15e5b8441e411a539af872fae74946592f2bb706"}
BP=10000

def allocate(capacity, money, turn=0):
    """Bounded pro-rata integer allocation; rotate equal fractional-remainder ties."""
    if type(money) is not int or money<0 or any(type(x) is not int or x<0 for x in capacity):
        raise ValueError("invalid allocation")
    total=sum(capacity)
    if total==0:return [0]*len(capacity)
    money=min(money,total)
    out=[money*c//total for c in capacity]
    n=len(capacity)
    order=sorted(range(n),key=lambda i: (-(money*capacity[i]%total),(i-turn)%n))
    for i in order[:money-sum(out)]:out[i]+=1
    assert sum(out)==money and all(0<=x<=c for x,c in zip(out,capacity))
    return out

def profile(ref,age,target,consent=True):
    return dict(carbon="C-"+ref,silicon="S-"+ref,age=age,target=target,consent=consent)

def enroll(records,policy):
    seen=set();active=[]
    for r in records:
        if (not isinstance(r,dict) or set(r)!={"carbon","silicon","age","target","consent"}
            or any(not isinstance(r[k],str) or not r[k] for k in ("carbon","silicon"))
            or r["carbon"]==r["silicon"] or type(r["age"]) is not int or type(r["target"]) is not int
            or type(r["consent"]) is not bool):raise ValueError("malformed registry record")
        if r["carbon"] in seen or r["silicon"] in seen:raise ValueError("duplicate identity")
        seen.update((r["carbon"],r["silicon"]))
        if r["consent"] and policy["age_min"]<=r["age"]<=policy["age_max"]:
            # Already qualified synthetic target from USD-029; not claim authentication.
            maximum=policy["base"]+(r["age"]-18)*5000//44+3000+100*min(20,r["age"]-18)
            minimum=policy["base"]+(r["age"]-18)*5000//44
            if not minimum<=r["target"]<=maximum:raise ValueError("target outside age-specific bounds")
            active.append(r)
    return sorted(active,key=lambda r:r["carbon"])

def month(active,base,operation,silicon,opening,inflow,goal,turn):
    if any(type(v) is not int or v<0 for v in (base,operation,silicon,opening,inflow,goal)):
        raise ValueError("invalid budget")
    n=len(active);available=opening+inflow
    op=min(available,n*operation);available-=op
    s=min(available,n*silicon);available-=s
    floors=allocate([base]*n,available,turn);available-=sum(floors)
    bonuses=allocate([r["target"]-base for r in active],max(0,available-goal),turn)
    available-=sum(bonuses)
    payments=[a+b for a,b in zip(floors,bonuses)]
    assert opening+inflow==available+op+s+sum(payments)
    assert all(0<=p<=r["target"] for p,r in zip(payments,active))
    assert sum(bonuses)==0 or (available>=goal and sum(floors)==n*base)
    assert max(floors,default=0)-min(floors,default=0)<=1
    cohorts=defaultdict(list)
    for r,p in zip(active,payments):cohorts[(r["age"],r["target"])].append(p)
    return dict(opening=opening,inflow=inflow,operations=op,silicon=s,carbon_floor=sum(floors),
                enhancement=sum(bonuses),carbon_total=sum(payments),closing_cash=available,
                floor_shortfall=n*base-sum(floors),mandatory_shortfall=n*(base+operation+silicon)-sum(floors)-op-s,
                target_shortfall=sum(r["target"] for r in active)-sum(payments),
                cohorts=[dict(age=a,target=t,count=len(v),paid_total=sum(v),minimum=min(v),maximum=max(v))
                         for (a,t),v in sorted(cohorts.items())])

def simulate(active,b,s,months,opening,goal,level,annual):
    cash=opening;records=[]
    # Month-by-month settled contribution assumption; allocate annual total
    # exactly over a 12-month cycle before each period's scenario markdown.
    for i in range(months):
        inflow=(annual//12+(i%12<annual%12))*level//BP
        r=month(active,b,s[0],s[1],cash,inflow,goal,i);r["month"]=i+1
        records.append(r);cash=r["closing_cash"]
    fields=("inflow","operations","silicon","carbon_floor","enhancement","carbon_total",
            "floor_shortfall","mandatory_shortfall","target_shortfall")
    summary={k:sum(r[k] for r in records) for k in fields}
    assert opening+summary["inflow"]==cash+summary["operations"]+summary["silicon"]+summary["carbon_total"]
    return dict(months=months,opening_cash=opening,closing_cash=cash,goal=goal,
                revenue_level_bps=level,summary=summary,records=records)

def main():
    sources={}
    for name,pin in PINS.items():
        raw=(ROOT/(name+"-results.json")).read_bytes();assert sha256(raw).hexdigest()==pin
        sources[name]=json.loads(raw)
    p,b,r=(sources[k] for k in ("usd-029","usd-030","usd-031"))
    base=p["base"];n=b["budget"]["n"]; costs=(b["budget"]["operations"]//n,b["budget"]["silicon"]//n)
    targets=[p["examples"][k]["total"] for k in ("minimum_age","overlap","maximum")]
    active=enroll([profile(str(i).zfill(5),age,target) for i,(age,target) in enumerate(
        [(18,targets[0])]*(n//4)+[(40,targets[1])]*(n//2)+[(62,targets[2])]*(n//4))],p)
    annual=r["pilot"]["modeled_contribution"]
    mandatory=n*(base+sum(costs));goal=mandatory*6
    assert sum(x["target"] for x in active)==b["budget"]["carbon_target"]
    examples={k:simulate(active,base,costs,m,o,goal,l,annual) for k,m,o,l in [
        ("normal",12,goal,10000),("half_revenue",12,goal,5000),
        ("quarter_revenue",12,goal,2500),("six_month_interruption",6,goal,0),
        ("twelve_month_interruption",12,goal,0),("rebuild_reserve",12,0,10000)]}
    e=examples;full=e["normal"];half=e["half_revenue"];zero=e["twelve_month_interruption"]
    checks={"three_predecessor_digests":True,"eligible_cohort_count":len(active)==10000,
        "full_income_target":sum(x["target"] for x in active)==157500000,
        "full_annual_revenue":full["summary"]["inflow"]==2850000000,
        "normal_target_funded":full["summary"]["target_shortfall"]==0,
        "normal_closing_cash":full["closing_cash"]==1470000000,
        "half_revenue_foundation":half["summary"]["floor_shortfall"]==0,
        "half_revenue_extras":half["summary"]["enhancement"]==45000000,
        "six_month_floor_funded":e["six_month_interruption"]["summary"]["floor_shortfall"]==0,
        "six_month_zero_cash":e["six_month_interruption"]["closing_cash"]==0,
        "twelve_month_floor_deficit":zero["summary"]["floor_shortfall"]==600000000,
        "twelve_month_no_extra":zero["summary"]["enhancement"]==0,
        "rebuild_no_initial_enhancement":e["rebuild_reserve"]["records"][0]["enhancement"]==0,
        "age_eligibility":len(enroll([profile("a",17,0),profile("b",18,10000),profile("c",62,20000),profile("d",63,0)],p))==2,
        "optional_enrollment":len(enroll([profile("a",18,10000,False)],p))==0,
        "age_specific_bound":False,"duplicate_uuid_rejected":False,
        "cross_uuid_duplicate_rejected":False}
    for key,rows in [
        ("age_specific_bound",[profile("a",18,20000)]),
        ("duplicate_uuid_rejected",[profile("a",18,10000),profile("a",18,10000)]),
        ("cross_uuid_duplicate_rejected",[profile("a",18,10000),dict(profile("b",18,10000),carbon="S-a")])]:
        try:enroll(rows,p)
        except ValueError:checks[key]=True
    count=0
    for caps in product(range(5),repeat=4):
        for budget in range(18):
            for turn in range(4):
                a=allocate(caps,budget,turn)
                assert sum(a)==min(sum(caps),budget)
                if sum(caps):
                    for x,c in zip(a,caps):
                        ideal=min(sum(caps),budget)*c
                        assert ideal//sum(caps)<=x<=(ideal+sum(caps)-1)//sum(caps)
                count+=1
    checks["allocation_census"]=count==45000
    checks["rotation_tie_cycle"]=[sum(allocate([1]*4,1,t)[i] for t in range(4)) for i in range(4)]==[1]*4
    assert all(checks.values()),checks
    report=dict(schema="USD-032",synthetic=True,currency="USD cents",pins=PINS,
        participants=n,monthly_carbon_target=b["budget"]["carbon_target"],monthly_mandatory=mandatory,
        monthly_operations=n*costs[0],monthly_silicon=n*costs[1],reserve_goal=goal,
        annual_contribution=annual,cohort_targets=targets,examples=examples,
        named_passed=sum(checks.values()),checks=checks,allocation_cases=count,
        real_payments=0,external_finality="HOLD",
        limitations="Synthetic prequalified cohort targets; no real identity proof, personal tracking, settlement, or arrears recovery. Operating and silicon costs are modeled mandatory and precede carbon floor. Reserve goal gates enhancements only. BTC mark excluded from spendable cash. Consent withdrawal applies prospectively; no real accrued entitlements adjudicated.")
    (ROOT/"usd-032-results.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print({k:report[k] for k in ("named_passed","allocation_cases","participants","annual_contribution")})
    for k,v in examples.items():
        print(k, "closing cash",v["closing_cash"]/100,"floor shortfall",v["summary"]["floor_shortfall"]/100,"target shortfall",v["summary"]["target_shortfall"]/100)
if __name__=="__main__":main()
