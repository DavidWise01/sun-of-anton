"""Local interruption fixture for temporal custody, not distributed atomicity."""
from rsi117 import *
import os, subprocess, sys

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI119').digest(); counts={}
    def check(got,want,label):
        assert got==want,(got,want); counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); anchors=[]
        for n in range(9):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1])
            check(classify(db,keys,d,pub,anchors+[r],(n,sha256(r).digest())),'MATCH','preflight')
            for committed in (False,True):
                child=subprocess.run([sys.executable,__file__,'child',str(p),str(n),r.hex(),str(int(committed))],capture_output=True,timeout=15)
                check(child.returncode,119,'process_exit')
                check(child.stderr,b'','no_stderr')
                with sqlite3.connect(p) as c: rows=read(c,d,pub)
                check(rows,anchors+[r] if committed else anchors,'post_exit_inventory')
            anchors.append(r); pin=(n,sha256(r).digest())
            check(recover(p,db,keys,d,pub,pin,r),'VERIFIED_DUPLICATE','verified_recovery')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)==6 and sys.argv[1]=='child':
        _,_,path,n,r,committed=sys.argv
        c=sqlite3.connect(path,isolation_level=None)
        c.execute('PRAGMA synchronous=FULL'); c.execute('BEGIN IMMEDIATE')
        c.execute('INSERT INTO anchors VALUES(?,?)',(int(n),bytes.fromhex(r)))
        if committed=='1': c.execute('COMMIT')
        os._exit(119)
    print(json.dumps(run(),sort_keys=True))
