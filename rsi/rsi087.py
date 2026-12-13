"""RSI087: exhaustive pair exchanges at verified archive edges; sampled SQL swaps."""
from rsi083 import CAP,G,step,init,scan,inspect
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
import sqlite3,tempfile,time,json
from pathlib import Path
from itertools import combinations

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
        counts=dict(receipt=0,commitment=0,record=0)
        # Earliest changed edge suffices to reject an exchange; predecessor is unchanged.
        for i,j in combinations(range(CAP),2):
            n,e,h=rows[i]; nn,ee,hh=rows[j]; prev=heads[i]
            assert step(n,prev,ee)!=h
            counts['receipt']+=1
            assert step(n,prev,e)!=hh
            counts['commitment']+=1
            assert step(n,prev,ee)!=hh
            counts['record']+=1
        assert counts==dict(receipt=523776,commitment=523776,record=523776)
        # Fixed slots: exchange payloads, not SQL display order.
        controls=0
        for i,j in [(0,1),(0,CAP-1),(511,512)]:
            for mode in ('receipt','commitment','record'):
                n,e,h=rows[i]; nn,ee,hh=rows[j]
                left=(ee if mode!='commitment' else e,hh if mode!='receipt' else h)
                right=(e if mode!='commitment' else ee,h if mode!='receipt' else hh)
                def replace(a,b):
                    with sqlite3.connect(p) as c:
                        c.execute('DELETE FROM archive WHERE n IN (?,?)',(n,nn))
                        c.executemany('INSERT INTO archive VALUES(?,?,?)',[(n,*a),(nn,*b)])
                replace(left,right); assert inspect(p,enrolled,(CAP,prior))=='HOLD_CORRUPT'; controls+=1
                replace((e,h),(ee,hh)); assert inspect(p,enrolled,(CAP,prior))=='MATCH'; controls+=1
        report=dict(counts=counts,total=sum(counts.values()),signed_fixture_rows=CAP,sqlite_controls=controls,seconds=round(time.monotonic()-start,3))
        print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
