"""RSI091: rehashed competing histories, externally supplied original pin."""
from rsi083 import G, CAP, step, init, scan, inspect
from rsi081 import msg, pack
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from itertools import combinations
from pathlib import Path
import sqlite3, tempfile, json

def run():
    k=Ed25519PrivateKey.generate(); w=k.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw)
    d=bytes(32); enrolled={(d,w)}
    evidence=[]
    for n in range(1,CAP+1):
        a,b=bytes(32),bytes([1])*32
        evidence.append(pack(d,w,n,a,k.sign(msg(d,n,a)),b,k.sign(msg(d,n,b))))
    def build(p,es):
        init(p); heads=[G]; rows=[]
        for n,e in enumerate(es,1):
            heads.append(step(n,heads[-1],e)); rows.append((n,e,heads[-1]))
        with sqlite3.connect(p) as c: c.executemany('INSERT INTO archive VALUES(?,?,?)',rows)
        with sqlite3.connect(p) as c: assert scan(c,enrolled)[0]==heads
        return heads
    counts=dict(rebuilt_forks=0,own_pin_matches=0,original_pin_rejections=0,prefix_holds=0,original_matches=0)
    with tempfile.TemporaryDirectory() as t:
        for size,pairs in [(13,list(combinations(range(13),2))),(CAP,[(0,1),(0,1023),(511,512),(1022,1023),(255,768),(1,1000)])]:
            es=evidence[:size]; p=Path(t)/f'original-{size}.db'; heads=build(p,es)
            assert inspect(p,enrolled,(size,heads[-1]))=='MATCH'; counts['original_matches']+=1
            for i,j in pairs:
                alt=es.copy(); alt[i],alt[j]=alt[j],alt[i]
                q=Path(t)/'fork.db'; shadow=build(q,alt); counts['rebuilt_forks']+=1
                assert inspect(q,enrolled,(size,shadow[-1]))=='MATCH'; counts['own_pin_matches']+=1
                assert inspect(q,enrolled,(size,heads[-1]))=='REJECT_FORK'; counts['original_pin_rejections']+=1
                assert inspect(q,enrolled,(i,heads[i]))=='HOLD_SUFFIX'; counts['prefix_holds']+=1
                q.unlink()
    return counts
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
