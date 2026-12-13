"""Read-only temporal chain comparison against a separately trusted pin."""
from rsi112 import initialize, inspect, retain, issue, raw, Ed25519PrivateKey, sha256
import sqlite3, tempfile, json
from pathlib import Path

def heads(path, keys, domain):
    with sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True) as c:
        rows=inspect(c,keys,domain)
    if len(rows)>1025: raise ValueError('capacity')
    h=sha256(b'RSI113/genesis'+domain+b''.join(sorted(keys))).digest()
    out=[]
    for n,e,v,b in rows:
        h=sha256(b'RSI113/step'+h+n.to_bytes(8,'big')+e+bytes([v+1])+b''.join(sorted(b[i:i+176] for i in range(0,528,176)))).digest()
        out.append(h)
    return out

def compare(path,keys,domain,pin):
    if pin is None: return 'HOLD_NO_PIN'
    if type(pin) is not tuple or len(pin)!=2 or type(pin[0]) is not int or not 0<=pin[0]<=1024 or type(pin[1]) is not bytes or len(pin[1])!=32: return 'REJECT_PIN'
    try: chain=heads(path,keys,domain)
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'
    n,h=pin
    if n>=len(chain): return 'REJECT_ROLLBACK'
    if chain[n]!=h: return 'REJECT_FORK'
    return 'MATCH' if n==len(chain)-1 else 'HOLD_SUFFIX'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}; d=sha256(b'RSI113 fixture').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[got]=counts.get(got,0)+1
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'original'; initialize(p); copies=[]; pins=[]
        for n in range(10):
            e=sha256(bytes([n])).digest(); rows=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            assert retain(p,keys,d,n,e,-1,rows)=='RETAINED'
            q=Path(t)/str(n)
            with sqlite3.connect(p) as a,sqlite3.connect(q) as b: a.backup(b)
            copies.append(q); pins.append((n,heads(p,keys,d)[-1]))
        for i,q in enumerate(copies):
            for j,pin in enumerate(pins):
                check(compare(q,keys,d,pin),'MATCH' if i==j else 'REJECT_ROLLBACK' if i<j else 'HOLD_SUFFIX')
        q=copies[4]
        for n in range(5,10):
            e=sha256(bytes([n])).digest(); rows=[issue(k,d,n,e,1) for k in priv]
            assert retain(q,keys,d,n,e,1,rows)=='RETAINED'
        check(compare(q,keys,d,pins[9]),'REJECT_FORK')
        check(compare(q,keys,d,pins[4]),'HOLD_SUFFIX')
        check(compare(q,keys,d,(9,heads(q,keys,d)[-1])),'MATCH')
        check(compare(p,keys,d,None),'HOLD_NO_PIN')
        check(compare(p,keys,d,(-1,bytes(32))),'REJECT_PIN')
        before=p.read_bytes(); check(compare(p,keys,d,pins[9]),'MATCH'); assert p.read_bytes()==before
        with sqlite3.connect(p) as c: c.execute('UPDATE history SET records=? WHERE n=0',(bytes(528),))
        check(compare(p,keys,d,pins[9]),'HOLD_CORRUPT')
    return dict(comparisons=sum(counts.values()),results=counts,retention_assertions=15,read_only_assertions=1)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
