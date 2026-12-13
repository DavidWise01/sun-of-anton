"""Read-only verification of recovered local custody records."""
from rsi116 import *

def recover(p,db,keys,d,cust,pin,r):
    try:
        with sqlite3.connect(Path(p).resolve().as_uri()+'?mode=ro',uri=True) as c:
            rows=read(c,d,cust)
        state=classify(db,keys,d,cust,rows,pin)
        if state!='MATCH': return state
        return 'VERIFIED_DUPLICATE' if r in rows else 'HOLD_UNKNOWN'
    except (sqlite3.Error,ValueError,TypeError,IndexError): return 'HOLD_CORRUPT'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI117').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); anchors=[]
        for n in range(9):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED'); anchors.append(r); pin=(n,sha256(r).digest())
            for a in anchors: check(recover(p,db,keys,d,pub,pin,a),'VERIFIED_DUPLICATE')
            check(recover(p,db,keys,d,pub,pin,b'unknown'),'HOLD_UNKNOWN')
        before=p.read_bytes(); check(recover(p,db,keys,d,pub,pin,anchors[0]),'VERIFIED_DUPLICATE'); assert before==p.read_bytes()
        with sqlite3.connect(db) as c: c.execute('UPDATE history SET records=? WHERE n=0',(bytes(528),))
        check(recover(p,db,keys,d,pub,pin,anchors[-1]),'HOLD_CORRUPT')
    return dict(checks=sum(counts.values())+1,results=counts,read_only_assertions=1)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
