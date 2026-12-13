"""Signed anchor chain; trusted custodian and highwater are caller inputs."""
import hashlib, json
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
TAG=b'RSI095\0'
ZERO=bytes(32)
def digest(b): return hashlib.sha256(b).digest()
def message(d,n,h,c,prev):
    if type(n)!=int or not 0<=n<=1024 or any(type(x)!=bytes or len(x)!=32 for x in (d,h,c,prev)): raise ValueError('format')
    return TAG+d+n.to_bytes(8,'big')+h+c+prev
def issue(key,d,n,h,c,prev):
    m=message(d,n,h,c,prev); return m+key.sign(m)
def verify(rows,key,domain,pin):
    if pin is None: return 'HOLD_NO_PIN'
    if type(pin)!=tuple or len(pin)!=2 or type(pin[0])!=int or not 0<=pin[0]<=1024 or type(pin[1])!=bytes or len(pin[1])!=32: return 'REJECT_PIN'
    if len(rows)>1025: return 'REJECT_CAPACITY'
    heads=[]; prev=ZERO
    for n,r in enumerate(rows):
        if type(r)!=bytes or len(r)!=207: return 'REJECT_FORMAT'
        m,s=r[:-64],r[-64:]
        if m[:7]!=TAG or m[7:39]!=domain: return 'REJECT_DOMAIN'
        if int.from_bytes(m[39:47],'big')!=n or m[111:143]!=prev: return 'REJECT_SUCCESSION'
        try: key.verify(s,m)
        except InvalidSignature: return 'REJECT_SIGNATURE'
        prev=digest(r); heads.append(prev)
    n,h=pin
    if n>=len(heads): return 'REJECT_ROLLBACK'
    if heads[n]!=h: return 'REJECT_FORK'
    return 'MATCH' if n==len(heads)-1 else 'HOLD_SUFFIX'
def run():
    k=Ed25519PrivateKey.generate(); pub=k.public_key(); d=digest(b'domain'); rows=[]; prev=ZERO
    for n in range(10):
        r=issue(k,d,n,digest(b'h'+bytes([n])),digest(b'c'+bytes([n])),prev); rows.append(r); prev=digest(r)
    counts={}
    for i in range(10):
        for j in range(10):
            got=verify(rows[:i+1],pub,d,(j,digest(rows[j])))
            assert got==('MATCH' if i==j else 'REJECT_ROLLBACK' if i<j else 'HOLD_SUFFIX'); counts[got]=counts.get(got,0)+1
    pin=(9,digest(rows[-1])); controls=0
    def check(rs,key,dom,p,want):
        nonlocal controls
        assert verify(rs,key,dom,p)==want; controls+=1
    check(rows,pub,d,None,'HOLD_NO_PIN')
    check(rows,Ed25519PrivateKey.generate().public_key(),d,pin,'REJECT_SIGNATURE')
    check(rows,pub,ZERO,pin,'REJECT_DOMAIN')
    check(rows[:4]+rows[5:],pub,d,pin,'REJECT_SUCCESSION')
    check(rows+[rows[-1]],pub,d,pin,'REJECT_SUCCESSION')
    check(rows[:-1]+[rows[-1][:-1]],pub,d,pin,'REJECT_FORMAT')
    fork=rows[:5]; prev=digest(fork[-1])
    for n in range(5,10):
        r=issue(k,d,n,digest(b'alt'+bytes([n])),digest(b'c'+bytes([n])),prev); fork.append(r); prev=digest(r)
    check(fork,pub,d,pin,'REJECT_FORK')
    check(fork,pub,d,(9,prev),'MATCH')
    check(fork,pub,d,(4,digest(rows[4])),'HOLD_SUFFIX')
    for offset in (47,79,143):
        bad=bytearray(rows[-1]); bad[offset]^=1
        check(rows[:-1]+[bytes(bad)],pub,d,pin,'REJECT_SIGNATURE')
    report=dict(matrix=counts,additional_controls=controls,total=100+controls,record_bytes=len(rows[0])); print(json.dumps(report,sort_keys=True))
if __name__=='__main__': run()
