"""Bounded local witness registry; external rollback protection is not provided."""
import sqlite3, tempfile, hashlib
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from concurrent.futures import ThreadPoolExecutor

def msg(d,n,h):
    if len(d)!=32 or len(h)!=32 or type(n)!=int or not 0<=n<=1024: raise ValueError('format')
    return b'RSI080\0'+d+n.to_bytes(8,'big')+h

def init(p):
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE IF NOT EXISTS claims(d BLOB,w BLOB,n INTEGER,h BLOB,s BLOB,PRIMARY KEY(d,w,n))')

def observe(p,keys,w,d,n,h,s):
    if w not in keys: return 'UNKNOWN'
    try: keys[w].verify(s,msg(d,n,h))
    except (InvalidSignature,ValueError,TypeError): return 'INVALID'
    with sqlite3.connect(p,timeout=15) as c:
        c.execute('PRAGMA synchronous=FULL')
        c.execute('BEGIN IMMEDIATE')
        old=c.execute('SELECT h,s FROM claims WHERE d=? AND w=? AND n=?',(d,w,n)).fetchone()
        if old:
            try: keys[w].verify(old[1],msg(d,n,old[0]))
            except (InvalidSignature,ValueError,TypeError): return 'CORRUPT'
            return 'DUPLICATE' if old[0]==h else 'CONFLICT'
        c.execute('INSERT INTO claims VALUES(?,?,?,?,?)',(d,w,n,h,s))
        return 'NEW'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    ids=[k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw) for k in priv]
    keys=dict(zip(ids,[k.public_key() for k in priv])); d=bytes(32); h=bytes([1])*32; other=bytes([2])*32
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'registry.db'; init(p); count=0
        for i,w in enumerate(ids):
            for n in range(14):
                s=priv[i].sign(msg(d,n,h)); bad=priv[i].sign(msg(d,n,other))
                for v,sig,want in [(h,s,'NEW'),(h,s,'DUPLICATE'),(other,bad,'CONFLICT'),(other,s,'INVALID')]:
                    assert observe(p,keys,w,d,n,v,sig)==want; count+=1
        w=ids[0]; n=14; s=priv[0].sign(msg(d,n,h))
        with ThreadPoolExecutor(max_workers=8) as ex: results=list(ex.map(lambda _:observe(p,keys,w,d,n,h,s),range(8)))
        assert results.count('NEW')==1 and results.count('DUPLICATE')==7
        assert observe(p,keys,b'unknown',d,n,h,s)=='UNKNOWN'
        d2=bytes([3])*32; assert observe(p,keys,w,d2,n,h,priv[0].sign(msg(d2,n,h)))=='NEW'
        with sqlite3.connect(p) as c: assert c.execute('SELECT count(*) FROM claims').fetchone()[0]==44; c.execute('UPDATE claims SET s=? WHERE d=? AND w=? AND n=?',(bytes(64),d,w,n))
        assert observe(p,keys,w,d,n,h,s)=='CORRUPT'
        print(f'PASS: {count} sequential observations, 8 concurrent observations, 4 additional checks; 44 retained rows before tampering')
if __name__=='__main__': run()
