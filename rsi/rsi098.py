"""Signed reconciliation intent and atomic custody acknowledgment, local prototype."""
from rsi097 import *
from cryptography.exceptions import InvalidSignature

def prepare(d,pin,r,key):
    m=b'RSI098\0'+d+pin[0].to_bytes(8,'big')+pin[1]+digest(r)
    return m+key.sign(m)

def reconcile(p,db,d,keys,enrolled,pub,pin,r,intent,origin,interrupt=False):
    m=b'RSI098\0'+d+pin[0].to_bytes(8,'big')+pin[1]+digest(r)
    if len(intent)!=len(m)+64 or intent[:-64]!=m: return 'REJECT_INTENT'
    if raw(origin)!=raw(keys[0]): return 'REJECT_ORIGIN'
    try: origin.verify(intent[-64:],m)
    except InvalidSignature: return 'REJECT_INTENT'
    c=sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,isolation_level=None)
    try:
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        if c.execute('SELECT d,k FROM enrollment').fetchall()!=[(d,raw(pub))]: return 'REJECT_ENROLLMENT'
        records=c.execute('SELECT n,r FROM anchors ORDER BY n').fetchall()
        if any(n!=i for i,(n,_) in enumerate(records)): return 'HOLD_CORRUPT'
        rows=[v for _,v in records]
        acks=c.execute('SELECT n,intent FROM acks ORDER BY n').fetchall()
        if len(acks)!=len(rows)-1: return 'HOLD_ACK_HISTORY'
        for i,(n,receipt) in enumerate(acks,1):
            mm=b'RSI098\0'+d+(i-1).to_bytes(8,'big')+digest(rows[i-1])+digest(rows[i])
            if n!=i or len(receipt)!=len(mm)+64 or receipt[:-64]!=mm: return 'HOLD_ACK_HISTORY'
            try: origin.verify(receipt[-64:],mm)
            except InvalidSignature: return 'HOLD_ACK_HISTORY'
        state=verify(rows,pub,d,pin)
        if state=='HOLD_SUFFIX' and len(rows)==pin[0]+2 and rows[-1]==r and acks[-1][1]==intent:
            state=integrated(db,d,keys,enrolled,rows,pub,(len(rows)-1,digest(r)))
            return 'ACK_RECOVERED' if state=='MATCH' else state
        if state!='MATCH': return state
        if len(rows)>=1025: return 'HOLD_CAPACITY'
        state=integrated(db,d,keys,enrolled,rows+[r],pub,(len(rows),digest(r)))
        if state!='MATCH': return state
        c.execute('INSERT INTO anchors VALUES(?,?)',(len(rows),r))
        c.execute('INSERT INTO acks VALUES(?,?)',(len(rows),intent))
        if interrupt: os._exit(98)
        c.execute('COMMIT'); return 'ACK_COMMITTED'
    except (sqlite3.Error,ValueError,TypeError): return 'HOLD_CORRUPT'
    finally: c.close()

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=digest(b'RSI098'); w=raw(keys[0]); enrolled={(d,w)}; counts={}
    def check(got,want):
        assert got==want,(got,want); counts[str(want)]=counts.get(str(want),0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; p=Path(t)/'custody'; setup(db,d,keys)
        genesis=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); init_registry(p,d,pub,genesis)
        with sqlite3.connect(p) as c: c.execute('CREATE TABLE acks(n INTEGER PRIMARY KEY,intent BLOB NOT NULL)')
        pin=(0,digest(genesis)); old=G
        for n in range(1,4):
            a,b=bytes(32),bytes([1])*32; e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            _,h=append(db,enrolled,(n-1,old),e); proposal=(d,n,old,h)
            check(consume(db,enrolled,keys,proposal,{i:k.sign(encode(*proposal)) for i,k in enumerate(priv)}),'CONSUMED')
            r=issue(cust,*snapshot(db,d,keys,enrolled)[-1],pin[1]); intent=prepare(d,pin,r,priv[0]); args=(p,db,d,keys,enrolled,pub,pin,r,intent,keys[0])
            check(reconcile(*args[:-2],intent[:-1]+bytes([intent[-1]^1]),keys[0]),'REJECT_INTENT')
            child=mp.Process(target=reconcile,args=(*args,True)); child.start(); child.join(); check(child.exitcode,98)
            with sqlite3.connect(p) as c: check((c.execute('SELECT count(*) FROM anchors').fetchone()[0],c.execute('SELECT count(*) FROM acks').fetchone()[0]),(n,n-1))
            check(reconcile(*args),'ACK_COMMITTED'); check(reconcile(*args),'ACK_RECOVERED')
            pin=(n,digest(r)); old=h
        with sqlite3.connect(p) as c: c.execute('UPDATE acks SET intent=? WHERE n=1',(b'bad',))
        check(reconcile(*args),'HOLD_ACK_HISTORY')
    report={'checks':sum(counts.values()),'results':counts}; print(json.dumps(report,sort_keys=True))
if __name__=='__main__': run()
