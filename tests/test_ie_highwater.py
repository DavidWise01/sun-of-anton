import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_quorum import verify,GENESIS
from ie_highwater import advance,retain,decode,SIZE
from ie_epoch import admit,rotate
from ie_witness import attest
from ie_rolling import append as execute

def key(p):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(p)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(p),"-pubout","-outform","DER"])
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    r=Path(d);source=r/"source";source.mkdir();primary=r/"primary";primary.mkdir()
    wa=r/"witness-a";wa.mkdir();wb=r/"witness-b";wb.mkdir()
    rootp,nextp,ap,bp,otherp=[r/f"{x}.pem" for x in ("root","next","a","b","other")]
    root,nxt,puba,pubb,other=[key(p) for p in (rootp,nextp,ap,bp,otherp)]
    er=hashlib.sha256(root).hexdigest();ea=hashlib.sha256(puba).hexdigest();eb=hashlib.sha256(pubb).hexdigest()
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    sh1=execute(source,GENESIS,1,orders,3,[0]*48)
    ph1=admit(primary,source,root,er,GENESIS,sh1,rootp)
    ah1=attest(wa,primary,root,er,ph1,GENESIS,puba,ea,ap)
    bh1=attest(wb,primary,root,er,ph1,GENESIS,pubb,eb,bp)
    cert1,cd1=verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb)
    assert len(cert1)==268 and len(cd1)==64
    store=r/"highwater";store.mkdir()
    hw1,d1=advance(primary,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb)
    saved=retain(store,hw1,d1)
    assert saved.read_bytes()==hw1
    deny(lambda:advance(primary,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb,hw1,d1))
    deny(lambda:retain(store,hw1,d1))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,GENESIS,pubb,eb))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,bh1,other,hashlib.sha256(other).hexdigest()))
    # A second primary epoch and custody admission.
    ph2=rotate(primary,root,er,ph1,nxt,rootp,nextp)
    sh2=execute(source,sh1,-1,orders,3,[2]*48)
    sh3=execute(source,sh2,0,orders,3,[1]*48)
    ph3=admit(primary,source,root,er,ph2,sh3,nextp)
    ah2=attest(wa,primary,root,er,ph3,ah1,puba,ea,ap)
    bh2=attest(wb,primary,root,er,ph3,bh1,pubb,eb,bp)
    cert2,cd2=verify(primary,ph3,root,er,ph3,wa,ah2,puba,ea,wb,bh2,pubb,eb)
    assert cert1!=cert2 and cd1!=cd2
    hw2,d2=advance(primary,root,er,ph3,wa,ah2,puba,ea,wb,bh2,pubb,eb,saved.read_bytes(),d1)
    assert SIZE==272 and decode(hw2,d2)[0]==(3,3,2,2)
    assert decode(hw2,d2)[1][-1]==d1
    retain(store,hw2,d2)
    deny(lambda:advance(primary,root,er,ph3,wa,ah2,puba,ea,wb,bh2,pubb,eb,None,d1))
    deny(lambda:advance(primary,root,er,ph3,wb,bh2,pubb,eb,wa,ah2,puba,ea,hw1,d1))
    for i in range(SIZE):
        for bit in range(8):
            bad=bytearray(hw1);bad[i]^=1<<bit
            deny(lambda:decode(bytes(bad),d1))
        deny(lambda:decode(hw1[:i],d1))
    assert saved.read_bytes()==hw1
    assert (store/"0003.highwater").read_bytes()==hw2
    assert cert2[8:12]==bytes.fromhex("00030003")
    assert verify(primary,ph3,root,er,ph3,wa,ah2,puba,ea,wb,bh2,pubb,eb,cert2)==(cert2,cd2)
    deny(lambda:verify(primary,ph3,root,er,ph3,wa,ah1,puba,ea,wb,bh2,pubb,eb))
    deny(lambda:verify(primary,ph3,root,er,ph3,wa,ah2,puba,ea,wb,bh2,pubb,eb,cert1))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah2,puba,ea,wb,bh2,pubb,eb))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb))
print("PASS: dual-witness highwater, 2176 bit mutations, 272 truncations, retained predecessor, enrollment order and replay rejection")
