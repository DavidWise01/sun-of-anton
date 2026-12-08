import sys,hashlib,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirrored import EMPTY,RADICES
def deny(fn):
    try: fn()
    except ValueError: return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for name in ("source","primary","witness-a","witness-b","highwater"): (p/name).mkdir()
    # No signing operations are used in this geometry-only test.
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    prior=EMPTY;digest=hashlib.sha256(prior).hexdigest()
    for value,c in [(-1,[0]*18),(1,[r-1 for r in RADICES]),(0,[0,1]+[0]*16)]:
        out=t.execute_mirrored(value,orders,c,prior,digest)
        m=out["mirrored"]
        assert m["element"]==value and m["prior_sha256"]==digest
        prior=bytes.fromhex(m["snapshot"]);digest=m["sha256"]
        assert hashlib.sha256(prior).hexdigest()==digest
        deny(lambda:t.execute_mirrored(value,orders,c,prior,digest))
    assert len(prior)==37
    deny(lambda:t.execute_mirrored(1,orders,[0]*18,prior,"0"*64))
    deny(lambda:t.execute_mirrored(1,orders,list(RADICES),prior,digest))
print("PASS: mirrored Tensor native execution, three ternary states, retained snapshot succession, duplicate and malformed coordinate rejection")
