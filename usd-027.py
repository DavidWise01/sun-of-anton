"""Minnesota prospective UBI/creator-pool pilot; deterministic, no actual payments or taxes."""
from hashlib import sha256
from pathlib import Path
from itertools import product
import json

BASE=Path(__file__).resolve().parent
PIN24="94c04467650e2ec14f2e258f887fab2e7de6d32210cc0834af02b8e8009f7df4"
PIN26="067dbbf600c1197f9a78bc9603fc6639dcebc41e47120d791fcdb46514e31a9f"
POPULATION=5_830_405 # U.S. Census QuickFacts July 1, 2025, V2025
D=100
BPS=10000

def ceil_div(a,b):
    return (a+b-1)//b

def model(n,silicon_bps,floor,rate,creator_per_person,creator_share=2000,
          months=6,operating_per_person=500,silicon_per=1000,
          btc_target_per=25000,haircut=5000,drawdown=5000):
    if any(type(x) is not int or x<0 for x in (n,silicon_bps,floor,rate,creator_per_person,creator_share,months,operating_per_person,silicon_per,btc_target_per,haircut,drawdown)):
        raise ValueError("invalid nonnegative integer")
    if n>POPULATION or any(x>BPS for x in (silicon_bps,rate,creator_share,haircut,drawdown)):
        raise ValueError("invalid population or fraction")
    silicon=n*silicon_bps//BPS
    carbon_total=n*floor
    silicon_total=silicon*silicon_per
    operating=n*operating_per_person
    burn=carbon_total+silicon_total+operating
    creator_target=n*creator_per_person
    # At a fully capitalized reserve, a 20% creators' share of fresh surplus requires
    # 5 times the specified creator target in post-foundation operating surplus.
    allocatable=ceil_div(creator_target*BPS,creator_share) if creator_target and creator_share else (0 if not creator_target else None)
    collection=None if allocatable is None else burn+allocatable
    floor_revenue=ceil_div(burn*BPS,rate) if rate else (0 if not burn else None)
    total_revenue=ceil_div(collection*BPS,rate) if rate and collection is not None else (0 if collection==0 else None)
    reserve=(months+1)*burn
    backing_target=n*btc_target_per
    # Separate hypothetical asset mark before modeled price shock and haircut.
    # Two exact floors: first the drawdown, then the haircut.
    postshock_min=ceil_div(backing_target*BPS,BPS-haircut) if haircut<BPS else (0 if not backing_target else None)
    btc_mark=None if postshock_min is None else (ceil_div(postshock_min*BPS,BPS-drawdown) if drawdown<BPS else (0 if not postshock_min else None))
    realized_creator=allocatable*creator_share//BPS if allocatable is not None else None
    retained=allocatable-realized_creator if realized_creator is not None else None
    if total_revenue is not None:
        assert total_revenue*rate//BPS>=collection
        if total_revenue:assert (total_revenue-1)*rate//BPS<collection
    if btc_mark is not None:
        assert (btc_mark*(BPS-drawdown)//BPS)*(BPS-haircut)//BPS>=backing_target
        if btc_mark:assert ((btc_mark-1)*(BPS-drawdown)//BPS)*(BPS-haircut)//BPS<backing_target
    return dict(participants=n,silicon_participants=silicon,carbon_per_uuid=floor,
        silicon_per_uuid=silicon_per,carbon_total=carbon_total,silicon_total=silicon_total,
        operating=operating,monthly_foundation=burn,creator_target=creator_target,
        creator_share_bps=creator_share,proposed_creator_pool=realized_creator,retained_surplus=retained,
        contribution_bps=rate,minimum_foundation_revenue_monthly=floor_revenue,
        required_monthly_contributions=collection,required_monthly_eligible_revenue=total_revenue,
        required_annual_eligible_revenue=None if total_revenue is None else total_revenue*12,
        interruption_months=months,protected_closing_reserve=burn,required_opening_liquid_reserve=reserve,
        bitcoin_backing_target=backing_target,bitcoin_pre_shock_mark_requirement=btc_mark,
        bitcoin_haircut_bps=haircut,bitcoin_drawdown_bps=drawdown,
        real_payments=0,actual_revenue_verified=False,external_finality="HOLD")

def main():
    raw24=(BASE/"usd-024-results.json").read_bytes()
    raw26=(BASE/"usd-026-results.json").read_bytes()
    assert sha256(raw24).hexdigest()==PIN24 and sha256(raw26).hexdigest()==PIN26
    a,b=map(json.loads,(raw24,raw26))
    assert a["synthetic"] and b["synthetic"] and b["prior"]["usd024"]==PIN24
    assert a["policy"]["carbon_floor"]==10000 and a["policy"]["silicon_floor"]==1000
    assert a["policy"]["operating"]//a["policy"]["carbon"]==500
    assert b["baseline"]["backing_target"]//a["policy"]["carbon"]==25000
    sizes=(1000,10000,100000,1000000,POPULATION)
    cases={str(n):model(n,BPS,10000,200,1700) for n in sizes}
    base=cases["10000"];full=cases[str(POPULATION)]
    sensitivity=[model(10000,BPS,10000,r,1700) for r in (100,200,300,500,1000)]
    opt_out=model(10000,0,10000,200,1700)
    foundation_only=model(10000,BPS,10000,200,0)
    no_revenue=model(10000,BPS,10000,0,1700)
    zero_btc=model(10000,BPS,10000,200,1700,drawdown=BPS)
    zero_people=model(0,0,10000,0,1700,creator_share=0,haircut=BPS,drawdown=BPS)
    def rejects(**kwargs):
        args=dict(n=10000,silicon_bps=BPS,floor=10000,rate=200,creator_per_person=1700)
        try:model(**(args|kwargs))
        except ValueError:return True
        return False
    # Fixed income floor independent of AI enrollment. No actual eligibility claim.
    checks={
        "predecessors_pinned":True,
        "pilot_population":base["participants"]==10000,
        "pilot_carbon":base["carbon_total"]==1000000*D,
        "pilot_silicon":base["silicon_total"]==100000*D,
        "pilot_opex":base["operating"]==50000*D,
        "pilot_foundation":base["monthly_foundation"]==1150000*D,
        "pilot_creator_pool":base["proposed_creator_pool"]==170000*D,
        "pilot_retained":base["retained_surplus"]==680000*D,
        "pilot_monthly_contribution":base["required_monthly_contributions"]==2000000*D,
        "pilot_monthly_revenue":base["required_monthly_eligible_revenue"]==100000000*D,
        "pilot_annual_revenue":base["required_annual_eligible_revenue"]==1200000000*D,
        "pilot_liquid_reserve":base["required_opening_liquid_reserve"]==8050000*D,
        "pilot_btc_target":base["bitcoin_backing_target"]==2500000*D,
        "pilot_btc_mark":base["bitcoin_pre_shock_mark_requirement"]==10000000*D,
        "state_population_matches_benchmark":full["participants"]==POPULATION,
        "state_reserve_exact":full["required_opening_liquid_reserve"]==4693476025*D,
        "state_revenue_exact":full["required_annual_eligible_revenue"]==699648600000*D,
        "creator_optional":foundation_only["proposed_creator_pool"]==0 and foundation_only["required_monthly_contributions"]==base["monthly_foundation"],
        "silicon_optional_preserves_carbon":opt_out["carbon_total"]==base["carbon_total"] and opt_out["silicon_total"]==0,
        "zero_rate_impossible":no_revenue["required_monthly_eligible_revenue"] is None,
        "total_bitcoin_loss_impossible_backing":zero_btc["bitcoin_pre_shock_mark_requirement"] is None,
        "bitcoin_loss_liquid_independent":zero_btc["required_opening_liquid_reserve"]==base["required_opening_liquid_reserve"],
        "empty_population_zero_obligation":zero_people["required_monthly_contributions"]==0 and zero_people["bitcoin_pre_shock_mark_requirement"]==0,
        "proportional_scale":all(c["required_opening_liquid_reserve"]==n*805*D for n,c in ((int(k),v) for k,v in cases.items())),
        "rate_sensitivity":all(x["required_monthly_eligible_revenue"]>=y["required_monthly_eligible_revenue"] for x,y in zip(sensitivity,sensitivity[1:])),
        "fraction_rejection":rejects(rate=BPS+1),
        "population_rejection":rejects(n=POPULATION+1),
        "negative_floor_rejection":rejects(floor=-1),
        "no_actual_authorization":all(c["external_finality"]=="HOLD" and c["real_payments"]==0 for c in cases.values())
    }
    ncases=0
    for n,s,f,r,cre,share,h,dd in product((0,1,1000,10000,POPULATION),(0,2500,10000),(1,10000,25000),(0,100,200,500),(0,1700),(0,2000),(0,5000,10000),(0,5000,10000)):
        result=model(n,s,f,r,cre,creator_share=share,haircut=h,drawdown=dd)
        assert result["carbon_total"]==n*f
        assert result["required_opening_liquid_reserve"]==7*result["monthly_foundation"]
        assert result["silicon_participants"]<=n
        if result["required_monthly_contributions"] is not None:
            assert result["required_monthly_contributions"]==result["monthly_foundation"]+result["proposed_creator_pool"]+result["retained_surplus"]
        ncases+=1
    checks["boundary_census"]=ncases==6480
    assert all(checks.values()),checks
    out=dict(schema="ANTON/USD-027/1",synthetic_policy=True,currency="USD cents",
        population_source={"source":"U.S. Census Bureau QuickFacts Minnesota (V2025)","url":"https://www.census.gov/quickfacts/MN","date":"2025-07-01","population":POPULATION,"is_eligibility_count":False},
        review_sources={"retirement":"https://www.ssa.gov/retirement","ssi_income":"https://www.ssa.gov/ssi/text-income-ussi.htm"},
        prior={"usd024":PIN24,"usd026":PIN26},cases=cases,rate_sensitivity=sensitivity,
        no_silicon=opt_out,foundation_only=foundation_only,no_revenue=no_revenue,btc_total_loss=zero_btc,
        tests=checks,named_passed=sum(checks.values()),boundary_cases=ncases,
        limits=["Population estimate is a scale benchmark, not a verified eligible cohort; pilot enrollment is voluntary and hypothetical.",
                "No age-cutoff or benefits exclusion has been imposed. Review age policy separately; age 62 does not imply Social Security receipt.",
                "Actual assessable algorithmic revenue has not been measured; contribution rates and costs are illustrative.",
                "No representation that supplemental income will be disregarded for existing means-tested benefit or tax purposes.",
                "No actual Bitcoin is held or acquired. No adoption, statutory authorization, custody, or payment is asserted."],
        real_payments=0,external_finality="HOLD")
    raw=(json.dumps(out,indent=2,sort_keys=True)+"\n").encode()
    (BASE/"usd-027-results.json").write_bytes(raw)
    assert sha256((BASE/"usd-024-results.json").read_bytes()).hexdigest()==PIN24 and sha256((BASE/"usd-026-results.json").read_bytes()).hexdigest()==PIN26
    print(f"PASS {sum(checks.values())}/{len(checks)} named checks; {ncases} boundary cases")
    print(sha256(raw).hexdigest())

if __name__=="__main__":main()
