import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_atomic import append,inspect,GENESIS,unpack,MAX_ENVELOPE
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h1=append(p,GENESIS,-1,orders,3,[0]*48)
    b1=(p/"0001.atom").read_bytes()
    h2=append(p,h1,1,orders,3,[2]*48)
    b2=(p/"0002.atom").read_bytes()
    record,heads=inspect(p,h2,full=True)
    assert record["ordinal"]==2 and len(heads)==2
    assert inspect(p,h2)==(record,heads)
    deny(lambda:inspect(p,h1))
    deny(lambda:append(p,h2,0,orders,3,[0]*48))
    for i in range(80):
        for bit in range(8):
            bad=bytearray(b2);bad[i]^=1<<bit
            deny(lambda:unpack(bytes(bad),heads[:1],h1))
    for i in range(80):
        deny(lambda:unpack(b2[:i],heads[:1],h1))
    (p/"0001.atom").write_bytes(b1[:-1])
    deny(lambda:inspect(p,h2))
    (p/"0001.atom").write_bytes(b1)
    (p/"staged").write_bytes(b2)
    deny(lambda:append(p,h2,0,orders,3,[1]*48))
    (p/"staged").unlink()
    h3=append(p,h2,0,orders,3,[1]*48)
    assert inspect(p,h3,full=True)[0]["ordinal"]==3
    assert (p/"0001.atom").read_bytes()==b1 and (p/"0002.atom").read_bytes()==b2
    assert MAX_ENVELOPE==557146
print("PASS: atomic index succession, 640 header mutations, 80 truncations, replay and interruption rejection")
