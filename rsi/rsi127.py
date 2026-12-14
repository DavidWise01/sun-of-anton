"""Read-only recovery inventory for static local snapshots."""
from rsi126 import *
from rsi112 import inspect

def inventory(p,db,keys,d,cust,pin):
    state=assess(p,db,keys,d,cust,pin)
    if state not in ('MATCH','HOLD_SUFFIX','HOLD_DATABASE_BEHIND'): return state,[]
    with closing(sqlite3.connect(Path(p).resolve().as_uri()+'?mode=ro',uri=True)) as c: anchors=read(c,d,cust)
    local=heads(db,keys,d)
    if pin[0]!=len(anchors)-1: return 'HOLD_STALE_PIN',[]
    if state=='HOLD_DATABASE_BEHIND': return state,[(i,anchors[i][47:79].hex()) for i in range(len(local),len(anchors))]
    if state=='HOLD_SUFFIX': return state,[(i,local[i].hex()) for i in range(len(anchors),len(local))]
    return state,[]

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI127').digest(); counts={}
    def check(got,want,label):
        assert got==want,(label,got,want); counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); originals=[]; stores=[]; pins=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED','anchor'); pin=(n,sha256(r).digest()); pins.append(pin)
            for source,arr,label in [(db,originals,'o'),(p,stores,'c')]:
                q=Path(t)/(label+str(n))
                with closing(sqlite3.connect(source)) as a,closing(sqlite3.connect(q)) as b: a.backup(b)
                arr.append(q)
        chain=heads(db,keys,d)
        for i,q in enumerate(originals):
            for j,s in enumerate(stores):
                before=(q.read_bytes(),s.read_bytes())
                state='MATCH' if i==j else 'HOLD_DATABASE_BEHIND' if i<j else 'HOLD_SUFFIX'
                check(inventory(s,q,keys,d,pub,pins[j]),(state,[(k,chain[k].hex()) for k in range(min(i,j)+1,max(i,j)+1)]),'inventory')
                check((q.read_bytes(),s.read_bytes()),before,'unchanged')
        check(inventory(p,db,keys,d,pub,None),('HOLD_NO_PIN',[]),'missing_pin')
        check(inventory(p,db,keys,d,pub,pins[0]),('HOLD_STALE_PIN',[]),'stale_pin')
        check(inventory(stores[0],db,keys,d,pub,pins[-1]),('REJECT_ROLLBACK',[]),'rollback')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
