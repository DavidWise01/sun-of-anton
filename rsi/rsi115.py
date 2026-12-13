"""Read-only local custody succession verification against a trusted pin."""
from rsi113 import *
from cryptography.exceptions import InvalidSignature
TAG=b'RSI115\0'
ZERO=bytes(32)
def issue_anchor(k,d,n,h,prev):
    m=TAG+d+n.to_bytes(8,'big')+h+prev
    return m+k.sign(m)
def classify(path,keys,d,cust,records,pin):
    if pin is None: return 'HOLD_NO_PIN'
    if raw(cust) in keys: return 'REJECT_CUSTODIAN'
    if len(records)>1025: return 'REJECT_CAPACITY'
    prev=ZERO; chain=[]
    for n,r in enumerate(records):
        if type(r) is not bytes or len(r)!=175 or r[:47]!=TAG+d+n.to_bytes(8,'big') or r[79:111]!=prev: return 'REJECT_FORMAT'
        try: cust.verify(r[111:],r[:111])
        except InvalidSignature: return 'REJECT_SIGNATURE'
        prev=sha256(r).digest(); chain.append(prev)
    n,h=pin
    if n>=len(chain): return 'REJECT_ROLLBACK'
    if chain[n]!=h: return 'REJECT_FORK'
    try: local=heads(path,keys,d)
    except (ValueError,sqlite3.Error,TypeError): return 'HOLD_CORRUPT'
    if len(local)<len(records): return 'HOLD_DATABASE_BEHIND'
    if any(r[47:79]!=local[i] for i,r in enumerate(records)): return 'REJECT_BINDING'
    return 'MATCH' if n==len(chain)-1 and len(local)==len(chain) else 'HOLD_SUFFIX'
def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI115').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want); counts[got]=counts.get(got,0)+1
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'live'; initialize(p); rows=[]; copies=[]
        for n in range(10):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            assert retain(p,keys,d,n,e,-1,obs)=='RETAINED'
            rows.append(issue_anchor(cust,d,n,heads(p,keys,d)[-1],sha256(rows[-1]).digest() if rows else ZERO))
            q=Path(t)/str(n)
            with sqlite3.connect(p) as a,sqlite3.connect(q) as b: a.backup(b)
            copies.append(q)
        for i,q in enumerate(copies):
            for j in range(10):
                check(classify(q,keys,d,pub,rows[:j+1],(j,sha256(rows[j]).digest())),'MATCH' if i==j else 'HOLD_DATABASE_BEHIND' if i<j else 'HOLD_SUFFIX')
        pin=(9,sha256(rows[-1]).digest())
        check(classify(p,keys,d,pub,rows[:-1],pin),'REJECT_ROLLBACK')
        check(classify(p,keys,d,pub,rows,None),'HOLD_NO_PIN')
        check(classify(p,keys,d,pub,rows[:4]+rows[5:],pin),'REJECT_FORMAT')
        bad=rows[:-1]+[issue_anchor(cust,d,9,ZERO,sha256(rows[-2]).digest())]
        check(classify(p,keys,d,pub,bad,pin),'REJECT_FORK')
        check(classify(p,keys,d,pub,bad,(9,sha256(bad[-1]).digest())),'REJECT_BINDING')
        check(classify(p,keys,d,priv[0].public_key(),rows,pin),'REJECT_CUSTODIAN')
        check(classify(p,keys,d,Ed25519PrivateKey.generate().public_key(),rows,pin),'REJECT_SIGNATURE')
    return dict(checks=sum(counts.values()),results=counts,retention_assertions=10)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
