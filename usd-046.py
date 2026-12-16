"""USD-046: synthetic participant allocation; integer cents; no payment operations."""
from dataclasses import dataclass
from fractions import Fraction
from itertools import product
import json
import random

PREDECESSOR="366c357cfa03815ecc92d2f98e11403aedeb0d3d"
PREDECESSOR_RESULT_BLOB="e627dab222798500bc6271999f332fbdea008ec4"
N=100
OPENING=6_880_000
RESERVE=6_600_000
TIERS=("silicon","foundation","enhancement","dividend")
CAPS=(100_000,1_000_000,750_000,585_000)

@dataclass(frozen=True)
class Pair:
    key: str
    cohort: int
    caps: tuple

def population():
    return tuple(Pair(f"pair-{i:03}",i//25,(1000,10000,(3000,6000,9000,12000)[i//25],5850)) for i in range(N))

def cents(x):
    if type(x) is not int or x<0: raise ValueError("nonnegative integer cents required")

def prorate(claims,budget,epoch):
    cents(budget);cents(epoch)
    claims=sorted(claims)
    ids=[k for k,_ in claims]
    if len(ids)!=len(set(ids)): raise ValueError("duplicate participant key")
    for _,c in claims: cents(c)
    total=sum(c for _,c in claims)
    budget=min(total,budget)
    if total==0: return {k:0 for k in ids}
    n=len(ids);offset=epoch%n
    base={k:budget*c//total for k,c in claims}
    remaining=budget-sum(base.values())
    ranked=sorted(range(n),key=lambda i:(-(budget*claims[i][1]%total),(i-offset)%n))
    for i in ranked[:remaining]:base[ids[i]]+=1
    return base

def settle(pairs,opening,revenue,epoch):
    cents(opening);cents(revenue);cents(epoch)
    pairs=sorted(pairs,key=lambda p:p.key)
    if len({p.key for p in pairs})!=len(pairs):raise ValueError("duplicate pair")
    if any(len(p.caps)!=len(TIERS) for p in pairs):raise ValueError("invalid cap vector")
    for p in pairs:
        for c in p.caps:cents(c)
    cash=opening+revenue
    allocations={}
    totals={}
    for j,tier in enumerate(TIERS):
        claims=[(p.key,p.caps[j]) for p in pairs]
        budget=min(sum(c for _,c in claims),cash if j<2 else max(0,cash-RESERVE))
        out=prorate(claims,budget,epoch)
        allocations[tier]=out;totals[tier]=sum(out.values());cash-=totals[tier]
    return {"opening":opening,"revenue":revenue,"closing":cash,"totals":totals,
        "allocations":allocations,"shortfalls":{t:sum(p.caps[j] for p in pairs)-totals[t] for j,t in enumerate(TIERS)}}

def check_prorate(claims,budget,epoch,out):
    claims=sorted(claims);keys=[k for k,c in claims]
    total=sum(c for k,c in claims);b=min(budget,total)
    assert set(out)==set(keys) and sum(out.values())==b
    if not total: assert all(v==0 for v in out.values());return
    ideal={k:Fraction(b*c,total) for k,c in claims}
    floors={k:f.numerator//f.denominator for k,f in ideal.items()}
    remainder={k:ideal[k]-floors[k] for k in keys}
    assert all(0<=out[k]<=c and abs(out[k]-ideal[k])<1 for k,c in claims)
    extra={k for k in keys if out[k]>floors[k]}
    offset=epoch%len(keys)
    order=keys[offset:]+keys[:offset]
    ranked=sorted(order,key=lambda k:remainder[k],reverse=True)
    assert extra==set(ranked[:b-sum(floors.values())])
    for c in set(c for _,c in claims):
        same=[out[k] for k,v in claims if v==c]
        assert max(same)-min(same)<=1

def check_settle(pairs,opening,revenue,epoch):
    r=settle(pairs,opening,revenue,epoch)
    assert r==settle(tuple(reversed(pairs)),opening,revenue,epoch)
    assert opening+revenue==r["closing"]+sum(r["totals"].values())
    assert r["closing"]>=0
    caps=[sum(p.caps[j] for p in pairs) for j in range(4)]
    supply=opening+revenue
    oracle=(min(caps[0],supply),min(caps[1],max(0,supply-caps[0])),
        min(caps[2],max(0,supply-sum(caps[:2])-RESERVE)),
        min(caps[3],max(0,supply-sum(caps[:3])-RESERVE)))
    assert tuple(r["totals"][t] for t in TIERS)==oracle
    for j,t in enumerate(TIERS):
        check_prorate([(p.key,p.caps[j]) for p in pairs],oracle[j],epoch,r["allocations"][t])
        assert r["shortfalls"][t]==caps[j]-oracle[j]
    return r

def main():
    small=0
    for v in product(range(4),repeat=3):
        claims=list(zip(("a","b","c"),v))
        for b in range(sum(v)+2):
            for e in range(3):
                out=prorate(claims,b,e)
                check_prorate(claims,b,e,out)
                assert out==prorate(list(reversed(claims)),b,e)
                small+=1
    # For identical claims and constant budget, a full tie-rotation cycle is exact.
    rotation=0
    claims=[(f"p{i:03}",100) for i in range(N)]
    for b in range(100):
        totals={k:0 for k,c in claims}
        for e in range(N):
            out=prorate(claims,b,e)
            for k,x in out.items():totals[k]+=x
            rotation+=1
        assert all(x==b for x in totals.values())
    pairs=population()
    assert tuple(sum(p.caps[j] for p in pairs) for j in range(4))==CAPS
    rng=random.Random(46);cases=0
    boundary=(0,100_000,1_100_000,7_700_000,8_450_000,9_035_000)
    for c in boundary:
        for delta in range(-100,101):
            if c+delta>=0:check_settle(pairs,c+delta,0,cases);cases+=1
    for i in range(1000):
        check_settle(pairs,rng.randrange(10_000_001),rng.randrange(3_000_001),i);cases+=1
    configs={"steady":[3_000_000]*12,"six_month_outage":[0]*6+[3_000_000]*6,
        "twelve_month_outage":[0]*12,"variable":[3_000_000,0,500_000,2_000_000,1_100_000,3_000_000]*2}
    annual={}
    for name,revs in configs.items():
        balance=OPENING;paid={t:0 for t in TIERS};cohorts=[{t:0 for t in TIERS} for _ in range(4)]
        by_pair={p.key:0 for p in pairs};monthly=[]
        for e,rev in enumerate(revs):
            r=check_settle(pairs,balance,rev,e);balance=r["closing"]
            for t in TIERS:
                paid[t]+=r["totals"][t]
                for p in pairs:cohorts[p.cohort][t]+=r["allocations"][t][p.key]
            for p in pairs:by_pair[p.key]+=r["allocations"]["foundation"][p.key]
            monthly.append({"month":e+1,"closing":balance,"foundation":r["totals"]["foundation"],
                "foundation_per_pair_min":min(r["allocations"]["foundation"].values()),
                "foundation_per_pair_max":max(r["allocations"]["foundation"].values())})
        assert OPENING+sum(revs)==balance+sum(paid.values())
        annual[name]={"closing":balance,"paid":paid,"foundation_shortfall":12*CAPS[1]-paid["foundation"],
            "annual_foundation_per_pair_min":min(by_pair.values()),"annual_foundation_per_pair_max":max(by_pair.values()),
            "cohort_allocations":cohorts,"months":monthly}
    expected={"steady":(13_660_000,0),"six_month_outage":(7_730_000,0),
        "twelve_month_outage":(0,5_820_000),"variable":(7_165_000,0)}
    for name,(closing,shortfall) in expected.items():
        assert (annual[name]["closing"],annual[name]["foundation_shortfall"])==(closing,shortfall)
    rejected=0
    for args in [([("a",1),("a",2)],1,0),([("a",-1)],1,0),([("a",1)],-1,0),
        ([("a",1)],1,-1),([("a",1)],1.5,0),([("a",True)],1,0)]:
        try:prorate(*args)
        except ValueError:rejected+=1
        else:raise AssertionError("invalid input admitted")
    example=check_settle(pairs,600_001,0,0)
    print(json.dumps({"schema":"USD-046","predecessor_commit":PREDECESSOR,"predecessor_result_blob":PREDECESSOR_RESULT_BLOB,
        "synthetic":True,"pairs":N,"reserve_cents":RESERVE,"caps_cents":dict(zip(TIERS,CAPS)),
        "small_proration_cases":small,"rotation_allocations":rotation,"stress_settlements":cases,
        "annual_monthly_settlements":48,"expected_rejections":rejected,"annual":annual,
        "example":{"supply":600001,"totals":example["totals"],"foundation_min":min(example["allocations"]["foundation"].values()),
        "foundation_max":max(example["allocations"]["foundation"].values())},
        "real_payments":0,"external_finality":"HOLD",
        "limitations":"Synthetic cohorts, anonymous ordinal keys, inherited silicon-first mandatory priority, no taxation, administration, Bitcoin, real payments or arrears. Largest remainder is quota fair within one epoch, not generally budget-monotone for heterogeneous claims."},indent=2,sort_keys=True))
if __name__=="__main__":main()
