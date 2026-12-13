"""Local fixture: qualify reservation release after guarded admission exits."""
import rsi123 as base
from rsi123 import *
import subprocess, sys, os
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

def child(args):
    p,db,d,ks,ck,n,h,r,phase=args
    keys={bytes.fromhex(k):Ed25519PublicKey.from_public_bytes(bytes.fromhex(k)) for k in ks.split(',')}
    pub=Ed25519PublicKey.from_public_bytes(bytes.fromhex(ck))
    original=sqlite3.connect
    class Instrumented(sqlite3.Connection):
        def execute(self,sql,*a,**kw):
            result=super().execute(sql,*a,**kw)
            if sql.startswith('INSERT INTO anchors') and phase=='before': os._exit(125)
            return result
        def __exit__(self,*a):
            result=super().__exit__(*a)
            if phase=='after' and self.total_changes==1 and a[0] is None: os._exit(126)
            return result
    def connect(path,*a,**kw):
        if str(path)==Path(p).resolve().as_uri()+'?mode=rw': kw['factory']=Instrumented
        return original(path,*a,**kw)
    sqlite3.connect=connect
    base.guarded(p,db,keys,bytes.fromhex(d),pub,(int(n),bytes.fromhex(h)),bytes.fromhex(r))
    raise RuntimeError('expected interruption absent')

def run():
    priv=[Ed25519PrivateKey.generate() for _ in range(3)]; keys={raw(k.public_key()):k.public_key() for k in priv}; cust=Ed25519PrivateKey.generate(); pub=cust.public_key(); d=sha256(b'RSI125').digest(); counts={}
    def check(got,want,label):
        assert got==want,(label,got,want); counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t:
        db=Path(t)/'history'; p=Path(t)/'custody'; initialize(db); create(p,d,pub); pin=(-1,ZERO); anchors=[]
        for n in range(3):
            e=sha256(bytes([n])).digest(); obs=[issue(k,d,n,e,v) for k,v in zip(priv,(-1,0,1))]
            check(retain(db,keys,d,n,e,-1,obs),'RETAINED','observation')
            r=issue_anchor(cust,d,n,heads(db,keys,d)[-1],pin[1])
            for phase,code in [('before',125),('after',126)]:
                a=[str(p),str(db),d.hex(),','.join(k.hex() for k in keys),raw(pub).hex(),str(pin[0]),pin[1].hex(),r.hex(),phase]
                result=subprocess.run([sys.executable,__file__,'child',*a],capture_output=True,timeout=10)
                check(result.returncode,code,'exit'); check(result.stderr,b'','stderr')
                with sqlite3.connect(p) as c: check(read(c,d,pub),anchors+([r] if phase=='after' else []),'inventory')
                for target in (db,p):
                    with sqlite3.connect(target,timeout=0.2) as probe:
                        probe.execute('BEGIN IMMEDIATE')
                        check(probe.in_transaction,True,'reservation_released')
                        probe.rollback()
            anchors.append(r); pin=(n,sha256(r).digest())
            check(base.guarded(p,db,keys,d,pub,pin,r),'VERIFIED_DUPLICATE','recovery')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)>1: child(sys.argv[2:])
    else: print(json.dumps(run(),sort_keys=True))
