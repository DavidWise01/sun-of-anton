"""RSI092: read-only authenticated checkpoint succession; trusted inputs external."""
import json, tempfile
from pathlib import Path
from itertools import product
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from cryptography.exceptions import InvalidSignature
from rsi081 import msg, pack
from rsi083 import G, CAP, init, append, inspect

def raw(k): return k.public_bytes(Encoding.Raw, PublicFormat.Raw)
def encode(d,n,old,new):
    if type(n)!=int or not 1<=n<=CAP or any(type(v)!=bytes or len(v)!=32 for v in (d,old,new)) or old==new: raise ValueError('transition')
    return b'RSI092\0'+d+n.to_bytes(8,'big')+old+new

def authorize(path,enrolled,domain,pin,keys,proposal,sigs):
    if len(keys)!=3 or len({raw(k) for k in keys})!=3: return 'REJECT_ENROLLMENT'
    if pin is None: return 'HOLD_NO_PIN'
    d,n,old,new=proposal
    try: m=encode(d,n,old,new)
    except (ValueError,TypeError): return 'REJECT_FORMAT'
    if d!=domain: return 'REJECT_DOMAIN'
    if n!=pin[0]+1 or old!=pin[1]: return 'REJECT_PREDECESSOR'
    if set(sigs)-{0,1,2}: return 'REJECT_WITNESS'
    for i,s in sigs.items():
        try: keys[i].verify(s,m)
        except (InvalidSignature,ValueError,TypeError): return 'REJECT_SIGNATURE'
    if len(sigs)!=3: return 'HOLD_QUORUM'
    if inspect(path,enrolled,pin)!='HOLD_SUFFIX': return 'HOLD_PREDECESSOR_ARCHIVE'
    if inspect(path,enrolled,(n,new))!='MATCH': return 'HOLD_SUCCESSOR_ARCHIVE'
    return 'AUTHORIZED'

def run():
    private=[Ed25519PrivateKey.generate() for _ in range(3)]; keys=[k.public_key() for k in private]
    d=bytes(32); w=raw(keys[0]); enrolled={(d,w)}; a,b=bytes(32),bytes([1])*32
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'archive.db'; init(p); pin=(0,G)
        e=pack(d,w,1,a,private[0].sign(msg(d,1,a)),b,private[0].sign(msg(d,1,b)))
        n,h=append(p,enrolled,pin,e); proposal=(d,n,G,h); m=encode(*proposal); good={i:k.sign(m) for i,k in enumerate(private)}; counts={}
        for states in product((-1,0,1),repeat=3):
            sigs={i:good[i] if s==1 else bytes(64) for i,s in enumerate(states) if s!=0}
            got=authorize(p,enrolled,d,pin,keys,proposal,sigs); want='REJECT_SIGNATURE' if -1 in states else 'HOLD_QUORUM' if 0 in states else 'AUTHORIZED'; assert got==want; counts[got]=counts.get(got,0)+1
        def check(want,**kw):
            args=dict(path=p,enrolled=enrolled,domain=d,pin=pin,keys=keys,proposal=proposal,sigs=good); args.update(kw); assert authorize(**args)==want
        check('REJECT_ENROLLMENT',keys=[keys[0]]*3)
        check('HOLD_NO_PIN',pin=None)
        check('REJECT_DOMAIN',domain=b)
        check('REJECT_PREDECESSOR',pin=(1,h))
        check('REJECT_PREDECESSOR',proposal=(d,2,G,h))
        check('REJECT_SIGNATURE',proposal=(d,n,G,b))
        check('REJECT_SIGNATURE',keys=[keys[0],keys[1],Ed25519PrivateKey.generate().public_key()])
        check('REJECT_WITNESS',sigs={**good,3:good[0]})
        check('HOLD_PREDECESSOR_ARCHIVE',path=Path(t)/'missing.db')
        altered=(d,n,G,b); check('HOLD_SUCCESSOR_ARCHIVE',proposal=altered,sigs={i:k.sign(encode(*altered)) for i,k in enumerate(private)})
    report=dict(witness_configurations=counts,additional_controls=10,total=37,message_bytes=len(m)); print(json.dumps(report,sort_keys=True)); return report
if __name__=='__main__': run()
