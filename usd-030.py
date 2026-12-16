"""USD-030 synthetic creators' pool capitalization, cents and basis points.
No live market data, collections, asset trades, title verification or payments.
"""
from hashlib import sha256
from pathlib import Path
from itertools import product
import json

ROOT=Path(__file__).resolve().parent
PIN="1f5e58d8ac6b24ece6cf4bf12993675cef0141352ed859a4fd118184b2242207"
# Hypothetical distinct external revenue bases, not actual company revenues.
SECTORS={"recommendations_and_advertising":400_000_000_00,
         "commerce_and_matching":300_000_000_00,
         "automation_and_software":200_000_000_00,
         "data_and_content_licensing":100_000_000_00}
# Three synthetic cohorts: USD-029 examples, 25/50/25.
BASE=10_000
OPERATIONS=500
SILICON=1000
BP=10_000

def budget(n,prior):
    if type(n) is not int or n<=0 or n%4: raise ValueError("positive multiple of four required")
    amounts=[prior["examples"][k]["total"] for k in ("minimum_age","overlap","maximum")]
    target=sum(c*a for c,a in zip((n//4,n//2,n//4),amounts))
    floor=n*BASE
    overhead=n*(OPERATIONS+SILICON)
    return dict(n=n,carbon_floor=floor,carbon_target=target,enhancement=target-floor,
                operations=n*OPERATIONS,silicon=n*SILICON,
                mandatory=floor+overhead,full=target+overhead)

def revenue(rate,level):
    if not 0<=rate<=BP or not 0<=level<=BP: raise ValueError("invalid basis points")
    # Floor each month's aggregate settled contribution once.
    return sum(SECTORS.values())*rate*level//(12*BP*BP)

def simulate(b,rate,level,months,drawdown,reserve_months):
    if months<1 or not 0<=drawdown<=BP or reserve_months<0:raise ValueError("invalid scenario")
    goal=b["mandatory"]*reserve_months
    cash=goal
    btc_open=goal
    btc_mark=btc_open*(BP-drawdown)//BP
    collected=0; paid_ops=0;paid_silicon=0;paid_floor=0;paid_extra=0;miss_floor=0;miss_required=0
    records=[]
    for month in range(1,months+1):
        opening=cash
        inflow=revenue(rate,level)
        cash+=inflow;collected+=inflow
        # Essential operating/support costs before cash allocation to carbon;
        # report any unfunded obligation. No issued payment instructions.
        ops=min(cash,b["operations"]);cash-=ops
        silicon=min(cash,b["silicon"]);cash-=silicon
        floor=min(cash,b["carbon_floor"]);cash-=floor
        extra=min(b["enhancement"],max(0,cash-goal));cash-=extra
        paid_ops+=ops;paid_silicon+=silicon;paid_floor+=floor;paid_extra+=extra
        miss_floor+=b["carbon_floor"]-floor
        miss_required+=b["mandatory"]-(ops+silicon+floor)
        assert opening+inflow==cash+ops+silicon+floor+extra
        assert cash>=0 and (extra==0 or cash>=goal)
        records.append(dict(month=month,opening_cash=opening,contribution=inflow,operations=ops,
                          silicon=silicon,carbon_floor=floor,enhancements=extra,closing_cash=cash,
                          missing_floor=b["carbon_floor"]-floor))
    assert goal+collected==cash+paid_ops+paid_silicon+paid_floor+paid_extra
    return dict(rate_bps=rate,revenue_level_bps=level,months=months,drawdown_bps=drawdown,
                reserve_months=reserve_months,opening_cash=goal,opening_btc_mark=btc_open,
                closing_btc_mark=btc_mark,closing_cash=cash,contributions=collected,
                allocated_operations=paid_ops,allocated_silicon=paid_silicon,
                allocated_floor=paid_floor,allocated_enhancement=paid_extra,
                floor_deficit=miss_floor,mandatory_deficit=miss_required,
                target_deficit=months*b["carbon_target"]-paid_floor-paid_extra,
                all_floor_funded=miss_floor==0,all_target_funded=miss_floor==0 and paid_extra==months*b["enhancement"],
                records=records)

def main():
    raw=(ROOT/"usd-029-results.json").read_bytes()
    assert sha256(raw).hexdigest()==PIN
    prior=json.loads(raw)
    assert prior["base"]==BASE and prior["maximum_total"]==20000
    b=budget(10_000,prior)
    options=dict(populations=[1000,10000,100000],rates=[100,200,300,500],
                 revenue_levels=[0,2500,5000,10000],months=[1,3,6,12],
                 btc_drawdowns=[0,2500,5000,8000],reserve_months=[0,3,6])
    census=[]
    for n,r,l,m,d,q in product(*options.values()):
        s=simulate(budget(n,prior),r,l,m,d,q)
        # Independent whole-period accounting and constant monthly revenue oracle.
        assert s["contributions"]==m*revenue(r,l)
        assert s["floor_deficit"]==m*n*BASE-s["allocated_floor"]
        assert s["closing_btc_mark"]==s["opening_btc_mark"]*(BP-d)//BP
        # BTC marked value must never alter cash or allocation decisions.
        baseline=simulate(budget(n,prior),r,l,m,0,q)
        assert all(s[k]==baseline[k] for k in ("closing_cash","allocated_floor","allocated_enhancement","mandatory_deficit"))
        census.append((s["all_floor_funded"],s["all_target_funded"]))
    examples={
        "normal":simulate(b,300,10000,12,0,6),
        "half_revenue":simulate(b,300,5000,12,5000,6),
        "six_month_interruption":simulate(b,300,0,6,8000,6),
        "twelve_month_interruption":simulate(b,300,0,12,8000,6),
        "no_opening_reserves":simulate(b,300,0,1,0,0),
        "low_collection_rate":simulate(b,100,10000,12,0,6)}
    a=examples["normal"]; z=examples["six_month_interruption"]; t=examples["twelve_month_interruption"]
    checks={
        "predecessor":True,"inclusive_eligibility_preserved":prior["age_min"]==18 and prior["age_max"]==62,
        "cohort_average":b["carbon_target"]==157_500_000,
        "monthly_floor":b["carbon_floor"]==100_000_000,"monthly_mandatory":b["mandatory"]==115_000_000,
        "monthly_full":b["full"]==172_500_000,"annual_contribution":a["contributions"]==3_000_000_000,
        "normal_full_target":a["all_target_funded"],"six_month_cash_floor":z["all_floor_funded"],
        "six_month_cash_exhausted":z["closing_cash"]==0,"interruption_no_extra":z["allocated_enhancement"]==0,
        "twelve_month_floor_deficit":t["floor_deficit"]==600_000_000,
        "eighty_percent_mark_loss":z["closing_btc_mark"]==138_000_000,
        "btc_not_cash":t["closing_cash"]==0 and t["closing_btc_mark"]>0,
        "census_complete":len(census)==2304,
        "all_census_accounting_and_mark_isolation":True}
    assert all(checks.values()),checks
    # Exact minimum integer basis-point rate with monthly settlement rounding.
    minrate=lambda target:next((r for r in range(BP+1) if revenue(r,BP)>=target),None)
    report=dict(schema="USD-030",prior_sha256=PIN,currency="USD cents",synthetic=True,
                sector_annual_revenue=SECTORS,budget=b,annual_mandatory=12*b["mandatory"],
                annual_full=12*b["full"],minimum_floor_rate_bps=minrate(b["mandatory"]),
                minimum_full_rate_bps=minrate(b["full"]),examples=examples,grid=options,
                census_cases=len(census),floor_funded_cases=sum(x[0] for x in census),
                target_funded_cases=sum(x[1] for x in census),checks=checks,
                named_passed=sum(checks.values()),real_payments=0,external_finality="HOLD",
                note="Illustrative synthetic scenarios; BTC mark is not spending cash. Opening cash and BTC balances are hypothetical separate assets. No real census, revenue verification, collectability or individual disbursement.")
    (ROOT/"usd-030-results.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:report[k] for k in ("named_passed","census_cases","floor_funded_cases","target_funded_cases","minimum_floor_rate_bps","minimum_full_rate_bps")},indent=2))
if __name__=="__main__":main()
