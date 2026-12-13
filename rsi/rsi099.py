"""Durable local outbox after consumption; authenticated acknowledgment recovery."""
from rsi098 import *

def init_outbox(p):
    with sqlite3.connect(p) as c:
        c.execute('CREATE TABLE outbox(n INTEGER PRIMARY KEY,prev BLOB NOT NULL,r BLOB NOT NULL,intent BLOB NOT NULL,ack BLOB)')

def stage(p,n,prev,r,intent):
    with sqlite3.connect(p) as c:
        c.execute('PRAGMA synchronous=FULL')
        c.execute('INSERT INTO outbox VALUES(?,?,?,?,NULL)',(n,prev,r,intent))

def ack_message(d,n,r,intent):
    return b'RSI099\0'+d+n.to_bytes(8,'big')+digest(r)+digest(intent)

def deliver(p,db,d,keys,enrolled,cust,n,lose=False):
    with sqlite3.connect(p) as c:
        row=c.execute('SELECT prev,r,intent,ack FROM outbox WHERE n=?',(n,)).fetchone()
    if row is None: return 'HOLD_MISSING'
    prev,r,intent,ack=row; pub=cust.public_key(); m=ack_message(d,n,r,intent)
    if ack is not None:
        try: pub.verify(ack,m)
        except InvalidSignature: return 'REJECT_ACK'
        return 'ALREADY_ACKED'
    result=reconcile(p,db,d,keys,enrolled,pub,(n-1,prev),r,intent,keys[0])
    if result not in ('ACK_COMMITTED','ACK_RECOVERED'): return result
    if lose: return 'ACK_LOST'
    signature=cust.sign(m); pub.verify(signature,m)
    with sqlite3.connect(p) as c:
        c.execute('PRAGMA synchronous=FULL')
        cur=c.execute('UPDATE outbox SET ack=? WHERE n=? AND prev=? AND r=? AND intent=? AND ack IS NULL',(signature,n,prev,r,intent))
        if cur.rowcount!=1: return 'HOLD_CHANGED'
    return result

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=digest(b'RSI099'); enrolled={(d,raw(keys[0]))}; counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; p=Path(t)/'custody'; setup(db,d,keys)
        genesis=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); init_registry(p,d,pub,genesis); init_outbox(p)
        with sqlite3.connect(p) as c: c.execute('CREATE TABLE acks(n INTEGER PRIMARY KEY,intent BLOB NOT NULL)')
        prev=digest(genesis); old=G
        for n in range(1,4):
            a,b=bytes(32),bytes([1])*32; w=raw(keys[0]); e=pack(d,w,n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            _,h=append(db,enrolled,(n-1,old),e); proposal=(d,n,old,h)
            check(consume(db,enrolled,keys,proposal,{i:k.sign(encode(*proposal)) for i,k in enumerate(priv)}),'CONSUMED')
            r=issue(cust,*snapshot(db,d,keys,enrolled)[-1],prev); intent=prepare(d,(n-1,prev),r,priv[0]); stage(p,n,prev,r,intent)
            with sqlite3.connect(p) as c: assert c.execute('SELECT r,intent,ack FROM outbox WHERE n=?',(n,)).fetchone()==(r,intent,None)
            check(deliver(p,db,d,keys,enrolled,cust,n,True),'ACK_LOST')
            check(deliver(p,db,d,keys,enrolled,cust,n),'ACK_RECOVERED')
            check(deliver(p,db,d,keys,enrolled,cust,n),'ALREADY_ACKED')
            with sqlite3.connect(p) as c: assert c.execute('SELECT count(*) FROM anchors').fetchone()[0]==n+1
            prev=digest(r); old=h
        with sqlite3.connect(p) as c: c.execute('UPDATE outbox SET ack=? WHERE n=3',(bytes(64),))
        check(deliver(p,db,d,keys,enrolled,cust,3),'REJECT_ACK')
        check(deliver(p,db,d,keys,enrolled,cust,4),'HOLD_MISSING')
    print(json.dumps(dict(checks=sum(counts.values()),results=counts),sort_keys=True))
if __name__=='__main__': run()
