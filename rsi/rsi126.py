"""Read-only cross-store recovery classification for local fixtures."""
from rsi116 import *
from contextlib import closing

def assess(p,db,keys,d,cust,pin):
    if pin is None: return 'HOLD_NO_PIN'
    if type(pin) is not tuple or len(pin)!=2 or type(pin[0]) is not int or not 0<=pin[0]<=1024 or type(pin[1]) is not bytes or len(pin[1])!=32: return 'REJECT_PIN'
    try:
        with closing(sqlite3.connect(Path(p).resolve().as_uri()+'?mode=ro',uri=True)) as c:
            rows=read(c,d,cust)
        state=classify(db,keys,d,cust,rows,pin)
        if state not in ('HOLD_DATABASE_BEHIND','HOLD_SUFFIX','MATCH'): return state
        local=heads(db,keys,d)
        if any(r[47:79]!=h for r,h in zip(rows,local)): return 'REJECT_BINDING'
        return state
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI126').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); copies=[]; stores=[]; pins=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED'); pin=(n,sha256(r).digest()); pins.append(pin)
            for source,arr,label in [(db,copies,'o'),(p,stores,'c')]:
                q=Path(t)/(label+str(n))
                with closing(sqlite3.connect(source)) as a,closing(sqlite3.connect(q)) as b: a.backup(b)
                arr.append(q)
        for i,q in enumerate(copies):
            for j,s in enumerate(stores):
                check(assess(s,q,keys,d,pub,pins[j]),'MATCH' if i==j else 'HOLD_DATABASE_BEHIND' if i<j else 'HOLD_SUFFIX')
        check(assess(stores[0],db,keys,d,pub,pins[-1]),'REJECT_ROLLBACK')
        check(assess(p,db,keys,d,pub,None),'HOLD_NO_PIN')
        check(assess(p,db,keys,d,pub,(-1,ZERO)),'REJECT_PIN')
        q=copies[0]
        with sqlite3.connect(q) as c: c.execute('DELETE FROM history')
        e=sha256(b'alternate').digest(); obs=[issue(k,d,0,e,1) for k in priv]
        check(retain(q,keys,d,0,e,1,obs),'RETAINED')
        check(assess(p,q,keys,d,pub,pin),'REJECT_BINDING')
        before=(p.read_bytes(),db.read_bytes()); check(assess(p,db,keys,d,pub,pin),'MATCH'); assert before==(p.read_bytes(),db.read_bytes())
    return dict(checks=sum(counts.values())+1,results=counts,read_only_assertions=1)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
