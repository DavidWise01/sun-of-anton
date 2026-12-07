import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_journal import append,replay,GENESIS
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected admission")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h1=append(p,GENESIS,-1,orders,3,[0]*48)
    b1=(p/"0001.json").read_bytes()
    h2=append(p,h1,1,orders,3,[2]*48)
    assert replay(p,h2)["ordinal"]==2
    b2=(p/"0002.json").read_bytes()
    deny(lambda:append(p,h1,0,orders,3,[1]*48))
    deny(lambda:append(p,h2,0,orders,3,[0]*48))
    assert (p/"0001.json").read_bytes()==b1 and (p/"0002.json").read_bytes()==b2
    (p/"writer.lock").touch()
    deny(lambda:append(p,h2,0,orders,3,[1]*48))
    (p/"writer.lock").unlink()
    (p/"staged").write_bytes(b"interrupted")
    deny(lambda:append(p,h2,0,orders,3,[1]*48))
    (p/"staged").unlink()
    (p/"0002.json").write_bytes(b2[:-1])
    deny(lambda:replay(p,h2))
print("PASS: atomic journal, replay, stale head, duplicate, writer lock, interrupted stage and truncation")
