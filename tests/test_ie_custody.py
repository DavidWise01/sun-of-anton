import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_custody import append,inspect,GENESIS,RECORD_SIZE
from ie_rolling import append as execute
from ie_checkpoint import qualify
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/"custody";p.mkdir()
    s=Path(d)/"source";s.mkdir()
    h1=execute(s,GENESIS,-1,orders,3,[0]*48)
    k1=append(p,s,GENESIS,h1)
    b1=(p/"0001.custody").read_bytes()
    assert inspect(p,k1)==(1,qualify(s,h1)[0])
    deny(lambda:append(p,s,k1,h1))
    h2=execute(s,h1,1,orders,3,[2]*48)
    k2=append(p,s,k1,h2)
    assert inspect(p,k2)==(2,qualify(s,h2)[0])
    deny(lambda:inspect(p,k1))
    deny(lambda:append(p,s,k1,h2))
    a=p/"0002.custody";b2=a.read_bytes()
    assert len(b2)==RECORD_SIZE==180
    for i in range(RECORD_SIZE):
        for bit in range(8):
            bad=bytearray(b2);bad[i]^=1<<bit;a.write_bytes(bad)
            deny(lambda:inspect(p,k2))
        a.write_bytes(b2[:i]);deny(lambda:inspect(p,k2))
    a.write_bytes(b2)
    (p/"staged").write_bytes(b2)
    deny(lambda:append(p,s,k2,h2))
    (p/"staged").unlink()
    assert (p/"0001.custody").read_bytes()==b1 and a.read_bytes()==b2
    assert inspect(p,k2)[0]==2
print("PASS: custody succession, 1440 bit mutations, 180 truncations, stale heads and interrupted stage")
