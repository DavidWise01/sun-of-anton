import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirror_custody import inspect,pack,seal,RECORD_SIZE,GENESIS
from soa_mirror_checkpoint import decode,commitment
from soa_mirrored import RADICES
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for name in ("source","primary","witness-a","witness-b","highwater","mirrored-rolling","mirrored-custody"): (p/name).mkdir()
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    m=p/"mirrored-custody"
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    s1=t.retain_mirrored_rolling(GENESIS,-1,orders,[0]*18)
    h1=t.admit_mirrored(GENESIS,s1)
    first=(m/"0001.mcustody").read_bytes()
    assert len(first)==RECORD_SIZE==180
    assert inspect(m,h1)==(1,t.qualify_mirrored_checkpoint(s1)[0])
    deny(lambda:t.admit_mirrored(h1,s1))
    s2=t.retain_mirrored_rolling(s1,1,orders,[r-1 for r in RADICES])
    s3=t.retain_mirrored_rolling(s2,0,orders,[0,1]+[0]*16)
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    h2=t.admit_mirrored(h1,s3)
    second=(m/"0002.mcustody").read_bytes()
    assert inspect(m,h2)==(2,t.qualify_mirrored_checkpoint(s3)[0])
    deny(lambda:inspect(m,h1))
    deny(lambda:t.admit_mirrored(h2,s3))
    for i in range(RECORD_SIZE):
        for bit in range(8):
            b=bytearray(second);b[i]^=1<<bit
            (m/"0002.mcustody").write_bytes(b)
            deny(lambda:inspect(m,h2))
        (m/"0002.mcustody").write_bytes(second[:i])
        deny(lambda:inspect(m,h2))
    (m/"0002.mcustody").write_bytes(second)
    assert inspect(m,h2)[0]==2
    assert (m/"0001.mcustody").read_bytes()==first
    (m/"staged").write_bytes(b"interrupted")
    deny(lambda:t.admit_mirrored(h2,s3))
    assert (m/"staged").read_bytes()==b"interrupted"
    (m/"staged").unlink()
    assert inspect(m,h2)[0]==2
print("PASS: mirrored custody succession, 1440 bit mutations, 180 truncations, stale heads, nonadvancing checkpoints and interrupted-stage rejection")
