"""Local deterministic qualification receipt; not restoration authority."""
import rsi130 as reservation
from rsi130 import *

def receipt(p,db,keys,d,cust,pin,rows):
    try:
        if Path(p).resolve().samefile(db): return 'HOLD_ALIAS',None
        with closing(sqlite3.connect(Path(db).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as a:
            a.execute('BEGIN IMMEDIATE')
            with closing(sqlite3.connect(Path(p).resolve().as_uri()+'?mode=rw',uri=True,timeout=.05)) as b:
                b.execute('BEGIN IMMEDIATE')
                frozen=tuple((n,e,v,blob) for n,e,v,blob in rows)
                state=reservation.base.bound(p,db,keys,d,cust,pin,frozen)
                if state!='QUALIFIED': return state,None
                local=heads(db,keys,d)
                payload=[[n,e.hex(),v,blob.hex()] for n,e,v,blob in frozen]
                body=dict(schema='RSI132',domain=d.hex(),observers=sorted(k.hex() for k in keys),custodian=raw(cust).hex(),pin=[pin[0],pin[1].hex()],original=local[-1].hex() if local else None,start=len(local),count=len(frozen),payload_sha256=sha256(json.dumps(payload,separators=(',',':')).encode()).hexdigest(),result=state,restoration=False)
                encoded=json.dumps(body,sort_keys=True,separators=(',',':')).encode()
                return state,encoded
    except (OSError,sqlite3.Error,ValueError,TypeError,IndexError,AttributeError): return 'HOLD_ERROR',None

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI132').digest()
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; q=Path(t)/'empty'; initialize(db); initialize(q); create(p,d,pub); pin=(-1,ZERO); rows=[]; prior=None
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs)=='RETAINED','observation'); rows.append((n,e,-1,b''.join(sorted(obs))))
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1]); check(retain_anchor(p,db,keys,d,pub,pin,r)=='RETAINED','anchor'); pin=(n,sha256(r).digest())
            before=(p.read_bytes(),q.read_bytes()); state,out=receipt(p,q,keys,d,pub,pin,rows)
            check(state=='QUALIFIED' and out is not None,'qualified'); check(receipt(p,q,keys,d,pub,pin,rows)==(state,out),'deterministic')
            body=json.loads(out); check(body['pin']==[n,pin[1].hex()] and body['count']==n+1 and body['start']==0 and body['original'] is None,'reference')
            check(body['restoration'] is False,'no_authority'); check(out!=prior,'distinct'); prior=out
            check(receipt(p,q,keys,d,pub,pin,rows[:-1])==('HOLD_INCOMPLETE',None),'incomplete')
            check(receipt(p,q,keys,d,pub,None,rows)==('HOLD_NO_PIN',None),'missing_pin')
            check((p.read_bytes(),q.read_bytes())==before,'unchanged')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
