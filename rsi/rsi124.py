"""Local fixture: writer arrival inside the RSI123 reservation."""
import rsi123 as base
from rsi123 import *
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI124').digest(); counts={}
    def check(condition,label):
        assert condition,label
        counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t, ThreadPoolExecutor(max_workers=1) as pool:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); anchors=[]
        def probe():
            with closing(sqlite3.connect(db,timeout=0.05)) as c:
                try: c.execute('BEGIN IMMEDIATE')
                except sqlite3.OperationalError as ex:
                    if ex.sqlite_errorcode==sqlite3.SQLITE_BUSY: return 'BUSY'
                    raise
                c.rollback(); return 'AVAILABLE'
        original=base.admit
        def instrumented(*args):
            check(pool.submit(probe).result(timeout=2)=='BUSY','inside_before')
            state=original(*args)
            check(pool.submit(probe).result(timeout=2)=='BUSY','inside_after')
            return state
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); before=db.read_bytes()
            base.admit=instrumented
            try: check(base.guarded(p,db,keys,d,pub,pin,r)=='RETAINED','admission')
            finally: base.admit=original
            check(db.read_bytes()==before,'original_unchanged')
            check(pool.submit(probe).result(timeout=2)=='AVAILABLE','released')
            anchors.append(r); pin=(n,sha256(r).digest())
            with closing(sqlite3.connect(p)) as c: check(read(c,d,pub)==anchors,'inventory')
            check(base.guarded(p,db,keys,d,pub,pin,r)=='VERIFIED_DUPLICATE','recovery')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
