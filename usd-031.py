"""USD-031: synthetic settled external revenue attribution, no real payments.
Integer cents, reviewed fixture identifiers and allocations. No personal data,
real-world source authentication, or assertion of legal accounting treatment.
"""
from pathlib import Path
from hashlib import sha256
from itertools import product, permutations
from collections import defaultdict
import json

ROOT=Path(__file__).resolve().parent
PIN="1c2bf3e3bd9a2daeb56901ae6e8853d73357b8a913705b22913223b76ee46d7d"
BP=10000
SECTORS=("recommendations_and_advertising","commerce_and_matching","automation_and_software","data_and_content_licensing")

def sale(ref,amount,allocation=None,settled=True,external=True):
    return dict(kind="sale",ref=ref,transaction=ref,cents=amount,
                weights=allocation if allocation is not None else {SECTORS[0]:BP},
                settled=settled,external=external)

def refund(ref,transaction,amount,settled=True,external=True):
    return dict(kind="refund",ref=ref,transaction=transaction,cents=amount,weights={},
                settled=settled,external=external)

def valid(r):
    if not isinstance(r,dict) or set(r)!={"kind","ref","transaction","cents","weights","settled","external"}:return False
    if r["kind"] not in ("sale","refund") or any(not isinstance(r[k],str) or not r[k] for k in ("ref","transaction")):return False
    if type(r["cents"]) is not int or r["cents"]<=0 or type(r["settled"]) is not bool or type(r["external"]) is not bool:return False
    w=r["weights"]
    if not isinstance(w,dict):return False
    if r["kind"]=="sale":
        return r["ref"]==r["transaction"] and all(k in SECTORS and type(v) is int and v>0 for k,v in w.items()) and sum(w.values())==BP
    return not w and r["ref"]!=r["transaction"]

def split(amount,weights):
    """Largest remainder with stable lexical tie-break, exact cent conservation."""
    denominator=sum(weights.values())
    if denominator==0:
        if amount!=0:raise ValueError("cannot allocate without weight")
        return {k:0 for k in weights}
    result={k:amount*v//denominator for k,v in weights.items()}
    for k in sorted(weights,key=lambda k: (-(amount*weights[k]%denominator),k))[:amount-sum(result.values())]:
        result[k]+=1
    assert sum(result.values())==amount
    return result

def ledger(records,rate):
    if type(rate) is not int or not 0<=rate<=BP:raise ValueError("invalid rate")
    buckets=defaultdict(dict); invalid=excluded=duplicate=raw_gross=0
    for r in records:
        if not valid(r):invalid+=1;continue
        if not r["settled"] or not r["external"]:excluded+=1;continue
        if r["kind"]=="sale":raw_gross+=r["cents"]
        sig=json.dumps(r,sort_keys=True,separators=(",",":"))
        if sig in buckets[r["ref"]]:duplicate+=1
        buckets[r["ref"]][sig]=r
    held=set();conflicts=[]
    for ref,variants in buckets.items():
        if len(variants)>1:
            conflicts.append(ref)
            held.update(r["transaction"] for r in variants.values())
    canonical=[next(iter(v.values())) for _,v in sorted(buckets.items()) if len(v)==1]
    sales={r["ref"]:r for r in canonical if r["kind"]=="sale"}
    refs=defaultdict(list);orphans=[]
    for r in canonical:
        if r["kind"]=="refund":
            if r["transaction"] not in sales:orphans.append(r["ref"]);continue
            refs[r["transaction"]].append(r)
    for k,rs in refs.items():
        if sum(r["cents"] for r in rs)>sales[k]["cents"]:held.add(k)
    sector={s:0 for s in SECTORS}
    gross=refunds=0
    transactions=[]
    for k,r in sorted(sales.items()):
        if k in held:continue
        amt=r["cents"];rf=sum(x["cents"] for x in refs[k]);net=amt-rf
        pieces=split(net,r["weights"])
        for s,v in pieces.items():sector[s]+=v
        gross+=amt;refunds+=rf
        transactions.append(dict(ref=k,gross=amt,refund=rf,net=net,sectors=pieces))
    net=gross-refunds
    collected=net*rate//BP
    allocation=split(collected,sector)
    assert net==sum(sector.values()) and collected==sum(allocation.values()) and 0<=collected<=net
    return dict(raw_gross=raw_gross,admitted_gross=gross,refunds=refunds,net=net,
                modeled_contribution=collected,sector_net=sector,sector_contribution=allocation,
                duplicates=duplicate,invalid=invalid,excluded=excluded,conflicts=sorted(conflicts),
                held_transactions=sorted(held),orphan_refunds=sorted(orphans),transactions=transactions)

def main():
    raw=(ROOT/"usd-030-results.json").read_bytes()
    assert sha256(raw).hexdigest()==PIN
    prior=json.loads(raw)
    assert prior["synthetic"] and prior["annual_full"]==2_070_000_000
    A=sale("A",10000,{SECTORS[0]:5000,SECTORS[1]:3000,SECTORS[2]:2000})
    B=sale("B",10000)
    R=refund("R","A",2000)
    examples={
        "shared_sale":ledger([A,R],300),
        "duplicates":ledger([A,A,R,R],300),
        "independent_sale":ledger([A,B,R],300),
        "conflicting_sale":ledger([A,sale("A",12000),R,B],300),
        "conflicting_refund":ledger([A,R,refund("R","A",3000),B],300),
        "unsettled":ledger([A,refund("P","A",2000,settled=False)],300),
        "internal_transfer":ledger([A,sale("I",8000,external=False)],300),
        "over_refund":ledger([A,refund("R","A",10001)],300),
        "full_refund":ledger([A,refund("R","A",10000)],300),
        "orphan_refund":ledger([A,refund("O","missing",2000)],300),
        "zero_rate":ledger([A,R],0),
        "one_cent":ledger([sale("C",1,{SECTORS[0]:5000,SECTORS[1]:5000})],10000)}
    e=examples
    # Annual fixture uses predecessor sector totals; data/content is split into two sales.
    amounts=prior["sector_annual_revenue"]
    annual=[sale("Y"+str(i),amounts[s],{s:BP}) for i,s in enumerate(SECTORS[:3])]
    half=amounts[SECTORS[3]]//2
    annual += [sale("Y3",half,{SECTORS[3]:BP}),sale("Y4",half,{SECTORS[3]:BP})]
    annual += [annual[-1]]*3+[refund("YR","Y0",50_000_000_00)]
    pilot=ledger(annual,300)
    minrate=lambda need:(need*BP+pilot["net"]-1)//pilot["net"]
    # 2,048 subsets of 11 synthetic record slots, each at 4 rates;
    # independent presence logic checks clean subset amounts and per-cent floor.
    slots=[A,A,B,B,R,R,sale("I",4000,external=False),sale("P",3000,settled=False),
           refund("O","missing",100),sale("C",1),refund("Q","B",13)]
    census=0
    for bits in product((0,1),repeat=len(slots)):
        selected=[v for v,b in zip(slots,bits) if b]
        a=bool(bits[0] or bits[1]);b=bool(bits[2] or bits[3])
        expected=10000*a+10000*b+bits[9]-2000*(a and bool(bits[4] or bits[5]))-13*(b and bool(bits[10]))
        for rate in (0,138,300,10000):
            q=ledger(selected,rate)
            assert q["net"]==expected and q["modeled_contribution"]==expected*rate//BP
            assert q==ledger(reversed(selected),rate)
            census+=1
    order_cases=0
    order_fixture=[A,B,R,A,refund("Q","B",13),sale("I",40,external=False)]
    canonical=ledger(order_fixture,300)
    for seq in permutations(order_fixture):
        assert ledger(seq,300)==canonical
        order_cases+=1
    checks={
      "predecessor":True,"shared_net":e["shared_sale"]["net"]==8000,
      "shared_contribution":e["shared_sale"]["modeled_contribution"]==240,
      "exact_duplicate_idempotent":e["duplicates"]["net"]==8000 and e["duplicates"]["duplicates"]==2,
      "independent_equal_sale":e["independent_sale"]["net"]==18000,
      "sale_conflict_isolated":e["conflicting_sale"]["net"]==10000 and e["conflicting_sale"]["held_transactions"]==["A"],
      "refund_conflict_isolated":e["conflicting_refund"]["net"]==10000,
      "unsettled_excluded":e["unsettled"]["net"]==10000,
      "internal_excluded":e["internal_transfer"]["net"]==10000,
      "over_refund_held":e["over_refund"]["held_transactions"]==["A"] and e["over_refund"]["net"]==0,
      "full_refund_zero":e["full_refund"]["net"]==0,
      "orphan_refund_reported":e["orphan_refund"]["orphan_refunds"]==["O"],
      "zero_rate":e["zero_rate"]["modeled_contribution"]==0,
      "cent_exact":sum(e["one_cent"]["sector_contribution"].values())==1,
      "malformed_excluded":ledger([A,dict(A,weights={SECTORS[0]:9999})],300)["invalid"]==1,
      "annual_raw":pilot["raw_gross"]==115_000_000_000,
      "annual_unique":pilot["admitted_gross"]==100_000_000_000,
      "annual_net":pilot["net"]==95_000_000_000,
      "annual_contribution":pilot["modeled_contribution"]==2_850_000_000,
      "floor_rate":minrate(prior["annual_mandatory"])==146,
      "full_rate":minrate(prior["annual_full"])==218,
      "subset_oracle_complete":census==8192,"order_census_complete":order_cases==720}
    assert all(checks.values()),checks
    report=dict(schema="USD-031",synthetic=True,currency="USD cents",prior_sha256=PIN,
                examples=examples,pilot=pilot,annual_mandatory=prior["annual_mandatory"],
                annual_full=prior["annual_full"],minimum_floor_rate_bps=minrate(prior["annual_mandatory"]),
                minimum_full_rate_bps=minrate(prior["annual_full"]),checks=checks,
                named_passed=sum(checks.values()),subset_rate_cases=census,permutation_cases=order_cases,
                real_payments=0,external_finality="HOLD",
                limitations="Reviewed fixture IDs assumed stable and truthful; distinct aliases cannot be resolved without independent reconciliation. Internal exclusions and revenue scope are modeled policy, not accounting or tax law. Refunds within a closed modeled reporting period only. No data tracking or transfers.")
    (ROOT/"usd-031-results.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print({k:report[k] for k in ("named_passed","subset_rate_cases","permutation_cases","minimum_floor_rate_bps","minimum_full_rate_bps")})
if __name__=="__main__":main()
