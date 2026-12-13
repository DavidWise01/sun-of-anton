"""Universal permutation reduction, unchanged stored commitments; not rehashed forks."""
from rsi083 import CAP,G,step,init,scan
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
from itertools import permutations
from collections import Counter
from pathlib import Path
import math,sqlite3,tempfile,json,time

def run():
    start=time.monotonic(); k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw); d=bytes(32); enrolled={(d,w)}
    oracle=0
    for N in range(2,9):
        observed=Counter()
        for p in permutations(range(N)):
            i=next((i for i,s in enumerate(p) if i!=s),None)
            if i is not None: observed[i,p[i]]+=1
        assert observed=={(i,s):math.factorial(N-i-1) for i in range(N-1) for s in range(i+1,N)}
        oracle+=1
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'archive.db'; init(p); rows=[]; prior=G
        for n in range(1,CAP+1):
            a,b=bytes(32),bytes([1])*32
            e=pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b)))
            h=step(n,prior,e); rows.append((n,e,h)); prior=h
        with sqlite3.connect(p) as c: c.executemany('INSERT INTO archive VALUES(?,?,?)',rows)
        with sqlite3.connect(p) as c: heads,seen=scan(c,enrolled)
        assert len(seen)==CAP and len(set(heads))==CAP+1
        checks=0
        for i,(n,e,h) in enumerate(rows):
            for _,ee,hh in rows[i+1:]:
                assert step(n,heads[i],ee)!=h
                assert step(n,heads[i],e)!=hh
                assert step(n,heads[i],ee)!=hh
                checks+=3
        assert checks==3*math.comb(CAP,2)
        weighted=3*sum((CAP-i-1)*math.factorial(CAP-i-1) for i in range(CAP-1))
        assert weighted==3*(math.factorial(CAP)-1)
        report=dict(signed_rows=CAP,edge_checks=checks,oracle_controls=oracle,weighted_digits=len(str(weighted)),weighted_coverage=str(weighted),seconds=round(time.monotonic()-start,3))
        print(json.dumps(report)); return report
if __name__=='__main__': run()
