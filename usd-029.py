"""USD-029: synthetic contribution recognition and non-overlapping experience.
No personal data, activity surveillance, external verification, or payments.
"""
from pathlib import Path
from hashlib import sha256
from itertools import product, permutations
import json

BASE=Path(__file__).resolve().parent
PIN="ff1f3457811ad4713b4c0828cd8c596d9ca4173a5bdf2f77af3504c2da4bb915"
CATEGORIES=("employment","education","skills_training","caregiving","community_service","mentorship")
MONTH_HOURS=720
HOUR_CAP=120
CENTS_PER_HOUR=25
EXPERIENCE_CAP=20
D=100

def union_length(intervals):
    if not intervals:return 0
    ordered=sorted(intervals)
    left,right=ordered[0]
    total=0
    for a,b in ordered[1:]:
        if a<=right:right=max(right,b)
        else:total+=right-left;left,right=a,b
    return total+right-left

def receipt(id,category,start,end,confirmed=True,consent=True):
    return dict(id=id,category=category,start=start,end=end,confirmed=confirmed,consent=consent)

def admit(receipts,lo,hi):
    candidates={};rejected=0;dups=0;excluded=0
    for r in receipts:
        # Synthetic aggregate interval claims only. An invalid/unconfirmed record
        # cannot suppress an otherwise valid reviewed record.
        if not isinstance(r,dict) or set(r)!={"id","category","start","end","confirmed","consent"} or not isinstance(r["id"],str) or not r["id"] or r["category"] not in CATEGORIES or type(r["start"]) is not int or type(r["end"]) is not int or not lo<=r["start"]<r["end"]<=hi or type(r["confirmed"]) is not bool or type(r["consent"]) is not bool:
            rejected+=1;continue
        if not r["confirmed"] or not r["consent"]:
            excluded+=1;continue
        key=r["id"];v=(r["category"],r["start"],r["end"])
        bucket=candidates.setdefault(key,set())
        if v in bucket:dups+=1
        bucket.add(v)
    conflicts=sorted(k for k,v in candidates.items() if len(v)>1)
    admitted=[next(iter(candidates[k])) for k in sorted(candidates) if k not in conflicts]
    total=union_length([(a,b) for _,a,b in admitted])
    category={c:union_length([(a,b) for t,a,b in admitted if t==c]) for c in CATEGORIES}
    return dict(unique_units=total,by_category=category,overlap_units=sum(category.values())-total,
                duplicate_receipts=dups,excluded_receipts=excluded,rejected_receipts=rejected,
                conflicting_ids=conflicts,admitted_receipts=len(admitted))

def score(age,activity,history):
    if type(age) is not int or age<0:raise ValueError("invalid age")
    if not 18<=age<=62:return dict(eligible=False,base=0,age_bonus=0,activity_bonus=0,experience_bonus=0,total=0)
    a=admit(activity,0,MONTH_HOURS)
    h=admit(history,18,age)
    age_bonus=(age-18)*5000//44
    activity_bonus=min(a["unique_units"],HOUR_CAP)*CENTS_PER_HOUR
    experience_bonus=min(h["unique_units"],EXPERIENCE_CAP)*D
    return dict(eligible=True,base=100*D,age_bonus=age_bonus,activity_bonus=activity_bonus,
                experience_bonus=experience_bonus,total=100*D+age_bonus+activity_bonus+experience_bonus,
                activity=a,history=h)

def main():
    raw=(BASE/"usd-028-results.json").read_bytes()
    assert sha256(raw).hexdigest()==PIN
    previous=json.loads(raw)
    assert previous["eligibility"]["minimum_age"]==18 and previous["eligibility"]["maximum_age"]==62
    assert previous["rates"]["base"]==10000 and previous["rates"]["maximum_total"]==20000
    # Example: mentorship overlaps employment; all three categories count
    # only 100 distinct hours (80 employment + 20 additional education).
    events=[receipt("A","employment",0,80),receipt("B","mentorship",40,70),receipt("C","education",80,100)]
    history=[receipt("H1","employment",20,30),receipt("H2","caregiving",25,35)]
    basic=score(40,events,history)
    enough=score(40,events+[receipt("D","community_service",100,120)],history)
    distinct_duplicate=score(40,events+[receipt("A2","employment",0,80)],history)
    exact_duplicate=score(40,events+[events[0]],history)
    conflict=score(40,events+[receipt("A","education",20,60)],history)
    unconfirmed_conflict=score(40,events+[receipt("A","education",20,60,confirmed=False)],history)
    revoked=score(40,[dict(e,consent=False) for e in events],history)
    unconfirmed=score(40,[dict(e,confirmed=False) for e in events],history)
    no_history=score(40,events,[])
    max_profile=score(62,[receipt("A","caregiving",0,200)],[receipt("H","caregiving",18,62)])
    examples={
      "overlap":basic,"additional_distinct_hours":enough,"duplicate_reference":exact_duplicate,
      "duplicate_activity_different_ref":distinct_duplicate,"conflicting_reference":conflict,
      "unconfirmed_conflict":unconfirmed_conflict,"consent_withdrawn":revoked,"unconfirmed":unconfirmed,
      "no_disclosed_history":no_history,"maximum":max_profile,
      "minimum_age":score(18,[],[]),"outside_age":score(63,[],[])}
    checks={
      "predecessor_digest":True,
      "age_18_entitlement":score(18,[],[])["total"]==10000,
      "age_62_entitlement":max_profile["total"]==20000,
      "age_17_excluded":not score(17,[],[])["eligible"],
      "age_63_excluded":not score(63,[],[])["eligible"],
      "base_independent_of_claims":score(40,[],[])["base"]==10000,
      "six_category_parity":len({score(40,[receipt("A",c,0,60)],[])["activity_bonus"] for c in CATEGORIES})==1,
      "raw_category_hours":sum(basic["activity"]["by_category"].values())==130,
      "distinct_activity_hours":basic["activity"]["unique_units"]==100,
      "overlap_not_double_counted":basic["activity"]["overlap_units"]==30,
      "overlap_history":basic["history"]["unique_units"]==15 and basic["history"]["overlap_units"]==5,
      "example_amount":basic["total"]==16500,
      "extra_twenty_hours":enough["total"]==17000,
      "duplicate_ref_idempotent":exact_duplicate["total"]==basic["total"] and exact_duplicate["activity"]["duplicate_receipts"]==1,
      "duplicate_interval_different_ref":distinct_duplicate["total"]==basic["total"],
      "conflict_held":conflict["activity"]["conflicting_ids"]==["A"] and conflict["activity"]["unique_units"]==50,
      "unconfirmed_conflict_cannot_suppress":unconfirmed_conflict["total"]==basic["total"],
      "consent_withdrawal_preserves_base":revoked["base"]==10000 and revoked["activity_bonus"]==0,
      "unconfirmed_preserves_base":unconfirmed["base"]==10000 and unconfirmed["activity_bonus"]==0,
      "no_experience_disclosure_preserves_base":no_history["base"]==10000 and no_history["experience_bonus"]==0,
      "activity_cap":max_profile["activity_bonus"]==3000,
      "experience_cap":max_profile["experience_bonus"]==2000,
      "future_year_rejected":score(20,[],[receipt("H","education",18,21)])["history"]["rejected_receipts"]==1,
      "negative_slot_rejected":score(40,[receipt("bad","education",-1,20)],[])["activity"]["rejected_receipts"]==1,
      "month_overflow_rejected":score(40,[receipt("bad","education",719,721)],[])["activity"]["rejected_receipts"]==1,
      "order_invariance":all(score(40,list(p),list(q))==basic for p in permutations(events) for q in permutations(history))
    }
    # Exhaust all subsets of synthetic overlapping claims and past periods.
    act=[receipt(f"R{i}",CATEGORIES[i%6],a,b) for i,(a,b) in enumerate(((0,10),(0,20),(10,30),(20,40),(40,60),(40,80),(60,100),(90,150)))]
    hist=[receipt(f"E{i}",CATEGORIES[i],a,b) for i,(a,b) in enumerate(((18,20),(19,23),(22,28),(25,38)))]
    sweep=0
    for am,hm in product(range(256),range(16)):
        a=[r for i,r in enumerate(act) if am>>i&1]
        h=[r for i,r in enumerate(hist) if hm>>i&1]
        result=score(40,a,h)
        # Independent discrete occupancy oracle for both interval systems.
        ah=len(set().union(*(set(range(r["start"],r["end"])) for r in a)))
        eh=len(set().union(*(set(range(r["start"],r["end"])) for r in h)))
        assert result["activity"]["unique_units"]==ah and result["history"]["unique_units"]==eh
        assert result["activity_bonus"]==min(ah,120)*25 and result["experience_bonus"]==min(eh,20)*100
        assert 10000<=result["total"]<=20000
        assert score(40,a+a,h+h)["total"]==result["total"]
        sweep+=1
    checks["exhaustive_subset_oracle"]=sweep==4096
    assert all(checks.values()),checks
    out=dict(schema="ANTON/USD-029/1",synthetic_policy=True,currency="USD cents",prior_sha256=PIN,
      categories=CATEGORIES,age_min=18,age_max=62,base=10000,age_bonus_cap=5000,
      activity_cap_hours=HOUR_CAP,activity_cents_per_hour=CENTS_PER_HOUR,
      experience_cap_years=EXPERIENCE_CAP,experience_cents_per_year=100,maximum_total=20000,
      examples=examples,named_passed=sum(checks.values()),checks=checks,boundary_cases=sweep,
      real_payments=0,external_finality="HOLD",
      limits=["Synthetic activity intervals and past adult-year intervals are model fixtures, not independently authenticated activity.",
        "No actual tracking, PII, private history collection, or degree requirement. Real implementation should accept minimal voluntary aggregate evidence with an appeal route.",
        "Equal-credit categories and caps are illustrative policy decisions, not verified labor equivalence.",
        "No extra payment for overlap within the activity dimension or within experience; current activity and accumulated experience are separate capped dimensions.",
        "Authorizations, funding, eligibility, and Bitcoin custody remain unestablished."])
    data=(json.dumps(out,indent=2,sort_keys=True)+"\n").encode()
    (BASE/"usd-029-results.json").write_bytes(data)
    assert sha256((BASE/"usd-028-results.json").read_bytes()).hexdigest()==PIN
    print(f"PASS {sum(checks.values())}/{len(checks)} named checks; {sweep} subset boundary cases")
    print(sha256(data).hexdigest())

if __name__=="__main__":main()
