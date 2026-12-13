"""Offline deterministic ordering of an already qualified, closed population."""
from itertools import permutations
from hashlib import sha256
import json

def select(items):
    if not 1 <= len(items) <= 6: return None
    if any(type(x) is not bytes or len(x)!=32 for x in items): return None
    if len(set(items))!=len(items): return None
    return min(items)

def run():
    count=0
    for trial in range(9):
        items=[sha256(bytes([trial,i])).digest() for i in range(6)]
        expected=sorted(items)[0]
        for p in permutations(items):
            assert select(p)==expected
            count+=1
    for bad in [[],[b'x'],[bytes(32)]*2,[bytes(32)]*7,[None]]:
        assert select(bad) is None
    return {'rounds':9,'permutations':count,'invalid_controls':5,'checks':count+5}
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
