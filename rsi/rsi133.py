"""Independent receipt reconstruction for local recovery evidence; no restoration."""
import rsi132 as issuer
from rsi130 import *

def reproduce(p,db,keys,d,cust,pin,rows,claim):
    if type(claim) is not bytes or len(claim)>4096: return 'REJECT_RECEIPT'
    try:
        if Path(p).samefile(db): return 'HOLD_ALIAS'
        with closing(sqlite3.connect(Path(db).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as a, closing(sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as b:
            a.execute('BEGIN IMMEDIATE'); b.execute('BEGIN IMMEDIATE')
            frozen=tuple(rows)
            state=bound(p,db,keys,d,cust,pin,frozen)
            if state!='QUALIFIED': return state
            prefix=heads(db,keys,d)
            payload=json.dumps([[n,e.hex(),v,blob.hex()] for n,e,v,blob in frozen],separators=(',',':')).encode()
            fields={'schema':'RSI132','domain':d.hex(),'observers':sorted(k.hex() for k in keys),'custodian':raw(cust).hex(),'pin':[pin[0],pin[1].hex()],'original':prefix[-1].hex() if prefix else None,'start':len(prefix),'count':len(frozen),'payload_sha256':sha256(payload).hexdigest(),'result':'QUALIFIED','restoration':False}
            expected=json.dumps(fields,sort_keys=True,separators=(',',':')).encode()
            return 'VERIFIED' if claim==expected else 'REJECT_RECEIPT'
    except (OSError,sqlite3.Error,ValueError,TypeError,IndexError,AttributeError): return 'HOLD_ERROR'

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI133').digest()
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); rows=[]; copies=[]
        for n in range(3):
            q=Path(t)/str(n)
            with closing(sqlite3.connect(db)) as a,closing(sqlite3.connect(q)) as b: a.backup(b)
            copies.append(q)
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED','anchor'); pin=(n,sha256(r).digest())
        for i,q in enumerate(copies):
            before=(q.read_bytes(),p.read_bytes()); suffix=rows[i:]; state,claim=issuer.receipt(p,q,keys,d,pub,pin,suffix)
            check(state=='QUALIFIED','issued'); check(reproduce(p,q,keys,d,pub,pin,suffix,claim)=='VERIFIED','verified')
            for field in json.loads(claim):
                body=json.loads(claim); body[field]=True if field=='restoration' else 'contradiction'
                changed=json.dumps(body,sort_keys=True,separators=(',',':')).encode()
                check(reproduce(p,q,keys,d,pub,pin,suffix,changed)=='REJECT_RECEIPT','field_rejection')
            check(reproduce(p,q,keys,d,pub,pin,suffix,claim+b' ')=='REJECT_RECEIPT','noncanonical')
            check(reproduce(p,q,keys,d,pub,pin,suffix[:-1],claim)=='HOLD_INCOMPLETE','incomplete')
            check((q.read_bytes(),p.read_bytes())==before,'unchanged')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
