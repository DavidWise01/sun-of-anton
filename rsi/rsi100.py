"""Preconsumption outbox prototype; local stores, caller-retained trust."""
from rsi099 import *
import hashlib
from rsi083 import step

def prepare_local(db,d,keys,enrolled,priv,cust,pin,e):
    n=pin[0]+1
    local=snapshot(db,d,keys,enrolled); _,oldn,h,c=local[-1]
    if oldn!=n-1: raise ValueError('ordinal')
    new=step(n,h,e); proposal=(d,n,h,new); m=encode(*proposal)
    ss=b''.join(k.sign(m) for k in priv)
    ch=hashlib.sha256(b'RSI094/STEP'+c+m+ss).digest()
    r=issue(cust,d,n,new,ch,pin[1]); intent=prepare(d,pin,r,priv[0])
    with sqlite3.connect(db) as q:
        q.execute('PRAGMA synchronous=FULL')
        q.execute('INSERT INTO pending VALUES(?,?,?,?,?,?,NULL)',(n,pin[1],e,m,ss,r+intent))
    return n

def resume(db,p,d,keys,enrolled,cust,n,stop=''):
    pub=cust.public_key()
    with sqlite3.connect(db) as q: row=q.execute('SELECT prev,e,m,ss,payload,ack FROM pending WHERE n=?',(n,)).fetchone()
    if row is None: return 'HOLD_MISSING'
    prev,e,m,ss,payload,ack=row
    r,intent=payload[:207],payload[207:]
    if len(payload)!=382 or len(ss)!=192 or len(m)!=111: return 'HOLD_FORMAT'
    old,new=m[47:79],m[79:111]; proposal=(d,n,old,new)
    if m!=encode(*proposal): return 'HOLD_FORMAT'
    try:
        for i,k in enumerate(keys): k.verify(ss[i*64:(i+1)*64],m)
        pub.verify(r[-64:],r[:-64]); keys[0].verify(intent[-64:],intent[:-64])
    except InvalidSignature: return 'REJECT_SIGNATURE'
    if intent[:-64]!=b'RSI098\0'+d+(n-1).to_bytes(8,'big')+prev+digest(r): return 'REJECT_INTENT'
    local=snapshot(db,d,keys,enrolled)
    if len(local)==n:
        if ack is not None: return 'HOLD_ROLLBACK'
        with sqlite3.connect(db) as q: existing=q.execute('SELECT e,h FROM archive WHERE n=?',(n,)).fetchone()
        if existing is None:
            if append(db,enrolled,(n-1,old),e)!=(n,new): return 'HOLD_APPEND'
        elif existing!=(e,new): return 'HOLD_STAGED'
        if stop=='staged': return 'STOP_STAGED'
        result=consume(db,enrolled,keys,proposal,{i:ss[i*64:(i+1)*64] for i in range(3)})
        if result!='CONSUMED': return result
    elif len(local)!=n+1: return 'HOLD_ORDINAL'
    if stop=='consumed': return 'STOP_CONSUMED'
    # Completed retries must verify current ledger AND exact custody history.
    if ack is None:
        result=reconcile(p,db,d,keys,enrolled,pub,(n-1,prev),r,intent,keys[0])
        if result not in ('ACK_COMMITTED','ACK_RECOVERED'): return result
        if stop=='custody': return 'STOP_CUSTODY'
    with sqlite3.connect(p) as q:
        rows=[v for v, in q.execute('SELECT r FROM anchors ORDER BY n')]
        acks=q.execute('SELECT n,intent FROM acks ORDER BY n').fetchall()
    if len(rows)!=n+1 or rows[-1]!=r or len(acks)!=n: return 'HOLD_CUSTODY'
    for i,(j,v) in enumerate(acks,1):
        mm=b'RSI098\0'+d+(i-1).to_bytes(8,'big')+digest(rows[i-1])+digest(rows[i])
        if j!=i or len(v)!=175 or v[:-64]!=mm: return 'HOLD_CUSTODY'
        try: keys[0].verify(v[-64:],mm)
        except InvalidSignature: return 'HOLD_CUSTODY'
    if acks[-1][1]!=intent or integrated(db,d,keys,enrolled,rows,pub,(n,digest(r)))!='MATCH': return 'HOLD_BINDING'
    am=ack_message(d,n,r,intent)
    if ack is not None:
        try: pub.verify(ack,am)
        except InvalidSignature: return 'REJECT_ACK'
        return 'VERIFIED_COMPLETE'
    sig=cust.sign(am)
    with sqlite3.connect(db) as q:
        q.execute('PRAGMA synchronous=FULL'); cur=q.execute('UPDATE pending SET ack=? WHERE n=? AND ack IS NULL AND payload=? AND m=? AND ss=? AND e=? AND prev=?',(sig,n,payload,m,ss,e,prev))
        if cur.rowcount!=1: return 'HOLD_CHANGED'
    return 'ACKNOWLEDGED'

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in priv]; cust=Ed25519PrivateKey.generate(); d=digest(b'RSI100'); enrolled={(d,raw(keys[0]))}; counts={}
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'ledger'; p=Path(t)/'custody'; setup(db,d,keys)
        g=issue(cust,*snapshot(db,d,keys,enrolled)[0],ZERO); init_registry(p,d,cust.public_key(),g)
        with sqlite3.connect(p) as q: q.execute('CREATE TABLE acks(n INTEGER PRIMARY KEY,intent BLOB NOT NULL)')
        with sqlite3.connect(db) as q: q.execute('CREATE TABLE pending(n INTEGER PRIMARY KEY,prev BLOB,e BLOB,m BLOB,ss BLOB,payload BLOB,ack BLOB)')
        pin=(0,digest(g))
        for n in range(1,4):
            a,b=bytes(32),bytes([1])*32; e=pack(d,raw(keys[0]),n,a,priv[0].sign(msg(d,n,a)),b,priv[0].sign(msg(d,n,b)))
            assert prepare_local(db,d,keys,enrolled,priv,cust,pin,e)==n
            args=(db,p,d,keys,enrolled,cust,n)
            check(str(len(snapshot(db,d,keys,enrolled))-1==n-1),'True')
            for phase in ('staged','consumed','custody'): check(resume(*args,phase),'STOP_'+phase.upper())
            check(resume(*args),'ACKNOWLEDGED'); check(resume(*args),'VERIFIED_COMPLETE')
            with sqlite3.connect(p) as q: pin=(n,digest(q.execute('SELECT r FROM anchors WHERE n=?',(n,)).fetchone()[0]))
        with sqlite3.connect(p) as q: q.execute('UPDATE acks SET intent=? WHERE n=1',(b'bad',))
        check(resume(*args),'HOLD_CUSTODY')
    print(json.dumps(dict(checks=sum(counts.values()),results=counts),sort_keys=True))
if __name__=='__main__': run()
