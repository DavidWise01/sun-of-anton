import sys,tempfile,json
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from soa_tensor import Tensor,ENVELOPE
from soa_mirror_journal import inspect,GENESIS,seal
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
    first=(m/"0001.mirror").read_bytes()
    h2=t.retain_mirrored(h1,1,orders,[r-1 for r in RADICES])
    second=(m/"0002.mirror").read_bytes()
    t=Tensor(ENVELOPE,p,None,None,None,None,None,None)
    assert inspect(m,h2)[0]==2
    h3=t.retain_mirrored(h2,0,orders,[0,1]+[0]*16)
    count,snapshot=inspect(m,h3)
    assert count==3 and len(snapshot)==37
    deny(lambda:t.retain_mirrored(h2,1,orders,[0]*18))
    deny(lambda:t.retain_mirrored(h3,1,orders,[0]*18))
    (m/"writer.lock").touch()
    deny(lambda:t.retain_mirrored(h3,1,orders,[0]*18))
    (m/"writer.lock").unlink()
    (m/"staged").write_bytes(b"interrupted")
    deny(lambda:t.retain_mirrored(h3,1,orders,[0]*18))
    assert (m/"staged").read_bytes()==b"interrupted"
    (m/"staged").unlink()
    assert (m/"0001.mirror").read_bytes()==first
    assert (m/"0002.mirror").read_bytes()==second
    obj=json.loads(first);obj["request"]["initial"]=0
    (m/"0001.mirror").write_text(json.dumps(obj))
    deny(lambda:inspect(m,h3))
    (m/"0001.mirror").write_bytes(first)
    assert inspect(m,h3)==(count,snapshot)
print("PASS: mirrored persistent journal, reopened Tensor, exact replay, stale heads, duplicates, lock and interrupted stage rejection")
