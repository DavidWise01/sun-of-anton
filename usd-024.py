"""USD-024: synthetic accounting simulator; no accounts, network, wallets or transfers."""
from dataclasses import dataclass, asdict
import hashlib
import json
from pathlib import Path

D = 100  # integer cents per dollar
BPS = 10_000

@dataclass(frozen=True)
class Policy:
    carbon: int = 1000
    silicon: int = 1000
    carbon_floor: int = 100 * D
    silicon_floor: int = 10 * D
    operating: int = 5000 * D
    protected: int = 115000 * D
    interruption_months: int = 6
    creator_bps: int = 2000
    contribution_bps: int = 200

    @property
    def burn(self):
        return self.operating + self.carbon * self.carbon_floor + self.silicon * self.silicon_floor

    @property
    def target(self):
        return self.protected + self.interruption_months * self.burn

def split_pool(pool, weights):
    """Largest remainder in cents; deterministic tie-break by synthetic creator ID."""
    if not weights or not pool:
        return {}
    assert all(type(w) is int and w > 0 for w in weights.values())
    total = sum(weights.values())
    quotient = {k: pool*w // total for k,w in weights.items()}
    rank = sorted(weights, key=lambda k: (-(pool*weights[k] % total), k))
    for k in rank[:pool - sum(quotient.values())]:
        quotient[k] += 1
    return quotient

def month(p, cash, assessed_revenue, weights):
    # Assessed revenue here is collected USD net of existing contractual creator
    # compensation, refunds and excluded revenue; entries must be non-overlapping.
    assert all(type(x) is int and x >= 0 for x in (cash, assessed_revenue))
    assert 0 <= p.creator_bps <= BPS and 0 <= p.contribution_bps <= BPS
    assert p.carbon > 0 and 0 <= p.silicon <= p.carbon
    receipt = assessed_revenue * p.contribution_bps // BPS
    balance = cash + receipt
    spendable = max(0, balance - p.protected)
    op = min(p.operating, spendable)
    spendable -= op
    # Equal per-person allocations, no preference for creators.
    c = min(p.carbon_floor, spendable // p.carbon) if op == p.operating else 0
    carbon = c * p.carbon
    spendable -= carbon
    s = min(p.silicon_floor, spendable // p.silicon) if p.silicon and c == p.carbon_floor else 0
    silicon = s * p.silicon
    base = op + carbon + silicon
    before_pool = balance - base
    full = op == p.operating and c == p.carbon_floor and (not p.silicon or s == p.silicon_floor)
    # Only fresh collected surplus is allocable; reserve is replenished first.
    eligible = min(max(0, before_pool-p.target), max(0, receipt-base)) if full and weights else 0
    pool = eligible * p.creator_bps // BPS
    allocation = split_pool(pool, weights)
    closing = before_pool-pool
    assert closing >= min(p.protected, balance)
    assert cash + receipt == op + carbon + silicon + pool + closing
    assert sum(allocation.values()) == pool
    assert not pool or (full and closing >= p.target)
    assert not silicon or c == p.carbon_floor
    return dict(opening_cash=cash, assessed_revenue=assessed_revenue, contribution=receipt,
                operating=op, carbon_per_uuid=c, carbon_total=carbon,
                silicon_per_uuid=s, silicon_total=silicon, creators_pool=pool,
                creator_distribution=allocation, closing_cash=closing, foundation_full=full,
                reserve_target_met=closing>=p.target, status="PASS" if full else "HOLD")

def simulate(p, cash, revenues, weights):
    rows = []
    for n, rev in enumerate(revenues, 1):
        row = month(p, cash, rev, weights)
        rows.append(dict(month=n, **row))
        cash = row["closing_cash"]
    return rows

def collateral(btc_satoshis, fictional_price_cents, drawdown_bps):
    assert 0 <= drawdown_bps <= BPS
    return btc_satoshis * fictional_price_cents * (BPS-drawdown_bps) // (100_000_000 * BPS)

def main():
    p = Policy()
    weights = {"creator-A": 5, "creator-B": 3, "creator-C": 2}
    baseline = month(p,p.target,10_000_000*D,weights)
    zero = simulate(p,p.target,[0]*7,weights)
    partial = month(p,150_000*D,0,weights)
    low = month(p,p.target,3_000_000*D,weights)
    restore = month(p,zero[5]["closing_cash"],10_000_000*D,weights)
    no_claims = month(p,p.target,10_000_000*D,{})
    no_silicon = month(Policy(silicon=0),Policy(silicon=0).target,10_000_000*D,weights)
    btc = [dict(drawdown_pct=d//100, collateral_value=collateral(10*100_000_000,100_000*D,d),
                carbon_per_uuid=baseline["carbon_per_uuid"], closing_cash=baseline["closing_cash"])
           for d in (0,5000,8000,10000)]
    checks = {
        "minimum_capitalization": p.target == 805_000*D,
        "normal_revenue": baseline["contribution"] == 200_000*D,
        "carbon_floor": baseline["carbon_total"] == 100_000*D,
        "silicon_floor": baseline["silicon_total"] == 10_000*D,
        "creator_pool": baseline["creators_pool"] == 17_000*D,
        "creator_exact_split": baseline["creator_distribution"] == {"creator-A":8500*D,"creator-B":5100*D,"creator-C":3400*D},
        "baseline_closing_cash": baseline["closing_cash"] == 873_000*D,
        "six_month_interruption": all(r["foundation_full"] for r in zero[:6]),
        "six_month_closing_reserve": zero[5]["closing_cash"] == p.protected,
        "seventh_month_hold": not zero[6]["foundation_full"] and zero[6]["closing_cash"] == p.protected,
        "zero_revenue_no_creator_pool": all(r["creators_pool"]==0 for r in zero),
        "partial_carbon_equality": partial["carbon_per_uuid"]==30*D and partial["silicon_total"]==0,
        "partial_hold": partial["status"]=="HOLD",
        "low_revenue_reserve_draw": low["foundation_full"] and low["closing_cash"]==750_000*D and low["creators_pool"]==0,
        "reserve_rebuild_before_pool": restore["foundation_full"] and restore["creators_pool"]==0,
        "no_verified_creators_no_pool": no_claims["creators_pool"]==0,
        "silicon_optional": no_silicon["foundation_full"] and no_silicon["silicon_total"]==0,
        "creator_rounding_conservation": split_pool(2,{"A":1,"B":1,"C":1})=={"A":1,"B":1,"C":0},
        "btc_drawdown_independent": len({(r["carbon_per_uuid"],r["closing_cash"]) for r in btc})==1,
        "btc_total_loss": btc[-1]["collateral_value"]==0,
    }
    # Deterministic sweep of economic boundary cases.
    sweep_count = 0
    for opening in range(0,1_000_001,50_000):
        for revenue in range(0,10_000_001,500_000):
            for w in ({},weights):
                r=month(p,opening*D,revenue*D,w)
                assert r["carbon_per_uuid"] <= p.carbon_floor
                assert r["silicon_per_uuid"] <= p.silicon_floor
                assert r["closing_cash"]>=0
                sweep_count += 1
    checks["deterministic_boundary_sweep"] = sweep_count == 882
    assert all(checks.values()), checks
    result = dict(schema="ANTON/USD-024/1", synthetic=True, currency="USD cents",
                  policy=asdict(p), monthly_foundation=p.burn, minimum_liquid_capital=p.target,
                  baseline=baseline, zero_revenue=zero, partial=partial, lower_revenue=low,
                  reserve_recovery=restore, no_creator_claims=no_claims, no_silicon=no_silicon,
                  bitcoin=dict(synthetic_satoshis=10*100_000_000, fictional_start_price_cents=100_000*D,
                    scenarios=btc, included_in_liquid_reserve=False, actual_custody_verified=False),
                  boundary_cases=sweep_count, checks=checks, named_passed=sum(checks.values()),
                  real_payments=0, external_finality="HOLD",
                  inherited_usd023r21_sha256="734f348776954f34359816c2502b0708b5be09d9dfa9926058d525b39b1dbc30")
    out=Path(__file__).with_name("usd-024-results.json")
    raw=(json.dumps(result,indent=2,sort_keys=True)+"\n").encode()
    out.write_bytes(raw)
    print(f"PASS {sum(checks.values())}/{len(checks)} named checks; {sweep_count} boundary cases")
    print(hashlib.sha256(raw).hexdigest())

if __name__=="__main__":
    main()
