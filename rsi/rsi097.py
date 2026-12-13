"""Persistent local custody registry; caller supplies trusted enrollment and pin."""
import sqlite3, tempfile, json, os, multiprocessing as mp
from pathlib import Path
from rsi096 import integrated, snapshot, setup, consume, append, encode, raw, G, msg, pack, issue, digest, ZERO, verify, Ed25519PrivateKey

def init_registry(p,d,pub,genesis):
    assert verify([genesis],pub,d,(0,digest(genesis)))=='MATCH'
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE enrollment(d BLOB,k BLOB)')
        c.execute('CREATE TABLE anchors(n INTEGER PRIMARY KEY,r BLOB UNIQUE NOT NULL)')
        c.execute('INSERT INTO enrollment VALUES(?,?)',(d,raw(pub)))
        c.execute('INSERT INTO anchors VALUES(0,?)',(genesis,))

def admit(p,db,d,keys,enrolled,pub,pin,r,interrupt=False):
    c=sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,isolation_level=None)
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        if c.execute('SELECT d,k FROM enrollment').fetchall()!=[(d,raw(pub))]: return 'REJECT_ENROLLMENT'
        records=c.execute('SELECT n,r FROM anchors ORDER BY n').fetchall()
        if any(n!=i for i,(n,_) in enumerate(records)): return 'HOLD_CORRUPT'
        rows=[v for _,v in records]; state=verify(rows,pub,d,pin)
        if state!='MATCH': return state
        if r in rows: return 'REJECT_DUPLICATE'
        if type(r)!=bytes or len(r)!=207: return 'REJECT_FORMAT'
        if len(rows)>=1025: return 'HOLD_CAPACITY'
        state=integrated(db,d,keys,enrolled,rows+[r],pub,(len(rows),digest(r)))
        if state!='MATCH': return state
        c.execute('INSERT INTO anchors VALUES(?,?)',(len(rows),r))
        if interrupt: os._exit(97)
        c.execute('COMMIT'); return 'COMMITTED'
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'
    finally: c.close()

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=digest(b'RSI097'); w=raw(keys[0]); enrolled={(d,w)}; counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; p=Path(t)/'custody'; setup(db,d,keys)
        genesis=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); init_registry(p,d,pub,genesis); pin=(0,digest(genesis)); old=G
        for n in range(1,4):
            a,b=bytes(32),bytes([1])*32; e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            _,h=append(db,enrolled,(n-1,old),e); proposal=(d,n,old,h); check(consume(db,enrolled,keys,proposal,{i:k.sign(encode(*proposal)) for i,k in enumerate(priv)}),'CONSUMED')
            vals=snapshot(db,d,keys,enrolled)[-1]; r=issue(cust,*vals,pin[1]); args=(p,db,d,keys,enrolled,pub,pin,r)
            child=mp.Process(target=admit,args=(*args,True)); child.start(); child.join(); check(child.exitcode,97)
            with sqlite3.connect(p) as c: check(c.execute('SELECT count(*) FROM anchors').fetchone()[0],n)
            bad=issue(cust,d,n,h,ZERO,pin[1]); check(admit(*args[:-1],bad),'REJECT_BINDING')
            check(admit(*args),'COMMITTED'); check(admit(*args),'HOLD_SUFFIX'); pin=(n,digest(r)); old=h
            check(admit(*args[:-2],pin,r),'REJECT_DUPLICATE')
            with sqlite3.connect(p) as c: rows=[v for v, in c.execute('SELECT r FROM anchors ORDER BY n')]
            check(integrated(db,d,keys,enrolled,rows,pub,pin),'MATCH')
        check(admit(p,db,d,keys,enrolled,Ed25519PrivateKey.generate().public_key(),pin,r),'REJECT_ENROLLMENT')
    print(json.dumps({'checks':sum(counts.values()),'commits':counts['COMMITTED'],'interruptions':counts[97],'duplicates':counts['REJECT_DUPLICATE'],'stale_pins':counts['HOLD_SUFFIX'],'false_bindings':counts['REJECT_BINDING'],'readbacks':counts['MATCH'],'enrollment_rejections':counts['REJECT_ENROLLMENT']}))
if __name__=='__main__': run()
