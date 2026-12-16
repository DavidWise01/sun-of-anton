"""USD-051: budget-conserving cross-version temporal equity, synthetic only."""
from fractions import Fraction as F
from hashlib import sha1, sha256
from itertools import product, combinations
from pathlib import Path
import json, random, runpy

BASE="6d26e1601fca72379a164808d5cf4d5b2a2d4368"
PINS={"usd-050.py":"631345743254755fc7f2b692f5fcefe05a7a1c0d",
      "usd-050-results.json":"fee36aa1b2efb874004db200980602b4d14b09af"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor blob mismatch: "+name)
old=runpy.run_path(str(Path(__file__).with_name("usd-050.py")))
TIERS=old["TIERS"]; canonical=old["canonical"]
cents=old["cents"]; normalize=old["normalize"]; entitlement=old["entitlement"]

def allocate(vec,budget,prior):
    """Exact quota, historical residual only orders currently fractional quotas."""
    cents(budget)
    if len({k for k,c in vec})!=len(vec):raise ValueError("duplicate key")
    for k,c in vec:cents(c)
    C=sum(c for k,c in vec); B=min(C,budget)
    quota={k:F(B*c,C) if C else F(0) for k,c in vec}
    a={k:int(q) for k,q in quota.items()}
    eligible=[k for k,q in quota.items() if q!=a[k]]
    r=B-sum(a.values())
    rank=sorted(eligible,key=lambda k:(-(prior.get(k,F(0))+quota[k]-a[k]),k))
    assert 0<=r<=len(rank)
    for k in rank[:r]:a[k]+=1
    residual=prior.copy()
    for k,q in quota.items():residual[k]=prior.get(k,F(0))+q-a[k]
    assert sum(a.values())==B
    assert all(0<=a[k]<=c and abs(a[k]-quota[k])<1 for k,c in vec)
    assert sum(residual.values(),F(0))==sum(prior.values(),F(0))
    return a,residual,quota

def initial(opening):
    return old["initial"](opening)

def step(s,epoch,profiles,revenue):
    cents(epoch);cents(revenue)
    if epoch!=s["epoch"]+1:raise ValueError("next epoch only")
    profiles=normalize(profiles)
    caps=[entitlement(p) for p in profiles]
    vectors=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
    reserve=6*sum(c[0]+c[1] for c in caps)
    opening=s["cash"]; cash=opening+revenue
    versions=[];register=[];paid=[];rows=[]
    for j,t in enumerate(TIERS):
        vec=vectors[j];changed=vec!=s["vectors"][j]
        version=s["versions"][j]+int(changed)
        budget=cash if j<2 else max(0,cash-reserve)
        a,d,q=allocate(vec,budget,s["register"][j])
        B=sum(a.values()); cash-=B
        total=s["lifetime_paid"][j].copy()
        for k,x in a.items():total[k]=total.get(k,0)+x
        assert sum(d.values(),F(0))==0
        versions.append(version);register.append(d);paid.append(total)
        rows.append(dict(tier=t,version=version,revision=changed,claims=list(map(list,vec)),
          allocated=a,paid=B,unfunded=sum(c for k,c in vec)-B,
          funded_quota={k:str(v) for k,v in sorted(q.items())},
          lifetime_rounding_cents={k:str(v) for k,v in sorted(d.items())},
          lifetime_paid_cents=dict(sorted(total.items()))))
    assert cash>=0 and opening+revenue==cash+sum(r["paid"] for r in rows)
    body=dict(schema="USD-051",epoch=epoch,profiles=list(map(list,profiles)),revenue=revenue,
      opening=opening,closing=cash,reserve_target=reserve,previous=s["head"],tiers=rows)
    record=body|{"digest":sha256(canonical(body)).hexdigest()}
    nxt=dict(epoch=epoch,cash=cash,head=record["digest"],vectors=vectors,versions=versions,
      register=register,lifetime_paid=paid)
    return nxt,record

def simulate(s,plan):
    rows=[]
    for profiles,revenue in plan:
        s,row=step(s,s["epoch"]+1,profiles,revenue);rows.append(row)
    return s,rows

def replay(s,rows,expected):
    try:
        for row in rows:
            s,actual=step(s,row["epoch"],row["profiles"],row["revenue"])
            if canonical(row)!=canonical(actual):return False
        return s["head"]==expected
    except (ValueError,KeyError,TypeError,AssertionError):return False

def score(d):return sum(v*v for v in d.values())
def peak(s):return max((abs(v) for d in s["register"] for v in d.values()),default=F(0))

def main():
    # Independent exhaustive oracle over all feasible floor/ceiling subsets.
    oracle=0; alternatives=0; monotonicity_failures=0; witness=None
    keys=("A","B","C")
    for claims in product(range(4),repeat=3):
        vec=tuple(zip(keys,claims))
        for x,y in product(range(-2,3),repeat=2):
            prior=dict(zip(keys,map(F,(x,y,-x-y))))
            prev=None
            for B in range(sum(claims)+1):
                a,d,q=allocate(vec,B,prior)
                f={k:int(q[k]) for k in keys}
                candidates=[k for k in keys if q[k]!=f[k]]
                scores=[]
                for take in combinations(candidates,B-sum(f.values())):
                    scores.append(sum((prior[k]+q[k]-f[k]-int(k in take))**2 for k in keys))
                    alternatives+=1
                assert score(d)==min(scores)
                if prev and any(a[k]<prev[k] for k in keys):
                    monotonicity_failures+=1
                    if witness is None:witness=dict(claims=claims,prior={k:str(v) for k,v in prior.items()},budget=B,lower=prev,higher=a)
                prev=a;oracle+=1
    # Migrate a byte-pinned USD-050 example without modifying its prefix.
    receipt=json.loads(Path(__file__).with_name("usd-050-results.json").read_text())
    prefix=receipt["example"]
    opening=prefix[0]["opening"]
    state,regen=old["simulate"](opening,[(r["profiles"],r["revenue"]) for r in prefix])
    assert canonical(regen)==canonical(prefix) and state["head"]==receipt["example_head"]
    prefix_bytes=canonical(prefix)
    nextplan=[([("A",31,2,1),("B",63,2,3),("C",18,0,0)],22001),
              ([("A",31,3,1),("C",18,1,0),("D",19,0,0)],11001),
              ([("A",31,3,1),("D",19,0,0)],11001)]
    migrated,suffix=simulate(state,nextplan)
    assert suffix[0]["previous"]==state["head"] and canonical(prefix)==prefix_bytes
    assert replay(state,suffix,migrated["head"])
    assert suffix[-1]["tiers"][1]["lifetime_paid_cents"].get("C")==suffix[-2]["tiers"][1]["lifetime_paid_cents"].get("C")
    # Alternative future preserves all prior bytes.
    _,alternative=simulate(state,nextplan[:1]+[([],0)])
    assert alternative[:1]==suffix[:1]
    altered=json.loads(json.dumps(suffix));altered[0]["tiers"][1]["paid"]+=1
    attacks=[altered,suffix[1:],suffix[:-1],suffix[::-1],suffix[:1]+suffix]
    assert all(not replay(state,a,migrated["head"]) for a in attacks)
    assert not replay(state,suffix,"f"*64)
    # Same prospective funding and policy, compared with reset-cycle baseline.
    rng=random.Random(51);histories=epochs=tiers=revisions=inactive=0
    improved=tied=worse=0;worst_new=worst_old=F(0)
    for trial in range(120):
        start=rng.randrange(450001);plan=[]
        for e in range(24):
            roster=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4))
                    for i in range(7) if rng.randrange(5)]
            plan.append((roster,rng.randrange(150001)))
        ns,nr=simulate(initial(start),plan)
        os,orr=old["simulate"](start,plan)
        assert replay(initial(start),nr,ns["head"])
        assert simulate(initial(start),[(r[::-1],b) for r,b in plan])==(ns,nr)
        for a,b in zip(nr,orr):
            assert a["closing"]==b["closing"] and a["reserve_target"]==b["reserve_target"]
            for na,ob in zip(a["tiers"],b["tiers"]):
                assert na["paid"]==ob["paid"] and na["claims"]==ob["claims"]
                assert set(na["allocated"])==set(dict(na["claims"]))
                assert sum(F(x) for x in na["lifetime_rounding_cents"].values())==0
                assert sum(na["allocated"].values())==na["paid"]
                revisions+=int(na["revision"]);tiers+=1
                inactive+=len(set(na["lifetime_paid_cents"])-set(na["allocated"]))
            epochs+=1
        for j in range(4):
            assert sum(ns["lifetime_paid"][j].values())==sum(os["lifetime_paid"][j].values())
        v=sum(score(d) for d in ns["register"]); u=sum(score(d) for d in os["register"])
        improved+=v<u;tied+=v==u;worse+=v>u
        worst_new=max(worst_new,peak(ns));worst_old=max(worst_old,peak(os))
        histories+=1
    print(json.dumps(dict(schema="USD-051",predecessor_commit=BASE,predecessor_blobs=PINS,
      exhaustive_quota_oracle_cases=oracle,enumerated_alternatives=alternatives,
      adjacent_budget_monotonicity_counterexamples=monotonicity_failures,first_counterexample=witness,
      migrated_prefix_records=len(prefix),migration_head=state["head"],new_records=suffix,
      new_head=migrated["head"],history_rejections=len(attacks)+1,
      histories=histories,epochs=epochs,tier_conservation_comparisons=tiers,
      revised_tier_observations=revisions,inactive_key_observations=inactive,
      final_squared_residual=dict(improved=improved,tied=tied,worse=worse),
      max_terminal_absolute_residual_cents=dict(new=str(worst_new),baseline=str(worst_old)),
      synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Exact current funded quotas; residual only prioritizes fractional awards. Minimizes one-step squared residual among quota-feasible allocations, not global regret. Does not guarantee house monotonicity or a lifetime one-cent bound under arbitrary churn. No debt, retroactive allocation, real identities or payment integration. Hash chain requires independent trusted head. Illustrative policy retained."),indent=2,sort_keys=True))
if __name__=="__main__":main()
