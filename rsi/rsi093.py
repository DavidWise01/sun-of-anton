"""Single-store atomic succession; no external rollback protection."""
import sqlite3, tempfile, os, multiprocessing as mp, json
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
from rsi092 import encode, raw
from rsi083 import G, init, append, scan
from rsi081 import msg, pack

def setup(p,d,keys):
    init(p)
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE anchor(id INTEGER PRIMARY KEY CHECK(id=1),d BLOB,n INTEGER,h BLOB,keys BLOB)')
        c.execute('CREATE TABLE consumed(n INTEGER PRIMARY KEY,message BLOB,sigs BLOB)')
        c.execute('INSERT INTO anchor VALUES(1,?,?,?,?)',(d,0,G,b''.join(map(raw,keys))))

def consume(p,enrolled,keys,proposal,sigs,crash=False):
    d,n,old,new=proposal
    try: m=encode(*proposal)
    except (ValueError,TypeError): return 'REJECT_FORMAT'
    if len(keys)!=3 or len(set(map(raw,keys)))!=3: return 'REJECT_KEYS'
    if set(sigs)!={0,1,2}: return 'HOLD_QUORUM'
    try:
        for i in range(3): keys[i].verify(sigs[i],m)
    except (InvalidSignature,ValueError,TypeError): return 'REJECT_SIGNATURE'
    c=sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,isolation_level=None,timeout=15)
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        rd,rn,rh,rk=c.execute('SELECT d,n,h,keys FROM anchor WHERE id=1').fetchone()
        if rk!=b''.join(map(raw,keys)) or rd!=d: return 'REJECT_ENROLLMENT'
        heads,_=scan(c,enrolled)
        receipts=c.execute('SELECT n,message,sigs FROM consumed ORDER BY n').fetchall()
        if len(receipts)!=rn or not 0<=rn<len(heads) or heads[rn]!=rh: return 'HOLD_HISTORY'
        for i,(j,mm,ss) in enumerate(receipts,1):
            if j!=i or mm!=encode(d,i,heads[i-1],heads[i]) or len(ss)!=192: return 'HOLD_HISTORY'
            try:
                for z in range(3): keys[z].verify(ss[z*64:(z+1)*64],mm)
            except InvalidSignature: return 'HOLD_HISTORY'
        if n!=rn+1 or old!=rh: return 'REJECT_REPLAY_OR_STALE'
        if len(heads)!=n+1 or heads[n]!=new: return 'HOLD_ARCHIVE'
        c.execute('INSERT INTO consumed VALUES(?,?,?)',(n,m,b''.join(sigs[i] for i in range(3))))
        c.execute('UPDATE anchor SET n=?,h=? WHERE id=1',(n,new))
        if crash: os._exit(93)
        c.execute('COMMIT'); return 'CONSUMED'
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'
    finally: c.close()

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; d=bytes(32); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'db'; setup(p,d,keys); pin=(0,G)
        for n in (1,2):
            a,b=bytes(32),bytes([1])*32; e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            nn,h=append(p,enrolled,pin,e); proposal=(d,nn,pin[1],h); sigs={i:k.sign(encode(*proposal)) for i,k in enumerate(priv)}; args=(p,enrolled,keys,proposal,sigs)
            child=mp.Process(target=consume,args=(*args,True)); child.start(); child.join(); assert child.exitcode==93
            with sqlite3.connect(p) as c: assert c.execute('SELECT n,h FROM anchor').fetchone()==pin and c.execute('SELECT count(*) FROM consumed').fetchone()[0]==n-1
            with ThreadPoolExecutor(max_workers=8) as ex: results=list(ex.map(lambda _:consume(*args),range(8)))
            assert results.count('CONSUMED')==1 and results.count('REJECT_REPLAY_OR_STALE')==7
            assert consume(*args)=='REJECT_REPLAY_OR_STALE'
            pin=(nn,h)
        with sqlite3.connect(p) as c: assert c.execute('SELECT n,h FROM anchor').fetchone()==pin and c.execute('SELECT count(*) FROM consumed').fetchone()[0]==2; c.execute('UPDATE consumed SET sigs=? WHERE n=1',(bytes(192),))
        assert consume(*args)=='HOLD_HISTORY'
    print(json.dumps(dict(committed=2,concurrent_attempts=16,concurrent_rejections=14,crash_rollbacks=2,replays=2,tamper_rejections=1)))
if __name__=='__main__': run()
