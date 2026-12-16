"""USD-044: observation-only temporal accounting on synthetic schedules."""
from dataclasses import dataclass, asdict, replace
import json
import hashlib

ORIGIN = 100_000
REVENUE = 3_000_000
ALLOCATIONS = 2_435_000
PREDECESSOR_BLOB = "e6fe384dad11fad1b12f360a0d8d2cc1ee223d8d"

@dataclass(frozen=True)
class Epoch:
    month: str
    opening_cents: int
    revenue_cents: int
    allocations_cents: int
    closing_cents: int

def canonical(records):
    return json.dumps([asdict(x) for x in records], sort_keys=True, separators=(",",":"))

def digest(records):
    return hashlib.sha256(canonical(records).encode()).hexdigest()

def schedule(n):
    return tuple(Epoch(f"2027-{i+1:02}", ORIGIN+i*(REVENUE-ALLOCATIONS),
        REVENUE, ALLOCATIONS, ORIGIN+(i+1)*(REVENUE-ALLOCATIONS))
        for i in range(n))

def verify(records, reference):
    """Pure observer; records are immutable tuples of synthetic epochs."""
    before=digest(records)
    months=[x.month for x in records]
    checks={
        "reference_present":reference is not None,
        "nonempty":bool(records),
        "unique_months":len(set(months))==len(months),
        "exact_epoch_sequence":reference is not None and months==[r.month for r in reference],
        "origin":bool(records) and records[0].opening_cents==ORIGIN,
        "integer_nonnegative_amounts":all(type(v) is int and v>=0 for x in records
            for v in (x.opening_cents,x.revenue_cents,x.allocations_cents,x.closing_cents)),
        "local_conservation":all(x.opening_cents+x.revenue_cents-x.allocations_cents==x.closing_cents for x in records),
        "temporal_continuity":all(a.closing_cents==b.opening_cents for a,b in zip(records,records[1:])),
        "cumulative_conservation":bool(records) and ORIGIN+sum(x.revenue_cents-x.allocations_cents for x in records)==records[-1].closing_cents,
        "reference_match":reference is not None and records==reference,
    }
    checks["observation_unchanged"]=before==digest(records)
    return {"status":"PASS" if all(checks.values()) else "HOLD","checks":checks,
            "observed_epochs":len(records),"snapshot_sha256":before}

def fixtures(ref):
    final=ref[-1]
    yield "matching",ref,ref
    yield "missing_epoch",ref[:-1],ref
    yield "repeated_epoch",ref+(final,),ref
    yield "wrong_opening",ref[:-1]+(replace(final, opening_cents=final.opening_cents+1,
        closing_cents=final.closing_cents+1),),ref
    yield "wrong_closing",ref[:-1]+(replace(final,closing_cents=final.closing_cents+1),),ref
    # A locally balanced revenue discrepancy still does not match the reference.
    yield "incorrect_revenue",ref[:-1]+(replace(final,revenue_cents=final.revenue_cents+1,
        closing_cents=final.closing_cents+1),),ref
    yield "missing_reference",ref,None

def main():
    results=[]
    for n in range(1,13):
        ref=schedule(n)
        for name,records,reference in fixtures(ref):
            expected="PASS" if name=="matching" else "HOLD"
            obs=verify(records,reference)
            assert obs["status"]==expected,(n,name,obs)
            assert obs["checks"]["observation_unchanged"]
            results.append({"prefix":n,"configuration":name,"expected":expected,**obs})
    full=schedule(12)
    assert full[-1].closing_cents==6_880_000
    assert sum(x.revenue_cents for x in full)==36_000_000
    assert sum(x.allocations_cents for x in full)==29_220_000
    report={"schema":"USD-044","synthetic":True,"predecessor_blob":PREDECESSOR_BLOB,
        "qualification_cases":len(results),"correct_classifications":len(results),
        "matching_prefixes":sum(r["status"]=="PASS" for r in results),
        "expected_holds":sum(r["status"]=="HOLD" for r in results),
        "unchanged_observations":sum(r["checks"]["observation_unchanged"] for r in results),
        "matching_epoch_observations":sum(r["observed_epochs"] for r in results if r["status"]=="PASS"),
        "annual_revenue_cents":sum(x.revenue_cents for x in full),
        "annual_allocation_cents":sum(x.allocations_cents for x in full),
        "origin_cents":ORIGIN,"closing_cents":full[-1].closing_cents,
        "monthly_epochs":[asdict(x) for x in full],"results":results,
        "real_payments":0,"external_finality":"HOLD",
        "limitations":"Fixed synthetic schedule, in-memory immutable records, locally generated reference. No external settlement, financial custody, or independent historical anchoring."}
    print(json.dumps(report,indent=2,sort_keys=True))

if __name__=="__main__":
    main()
