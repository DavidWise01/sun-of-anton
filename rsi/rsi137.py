"""Local enrolled issuer verification; no restoration authority."""
import rsi136 as enrollment
import rsi135 as historical
from rsi133 import *

def verify(path, enrollment_pin, p, db, keys, d, cust, pin, rows, claim, sig):
    state, key = enrollment.load(path,d,enrollment_pin)
    if state != 'ENROLLED': return state
    return historical.integrated(key,p,db,keys,d,cust,pin,rows,claim,sig)

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI137').digest()
    signer=Ed25519PrivateKey.generate()
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; q=Path(t)/'empty'; f=Path(t)/'enrollment'
        initialize(db); initialize(q); create(p,d,pub)
        data=enrollment.TAG+d+raw(signer.public_key()); f.write_bytes(data); ep=sha256(data).digest()
        pin=(-1,ZERO); rows=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED','anchor'); pin=(n,sha256(r).digest())
            state,claim=issuer.receipt(p,q,keys,d,pub,pin,rows); check(state=='QUALIFIED','issued')
            sig=signer.sign(historical.signatures.TAG+claim); before=(p.read_bytes(),q.read_bytes())
            def test(ref=ep): return verify(f,ref,p,q,keys,d,pub,pin,rows,claim,sig)
            check(test()=='VERIFIED','verified'); check(test(None)=='HOLD_PIN','missing_pin')
            f.write_bytes(data[:-1]); check(test()=='REJECT_FORMAT','truncated')
            f.unlink(); check(test()=='HOLD_FILE','missing_file')
            f.write_bytes(data); check(test()=='VERIFIED','reopened')
            check((p.read_bytes(),q.read_bytes())==before and f.read_bytes()==data,'preserved')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
