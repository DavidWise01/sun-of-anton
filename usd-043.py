"""USD-043: read-only reconciliation of entirely synthetic accounting snapshots."""
import hashlib
import json
from pathlib import Path
import sqlite3
import tempfile

ORIGIN = 100_000
N = 100
MONTHLY_REVENUE = 3_000_000
AMOUNTS = {"foundation": 10000, "age": 2500, "work": 3000,
           "experience": 2000, "silicon": 1000, "dividend": 5850}
PREDECESSOR = "4dd17c04907d86381fc010752a73ce2aeeb22dff"

def digest(value):
    return hashlib.sha256(json.dumps(value, separators=(",", ":"),
        ensure_ascii=True, sort_keys=True).encode()).hexdigest()

def reference(month):
    """Frozen schedule oracle; not derived from the observed database."""
    ledger = sorted((f"C-{i:04d}", f"2027-{m:02d}", kind, cents)
        for m in range(1, month+1) for i in range(N)
        for kind, cents in AMOUNTS.items())
    revenue = [(f"2027-{m:02d}", MONTHLY_REVENUE) for m in range(1,month+1)]
    return {"ledger":ledger, "revenue":revenue,
        "balance":ORIGIN+month*(MONTHLY_REVENUE-N*sum(AMOUNTS.values()))}

def fixture(path, month, variant):
    """Create separate synthetic observations; the verifier never writes them."""
    ref = reference(month)
    ledger, revenue, balance = list(ref["ledger"]), list(ref["revenue"]), ref["balance"]
    if variant == "missing_allocation":
        ledger.pop()
    elif variant == "incorrect_allocation":
        row=ledger[-1]
        ledger[-1]=(*row[:3], row[3]+1)
        balance-=1
    elif variant == "incorrect_balance":
        balance+=1
    elif variant == "incorrect_revenue":
        row=revenue[-1]
        revenue[-1]=(row[0],row[1]+1)
        balance+=1
    with sqlite3.connect(path) as db:
        db.executescript("""
          CREATE TABLE ledger(uuid TEXT, epoch TEXT, kind TEXT, cents INTEGER,
                              PRIMARY KEY(uuid,epoch,kind));
          CREATE TABLE revenue(epoch TEXT PRIMARY KEY, cents INTEGER);
          CREATE TABLE treasury(balance INTEGER);
        """)
        db.executemany("INSERT INTO ledger VALUES(?,?,?,?)", ledger)
        db.executemany("INSERT INTO revenue VALUES(?,?)", revenue)
        db.execute("INSERT INTO treasury VALUES(?)",(balance,))

def verify(path, ref):
    """Read-only accounting comparison against a supplied reference."""
    before=hashlib.sha256(path.read_bytes()).hexdigest()
    db=sqlite3.connect(path.resolve().as_uri()+"?mode=ro", uri=True)
    try:
        db.execute("PRAGMA query_only=ON")
        db.execute("BEGIN")
        ledger=db.execute("SELECT uuid,epoch,kind,cents FROM ledger ORDER BY uuid,epoch,kind").fetchall()
        revenue=db.execute("SELECT epoch,cents FROM revenue ORDER BY epoch").fetchall()
        balances=db.execute("SELECT balance FROM treasury").fetchall()
        db.rollback()
    finally:
        db.close()
    unchanged=before==hashlib.sha256(path.read_bytes()).hexdigest()
    checks={"reference_present":ref is not None,
        "file_unchanged":unchanged,
        "single_nonnegative_balance":len(balances)==1 and isinstance(balances[0][0],int) and balances[0][0]>=0,
        "integer_nonnegative_amounts":all(type(r[-1]) is int and r[-1]>=0 for r in ledger+revenue)}
    balance=balances[0][0] if checks["single_nonnegative_balance"] else None
    checks["conservation"]=balance is not None and checks["integer_nonnegative_amounts"] and ORIGIN+sum(x[-1] for x in revenue)==balance+sum(x[-1] for x in ledger)
    checks["ledger_matches"]=ref is not None and ledger==ref["ledger"]
    checks["revenue_matches"]=ref is not None and revenue==ref["revenue"]
    checks["balance_matches"]=ref is not None and balance==ref["balance"]
    snapshot={"ledger":ledger,"revenue":revenue,"balance":balance}
    return {"status":"PASS" if all(checks.values()) else "HOLD",
        "checks":checks,"records":len(ledger),"balance_cents":balance,
        "snapshot_sha256":digest(snapshot),"expected_sha256":digest(ref) if ref else None}

def main():
    variants=("matching","missing_allocation","incorrect_allocation",
              "incorrect_balance","incorrect_revenue","missing_reference")
    results=[]
    with tempfile.TemporaryDirectory(prefix="usd043-") as folder:
        for month in range(1,13):
            for variant in variants:
                path=Path(folder)/f"{month}-{variant}.db"
                fixture(path, month, variant)
                ref=None if variant=="missing_reference" else reference(month)
                obs=verify(path,ref)
                expected="PASS" if variant=="matching" else "HOLD"
                assert obs["status"]==expected,(month,variant,obs)
                assert obs["checks"]["file_unchanged"]
                if expected=="PASS":
                    assert obs["snapshot_sha256"]==obs["expected_sha256"]
                results.append({"month":month,"fixture":variant,"expected":expected,
                                **obs})
    final=reference(12)
    report={"schema":"USD-043","synthetic":True,"predecessor_blob":PREDECESSOR,
            "cases":len(results),"expected_matches":sum(x["status"]=="PASS" for x in results),
            "expected_holds":sum(x["status"]=="HOLD" for x in results),
            "correct_classifications":len(results),
            "unchanged_file_checks":sum(x["checks"]["file_unchanged"] for x in results),
            "matching_records_observed":sum(x["records"] for x in results if x["status"]=="PASS"),
            "final_ledger_records":len(final["ledger"]),
            "origin_cents":ORIGIN,"annual_revenue_cents":sum(x[-1] for x in final["revenue"]),
            "annual_allocations_cents":sum(x[-1] for x in final["ledger"]),
            "closing_balance_cents":final["balance"],"real_payments":0,"external_finality":"HOLD",
            "limitations":"Synthetic reference and observations are generated locally; no independent custody, authentication, real settlement, or external historical anchoring.",
            "records":results}
    print(json.dumps(report,indent=2,sort_keys=True))

if __name__=="__main__":
    main()
