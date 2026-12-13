"""Offline lossless observer classifications; no independent observer claim."""
from rsi108 import reflect
from itertools import product
import json

def record(states):
    if type(states) is not tuple or len(states)!=3 or any(type(v) is not int or v not in (-1,0,1) for v in states):
        raise ValueError('observations')
    return bytes(v+1 for v in (*states,reflect(states)))

def restore(payload):
    if type(payload) is not bytes or len(payload)!=4 or any(v>2 for v in payload): raise ValueError('format')
    states=tuple(v-1 for v in payload[:3])
    if payload!=record(states): raise ValueError('decision')
    return states,payload[3]-1

def run():
    counts=dict(roundtrips=0,decision_mutations=0,malformed=0)
    for s in product((-1,0,1),repeat=3):
        r=record(s)
        assert restore(r)==(s,min(s)); counts['roundtrips']+=1
        for v in range(3):
            if v==r[3]: continue
            try: restore(r[:3]+bytes([v]))
            except ValueError: counts['decision_mutations']+=1
            else: raise AssertionError('altered decision accepted')
    for bad in (None,b'',bytes(3),bytes(5),b'\x03\x00\x00\x00'):
        try: restore(bad)
        except ValueError: counts['malformed']+=1
        else: raise AssertionError('malformed accepted')
    return dict(counts=counts,checks=sum(counts.values()))
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
