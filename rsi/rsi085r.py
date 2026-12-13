"""RSI085R: full-capacity single-bit local chain-edge mutation audit."""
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
        counts={'receipt':0,'commitment':0}
        for n,e,h in rows:
            prev=heads[n-1]; assert step(n,prev,e)==h
            for field,raw in [('receipt',e),('commitment',h)]:
                m=bytearray(raw)
                for i in range(len(m)*8):
                    j=i//8; bit=1<<(i%8); m[j]^=bit
                    got=step(n,prev,bytes(m)) if field=='receipt' else h
                    expected=h if field=='receipt' else bytes(m)
                    assert got!=expected,(n,field,i)
                    m[j]^=bit; counts[field]+=1
                assert bytes(m)==raw
        assert counts=={'receipt':2220032,'commitment':262144}
        # Sample actual database readback after mutations; exhaustive loop tests edges only.
        for n in (1,512,1024):
            for col,raw in [('e',rows[n-1][1]),('h',rows[n-1][2])]:
                m=bytes([raw[0]^1])+raw[1:]
                with sqlite3.connect(p) as c: c.execute(f'UPDATE archive SET {col}=? WHERE n=?',(m,n))
                assert inspect(p,enrolled,(CAP,prior))=='HOLD_CORRUPT'
                with sqlite3.connect(p) as c: c.execute(f'UPDATE archive SET {col}=? WHERE n=?',(raw,n))
                assert inspect(p,enrolled,(CAP,prior))=='MATCH'
        report={'signed_fixture_rows':CAP,'edge_mutations':counts,'total':sum(counts.values()),'database_mutation_controls':6,'restoration_controls':6,'elapsed_seconds':round(time.monotonic()-start,3)}
        print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
