"""Local signed observation fixture; no independent observer or action authority."""
from itertools import product, permutations
from hashlib import sha256
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from cryptography.exceptions import InvalidSignature
import json
TAG=b'RSI110\0'
def raw(k): return k.public_bytes(Encoding.Raw,PublicFormat.Raw)
def issue(k,d,n,e,v):
    assert v in (-1,0,1)
    m=TAG+d+n.to_bytes(8,'big')+raw(k.public_key())+e+bytes([v+1])
    return m+k.sign(m)
def verify(rows,keys,d,n,e,decision):
    if len(keys)!=3 or len(set(keys))!=3 or len(rows)>3: return 'REJECT'
    seen={}
    for r in rows:
        if type(r) is not bytes or len(r)!=176 or r[:47]!=TAG+d+n.to_bytes(8,'big') or r[79:111]!=e or r[111]>2: return 'REJECT'
        k=r[47:79]
        if k not in keys or k in seen: return 'REJECT'
        try: keys[k].verify(r[112:],r[:112])
        except InvalidSignature: return 'REJECT'
        seen[k]=r[111]-1
    if len(seen)!=3: return 'HOLD'
    return 'MATCH' if type(decision) is int and decision==min(seen.values()) else 'REJECT'
def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys={raw(k.public_key()):k.public_key() for k in priv}
    d=sha256(b'domain').digest(); e=sha256(b'fixture').digest(); n=1
    counts=dict(permutations=0,decision=0,missing=0,mutations=0,other=0)
    for s in product((-1,0,1),repeat=3):
        rows=[issue(k,d,n,e,v) for k,v in zip(priv,s)]
        for p in permutations(rows):
            assert verify(p,keys,d,n,e,min(s))=='MATCH'; counts['permutations']+=1
        for v in (-1,0,1):
            if v!=min(s):
                assert verify(rows,keys,d,n,e,v)=='REJECT'; counts['decision']+=1
        for i in range(3):
            assert verify(rows[:i]+rows[i+1:],keys,d,n,e,min(s))=='HOLD'; counts['missing']+=1
    rows=[issue(k,d,n,e,1) for k in priv]
    for i in range(3):
        for bit in range(176*8):
            b=bytearray(rows[i]); b[bit//8]^=1<<(bit%8); t=rows.copy(); t[i]=bytes(b)
            assert verify(t,keys,d,n,e,1)=='REJECT'; counts['mutations']+=1
    for t in ([rows[0],rows[0],rows[2]], [issue(Ed25519PrivateKey.generate(),d,n,e,1),*rows[1:]], [issue(priv[0],d,n+1,e,1),*rows[1:]], [issue(priv[0],d,n,bytes(32),1),*rows[1:]]):
        assert verify(t,keys,d,n,e,1)=='REJECT'; counts['other']+=1
    return dict(counts=counts,checks=sum(counts.values()))
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
