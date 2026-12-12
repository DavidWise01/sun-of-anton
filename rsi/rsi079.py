"""Local 3-of-3 signed checkpoint verifier; no independent custody claim."""
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from cryptography.exceptions import InvalidSignature
from itertools import product
from pathlib import Path
import tempfile
from rsi077 import G, CAP, init, admit, digest
from rsi078 import inspect

def raw(k): return k.public_bytes(Encoding.Raw, PublicFormat.Raw)
def message(n,h):
    if type(n)!=int or not 0<=n<=CAP or type(h)!=str or len(h)!=64 or any(c not in '0123456789abcdef' for c in h): raise ValueError('pin')
    return b'RSI079/PIN\0'+n.to_bytes(8,'big')+bytes.fromhex(h)
def verify(path,pin,keys,sigs):
    if len(keys)!=3 or len(set(raw(k) for k in keys))!=3: return 'REJECT_ENROLLMENT'
    try: m=message(*pin)
    except (ValueError,TypeError): return 'REJECT_PIN'
    if set(sigs)-set(range(3)): return 'REJECT_WITNESS'
    for i,s in sigs.items():
        try: keys[i].verify(s,m)
        except (InvalidSignature,TypeError,ValueError): return 'REJECT_SIGNATURE'
    if len(sigs)!=3: return 'HOLD_QUORUM'
    return inspect(path,pin)

def run():
    private=[Ed25519PrivateKey.generate() for _ in range(3)]
    keys=[k.public_key() for k in private]
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/'live.db'; init(p); assert admit(p,'a',G); h=digest(1,'a',G); pin=(1,h)
        m=message(*pin); good=[k.sign(m) for k in private]; counts={}
        for states in product((-1,0,1),repeat=3):
            sigs={i:(good[i] if s==1 else bytes(64)) for i,s in enumerate(states) if s!=0}
            want='REJECT_SIGNATURE' if -1 in states else 'HOLD_QUORUM' if 0 in states else 'MATCH'
            got=verify(p,pin,keys,sigs); assert got==want,(states,got); counts[got]=counts.get(got,0)+1
        sigs=dict(enumerate(good))
        assert verify(p,pin,[keys[0]]*3,sigs)=='REJECT_ENROLLMENT'
        assert verify(p,(1,G),keys,sigs)=='REJECT_SIGNATURE'
        assert verify(p,pin,keys,{**sigs,3:good[0]})=='REJECT_WITNESS'
        stale=Path(d)/'stale.db'; init(stale); assert verify(stale,pin,keys,sigs)=='REJECT_ROLLBACK'
        fork=Path(d)/'fork.db'; init(fork); assert admit(fork,'b',G); assert verify(fork,pin,keys,sigs)=='REJECT_FORK'
        assert admit(p,'c',h); assert verify(p,pin,keys,sigs)=='HOLD_UNPINNED_SUFFIX'
        print(counts); print('PASS: 27 witness assignments + 6 controls')
if __name__=='__main__': run()
