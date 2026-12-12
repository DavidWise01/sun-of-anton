"""RSI081: canonical signed equivocation evidence and local append-only archive."""
import hashlib, sqlite3, tempfile
from pathlib import Path
from itertools import product
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from cryptography.exceptions import InvalidSignature
from concurrent.futures import ThreadPoolExecutor

TAG=b'RSI081\0'
def msg(d,n,h):
    if len(d)!=32 or len(h)!=32 or type(n)!=int or not 0<=n<=1024: raise ValueError('format')
    return b'RSI080\0'+d+n.to_bytes(8,'big')+h

def pack(d,w,n,a,sa,b,sb):
    if not all(type(x)==bytes for x in (d,w,a,sa,b,sb)) or len(w)!=32 or len(sa)!=64 or len(sb)!=64 or a==b: raise ValueError('format')
    msg(d,n,a); msg(d,n,b)
    if a>b: a,sa,b,sb=b,sb,a,sa
    return TAG+d+w+n.to_bytes(8,'big')+a+sa+b+sb

def verify(e,enrolled):
    if type(e)!=bytes or len(e)!=271 or e[:7]!=TAG: return False
    d,w,n=e[7:39],e[39:71],int.from_bytes(e[71:79],'big')
    a,sa,b,sb=e[79:111],e[111:175],e[175:207],e[207:271]
    if (d,w) not in enrolled or a>=b: return False
    try:
        k=Ed25519PublicKey.from_public_bytes(w)
        k.verify(sa,msg(d,n,a)); k.verify(sb,msg(d,n,b)); return True
    except (ValueError,InvalidSignature): return False

def retain(p,e,enrolled):
    if not verify(e,enrolled): return 'REJECT'
    h=hashlib.sha256(e).digest()
    with sqlite3.connect(p,timeout=15) as c:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        old=c.execute('SELECT evidence FROM conflicts WHERE digest=?',(h,)).fetchone()
        if old: return 'DUPLICATE' if old[0]==e else 'HOLD_COLLISION'
        c.execute('INSERT INTO conflicts VALUES(?,?)',(h,e)); return 'NEW'

def run():
    d=bytes(32); keys=[Ed25519PrivateKey.generate() for _ in range(3)]
    ws=[k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw) for k in keys]; enrolled={(d,w) for w in ws}
    count=0; mutations=0
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'conflicts.db'
        with sqlite3.connect(p) as c: c.execute('CREATE TABLE conflicts(digest BLOB PRIMARY KEY,evidence BLOB NOT NULL)')
        for k,w in zip(keys,ws):
            for n in range(14):
                a,b=bytes([1])*32,bytes([2])*32; sa,sb=k.sign(msg(d,n,a)),k.sign(msg(d,n,b))
                e=pack(d,w,n,a,sa,b,sb)
                assert verify(e,enrolled); assert pack(d,w,n,b,sb,a,sa)==e
                assert retain(p,e,enrolled)=='NEW'; assert retain(p,e,enrolled)=='DUPLICATE'; count+=4
                for i in range(len(e)*8):
                    m=bytearray(e); m[i//8]^=1<<(i%8); assert not verify(bytes(m),enrolled); mutations+=1
        k,w=keys[0],ws[0]; n=14; a,b=bytes([1])*32,bytes([2])*32
        e=pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b)))
        with ThreadPoolExecutor(max_workers=8) as ex: results=list(ex.map(lambda _:retain(p,e,enrolled),range(8)))
        assert results.count('NEW')==1 and results.count('DUPLICATE')==7
        with sqlite3.connect(p) as c: rows=c.execute('SELECT digest,evidence FROM conflicts').fetchall()
        assert len(rows)==43 and all(hashlib.sha256(e).digest()==h and verify(e,enrolled) for h,e in rows)
        assert not verify(e[:-1],enrolled); assert not verify(e+b'\0',enrolled); assert not verify(e,set())
        print(f'PASS: {count} base assertions; {mutations} bit mutations; 8 concurrent observations; 43 exact readback records; 3 negative controls')
if __name__=='__main__': run()
