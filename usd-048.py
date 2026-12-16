"""USD-048: exact temporal rounding register on a fixed synthetic roster.
The register is non-payable observation data, never an account balance or debt.
"""
from fractions import Fraction
from itertools import product
from math import lcm
import json
import random

PREDECESSOR="a02399dea0b95b618c4988c0add1b201bf9c989e"
PREDECESSOR_RESULT_BLOB="99917b42715386eb43fa340bb7d7fc73f5f7471d"
TIERS=("silicon","foundation","enhancement","dividend")
CLAIMS=tuple(tuple((1000,10000,(3000,6000,9000,12000)[i//25],5850)[j] for i in range(100)) for j in range(4))
CAPS=tuple(sum(x) for x in CLAIMS)
RESERVE=6_600_000
OPENING=6_880_000

def valid(x):
    if type(x) is not int or x<0:raise ValueError("nonnegative integer required")

def allocate(claim,budget,epoch,ledger,carry=True):
    """Fixed ordinal roster. Ledger entries have units 1/sum(claim) cent."""
    valid(budget);valid(epoch)
    claim=tuple(claim);ledger=tuple(ledger)
    n=len(claim)
    if n!=len(ledger) or any(type(v) is not int for v in ledger) or sum(ledger)!=0:
        raise ValueError("incompatible fairness register")
    for c in claim:valid(c)
    if any(c==0 and v!=0 for c,v in zip(claim,ledger)):raise ValueError("zero claim cannot carry discrepancy")
    C=sum(claim);B=min(C,budget)
    if not B:return [0]*n
    if B==C:return list(claim)
    D=lcm(*(2*c for c in claim if c))
    step=[D//(2*c) if c else 0 for c in claim]
    def counts(t):
        return [min(c,(t//s+1)//2) if s and t>=0 else 0 for c,s in zip(claim,step)]
    lo,hi=0,D
    while lo<hi:
        mid=(lo+hi)//2
        if sum(counts(mid))>=B:hi=mid
        else:lo=mid+1
    a=counts(lo-1);at=counts(lo);left=B-sum(a)
    rank=sorted(range(n),key=lambda i:(-ledger[i] if carry else 0,(i-epoch)%n))
    for i in rank:
        if left and at[i]>a[i]:a[i]+=1;left-=1
    assert left==0
    return a

def transition(claim,budget,epoch,ledger,carry=True):
    a=allocate(claim,budget,epoch,ledger,carry);C=sum(claim);B=min(C,budget)
    nxt=[z+B*c-C*x for z,c,x in zip(ledger,claim,a)]
    assert sum(a)==B and all(0<=x<=c for x,c in zip(a,claim))
    assert sum(nxt)==0
    return a,nxt

def reference(claim,budget,epoch,ledger,carry=True):
    n=len(claim)
    slots=sorted((Fraction(2*k-1,2*c),-ledger[i] if carry else 0,(i-epoch)%n,i)
        for i,c in enumerate(claim) for k in range(1,c+1))
    a=[0]*n
    for _,_,_,i in slots[:budget]:a[i]+=1
    return a

def trajectory(claim,budgets,carry):
    ledger=[0]*len(claim);totals=[0]*len(claim);rows=[]
    for e,b in enumerate(budgets):
        a,ledger=transition(claim,b,e,ledger,carry)
        totals=[x+y for x,y in zip(totals,a)]
        rows.append({"epoch":e+1,"budget":b,"allocation":a,"total":totals[:],"register":ledger[:]})
    return rows

def annual(revs):
    cash=OPENING;paid=[0]*4;register=[[0]*100 for _ in range(4)];max_abs=[0]*4;checks=0
    for e,rev in enumerate(revs):
        cash+=rev
        supply=cash
        expected=[min(CAPS[0],cash),min(CAPS[1],max(0,cash-CAPS[0])),
            min(CAPS[2],max(0,cash-sum(CAPS[:2])-RESERVE)),
            min(CAPS[3],max(0,cash-sum(CAPS[:3])-RESERVE))]
        for j,claim in enumerate(CLAIMS):
            b=cash if j<2 else max(0,cash-RESERVE)
            a,nxt=transition(claim,b,e,register[j])
            ap=allocate(claim,b+1,e,register[j])
            assert all(x<=y for x,y in zip(a,ap));checks+=1
            x=sum(a);assert x==expected[j];cash-=x;paid[j]+=x;register[j]=nxt
            max_abs[j]=max(max_abs[j],max(abs(v) for v in nxt))
        assert cash==supply-sum(expected)>=0
    assert cash+sum(paid)==OPENING+sum(revs)
    return {"closing":cash,"paid":dict(zip(TIERS,paid)),"foundation_shortfall":12*CAPS[1]-paid[1],
        "max_abs_register_cents":{t:str(Fraction(v,C)) for t,v,C in zip(TIERS,max_abs,CAPS)},
        "fixed_register_tier_checks":checks}

def main():
    small=adjacent=0
    for cs in product(range(4),repeat=4):
        C=sum(cs)
        # A reachable register from every first possible budget at epoch zero.
        for first in range(C+1):
            _,ledger=transition(cs,first,0,[0]*4)
            prev=None
            for b in range(C+2):
                a,nxt=transition(cs,b,1,ledger)
                assert a==reference(cs,b,1,ledger)
                assert not sum(nxt)
                small+=1
                if prev is not None:
                    assert all(x<=y for x,y in zip(prev,a));adjacent+=1
                prev=a
    rng=random.Random(48);equal_steps=0;worst_equal=Fraction(0)
    # Any variable funding path for equal claims: carry prioritizes lower cumulative awards.
    for n in (2,3,7,25,100):
        for trial in range(50):
            c=rng.randrange(1,100);claims=[c]*n
            ledger=[0]*n;totals=[0]*n;funded=0
            for e in range(60):
                budget=rng.randrange(n*c+1)
                a,ledger=transition(claims,budget,e,ledger);funded+=budget
                totals=[x+y for x,y in zip(totals,a)]
                assert max(totals)-min(totals)<=1
                assert all(z==funded*c-n*c*v for z,v in zip(ledger,totals))
                assert sum(totals)==funded
                worst_equal=max(worst_equal,max(Fraction(abs(z),n*c) for z in ledger))
                equal_steps+=1
    patterned=[1,0,0]*12
    example={k:trajectory([10,10,10],patterned,carry) for k,carry in (("rotation",False),("temporal",True))}
    assert example["rotation"][-1]["total"]==[12,0,0]
    assert example["temporal"][-1]["total"]==[4,4,4]
    drift=trajectory([2,1],[1]*12,True)
    assert drift[-1]["register"]==[-12,12]
    cfg={"steady":[3000000]*12,"six_month_outage":[0]*6+[3000000]*6,
      "twelve_month_outage":[0]*12,"variable":[3000000,0,500000,2000000,1100000,3000000]*2}
    annuals={k:annual(v) for k,v in cfg.items()}
    expected={"steady":(13660000,0),"six_month_outage":(7730000,0),"twelve_month_outage":(0,5820000),"variable":(7165000,0)}
    for k,(close,short) in expected.items():assert (annuals[k]["closing"],annuals[k]["foundation_shortfall"])==(close,short)
    rejected=0
    for args in [([1,2],-1,0,[0,0]),([1,2],1,-1,[0,0]),([1,-2],1,0,[0,0]),([1,2],1,0,[0]),([1,2],1,0,[1,0]),([0,2],1,0,[1,-1]),([1,2],True,0,[0,0])]:
        try:allocate(*args)
        except ValueError:rejected+=1
        else:raise AssertionError("invalid register admitted")
    report={"schema":"USD-048","predecessor_commit":PREDECESSOR,"predecessor_result_blob":PREDECESSOR_RESULT_BLOB,
        "small_reference_comparisons":small,"adjacent_budget_checks":adjacent,"equal_claim_variable_path_steps":equal_steps,
        "max_abs_equal_claim_register_cents":str(worst_equal),"patterned_example":example,
        "unequal_non_tied_drift":drift,"annual":annuals,"expected_rejections":rejected,
        "synthetic":True,"real_payments":0,"external_finality":"HOLD",
        "limitations":"Fixed ordinal identities and claims throughout each register. Carry changes only equal midpoint ties; no general bound for unequal claims. Registers are proportional rounding observations, not wages, arrears or financial debts. No legal, custody or payment integration."}
    print(json.dumps(report,indent=2,sort_keys=True))

if __name__=="__main__":main()
