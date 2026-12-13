"""Pure tri-state regulator; observations are inputs, not independently authenticated."""
from itertools import product
from collections import Counter
import json
GATES=('identity','domain','predecessor','ordinal','evidence','witnesses','custody','capacity','freshness')
def regulate(states):
    if type(states) is not tuple or len(states)!=len(GATES) or any(type(v) is not int or v not in (-1,0,1) for v in states):
        return -1
    return min(states)
def run():
    counts=Counter(); refinements=0
    for s in product((-1,0,1),repeat=9):
        expected=-1 if -1 in s else 0 if 0 in s else 1
        assert regulate(s)==expected
        counts[str(expected)]+=1
        for i,v in enumerate(s):
            if v<1:
                t=s[:i]+(v+1,)+s[i+1:]
                assert regulate(t)>=regulate(s)
                refinements+=1
    malformed=[None,(),[1]*9,(True,)*9,(2,)*9,('1',)*9,(1,)*10]
    for x in malformed: assert regulate(x)==-1
    assert counts=={'-1':19171,'0':511,'1':1}
    return dict(configurations=sum(counts.values()),decisions=dict(counts),monotonic_edges=refinements,malformed=len(malformed))
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
