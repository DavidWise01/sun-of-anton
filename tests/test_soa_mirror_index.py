import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirror_index import qualify,verify,decode,digest,GENESIS
from soa_mirror_journal import inspect
from soa_mirrored import RADICES
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for name in ("source","primary","witness-a","witness-b","highwater","mirrored"): (p/name).mkdir()
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    m=p/"mirrored"
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    h1=t.retain_mirrored(GENESIS,-1,orders,[0]*18)
    idx1,d1=qualify(m,h1)
    first=(m/"0001.mirror").read_bytes()
    h2,idx2,d2=t.retain_mirrored_indexed(h1,idx1,d1,1,orders,[r-1 for r in RADICES])
    assert len(idx2)==74 and qualify(m,h2)==(idx2,d2)
    assert verify(m,h2,idx2,d2)[1]==inspect(m,h2)[1]
    for i in range(len(idx2)):
        for bit in range(8):
            b=bytearray(idx2);b[i]^=1<<bit
            deny(lambda:decode(bytes(b),d2,h2))
        deny(lambda:decode(idx2[:i],d2,h2))
    deny(lambda:verify(m,h1,idx1,d1))
    (m/"0001.mirror").write_bytes(first+b" ")
    deny(lambda:verify(m,h2,idx2,d2))
    (m/"0001.mirror").write_bytes(first)
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    h3,idx3,d3=t.retain_mirrored_indexed(h2,idx2,d2,0,orders,[0,1]+[0]*16)
    assert qualify(m,h3)==(idx3,d3)
    assert verify(m,h3,idx3,d3)[1]==inspect(m,h3)[1]
    assert (m/"0001.mirror").read_bytes()==first
    deny(lambda:t.retain_mirrored_indexed(h3,idx3,d3,0,orders,[0]*18))
print("PASS: mirrored indexed append and full replay parity, 592 index bit mutations, 74 truncations, stale inventory and historical substitution rejection")
