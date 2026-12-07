import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_checkpoint import qualify,continue_from,decode,SIZE
from ie_rolling import append,GENESIS
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except ValueError: return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h1=append(p,GENESIS,-1,orders,3,[0]*48)
    c,s=qualify(p,h1)
    assert len(c)==SIZE==138
    h2=append(p,h1,1,orders,3,[2]*48)
    assert continue_from(p,c,s,h2)==qualify(p,h2)
    h3=append(p,h2,0,orders,3,[1]*48)
    assert continue_from(p,c,s,h3)==qualify(p,h3)
    deny(lambda:continue_from(p,c,s,h2))
    for i in range(SIZE):
        for bit in range(8):
            bad=bytearray(c);bad[i]^=1<<bit
            deny(lambda:decode(bytes(bad),s))
        deny(lambda:decode(c[:i],s))
    a=p/"0001.rolling";original=a.read_bytes();a.write_bytes(original[:-1])
    deny(lambda:continue_from(p,c,s,h3))
    a.write_bytes(original)
    # A later checkpoint intentionally does not reread earlier prefix bytes.
    c3,s3=qualify(p,h3)
    a.write_bytes(original[:-1])
    assert continue_from(p,c3,s3,h3)==(c3,s3)
    deny(lambda:qualify(p,h3))
print("PASS: checkpoint suffix parity, 1104 bit mutations, 138 truncations, explicit prefix trust boundary")
