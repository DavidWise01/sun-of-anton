"""Local cross-store writer exclusion; cooperating SQLite writers only."""
from rsi120r4 import *

def guarded(p,db,keys,d,cust,pin,r):
    try:
        with sqlite3.connect(Path(db).resolve().as_uri()+'?mode=rw',uri=True,timeout=0.2) as lock:
            lock.execute('BEGIN IMMEDIATE')
            return admit(p,db,keys,d,cust,pin,r)
    except sqlite3.Error:
        return 'HOLD_ORIGINAL_BUSY'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI123').digest(); counts={}
    def check(got,want,label):
        assert got==want,(label,got,want)
        counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO)
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); before=p.read_bytes()
            with sqlite3.connect(db) as writer:
                writer.execute('BEGIN IMMEDIATE')
                check(guarded(p,db,keys,d,pub,pin,r),'HOLD_ORIGINAL_BUSY','busy')
                check(p.read_bytes(),before,'unchanged')
            check(guarded(p,db,keys,d,pub,pin,r),'RETAINED','admission')
            pin=(n,sha256(r).digest())
            check(guarded(p,db,keys,d,pub,pin,r),'VERIFIED_DUPLICATE','recovery')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
