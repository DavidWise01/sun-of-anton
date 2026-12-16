"""USD-028: synthetic age/work/experience supplemental-income policy. No real identities."""
from pathlib import Path
from hashlib import sha256
from itertools import product
import json
BASE=Path(__file__).resolve().parent
PIN="fc510fe075bd1b71d9f8aef68877aa6ed5463c9671b31b26fc0adb01766bb767"
D=100
BPS=10000
FLOOR=100*D
MAX_AGE_BONUS=50*D
WORK={"none_or_unreported":0,"part_time_or_training":15*D,"paid_full_time":30*D,
      "substantial_caregiving":30*D,"volunteering":15*D}
MAX_EXPERIENCE_YEARS=20

def rate(age,activity,experience):
    if type(age) is not int or type(experience) is not int or age<0 or experience<0 or activity not in WORK:
        raise ValueError("invalid profile")
    if not 18<=age<=62:
        return dict(eligible=False,base=0,age_bonus=0,work_bonus=0,experience_bonus=0,total=0)
    if experience>age-18:
        raise ValueError("overlapping or implausible adult experience years")
    a=(age-18)*MAX_AGE_BONUS//44
    w=WORK[activity]
    x=min(experience,MAX_EXPERIENCE_YEARS)*D
    return dict(eligible=True,base=FLOOR,age_bonus=a,work_bonus=w,experience_bonus=x,total=FLOOR+a+w+x)

def cohort():
    # Balanced factorial synthetic cohort, not a demographic forecast.
    rows=[]
    for i,(age,work,years) in enumerate(product((21,30,40,50,60),WORK,(0,5,10,20)),1):
        exp=min(years,age-18)
        # Group duplicate profiles are explicit disjoint synthetic enrollment groups.
        rows.append(dict(group=f"G{i:03}",count=100,age=age,activity=work,experience=exp,
                         **rate(age,work,exp)))
    return rows

def distribute(rows, carbon_budget):
    """Equal base first. Proportional target bonuses, cents rounded down per capita."""
    if type(carbon_budget) is not int or carbon_budget<0:raise ValueError("invalid budget")
    n=sum(r["count"] for r in rows)
    if n==0:return dict(allocated=0,unused=carbon_budget,base_per_uuid=0,bonus_paid=0,base_full=True,full_target=True,rows=[])
    base=min(FLOOR,carbon_budget//n)
    remaining=carbon_budget-base*n
    bonus_target=sum((r["total"]-FLOOR)*r["count"] for r in rows)
    bonus_budget=min(remaining,bonus_target) if base==FLOOR else 0
    out=[];bonus_paid=0
    for r in rows:
        target=r["total"]-FLOOR
        bonus=target*bonus_budget//bonus_target if bonus_target else 0
        bonus_paid+=bonus*r["count"]
        out.append(dict(group=r["group"],count=r["count"],target=r["total"],per_uuid=base+bonus,bonus=bonus))
    allocated=base*n+bonus_paid
    assert allocated<=carbon_budget and bonus_paid<=bonus_budget
    assert not bonus_paid or base==FLOOR
    assert all(r["per_uuid"]<=r["target"] for r in out)
    return dict(allocated=allocated,unused=carbon_budget-allocated,base_per_uuid=base,bonus_paid=bonus_paid,
                base_full=base==FLOOR,full_target=allocated==FLOOR*n+bonus_target,rows=out)

def main():
    raw=(BASE/"usd-027-results.json").read_bytes()
    assert sha256(raw).hexdigest()==PIN
    upstream=json.loads(raw)
    assert upstream["synthetic_policy"] and upstream["real_payments"]==0
    base=upstream["cases"]["10000"]
    rows=cohort();n=sum(r["count"] for r in rows)
    target=sum(r["total"]*r["count"] for r in rows)
    floor=n*FLOOR
    bonuses=target-floor
    silicon=base["silicon_total"];operating=base["operating"]
    full_burn=target+silicon+operating
    min_burn=floor+silicon+operating
    target_pool=base["creator_target"]
    extra_for_creators=(target_pool*BPS+base["creator_share_bps"]-1)//base["creator_share_bps"]
    collection=full_burn+extra_for_creators
    rev=(collection*BPS+base["contribution_bps"]-1)//base["contribution_bps"]
    scenarios={
        "full_target":distribute(rows,target),
        "base_only":distribute(rows,floor),
        "half_bonus":distribute(rows,floor+bonuses//2),
        "half_floor":distribute(rows,floor//2),
        "zero_funding":distribute(rows,0)}
    examples=[
        dict(label="18 · no reported work",age=18,activity="none_or_unreported",experience=0,**rate(18,"none_or_unreported",0)),
        dict(label="25 · training / part-time",age=25,activity="part_time_or_training",experience=3,**rate(25,"part_time_or_training",3)),
        dict(label="40 · full-time paid work",age=40,activity="paid_full_time",experience=15,**rate(40,"paid_full_time",15)),
        dict(label="40 · substantial caregiving",age=40,activity="substantial_caregiving",experience=15,**rate(40,"substantial_caregiving",15)),
        dict(label="62 · sustained work",age=62,activity="paid_full_time",experience=20,**rate(62,"paid_full_time",20))]
    def reject(*args):
        try:rate(*args)
        except ValueError:return True
        return False
    checks={
        "predecessor_digest":True,
        "age_17_excluded":not rate(17,"none_or_unreported",0)["eligible"],
        "age_18_admitted":rate(18,"none_or_unreported",0)["total"]==FLOOR,
        "age_62_admitted":rate(62,"paid_full_time",20)["total"]==200*D,
        "age_63_excluded":not rate(63,"paid_full_time",20)["eligible"],
        "unreported_work_baseline":rate(30,"none_or_unreported",0)["total"]>=FLOOR,
        "caregiving_paid_work_parity":rate(40,"substantial_caregiving",15)==rate(40,"paid_full_time",15),
        "learning_volunteering_parity":rate(40,"part_time_or_training",15)==rate(40,"volunteering",15),
        "experience_clamp":rate(62,"paid_full_time",20)==rate(62,"paid_full_time",44),
        "age_bonus_monotonic":all(rate(a,"none_or_unreported",0)["total"]<=rate(a+1,"none_or_unreported",0)["total"] for a in range(18,62)),
        "experience_inconsistent_rejected":reject(18,"paid_full_time",1),
        "negative_experience_rejected":reject(30,"paid_full_time",-1),
        "unknown_activity_rejected":reject(30,"unknown",1),
        "invalid_age_rejected":reject(-1,"none_or_unreported",0),
        "cohort_size":n==10000,
        "full_target_conservation":scenarios["full_target"]["allocated"]==target and scenarios["full_target"]["full_target"],
        "base_only_no_bonus":scenarios["base_only"]["bonus_paid"]==0 and scenarios["base_only"]["base_full"],
        "half_floor_equal":all(r["per_uuid"]==50*D for r in scenarios["half_floor"]["rows"]),
        "half_floor_no_bonus":scenarios["half_floor"]["bonus_paid"]==0,
        "half_bonus_preserves_floor":scenarios["half_bonus"]["base_full"] and not scenarios["half_bonus"]["full_target"],
        "zero_budget_no_payout":scenarios["zero_funding"]["allocated"]==0,
        "reserve_preserves_original_floor":7*min_burn==base["required_opening_liquid_reserve"],
        "full_target_reserve_greater":7*full_burn>7*min_burn,
        "creator_pool_preserved_in_full_funding_target":extra_for_creators*base["creator_share_bps"]//BPS>=target_pool,
        "nonoverlapping_accounting":collection==target+silicon+operating+extra_for_creators
    }
    nchecks=0
    for age,work,exp in product(range(18,63),WORK,range(45)):
        if exp>age-18:continue
        r=rate(age,work,exp)
        assert FLOOR<=r["total"]<=200*D
        assert r["total"]==r["base"]+r["age_bonus"]+r["work_bonus"]+r["experience_bonus"]
        nchecks+=1
    assert nchecks==5175
    checks["eligible_profile_census"]=True
    budget_checks=0
    for budget in range(0,target+1, max(1,target//1000)):
        result=distribute(rows,budget)
        assert result["allocated"]+result["unused"]==budget
        assert not result["bonus_paid"] or result["base_full"]
        budget_checks+=1
    checks["budget_census"]=budget_checks>=1001
    assert all(checks.values()),checks
    out=dict(schema="ANTON/USD-028/1",synthetic_policy=True,currency="USD cents",
        prior_sha256=PIN,eligibility={"minimum_age":18,"maximum_age":62,"inclusive":True,
        "participation":"voluntary","identity":"one eligible carbon UUID; optional silicon familiar"},
        rates={"base":FLOOR,"maximum_age_bonus":MAX_AGE_BONUS,"activity":WORK,
        "experience_per_year":D,"experience_year_cap":MAX_EXPERIENCE_YEARS,"maximum_total":200*D},
        examples=examples,cohort=rows,participants=n,monthly_minimum_carbon=floor,
        monthly_target_carbon=target,monthly_bonus_target=bonuses,mean_target_per_uuid_cents=target//n,
        monthly_silicon=silicon,monthly_operating=operating,monthly_full_foundation=full_burn,
        full_creator_pool_target=target_pool,minimum_liquid_reserve=7*min_burn,
        scaled_target_liquid_reserve=7*full_burn,required_monthly_contribution=collection,
        required_monthly_eligible_revenue=rev,required_annual_eligible_revenue=12*rev,
        scenarios={k:{a:b for a,b in v.items() if a!="rows"} for k,v in scenarios.items()},checks=checks,named_passed=sum(checks.values()),profile_cases=nchecks,
        budget_cases=budget_checks,real_payments=0,external_finality="HOLD",
        limits=["User-set age band; dollar increments and work categories are illustrative choices.",
                "Base floor does not depend on employment, disability, caregiving, or disclosure of private data.",
                "Caregiving, learning, volunteering and employment are recognized; unreported work does not remove the base.",
                "No actual eligibility verification or claim assessment. The balanced synthetic cohort is not Minnesota's real demographics.",
                "Benefits interactions and legislative authority require review. No actual revenue, real payments, or Bitcoin custody."])
    data=(json.dumps(out,indent=2,sort_keys=True)+"\n").encode()
    (BASE/"usd-028-results.json").write_bytes(data)
    assert sha256((BASE/"usd-027-results.json").read_bytes()).hexdigest()==PIN
    print(f"PASS {sum(checks.values())}/{len(checks)} named checks; {nchecks} profiles; {budget_checks} budget cases")
    print("monthly target",target,"avg cents",target/n,"monthly revenue",rev,"reserve",7*full_burn)
    print(sha256(data).hexdigest())

if __name__=="__main__":main()
