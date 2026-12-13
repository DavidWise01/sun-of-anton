"""Local signed temporal pin verification; no action authority."""
from rsi113 import *
from cryptography.exceptions import InvalidSignature
TAG=b'RSI114\0'
def attest(k,d,n,h):
    if type(n) is not int or not 0<=n<=1024 or len(d)!=32 or len(h)!=32: raise ValueError('format')
    m=TAG+d+n.to_bytes(8,'big')+h
    return m+k.sign(m)
def check_anchor(path,keys,d,cust,record):
    if record is None: return 'HOLD_NO_PIN'
    if type(record) is not bytes or len(record)!=143 or record[:39]!=TAG+d: return 'REJECT_FORMAT'
    if raw(cust) in keys: return 'REJECT_CUSTODIAN'
    try: cust.verify(record[79:],record[:79])
    except InvalidSignature: return 'REJECT_SIGNATURE'
    return compare(path,keys,d,(int.from_bytes(record[39:47],'big'),record[47:79]))
def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    k=Ed25519PrivateKey.generate(); d=sha256(b'RSI114').digest(); counts={}
    def check(got,want):
        assert got==want,(got,want)
        counts[got]=counts.get(got,0)+1
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'live'; initialize(p); copies=[]; pins=[]
        for n in range(10):
            e=sha256(bytes([n])).digest()
            rows=[issue(x,d,n,e,v) for x,v in zip(priv,(-1,0,1))]
            assert retain(p,keys,d,n,e,-1,rows)=='RETAINED'
            q=Path(t)/str(n)
            with sqlite3.connect(p) as a,sqlite3.connect(q) as b: a.backup(b)
            copies.append(q); pins.append(attest(k,d,n,heads(p,keys,d)[-1]))
        for i,q in enumerate(copies):
            for j,pin in enumerate(pins):
                check(check_anchor(q,keys,d,k.public_key(),pin),'MATCH' if i==j else 'REJECT_ROLLBACK' if i<j else 'HOLD_SUFFIX')
        check(check_anchor(p,keys,d,k.public_key(),None),'HOLD_NO_PIN')
        check(check_anchor(p,keys,d,Ed25519PrivateKey.generate().public_key(),pins[-1]),'REJECT_SIGNATURE')
        check(check_anchor(p,keys,d,priv[0].public_key(),pins[-1]),'REJECT_CUSTODIAN')
        check(check_anchor(p,keys,d,k.public_key(),pins[-1][:-1]),'REJECT_FORMAT')
        check(check_anchor(p,keys,d,k.public_key(),attest(k,d,9,bytes(32))),'REJECT_FORK')
        check(check_anchor(p,keys,d,k.public_key(),pins[-1][:-1]+bytes([pins[-1][-1]^1])),'REJECT_SIGNATURE')
    return dict(results=counts,checks=sum(counts.values()),retention_assertions=10)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
