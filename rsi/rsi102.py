"""Read-only evidence adapter for RSI101; trusted enrollment and pin are inputs."""
from rsi096 import integrated, snapshot, setup, raw, G, msg, pack, issue, digest, ZERO, encode, Ed25519PrivateKey
from rsi081 import verify as evidence_verify
from rsi083 import step, CAP
from rsi101 import GATES, regulate
from cryptography.exceptions import InvalidSignature
import sqlite3, tempfile, json
from pathlib import Path

def observe(db,d,keys,enrolled,custodian,rows,pin,proposal,e,sigs):
    g=[0]*9
    def result(): return dict(zip(GATES,g)),regulate(tuple(g))
    g[0]=1 if len(keys)==3 and len(set(map(raw,keys)))==3 else -1
    if g[0]<0: return result()
    if proposal is None: return result()
    try: m=encode(*proposal)
    except (ValueError,TypeError): g[3]=-1; return result()
    domain,n,old,new=proposal
    g[1]=1 if domain==d else -1
    g[4]=1 if evidence_verify(e,enrolled) and step(n,old,e)==new else -1
    g[5]=0
    if set(sigs)-{0,1,2}: g[5]=-1
    else:
        try:
            for i,s in sigs.items(): keys[i].verify(s,m)
            g[5]=1 if len(sigs)==3 else 0
        except (InvalidSignature,ValueError,TypeError): g[5]=-1
    try: local=snapshot(db,d,keys,enrolled)
    except (sqlite3.Error,ValueError,TypeError,InvalidSignature): return result()
    _,i,h,_=local[-1]
    g[2]=1 if old==h else -1
    g[3]=1 if n==i+1 else -1
    g[7]=1 if i<CAP else -1
    state=integrated(db,d,keys,enrolled,rows,custodian,pin)
    g[6]=1 if state=='MATCH' else -1 if state.startswith('REJECT') else 0
    g[8]=g[6]
    return result()

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); d=digest(b'RSI102'); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; setup(db,d,keys); r=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); rows=[r]; pin=(0,digest(r))
        a,b=bytes(32),bytes([1])*32; e=pack(d,w,1,a,priv[0].sign(msg(d,1,a)),b,priv[0].sign(msg(d,1,b)))
        p=(d,1,G,step(1,G,e)); sigs={i:k.sign(encode(*p)) for i,k in enumerate(priv)}
        args=[db,d,keys,enrolled,cust.public_key(),rows,pin,p,e,sigs]; cases={}
        def check(name,index,value,want):
            v=args.copy(); v[index]=value; gates,decision=observe(*v); assert decision==want,(name,gates,decision); cases[name]=decision
        before=db.read_bytes()
        check('valid',7,p,1); check('missing_pin',6,None,0); check('missing_witness',9,{0:sigs[0]},0); check('bad_signature',9,{**sigs,0:bytes(64)},-1); check('bad_evidence',8,b'bad',-1); check('wrong_domain',7,(ZERO,*p[1:]),-1); check('wrong_predecessor',7,(d,1,ZERO,p[3]),-1); check('wrong_ordinal',7,(d,2,G,p[3]),-1); check('duplicate_keys',2,[keys[0]]*3,-1); check('wrong_custodian',4,Ed25519PrivateKey.generate().public_key(),-1); check('missing_database',0,Path(t)/'missing',0); check('missing_proposal',7,None,0)
        assert db.read_bytes()==before
    print(json.dumps(dict(cases=cases,checks=len(cases)+1,read_only=True),sort_keys=True))
if __name__=='__main__': run()
