"""USD-052: synthetic quota-monotone temporal equity via unit-job windows."""
from fractions import Fraction as F
from hashlib import sha1,sha256
from heapq import heappop,heappush
from itertools import product
from pathlib import Path
import json, random, runpy

BASE="85612b9843ca3869d7c658e3c4b6ca3d75281b9b"
PINS={"usd-051.py":"615b8f338e2ce1ff3f13d9b655461ed5e154afb7",
      "usd-051-results.json":"401f33994687a65e915ac484c279485da3492483"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor mismatch: "+name)
prev=runpy.run_path(str(Path(__file__).with_name("usd-051.py")))
old=prev["old"]; TIERS=prev["TIERS"]; canonical=prev["canonical"]
cents=prev["cents"]; normalize=prev["normalize"]; entitlement=prev["entitlement"]

def allocate(vec,budget,prior):
    """All budgets are prefixes of a single EDF schedule; fixed prior and caps."""
    cents(budget)
    if len({k for k,c in vec})!=len(vec):raise ValueError("duplicate key")
    for k,c in vec:cents(c)
    C=sum(c for k,c in vec);B=min(C,budget)
    positive=[(k,c) for k,c in vec if c]
    rank={k:i for i,k in enumerate(sorted((k for k,c in positive),
                                 key=lambda k:(-prior.get(k,F(0)),k)))}
    a={k:0 for k,c in vec}
    if B==C:a=dict(vec)
    elif B and len({c for k,c in positive})==1:
        order=sorted(rank,key=rank.get)
        rounds,extra=divmod(B,len(order))
        for i,k in enumerate(order):a[k]=rounds+int(i<extra)
    elif B:
        # The kth cent of a participant is legal in its release/deadline window.
        # One pending job per participant suffices because windows are ordered.
        caps=dict(positive);pending=[];ready=[]
        def enqueue(k,j):
            c=caps[k]
            if j<=c:
                release=(j-1)*C//c+1;deadline=(j*C+c-1)//c
                heappush(pending,(release,deadline,rank[k],k,j))
        for k,c in positive:enqueue(k,1)
        for t in range(1,B+1):
            while pending and pending[0][0]<=t:
                release,deadline,r,k,j=heappop(pending)
                heappush(ready,(deadline,r,k,j))
            assert ready
            deadline,r,k,j=heappop(ready)
            assert t<=deadline and j==a[k]+1
            a[k]+=1;enqueue(k,j+1)
    q={k:F(B*c,C) if C else F(0) for k,c in vec}
    d=prior.copy()
    for k in a:d[k]=prior.get(k,F(0))+q[k]-a[k]
    assert sum(a.values())==B and all(0<=a[k]<=c and abs(a[k]-q[k])<1 for k,c in vec)
    assert sum(d.values(),F(0))==sum(prior.values(),F(0))
    return a,d,q

def oracle(vec,prior):
    # Independent explicit job enumeration; an EDF prefix is generated once.
    C=sum(c for k,c in vec)
    slots=[( (j-1)*C//c+1, (j*C+c-1)//c, k, j)
           for k,c in vec for j in range(1,c+1)]
    a={k:0 for k,c in vec};out=[a.copy()]
    for t in range(1,C+1):
        allowed=[x for x in slots if x[0]<=t<=x[1]]
        assert allowed
        item=min(allowed,key=lambda z:(z[1],-prior.get(z[2],F(0)),z[2],z[3]))
        slots.remove(item);a[item[2]]+=1;out.append(a.copy())
    assert not slots
    return out

def step(s,epoch,profiles,revenue):
    cents(epoch);cents(revenue)
    if epoch!=s["epoch"]+1:raise ValueError("next epoch only")
    profiles=normalize(profiles);caps=[entitlement(p) for p in profiles]
    vectors=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
    reserve=6*sum(c[0]+c[1] for c in caps);opening=s["cash"];cash=opening+revenue
    versions=[];register=[];paid=[];rows=[]
    for j,t in enumerate(TIERS):
        vec=vectors[j];changed=vec!=s["vectors"][j]
        version=s["versions"][j]+int(changed)
        budget=cash if j<2 else max(0,cash-reserve)
        a,d,q=allocate(vec,budget,s["register"][j])
        B=sum(a.values());cash-=B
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
    body=dict(schema="USD-052",epoch=epoch,profiles=list(map(list,profiles)),revenue=revenue,
      opening=opening,closing=cash,reserve_target=reserve,previous=s["head"],tiers=rows)
    record=body|{"digest":sha256(canonical(body)).hexdigest()}
    return dict(epoch=epoch,cash=cash,head=record["digest"],vectors=vectors,versions=versions,
      register=register,lifetime_paid=paid),record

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

def main():
    keys=("A","B","C")
    cases=changes=old_drops=repaired=0;worst_delta=F(0);witness=None
    for claims in product(range(4),repeat=3):
        vec=tuple(zip(keys,claims))
        for x,y in product(range(-2,3),repeat=2):
            prior=dict(zip(keys,map(F,(x,y,-x-y))))
            refs=oracle(vec,prior);last=last_old=None
            for B,ref in enumerate(refs):
                a,d,q=allocate(vec,B,prior)
                assert a==ref and allocate(tuple(reversed(vec)),B,prior)==(a,d,q)
                oa,od,_=prev["allocate"](vec,B,prior)
                delta=prev["score"](d)-prev["score"](od)
                assert delta>=0;worst_delta=max(worst_delta,delta)
                if last is not None:
                    assert all(a[k]>=last[k] for k in keys);changes+=1
                    if any(oa[k]<last_old[k] for k in keys):
                        old_drops+=1;repaired+=1
                        if witness is None:
                            witness=dict(claims=list(claims),prior={k:str(v) for k,v in prior.items()},
                                budget=B,old_lower=last_old,old_higher=oa,new_lower=last,new_higher=a)
                last,last_old=a,oa;cases+=1
    assert old_drops==139 and repaired==139
    # Broader randomized all-budget sweeps, exact independent quota oracle.
    rng=random.Random(52);wide_cases=wide_adj=0;max_n=0
    for _ in range(240):
        n=rng.randrange(2,13);max_n=max(n,max_n)
        vec=tuple((str(i),rng.randrange(0,13)) for i in range(n))
        values=[F(rng.randrange(-10,11),3) for i in range(n-1)]
        prior=dict(zip((k for k,c in vec),values+[-sum(values)]))
        refs=oracle(vec,prior);last=None
        for B,ref in enumerate(refs):
            a,d,q=allocate(vec,B,prior);assert a==ref
            if last is not None:
                assert all(a[k]>=last[k] for k,c in vec);wide_adj+=1
            last=a;wide_cases+=1
    # Reconstruct and retain both predecessor receipts.
    r50=json.loads(Path(__file__).with_name("usd-050-results.json").read_text())
    r51=json.loads(Path(__file__).with_name("usd-051-results.json").read_text())
    prefix50=r50["example"];prefix51=r51["new_records"]
    opening=prefix50[0]["opening"]
    s50,regen50=old["simulate"](opening,[(r["profiles"],r["revenue"]) for r in prefix50])
    assert canonical(regen50)==canonical(prefix50) and s50["head"]==r51["migration_head"]
    s51,regen51=prev["simulate"](s50,[(r["profiles"],r["revenue"]) for r in prefix51])
    assert canonical(regen51)==canonical(prefix51) and s51["head"]==r51["new_head"]
    frozen=canonical(prefix50+prefix51)
    plan=[([("A",31,3,1),("D",19,0,0)],11001),
          ([("A",31,3,1),("C",19,1,0),("D",19,0,0)],22001),
          ([("C",19,1,0),("D",19,0,0)],11001)]
    state,suffix=simulate(s51,plan)
    assert suffix[0]["previous"]==s51["head"] and canonical(prefix50+prefix51)==frozen
    assert replay(s51,suffix,state["head"])
    _,alt=simulate(s51,plan[:1]+[([],0)]);assert alt[:1]==suffix[:1]
    corrupt=json.loads(json.dumps(suffix));corrupt[0]["tiers"][0]["paid"]+=1
    negative=[corrupt,suffix[1:],suffix[:-1],suffix[::-1],suffix[:1]+suffix]
    assert all(not replay(s51,x,state["head"]) for x in negative)
    assert not replay(s51,suffix,"f"*64)
    # Same synthetic policy and revenue. Measure end-of-history fairness, not a theorem.
    hist=epochs=tiers=better=tied=worse=0;worst52=worst51=worst50=F(0)
    rng=random.Random(520)
    for _ in range(60):
        opening=rng.randrange(450001);plan=[]
        for e in range(18):
            roster=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4))
                    for i in range(7) if rng.randrange(5)]
            plan.append((roster,rng.randrange(150001)))
        a,ar=simulate(old["initial"](opening),plan)
        b,br=prev["simulate"](old["initial"](opening),plan)
        c,cr=old["simulate"](opening,plan)
        assert replay(old["initial"](opening),ar,a["head"])
        for aa,bb,cc in zip(ar,br,cr):
            assert aa["closing"]==bb["closing"]==cc["closing"]
            for x,y,z in zip(aa["tiers"],bb["tiers"],cc["tiers"]):
                assert x["paid"]==y["paid"]==z["paid"] and x["claims"]==y["claims"]==z["claims"]
                assert sum(F(v) for v in x["lifetime_rounding_cents"].values())==0
                tiers+=1
            epochs+=1
        v=sum(prev["score"](d) for d in a["register"]);u=sum(prev["score"](d) for d in b["register"])
        better+=v<u;tied+=v==u;worse+=v>u
        worst52=max(worst52,prev["peak"](a));worst51=max(worst51,prev["peak"](b));worst50=max(worst50,prev["peak"](c))
        hist+=1
    print(json.dumps(dict(schema="USD-052",predecessor_commit=BASE,predecessor_blobs=PINS,
      small_oracle_cases=cases,small_adjacent_checks=changes,previous_counterexamples=old_drops,
      repaired_counterexamples=repaired,first_witness=witness,wide_oracle_cases=wide_cases,
      wide_adjacent_checks=wide_adj,max_roster_in_wide=max_n,largest_one_step_squared_cost_increase=str(worst_delta),
      migrated_prefix_records=len(prefix50)+len(prefix51),migration_head=s51["head"],
      new_records=suffix,new_head=state["head"],history_rejections=len(negative)+1,
      histories=hist,epochs=epochs,tier_budget_comparisons=tiers,
      terminal_squared_residual_vs_051=dict(improved=better,tied=tied,worse=worse),
      max_terminal_abs_cents=dict(usd052=str(worst52),usd051=str(worst51),usd050=str(worst50)),
      synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Monotonicity holds for fixed prior and claims within one tier as budget rises; integrated lower tiers may receive newly available funds only after higher priorities and reserves. Deadline ties use historical residual as a priority, not debt. No global squared-residual optimum or lifetime discrepancy bound under arbitrary roster changes. Unequal partial budgets iterate per allocated unit, not yet large-scale optimized. No real identity data or payment integration."),indent=2,sort_keys=True))
if __name__=="__main__":main()
