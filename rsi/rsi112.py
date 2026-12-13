"""Local append-only temporal highwater prototype; no off-host rollback protection."""
import sqlite3, tempfile, json
from pathlib import Path
from itertools import product
from rsi110 import issue, verify, raw, Ed25519PrivateKey, sha256
from rsi111 import temporal

def initialize(path):
    with sqlite3.connect(path) as c:
        c.execute('CREATE TABLE history(n INTEGER PRIMARY KEY, evidence BLOB NOT NULL, decision INTEGER NOT NULL, records BLOB NOT NULL)')

def inspect(c, keys, domain):
    rows=c.execute('SELECT n,evidence,decision,records FROM history ORDER BY n').fetchall()
    for i,(n,e,v,b) in enumerate(rows):
        if n!=i or len(b)!=528 or verify([b[j:j+176] for j in range(0,528,176)],keys,domain,n,e,v)!='MATCH':
            raise ValueError('history')
    return rows

def retain(path, keys, domain, n, evidence, decision, records):
    if type(n) is not int or not 0<=n<=1024: return 'REJECT'
    state=verify(records,keys,domain,n,evidence,decision)
    if state!='MATCH': return state
    try:
        with sqlite3.connect(Path(path).resolve().as_uri()+'?mode=rw',uri=True) as c:
            c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
            rows=inspect(c,keys,domain); b=b''.join(sorted(records))
            if n<len(rows):
                return 'ALREADY_RETAINED' if rows[n]==(n,evidence,decision,b) else 'REJECT_CONFLICT'
            if n!=len(rows): return 'HOLD_GAP'
            c.execute('INSERT INTO history VALUES(?,?,?,?)',(n,evidence,decision,b))
            return 'RETAINED'
    except (sqlite3.Error,ValueError): return 'HOLD_CORRUPT'

def observe(path,keys,domain,n,evidence,decision,records):
    try:
        with sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True) as c:
            rows=inspect(c,keys,domain)
    except (sqlite3.Error,ValueError): return 'HOLD_CORRUPT'
    state=temporal(records,keys,domain,n,evidence,decision,len(rows)-1 if rows else None)
    if state in ('CURRENT','HISTORICAL') and rows[n]!=(n,evidence,decision,b''.join(sorted(records))): return 'REJECT_CONFLICT'
    return state

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; d=sha256(b'RSI112 fixture').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[got]=counts.get(got,0)+1
    def fixture(n,v):
        e=sha256(n.to_bytes(8,'big')).digest(); return (n,e,min(v),[issue(k,d,n,e,s) for k,s in zip(priv,v)])
    original=[fixture(n,(-1,0,1)) for n in range(10)]
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'history'; initialize(p)
        check(observe(p,keys,d,*original[0]),'HOLD_NO_REFERENCE')
        for n,f in enumerate(original):
            if n<9: check(retain(p,keys,d,*original[n+1]),'HOLD_GAP')
            check(retain(p,keys,d,*f),'RETAINED')
            check(retain(p,keys,d,*f),'ALREADY_RETAINED')
            check(retain(p,keys,d,*fixture(n,(1,1,1))),'REJECT_CONFLICT')
            for j,g in enumerate(original):
                check(observe(p,keys,d,*g),'HISTORICAL' if j<n else 'CURRENT' if j==n else 'HOLD_FUTURE')
            check(observe(p,keys,d,*fixture(n,(1,1,1))),'REJECT_CONFLICT')
        before=p.read_bytes(); check(observe(p,keys,d,*original[0]),'HISTORICAL'); assert before==p.read_bytes()
        with sqlite3.connect(p) as c: c.execute('UPDATE history SET records=? WHERE n=0',(bytes(528),))
        check(observe(p,keys,d,*original[-1]),'HOLD_CORRUPT')
    return dict(checks=sum(counts.values())+1,results=counts,read_only_assertions=1)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
