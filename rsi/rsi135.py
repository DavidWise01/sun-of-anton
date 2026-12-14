"""Integrated local signature and historical receipt verification; no restoration."""
import rsi134 as signatures
from rsi133 import *

def integrated(trusted,p,db,keys,d,cust,pin,rows,claim,sig):
    if trusted is None: return 'HOLD_ISSUER'
    if raw(trusted) in keys or raw(trusted)==raw(cust): return 'REJECT_ISSUER_ROLE'
    state=signatures.verify_signed(trusted,claim,sig)
    if state!='AUTHENTICATED': return state
    return reproduce(p,db,keys,d,cust,pin,rows,claim)

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI135').digest()
    signer=Ed25519PrivateKey.generate(); trusted=signer.public_key(); other=Ed25519PrivateKey.generate()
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
            check(state=='QUALIFIED','issued'); sig=signer.sign(signatures.TAG+claim)
            def verify(k,c,s,r=suffix,ref=pin): return integrated(k,p,q,keys,d,pub,ref,r,c,s)
            check(verify(trusted,claim,sig)=='VERIFIED','verified')
            check(verify(other.public_key(),claim,sig)=='REJECT_SIGNATURE','wrong_key')
            check(verify(None,claim,sig)=='HOLD_ISSUER','missing_key')
            check(verify(pub,claim,cust.sign(signatures.TAG+claim))=='REJECT_ISSUER_ROLE','custodian_role')
            check(verify(priv[0].public_key(),claim,priv[0].sign(signatures.TAG+claim))=='REJECT_ISSUER_ROLE','observer_role')
            check(verify(trusted,claim,sig[:-1])=='REJECT_FORMAT','truncated')
            check(verify(trusted,claim,sig[:-1]+bytes([sig[-1]^1]))=='REJECT_SIGNATURE','changed_signature')
            check(verify(trusted,claim,signer.sign(b'other\0'+claim))=='REJECT_SIGNATURE','wrong_domain')
            check(verify(trusted,claim,sig,suffix[:-1])=='HOLD_INCOMPLETE','incomplete')
            check(verify(trusted,claim,sig,ref=None)=='HOLD_NO_PIN','missing_pin')
            for field in json.loads(claim):
                body=json.loads(claim); body[field]=True if field=='restoration' else 'contradiction'
                changed=json.dumps(body,sort_keys=True,separators=(',',':')).encode()
                check(verify(trusted,changed,signer.sign(signatures.TAG+changed))=='REJECT_RECEIPT','signed_contradiction')
            check((q.read_bytes(),p.read_bytes())==before,'unchanged')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
