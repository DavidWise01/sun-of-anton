"""Synthetic creator-commons settlement. No personal data, live tracking, wallets or payments."""
from collections import defaultdict
from copy import deepcopy
from hashlib import sha256
from itertools import permutations, product
from pathlib import Path
import json

PIN = "94c04467650e2ec14f2e258f887fab2e7de6d32210cc0834af02b8e8009f7df4"
BASE = Path(__file__).resolve().parent
BPS = 10_000

def allocate(total, weights):
    """Integer cents, largest remainder, deterministic key tie-break."""
    if type(total) is not int or total < 0 or any(type(w) is not int or w <= 0 for w in weights.values()):
        raise ValueError("invalid allocation")
    if not weights:
        return {}
    denom = sum(weights.values())
    out = {k:total*w//denom for k,w in weights.items()}
    for k in sorted(weights,key=lambda k:(-(total*weights[k]%denom),k))[:total-sum(out.values())]:
        out[k] += 1
    return out

def fixture():
    # Synthetic approved source statement; source references are aggregate, not viewers.
    events = [
        dict(id="event-001",source="recommendations",work="work-A",units=500,day=10,evidence="ref-001"),
        dict(id="event-002",source="search",work="work-B",units=300,day=12,evidence="ref-002"),
        dict(id="event-003",source="licensed-media",work="work-C",units=200,day=13,evidence="ref-003"),
    ]
    caps = {"recommendations":500,"search":300,"licensed-media":200}
    owners = {"work-A":{"creator-A":BPS},"work-B":{"creator-B":BPS},"work-C":{"creator-C":BPS}}
    licenses = [
        dict(work=work,creator=creator,start=1,end=None,revoked=None)
        for work, shares in owners.items() for creator in shares
    ]
    return events,caps,owners,licenses,deepcopy(events)

def settle(pool,events,caps,owners,licenses,receipts,disputes=()):
    # "Approved" means explicitly assumed by this local synthetic fixture.
    # No claim of real source authentication or legal ownership is made.
    if type(pool) is not int or pool < 0:
        raise ValueError("invalid pool")
    if any(type(v) is not int or v<0 for v in caps.values()):
        raise ValueError("invalid cap")
    canonical = {}
    totals = defaultdict(int)
    for e in events:
        if e["id"] in canonical or e["source"] not in caps or type(e["units"]) is not int or e["units"]<=0 or type(e["day"]) is not int or not 1<=e["day"]<=31:
            raise ValueError("invalid/duplicate approved event")
        if e["work"] not in owners:
            raise ValueError("missing frozen entitlement record")
        canonical[e["id"]] = e
        totals[e["source"]] += e["units"]
    if any(totals[k]>caps[k] for k in totals):
        raise ValueError("source cap exceeded")
    if len({(e["source"],e["evidence"]) for e in events}) != len(events):
        raise ValueError("duplicate aggregate evidence reference")
    for shares in owners.values():
        if any(type(v) is not int or v<=0 for v in shares.values()) or sum(shares.values())!=BPS:
            raise ValueError("ownership shares must total 10000 bps")
    lic = {}
    for l in licenses:
        key=(l["work"],l["creator"])
        if key in lic:
            raise ValueError("ambiguous license")
        for keydate in ("start","end","revoked"):
            d=l[keydate]
            if d is not None and (type(d) is not int or d<1):
                raise ValueError("invalid license date")
        if l["start"] is None or (l["end"] is not None and l["end"]<l["start"]):
            raise ValueError("invalid license interval")
        lic[key]=l
    dispute = set(disputes)
    if not dispute <= set(canonical):
        raise ValueError("unknown dispute")
    accepted = set()
    rejected = duplicates = 0
    for receipt in receipts:
        if not isinstance(receipt,dict) or receipt.get("id") not in canonical or receipt != canonical[receipt["id"]]:
            rejected+=1
            continue
        eid=receipt["id"]
        if eid in accepted:
            duplicates+=1
        accepted.add(eid)
    # Freeze denominators over the approved source statement, independent of claim arrival.
    event_budget=allocate(pool,{k:e["units"] for k,e in canonical.items()})
    payable=defaultdict(int); held=[]; rows=[]
    for eid in sorted(canonical):
        e=canonical[eid]
        for creator,cents in sorted(allocate(event_budget[eid],owners[e["work"]]).items()):
            l=lic.get((e["work"],creator))
            valid=bool(l and l["start"]<=e["day"] and (l["end"] is None or e["day"]<=l["end"]) and (l["revoked"] is None or e["day"]<l["revoked"]))
            reason=("DISPUTE" if eid in dispute else "MISSING_RECEIPT" if eid not in accepted else "NO_ACTIVE_LICENSE" if not valid else None)
            row=dict(event=eid,creator=creator,cents=cents,state=reason or "PROPOSED")
            rows.append(row)
            if reason: held.append(row)
            else: payable[creator]+=cents
    hold_total=sum(x["cents"] for x in held)+(pool if not canonical else 0)
    assert sum(payable.values())+hold_total==pool
    return dict(pool=pool,proposed=dict(sorted(payable.items())),hold_total=hold_total,
                held=held,rows=rows,accepted_events=len(accepted),duplicates=duplicates,
                rejected_receipts=rejected,real_payments=0,external_finality="HOLD")

def main():
    prior=(BASE/"usd-024-results.json").read_bytes()
    assert sha256(prior).hexdigest()==PIN
    upstream=json.loads(prior)
    assert upstream["synthetic"] and upstream["baseline"]["foundation_full"] and upstream["real_payments"]==0
    pool=upstream["baseline"]["creators_pool"]
    e,c,o,l,r=fixture()
    baseline=settle(pool,e,c,o,l,r)
    missing=settle(pool,e,c,o,l,r[:2])
    dispute=settle(pool,e,c,o,l,r,["event-001"])
    late=deepcopy(l);late[0]["revoked"]=11
    early=deepcopy(l);early[0]["revoked"]=10
    expired=deepcopy(l);expired[1]["end"]=11
    revoked_after=settle(pool,e,c,o,late,r)
    revoked_before=settle(pool,e,c,o,early,r)
    expiry=settle(pool,e,c,o,expired,r)
    dup=settle(pool,e,c,o,l,r+r)
    bad=deepcopy(r[0]);bad["units"]=501
    rejected=settle(pool,e,c,o,l,r+[bad])
    unknown=deepcopy(r[0]);unknown["id"]="unapproved"
    unk=settle(pool,e,c,o,l,r+[unknown])
    shared_o=deepcopy(o);shared_o["work-A"]={"creator-A":6000,"creator-D":4000}
    shared_l=deepcopy(l)+[dict(work="work-A",creator="creator-D",start=1,end=None,revoked=None)]
    shared=settle(pool,e,c,shared_o,shared_l,r)
    shared_missing=settle(pool,e,c,shared_o,l,r)
    empty=settle(pool,[],{}, {},[],[])
    zero=settle(0,e,c,o,l,r)
    def raises(fn):
        try: fn()
        except ValueError:return True
        return False
    checks={
        "upstream_floor_and_pool_pinned":pool==1700000,
        "baseline_exact":baseline["proposed"]=={"creator-A":850000,"creator-B":510000,"creator-C":340000},
        "baseline_no_hold":baseline["hold_total"]==0,
        "missing_receipt_hold":missing["hold_total"]==340000,
        "missing_receipt_other_shares_unchanged":missing["proposed"]=={"creator-A":850000,"creator-B":510000},
        "dispute_hold":dispute["hold_total"]==850000,
        "dispute_no_redistribution":dispute["proposed"]=={"creator-B":510000,"creator-C":340000},
        "prospective_revocation":revoked_after==baseline,
        "effective_revocation":revoked_before["hold_total"]==850000,
        "license_expiry":expiry["hold_total"]==510000,
        "duplicate_receipts_idempotent":dup["proposed"]==baseline["proposed"] and dup["duplicates"]==3,
        "invalid_amount_rejected":rejected["rejected_receipts"]==1 and rejected["proposed"]==baseline["proposed"],
        "unapproved_event_rejected":unk["rejected_receipts"]==1 and unk["proposed"]==baseline["proposed"],
        "joint_creators":shared["proposed"]=={"creator-A":510000,"creator-B":510000,"creator-C":340000,"creator-D":340000},
        "joint_missing_license_hold":shared_missing["hold_total"]==340000 and shared_missing["proposed"]["creator-A"]==510000,
        "empty_source_holds_pool":empty["hold_total"]==pool,
        "zero_pool":sum(zero["proposed"].values())+zero["hold_total"]==0,
        "source_cap_rejection":raises(lambda:settle(pool,e,c|{"search":299},o,l,r)),
        "duplicate_approved_event_rejection":raises(lambda:settle(pool,e+[e[0]],c,o,l,r)),
        "bad_shares_rejection":raises(lambda:settle(pool,e,c,o|{"work-A":{"creator-A":9999}},l,r)),
        "ambiguous_license_rejection":raises(lambda:settle(pool,e,c,o,l+[l[0]],r)),
        "unknown_dispute_rejection":raises(lambda:settle(pool,e,c,o,l,r,["unknown"])),
        "cent_conservation":allocate(2,{"A":1,"B":1,"C":1})=={"A":1,"B":1,"C":0},
        "order_invariance":all(settle(pool,list(p),c,o,l,list(q))==baseline for p in permutations(e) for q in permutations(r)),
        "no_financial_execution":baseline["real_payments"]==0 and baseline["external_finality"]=="HOLD"
    }
    # Enumerate receipt availability, dispute subsets, license revocation subsets,
    # uneven cent allocations, and duplicate input cases. No network or real IDs.
    n=0
    for amount,rm,dm,lm,duplicate in product((0,1,2,7,101,pool),range(8),range(8),range(8),(False,True)):
        rs=[r[i] for i in range(3) if rm>>i&1]
        if duplicate:rs+=rs
        ds=[e[i]["id"] for i in range(3) if dm>>i&1]
        ls=deepcopy(l)
        for i in range(3):
            if lm>>i&1:ls[i]["revoked"]=e[i]["day"]
        result=settle(amount,e,c,o,ls,rs,ds)
        normal=settle(amount,e,c,o,l,r)
        assert sum(result["proposed"].values())+result["hold_total"]==amount
        assert all(v<=normal["proposed"][k] for k,v in result["proposed"].items())
        assert result["hold_total"]>=0
        n+=1
    checks["exhaustive_synthetic_combinations"]=n==6144
    assert all(checks.values()),checks
    result=dict(schema="ANTON/USD-025/1",synthetic=True,currency="USD cents",
        upstream_sha256=PIN,carbon_uuid_monthly=upstream["baseline"]["carbon_per_uuid"],
        silicon_uuid_monthly=upstream["baseline"]["silicon_per_uuid"],pool=pool,
        baseline=baseline,missing_receipt=missing,dispute=dispute,
        revoked_after=revoked_after,revoked_before=revoked_before,expired=expiry,
        coauthorship=shared,coauthor_missing_license=shared_missing,duplicates=dup,
        checks=checks,named_passed=sum(checks.values()),boundary_cases=n,
        real_payments=0,external_finality="HOLD",
        limits=["Synthetic source statements, ownership, and consent facts are assumed, not authenticated.",
                "No tracking of viewers or personal data. No legal licensing adjudication.",
                "Holds are accounting proposals, not escrow or transfers. Resolution protocol remains unimplemented.",
                "Independent Bitcoin backing, cash funding, and payment authorization remain unverified."])
    raw=(json.dumps(result,indent=2,sort_keys=True)+"\n").encode()
    (BASE/"usd-025-results.json").write_bytes(raw)
    assert sha256((BASE/"usd-024-results.json").read_bytes()).hexdigest()==PIN
    print(f"PASS {sum(checks.values())}/{len(checks)} named checks; {n} boundary cases")
    print(sha256(raw).hexdigest())

if __name__=="__main__":main()
