import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_witness import attest,inspect,verify,seal,GENESIS,SIZE
from ie_epoch import admit,rotate
from ie_rolling import append as execute

def key(p):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(p)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(p),"-pubout","-outform","DER"])
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")

with tempfile.TemporaryDirectory() as d:
    r=Path(d);source=r/"source";source.mkdir();primary=r/"primary";primary.mkdir();witness=r/"witness";witness.mkdir()
    a,b,w,x=[r/f"{name}.pem" for name in ("root","next","witness","substitute")]
    root_pub,next_pub,wit_pub,other_pub=[key(p) for p in (a,b,w,x)]
    root_id=hashlib.sha256(root_pub).hexdigest();wit_id=hashlib.sha256(wit_pub).hexdigest()
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    sh1=execute(source,GENESIS,1,orders,3,[0]*48)
    ph1=admit(primary,source,root_pub,root_id,GENESIS,sh1,a)
    wh1=attest(witness,primary,root_pub,root_id,ph1,GENESIS,wit_pub,wit_id,w)
    first=(witness/"0001.witness").read_bytes()
    assert len(first)==SIZE==270
    state=inspect(witness,wh1,wit_pub,wit_id)
    assert state[0]==1 and state[2:]==(1,1)
    assert verify(first,1,GENESIS,wit_pub,wit_id)[0]==ph1

    ph2=rotate(primary,root_pub,root_id,ph1,next_pub,a,b)
    sh2=execute(source,sh1,-1,orders,3,[2]*48)
    ph3=admit(primary,source,root_pub,root_id,ph2,sh2,b)
    wh2=attest(witness,primary,root_pub,root_id,ph3,wh1,wit_pub,wit_id,w)
    second=(witness/"0002.witness").read_bytes()
    assert len(second)==SIZE and inspect(witness,wh2,wit_pub,wit_id)[0]==2
    assert inspect(witness,wh2,wit_pub,wit_id)[2:]==(3,2)
    assert second[8:14]==bytes.fromhex("000200030002")
    deny(lambda:attest(witness,primary,root_pub,root_id,ph3,wh1,wit_pub,wit_id,w))
    deny(lambda:attest(witness,primary,root_pub,root_id,ph3,GENESIS,wit_pub,wit_id,w))
    deny(lambda:attest(witness,primary,root_pub,root_id,ph3,wh2,other_pub,hashlib.sha256(other_pub).hexdigest(),x))
    deny(lambda:inspect(witness,wh2,other_pub,wit_id))
    original_seal=seal(second)
    for i in range(SIZE):
        for bit in range(8):
            changed=bytearray(second);changed[i]^=1<<bit
            assert seal(bytes(changed))!=original_seal
        deny(lambda i=i:verify(second[:i],2,wh1,wit_pub,wit_id))
    assert (witness/"0001.witness").read_bytes()==first
    assert (witness/"0002.witness").read_bytes()==second
    assert inspect(witness,wh2,wit_pub,wit_id)[0]==2
print("PASS: independent witness succession, 2160 bit-digest mutations, 270 truncations, wrong-key and stale-head rejection")
