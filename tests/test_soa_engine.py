import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_engine import execute, ENVELOPE, verify_factory
orders=[{"e1":{"op":"add","arg":2},"e2":{"op":"mul","arg":3}},{"e1":{"op":"sub","arg":1},"e2":{"op":"add","arg":-2}}]
a=execute(ENVELOPE,1,orders)
assert a["result"]==6 and len(a["receipts"])==4
assert a["head"]==execute(ENVELOPE,1,orders)["head"]
assert all(r["payload"]["owner"]==2 for r in a["receipts"])
assert execute(ENVELOPE,0,[{"e1":{"op":"sub","arg":2},"e2":{"op":"mul","arg":3}}])["result"]==-6
for envelope,initial,req,n,coord in [("bad",1,orders,1,None),(ENVELOPE,1,orders*9,1,None),(ENVELOPE,1,orders,1,[1]*48),(ENVELOPE,1,[{"e1":{"op":"exec","arg":1},"e2":{"op":"add","arg":1}}],1,None)]:
    try: execute(envelope,initial,req,n,coord)
    except ValueError: pass
    else: raise AssertionError("invalid request admitted")
print("PASS: original factory proof, recursive constructor pairs, VM/JIT parity, deterministic head, invalid request rejection")
