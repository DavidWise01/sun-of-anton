"""Triadic earliest-edge reduction; weighted coverage, not explicit triple enumeration."""
from rsi083 import CAP,G,step,init,scan,inspect
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
import sqlite3,tempfile,time,json,math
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
        edges=weighted=0
        for i in range(CAP-2):
            n,e,h=rows[i]
            for j in range(i+1,CAP):
                weight=(CAP-j-1)+(j-i-1)
                if not weight: continue
                _,ee,hh=rows[j]
                assert step(n,heads[i],ee)!=h
                assert step(n,heads[i],e)!=hh
                assert step(n,heads[i],ee)!=hh
                edges+=3; weighted+=3*weight
        assert weighted==6*math.comb(CAP,3)
        controls=0
        for slots in [(0,1,2),(0,511,1023),(510,511,512)]:
            orig=[rows[i] for i in slots]
            for shift in (1,2):
                for mode in ('receipt','commitment','both'):
                    altered=[]
                    for i,(n,e,h) in enumerate(orig):
                        _,ee,hh=orig[(i+shift)%3]
                        altered.append((n,ee if mode!='commitment' else e,hh if mode!='receipt' else h))
                    def replace(rs):
                        with sqlite3.connect(p) as c:
                            c.executemany('DELETE FROM archive WHERE n=?',[(v[0],) for v in orig])
                            c.executemany('INSERT INTO archive VALUES(?,?,?)',rs)
                    replace(altered); assert inspect(p,enrolled,(CAP,prior))=='HOLD_CORRUPT'; controls+=1
                    replace(orig); assert inspect(p,enrolled,(CAP,prior))=='MATCH'; controls+=1
        report=dict(signed_rows=CAP,executed_edge_checks=edges,weighted_rotation_coverage=weighted,sqlite_controls=controls,seconds=round(time.monotonic()-start,3))
        print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
