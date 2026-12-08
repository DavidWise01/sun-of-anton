import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirror_rolling import inspect,unpack,advance,seal,GENESIS,ROLL_GENESIS,HEADER
from soa_mirror_journal import inspect as legacy
from soa_mirrored import RADICES
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for name in ("source","primary","witness-a","witness-b","highwater","mirrored","mirrored-rolling"): (p/name).mkdir()
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    m=p/"mirrored-rolling"
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    h=GENESIS;lh=GENESIS
    for value,c in [(-1,[0]*18),(1,[r-1 for r in RADICES]),(0,[0,1]+[0]*16)]:
        h=t.retain_mirrored_rolling(h,value,orders,c)
        lh=t.retain_mirrored(lh,value,orders,c)
        assert inspect(m,h)==inspect(m,h,full=True)
        assert inspect(m,h)[1]==legacy(p/"mirrored",lh)[1]
        assert inspect(m,h)[2]==lh
    first=(m/"0001.mroll").read_bytes()
    unpack(first,1,GENESIS,ROLL_GENESIS,GENESIS)
    for i in range(HEADER):
        for bit in range(8):
            b=bytearray(first);b[i]^=1<<bit
            deny(lambda:unpack(bytes(b),1,GENESIS,ROLL_GENESIS,GENESIS))
        deny(lambda:unpack(first[:i],1,GENESIS,ROLL_GENESIS,GENESIS))
    deny(lambda:inspect(m,GENESIS))
    deny(lambda:t.retain_mirrored_rolling(h,1,orders,[0]*18))
    (m/"staged").write_bytes(b"interrupted")
    deny(lambda:t.retain_mirrored_rolling(h,1,orders,[0,0,1]+[0]*15))
    (m/"staged").unlink()
    assert (m/"0001.mroll").read_bytes()==first
    assert inspect(m,h,full=True)[0]==3
    r=ROLL_GENESIS
    for n in range(1,1025): r=advance(r,lh,n)
    assert len(r)==64
    deny(lambda:advance(r,lh,1025))
print("PASS: rolling mirrored parity, 896 header mutations, 112 strict-prefix truncations, 1024 synthetic rolling advances, stale and interrupted admission rejection")
