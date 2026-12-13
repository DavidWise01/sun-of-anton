"""Local fixture custody persistence; separate trusted pin required for rollback detection."""
from rsi115 import *

def create(p,d,cust):
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE enrollment(d BLOB,k BLOB)')
        c.execute('INSERT INTO enrollment VALUES(?,?)',(d,raw(cust)))
        c.execute('CREATE TABLE anchors(n INTEGER PRIMARY KEY,r BLOB NOT NULL)')

def read(c,d,cust):
    if c.execute('SELECT d,k FROM enrollment').fetchall()!=[(d,raw(cust))]: raise ValueError('enrollment')
    rows=c.execute('SELECT n,r FROM anchors ORDER BY n LIMIT 1026').fetchall()
    if len(rows)>1025 or any(n!=i for i,(n,r) in enumerate(rows)): raise ValueError('inventory')
    return [r for n,r in rows]

def retain_anchor(p,db,keys,d,cust,pin,r):
    try:
        with sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True) as c:
            c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
            rows=read(c,d,cust)
            if not rows:
                if pin!=(-1,ZERO): return 'HOLD_GENESIS'
            elif pin!=(len(rows)-1,sha256(rows[-1]).digest()): return 'HOLD_PIN'
            if r in rows: return 'DUPLICATE'
            if len(rows)>=1025: return 'HOLD_CAPACITY'
            state=classify(db,keys,d,cust,rows+[r],(len(rows),sha256(r).digest()))
            if state!='MATCH': return state
            c.execute('INSERT INTO anchors VALUES(?,?)',(len(rows),r))
            return 'RETAINED'
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI116').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO)
        for n in range(9):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); bad=issue_anchor(cust,d,n,ZERO,pin[1])
            check(retain_anchor(p,db,keys,d,pub,pin,bad),'REJECT_BINDING')
            check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED')
            check(retain_anchor(p,db,keys,d,pub,pin,r),'HOLD_PIN'); pin=(n,sha256(r).digest())
            check(retain_anchor(p,db,keys,d,pub,pin,r),'DUPLICATE')
            with sqlite3.connect(p) as c: rows=read(c,d,pub)
            check(classify(db,keys,d,pub,rows,pin),'MATCH')
        check(retain_anchor(p,db,keys,d,Ed25519PrivateKey.generate().public_key(),pin,r),'HOLD_CORRUPT')
    return dict(checks=sum(counts.values()),results=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
