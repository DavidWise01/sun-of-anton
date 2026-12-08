import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_epoch import admit,rotate,inspect,GENESIS
from ie_rolling import append as execute
def key(p):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(p)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(p),"-pubout","-outform","DER"])
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    r=Path(d);p=r/"epoch";p.mkdir();s=r/"source";s.mkdir()
    a,b=r/"a.pem",r/"b.pem";old,new=key(a),key(b)
    enrolled=hashlib.sha256(old).hexdigest()
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    deny(lambda:rotate(p,old,enrolled,GENESIS,new,a,b))
    h1=execute(s,GENESIS,1,orders,3,[0]*48)
    k1=admit(p,s,old,enrolled,GENESIS,h1,a)
    first=(p/"0001.epoch").read_bytes()
    k2=rotate(p,old,enrolled,k1,new,a,b)
    second=(p/"0002.epoch").read_bytes()
    h2=execute(s,h1,-1,orders,3,[2]*48)
    deny(lambda:admit(p,s,old,enrolled,k2,h2,a))
    deny(lambda:admit(p,s,old,enrolled,k1,h2,b))
    k3=admit(p,s,old,enrolled,k2,h2,b)
    state=inspect(p,old,enrolled,k3)
    assert state[1]==new and state[3:5]==(1,2)
    assert len(first)==317 and len(second)==323
    target=p/"0002.epoch"
    # Outer ancestry and embedded custody-anchor mutations.
    for i in list(range(33))+list(range(75,107)):
        for bit in range(8):
            bad=bytearray(second);bad[i]^=1<<bit;target.write_bytes(bad)
            deny(lambda:inspect(p,old,enrolled,k3))
    target.write_bytes(second)
    assert (p/"0001.epoch").read_bytes()==first
    assert inspect(p,old,enrolled,k3)[3:5]==(1,2)
print("PASS: unified epoch admission, 520 targeted mutations, retired signer and stale head rejection")
