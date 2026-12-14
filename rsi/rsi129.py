"""Read-only recovery binding for static local snapshots."""
from rsi127 import *
from rsi128 import qualify

def bound(p,db,keys,d,cust,pin,rows):
    try:
        state,items=inventory(p,db,keys,d,cust,pin)
        if state!='HOLD_DATABASE_BEHIND': return state if state!='MATCH' else 'HOLD_NOT_NEEDED'
        local=heads(db,keys,d)
        start=len(local)
        if not items or [i for i,h in items]!=list(range(start,start+len(items))): return 'HOLD_INVENTORY'
        prior=local[-1] if local else sha256(b'RSI113/genesis'+d+b''.join(sorted(keys))).digest()
        return qualify(keys,d,start,prior,[bytes.fromhex(h) for i,h in items],rows)
    except (ValueError,TypeError,IndexError,sqlite3.Error): return 'HOLD_CORRUPT'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI129').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); copies=[]; pins=[]; records=[]
        for n in range(4):
            q=Path(t)/str(n)
            with closing(sqlite3.connect(db)) as a,closing(sqlite3.connect(q)) as b: a.backup(b)
            copies.append(q)
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED'); records.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED'); pin=(n,sha256(r).digest()); pins.append(pin)
        for i,q in enumerate(copies):
            a=records[i:]; before=(q.read_bytes(),p.read_bytes())
            check(bound(p,q,keys,d,pub,pin,a),'QUALIFIED')
            check(bound(p,q,keys,d,pub,pin,a[:-1]),'HOLD_INCOMPLETE')
            n,e,v,b=a[0]; alt=b''.join(sorted(issue(k,d,n,e,1) for k in priv))
            check(bound(p,q,keys,d,pub,pin,[(n,e,1,alt)]+a[1:]),'REJECT_COMMITMENT')
            check((q.read_bytes(),p.read_bytes())==before,True)
        check(bound(p,db,keys,d,pub,pin,[]),'HOLD_NOT_NEEDED')
        check(bound(p,copies[0],keys,d,pub,None,records),'HOLD_NO_PIN')
        check(bound(p,copies[0],keys,d,pub,pins[0],records),'HOLD_STALE_PIN')
    return dict(checks=sum(counts.values()),results={str(k):v for k,v in counts.items()})
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
