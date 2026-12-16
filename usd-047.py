"""USD-047: capped monotonic integer-cent allocation, synthetic only."""
from fractions import Fraction
from itertools import product
from math import lcm
import json
import random

PREDECESSOR="5a53c38cc22338a4436b28042c887c6f809cb6fe"
PREDECESSOR_RESULT_BLOB="155672ad33aa05eb31fa89474ef41335505663c8"
TIERS=("silicon","foundation","enhancement","dividend")
N=100
OPENING=6_880_000
RESERVE=6_600_000
CLAIMS=tuple((f"p{i:03}",(1000,10000,(3000,6000,9000,12000)[i//25],5850)) for i in range(N))
CAPS=(100_000,1_000_000,750_000,585_000)

def valid(x):
    if type(x) is not int or x<0: raise ValueError("nonnegative integer required")

def allocate(claims,budget,epoch=0):
    """Take the first budget tickets in fixed midpoint order. No ticket expansion."""
    valid(budget);valid(epoch)
    rows=sorted(claims)
    if len({k for k,c in rows})!=len(rows):raise ValueError("duplicate key")
    for _,c in rows:valid(c)
    n=len(rows);total=sum(c for k,c in rows);b=min(budget,total)
    if b==0:return {k:0 for k,c in rows}
    if b==total:return dict(rows)
    D=lcm(*(2*c for k,c in rows if c))
    steps=[D//(2*c) if c else 0 for k,c in rows]
    def counts(t):
        return [min(c,(t//s+1)//2) if s and t>=0 else 0 for (_,c),s in zip(rows,steps)]
    lo,hi=0,D
    while lo<hi:
        mid=(lo+hi)//2
        if sum(counts(mid))>=b:hi=mid
        else:lo=mid+1
    before=counts(lo-1);at=counts(lo)
    remaining=b-sum(before)
    for j in range(n):
        i=(epoch+j)%n
        if remaining and at[i]>before[i]:
            before[i]+=1;remaining-=1
    assert remaining==0
    return {k:v for (k,c),v in zip(rows,before)}

def hamilton(claims,budget,epoch=0):
    rows=sorted(claims);total=sum(c for k,c in rows);b=min(budget,total)
    if not total:return {k:0 for k,c in rows}
    n=len(rows);v=[b*c//total for k,c in rows]
    order=sorted(range(n),key=lambda i:(-(b*rows[i][1]%total),(i-epoch)%n))
    for i in order[:b-sum(v)]:v[i]+=1
    return {k:x for (k,c),x in zip(rows,v)}

def tickets(claims,epoch):
    rows=sorted(claims);n=len(rows)
    return [k for t,r,k in sorted((Fraction(2*j-1,2*c),(i-epoch)%n,k)
        for i,(k,c) in enumerate(rows) for j in range(1,c+1))]

def check(claims,budget,out):
    caps=dict(claims);assert set(out)==set(caps)
    assert sum(out.values())==min(budget,sum(caps.values()))
    assert all(0<=v<=caps[k] for k,v in out.items())

def settle(cash,epoch):
    valid(cash);valid(epoch)
    totals=[];alloc=[]
    for j in range(4):
        low=cash if j<2 else max(0,cash-RESERVE)
        claims=[(k,c[j]) for k,c in CLAIMS]
        a=allocate(claims,low,epoch);check(claims,low,a)
        paid=sum(a.values());cash-=paid;totals.append(paid);alloc.append(a)
    return {"totals":totals,"allocations":alloc,"closing":cash}

def check_settle(cash,e):
    r=settle(cash,e)
    expected=[min(CAPS[0],cash),min(CAPS[1],max(0,cash-CAPS[0])),
      min(CAPS[2],max(0,cash-sum(CAPS[:2])-RESERVE)),
      min(CAPS[3],max(0,cash-sum(CAPS[:3])-RESERVE))]
    assert r["totals"]==expected and r["closing"]==cash-sum(expected)>=0
    assert all(max(a.values())-min(a.values())<=1 for a in (r["allocations"][0],r["allocations"][1],r["allocations"][3]))
    return r

def main():
    count=transitions=ham_losses=quota_violations=0
    worst=Fraction(0);violation_example=None
    for cs in product(range(6),repeat=4):
        claims=list(zip("abcd",cs));total=sum(cs)
        for e in range(4):
            order=tickets(claims,e);ref={k:0 for k,c in claims}
            prev=None;old=None
            for b in range(total+2):
                if 0<b<=total:ref[order[b-1]]+=1
                a=allocate(claims,b,e);check(claims,b,a)
                assert a==ref==allocate(list(reversed(claims)),b,e)
                h=hamilton(claims,b,e)
                if prev is not None:
                    assert all(a[k]>=prev[k] for k,c in claims)
                    transitions+=1
                    ham_losses+=any(h[k]<old[k] for k,c in claims)
                if total:
                    for k,c in claims:
                        ideal=Fraction(min(b,total)*c,total);err=abs(a[k]-ideal)
                        worst=max(worst,err)
                        if err>=1:
                            quota_violations+=1
                            if violation_example is None:violation_example={"claims":cs,"budget":b,"epoch":e,"allocation":a}
                prev=a;old=h;count+=1
    # Equal claims: fixed budget across all rotations, the total extra cents are equal.
    rotation=0
    claims=[(f"p{i:03}",100) for i in range(100)]
    for b in (1,17,50,99,100,101,5432,9999):
        sums=dict.fromkeys((k for k,c in claims),0)
        for e in range(100):
            a=allocate(claims,b,e);check(claims,b,a);rotation+=1
            for k,v in a.items():sums[k]+=v
        assert set(sums.values())=={b}
    rng=random.Random(47)
    cases=[]
    for base in (0,100000,1100000,7700000,8450000,9035000):
        cases.extend(max(0,base+d) for d in range(-100,101))
    cases.extend(rng.randrange(10_000_001) for _ in range(1000))
    for i,cash in enumerate(cases):
        a=check_settle(cash,i);b=check_settle(cash+1,i)
        assert all(b["allocations"][j][k]>=v for j,aa in enumerate(a["allocations"]) for k,v in aa.items())
    annual={}
    cfg={"steady":[3000000]*12,"six_month_outage":[0]*6+[3000000]*6,
      "twelve_month_outage":[0]*12,"variable":[3000000,0,500000,2000000,1100000,3000000]*2}
    for name,revs in cfg.items():
        cash=OPENING;paid=[0]*4
        for e,rev in enumerate(revs):
            r=check_settle(cash+rev,e);cash=r["closing"];paid=[x+y for x,y in zip(paid,r["totals"])]
        assert cash+sum(paid)==OPENING+sum(revs)
        annual[name]={"closing":cash,"paid":dict(zip(TIERS,paid)),"foundation_shortfall":12*CAPS[1]-paid[1]}
    expected={"steady":(13660000,0),"six_month_outage":(7730000,0),"twelve_month_outage":(0,5820000),"variable":(7165000,0)}
    for k,(close,short) in expected.items():assert (annual[k]["closing"],annual[k]["foundation_shortfall"])==(close,short)
    claims=list(zip("abc",(5,3,1)))
    ex=[{"budget":b,"largest_remainder":hamilton(claims,b),"monotonic":allocate(claims,b)} for b in range(10)]
    assert ex[4]["largest_remainder"]["c"]==1 and ex[5]["largest_remainder"]["c"]==0
    rejects=0
    for args in [([("a",1),("a",2)],1,0),([("a",-1)],1,0),([("a",1)],-1,0),
        ([("a",1)],1,-1),([("a",1)],1.5,0),([("a",True)],1,0)]:
        try:allocate(*args)
        except ValueError:rejects+=1
        else:raise AssertionError("invalid admitted")
    print(json.dumps({"schema":"USD-047","predecessor_commit":PREDECESSOR,"predecessor_result_blob":PREDECESSOR_RESULT_BLOB,
      "algorithm":"capped midpoint ticket order / fixed epoch tie rotation","small_allocations":count,
      "small_adjacent_budget_checks":transitions,"largest_remainder_loss_transitions":ham_losses,
      "monotonic_loss_transitions":0,"quota_violating_participant_cases":quota_violations,
      "max_abs_quota_error_cents":str(worst),"first_quota_violation":violation_example,
      "rotation_allocations":rotation,"treasury_adjacent_budget_checks":len(cases),"annual_months":48,
      "expected_rejections":rejects,"example":ex,"annual":annual,"synthetic":True,"real_payments":0,
      "external_finality":"HOLD","limitations":"Fixed claims, population, priority and epoch. No guarantee across changed claims or rotations. Midpoint order can violate strict proportional quota for unequal entitlements. LCM arithmetic is exact, not benchmarked at massive heterogeneous scale."},indent=2,sort_keys=True))

if __name__=="__main__":main()
