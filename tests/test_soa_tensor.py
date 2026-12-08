import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_quorum import verify,GENESIS
from soa_tensor import Tensor,ENVELOPE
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
    wa=r/"witness-a";wa.mkdir();wb=r/"witness-b";wb.mkdir();(r/"highwater").mkdir()
    rootp,nextp,ap,bp,otherp=[r/f"{x}.pem" for x in ("root","next","a","b","other")]
    root,nxt,puba,pubb,other=[key(p) for p in (rootp,nextp,ap,bp,otherp)]
    er=hashlib.sha256(root).hexdigest();ea=hashlib.sha256(puba).hexdigest();eb=hashlib.sha256(pubb).hexdigest()
    t=Tensor(ENVELOPE,r,root,er,puba,ea,pubb,eb)
    deny(lambda:Tensor("invalid",r,root,er,puba,ea,pubb,eb))
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    sh1=t.execute(GENESIS,1,orders,3,[0]*48)
    ph1=t.admit(GENESIS,sh1,rootp)
    ah1=t.witness(0,ph1,GENESIS,ap)
    bh1=t.witness(1,ph1,GENESIS,bp)
    cert1,cd1=verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb)
    assert len(cert1)==268 and len(cd1)==64
    store=r/"highwater"
    hw1,d1=advance(primary,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb)
    assert t.finalize(GENESIS,ph1,ah1,bh1)==d1
    saved=store/"0001.highwater"
    assert saved.read_bytes()==hw1
    deny(lambda:advance(primary,root,er,ph1,wa,ah1,puba,ea,wb,bh1,pubb,eb,hw1,d1))
    deny(lambda:retain(store,hw1,d1))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,GENESIS,pubb,eb))
    deny(lambda:verify(primary,ph1,root,er,ph1,wa,ah1,puba,ea,wb,bh1,other,hashlib.sha256(other).hexdigest()))
    # A second primary epoch and custody admission.
    ph2=t.rotate(ph1,nxt,rootp,nextp)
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
    assert t.finalize(d1,ph3,ah2,bh2)==d2
    assert t.inspect(d2)==hw2
    deny(lambda:t.finalize(d1,ph3,ah2,bh2))
    deny(lambda:t.finalize(GENESIS,ph3,ah2,bh2))
    (store/"staged").write_bytes(hw2[:10])
    deny(lambda:t.inspect(d2))
    (store/"staged").unlink()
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
print("PASS: unified Tensor atomic highwater, 2176 bit mutations, 272 truncations, retained predecessor, enrollment order and replay rejection")
