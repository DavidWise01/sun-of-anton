"""Bind signed custodian lineage to verified consumed SQLite history."""
from rsi094 import snapshot, setup, consume, append, encode, raw, G, msg, pack
from rsi095 import issue, verify, digest, ZERO
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
from pathlib import Path
import sqlite3, tempfile, json

def integrated(p,d,keys,enrolled,rows,custodian,pin):
    state=verify(rows,custodian,d,pin)
    if state not in ('MATCH','HOLD_SUFFIX'): return state
    try: local=snapshot(p,d,keys,enrolled)
    except (ValueError,TypeError,sqlite3.Error,InvalidSignature): return 'HOLD_CORRUPT'
    if len(local)<len(rows): return 'HOLD_DATABASE_BEHIND'
    for i,r in enumerate(rows):
        if (d,i,r[47:79],r[79:111])!=local[i]: return 'REJECT_BINDING'
    return 'MATCH' if state=='MATCH' and len(local)==len(rows) else 'HOLD_SUFFIX'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=digest(b'RSI096'); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'live'; setup(p,d,keys); rows=[]; copies=[]
        for n in range(10):
            if n:
                a,b=bytes(32),bytes([1])*32; old=snapshot(p,d,keys,enrolled)[-1][2]
                e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
                _,h=append(p,enrolled,(n-1,old),e); proposal=(d,n,old,h)
                assert consume(p,enrolled,keys,proposal,{i:k.sign(encode(*proposal)) for i,k in enumerate(priv)})=='CONSUMED'
            _,_,h,c=snapshot(p,d,keys,enrolled)[-1]; rows.append(issue(cust,d,n,h,c,digest(rows[-1]) if rows else ZERO))
            q=Path(t)/str(n)
            with sqlite3.connect(p) as a,sqlite3.connect(q) as b: a.backup(b)
            copies.append(q)
        counts={}
        for i,q in enumerate(copies):
            for j in range(10):
                got=integrated(q,d,keys,enrolled,rows[:j+1],pub,(j,digest(rows[j])))
                assert got==('MATCH' if i==j else 'HOLD_DATABASE_BEHIND' if i<j else 'HOLD_SUFFIX'),(i,j,got)
                counts[got]=counts.get(got,0)+1
        controls=0
        def check(rs,pin,want,key=pub):
            nonlocal controls
            assert integrated(p,d,keys,enrolled,rs,key,pin)==want; controls+=1
        pin=(9,digest(rows[-1])); check(rows,None,'HOLD_NO_PIN'); check(rows,pin,'REJECT_SIGNATURE',Ed25519PrivateKey.generate().public_key()); check(rows[:-1],pin,'REJECT_ROLLBACK'); check(rows,(4,digest(rows[4])),'HOLD_SUFFIX')
        for field in (2,3):
            vals=list(snapshot(p,d,keys,enrolled)[-1]); vals[field]=ZERO
            bad=rows[:-1]+[issue(cust,*vals,digest(rows[-2]))]
            check(bad,(9,digest(bad[-1])),'REJECT_BINDING'); check(bad,pin,'REJECT_FORK')
        with sqlite3.connect(p) as c: c.execute('UPDATE consumed SET sigs=? WHERE n=1',(bytes(192),))
        check(rows,pin,'HOLD_CORRUPT')
    print(json.dumps(dict(matrix=counts,additional_controls=controls,total=100+controls),sort_keys=True))
if __name__=='__main__': run()
