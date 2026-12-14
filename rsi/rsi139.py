"""Local producer-exit qualification using retained public evidence only."""
import rsi138 as previous
from rsi138 import *

def produce(t):
    t=Path(t); db=t/'history'; p=t/'custody'; q=t/'empty'; f=t/'enrollment'
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); signer=Ed25519PrivateKey.generate(); d=sha256(b'RSI139').digest()
    initialize(db); initialize(q); create(p,d,pub); data=enrollment.TAG+d+raw(signer.public_key()); f.write_bytes(data); pin=(-1,ZERO); rows=[]
    for n in range(3):
        e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
        assert retain(db,keys,d,n,e,-1,obs)=='RETAINED'; rows.append((n,e,-1,b''.join(sorted(obs))))
        r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); assert retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED'; pin=(n,sha256(r).digest())
    state,claim=issuer.receipt(p,q,keys,d,pub,pin,rows); assert state=='QUALIFIED'
    sig=signer.sign(historical.signatures.TAG+claim)
    (t/'evidence').write_text(json.dumps(dict(keys=[k.hex() for k in keys],domain=d.hex(),cust=raw(pub).hex(),pin=[pin[0],pin[1].hex()],rows=[[a,b.hex(),c,z.hex()] for a,b,c,z in rows],claim=claim.hex(),sig=sig.hex())))
    print(sha256(data).hexdigest())

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    for _ in range(3):
        with tempfile.TemporaryDirectory() as td:
            t=Path(td); proc=subprocess.run([sys.executable,__file__,'produce',td],capture_output=True,text=True,timeout=15)
            check(proc.returncode==0,'producer_exited'); check(not proc.stderr,'producer_stderr'); ep=proc.stdout.strip(); check(len(bytes.fromhex(ep))==32,'reference')
            files=tuple(t/x for x in ('history','custody','empty','enrollment','evidence')); before=tuple(x.read_bytes() for x in files)
            for ref,mode,want in [(ep,'full','VERIFIED'),(ep,'full','VERIFIED'),('','full','HOLD_PIN'),(bytes(32).hex(),'full','REJECT_PIN'),(ep,'short','HOLD_INCOMPLETE')]:
                out=subprocess.run([sys.executable,__file__,'verify',td,ref,mode],capture_output=True,text=True,timeout=10)
                check(out.returncode==0 and not out.stderr,'verifier_exit'); check(out.stdout.strip()==want,want)
            check(tuple(x.read_bytes() for x in files)==before,'preserved')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)==1: print(json.dumps(run(),sort_keys=True))
    elif sys.argv[1]=='produce': produce(sys.argv[2])
    elif sys.argv[1]=='verify': print(previous.child(*sys.argv[2:]))
