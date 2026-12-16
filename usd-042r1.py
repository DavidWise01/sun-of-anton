"""Synthetic local SQLite recovery qualification. No external transfers."""
import argparse
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time

STAGES = ("debit", "record", "commit")
MODES = ("DELETE", "WAL")
ORIGIN = 100_000
AMOUNT = 1_000
KEY = ("C-0001", "2027-01", "foundation")
EXIT_CODE = 91

def connect(path):
    db = sqlite3.connect(path, timeout=3)
    db.execute("PRAGMA synchronous=FULL")
    return db

def initialize(path, mode):
    with connect(path) as db:
        assert db.execute("PRAGMA journal_mode=" + mode).fetchone()[0].upper() == mode
        db.executescript("""
          CREATE TABLE treasury(id INTEGER PRIMARY KEY CHECK(id=1),
             cents INTEGER NOT NULL CHECK(cents>=0));
          INSERT INTO treasury VALUES(1,100000);
          CREATE TABLE ledger(uuid TEXT, epoch TEXT, kind TEXT,
             cents INTEGER NOT NULL CHECK(cents>0),
             PRIMARY KEY(uuid,epoch,kind));
        """)

def child(path, stage):
    db = connect(path)
    db.execute("BEGIN IMMEDIATE")
    db.execute("UPDATE treasury SET cents=cents-? WHERE id=1", (AMOUNT,))
    if stage == "debit":
        os._exit(EXIT_CODE)
    db.execute("INSERT INTO ledger VALUES(?,?,?,?)", (*KEY, AMOUNT))
    if stage == "record":
        os._exit(EXIT_CODE)
    db.commit()
    os._exit(EXIT_CODE)

def snapshot(path):
    with connect(path) as db:
        assert db.execute("PRAGMA integrity_check").fetchone()[0] == "ok"
        balance = db.execute("SELECT cents FROM treasury WHERE id=1").fetchone()[0]
        rows = db.execute("SELECT * FROM ledger ORDER BY uuid,epoch,kind").fetchall()
    assert balance + sum(row[-1] for row in rows) == ORIGIN
    return balance, rows

def trial(mode, stage, index):
    with tempfile.TemporaryDirectory(prefix="usd042r1-") as folder:
        path = str(Path(folder)/"ledger.sqlite")
        initialize(path, mode)
        result = subprocess.run([sys.executable, str(Path(__file__).resolve()),
                                 "--child", path, stage], timeout=5,
                                capture_output=True, text=True)
        assert result.returncode == EXIT_CODE, result.stderr
        balance, rows = snapshot(path)
        expected = [( *KEY, AMOUNT)] if stage == "commit" else []
        assert rows == expected
        assert balance == ORIGIN - len(expected)*AMOUNT
        # On reopen, a repeat of the same synthetic allocation is idempotent.
        with connect(path) as db:
            db.execute("BEGIN IMMEDIATE")
            cur = db.execute("INSERT OR IGNORE INTO ledger VALUES(?,?,?,?)", (*KEY, AMOUNT))
            if cur.rowcount:
                db.execute("UPDATE treasury SET cents=cents-? WHERE id=1", (AMOUNT,))
        final_balance, final_rows = snapshot(path)
        assert final_balance == ORIGIN-AMOUNT and final_rows == [(*KEY, AMOUNT)]
        return {"journal":mode, "stage":stage, "trial":index,
                "recovered_balance_cents":balance, "recovered_records":len(rows),
                "retry_balance_cents":final_balance, "retry_records":len(final_rows),
                "outcome":"PASS"}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--child", nargs=2)
    parser.add_argument("--trials", type=int, default=10)
    args = parser.parse_args()
    if args.child:
        child(*args.child)
        return
    assert 1 <= args.trials <= 100
    start = time.monotonic()
    rows = [trial(mode, stage, i+1) for mode in MODES
            for stage in STAGES for i in range(args.trials)]
    print(json.dumps({"schema":"USD-042R1", "synthetic":True,
        "predecessor_blob":"46080081c38f9c775747c8e1bb4b52304e1c257c",
        "cases":len(rows), "passed":len(rows),
        "uncommitted_rolled_back":sum(r["stage"]!="commit" for r in rows),
        "committed_retained":sum(r["stage"]=="commit" for r in rows),
        "idempotent_retry_checks":len(rows), "integrity_checks":2*len(rows),
        "elapsed_seconds":round(time.monotonic()-start,3),
        "sqlite_version":sqlite3.sqlite_version,
        "real_payments":0, "external_finality":"HOLD",
        "limitations":"Local process exit only; no physical power loss, independent storage recovery, or payment rails.", "records":rows}, indent=2))
if __name__ == "__main__":
    main()
