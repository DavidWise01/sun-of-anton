import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_rotation import rotate,inspect,verify,GENESIS,SIZE
from ie_signed import append
from ie_rolling import append as execute
def key(path):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(path)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(path),"-pubout","-outform","DER"])
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    r=Path(d);p=r/"rotation";p.mkdir();s=r/"source";s.mkdir();k=r/"signed";k.mkdir()
    a,b,c=[r/f"{i}.pem" for i in range(3)]
    old,new,third=[key(x) for x in (a,b,c)]
    enrolled=hashlib.sha256(old).hexdigest()
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    h=execute(s,GENESIS,1,orders,3,[0]*48)
    anchor=append(k,s,GENESIS,h,old,enrolled,a)
    deny(lambda:rotate(p,old,enrolled,GENESIS,anchor,new,a,c))
    t=rotate(p,old,enrolled,GENESIS,anchor,new,a,b)
    original=(p/"0001.rotation").read_bytes()
    assert SIZE==290 and inspect(p,old,enrolled,t)[1]==new
    deny(lambda:rotate(p,old,enrolled,t,anchor,old,b,a))
    deny(lambda:rotate(p,old,enrolled,t,anchor,third,a,c))
    deny(lambda:inspect(p,old,enrolled,GENESIS))
    for i in range(SIZE):
        for bit in range(8):
            bad=bytearray(original);bad[i]^=1<<bit
            deny(lambda:verify(bytes(bad),1,GENESIS,old,anchor))
        deny(lambda:verify(original[:i],1,GENESIS,old,anchor))
    t2=rotate(p,old,enrolled,t,anchor,third,b,c)
    assert inspect(p,old,enrolled,t2)[1]==third
    assert (p/"0001.rotation").read_bytes()==original
print("PASS: dual-signed rotation, 2320 bit mutations, 290 truncations, wrong signer and reused key rejection")
