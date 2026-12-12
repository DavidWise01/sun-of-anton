import sqlite3, tempfile, hashlib, os, multiprocessing as mp
from pathlib import Path
G='0'*64
CAP=1024
def connect(p):
    c=sqlite3.connect(p,timeout=15,isolation_level=None); c.execute('PRAGMA synchronous=FULL'); return c
def init(p):
    with connect(p) as c: c.execute('CREATE TABLE IF NOT EXISTS receipts (ordinal INTEGER PRIMARY KEY, challenge TEXT UNIQUE NOT NULL, prior TEXT NOT NULL, head TEXT NOT NULL)')
def digest(n,k,h): return hashlib.sha256(f'RSI077|{n}|{k}|{h}'.encode()).hexdigest()
def admit(p,k,prior,crash=False):
    c=connect(p)
    try:
        c.execute('BEGIN IMMEDIATE'); rows=c.execute('SELECT ordinal,challenge,prior,head FROM receipts ORDER BY ordinal').fetchall(); h=G
        for i,(n,key,prev,head) in enumerate(rows,1):
            if n!=i or prev!=h or head!=digest(n,key,h): return False
            h=head
        if h!=prior or len(rows)>=CAP or any(r[1]==k for r in rows): return False
        n=len(rows)+1; c.execute('INSERT INTO receipts VALUES(?,?,?,?)',(n,k,h,digest(n,k,h)))
        if crash: os._exit(77)
        c.execute('COMMIT'); return True
    finally: c.close()
def worker(p,k,h,q): q.put(admit(p,k,h))
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as d:
        p=str(Path(d)/'registry.db'); init(p); assert admit(p,'a',G); h=digest(1,'a',G)
        assert not admit(p,'a',h); assert not admit(p,'b',G)
        child=mp.Process(target=admit,args=(p,'b',h,True)); child.start(); child.join(); assert child.exitcode==77; assert admit(p,'b',h)
        h=digest(2,'b',h); q=mp.Queue(); children=[mp.Process(target=worker,args=(p,'c',h,q)) for _ in range(8)]
        for c in children:c.start()
        for c in children:c.join(); assert c.exitcode==0
        assert sum(q.get() for _ in children)==1
        h=digest(3,'c',h)
        with connect(p) as c: assert c.execute('SELECT count(*) FROM receipts').fetchone()[0]==3
        assert not admit(p,'c',h)
        with connect(p) as c: c.execute("UPDATE receipts SET head='bad' WHERE ordinal=2")
        assert not admit(p,'d',h)
        print('PASS: restart replay, stale predecessor, interrupted transaction, eight-process race, readback, tamper rejection')
