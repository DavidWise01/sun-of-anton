import sys,tempfile,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_rolling import append,inspect,GENESIS,ROLL_GENESIS,advance,unpack,MAX_ENVELOPE
from ie_journal import digest
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h1=append(p,GENESIS,-1,orders,3,[0]*48)
    b1=(p/"0001.rolling").read_bytes()
    _,count,r1=inspect(p,h1,full=True)
    assert count==1
    h2=append(p,h1,1,orders,3,[2]*48)
    b2=(p/"0002.rolling").read_bytes()
    record,count,r2=inspect(p,h2,full=True)
    assert count==2 and record["ordinal"]==2
    assert inspect(p,h2)==(record,count,r2)
    prior=digest(b1[112:])
    expected=hashlib.sha256(b"SOA/IE/008/STEP\x00"+b"\x00\x02"+bytes.fromhex(r1)+bytes.fromhex(digest(b2[112:]))).hexdigest()
    assert expected==r2==b2[48:80].hex()
    for i in range(112):
        for bit in range(8):
            bad=bytearray(b2);bad[i]^=1<<bit
            deny(lambda:unpack(bytes(bad),1,r1,prior,h1))
        deny(lambda:unpack(b2[:i],1,r1,prior,h1))
    deny(lambda:inspect(p,h1))
    deny(lambda:append(p,h2,0,orders,3,[0]*48))
    deny(lambda:unpack(b2,1,ROLL_GENESIS,prior,h1))
    h3=append(p,h2,0,orders,3,[1]*48)
    assert inspect(p,h3,full=True)[1]==3
    assert (p/"0001.rolling").read_bytes()==b1 and (p/"0002.rolling").read_bytes()==b2
    (p/"staged").write_bytes(b2)
    deny(lambda:append(p,h3,0,orders,3,[1]*48))
assert MAX_ENVELOPE==524400
r=ROLL_GENESIS
for i in range(1,1025):
    h=hashlib.sha256(i.to_bytes(2,"big")).hexdigest()
    r=advance(r,h,i)
    assert len(r)==64
deny(lambda:advance(r,h,1025))
print("PASS: rolling succession, 896 header mutations, 112 truncations, 1024 commitment advances")
