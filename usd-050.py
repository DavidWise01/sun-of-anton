"""USD-050: prospective dynamic entitlement revisions over USD-049's exact cycle.
Synthetic only; no real identity data, payment authorization, or financial debt.
"""
from fractions import Fraction
from pathlib import Path
from hashlib import sha1,sha256
from itertools import product
import json
import random
import runpy

PREDECESSOR="a0120c33eecb87f81ec92d5efc0f0a98acbba370"
PREDECESSOR_SOURCE_BLOB="2252f04f7fac7c5b0d544702c891ed0208e92d87"
PREDECESSOR_RESULT_BLOB="57816b11bc29de471ad99b8673905aa5bb187829"
SOURCE=Path(__file__).with_name("usd-049.py")
raw=SOURCE.read_bytes()
if sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()!=PREDECESSOR_SOURCE_BLOB:
    raise RuntimeError("USD-049 source differs from qualified blob")
Cycle=runpy.run_path(str(SOURCE))["Cycle"]
TIERS=("silicon","foundation","enhancement","dividend")
GENESIS="0"*64

def cents(x):
    if type(x) is not int or x<0:raise ValueError("nonnegative integer required")

def canonical(obj):
    return json.dumps(obj,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode()

def normalize(profiles):
    out=[]
    for p in profiles:
        if not isinstance(p,(list,tuple)) or len(p)!=4:raise ValueError("profile shape")
        key,age,work,experience=p
        if type(key) is not str or not key or len(key)>40 or not key.isascii() or not key.replace("-","").isalnum():
            raise ValueError("synthetic key required")
        for x in (age,work,experience):cents(x)
        if age>130 or work>3 or experience>3:raise ValueError("profile range")
        out.append((key,age,work,experience))
    if len(set(p[0] for p in out))!=len(out):raise ValueError("duplicate pair key")
    return tuple(sorted(out))

def entitlement(p):
    key,age,work,experience=p
    if not 18<=age<=62:return (0,0,0,0)
    age_band=min(3,(age-18)//11)
    return (1000,10000,3000+1000*(age_band+work+experience),5850)

def initial(opening):
    cents(opening)
    return {"epoch":0,"cash":opening,"head":GENESIS,"vectors":[()] * 4,"versions":[0]*4,
        "phases":[0]*4,"register":[{} for _ in TIERS],"lifetime_paid":[{} for _ in TIERS]}

def step(state,epoch,profiles,revenue):
    cents(epoch);cents(revenue)
    if epoch!=state["epoch"]+1:raise ValueError("only next epoch admitted")
    profiles=normalize(profiles);caps=[entitlement(p) for p in profiles]
    vectors=[tuple((p[0],c[j]) for p,c in zip(profiles,caps) if c[j]) for j in range(4)]
    mandatory=sum(c[0]+c[1] for c in caps);reserve=6*mandatory
    opening=state["cash"];cash=opening+revenue;versions=[];phases=[];register=[];paid=[];rows=[]
    for j,t in enumerate(TIERS):
        old=state["vectors"][j];vec=vectors[j];changed=vec!=old
        phase=0 if changed else state["phases"][j]
        version=state["versions"][j]+int(changed)
        cy=Cycle([c for k,c in vec]);budget=cash if j<2 else max(0,cash-reserve)
        a,end=cy.window(phase,budget);ap,_=cy.window(phase,budget+1)
        assert all(x<=y for x,y in zip(a,ap))
        B=sum(a);C=cy.C;cash-=B
        # Lifetime rounding measurement remains in exact rational cents, even on roster changes.
        obs=state["register"][j].copy();tot=state["lifetime_paid"][j].copy()
        for (k,c),x in zip(vec,a):
            obs[k]=obs.get(k,Fraction(0))+Fraction(B*c,C)-x
            tot[k]=tot.get(k,0)+x
        assert sum(obs.values(),Fraction(0))==0
        versions.append(version);phases.append(end);register.append(obs);paid.append(tot)
        rows.append({"tier":t,"version":version,"revision":changed,
            "claims":list(map(list,vec)),"opening_phase":phase,"closing_phase":end,
            "allocated":dict((k,x) for (k,c),x in zip(vec,a)),"paid":B,"unfunded":C-B,
            "lifetime_rounding_cents":{k:str(v) for k,v in sorted(obs.items())},
            "lifetime_paid_cents":dict(sorted(tot.items()))})
    assert cash>=0 and opening+revenue==cash+sum(r["paid"] for r in rows)
    source={"epoch":epoch,"profiles":list(map(list,profiles)),"revenue":revenue,"opening":opening,
        "closing":cash,"reserve_target":reserve,"previous":state["head"],"tiers":rows}
    record=source|{"digest":sha256(canonical(source)).hexdigest()}
    nxt={"epoch":epoch,"cash":cash,"head":record["digest"],"vectors":vectors,"versions":versions,
        "phases":phases,"register":register,"lifetime_paid":paid}
    return nxt,record

def simulate(opening,plan):
    state=initial(opening);records=[]
    for epoch,(profiles,revenue) in enumerate(plan,1):
        state,row=step(state,epoch,profiles,revenue);records.append(row)
    return state,records

def replay(opening,records,expected_head):
    try:
        s=initial(opening)
        for row in records:
            s,expected=step(s,row["epoch"],row["profiles"],row["revenue"])
            if canonical(expected)!=canonical(row):return False
        return s["head"]==expected_head
    except (KeyError,ValueError,TypeError,AssertionError):return False

def main():
    policy=0
    for age,work,exp in product(range(131),range(4),range(4)):
        out=entitlement(("p",age,work,exp))
        assert (out[0:2]==(1000,10000) and 3000<=out[2]<=12000 and out[3]==5850) if 18<=age<=62 else out==(0,0,0,0)
        policy+=1
    p1=[("A",30,1,1),("B",62,2,3),("C",17,0,0)]
    p2=[("A",30,2,1),("B",62,2,3),("C",17,0,0)]
    p3=[("A",30,2,1),("B",63,2,3),("C",18,0,0)]
    p4=[("A",31,2,1),("B",63,2,3),("C",18,0,0)]
    plan=[(p,22001) for p in (p1,p2,p3,p4)]
    s,rows=simulate(132000,plan)
    assert [r["revision"] for r in rows[1]["tiers"]]==[False,False,True,False]
    assert [r["revision"] for r in rows[2]["tiers"]]==[True]*4
    assert [r["revision"] for r in rows[3]["tiers"]]==[False]*4
    assert rows[-1]["tiers"][1]["lifetime_paid_cents"]=={"A":40000,"B":20000,"C":20000}
    assert "B" not in rows[-1]["tiers"][1]["allocated"]
    assert replay(132000,rows,s["head"])
    # A revised future cannot modify an earlier prefix.
    _,earlier=simulate(132000,plan[:2]);assert earlier==rows[:2]
    _,alternative=simulate(132000,plan[:2]+[(p1,0),(p2,0)]);assert alternative[:2]==rows[:2]
    rng=random.Random(50);histories=epochs=revisions=retained=0
    for trial in range(150):
        opening=rng.randrange(500001);plan=[]
        profiles=[(f"p{i}",rng.randrange(16,65),rng.randrange(4),rng.randrange(4)) for i in range(6)]
        for e in range(12):
            if e and rng.randrange(3)==0:
                i=rng.randrange(6);k,a,w,x=profiles[i];profiles[i]=(k,min(130,a+1),rng.randrange(4),x)
            roster=[p for p in profiles if rng.randrange(8)>0]
            plan.append((roster,rng.randrange(150001)))
        s1,records=simulate(opening,plan)
        s2,reverse=simulate(opening,[(list(reversed(r)),b) for r,b in plan])
        assert records==reverse and s1==s2
        assert replay(opening,records,s1["head"])
        assert opening+sum(b for r,b in plan)==s1["cash"]+sum(sum(x.values()) for x in s1["lifetime_paid"])
        for i,row in enumerate(records):
            prior=records[i-1] if i else None
            for j,tier in enumerate(row["tiers"]):
                if prior:
                    old=prior["tiers"][j]
                    if tier["revision"]:
                        assert tier["version"]==old["version"]+1 and tier["opening_phase"]==0;revisions+=1
                    else:
                        assert tier["version"]==old["version"] and tier["opening_phase"]==old["closing_phase"];retained+=1
                assert all(v<=dict(tier["claims"])[k] for k,v in tier["allocated"].items())
            epochs+=1
        histories+=1
    invalid=0
    for args in [([("A",18,0,0),("A",19,1,1)],1,1),([("A",18,4,0)],1,1),
        ([("A",True,0,0)],1,1),([("A",18,0,0)],-1,1),([("A",18,0,0)],1,0),
        ([("A",18,0,0)],1,2),([("A",131,0,0)],1,1),([("A",18,0,-1)],1,1)]:
        try:step(initial(0),args[2],args[0],args[1])
        except ValueError:invalid+=1
        else:raise AssertionError("invalid admitted")
    tamper=[]
    altered=json.loads(json.dumps(rows));altered[0]["tiers"][1]["paid"]+=1
    tamper.append(altered)
    tamper.extend([rows[1:],rows[:1]+rows,rows[::-1],rows[:-1]])
    assert all(not replay(132000,x,rows[-1]["digest"]) for x in tamper)
    assert not replay(132000,rows,"f"*64)
    print(json.dumps({"schema":"USD-050","predecessor_commit":PREDECESSOR,
        "predecessor_source_blob":PREDECESSOR_SOURCE_BLOB,"predecessor_result_blob":PREDECESSOR_RESULT_BLOB,
        "policy_cases":policy,"qualified_histories":histories,"qualified_epochs":epochs,"fixed_register_tier_checks":epochs*4,
        "changed_tier_transitions":revisions,"retained_tier_transitions":retained,"invalid_input_rejections":invalid,
        "altered_history_rejections":len(tamper)+1,"example":rows,"example_head":rows[-1]["digest"],
        "synthetic":True,"real_payments":0,"external_finality":"HOLD",
        "limitations":"Illustrative age 18-62 inclusive, age bands and work/experience scores chosen for simulation; no verified policy or actual identities. Monthly roster revisions are prospective; unchanged monetary tiers retain phase; changed tiers reset phase. Historical rounding survives as non-payable metadata; frequent changes may accumulate discrepancy. Hash chain requires independently trusted head for external integrity. No benefits, taxes, custody or real payment integration."},indent=2,sort_keys=True))
if __name__=="__main__":main()
