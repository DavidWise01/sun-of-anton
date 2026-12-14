"""Offline recovery payload validation against a trusted fixed inventory."""
from rsi110 import issue, verify, raw, Ed25519PrivateKey, sha256
import json

def qualify(keys,d,start,prior,expected,rows):
    if expected is None: return 'HOLD_NO_REFERENCE'
    if len(rows)<len(expected): return 'HOLD_INCOMPLETE'
    if len(rows)!=len(expected): return 'REJECT_COUNT'
    for i,(n,e,v,b) in enumerate(rows):
        if n!=start+i or len(b)!=528: return 'REJECT_FORMAT'
        parts=[b[j:j+176] for j in range(0,528,176)]
        if verify(parts,keys,d,n,e,v)!='MATCH': return 'REJECT_SIGNATURE'
        prior=sha256(b'RSI113/step'+prior+n.to_bytes(8,'big')+e+bytes([v+1])+b''.join(sorted(parts))).digest()
        if prior!=expected[i]: return 'REJECT_COMMITMENT'
    return 'QUALIFIED'

def run():
    p=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in p}; d=sha256(b'RSI128').digest(); g=sha256(b'RSI113/genesis'+d+b''.join(sorted(keys))).digest(); h=g; rows=[]; pins=[]; counts={}
    for n in range(6):
        e=sha256(bytes([n])).digest(); b=b''.join(sorted(issue(k,d,n,e,v) for k,v in zip(p,(-1,0,1)))); rows.append((n,e,-1,b)); h=sha256(b'RSI113/step'+h+n.to_bytes(8,'big')+e+bytes([0])+b).digest(); pins.append(h)
    def check(got,want):
        assert got==want,(got,want); counts[want]=counts.get(want,0)+1
    for i in range(6):
        for j in range(i+1,7):
            prior=pins[i-1] if i else g; a=rows[i:j]; ref=pins[i:j]
            check(qualify(keys,d,i,prior,ref,a),'QUALIFIED')
            check(qualify(keys,d,i,prior,ref,a[:-1]),'HOLD_INCOMPLETE')
            check(qualify(keys,d,i,prior,ref,a+[a[-1]]),'REJECT_COUNT')
            check(qualify(keys,d,i,bytes(32),ref,a),'REJECT_COMMITMENT')
            n,e,v,b=a[0]; check(qualify(keys,d,i,prior,ref,[(n+1,e,v,b)]+a[1:]),'REJECT_FORMAT')
            check(qualify(keys,d,i,prior,ref,[(n,e,v,b[:-1]+bytes([b[-1]^1]))]+a[1:]),'REJECT_SIGNATURE')
    check(qualify(keys,d,0,g,None,rows),'HOLD_NO_REFERENCE')
    return dict(checks=sum(counts.values()),results=counts)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
