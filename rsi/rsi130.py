"""Local read-only qualification under cooperating SQLite writer reservations."""
from rsi129 import *
import rsi129 as base

def reserved(p,db,keys,d,cust,pin,rows):
    try:
        if Path(p).resolve().samefile(db): return 'HOLD_ALIAS'
        with closing(sqlite3.connect(Path(db).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as a:
            a.execute('BEGIN IMMEDIATE')
            with closing(sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as b:
                b.execute('BEGIN IMMEDIATE')
                return base.bound(p,db,keys,d,cust,pin,rows)
    except sqlite3.OperationalError as e:
        return 'HOLD_BUSY' if e.sqlite_errorcode==sqlite3.SQLITE_BUSY else 'HOLD_ERROR'
    except (OSError,sqlite3.Error,ValueError,TypeError): return 'HOLD_ERROR'

def run():
    counts={}
    def check(got,want,label):
        assert got==want,(label,got,want)
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI130').digest()
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; q=Path(t)/'empty'; initialize(db); initialize(q); create(p,d,pub); pin=(-1,ZERO); rows=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r),'RETAINED','anchor'); pin=(n,sha256(r).digest())
        before=(p.read_bytes(),q.read_bytes())
        check(reserved(p,q,keys,d,pub,pin,rows),'QUALIFIED','qualification')
        check(reserved(p,q,keys,d,pub,pin,rows[:-1]),'HOLD_INCOMPLETE','incomplete')
        for target in (q,p):
            with closing(sqlite3.connect(target)) as c:
                c.execute('BEGIN IMMEDIATE'); check(reserved(p,q,keys,d,pub,pin,rows),'HOLD_BUSY','contention')
            with closing(sqlite3.connect(q,timeout=.05)) as c:
                c.execute('BEGIN IMMEDIATE'); check(c.in_transaction,True,'release')
        check((p.read_bytes(),q.read_bytes()),before,'unchanged')
        check(reserved(q,q,keys,d,pub,pin,rows),'HOLD_ALIAS','alias')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
