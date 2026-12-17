"""USD-054: finite synthetic foresight oracle; no live allocation authority."""
from fractions import Fraction as F
from hashlib import sha1,sha256
from itertools import product
from pathlib import Path
import json,random,runpy

BASE="a0ffad72a4676588ae7c3e9e99f6a8e5450bb4c7"
PINS={"usd-053.py":"3c07350efbe2208e95d2e2c6f26083b72d6f75b8",
      "usd-053-results.json":"c9ad8e4cead1c6eb78c885f2deeca190efebf44a"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor mismatch: "+name)
prev=runpy.run_path(str(Path(__file__).with_name("usd-053.py")))
p52=prev["prev"];p51=p52["prev"];old=p51["old"];TIERS=prev["TIERS"]
canonical=prev["canonical"];cents=prev["cents"];normalize=prev["normalize"];entitlement=prev["entitlement"]
MAX_HORIZON=3;MAX_ACTIVE=8;MAX_PERIOD=96;MAX_STATES=4096

def window(c,t):
    P=sum(c)
    return tuple(t*x//P for x in c),tuple((t*x+P-1)//P for x in c)

def endpoint_paths(vec,B):
    """All reachable funded endpoints, with a full monotonic primitive schedule witness."""
    cents(B)
    if len({k for k,v in vec})!=len(vec):raise ValueError("duplicate participant")
    for k,v in vec:cents(v)
    keys,c,g=prev["primitive"](vec);C=sum(v for k,v in vec);B=min(B,C)
    if not c:return [({k:0 for k,v in vec},())]
    P=sum(c)
    if len(c)>MAX_ACTIVE or P>MAX_PERIOD:raise ValueError("bounded horizon exceeded")
    rounds,r=divmod(B,P);n=len(c)
    forward={(0,)*n:()}
    for t in range(1,r+1):
        lo,hi=window(c,t);nxt={}
        for a,path in forward.items():
            for i in range(n):
                b=a[:i]+(a[i]+1,)+a[i+1:]
                if all(lo[j]<=b[j]<=hi[j] for j in range(n)):
                    candidate=path+(keys[i],)
                    if b not in nxt or candidate<nxt[b]:nxt[b]=candidate
        forward=nxt
    backward={c:()}
    for t in range(P-1,r-1,-1):
        lo,hi=window(c,t);nxt={}
        for a,path in backward.items():
            for i in range(n):
                b=a[:i]+(a[i]-1,)+a[i+1:]
                if all(lo[j]<=b[j]<=hi[j] for j in range(n)):
                    candidate=(keys[i],)+path
                    if b not in nxt or candidate<nxt[b]:nxt[b]=candidate
        backward=nxt
    choices=[]
    for a in sorted(forward.keys()&backward.keys()):
        alloc={k:0 for k,v in vec}
        for k,v,x in zip(keys,c,a):alloc[k]=rounds*v+x
        choices.append((alloc,forward[a]+backward[a]))
    assert choices
    return choices

def fixed_allocate(vec,B,seq):
    cents(B);C=sum(v for k,v in vec);B=min(B,C)
    keys,c,g=prev["primitive"](vec);a={k:0 for k,v in vec}
    if c:
        P=sum(c);assert len(seq)==P and all(seq.count(k)==v for k,v in zip(keys,c))
        rounds,r=divmod(B,P)
        for k,v in zip(keys,c):a[k]=rounds*v+seq[:r].count(k)
    q={k:F(B*v,C) if C else F(0) for k,v in vec}
    assert sum(a.values())==B and all(abs(a[k]-q[k])<1 and 0<=a[k]<=v for k,v in vec)
    return a,q

def horizon(forecast,prior):
    """Exact offline DP, future roster and funded budgets supplied in advance."""
    if not 1<=len(forecast)<=MAX_HORIZON:raise ValueError("horizon length")
    universe=tuple(sorted(set(prior)|{k for vec,B in forecast for k,v in vec}))
    start=tuple(prior.get(k,F(0)) for k in universe)
    states={start:(F(0),())};visited=1;edges=0
    for vec,B in forecast:
        choices=endpoint_paths(vec,B);C=sum(v for k,v in vec);B=min(B,C)
        q={k:F(B*v,C) if C else F(0) for k,v in vec};nxt={}
        for d,(cost,paths) in states.items():
            for a,seq in choices:
                nd=tuple(x+q.get(k,F(0))-a.get(k,0) for k,x in zip(universe,d))
                cand=(cost+sum(x*x for x in nd),paths+(seq,))
                edges+=1
                if nd not in nxt or cand<nxt[nd]:nxt[nd]=cand
                if len(nxt)>MAX_STATES:raise ValueError("horizon state cap exceeded")
        states=nxt;visited+=len(nxt)
    cost,seqs=min(states.values())
    return cost,seqs,visited,edges

def trajectory(forecast,prior,seqs=None):
    d=prior.copy();cost=F(0);rows=[]
    for t,(vec,B) in enumerate(forecast):
        if seqs is None:a,nd,q=prev["allocate"](vec,B,d)
        else:
            a,q=fixed_allocate(vec,B,seqs[t]);nd=d.copy()
            for k in a:nd[k]=d.get(k,F(0))+q[k]-a[k]
        assert sum(nd.values(),F(0))==sum(d.values(),F(0))
        d=nd;score=sum(v*v for v in d.values());cost+=score
        rows.append(dict(allocation=a,residual={k:str(v) for k,v in sorted(d.items())},score=str(score)))
    return cost,rows

def brute_endpoints(vec,B):
    """Independent enumeration of all full unit sequences for tiny caps; no DP."""
    C=sum(v for k,v in vec);B=min(B,C);keys=tuple(k for k,v in vec);c=tuple(v for k,v in vec)
    endpoints=set();paths=0
    def walk(a,t,snapshot):
        nonlocal paths
        if t>C:
            paths+=1;endpoints.add(snapshot);return
        for i in range(len(c)):
            if a[i]==c[i]:continue
            b=a[:i]+(a[i]+1,)+a[i+1:]
            if all(t*v//C<=x<=(t*v+C-1)//C for x,v in zip(b,c)):
                walk(b,t+1,b if t==B else snapshot)
    z=(0,)*len(c);walk(z,1,z);return [dict(zip(keys,a)) for a in sorted(endpoints)],paths

def oracle(forecast,prior):
    choices=[];paths=0
    for vec,B in forecast:
        opts,count=brute_endpoints(vec,B);choices.append(opts);paths+=count
        assert {tuple(sorted(a.items())) for a in opts}=={tuple(sorted(a.items())) for a,s in endpoint_paths(vec,B)}
    best=None;routes=0
    for allocations in product(*choices):
        d=prior.copy();cost=F(0)
        for (vec,B),a in zip(forecast,allocations):
            C=sum(v for k,v in vec);B=min(B,C)
            for k,v in vec:d[k]=d.get(k,F(0))+(F(B*v,C) if C else F(0))-a[k]
            cost+=sum(x*x for x in d.values())
        routes+=1
        if best is None or cost<best:best=cost
    return best,paths,routes

def forecast_timeline(s,plan):
    if not 1<=len(plan)<=MAX_HORIZON:raise ValueError("horizon length")
    cash=s["cash"];out=[]
    for profiles,revenue in plan:
        cents(revenue);profiles=normalize(profiles);caps=[entitlement(p) for p in profiles]
        vecs=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
        reserve=6*sum(c[0]+c[1] for c in caps);opening=cash;cash+=revenue;funded=[]
        for j,vec in enumerate(vecs):
            B=min(sum(x for k,x in vec),cash if j<2 else max(0,cash-reserve))
            funded.append((vec,B));cash-=B
        out.append(dict(profiles=profiles,revenue=revenue,reserve=reserve,opening=opening,closing=cash,tiers=funded))
    return out

def simulate(s,plan):
    timeline=forecast_timeline(s,plan)
    plan_body=[dict(profiles=list(map(list,x["profiles"])),revenue=x["revenue"]) for x in timeline]
    plan_digest=sha256(canonical(plan_body)).hexdigest()
    # Each tier is separable because funding depends only on aggregate caps and cash.
    certificates=[horizon([x["tiers"][j] for x in timeline],s["register"][j]) for j in range(4)]
    rows=[]
    for t,entry in enumerate(timeline):
        vectors=[];versions=[];register=[];paid=[];tier_rows=[]
        for j,(vec,B) in enumerate(entry["tiers"]):
            seq=certificates[j][1][t];a,q=fixed_allocate(vec,B,seq)
            d=s["register"][j].copy();tot=s["lifetime_paid"][j].copy()
            for k,v in a.items():d[k]=d.get(k,F(0))+q[k]-v;tot[k]=tot.get(k,0)+v
            assert sum(d.values(),F(0))==0
            changed=vec!=s["vectors"][j];version=s["versions"][j]+int(changed)
            vectors.append(vec);versions.append(version);register.append(d);paid.append(tot)
            tier_rows.append(dict(tier=TIERS[j],version=version,revision=changed,claims=list(map(list,vec)),
                allocated=a,paid=B,unfunded=sum(v for k,v in vec)-B,funded_quota={k:str(x) for k,x in sorted(q.items())},
                lifetime_rounding_cents={k:str(x) for k,x in sorted(d.items())},
                lifetime_paid_cents=dict(sorted(tot.items())),primitive_schedule=list(seq)))
        assert entry["opening"]+entry["revenue"]==entry["closing"]+sum(x["paid"] for x in tier_rows)
        body=dict(schema="USD-054",epoch=s["epoch"]+1,profiles=plan_body[t]["profiles"],revenue=entry["revenue"],
            opening=entry["opening"],closing=entry["closing"],reserve_target=entry["reserve"],previous=s["head"],
            forecast_digest=plan_digest,forecast_horizon=len(plan),forecast_index=t,tiers=tier_rows)
        row=body|{"digest":sha256(canonical(body)).hexdigest()};rows.append(row)
        s=dict(epoch=row["epoch"],cash=row["closing"],head=row["digest"],vectors=vectors,versions=versions,
               register=register,lifetime_paid=paid)
    return s,rows,certificates

def replay(s,plan,rows,head):
    try:
        state,regen,_=simulate(s,plan)
        return canonical(regen)==canonical(rows) and state["head"]==head
    except (ValueError,KeyError,TypeError,AssertionError):return False

def main():
    rng=random.Random(54);cases=paths=routes=adj=states=edges=improved=tied=terminal_better=terminal_tied=terminal_worse=0
    max_gain=F(0);witness=None
    for trial in range(360):
        keys=("A","B","C");x,y=(rng.randrange(-4,5) for _ in range(2))
        prior=dict(zip(keys,(F(x,3),F(y,3),F(-x-y,3))))
        forecast=[]
        for t in range(3):
            vec=tuple((k,rng.randrange(1,4)) for k in keys if rng.randrange(5))
            forecast.append((vec,rng.randrange(sum(v for k,v in vec)+1)))
        opt,seqs,n,e=horizon(forecast,prior);states+=n;edges+=e
        exact,np,nr=oracle(forecast,prior);paths+=np;routes+=nr
        v,tr=trajectory(forecast,prior,seqs);baseline,bt=trajectory(forecast,prior)
        assert opt==exact==v and opt<=baseline
        gain=baseline-opt;improved+=gain>0;tied+=gain==0;max_gain=max(max_gain,gain)
        terminal_better+=F(tr[-1]["score"])<F(bt[-1]["score"])
        terminal_tied+=F(tr[-1]["score"])==F(bt[-1]["score"])
        terminal_worse+=F(tr[-1]["score"])>F(bt[-1]["score"])
        if gain>0 and witness is None:
            witness=dict(forecast=forecast,prior={k:str(v) for k,v in prior.items()},optimized_cost=str(opt),
                         baseline_cost=str(baseline),optimized=tr,baseline=bt,primitive_schedules=seqs)
        for (vec,B),seq in zip(forecast,seqs):
            last=None
            for b in range(sum(x for k,x in vec)+1):
                a,q=fixed_allocate(vec,b,seq)
                if last is not None:
                    assert all(a[k]>=last[k] for k,v in vec);adj+=1
                last=a
        cases+=1
    # Explicit zero claims, saturation, and empty schedules.
    edge_forecasts=[[( (("A",0),("B",0)),7)], [((("A",0),("B",3)),10)], [ ((),0) ]]
    for f in edge_forecasts:
        opt,seqs,_,_=horizon(f,{"A":F(1),"B":F(-1)})
        direct,_,_=oracle(f,{"A":F(1),"B":F(-1)})
        observed,_=trajectory(f,{"A":F(1),"B":F(-1)},seqs)
        assert opt==direct==observed
    # Bound refusal controls: oversized roster, oversized primitive period, excessive horizon.
    refused=0
    for f in ([((tuple((str(i),1) for i in range(9))),1)], [((("A",50),("B",51)),3)], [([],0)]*4):
        try:horizon(f,{})
        except ValueError:refused+=1
        else:raise AssertionError("bound admitted")
    # Reconstruct all thirteen predecessor rows.
    receipts=[json.loads(Path(__file__).with_name(f"usd-{n:03d}-results.json").read_text()) for n in range(50,54)]
    prefixes=[receipts[0]["example"]]+[r["new_records"] for r in receipts[1:]]
    s,regen=old["simulate"](prefixes[0][0]["opening"],[(r["profiles"],r["revenue"]) for r in prefixes[0]])
    assert canonical(regen)==canonical(prefixes[0])
    for prior_module,prefix,receipt in zip((p51,p52,prev),prefixes[1:],receipts[1:]):
        s,regen=prior_module["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefix])
        assert canonical(regen)==canonical(prefix) and s["head"]==receipt["new_head"]
    frozen=canonical(prefixes)
    plan=[([("D",20,0,0),("E",18,0,0)],11001),
          ([("D",20,1,0),("E",18,0,1),("F",21,1,0)],22001),
          ([("E",19,0,1),("F",21,1,0)],11001)]
    final,rows,cert=simulate(s,plan)
    assert canonical(prefixes)==frozen and rows[0]["previous"]==s["head"] and replay(s,plan,rows,final["head"])
    _,base_rows=prev["simulate"](s,plan)
    for a,b in zip(rows,base_rows):
        assert a["closing"]==b["closing"]
        for x,y in zip(a["tiers"],b["tiers"]):assert x["paid"]==y["paid"] and x["claims"]==y["claims"]
    bad=json.loads(json.dumps(rows));bad[0]["tiers"][0]["paid"]+=1
    controls=[bad,rows[1:],rows[:-1],rows[::-1],rows[:1]+rows]
    assert all(not replay(s,plan,r,final["head"]) for r in controls)
    assert not replay(s,plan,rows,"f"*64) and not replay(s,plan[:2],rows,final["head"])
    # Broader policy comparison: 60 independently sampled three-epoch forecast blocks.
    hist=epochs=tiers=policy_better=policy_tied=policy_terminal_better=policy_terminal_tied=policy_terminal_worse=0
    rng=random.Random(540)
    for _ in range(60):
        opening=rng.randrange(450001);plan=[]
        for t in range(3):
            profiles=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4))
                       for i in range(7) if rng.randrange(5)]
            plan.append((profiles,rng.randrange(150001)))
        initial=old["initial"](opening)
        a,ar,cs=simulate(initial,plan);b,br=prev["simulate"](initial,plan)
        def cost(rows):
            return sum(F(v)**2 for row in rows for tier in row["tiers"] for v in tier["lifetime_rounding_cents"].values())
        av,bv=cost(ar),cost(br);assert av==sum(x[0] for x in cs) and av<=bv
        policy_better+=av<bv;policy_tied+=av==bv
        ap=sum(F(v)**2 for tier in ar[-1]["tiers"] for v in tier["lifetime_rounding_cents"].values())
        bp=sum(F(v)**2 for tier in br[-1]["tiers"] for v in tier["lifetime_rounding_cents"].values())
        policy_terminal_better+=ap<bp;policy_terminal_tied+=ap==bp;policy_terminal_worse+=ap>bp
        for aa,bb in zip(ar,br):
            assert aa["closing"]==bb["closing"]
            for x,y in zip(aa["tiers"],bb["tiers"]):
                assert x["paid"]==y["paid"] and x["claims"]==y["claims"];tiers+=1
            epochs+=1
        hist+=1
    print(json.dumps(dict(schema="USD-054",predecessor_commit=BASE,predecessor_blobs=PINS,
      exact_horizon_cases=cases,enumerated_unit_paths=paths,enumerated_cross_epoch_routes=routes,
      dp_states=states,dp_edges=edges,fixed_schedule_adjacent_budget_checks=adj,
      objective_vs_053=dict(improved=improved,tied=tied,worse=0),max_integrated_gain=str(max_gain),
      terminal_vs_053=dict(improved=terminal_better,tied=terminal_tied,worse=terminal_worse),
      example=witness,edge_cases=len(edge_forecasts),bound_refusals=refused,migrated_prefix_records=sum(map(len,prefixes)),migration_head=s["head"],
      new_records=rows,new_head=final["head"],history_rejections=len(controls)+2,
      policy_forecasts=hist,policy_epochs=epochs,tier_budget_comparisons=tiers,
      policy_objective_vs_053=dict(improved=policy_better,tied=policy_tied,worse=0),
      policy_terminal_vs_053=dict(improved=policy_terminal_better,tied=policy_terminal_tied,worse=policy_terminal_worse),
      exact_limits=dict(horizon=MAX_HORIZON,active=MAX_ACTIVE,primitive=MAX_PERIOD,states=MAX_STATES),
      synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Offline perfect-forecast oracle, not a live policy or guarantee under uncertainty. Optimizes sum of realized end-of-epoch squared residuals across a supplied three-epoch plan. Each fixed primitive schedule remains quota-monotone for alternate budgets, but regenerating a plan can change uncommitted schedules. No retroactive revisions. Bounded search refuses oversized inputs. No real identity, payment, tax or custody integration."),indent=2,sort_keys=True))
if __name__=="__main__":main()
