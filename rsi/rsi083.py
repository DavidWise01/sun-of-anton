"""RSI083: bounded ordered conflict archive; trusted pin is caller supplied."""
import hashlib, tempfile, sqlite3
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from rsi081 import msg, pack, verify
CAP=1024
G=hashlib.sha256(b'RSI083/GENESIS').digest()
def step(n,prior,e):
    return hashlib.sha256(b'RSI083/STEP\0'+n.to_bytes(8,'big')+prior+e).digest()
def init(p):
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE archive(n INTEGER PRIMARY KEY,e BLOB UNIQUE NOT NULL,h BLOB NOT NULL)')
def scan(c,enrolled):
    rows=c.execute('SELECT n,e,h FROM archive ORDER BY n LIMIT ?', (CAP+1,)).fetchall()
    if len(rows)>CAP: raise ValueError('capacity')
    heads=[G]; seen=set()
    for i,(n,e,h) in enumerate(rows,1):
        if n!=i or e in seen or not verify(e,enrolled) or h!=step(i,heads[-1],e): raise ValueError('chain')
        seen.add(e); heads.append(h)
    return heads,seen
def classify(heads,pin):
    if pin is None: return 'HOLD_NO_PIN'
    n,h=pin
    if type(n)!=int or not 0<=n<=CAP or type(h)!=bytes or len(h)!=32: return 'REJECT_PIN'
    if n>=len(heads): return 'REJECT_ROLLBACK'
    if heads[n]!=h: return 'REJECT_FORK'
    return 'MATCH' if n==len(heads)-1 else 'HOLD_SUFFIX'
def inspect(p,enrolled,pin):
    try:
        with sqlite3.connect(Path(p).resolve().as_uri()+'?mode=ro',uri=True) as c:
            return classify(scan(c,enrolled)[0],pin)
    except (ValueError,sqlite3.Error,TypeError): return 'HOLD_CORRUPT'
def append(p,enrolled,pin,e):
    if not verify(e,enrolled): return 'REJECT_EVIDENCE'
    c=sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,isolation_level=None)
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        heads,seen=scan(c,enrolled); state=classify(heads,pin)
        if state!='MATCH': return state
        if e in seen: return 'DUPLICATE'
        n=len(heads)
        if n>CAP: return 'HOLD_CAPACITY'
        h=step(n,heads[-1],e); c.execute('INSERT INTO archive VALUES(?,?,?)',(n,e,h)); c.execute('COMMIT')
        return (n,h)
    finally: c.close()
def run():
    k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw); d=bytes(32); enrolled={(d,w)}
    def evidence(n,b=1):
        a=bytes(32); b=bytes([b])*32
        return pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b)))
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'live.db'; init(p); pins=[(0,G)]; paths=[]
        for n in range(14):
            if n: pins.append(append(p,enrolled,pins[-1],evidence(n)))
            snap=Path(t)/f'{n}.db'
            with sqlite3.connect(p) as a, sqlite3.connect(snap) as b: a.backup(b)
            paths.append(snap)
        counts={}
        for n in range(14):
            for m in range(14):
                want='MATCH' if n==m else 'REJECT_ROLLBACK' if m<n else 'HOLD_SUFFIX'
                got=inspect(paths[m],enrolled,pins[n]); assert got==want,(n,m,got); counts[got]=counts.get(got,0)+1
        assert append(p,enrolled,pins[-1],evidence(13))=='DUPLICATE'
        assert append(p,enrolled,pins[12],evidence(14))=='HOLD_SUFFIX'
        assert inspect(p,enrolled,None)=='HOLD_NO_PIN'
        assert inspect(p,enrolled,(13,bytes(32)))=='REJECT_FORK'
        assert append(p,enrolled,pins[-1],bytes(271))=='REJECT_EVIDENCE'
        with sqlite3.connect(p) as c: c.execute('UPDATE archive SET h=? WHERE n=4',(bytes(32),))
        assert inspect(p,enrolled,pins[-1])=='HOLD_CORRUPT'
        print(counts); print('PASS: 196 snapshot/pin comparisons, 6 additional controls, 13 signed receipt appends')
if __name__=='__main__': run()
