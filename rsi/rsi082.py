"""RSI082: atomic local observation and bounded conflict retention."""
import hashlib, os, sqlite3, tempfile, multiprocessing as mp
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from cryptography.exceptions import InvalidSignature
from rsi081 import msg, pack, verify
CAP=1024

def init(p):
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE claims(d BLOB,w BLOB,n INTEGER,h BLOB,s BLOB,PRIMARY KEY(d,w,n))')
        c.execute('CREATE TABLE conflicts(digest BLOB PRIMARY KEY,evidence BLOB NOT NULL)')

def observe(p,enrolled,d,w,n,h,s,crash=False):
    if (d,w) not in enrolled: return 'UNKNOWN'
    try:
        k=Ed25519PublicKey.from_public_bytes(w); k.verify(s,msg(d,n,h))
    except (ValueError,TypeError,InvalidSignature): return 'INVALID'
    c=sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,timeout=15,isolation_level=None)
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        old=c.execute('SELECT h,s FROM claims WHERE d=? AND w=? AND n=?',(d,w,n)).fetchone()
        if not old:
            c.execute('INSERT INTO claims VALUES(?,?,?,?,?)',(d,w,n,h,s)); result='NEW'
        else:
            try: k.verify(old[1],msg(d,n,old[0]))
            except (ValueError,TypeError,InvalidSignature): return 'CORRUPT'
            if old[0]==h: return 'DUPLICATE'
            e=pack(d,w,n,old[0],old[1],h,s)
            if not verify(e,enrolled): return 'CORRUPT'
            digest=hashlib.sha256(e).digest()
            prior=c.execute('SELECT evidence FROM conflicts WHERE digest=?',(digest,)).fetchone()
            if prior: return 'CONFLICT_DUPLICATE' if prior[0]==e else 'HOLD_COLLISION'
            if c.execute('SELECT count(*) FROM conflicts').fetchone()[0]>=CAP: return 'HOLD_CAPACITY'
            c.execute('INSERT INTO conflicts VALUES(?,?)',(digest,e)); result='CONFLICT_RETAINED'
        if crash: os._exit(82)
        c.execute('COMMIT'); return result
    finally: c.close()

def run():
    k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw); d=bytes(32); enrolled={(d,w)}
    a=bytes(32); b=bytes([1])*32
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'atomic.db'; init(p)
        def args(n,h): return (p,enrolled,d,w,n,h,k.sign(msg(d,n,h)))
        for n in range(CAP):
            assert observe(*args(n,a))=='NEW'
            if n==0:
                child=mp.Process(target=observe,args=(*args(n,b),True)); child.start(); child.join(); assert child.exitcode==82
                with sqlite3.connect(p) as c: assert c.execute('SELECT count(*) FROM conflicts').fetchone()[0]==0
                with ThreadPoolExecutor(max_workers=8) as pool: results=list(pool.map(lambda _:observe(*args(0,b)),range(8)))
                assert results.count('CONFLICT_RETAINED')==1 and results.count('CONFLICT_DUPLICATE')==7
            else: assert observe(*args(n,b))=='CONFLICT_RETAINED'
        assert observe(*args(CAP,a))=='NEW'
        assert observe(*args(CAP,b))=='HOLD_CAPACITY'
        assert observe(*args(0,b))=='CONFLICT_DUPLICATE'
        assert observe(*args(0,a))=='DUPLICATE'
        assert observe(p,enrolled,d,w,0,b,k.sign(msg(d,0,a)))=='INVALID'
        with sqlite3.connect(p) as c:
            claims=c.execute('SELECT n,h,s FROM claims').fetchall(); rows=c.execute('SELECT digest,evidence FROM conflicts').fetchall()
        assert len(claims)==1025 and all(h==a for n,h,s in claims)
        for n,h,s in claims: k.public_key().verify(s,msg(d,n,h))
        assert len(rows)==CAP
        for h,e in rows: assert hashlib.sha256(e).digest()==h and verify(e,enrolled)
        print('PASS: 1025 original claims, 1024 retained conflicts, 7 concurrent duplicates, interrupted insert rollback, full-capacity rejection, duplicate recognition, invalid signature rejection, 1025 original and 1024 evidence readbacks')
if __name__=='__main__': run()
