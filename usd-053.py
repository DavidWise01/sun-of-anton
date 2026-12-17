"""USD-053: exact bounded monotonic residual optimization, synthetic only."""
from fractions import Fraction as F
from hashlib import sha1,sha256
from itertools import product
from math import gcd,lcm
from pathlib import Path
import json,random,runpy

BASE="2ee2bd4ad907b1685a6548eca8c6b3518cd9bc9a"
PINS={"usd-052.py":"f36a196c53f06f5d5ea18b74f50d214bfb403b65",
      "usd-052-results.json":"52a34f5a11eb8a23790627bab8fac0e112fb047e"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor mismatch: "+name)
prev=runpy.run_path(str(Path(__file__).with_name("usd-052.py")))
p51=prev["prev"];old=prev["old"];TIERS=prev["TIERS"]
canonical=prev["canonical"];cents=prev["cents"];normalize=prev["normalize"];entitlement=prev["entitlement"]
MAX_ACTIVE=10;MAX_PERIOD=128

def primitive(vec):
    active=tuple(sorted((k,c) for k,c in vec if c))
    if not active:return (),(),1
    g=gcd(*(c for k,c in active))
    return tuple(k for k,c in active),tuple(c//g for k,c in active),g

def classify(vec):
    keys,c,g=primitive(vec)
    if not c:return "empty"
    if len(set(c))==1:return "equal"
    return "exact" if len(c)<=MAX_ACTIVE and sum(c)<=MAX_PERIOD else "deadline_fallback"

def optimal_schedule(keys,c,prior):
    """DP on current quota states. Integer scaled objective, stable lexicographic ties."""
    P=sum(c);n=len(c)
    if not n:return (),0,1,1
    D=lcm(P,*(prior.get(k,F(0)).denominator for k in keys))
    p=tuple(int(prior.get(k,F(0))*D) for k in keys)
    assert all(F(x,D)==prior.get(k,F(0)) for x,k in zip(p,keys))
    states={(0,)*n:(0,())};visited=1;edges=0
    for t in range(1,P+1):
        lo=tuple(t*x//P for x in c);hi=tuple((t*x+P-1)//P for x in c)
        q=tuple(p[i]+t*c[i]*(D//P) for i in range(n))
        # Each admissible residual is p_i + quota_i - allocation_i.
        terms=tuple({x:(q[i]-x*D)**2 for x in range(lo[i],hi[i]+1)} for i in range(n))
        nxt={}
        for a,(cost,path) in states.items():
            for i in range(n):
                if a[i]>=hi[i]:continue
                b=a[:i]+(a[i]+1,)+a[i+1:]
                if any(not lo[j]<=b[j]<=hi[j] for j in range(n)):continue
                edges+=1
                cand=(cost+sum(terms[j][b[j]] for j in range(n)),path+(i,))
                if b not in nxt or cand<nxt[b]:nxt[b]=cand
        assert nxt
        visited+=len(nxt);states=nxt
    cost,path=states[c]
    return tuple(keys[i] for i in path),F(cost,D*D),visited,edges

def allocate(vec,budget,prior):
    cents(budget)
    if len({k for k,c in vec})!=len(vec):raise ValueError("duplicate key")
    for k,c in vec:cents(c)
    C=sum(c for k,c in vec);B=min(C,budget);mode=classify(vec)
    if mode=="deadline_fallback":return prev["allocate"](vec,budget,prior)
    keys,c,g=primitive(vec);a={k:0 for k,c0 in vec}
    if B==C:a=dict(vec)
    elif B:
        P=sum(c);rounds,extra=divmod(B,P)
        for k,v in zip(keys,c):a[k]=rounds*v
        if mode=="equal":seq=tuple(sorted(keys,key=lambda k:(-prior.get(k,F(0)),k)))
        else:seq,_,_,_=optimal_schedule(keys,c,prior)
        for k in seq[:extra]:a[k]+=1
    q={k:F(B*v,C) if C else F(0) for k,v in vec};d=prior.copy()
    for k in a:d[k]=prior.get(k,F(0))+q[k]-a[k]
    assert sum(a.values())==B and all(0<=a[k]<=v and abs(a[k]-q[k])<1 for k,v in vec)
    assert sum(d.values(),F(0))==sum(prior.values(),F(0))
    return a,d,q

def brute(vec,prior):
    """Enumerate all feasible full paths without DP memoization; exact Fraction score."""
    keys=tuple(k for k,c in vec);caps=tuple(c for k,c in vec);C=sum(caps)
    best=None;count=0
    def walk(a,t,cost):
        nonlocal best,count
        if t>C:
            count+=1
            if best is None or cost<best:best=cost
            return
        for i in range(len(keys)):
            if a[i]>=caps[i]:continue
            b=a[:i]+(a[i]+1,)+a[i+1:]
            if any(not (t*c//C<=v<=(t*c+C-1)//C) for v,c in zip(b,caps)):continue
            new=cost+sum((prior.get(k,F(0))+F(t*c,C)-v)**2 for k,c,v in zip(keys,caps,b))
            walk(b,t+1,new)
    walk((0,)*len(keys),1,F(0))
    assert best is not None
    return best,count

def integrated_cost(allocator,vec,prior):
    total=F(0);last=None;checks=0
    for b in range(sum(v for k,v in vec)+1):
        a,d,q=allocator(vec,b,prior)
        if b:
            total+=sum(d[k]**2 for k,c in vec)
            assert all(a[k]>=last[k] for k,c in vec);checks+=1
        last=a
    return total,checks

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
          allocator_mode=classify(vec),allocated=a,paid=B,unfunded=sum(c for k,c in vec)-B,
          funded_quota={k:str(v) for k,v in sorted(q.items())},
          lifetime_rounding_cents={k:str(v) for k,v in sorted(d.items())},
          lifetime_paid_cents=dict(sorted(total.items()))))
    assert cash>=0 and opening+revenue==cash+sum(r["paid"] for r in rows)
    body=dict(schema="USD-053",epoch=epoch,profiles=list(map(list,profiles)),revenue=revenue,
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
    scenario=paths=adjacent=improved=tied=old_drops=0;max_gain=F(0);witness=None
    keys=("A","B","C")
    for caps in product(range(4),repeat=3):
        vec=tuple(zip(keys,caps))
        for x,y in product(range(-2,3),repeat=2):
            prior=dict(zip(keys,map(F,(x,y,-x-y))))
            exact,count=brute(vec,prior);paths+=count
            value,checks=integrated_cost(allocate,vec,prior)
            baseline,_=integrated_cost(prev["allocate"],vec,prior)
            assert value==exact and value<=baseline
            delta=baseline-value
            improved+=delta>0;tied+=delta==0;max_gain=max(max_gain,delta)
            if delta>0 and witness is None:
                witness=dict(claims=caps,prior={k:str(v) for k,v in prior.items()},
                  exact_cost=str(value),deadline_cost=str(baseline),
                  allocations=[allocate(vec,b,prior)[0] for b in range(sum(caps)+1)],
                  deadline_allocations=[prev["allocate"](vec,b,prior)[0] for b in range(sum(caps)+1)])
            last_old=None
            for B in range(sum(caps)+1):
                a,d,q=allocate(vec,B,prior)
                assert allocate(tuple(reversed(vec)),B,prior)==(a,d,q)
                oa=p51["allocate"](vec,B,prior)[0]
                if last_old is not None and any(oa[k]<last_old[k] for k in keys):old_drops+=1
                last_old=oa
            adjacent+=checks;scenario+=1
    assert old_drops==139
    # Special synthetic large/heterogeneous cases and deliberate fallback.
    fallback_cases=[tuple((str(i),i+1) for i in range(11)),(("A",70),("B",71))]
    fallback_adj=0
    for vec in fallback_cases:
        assert classify(vec)=="deadline_fallback"
        _,c=integrated_cost(allocate,vec,{});fallback_adj+=c
        for B in range(sum(x for k,x in vec)+1):
            assert allocate(vec,B,{})==prev["allocate"](vec,B,{})
    scaled=(("A",3000),("B",6000),("C",9000))
    keys2,c2,g=primitive(scaled);assert g==3000 and c2==(1,2,3)
    seq,primitive_cost,visited,edges=optimal_schedule(keys2,c2,{})
    for B in (0,1,5,6,7,999,17999,18000):
        a,d,q=allocate(scaled,B,{})
        r,e=divmod(B,6)
        assert a=={k:r*v+seq[:e].count(k) for k,v in zip(keys2,c2)}
    # Regenerate predecessor receipts, preserving all ten original rows.
    r50=json.loads(Path(__file__).with_name("usd-050-results.json").read_text())
    r51=json.loads(Path(__file__).with_name("usd-051-results.json").read_text())
    r52=json.loads(Path(__file__).with_name("usd-052-results.json").read_text())
    p0,p1,p2=r50["example"],r51["new_records"],r52["new_records"]
    s0,a0=old["simulate"](p0[0]["opening"],[(r["profiles"],r["revenue"]) for r in p0])
    s1,a1=p51["simulate"](s0,[(r["profiles"],r["revenue"]) for r in p1])
    s2,a2=prev["simulate"](s1,[(r["profiles"],r["revenue"]) for r in p2])
    assert canonical(a0+a1+a2)==canonical(p0+p1+p2) and s2["head"]==r52["new_head"]
    frozen=canonical(p0+p1+p2)
    plan=[([("C",19,1,0),("D",19,0,0)],11001),
          ([("C",19,1,1),("D",20,0,0),("E",18,0,0)],22001),
          ([("D",20,0,0),("E",18,0,0)],11001)]
    state,suffix=simulate(s2,plan)
    assert suffix[0]["previous"]==s2["head"] and canonical(p0+p1+p2)==frozen
    assert replay(s2,suffix,state["head"])
    _,alt=simulate(s2,plan[:1]+[([],0)]);assert alt[:1]==suffix[:1]
    bad=json.loads(json.dumps(suffix));bad[0]["tiers"][0]["paid"]+=1
    controls=[bad,suffix[1:],suffix[:-1],suffix[::-1],suffix[:1]+suffix]
    assert all(not replay(s2,x,state["head"]) for x in controls)
    assert not replay(s2,suffix,"f"*64)
    # Same USD-052 seeded policy and revenue histories.
    rng=random.Random(520);hist=epochs=tiers=better=equal=worse=0
    peak53=peak52=F(0);modes={};partial_modes={}
    for _ in range(60):
        opening=rng.randrange(450001);plan=[]
        for e in range(18):
            roster=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4))
                    for i in range(7) if rng.randrange(5)]
            plan.append((roster,rng.randrange(150001)))
        a,ar=simulate(old["initial"](opening),plan)
        b,br=prev["simulate"](old["initial"](opening),plan)
        assert replay(old["initial"](opening),ar,a["head"])
        for aa,bb in zip(ar,br):
            assert aa["closing"]==bb["closing"]
            for x,y in zip(aa["tiers"],bb["tiers"]):
                assert x["paid"]==y["paid"] and x["claims"]==y["claims"]
                mode=x["allocator_mode"];modes[mode]=modes.get(mode,0)+1
                if 0<x["paid"]<sum(c for k,c in x["claims"]):
                    partial_modes[mode]=partial_modes.get(mode,0)+1
                tiers+=1
            epochs+=1
        u=sum(p51["score"](d) for d in a["register"]);v=sum(p51["score"](d) for d in b["register"])
        better+=u<v;equal+=u==v;worse+=u>v
        peak53=max(peak53,p51["peak"](a));peak52=max(peak52,p51["peak"](b));hist+=1
    print(json.dumps(dict(schema="USD-053",predecessor_commit=BASE,predecessor_blobs=PINS,
      exact_objective_scenarios=scenario,enumerated_feasible_paths=paths,adjacent_budget_checks=adjacent,
      improved_vs_deadline=improved,tied_vs_deadline=tied,max_integrated_squared_gain=str(max_gain),
      prior_conflicts_rechecked=old_drops,first_improvement=witness,
      fallback_cases=len(fallback_cases),fallback_adjacent_checks=fallback_adj,
      scaled_period_example=dict(claims=scaled,gcd=g,period=sum(c2),sequence=seq,objective=str(primitive_cost),
        dp_states=visited,dp_edges=edges),history_rejections=len(controls)+1,migrated_prefix_records=len(p0+p1+p2),
      migration_head=s2["head"],new_records=suffix,new_head=state["head"],histories=hist,epochs=epochs,
      tier_budget_comparisons=tiers,allocator_modes=modes,partial_funding_modes=partial_modes,
      terminal_squared_residual_vs_052=dict(improved=better,tied=equal,worse=worse),
      max_terminal_abs_cents=dict(usd053=str(peak53),usd052=str(peak52)),
      synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Exact unweighted sum of squared residuals over every positive budget prefix, fixed prior and roster. GCD blocks are independent because quota forces exact allocations at each block boundary. Equal claims use optimal residual order. Unequal primitive periods over 128 or active roster over 10 fall back to USD-052; no exact objective claim there. Does not imply terminal or cross-epoch optimality. No actual identities, payments, tax or custody integration."),indent=2,sort_keys=True))
if __name__=="__main__":main()
