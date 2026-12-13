"""RSI089: four-cycle and general moved-support permutation reduction."""
from rsi083 import CAP,G,step,init,scan,inspect
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
import sqlite3,tempfile,time,json,math
from itertools import combinations,permutations
from collections import Counter

def derange(k):
    return sum((-1)**j*math.factorial(k)//math.factorial(j) for j in range(k+1))

def weight(N,i,k,cycles):
    return math.comb(N-i-2,k-2)*(math.factorial(k-2) if cycles else derange(k)//(k-1))

def small_oracle():
    count=0
    for N in range(3,9):
        for k in range(2,N+1):
            for cycles in (True,False):
                observed=Counter()
                for slots in combinations(range(N),k):
                    for p in permutations(slots):
                        if any(a==b for a,b in zip(slots,p)): continue
                        if cycles:
                            mapping=dict(zip(slots,p)); x=mapping[slots[0]]; length=1
                            while x!=slots[0]: x=mapping[x]; length+=1
                            if length!=k: continue
                        observed[slots[0],p[0]]+=1
                expected={(i,j):weight(N,i,k,cycles) for i in range(N-k+1) for j in range(i+1,N)}
                assert observed==expected,(N,k,cycles)
                count+=1
    return count
from pathlib import Path

def run():
    start=time.monotonic(); k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw); d=bytes(32); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'archive.db'; init(p); rows=[]; prior=G
        for n in range(1,CAP+1):
            a,b=bytes(32),bytes([1])*32
            e=pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b)))
            h=step(n,prior,e); rows.append((n,e,h)); prior=h
        with sqlite3.connect(p) as c: c.executemany('INSERT INTO archive VALUES(?,?,?)',rows)
        with sqlite3.connect(p) as c: heads,seen=scan(c,enrolled)
        assert len(seen)==CAP and len(set(heads))==CAP+1
        edges=weighted=all_moved=0
        for i in range(CAP-3):
            n,e,h=rows[i]
            for j in range(i+1,CAP):
                w4=weight(CAP,i,4,True)
                _,ee,hh=rows[j]
                assert step(n,heads[i],ee)!=h
                assert step(n,heads[i],e)!=hh
                assert step(n,heads[i],ee)!=hh
                edges+=3; weighted+=3*w4; all_moved+=3*weight(CAP,i,4,False)
        assert weighted==18*math.comb(CAP,4)
        assert all_moved==27*math.comb(CAP,4)
        oracle=small_oracle()
        controls=0
        for slots in [(0,1,2,3),(0,341,682,1023),(510,511,512,513)]:
            orig=[rows[i] for i in slots]
            for perm in permutations(range(4)):
                if any(i==v for i,v in enumerate(perm)): continue
                for mode in ('receipt','commitment','both'):
                    altered=[]
                    for i,(n,e,h) in enumerate(orig):
                        _,ee,hh=orig[perm[i]]
                        altered.append((n,ee if mode!='commitment' else e,hh if mode!='receipt' else h))
                    def replace(rs):
                        with sqlite3.connect(p) as c:
                            c.executemany('DELETE FROM archive WHERE n=?',[(v[0],) for v in orig])
                            c.executemany('INSERT INTO archive VALUES(?,?,?)',rs)
                    replace(altered); assert inspect(p,enrolled,(CAP,prior))=='HOLD_CORRUPT'; controls+=1
                    replace(orig); assert inspect(p,enrolled,(CAP,prior))=='MATCH'; controls+=1
        report=dict(signed_rows=CAP,executed_edge_checks=edges,weighted_four_cycle_coverage=weighted,weighted_four_moved_coverage=all_moved,small_oracle_cases=oracle,sqlite_controls=controls,seconds=round(time.monotonic()-start,3))
        print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
