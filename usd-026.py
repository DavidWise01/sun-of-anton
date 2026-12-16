"""USD-026 treasury stress accounting, entirely synthetic; no external custody or trades."""
from dataclasses import dataclass, asdict, replace
from hashlib import sha256
from itertools import product
from pathlib import Path
import json

BASE = Path(__file__).resolve().parent
P24 = "94c04467650e2ec14f2e258f887fab2e7de6d32210cc0834af02b8e8009f7df4"
P25 = "cae73cab4ef8e9a12db2749e391b077d2062e9a14a18f58d8a1e3342ea0a313a"
BPS = 10000
SAT = 100000000
D = 100

@dataclass(frozen=True)
class Treasury:
    foundation_cash: int
    creator_cash: int
    creator_due: int
    creator_disputed: int
    other_due: int
    protected: int
    monthly_burn: int
    interruption_months: int
    bitcoin_sats: int
    encumbered_sats: int
    fictional_price_cents: int
    drawdown_bps: int
    haircut_bps: int
    backing_target: int
    cash_evidence: bool
    segregated_accounts: bool
    liabilities_complete: bool
    bitcoin_custody_evidence: bool
    bitcoin_ownership_evidence: bool
    price_fresh: bool
    bitcoin_unencumbered_verified: bool

def evaluate(t):
    """Evidence flags are scenario assumptions, not proof or authentication."""
    for k,v in asdict(t).items():
        if k.endswith(("evidence","accounts","complete","fresh","verified")):
            if type(v) is not bool:raise ValueError("invalid evidence flag")
        elif type(v) is not int or v < 0:raise ValueError("invalid nonnegative integer")
    if t.creator_disputed>t.creator_due or t.encumbered_sats>t.bitcoin_sats or not 0<=t.drawdown_bps<=BPS or not 0<=t.haircut_bps<=BPS or not t.monthly_burn or not t.backing_target:
        raise ValueError("invalid treasury boundaries")
    required=t.protected+t.interruption_months*t.monthly_burn
    cash_evidenced=t.cash_evidence and t.segregated_accounts and t.liabilities_complete
    # Creator funds are not foundation cash; a creator deficit is reserved before floor qualification.
    creator_gap=max(0,t.creator_due-t.creator_cash)
    net_cash=max(0,t.foundation_cash-t.other_due-creator_gap)
    admitted_cash=net_cash if cash_evidenced else 0
    creator_funded=cash_evidenced and t.creator_cash>=t.creator_due
    cash_pass=cash_evidenced and t.foundation_cash>=t.other_due+creator_gap and admitted_cash>=required
    months=max(0,admitted_cash-t.protected)//t.monthly_burn
    price=t.fictional_price_cents*(BPS-t.drawdown_bps)//BPS
    bitcoin_mark=t.bitcoin_sats*price//SAT
    free_mark=(t.bitcoin_sats-t.encumbered_sats)*price//SAT
    bitcoin_evidenced=t.bitcoin_custody_evidence and t.bitcoin_ownership_evidence and t.price_fresh and t.bitcoin_unencumbered_verified and t.liabilities_complete
    admitted_bitcoin=free_mark*(BPS-t.haircut_bps)//BPS if bitcoin_evidenced else 0
    backing_pass=bitcoin_evidenced and admitted_bitcoin>=t.backing_target
    # Balance sheet status is conditional (synthetic), not a financial attestation.
    gross_assets=t.foundation_cash+t.creator_cash+bitcoin_mark
    nominal_due=t.creator_due+t.other_due
    assert 0<=admitted_bitcoin<=free_mark<=bitcoin_mark
    assert admitted_cash<=t.foundation_cash
    return dict(foundation_cash=t.foundation_cash,creator_cash=t.creator_cash,
        creator_due=t.creator_due,creator_disputed=t.creator_disputed,
        creator_undisputed=t.creator_due-t.creator_disputed,creator_funding_gap=creator_gap,
        other_due=t.other_due,liquid_requirement=required,admitted_liquid_cash=admitted_cash,
        cash_shortfall=max(0,required-admitted_cash),months_covered=months,
        cash_floor="PASS" if cash_pass else "HOLD",
        creator_funding="PASS" if creator_funded else "HOLD",
        bitcoin_mark=bitcoin_mark,bitcoin_free_mark=free_mark,admitted_bitcoin=admitted_bitcoin,
        bitcoin_drawdown_bps=t.drawdown_bps,bitcoin_haircut_bps=t.haircut_bps,
        backing_target=t.backing_target,bitcoin_backing="PASS" if backing_pass else "HOLD",
        gross_marked_assets=gross_assets,nominal_liabilities=nominal_due,
        book_net_mark=gross_assets-nominal_due,
        combined="PASS" if cash_pass and creator_funded and backing_pass else "HOLD",
        actual_external_custody="UNVERIFIED",external_finality="HOLD",real_payments=0)

def main():
    raw24=(BASE/"usd-024-results.json").read_bytes()
    raw25=(BASE/"usd-025-results.json").read_bytes()
    assert sha256(raw24).hexdigest()==P24 and sha256(raw25).hexdigest()==P25
    a,b=map(json.loads,(raw24,raw25))
    assert a["synthetic"] and b["synthetic"] and b["upstream_sha256"]==P24
    assert a["baseline"]["creators_pool"]==b["pool"]
    p=a["policy"];pools=b["baseline"]
    assert sum(pools["proposed"].values())+pools["hold_total"]==b["pool"]
    # Restore the pool as a separate modeled payable + dedicated cash account:
    # upstream closing cash already excludes this designated pool.
    t=Treasury(a["baseline"]["closing_cash"],b["pool"],b["pool"],pools["hold_total"],0,
        p["protected"],a["monthly_foundation"],p["interruption_months"],
        a["bitcoin"]["synthetic_satoshis"],0,a["bitcoin"]["fictional_start_price_cents"],0,5000,
        250000*D,True,True,True,True,True,True,True)
    baseline=evaluate(t)
    scenarios={f"drawdown_{d}":evaluate(replace(t,drawdown_bps=d*100)) for d in (0,25,50,75,80,100)}
    scenarios.update({
        "no_independent_custody":evaluate(replace(t,bitcoin_custody_evidence=False)),
        "stale_price":evaluate(replace(t,price_fresh=False)),
        "half_encumbered":evaluate(replace(t,encumbered_sats=5*SAT)),
        "all_encumbered":evaluate(replace(t,encumbered_sats=10*SAT)),
        "unverified_cash":evaluate(replace(t,cash_evidence=False)),
        "unsegregated_accounts":evaluate(replace(t,segregated_accounts=False)),
        "incomplete_liabilities":evaluate(replace(t,liabilities_complete=False)),
        "cash_shortfall":evaluate(replace(t,foundation_cash=750000*D)),
        "creator_deficit":evaluate(replace(t,creator_cash=0)),
        "creator_dispute":evaluate(replace(t,creator_disputed=b["dispute"]["hold_total"])),
        "other_liabilities":evaluate(replace(t,other_due=100000*D)),
        "total_btc_loss_cash_failure":evaluate(replace(t,drawdown_bps=BPS,foundation_cash=100000*D))
    })
    def reject(**kwargs):
        try:evaluate(replace(t,**kwargs))
        except ValueError:return True
        return False
    cash_status=lambda k:scenarios[k]["cash_floor"]
    btc_status=lambda k:scenarios[k]["bitcoin_backing"]
    tests={
        "previous_results_pinned":True,
        "cash_roll_forward_conservation":a["baseline"]["opening_cash"]+a["baseline"]["contribution"]-a["baseline"]["operating"]-a["baseline"]["carbon_total"]-a["baseline"]["silicon_total"]==t.foundation_cash+t.creator_cash,
        "liquid_requirement":baseline["liquid_requirement"]==805000*D,
        "baseline_liquid":baseline["admitted_liquid_cash"]==873000*D and baseline["cash_floor"]=="PASS",
        "baseline_six_months":baseline["months_covered"]==6,
        "baseline_creator_liability":baseline["creator_due"]==17000*D and baseline["creator_funding"]=="PASS",
        "gross_assets":baseline["gross_marked_assets"]==1890000*D,
        "net_marked_assets":baseline["book_net_mark"]==1873000*D,
        "baseline_btc_haircut":baseline["admitted_bitcoin"]==500000*D,
        "break_even_50pct_drawdown":btc_status("drawdown_50")=="PASS" and scenarios["drawdown_50"]["admitted_bitcoin"]==250000*D,
        "80pct_drawdown_hold":btc_status("drawdown_80")=="HOLD",
        "100pct_loss_no_liquidity_change":scenarios["drawdown_100"]["bitcoin_mark"]==0 and cash_status("drawdown_100")=="PASS",
        "drawdowns_do_not_reduce_liquid_cash":all(scenarios[f"drawdown_{d}"]["admitted_liquid_cash"]==baseline["admitted_liquid_cash"] for d in (0,25,50,75,80,100)),
        "custody_evidence_gate":scenarios["no_independent_custody"]["admitted_bitcoin"]==0 and cash_status("no_independent_custody")=="PASS",
        "stale_price_gate":scenarios["stale_price"]["admitted_bitcoin"]==0,
        "encumbered_assets_excluded":scenarios["half_encumbered"]["admitted_bitcoin"]==250000*D and scenarios["all_encumbered"]["admitted_bitcoin"]==0,
        "unverified_cash_gate":cash_status("unverified_cash")=="HOLD",
        "segregation_gate":cash_status("unsegregated_accounts")=="HOLD",
        "liabilities_completeness_gate":scenarios["incomplete_liabilities"]["combined"]=="HOLD",
        "btc_never_substitutes_for_cash":cash_status("cash_shortfall")=="HOLD" and btc_status("cash_shortfall")=="PASS",
        "creator_shortfall_reserved":scenarios["creator_deficit"]["admitted_liquid_cash"]==856000*D and scenarios["creator_deficit"]["creator_funding"]=="HOLD",
        "dispute_remains_full_liability":scenarios["creator_dispute"]["creator_due"]==17000*D and scenarios["creator_dispute"]["creator_disputed"]==8500*D,
        "other_liability_deducted":scenarios["other_liabilities"]["admitted_liquid_cash"]==773000*D and cash_status("other_liabilities")=="HOLD",
        "zero_btc_and_cash_failure_hold":scenarios["total_btc_loss_cash_failure"]["combined"]=="HOLD",
        "invalid_encumbrance_rejected":reject(encumbered_sats=11*SAT),
        "invalid_dispute_rejected":reject(creator_disputed=t.creator_due+1),
        "invalid_drawdown_rejected":reject(drawdown_bps=BPS+1),
        "invalid_haircut_rejected":reject(haircut_bps=BPS+1),
        "negative_cash_rejected":reject(foundation_cash=-1),
        "no_execution":all(r["external_finality"]=="HOLD" and r["real_payments"]==0 for r in scenarios.values())
    }
    n=0
    for dd,h,fc,cc,od,enc,ev in product((0,2500,5000,7500,8000,10000),(0,5000,10000),(0,750000*D,805000*D,873000*D),(0,8500*D,17000*D),(0,100000*D),(0,5*SAT,10*SAT),range(8)):
        variant=replace(t,drawdown_bps=dd,haircut_bps=h,foundation_cash=fc,creator_cash=cc,other_due=od,
                        encumbered_sats=enc,cash_evidence=bool(ev&1),bitcoin_custody_evidence=bool(ev&2),liabilities_complete=bool(ev&4))
        r=evaluate(variant)
        assert r["admitted_liquid_cash"]==evaluate(replace(variant,drawdown_bps=BPS))["admitted_liquid_cash"]
        assert r["admitted_bitcoin"]<=r["bitcoin_free_mark"]
        assert r["combined"]=="HOLD" or (r["cash_floor"]==r["creator_funding"]==r["bitcoin_backing"]=="PASS")
        assert r["real_payments"]==0
        n+=1
    tests["deterministic_boundary_sweep"]=n==10368
    assert all(tests.values()),tests
    result=dict(schema="ANTON/USD-026/1",synthetic=True,currency="USD cents",prior={"usd024":P24,"usd025":P25},
        assumed_treasury=asdict(t),baseline=baseline,scenarios=scenarios,tests=tests,named_passed=sum(tests.values()),
        boundary_cases=n,real_payments=0,external_finality="HOLD",
        limits=["Hypothetical holdings and evidence flags; no actual proof of reserves, ownership, liabilities or wallet control.",
                "50% haircut and 250000 USD backing target are illustrative parameters, not portfolio recommendations.",
                "Cash reserve target is a policy requirement, not an enforceable financial liability. Creator payable is separately earmarked.",
                "No trading, leverage, automatic liquidation, transfers, or redemption claims."])
    raw=(json.dumps(result,indent=2,sort_keys=True)+"\n").encode()
    (BASE/"usd-026-results.json").write_bytes(raw)
    assert sha256((BASE/"usd-024-results.json").read_bytes()).hexdigest()==P24 and sha256((BASE/"usd-025-results.json").read_bytes()).hexdigest()==P25
    print(f"PASS {sum(tests.values())}/{len(tests)} named checks; {n} boundary cases")
    print(sha256(raw).hexdigest())

if __name__=="__main__":main()
