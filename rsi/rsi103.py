"""Observation commitment and read-only revalidation; not atomic admission."""
from rsi102 import *
import hashlib

def qualify(*args):
    db,d,keys,enrolled,cust,rows,pin,p,e,sigs=args
    gates,v=observe(*args)
    if v!=1: return v,None
    h=hashlib.sha256(b'RSI103\0')
    for x in [d,*map(raw,keys),raw(cust),pin[0].to_bytes(8,'big'),pin[1],encode(*p),e,*[sigs[i] for i in range(3)],*rows, *[a+b for a,b in sorted(enrolled)]]:
        h.update(len(x).to_bytes(8,'big')); h.update(x)
    return v,h.digest()

def revalidate(token,*args):
    v,t=qualify(*args)
    return 'REJECT' if v<0 else 'HOLD' if v==0 or token is None else 'MATCH' if token==t else 'REJECT_CHANGED'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); d=digest(b'RSI103'); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; setup(db,d,keys); r=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); pin=(0,digest(r))
        def proposal(b):
            a=ZERO; e=pack(d,w,1,a,priv[0].sign(msg(d,1,a)),b,priv[0].sign(msg(d,1,b))); p=(d,1,G,step(1,G,e)); return [p,e,{i:k.sign(encode(*p)) for i,k in enumerate(priv)}]
        args=[db,d,keys,enrolled,cust.public_key(),[r],pin,*proposal(bytes([1])*32)]
        v,token=qualify(*args); assert v==1; before=db.read_bytes(); cases={}
        def check(name,a,want,tok=token):
            got=revalidate(tok,*a); assert got==want,(name,got); cases[name]=got
        check('unchanged',args,'MATCH'); check('missing_token',args,'HOLD',None)
        check('different_valid_proposal',args[:7]+proposal(bytes([2])*32),'REJECT_CHANGED')
        for name,i,x,want in [('missing_pin',6,None,'HOLD'),('bad_signature',9,{**args[9],0:bytes(64)},'REJECT'),('wrong_custodian',4,Ed25519PrivateKey.generate().public_key(),'REJECT'),('changed_enrollment',3,enrolled|{(d,raw(keys[1]))},'REJECT_CHANGED')]:
            a=args.copy(); a[i]=x; check(name,a,want)
        assert db.read_bytes()==before
    print(json.dumps(dict(cases=cases,checks=len(cases)+2),sort_keys=True))
if __name__=='__main__': run()
