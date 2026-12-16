"""USD-049: cyclic temporal equity, fixed synthetic ordinal roster; no payments."""
from fractions import Fraction
from itertools import product
from math import lcm
import json
import random

PREDECESSOR="9872746edecb8b9b962305ee4bc42c63a1e6eecb"
PREDECESSOR_RESULT_BLOB="53c662e679cd974aff06a0150a63a42fff259e69"
TIERS=("silicon","foundation","enhancement","dividend")
CLAIMS=tuple(tuple((1000,10000,(3000,6000,9000,12000)[i//25],5850)[j] for i in range(100)) for j in range(4))
CAPS=tuple(sum(x) for x in CLAIMS)
RESERVE=6_600_000
OPENING=6_880_000

def valid(x):
    if type(x) is not int or x<0:raise ValueError("nonnegative integer required")

class Cycle:
    def __init__(self,claims):
        self.c=tuple(claims)
        for c in self.c:valid(c)
        self.C=sum(self.c);self.n=len(self.c);self.active=sum(c>0 for c in self.c)
        self.D=lcm(*(2*c for c in self.c if c))
        self.steps=tuple(self.D//(2*c) if c else 0 for c in self.c)
    def prefix(self,b):
        valid(b)
        if b>self.C:raise ValueError("prefix exceeds cycle")
        if b==0:return [0]*self.n
        if b==self.C:return list(self.c)
        def counts(t):
            return [min(c,(t//s+1)//2) if s and t>=0 else 0 for c,s in zip(self.c,self.steps)]
        lo,hi=0,self.D
        while lo<hi:
            m=(lo+hi)//2
            if sum(counts(m))>=b:hi=m
            else:lo=m+1
        a=counts(lo-1);at=counts(lo);left=b-sum(a)
        for i in range(self.n):
            if left and at[i]>a[i]:a[i]+=1;left-=1
        assert left==0
        return a
    def window(self,phase,budget):
        valid(phase);valid(budget)
        if phase>=max(self.C,1):raise ValueError("phase outside cycle")
        B=min(budget,self.C)
        if not self.C:return [0]*self.n,0
        wrap,end=divmod(phase+B,self.C)
        a=self.prefix(phase);z=self.prefix(end)
        out=[w*wrap+y-x for w,y,x in zip(self.c,z,a)]
        assert sum(out)==B and all(0<=x<=c for x,c in zip(out,self.c))
        return out,end
    def register(self,phase):
        p=self.prefix(phase)
        return [phase*c-self.C*a for c,a in zip(self.c,p)]

def slots(c):
    return [i for _,i in sorted((Fraction(2*k-1,2*v),i) for i,v in enumerate(c) for k in range(1,v+1))]

def check_bound(cycle,phase):
    z=cycle.register(phase)
    assert sum(z)==0
    # At a midpoint threshold each prefix count differs from t*c_i by <=1/2.
    assert all(2*abs(d)<=cycle.C+cycle.active*c for d,c in zip(z,cycle.c))
    if phase==0:assert all(d==0 for d in z)
    return z

def history(c,budgets):
    cy=Cycle(c);phase=0;funded=0;totals=[0]*len(c);out=[]
    for e,b in enumerate(budgets):
        a,phase=cy.window(phase,b);funded+=min(cy.C,b)
        totals=[x+y for x,y in zip(totals,a)]
        z=check_bound(cy,phase)
        assert z==[funded*v-cy.C*x for v,x in zip(c,totals)]
        out.append({"epoch":e+1,"budget":b,"allocation":a,"total":totals[:],"phase":phase,"register":z})
    return out

def annual(revs):
    cash=OPENING;paid=[0]*4;phases=[0]*4;cycles=[Cycle(c) for c in CLAIMS];peak=[Fraction(0)]*4
    checks=0
    for rev in revs:
        cash+=rev;supply=cash
        expected=[min(CAPS[0],cash),min(CAPS[1],max(0,cash-CAPS[0])),
            min(CAPS[2],max(0,cash-sum(CAPS[:2])-RESERVE)),
            min(CAPS[3],max(0,cash-sum(CAPS[:3])-RESERVE))]
        for j,cy in enumerate(cycles):
            budget=cash if j<2 else max(0,cash-RESERVE)
            a,p=cy.window(phases[j],budget);nxt,_=cy.window(phases[j],budget+1)
            assert all(x<=y for x,y in zip(a,nxt));checks+=1
            assert sum(a)==expected[j];paid[j]+=sum(a);cash-=sum(a);phases[j]=p
            z=check_bound(cy,p)
            peak[j]=max(peak[j],max(Fraction(abs(x),cy.C) for x in z))
        assert cash==supply-sum(expected)>=0
    assert cash+sum(paid)==OPENING+sum(revs)
    return {"closing":cash,"paid":dict(zip(TIERS,paid)),"foundation_shortfall":12*CAPS[1]-paid[1],
        "max_rounding_register_cents":dict(zip(TIERS,map(str,peak))),"final_phases":dict(zip(TIERS,phases)),
        "adjacent_tier_checks":checks}

def main():
    small=adjacent=closures=0;worst=Fraction(0)
    for claims in product(range(4),repeat=4):
        cy=Cycle(claims);seq=slots(claims)
        for phase in range(max(cy.C,1)):
            z=check_bound(cy,phase)
            if cy.C:worst=max(worst,max(Fraction(abs(d),cy.C) for d in z))
            prev=None
            for b in range(cy.C+2):
                a,p=cy.window(phase,b);B=min(b,cy.C)
                ref=[0]*len(claims)
                for k in range(B):ref[seq[(phase+k)%cy.C]]+=1
                assert a==ref
                assert p==(phase+B)%max(cy.C,1)
                next_register=check_bound(cy,p)
                assert next_register==[d+B*c-cy.C*x for d,c,x in zip(z,claims,a)]
                small+=1
                if prev is not None:assert all(x<=y for x,y in zip(prev,a));adjacent+=1
                if B==cy.C:assert a==list(claims) and p==phase;closures+=1
                prev=a
    rng=random.Random(49);history_steps=phase_closures=0;history_worst=Fraction(0)
    for n in (2,3,7,25,100):
        for _ in range(40):
            claims=[rng.randrange(0,13) for i in range(n)];cy=Cycle(claims)
            budgets=[rng.randrange(cy.C+1) for _ in range(60)]
            rows=history(claims,budgets)
            for row in rows:
                if cy.C:history_worst=max(history_worst,max(Fraction(abs(v),cy.C) for v in row["register"]))
                if row["phase"]==0:phase_closures+=1
                history_steps+=1
    ex=history([2,1],[1]*12)
    assert ex[-1]["total"]==[8,4] and ex[-1]["register"]==[0,0]
    cfg={"steady":[3000000]*12,"six_month_outage":[0]*6+[3000000]*6,
      "twelve_month_outage":[0]*12,"variable":[3000000,0,500000,2000000,1100000,3000000]*2}
    annuals={k:annual(v) for k,v in cfg.items()}
    expected={"steady":(13660000,0),"six_month_outage":(7730000,0),"twelve_month_outage":(0,5820000),"variable":(7165000,0)}
    for k,(close,short) in expected.items():assert (annuals[k]["closing"],annuals[k]["foundation_shortfall"])==(close,short)
    rejected=0
    for call in (lambda:Cycle([-1]),lambda:Cycle([True]),lambda:Cycle([1]).window(-1,1),
        lambda:Cycle([1]).window(1,1),lambda:Cycle([1]).window(0,-1),
        lambda:Cycle([1]).prefix(2),lambda:Cycle([1]).window(0,1.5)):
        try:call()
        except ValueError:rejected+=1
        else:raise AssertionError("invalid admitted")
    print(json.dumps({"schema":"USD-049","predecessor_commit":PREDECESSOR,"predecessor_result_blob":PREDECESSOR_RESULT_BLOB,
        "small_window_oracle_cases":small,"small_adjacent_budget_checks":adjacent,"full_cycle_window_checks":closures,
        "small_max_register_cents":str(worst),"variable_history_epochs":history_steps,"history_phase_zero_events":phase_closures,
        "variable_max_register_cents":str(history_worst),"unequal_example":ex,"annual":annuals,"expected_rejections":rejected,
        "synthetic":True,"real_payments":0,"external_finality":"HOLD",
        "limitations":"Fixed ordinal roster and entitlement vector, immutable tie order, start at phase zero. Register is not debt. No guarantee after entitlement or roster changes; no external payments, tax, legal or custody integration. Exact LCM rank search has not been benchmarked for very large heterogeneous denominators."},indent=2,sort_keys=True))
if __name__=="__main__":main()
