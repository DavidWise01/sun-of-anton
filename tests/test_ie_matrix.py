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
