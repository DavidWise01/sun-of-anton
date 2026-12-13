"""Offline three-observer agreement over synthetic populations."""
from itertools import product
from hashlib import sha256
from rsi107 import commitment, compare
import json

def reflect(observations):
    if type(observations) is not tuple or len(observations)!=3 or any(type(v) is not int or v not in (-1,0,1) for v in observations):
        return -1
    return min(observations)

def run():
    counts={'-1':0,'0':0,'1':0}
    checks=0
    for trial in range(9):
        a=[sha256(bytes([trial,i])).digest() for i in range(6)]
        pin=commitment(a)
        fixtures={-1:(a[:-1],pin),0:(a,None),1:(a[::-1],pin)}
        for states in product((-1,0,1),repeat=3):
            observed=tuple(compare(*fixtures[s]) for s in states)
            assert observed==states
            checks+=1
            expected=-1 if -1 in states else 0 if 0 in states else 1
            assert reflect(observed)==expected
            checks+=1
            counts[str(expected)]+=1
    for bad in (None,(),(1,1,True),(1,1,2),[1,1,1]):
        assert reflect(bad)==-1
        checks+=1
    return dict(populations=9,configurations=243,decisions=counts,checks=checks)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
