"""Atomic local evidence admission; consumption and external custody are separate."""
from rsi102 import *
from rsi083 import scan
import hashlib

def commitment(d,keys,cust,rows,pin,p,e,sigs,enrolled):
    h=hashlib.sha256(b'RSI104\0')
    for x in [d,*map(raw,keys),raw(cust),pin[0].to_bytes(8,'big'),pin[1],encode(*p),e,*[sigs[i] for i in range(3)],*rows,*[a+b for a,b in sorted(enrolled)]]:
        h.update(len(x).to_bytes(8,'big')); h.update(x)
    return h.digest()

def admit(token,db,d,keys,enrolled,cust,rows,pin,p,e,sigs):
    if token is None: return 'HOLD_TOKEN'
    try:
        c=sqlite3.connect(Path(db).resolve().as_uri()+'?mode=rw',uri=True,isolation_level=None)
    except sqlite3.Error: return 'HOLD_DATABASE'
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        _,v=observe(db,d,keys,enrolled,cust,rows,pin,p,e,sigs)
        if v!=1: return 'REJECT' if v<0 else 'HOLD'
        if token!=commitment(d,keys,cust,rows,pin,p,e,sigs,enrolled): return 'REJECT_CHANGED'
        _,n,old,new=p; heads,seen=scan(c,enrolled)
        if len(heads)!=n or heads[-1]!=old or e in seen: return 'HOLD_ARCHIVE'
        c.execute('INSERT INTO archive VALUES(?,?,?)',(n,e,new)); c.execute('INSERT INTO admission VALUES(?,?)',(n,token)); c.execute('COMMIT')
        return 'ADMITTED'
    except (sqlite3.Error,ValueError,TypeError,InvalidSignature): return 'HOLD_ERROR'
    finally: c.close()

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); d=digest(b'RSI104'); w=raw(keys[0]); enrolled={(d,w)}
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; setup(db,d,keys)
        with sqlite3.connect(db) as c: c.execute('CREATE TABLE admission(n INTEGER PRIMARY KEY,token BLOB NOT NULL)')
        rows=[issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO)]; pin=(0,digest(rows[0])); pub=cust.public_key()
        def make(b):
            e=pack(d,w,1,ZERO,priv[0].sign(msg(d,1,ZERO)),b,priv[0].sign(msg(d,1,b))); p=(d,1,G,step(1,G,e)); return p,e,{i:k.sign(encode(*p)) for i,k in enumerate(priv)}
        p,e,s=make(bytes([1])*32); args=[db,d,keys,enrolled,pub,rows,pin,p,e,s]; token=commitment(d,keys,pub,rows,pin,p,e,s,enrolled); cases={}
        def check(name,a,want,tok=token):
            got=admit(tok,*a); assert got==want,(name,got); cases[name]=got
        before=db.read_bytes(); check('missing_token',args,'HOLD_TOKEN',None); check('changed_valid',args[:7]+list(make(bytes([2])*32)),'REJECT_CHANGED'); check('bad_signature',args[:-1]+[{**s,0:bytes(64)}],'REJECT'); check('missing_pin',args[:6]+[None]+args[7:],'HOLD'); assert db.read_bytes()==before
        check('admit',args,'ADMITTED'); check('replay',args,'HOLD_ARCHIVE')
        with sqlite3.connect(db) as c: assert c.execute('SELECT n,token FROM admission').fetchall()==[(1,token)]; assert c.execute('SELECT n,e,h FROM archive').fetchall()==[(1,e,p[3])]
    print(json.dumps(dict(cases=cases,checks=len(cases)+3),sort_keys=True))
if __name__=='__main__': run()
