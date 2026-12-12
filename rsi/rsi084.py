"""Full capacity archive fixture and exhaustive prefix/pin classifier audit."""
from rsi083 import CAP,G,step,init,scan,classify,append,inspect
from rsi081 import msg,pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding,PublicFormat
import sqlite3,tempfile
from pathlib import Path
from collections import Counter

def run():
    k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw); d=bytes(32); enrolled={(d,w)}
    def evidence(n):
        a,b=bytes(32),bytes([1])*32
        return pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b)))
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'archive.db'; init(p); expected=[G]; rows=[]
        # Bulk fixture, not a test of 1024 production append calls.
        for n in range(1,CAP+1):
            e=evidence(n); expected.append(step(n,expected[-1],e)); rows.append((n,e,expected[-1]))
        with sqlite3.connect(p) as c:
            c.executemany('INSERT INTO archive VALUES(?,?,?)',rows)
        with sqlite3.connect(p) as c: heads,seen=scan(c,enrolled)
        assert heads==expected and len(seen)==CAP
        counts=Counter()
        for m in range(CAP+1):
            prefix=heads[:m+1]
            for n in range(CAP+1):
                result=classify(prefix,(n,expected[n])); want='MATCH' if m==n else 'REJECT_ROLLBACK' if m<n else 'HOLD_SUFFIX'
                assert result==want,(m,n,result); counts[result]+=1
        assert append(p,enrolled,(CAP,heads[-1]),evidence(0))=='HOLD_CAPACITY'
        assert append(p,enrolled,(CAP,heads[-1]),rows[0][1])=='DUPLICATE'
        assert inspect(p,enrolled,(CAP,heads[-1]))=='MATCH'
        assert inspect(p,enrolled,(CAP-1,heads[-2]))=='HOLD_SUFFIX'
        with sqlite3.connect(p) as c: c.execute('UPDATE archive SET h=? WHERE n=1024',(bytes(32),))
        assert inspect(p,enrolled,(CAP,heads[-1]))=='HOLD_CORRUPT'
        print(dict(counts)); print('PASS: 1024 signed fixture rows, 1050625 cached-prefix comparisons, 5 live database controls')
if __name__=='__main__': run()
