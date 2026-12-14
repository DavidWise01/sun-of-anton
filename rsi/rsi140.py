"""Local trust provisioning fixture, separate from producer and verifier."""
import rsi138 as previous
from rsi138 import *
from cryptography.hazmat.primitives import serialization

D=sha256(b'RSI140').digest()
def produce(t, keyfile):
    t=Path(t); db=t/'history'; p=t/'custody'; q=t/'empty'; f=t/'enrollment'
    signer=Ed25519PrivateKey.from_private_bytes(Path(keyfile).read_bytes())
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=D
    initialize(db); initialize(q); create(p,d,pub); data=enrollment.TAG+d+raw(signer.public_key()); f.write_bytes(data); pin=(-1,ZERO); rows=[]
    for n in range(3):
        e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
        assert retain(db,keys,d,n,e,-1,obs)=='RETAINED'; rows.append((n,e,-1,b''.join(sorted(obs))))
        r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); assert retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED'; pin=(n,sha256(r).digest())
    state,claim=issuer.receipt(p,q,keys,d,pub,pin,rows); assert state=='QUALIFIED'
    sig=signer.sign(historical.signatures.TAG+claim)
    (t/'evidence').write_text(json.dumps(dict(keys=[k.hex() for k in keys],domain=d.hex(),cust=raw(pub).hex(),pin=[pin[0],pin[1].hex()],rows=[[a,b.hex(),c,z.hex()] for a,b,c,z in rows],claim=claim.hex(),sig=sig.hex())))

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    for _ in range(3):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); key=Ed25519PrivateKey.generate(); pin=sha256(enrollment.TAG+D+raw(key.public_key())).hexdigest()
            for mode,signer in [('trusted',key),('substitute',Ed25519PrivateKey.generate())]:
                t=root/mode; t.mkdir(); k=t/'temporary_key'; k.write_bytes(signer.private_bytes(serialization.Encoding.Raw,serialization.PrivateFormat.Raw,serialization.NoEncryption())); k.chmod(0o600)
                out=subprocess.run([sys.executable,__file__,'produce',str(t),str(k)],capture_output=True,text=True,timeout=15); k.unlink()
                check(out.returncode==0 and not out.stderr,'producer_exit')
                files=tuple(t/x for x in ('history','custody','empty','enrollment','evidence')); before=tuple(x.read_bytes() for x in files)
                def verify(ref):
                    return subprocess.check_output([sys.executable,__file__,'verify',str(t),ref],text=True,timeout=10).strip()
                check(verify(pin)==('VERIFIED' if mode=='trusted' else 'REJECT_PIN'),mode)
                check(verify('')=='HOLD_PIN','missing_pin')
                check(tuple(x.read_bytes() for x in files)==before,'preserved')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)==1: print(json.dumps(run(),sort_keys=True))
    elif sys.argv[1]=='produce': produce(*sys.argv[2:])
    elif sys.argv[1]=='verify': print(previous.child(sys.argv[2],sys.argv[3],'full'))
