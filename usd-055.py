"""USD-055: synthetic causal scenario scheduling and perfect-forecast regret."""
from fractions import Fraction as F
from hashlib import sha1,sha256
from pathlib import Path
from functools import lru_cache
import json,random,runpy

BASE="a391fa819bd8ef31bba1064b8dffc350d6d4ead0"
PINS={"usd-054.py":"1ffa44158e2d70244ffdd2de9ab55ef21c5f5ef3",
      "usd-054-results.json":"eb4748ab78624d9f95982423793d52f6c6a7b779"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor mismatch: "+name)
prev=runpy.run_path(str(Path(__file__).with_name("usd-054.py")))
p53=prev["prev"];p52=prev["p52"];p51=prev["p51"];old=prev["old"];TIERS=prev["TIERS"]
canonical=prev["canonical"];cents=prev["cents"];normalize=prev["normalize"];entitlement=prev["entitlement"]
MAX_ACTIVE=8;MAX_PERIOD=96;WINDOW=3

def scenarios(C,history):
    """Only completed funding ratios; fixed 1/4 shock bands, no real forecasts."""
    for x in history:
        if not 0<=x<=1:raise ValueError("funding ratio outside unit interval")
    h=history[-WINDOW:]
    m=sum(h,F(0))/len(h) if h else F(1,2)
    probs={}
    for r,p in ((max(F(0),m-F(1,4)),F(1,4)),(m,F(1,2)),(min(F(1),m+F(1,4)),F(1,4))):
        B=int(C*r);probs[B]=probs.get(B,F(0))+p
    assert sum(probs.values(),F(0))==1
    return tuple(sorted(probs.items()))

def squared(x):return sum(y*y for y in x)

def choose(vec,prior,history):
    """Exact finite scenario objective; one next-epoch persistence continuation."""
    for k,v in vec:cents(v)
    if len({k for k,v in vec})!=len(vec):raise ValueError("duplicate key")
    keys,c,g=p53["primitive"](vec);P=sum(c);C=sum(v for k,v in vec)
    forecasts=scenarios(C,history)
    if not c:return (),forecasts,F(0),1,0
    if len(c)>MAX_ACTIVE or P>MAX_PERIOD:raise ValueError("bounded causal schedule exceeded")
    n=len(c);p=tuple(prior.get(k,F(0)) for k in keys)
    # A forecast scenario assumes the same funded amount and current roster one more epoch.
    # The second decision is conditioned on the hypothetical first outcome.
    by_t={}
    for B,prob in forecasts:
        r=B%P;deltas=[]
        for a,_ in prev["endpoint_paths"](vec,B):
            deltas.append(tuple(F(B*v,C)-a[k] for k,v in zip(keys,(x*g for x in c))))
        by_t.setdefault(r,[]).append((prob,tuple(deltas)))
    @lru_cache(None)
    def cost(t,a):
        d=tuple(p[i]+F(t*c[i],P)-a[i] for i in range(n))
        primary=F(0)
        for prob,deltas in by_t.get(t,()):
            primary+=prob*(squared(d)+min(squared(tuple(x+y for x,y in zip(d,delta))) for delta in deltas))
        return primary,squared(d)
    zero=(0,)*n;states={zero:(cost(0,zero)[0],F(0),())};visited=1;edges=0
    for t in range(1,P+1):
        lo,hi=prev["window"](c,t);nxt={}
        for a,(v,w,path) in states.items():
            for i in range(n):
                b=a[:i]+(a[i]+1,)+a[i+1:]
                if not all(lo[j]<=b[j]<=hi[j] for j in range(n)):continue
                u,z=cost(t,b);candidate=(v+u,w+z,path+(keys[i],));edges+=1
                if b not in nxt or candidate<nxt[b]:nxt[b]=candidate
        assert nxt
        states=nxt;visited+=len(states)
    objective,_,seq=states[c]
    return seq,forecasts,objective,visited,edges

def brute_schedule(vec,prior,history):
    """Independent exhaustive full paths, direct Fraction scenario evaluation."""
    keys,c,g=p53["primitive"](vec);P=sum(c);C=P*g
    if not c:return F(0),1
    opts=[]
    for B,w in scenarios(C,history):
        a,_=prev["brute_endpoints"](tuple(zip(keys,c)),B%P)
        r=B%P
        deltas=[tuple(F(r*v,P)-x[k] for k,v in zip(keys,c)) for x in a]
        opts.append((r,w,deltas))
    best=None;count=0
    def walk(a,t,path):
        nonlocal best,count
        if t>P:
            count+=1;s=F(0)
            for r,w,deltas in opts:
                d=tuple(prior.get(k,F(0))+F(r*c[i],P)-path[:r].count(k) for i,k in enumerate(keys))
                s+=w*(squared(d)+min(squared(tuple(x+y for x,y in zip(d,z))) for z in deltas))
            if best is None or s<best:best=s
            return
        for i in range(len(c)):
            b=a[:i]+(a[i]+1,)+a[i+1:]
            if all(t*v//P<=x<=(t*v+P-1)//P for x,v in zip(b,c)):walk(b,t+1,path+(keys[i],))
    walk((0,)*len(c),1,());return best,count

def advance(d,vec,B,seq):
    a,q=prev["fixed_allocate"](vec,B,seq);nd=d.copy()
    for k in a:nd[k]=d.get(k,F(0))+q[k]-a[k]
    assert sum(nd.values(),F(0))==sum(d.values(),F(0))
    return nd,a

def causal_path(forecast,prior,history=()):
    d=prior.copy();h=list(history);total=F(0);out=[]
    for vec,B in forecast:
        seq,sc,obj,_,_=choose(vec,d,h) # No B appears in this decision.
        d,a=advance(d,vec,B,seq);score=squared(d.values());total+=score
        out.append(dict(schedule=seq,scenarios=[(b,str(p)) for b,p in sc],allocation=a,
            residual={k:str(v) for k,v in sorted(d.items())},score=str(score),forecast_objective=str(obj)))
        C=sum(v for k,v in vec)
        if C:h.append(F(min(B,C),C))
    return total,out

def prepare(s,profiles,hist):
    """Commit schedule from current eligibility and completed observations only."""
    profiles=normalize(profiles);caps=[entitlement(p) for p in profiles]
    vectors=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
    choices=[choose(v,s["register"][j],hist[j]) for j,v in enumerate(vectors)]
    body=dict(previous=s["head"],epoch=s["epoch"]+1,profiles=list(map(list,profiles)),
        forecasts=[[(B,str(w)) for B,w in sc] for seq,sc,o,n,e in choices],
        schedules=[list(seq) for seq,sc,o,n,e in choices],
        objectives=[str(o) for seq,sc,o,n,e in choices],
        history_ratios=[[str(x) for x in h[-WINDOW:]] for h in hist])
    return body|{"commitment":sha256(canonical(body)).hexdigest()},vectors,caps

def simulate(s,plan,hist):
    hist=[list(h) for h in hist];rows=[]
    for profiles,revenue in plan:
        prepared,vectors,caps=prepare(s,profiles,hist) # No actual revenue supplied.
        cents(revenue);reserve=6*sum(c[0]+c[1] for c in caps);opening=s["cash"];cash=opening+revenue
        versions=[];register=[];paid=[];tiers=[]
        for j,vec in enumerate(vectors):
            C=sum(v for k,v in vec);B=min(C,cash if j<2 else max(0,cash-reserve));cash-=B
            seq=prepared["schedules"][j];d,a=advance(s["register"][j],vec,B,seq)
            _,q=prev["fixed_allocate"](vec,B,seq);tot=s["lifetime_paid"][j].copy()
            for k,v in a.items():tot[k]=tot.get(k,0)+v
            changed=vec!=s["vectors"][j];version=s["versions"][j]+int(changed)
            versions.append(version);register.append(d);paid.append(tot)
            tiers.append(dict(tier=TIERS[j],version=version,revision=changed,claims=list(map(list,vec)),
                allocated=a,paid=B,unfunded=C-B,funded_quota={k:str(x) for k,x in sorted(q.items())},
                lifetime_rounding_cents={k:str(x) for k,x in sorted(d.items())},
                lifetime_paid_cents=dict(sorted(tot.items())),primitive_schedule=seq))
            if C:hist[j].append(F(B,C))
        assert opening+revenue==cash+sum(x["paid"] for x in tiers)
        body=dict(schema="USD-055",epoch=s["epoch"]+1,profiles=prepared["profiles"],revenue=revenue,
            opening=opening,closing=cash,reserve_target=reserve,previous=s["head"],decision=prepared,tiers=tiers)
        row=body|{"digest":sha256(canonical(body)).hexdigest()};rows.append(row)
        s=dict(epoch=row["epoch"],cash=cash,head=row["digest"],vectors=vectors,versions=versions,register=register,lifetime_paid=paid)
    return s,rows,hist

def replay(s,plan,hist,rows,head):
    try:
        nxt,regen,_=simulate(s,plan,hist)
        return canonical(regen)==canonical(rows) and nxt["head"]==head
    except (ValueError,KeyError,TypeError,AssertionError):return False

def score_rows(rows):return sum(F(v)**2 for row in rows for t in row["tiers"] for v in t["lifetime_rounding_cents"].values())

def main():
    rng=random.Random(55);cases=paths=states=edges=adj=causal_checks=0
    regret=base_regret=F(0);better=tied=worse=zero=0;peak=F(0);witness=None;worst_gap=F(0);worst_example=None
    for trial in range(240):
        keys=("A","B","C");x,y=(rng.randrange(-4,5) for _ in range(2))
        prior=dict(zip(keys,(F(x,3),F(y,3),F(-x-y,3))))
        h=[F(rng.randrange(5),4) for _ in range(rng.randrange(4))]
        forecast=[]
        for t in range(3):
            vec=tuple((k,rng.randrange(1,4)) for k in keys if rng.randrange(5))
            B=rng.randrange(sum(v for k,v in vec)+1);forecast.append((vec,B))
            seq,sc,obj,n,e=choose(vec,prior,h);exact,count=brute_schedule(vec,prior,h)
            assert exact==obj;cases+=1;paths+=count;states+=n;edges+=e
            last=None
            for b in range(sum(v for k,v in vec)+1):
                a,q=prev["fixed_allocate"](vec,b,seq)
                if last is not None:assert all(a[k]>=last[k] for k,v in vec);adj+=1
                last=a
        realized,out=causal_path(forecast,prior,h)
        base,_=prev["trajectory"](forecast,prior);oracle,_,_,_=prev["horizon"](forecast,prior)
        assert realized>=oracle and base>=oracle
        regret+=realized-oracle;base_regret+=base-oracle;peak=max(peak,realized-oracle)
        better+=realized<base;tied+=realized==base;worse+=realized>base;zero+=realized==oracle
        altered=list(forecast);v,b=altered[0];altered[0]=(v,(b+1)%(sum(c for k,c in v)+1))
        _,alternate=causal_path(altered,prior,h)
        assert alternate[0]["schedule"]==out[0]["schedule"] and alternate[0]["scenarios"]==out[0]["scenarios"];causal_checks+=1
        future=list(forecast);v,b=future[-1];future[-1]=(v,(b+1)%(sum(c for k,c in v)+1))
        _,alternate_future=causal_path(future,prior,h)
        assert alternate_future[:2]==out[:2]
        assert alternate_future[2]["schedule"]==out[2]["schedule"];causal_checks+=1
        if realized-base>worst_gap:
            worst_gap=realized-base
            worst_example=dict(forecast=forecast,history=[str(r) for r in h],prior={k:str(v) for k,v in prior.items()},
                causal_cost=str(realized),baseline_cost=str(base),oracle_cost=str(oracle),steps=out)
        if witness is None and realized>oracle:
            witness=dict(forecast=forecast,history=[str(r) for r in h],prior={k:str(v) for k,v in prior.items()},
                causal_cost=str(realized),baseline_cost=str(base),oracle_cost=str(oracle),steps=out)
    # Explicit bounded refusal controls.
    refusals=0
    for vec,history in ((tuple((str(i),1) for i in range(9)),[]),((("A",50),("B",51)),[]),((("A",1),),[F(2)])):
        try:choose(vec,{},history)
        except ValueError:refusals+=1
        else:raise AssertionError("invalid bounded input admitted")
    # Reconstruct sixteen predecessor records and use only their completed funding ratios.
    receipts=[json.loads(Path(__file__).with_name(f"usd-{n:03d}-results.json").read_text()) for n in range(50,55)]
    prefixes=[receipts[0]["example"]]+[r["new_records"] for r in receipts[1:]]
    s,regen=old["simulate"](prefixes[0][0]["opening"],[(r["profiles"],r["revenue"]) for r in prefixes[0]])
    assert canonical(regen)==canonical(prefixes[0])
    for module,prefix,receipt in zip((p51,p52,p53),prefixes[1:4],receipts[1:4]):
        s,regen=module["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefix])
        assert canonical(regen)==canonical(prefix) and s["head"]==receipt["new_head"]
    s,regen,_=prev["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefixes[4]])
    assert canonical(regen)==canonical(prefixes[4]) and s["head"]==receipts[4]["new_head"]
    frozen=canonical(prefixes);hist=[[] for _ in TIERS]
    for prefix in prefixes:
        for row in prefix:
            for j,t in enumerate(row["tiers"]):
                C=sum(v for k,v in t["claims"])
                if C:hist[j].append(F(t["paid"],C))
    plan=[([("E",19,0,1),("F",21,1,0)],11001),
          ([("E",19,1,1),("F",22,1,0),("G",20,1,0)],22001),
          ([("F",22,1,0),("G",20,1,0)],11001)]
    final,rows,_=simulate(s,plan,hist)
    assert canonical(prefixes)==frozen and rows[0]["previous"]==s["head"] and replay(s,plan,hist,rows,final["head"])
    alt_plan=[(plan[0][0],0)]+plan[1:];_,alt,_=simulate(s,alt_plan,hist)
    assert rows[0]["decision"]==alt[0]["decision"]
    # Alter data, decision commitments, observation history, position, or head.
    bad=json.loads(json.dumps(rows));bad[0]["tiers"][0]["paid"]+=1
    bad2=json.loads(json.dumps(rows));bad2[0]["decision"]["commitment"]="0"*64
    controls=[bad,bad2,rows[1:],rows[:-1],rows[::-1],rows[:1]+rows]
    assert all(not replay(s,plan,hist,r,final["head"]) for r in controls)
    changed_hist=[list(h) for h in hist];changed_hist[0].append(F(0))
    assert not replay(s,plan,hist,rows,"f"*64) and not replay(s,alt_plan,hist,rows,final["head"]) and not replay(s,plan,changed_hist,rows,final["head"])
    # Policy-sized forecast comparison; benchmark only, no payment authority.
    rng=random.Random(550);policy_better=policy_tied=policy_worse=policy_zero=tiers=epochs=0;pr=br=F(0)
    for _ in range(36):
        opening=rng.randrange(450001);plan=[]
        for t in range(3):
            profiles=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4)) for i in range(7) if rng.randrange(5)]
            plan.append((profiles,rng.randrange(150001)))
        initial=old["initial"](opening)
        a,ar,_=simulate(initial,plan,[[] for _ in TIERS]);b,bs=p53["simulate"](initial,plan)
        c,cs,_=prev["simulate"](initial,plan)
        av,bv,cv=map(score_rows,(ar,bs,cs));assert av>=cv and bv>=cv
        pr+=av-cv;br+=bv-cv;policy_zero+=av==cv
        policy_better+=av<bv;policy_tied+=av==bv;policy_worse+=av>bv
        for aa,bb,cc in zip(ar,bs,cs):
            assert aa["closing"]==bb["closing"]==cc["closing"]
            for x,y,z in zip(aa["tiers"],bb["tiers"],cc["tiers"]):
                assert x["paid"]==y["paid"]==z["paid"] and x["claims"]==y["claims"]==z["claims"];tiers+=1
            epochs+=1
    print(json.dumps(dict(schema="USD-055",predecessor_commit=BASE,predecessor_blobs=PINS,
      exact_scenario_decisions=cases,enumerated_schedules=paths,dp_states=states,dp_edges=edges,
      fixed_schedule_adjacent_checks=adj,nonanticipation_checks=causal_checks+1,
      tiny_trajectories=better+tied+worse,tiny_vs_053=dict(improved=better,tied=tied,worse=worse),
      tiny_oracle_matches=zero,tiny_total_regret=str(regret),tiny_053_total_regret=str(base_regret),
      tiny_mean_regret_decimal=float(regret/240),tiny_053_mean_regret_decimal=float(base_regret/240),tiny_max_regret=str(peak),example=witness,worst_vs_053=worst_example,worst_gap_vs_053=str(worst_gap),bound_refusals=refusals,
      policy_trajectories=policy_better+policy_tied+policy_worse,policy_epochs=epochs,tier_budget_comparisons=tiers,
      policy_vs_053=dict(improved=policy_better,tied=policy_tied,worse=policy_worse),policy_oracle_matches=policy_zero,
      policy_total_regret=str(pr),policy_053_total_regret=str(br),policy_mean_regret_decimal=float(pr/36),policy_053_mean_regret_decimal=float(br/36),
      migrated_prefix_records=sum(map(len,prefixes)),migration_head=s["head"],new_records=rows,new_head=final["head"],
      history_rejections=len(controls)+3,synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Forecast from last three completed tier funding ratios; fixed +/- 1/4 bands and weights 1/4,1/2,1/4; default 1/2 without history. One contingent persistence continuation, not calibrated probabilities or full nonanticipatory scenario tree. Schedule fixed before current revenue, yet current roster assumed observed. Bounded to 8 active participants and 96 primitive units. Oracle has perfect foresight over realized three-epoch path; regret is empirical, not a theoretical bound. No real payments, identity, tax or custody integration."),indent=2,sort_keys=True))
if __name__=="__main__":main()
