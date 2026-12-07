import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_engine import execute_matrix
for seed,expected in [(2,1),(0,0),(-2,-1)]:
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":3}}]
    r=execute_matrix(seed,orders,n=3,coordinate=[1]*48)
    assert r["result"]==seed*3
    assert r["matrix"]["element"]==expected
    assert len(bytes.fromhex(r["matrix"]["snapshot"]))==109
    assert r["matrix"]["owner"]==1 and r["matrix"]["executor"]==2
    assert r["matrix_head"]==execute_matrix(seed,orders,n=3,coordinate=[1]*48)["matrix_head"]
print("PASS: actual Rust matrix readback, all three elements, deterministic receipt binding")

import hashlib
import tempfile
from soa_engine import inherit_matrix, persist_successor
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
first=execute_matrix(-2,orders,n=3,coordinate=[0]*48)
prior=bytes.fromhex(first["matrix"]["snapshot"])
digest=first["matrix"]["sha256"]
with tempfile.TemporaryDirectory() as d:
    a=Path(d)/"first.bin"
    b=Path(d)/"second.bin"
    persist_successor(a,prior)
    second=inherit_matrix(2,orders,3,[2]*48,a.read_bytes(),digest)
    successor=bytes.fromhex(second["matrix"]["snapshot"])
    assert len(successor)==206 and successor[12:109]==prior[12:]
    persist_successor(b,successor)
    third=inherit_matrix(0,orders,3,[1]*48,b.read_bytes(),second["matrix"]["sha256"])
    assert third["matrix"]["count"]==3
    assert a.read_bytes()==prior and b.read_bytes()==successor
    for coord,sha in [([0]*48,digest),([1]*48,"00"*32)]:
        try: inherit_matrix(0,orders,3,coord,prior,sha)
        except ValueError: pass
        else: raise AssertionError("invalid succession")
    try: persist_successor(a,successor)
    except FileExistsError: pass
    else: raise AssertionError("historical overwrite")
    assert a.read_bytes()==prior
print("PASS: persistent snapshot succession, historical retention, stale commitment and duplicate rejection")
