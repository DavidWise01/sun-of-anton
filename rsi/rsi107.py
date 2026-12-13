"""Offline population comparison against a trusted closed-set commitment."""
from itertools import permutations
from hashlib import sha256
from rsi106 import select
import json

def commitment(items):
    if select(items) is None: return None
    return sha256(b'RSI107\0'+len(items).to_bytes(2,'big')+b''.join(sorted(items))).digest()

def compare(items,pin):
    c=commitment(items)
    if c is None: return -1
    if pin is None: return 0
    if type(pin) is not bytes or len(pin)!=32: return -1
    return 1 if c==pin else -1

def run():
    counts=dict(permutations=0,missing=0,duplicate=0,substituted=0,missing_pin=0)
    for trial in range(9):
        a=[sha256(bytes([trial,i])).digest() for i in range(6)]
        pin=commitment(a)
        for p in permutations(a):
            assert compare(p,pin)==1
            counts['permutations']+=1
        for i in range(6):
            b=a[:i]+a[i+1:]
            assert compare(b,pin)==-1
            counts['missing']+=1
            assert compare(b+[b[0]],pin)==-1
            counts['duplicate']+=1
            assert compare(b+[sha256(bytes([trial,i,255])).digest()],pin)==-1
            counts['substituted']+=1
        assert compare(a,None)==0
        counts['missing_pin']+=1
    return dict(counts=counts,checks=sum(counts.values()))
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
