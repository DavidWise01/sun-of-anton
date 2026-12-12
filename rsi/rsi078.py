"""Read-only checkpoint verification; caller must retain trusted pin separately."""
import sqlite3, tempfile, hashlib, shutil
from pathlib import Path
from rsi077 import G, CAP, init, admit, digest, connect

def inspect(path, pin):
    if pin is None: return 'HOLD_NO_PIN'
    n, expected = pin
    if not isinstance(n,int) or not 0<=n<=CAP or not isinstance(expected,str) or len(expected)!=64 or any(c not in '0123456789abcdef' for c in expected): return 'REJECT_PIN'
    try:
        with sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro', uri=True) as c:
            rows=c.execute('SELECT ordinal,challenge,prior,head FROM receipts ORDER BY ordinal LIMIT ?', (CAP+1,)).fetchall()
        if len(rows)>CAP: return 'REJECT_CAPACITY'
        h=G; heads=[h]; seen=set()
        for i,(ordinal,key,prior,head) in enumerate(rows,1):
            if ordinal!=i or not isinstance(key,str) or key in seen or prior!=h or head!=digest(i,key,h): return 'REJECT_CHAIN'
            seen.add(key); h=head; heads.append(h)
        if len(rows)<n: return 'REJECT_ROLLBACK'
        if heads[n]!=expected: return 'REJECT_FORK'
        return 'MATCH' if len(rows)==n else 'HOLD_UNPINNED_SUFFIX'
    except (sqlite3.Error,OSError,TypeError,ValueError): return 'HOLD_UNREADABLE'

def run():
    with tempfile.TemporaryDirectory() as d:
        d=Path(d); p=d/'live.db'; init(p); heads=[G]; paths=[]
        for n in range(14):
            if n:
                assert admit(p,str(n),heads[-1]); heads.append(digest(n,str(n),heads[-1]))
            snap=d/f'{n}.db'; shutil.copyfile(p,snap); paths.append(snap)
        counts={}
        for n in range(14):
            for m in range(14):
                actual=inspect(paths[m],(n,heads[n])); expected='MATCH' if n==m else 'REJECT_ROLLBACK' if m<n else 'HOLD_UNPINNED_SUFFIX'
                assert actual==expected,(n,m,actual); counts[actual]=counts.get(actual,0)+1
        fork=d/'fork.db'; shutil.copyfile(paths[12],fork); assert admit(fork,'different',heads[12]); assert inspect(fork,(13,heads[13]))=='REJECT_FORK'
        assert inspect(p,None)=='HOLD_NO_PIN'; assert inspect(p,(-1,G))=='REJECT_PIN'; assert inspect(d/'missing.db',(0,G))=='HOLD_UNREADABLE'
        with connect(p) as c: c.execute("UPDATE receipts SET head='bad' WHERE ordinal=4")
        assert inspect(p,(13,heads[13]))=='REJECT_CHAIN'
        print(counts); print('PASS: 196 checkpoint/snapshot pairs and 5 negative controls')
if __name__=='__main__': run()
