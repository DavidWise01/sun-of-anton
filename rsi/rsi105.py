"""Concurrent local fixture qualification of RSI104, no external actions."""
from rsi104 import *
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

def run():
    counts={}; rounds=9; width=6
    for trial in range(rounds):
        priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=digest(b'RSI105'+bytes([trial])); w=raw(keys[0]); enrolled={(d,w)}
        with tempfile.TemporaryDirectory() as t:
            db=Path(t)/'ledger'; setup(db,d,keys)
            with sqlite3.connect(db) as c: c.execute('CREATE TABLE admission(n INTEGER PRIMARY KEY,token BLOB NOT NULL)')
            rows=[issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO)]; pin=(0,digest(rows[0])); candidates=[]
            for i in range(width):
                b=bytes([i+1])*32; e=pack(d,w,1,ZERO,priv[0].sign(msg(d,1,ZERO)),b,priv[0].sign(msg(d,1,b))); p=(d,1,G,step(1,G,e)); s={j:k.sign(encode(*p)) for j,k in enumerate(priv)}
                token=commitment(d,keys,pub,rows,pin,p,e,s,enrolled); candidates.append((token,db,d,keys,enrolled,pub,rows,pin,p,e,s))
            barrier=Barrier(width)
            def compete(a):
                barrier.wait(timeout=10); return admit(*a)
            with ThreadPoolExecutor(max_workers=width) as ex: results=list(ex.map(compete,candidates))
            assert results.count('ADMITTED')==1 and results.count('HOLD_ARCHIVE')==width-1,results
            winner=candidates[results.index('ADMITTED')]
            with sqlite3.connect(db) as c:
                assert c.execute('SELECT n,token FROM admission').fetchall()==[(1,winner[0])]
                assert c.execute('SELECT n,e,h FROM archive').fetchall()==[(1,winner[-2],winner[-3][3])]
            for result in results: counts[result]=counts.get(result,0)+1
    return dict(rounds=rounds,contenders=width,results=counts,inventory_assertions=rounds*2,round_assertions=rounds)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
