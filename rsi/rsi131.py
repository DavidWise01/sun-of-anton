"""Local dual reservation regression; no restoration or external actions."""
import rsi130 as reservation
from rsi130 import *
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

def run():
    counts={}
    def check(got,want,label):
        assert got==want,(label,got,want)
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI131').digest()
    with tempfile.TemporaryDirectory() as t, ThreadPoolExecutor(max_workers=2) as pool:
        db=Path(t)/'history'; p=Path(t)/'custody'; q=Path(t)/'empty'
        initialize(db); initialize(q); create(p,d,pub); pin=(-1,ZERO); rows=[]
        def probe(target,barrier):
            barrier.wait(timeout=2)
            with closing(sqlite3.connect(target,timeout=.05)) as c:
                try: c.execute('BEGIN IMMEDIATE')
                except sqlite3.OperationalError as e:
                    if e.sqlite_errorcode==sqlite3.SQLITE_BUSY: return 'BUSY'
                    raise
                c.rollback(); return 'AVAILABLE'
        def pair(want,label):
            barrier=Barrier(2)
            fs=[pool.submit(probe,target,barrier) for target in (q,p)]
            for f in fs: check(f.result(timeout=3),want,label)
        original=reservation.base.bound
        def instrumented(*args):
            pair('BUSY','before'); state=original(*args); pair('BUSY','after'); return state
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED','anchor'); pin=(n,sha256(r).digest())
            before=(q.read_bytes(),p.read_bytes())
            reservation.base.bound=instrumented
            try:
                for payload,want in ((rows,'QUALIFIED'),(rows[:-1],'HOLD_INCOMPLETE')):
                    check(reservation.reserved(p,q,keys,d,pub,pin,payload),want,'classification')
                    pair('AVAILABLE','released')
            finally: reservation.base.bound=original
            check((q.read_bytes(),p.read_bytes()),before,'unchanged')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
