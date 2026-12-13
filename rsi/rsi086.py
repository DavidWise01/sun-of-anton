"""RSI086: exhaustive logical record bit audit and sampled SQLite ordinal controls."""
from rsi083 import CAP,G,step,init,scan,inspect
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
import sqlite3,tempfile,time,json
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
        assert len(seen)==CAP and heads[-1]==prior
        counts=dict(ordinal=0,receipt=0,commitment=0)
        for n,e,h in rows:
            prev=heads[n-1]; assert step(n,prev,e)==h
            for field,raw in [('ordinal',n.to_bytes(8,'big')),('receipt',e),('commitment',h)]:
                m=bytearray(raw)
                for i in range(len(m)*8):
                    j=i//8; bit=1<<(i%8); m[j]^=bit
                    nn=int.from_bytes(m,'big') if field=='ordinal' else n
                    ee=bytes(m) if field=='receipt' else e
                    hh=bytes(m) if field=='commitment' else h
                    assert nn!=n or step(nn,prev,ee)!=hh,(n,field,i)
                    m[j]^=bit; counts[field]+=1
                assert bytes(m)==raw
        assert counts==dict(ordinal=65536,receipt=2220032,commitment=262144)
        for n in (1,512,1024):
            with sqlite3.connect(p) as c: c.execute('UPDATE archive SET n=? WHERE n=?',(n+2048,n))
            assert inspect(p,enrolled,(CAP,prior))=='HOLD_CORRUPT'
            with sqlite3.connect(p) as c: c.execute('UPDATE archive SET n=? WHERE n=?',(n,n+2048))
            assert inspect(p,enrolled,(CAP,prior))=='MATCH'
        report=dict(counts=counts,total=sum(counts.values()),signed_fixture_rows=CAP,sqlite_ordinal_mutations=3,sqlite_restorations=3,seconds=round(time.monotonic()-start,3))
        print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
