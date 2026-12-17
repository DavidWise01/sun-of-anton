"""USD-056: robust all-budget forecast admission gate; synthetic only."""
from fractions import Fraction as F
from hashlib import sha1,sha256
from pathlib import Path
from functools import lru_cache
import json,random,runpy

BASE="0c4f8f88fcde94f449817d38265b08f2c7f02d91"
PINS={"usd-055.py":"367d81d1a395e074834fb02c12bb865b594f96f4",
      "usd-055-results.json":"6b5bf54aa726dc02a4cafa2ee28f59ecd035d222"}
for name,pin in PINS.items():
    raw=Path(__file__).with_name(name).read_bytes()
    if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=pin:
        raise RuntimeError("predecessor mismatch: "+name)
prev=runpy.run_path(str(Path(__file__).with_name("usd-055.py")))
p54=prev["prev"];p53=prev["p53"];p52=prev["p52"];p51=prev["p51"];old=prev["old"];TIERS=prev["TIERS"]
canonical=prev["canonical"];cents=prev["cents"];normalize=prev["normalize"];entitlement=prev["entitlement"]
ZERO=F(0);TOLERANCES=(ZERO,F(1,8),F(1,4),F(1,2),F(1),F(2))
def sq(x):return sum(y*y for y in x)

def baseline_schedule(vec,prior):
    keys,c,g=p53["primitive"](vec)
    if not c:return ()
    if len(set(c))==1:return tuple(sorted(keys,key=lambda k:(-prior.get(k,ZERO),k)))
    return p53["optimal_schedule"](keys,c,prior)[0]

def residual_at(keys,c,prior,seq,b):
    P=sum(c)
    if not P:return ()
    r=b%P
    return tuple(prior.get(k,ZERO)+F(r*v,P)-seq[:r].count(k) for k,v in zip(keys,c))

def assumed_objective(vec,prior,seq,scenarios):
    keys,c,g=p53["primitive"](vec);C=sum(v for k,v in vec)
    if not c:return ZERO
    total=ZERO
    for B,w in scenarios:
        d=residual_at(keys,c,prior,seq,B)
        opts=p54["endpoint_paths"](vec,B)
        future=[]
        for a,_ in opts:
            delta=tuple(F(B*v*g,C)-a[k] for k,v in zip(keys,c))
            future.append(sq(x+y for x,y in zip(d,delta)))
        total+=w*(sq(d)+min(future))
    return total

@lru_cache(maxsize=4096)
def audited(vec,prior_items,hist):
    prior=dict(prior_items);keys,c,g=p53["primitive"](vec);P=sum(c)
    candidate,sc,obj,_,_=prev["choose"](vec,prior,hist)
    baseline=baseline_schedule(vec,prior)
    baseline_objective=assumed_objective(vec,prior,baseline,sc)
    assert obj==assumed_objective(vec,prior,candidate,sc) and obj<=baseline_objective
    # Exact period witness. At block boundaries residual returns to the incoming value.
    curve=tuple(sq(residual_at(keys,c,prior,candidate,b))-sq(residual_at(keys,c,prior,baseline,b)) for b in range(P+1))
    bound=max(curve);assert bound>=0 and curve[0]==curve[-1]==0
    return candidate,baseline,sc,obj,baseline_objective,bound,curve

def decide(vec,prior,history,tolerance=ZERO):
    if not isinstance(tolerance,F) or tolerance<0:raise ValueError("nonnegative exact tolerance required")
    vec=tuple(sorted(vec));r=audited(vec,tuple(sorted(prior.items())),tuple(history[-3:]))
    candidate,base,sc,obj,bobj,bound,curve=r
    benefit=bobj-obj
    if candidate==base:reason="IDENTICAL"
    elif bound>tolerance:reason="REFUSE_EXCESS"
    elif benefit<=0:reason="REFUSE_NO_BENEFIT"
    else:reason="ADMIT_BOUNDED"
    selected=candidate if reason=="ADMIT_BOUNDED" else base
    cert=dict(reason=reason,tolerance=str(tolerance),worst_prefix_excess=str(bound),
              candidate_assumed_cost=str(obj),baseline_assumed_cost=str(bobj),
              expected_benefit=str(benefit),candidate_schedule=list(candidate),baseline_schedule=list(base),
              primitive_prefix_excess=list(map(str,curve)),scenarios=[(B,str(w)) for B,w in sc])
    return selected,cert

def trajectory(forecast,prior,hist,tolerance):
    d=prior.copy();h=list(hist);total=ZERO;rows=[]
    for vec,B in forecast:
        seq,cert=decide(vec,d,h,tolerance)
        base=tuple(cert["baseline_schedule"])
        d0=d.copy();d,a=prev["advance"](d,vec,B,seq)
        base_d,_=prev["advance"](d0,vec,B,base)
        excess=sq(d.values())-sq(base_d.values())
        assert excess<=tolerance
        score=sq(d.values());total+=score
        rows.append(dict(schedule=list(seq),certificate=cert,allocation=a,score=str(score),
                         local_realized_excess=str(excess),residual={k:str(v) for k,v in sorted(d.items())}))
        C=sum(v for k,v in vec)
        if C:h.append(F(min(B,C),C))
    return total,rows

def prepare(s,profiles,hist,tolerance):
    profiles=normalize(profiles);caps=[entitlement(p) for p in profiles]
    vectors=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
    choices=[decide(v,s["register"][j],hist[j],tolerance) for j,v in enumerate(vectors)]
    body=dict(previous=s["head"],epoch=s["epoch"]+1,profiles=list(map(list,profiles)),tolerance=str(tolerance),
              schedules=[list(seq) for seq,cert in choices],gate_certificates=[cert for seq,cert in choices],
              history_ratios=[[str(x) for x in h[-3:]] for h in hist])
    return body|{"commitment":sha256(canonical(body)).hexdigest()},vectors,caps

def simulate(s,plan,hist,tolerance=ZERO):
    hist=[list(h) for h in hist];rows=[]
    for profiles,revenue in plan:
        prepared,vectors,caps=prepare(s,profiles,hist,tolerance) # No actual revenue supplied.
        cents(revenue);reserve=6*sum(c[0]+c[1] for c in caps);opening=s["cash"];cash=opening+revenue
        versions=[];register=[];paid=[];tiers=[]
        for j,vec in enumerate(vectors):
            C=sum(v for k,v in vec);B=min(C,cash if j<2 else max(0,cash-reserve));cash-=B
            seq=prepared["schedules"][j];d,a=prev["advance"](s["register"][j],vec,B,seq)
            _,q=p54["fixed_allocate"](vec,B,seq);tot=s["lifetime_paid"][j].copy()
            for k,v in a.items():tot[k]=tot.get(k,0)+v
            changed=vec!=s["vectors"][j];version=s["versions"][j]+int(changed)
            versions.append(version);register.append(d);paid.append(tot)
            tiers.append(dict(tier=TIERS[j],version=version,revision=changed,claims=list(map(list,vec)),
                allocated=a,paid=B,unfunded=C-B,funded_quota={k:str(x) for k,x in sorted(q.items())},
                lifetime_rounding_cents={k:str(x) for k,x in sorted(d.items())},
                lifetime_paid_cents=dict(sorted(tot.items())),primitive_schedule=seq))
            if C:hist[j].append(F(B,C))
        assert opening+revenue==cash+sum(x["paid"] for x in tiers)
        body=dict(schema="USD-056",epoch=s["epoch"]+1,profiles=prepared["profiles"],revenue=revenue,
            opening=opening,closing=cash,reserve_target=reserve,previous=s["head"],decision=prepared,tiers=tiers)
        row=body|{"digest":sha256(canonical(body)).hexdigest()};rows.append(row)
        s=dict(epoch=row["epoch"],cash=cash,head=row["digest"],vectors=vectors,versions=versions,register=register,lifetime_paid=paid)
    return s,rows,hist

def replay(s,plan,hist,rows,head,tolerance=ZERO):
    try:
        nxt,regen,_=simulate(s,plan,hist,tolerance)
        return canonical(regen)==canonical(rows) and nxt["head"]==head
    except (ValueError,KeyError,TypeError,AssertionError):return False

def score_rows(rows):return sum(F(v)**2 for row in rows for t in row["tiers"] for v in t["lifetime_rounding_cents"].values())

def main():
    rng=random.Random(55);scenarios=prefix_checks=boundary_checks=0
    tiny={str(t):dict(admitted=0,identical=0,refused_excess=0,refused_no_benefit=0,better=0,tied=0,worse=0,oracle_matches=0,regret=ZERO,peak=ZERO) for t in TOLERANCES}
    baseline_regret=ungated_regret=ZERO;adverse=None;first_admission=None
    for trial in range(240):
        keys=("A","B","C");x,y=(rng.randrange(-4,5) for _ in range(2))
        prior=dict(zip(keys,(F(x,3),F(y,3),F(-x-y,3))))
        h=[F(rng.randrange(5),4) for _ in range(rng.randrange(4))]
        forecast=[]
        for e in range(3):
            vec=tuple((k,rng.randrange(1,4)) for k in keys if rng.randrange(5))
            B=rng.randrange(sum(v for k,v in vec)+1);forecast.append((vec,B))
        oracle,_,_,_=p54["horizon"](forecast,prior);base,_=p54["trajectory"](forecast,prior)
        ungated,_=prev["causal_path"](forecast,prior,h)
        baseline_regret+=base-oracle;ungated_regret+=ungated-oracle
        for tolerance in TOLERANCES:
            score,rows=trajectory(forecast,prior,h,tolerance);assert score>=oracle
            r=tiny[str(tolerance)];r["regret"]+=score-oracle;r["peak"]=max(r["peak"],score-oracle)
            r["better"]+=score<base;r["tied"]+=score==base;r["worse"]+=score>base;r["oracle_matches"]+=score==oracle
            state=prior.copy();history=list(h)
            for (vec,B),row in zip(forecast,rows):
                cert=row["certificate"];r[cert["reason"].lower().replace("admit_bounded","admitted").replace("refuse_","refused_")]+=1
                seq=tuple(row["schedule"]);base_seq=tuple(cert["baseline_schedule"])
                cand_seq=tuple(cert["candidate_schedule"]);C=sum(v for k,v in vec)
                # Independent all-budget check, not only actual funded amount.
                direct=[]
                for b in range(C+1):
                    v,_=prev["advance"](state,vec,b,cand_seq);u,_=prev["advance"](state,vec,b,base_seq)
                    direct.append(sq(v.values())-sq(u.values()))
                    z,_=prev["advance"](state,vec,b,seq);assert sq(z.values())-sq(u.values())<=tolerance
                    prefix_checks+=1
                assert max(direct)==F(cert["worst_prefix_excess"])
                bound=F(cert["worst_prefix_excess"])
                if tolerance==ZERO and F(cert["expected_benefit"])>0 and cand_seq!=base_seq and bound>0:
                    _,at=decide(vec,state,history,bound);_,below=decide(vec,state,history,bound-F(1,10**6) if bound>=F(1,10**6) else ZERO)
                    assert at["reason"]=="ADMIT_BOUNDED" and below["reason"]=="REFUSE_EXCESS";boundary_checks+=2
                if cert["reason"]=="ADMIT_BOUNDED" and first_admission is None:
                    first_admission=dict(claims=vec,prior={k:str(v) for k,v in state.items()},budget=B,certificate=cert)
                state,_=prev["advance"](state,vec,B,seq)
                if C:history.append(F(B,C))
            if tolerance==ZERO and ungated>base:adverse=dict(oracle_cost=str(oracle),baseline_cost=str(base),
                ungated_cost=str(ungated),gated_cost=str(score),forecast=forecast,
                prior={k:str(v) for k,v in prior.items()},history=list(map(str,h)),gated_steps=rows)
        scenarios+=1
    assert baseline_regret==F(3397,420) and ungated_regret==F(127,10)
    assert adverse is not None and adverse["gated_cost"]==adverse["oracle_cost"]==adverse["baseline_cost"]
    assert tiny["0"]["admitted"]==0 and tiny["0"]["regret"]==baseline_regret
    # Independent large scaled-period witness, verify every budget using actual cent units.
    assert first_admission is not None
    scaled=tuple((k,v*3000) for k,v in first_admission["claims"])
    d0={k:F(v) for k,v in first_admission["prior"].items()}
    cert=first_admission["certificate"]
    seq=tuple(cert["candidate_schedule"]);base_seq=tuple(cert["baseline_schedule"])
    curve=tuple(map(F,cert["primitive_prefix_excess"]));P=len(seq);scaled_checks=0
    for B in range(sum(v for k,v in scaled)+1):
        a,_=prev["advance"](d0,scaled,B,seq);b,_=prev["advance"](d0,scaled,B,base_seq)
        assert sq(a.values())-sq(b.values())==curve[B%P];scaled_checks+=1
    for key,r in tiny.items():
        r["regret"]=str(r["regret"]);r["peak"]=str(r["peak"])
        r["mean_regret_decimal"]=float(F(r["regret"])/scenarios)
    # Predecessor receipts reconstruction and observation history.
    receipts=[json.loads(Path(__file__).with_name(f"usd-{n:03d}-results.json").read_text()) for n in range(50,56)]
    prefixes=[receipts[0]["example"]]+[r["new_records"] for r in receipts[1:]]
    s,regen=old["simulate"](prefixes[0][0]["opening"],[(r["profiles"],r["revenue"]) for r in prefixes[0]])
    assert canonical(regen)==canonical(prefixes[0])
    for module,prefix,receipt in zip((p51,p52,p53),prefixes[1:4],receipts[1:4]):
        s,regen=module["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefix])
        assert canonical(regen)==canonical(prefix) and s["head"]==receipt["new_head"]
    s,regen,_=p54["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefixes[4]])
    assert canonical(regen)==canonical(prefixes[4]) and s["head"]==receipts[4]["new_head"]
    hist=[[] for _ in TIERS]
    for prefix in prefixes[:5]:
        for row in prefix:
            for j,t in enumerate(row["tiers"]):
                C=sum(v for k,v in t["claims"])
                if C:hist[j].append(F(t["paid"],C))
    s,regen,hist=prev["simulate"](s,[(r["profiles"],r["revenue"]) for r in prefixes[5]],hist)
    assert canonical(regen)==canonical(prefixes[5]) and s["head"]==receipts[5]["new_head"]
    frozen=canonical(prefixes)
    plan=[([("F",22,1,0),("G",20,1,0)],11001),
          ([("F",22,2,0),("G",20,1,1),("H",23,1,0)],22001),
          ([("G",20,1,1),("H",23,1,0)],11001)]
    final,rows,_=simulate(s,plan,hist)
    assert canonical(prefixes)==frozen and rows[0]["previous"]==s["head"] and replay(s,plan,hist,rows,final["head"])
    alt_plan=[(plan[0][0],0)]+plan[1:];_,alt,_=simulate(s,alt_plan,hist)
    assert rows[0]["decision"]==alt[0]["decision"]
    bad=json.loads(json.dumps(rows));bad[0]["tiers"][0]["paid"]+=1
    bad2=json.loads(json.dumps(rows));bad2[0]["decision"]["commitment"]="0"*64
    bad3=json.loads(json.dumps(rows));bad3[0]["decision"]["gate_certificates"][0]["worst_prefix_excess"]="999"
    controls=[bad,bad2,bad3,rows[1:],rows[:-1],rows[::-1],rows[:1]+rows]
    assert all(not replay(s,plan,hist,r,final["head"]) for r in controls)
    changed_hist=[list(h) for h in hist];changed_hist[0].append(F(0))
    assert not replay(s,plan,hist,rows,"f"*64) and not replay(s,alt_plan,hist,rows,final["head"]) and not replay(s,plan,changed_hist,rows,final["head"])
    assert not replay(s,plan,hist,rows,final["head"],F(1,4))
    # Policy-sized reproduction of USD-055; strict default gate.
    rng=random.Random(550);policy_better=policy_tied=policy_worse=policy_zero=tiers=epochs=0;pr=br=F(0)
    gate_census={}
    for _ in range(36):
        opening=rng.randrange(450001);plan=[]
        for t in range(3):
            profiles=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4)) for i in range(7) if rng.randrange(5)]
            plan.append((profiles,rng.randrange(150001)))
        initial=old["initial"](opening)
        a,ar,_=simulate(initial,plan,[[] for _ in TIERS]);b,bs=p53["simulate"](initial,plan)
        c,cs,_=p54["simulate"](initial,plan)
        av,bv,cv=map(score_rows,(ar,bs,cs));assert av>=cv and bv>=cv
        pr+=av-cv;br+=bv-cv;policy_zero+=av==cv
        policy_better+=av<bv;policy_tied+=av==bv;policy_worse+=av>bv
        for aa,bb,cc in zip(ar,bs,cs):
            assert aa["closing"]==bb["closing"]==cc["closing"]
            for cert in aa["decision"]["gate_certificates"]:
                why=cert["reason"];gate_census[why]=gate_census.get(why,0)+1
            for x,y,z in zip(aa["tiers"],bb["tiers"],cc["tiers"]):
                assert x["paid"]==y["paid"]==z["paid"] and x["claims"]==y["claims"];tiers+=1
            epochs+=1
    print(json.dumps(dict(schema="USD-056",predecessor_commit=BASE,predecessor_blobs=PINS,
      tiny_trajectories=scenarios,tolerance_sweep=tiny,ungated_total_regret=str(ungated_regret),
      baseline_total_regret=str(baseline_regret),all_budget_bound_checks=prefix_checks,
      exact_threshold_boundary_checks=boundary_checks,scaled_period_budget_checks=scaled_checks,adverse=adverse,first_admission=first_admission,
      policy_trajectories=36,policy_epochs=epochs,tier_budget_comparisons=tiers,policy_gate_census=gate_census,
      policy_vs_053=dict(improved=policy_better,tied=policy_tied,worse=policy_worse),policy_oracle_matches=policy_zero,
      policy_total_regret=str(pr),policy_053_total_regret=str(br),
      migrated_prefix_records=sum(map(len,prefixes)),migration_head=s["head"],new_records=rows,new_head=final["head"],
      history_rejections=len(controls)+4,synthetic=True,real_payments=0,external_finality="HOLD",
      limitations="Default zero tolerance. Admit forecast change only if expected two-stage scenario objective strictly improves and maximum same-state squared-residual excess over every budget prefix is within exact tolerance. Repeated primitive blocks give the same excess. Refusal selects USD-053 for current residual state; this is a local bound, not a pathwise guarantee against a separate baseline trajectory. Synthetic forecasts remain uncalibrated. No real identity, payment, tax or custody integration."),indent=2,sort_keys=True))
if __name__=="__main__":main()
