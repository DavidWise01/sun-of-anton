"""Local custody admission regression, with fresh duplicate verification."""
from rsi116 import *

def admit(p,db,keys,d,cust,pin,r):
    try:
        with sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True) as c:
            c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
            rows=read(c,d,cust)
            expected=(len(rows)-1,sha256(rows[-1]).digest() if rows else ZERO)
            if pin!=expected: return 'HOLD_PIN'
            if r in rows:
                state=classify(db,keys,d,cust,rows,pin)
                return 'VERIFIED_DUPLICATE' if state=='MATCH' else state
            if len(rows)>=1025: return 'HOLD_CAPACITY'
            state=classify(db,keys,d,cust,rows+[r],(len(rows),sha256(r).digest()))
            if state!='MATCH': return state
            c.execute('INSERT INTO anchors VALUES(?,?)',(len(rows),r))
            return 'RETAINED'
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI120R4').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO)
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1])
            check(admit(p,db,keys,d,pub,pin,r),'RETAINED')
            check(admit(p,db,keys,d,pub,pin,r),'HOLD_PIN')
            pin=(n,sha256(r).digest()); check(admit(p,db,keys,d,pub,pin,r),'VERIFIED_DUPLICATE')
        before=p.read_bytes()
        with sqlite3.connect(db) as c: c.execute('UPDATE history SET records=? WHERE n=0',(bytes(528),))
        check(retain_anchor(p,db,keys,d,pub,pin,r),'DUPLICATE')
        check(admit(p,db,keys,d,pub,pin,r),'HOLD_CORRUPT')
        assert p.read_bytes()==before
    return dict(checks=sum(counts.values())+1,results=counts,inventory_assertions=1)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
