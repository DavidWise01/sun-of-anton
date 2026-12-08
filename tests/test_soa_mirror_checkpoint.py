import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirror_checkpoint import decode,SIZE
from soa_mirror_journal import GENESIS
from soa_mirrored import RADICES
def deny(fn):
    try: fn()
    except ValueError: return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for name in ("source","primary","witness-a","witness-b","highwater","mirrored-rolling"): (p/name).mkdir()
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    h1=t.retain_mirrored_rolling(GENESIS,-1,orders,[0]*18)
    c1,d1=t.qualify_mirrored_checkpoint(h1)
    h2=t.retain_mirrored_rolling(h1,1,orders,[r-1 for r in RADICES])
    c2,d2=t.qualify_mirrored_checkpoint(h2)
    h3=t.retain_mirrored_rolling(h2,0,orders,[0,1]+[0]*16)
    c3,d3=t.qualify_mirrored_checkpoint(h3)
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    assert t.continue_mirrored_checkpoint(c1,d1,h3)==(c3,d3)
    assert t.continue_mirrored_checkpoint(c2,d2,h3)==(c3,d3)
    assert t.continue_mirrored_checkpoint(c3,d3,h3)==(c3,d3)
    deny(lambda:t.continue_mirrored_checkpoint(c2,d2,h2))
    for i in range(SIZE):
        for bit in range(8):
            b=bytearray(c2);b[i]^=1<<bit
            deny(lambda:decode(bytes(b),d2))
        deny(lambda:decode(c2[:i],d2))
    first=p/"mirrored-rolling/0001.mroll";original=first.read_bytes()
    first.write_bytes(original+b" ")
    deny(lambda:t.continue_mirrored_checkpoint(c1,d1,h3))
    assert t.continue_mirrored_checkpoint(c2,d2,h3)==(c3,d3)
    deny(lambda:t.qualify_mirrored_checkpoint(h3))
    first.write_bytes(original)
    assert t.qualify_mirrored_checkpoint(h3)==(c3,d3)
    last=p/"mirrored-rolling/0003.mroll";original=last.read_bytes()
    last.write_bytes(original[:-1])
    deny(lambda:t.continue_mirrored_checkpoint(c2,d2,h3))
    last.write_bytes(original)
    assert t.continue_mirrored_checkpoint(c2,d2,h3)==(c3,d3)
print("PASS: mirrored checkpoint suffix parity, 1104 bit mutations, 138 truncations, explicit trusted-prefix boundary")
