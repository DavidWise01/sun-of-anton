"""Fresh-process local verification of retained public recovery evidence."""
import rsi137 as enrolled
from rsi137 import *
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
import subprocess, sys

def child(t, ep, mode):
    t=Path(t); x=json.loads((t/'evidence').read_bytes()); decode=bytes.fromhex
    keys={decode(k):Ed25519PublicKey.from_public_bytes(decode(k)) for k in x['keys']}
    rows=[(n,decode(e),v,decode(b)) for n,e,v,b in x['rows']]
    return enrolled.verify(t/'enrollment',decode(ep) if ep else None,t/'custody',t/'empty',keys,decode(x['domain']),Ed25519PublicKey.from_public_bytes(decode(x['cust'])),(x['pin'][0],decode(x['pin'][1])),rows[:-1] if mode=='short' else rows,decode(x['claim']),decode(x['sig']))

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI138').digest(); signer=Ed25519PrivateKey.generate()
    with tempfile.TemporaryDirectory() as td:
        t=Path(td); db=t/'history'; p=t/'custody'; q=t/'empty'; f=t/'enrollment'; ev=t/'evidence'
        initialize(db); initialize(q); create(p,d,pub); data=enrollment.TAG+d+raw(signer.public_key()); f.write_bytes(data); ep=sha256(data).hexdigest(); pin=(-1,ZERO); rows=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED','anchor'); pin=(n,sha256(r).digest())
            state,claim=issuer.receipt(p,q,keys,d,pub,pin,rows); check(state=='QUALIFIED','issued')
            sig=signer.sign(historical.signatures.TAG+claim)
            ev.write_text(json.dumps(dict(keys=[k.hex() for k in keys],domain=d.hex(),cust=raw(pub).hex(),pin=[n,pin[1].hex()],rows=[[a,b.hex(),c,z.hex()] for a,b,c,z in rows],claim=claim.hex(),sig=sig.hex())))
            files=(p,q,f,ev); before=tuple(a.read_bytes() for a in files)
            for ref,mode,want in [(ep,'full','VERIFIED'),(ep,'full','VERIFIED'),('','full','HOLD_PIN'),(bytes(32).hex(),'full','REJECT_PIN'),(ep,'short','HOLD_INCOMPLETE')]:
                out=subprocess.check_output([sys.executable,__file__,'child',td,ref,mode],text=True,timeout=10).strip()
                check(out==want,want)
            check(tuple(a.read_bytes() for a in files)==before,'preserved')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)>1: print(child(*sys.argv[2:]))
    else: print(json.dumps(run(),sort_keys=True))
