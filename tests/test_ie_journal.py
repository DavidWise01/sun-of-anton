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

from ie_journal import qualify_index,verify_index,append_indexed,index_digest,MAX_INDEX
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h=append(p,GENESIS,-1,orders,3,[0]*48)
    idx,sha=qualify_index(p,h)
    assert len(idx)==42
    assert verify_index(p,idx,sha,h)["ordinal"]==1
    h2,idx2,sha2=append_indexed(p,h,idx,sha,1,orders,3,[2]*48)
    assert len(idx2)==74
    assert qualify_index(p,h2)==(idx2,sha2)
    deny(lambda:verify_index(p,idx,sha,h))
    for i in range(len(idx2)):
        for bit in range(8):
            bad=bytearray(idx2);bad[i]^=1<<bit
            deny(lambda:verify_index(p,bytes(bad),sha2,h2))
        deny(lambda:verify_index(p,idx2[:i],sha2,h2))
    original=(p/"0001.json").read_bytes()
    (p/"0001.json").write_bytes(original[:-1])
    deny(lambda:verify_index(p,idx2,sha2,h2))
    (p/"0001.json").write_bytes(original)
    h3,idx3,sha3=append_indexed(p,h2,idx2,sha2,0,orders,3,[1]*48)
    assert qualify_index(p,h3)==(idx3,sha3)
    assert MAX_INDEX==32778
print("PASS: incremental index parity, 592 bit mutations, 74 truncations, stale inventory and historical substitution")
