"""Local concurrent custody qualification using the existing admission function."""
from rsi120r4 import *
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

def run():
    counts={}
    def check(condition,label):
        assert condition,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI122').digest()
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub)
        pin=(-1,ZERO); anchors=[]
        for n in range(9):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1])
            candidates=[r]*3; barrier=Barrier(6)
            for i in range(3): candidates.append(issue_anchor(cust,d,n,sha256(bytes([n,i])).digest(),pin[1]))
            def compete(a):
                barrier.wait(timeout=5)
                return admit(p,db,keys,d,pub,pin,a)
            with ThreadPoolExecutor(max_workers=6) as ex: results=list(ex.map(compete,candidates))
            check(results[:3].count('RETAINED')==1 and results[:3].count('HOLD_PIN')==2,'valid_contention')
            check(all(v in ('REJECT_BINDING','HOLD_PIN') for v in results[3:]),'invalid_contention')
            anchors.append(r); pin=(n,sha256(r).digest())
            with sqlite3.connect(p) as c: check(read(c,d,pub)==anchors,'inventory')
            check(admit(p,db,keys,d,pub,pin,r)=='VERIFIED_DUPLICATE','recovery')
            for v in results: counts['result_'+v]=counts.get('result_'+v,0)+1
    return dict(checks=sum(v for k,v in counts.items() if not k.startswith('result_')),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
