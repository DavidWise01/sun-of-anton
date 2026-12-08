import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_signed import append,inspect,verify,GENESIS,SIZE
from ie_rolling import append as execute
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
def key(path):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(path)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(path),"-pubout","-outform","DER"])
with tempfile.TemporaryDirectory() as d:
    root=Path(d);p=root/"signed";p.mkdir();s=root/"source";s.mkdir()
    private=root/"key.pem";pub=key(private);enrolled=hashlib.sha256(pub).hexdigest()
    other=root/"other.pem";otherpub=key(other)
    h1=execute(s,GENESIS,-1,orders,3,[0]*48)
    k1=append(p,s,GENESIS,h1,pub,enrolled,private)
    b1=(p/"0001.signed").read_bytes()
    h2=execute(s,h1,1,orders,3,[2]*48)
    deny(lambda:append(p,s,k1,h2,pub,enrolled,other))
    k2=append(p,s,k1,h2,pub,enrolled,private)
    b2=(p/"0002.signed").read_bytes()
    assert SIZE==284 and inspect(p,k2,pub,enrolled)[0]==2
    deny(lambda:inspect(p,k1,pub,enrolled))
    deny(lambda:inspect(p,k2,otherpub,enrolled))
    deny(lambda:append(p,s,k2,h2,pub,enrolled,private))
    for i in range(SIZE):
        for bit in range(8):
            bad=bytearray(b2);bad[i]^=1<<bit
            deny(lambda:verify(bytes(bad),pub,enrolled,2,k1))
        deny(lambda:verify(b2[:i],pub,enrolled,2,k1))
    assert (p/"0001.signed").read_bytes()==b1 and (p/"0002.signed").read_bytes()==b2
print("PASS: signed custody, 2272 bit mutations, 284 truncations, substituted key and wrong signer rejection")
