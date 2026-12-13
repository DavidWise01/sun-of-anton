"""Read-only consumption checkpoint verification; caller must retain trusted pin."""
import hashlib, sqlite3, tempfile, json
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
from rsi093 import setup, consume
from rsi092 import encode, raw
from rsi083 import G, append, scan
from rsi081 import msg, pack

def snapshot(p,d,keys,enrolled):
    if len(keys)!=3 or len(set(map(raw,keys)))!=3: raise ValueError('keys')
    with sqlite3.connect(Path(p).resolve().as_uri()+'?mode=ro',uri=True) as c:
        c.execute('BEGIN')
        rd,n,h,rk=c.execute('SELECT d,n,h,keys FROM anchor WHERE id=1').fetchone()
        if rd!=d or rk!=b''.join(map(raw,keys)): raise ValueError('enrollment')
        heads,_=scan(c,enrolled)
        rows=c.execute('SELECT n,message,sigs FROM consumed ORDER BY n').fetchall()
        if not 0<=n<len(heads) or heads[n]!=h or len(rows)!=n: raise ValueError('history')
        chain=[hashlib.sha256(b'RSI094/GENESIS'+d+rk).digest()]
        for i,(j,m,s) in enumerate(rows,1):
            if j!=i or m!=encode(d,i,heads[i-1],heads[i]) or len(s)!=192: raise ValueError('receipt')
            for z in range(3): keys[z].verify(s[z*64:(z+1)*64],m)
            chain.append(hashlib.sha256(b'RSI094/STEP'+chain[-1]+m+s).digest())
        return [(d,i,heads[i],chain[i]) for i in range(n+1)]

def classify(p,d,keys,enrolled,pin):
    if pin is None: return 'HOLD_NO_PIN'
    if type(pin)!=tuple or len(pin)!=4: return 'REJECT_PIN'
    pd,n,h,ch=pin
    if pd!=d or type(n)!=int or n<0 or any(type(x)!=bytes or len(x)!=32 for x in (h,ch)): return 'REJECT_PIN'
    try: pins=snapshot(p,d,keys,enrolled)
    except (ValueError,TypeError,sqlite3.Error,InvalidSignature): return 'HOLD_CORRUPT'
    if n>=len(pins): return 'REJECT_ROLLBACK'
    if pins[n]!=pin: return 'REJECT_FORK'
    return 'MATCH' if n==len(pins)-1 else 'HOLD_SUFFIX'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]
    d=bytes(32); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'live.db'; setup(p,d,keys); copies=[]; pins=[]
        def save(n):
            q=Path(t)/f'copy{n}.db'
            with sqlite3.connect(p) as a, sqlite3.connect(q) as b: a.backup(b)
            copies.append(q); pins.append(snapshot(p,d,keys,enrolled)[-1])
        save(0)
        for n in range(1,10):
            a,b=bytes(32),bytes([1])*32
            e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            _,h=append(p,enrolled,(n-1,pins[-1][2]),e)
            proposal=(d,n,pins[-1][2],h); sigs={i:k.sign(encode(*proposal)) for i,k in enumerate(priv)}
            assert consume(p,enrolled,keys,proposal,sigs)=='CONSUMED'; save(n)
        counts={}
        for i,q in enumerate(copies):
            for j,pin in enumerate(pins):
                got=classify(q,d,keys,enrolled,pin); want='MATCH' if i==j else 'REJECT_ROLLBACK' if i<j else 'HOLD_SUFFIX'
                assert got==want; counts[got]=counts.get(got,0)+1
        pin=pins[-1]
        assert classify(p,d,keys,enrolled,None)=='HOLD_NO_PIN'
        for field in (2,3):
            bad=list(pin); x=bad[field]; bad[field]=bytes([x[0]^1])+x[1:]
            assert classify(p,d,keys,enrolled,tuple(bad))=='REJECT_FORK'
        with sqlite3.connect(p) as c: c.execute('UPDATE consumed SET sigs=? WHERE n=1',(bytes(192),))
        assert classify(p,d,keys,enrolled,pin)=='HOLD_CORRUPT'
    print(json.dumps(dict(matrix=counts,additional_controls=4,total=104),sort_keys=True))
if __name__=='__main__': run()
