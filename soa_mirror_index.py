"""MATRIX-006: caller-retained qualified digest index over immutable MATRIX-005 records."""
import hashlib,json,os
from pathlib import Path
from soa_mirror_journal import GENESIS,CAPACITY,MAX_RECORD,seal,prepare,inspect,sync_dir
from soa_mirrored import EMPTY
MAGIC=b"MIRIDX06"
def digest(raw): return hashlib.sha256(b"SOA/MATRIX/006\x00"+raw).hexdigest()
def pack(heads):
    if len(heads)>CAPACITY or any(len(bytes.fromhex(h))!=32 for h in heads): raise ValueError("index bounds")
    return MAGIC+len(heads).to_bytes(2,"big")+b"".join(bytes.fromhex(h) for h in heads)
def decode(raw,expected,head):
    if len(raw)<10 or len(raw)>32778 or raw[:8]!=MAGIC or digest(raw)!=expected: raise ValueError("index identity")
    count=int.from_bytes(raw[8:10],"big")
    if count>CAPACITY or len(raw)!=10+32*count: raise ValueError("index length")
    heads=[raw[i:i+32].hex() for i in range(10,len(raw),32)]
    if (heads[-1] if heads else GENESIS)!=head: raise ValueError("index tip")
    return heads
def qualify(directory,head,*,binary=None):
    # Quiescent archive required throughout qualification.
    count,_=inspect(directory,head,binary=binary)
    heads=[]
    for i in range(1,count+1):
        with (Path(directory)/f"{i:04d}.mirror").open("rb") as f: raw=f.read(MAX_RECORD+1)
        if len(raw)>MAX_RECORD: raise ValueError("record bound")
        heads.append(seal(raw))
    raw=pack(heads);decode(raw,digest(raw),head)
    return raw,digest(raw)
def verify(directory,head,index,expected,*,locked=False):
    heads=decode(index,expected,head)
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if names!=[f"{i:04d}.mirror" for i in range(1,len(heads)+1)]: raise ValueError("indexed inventory")
    last=None
    for name,h in zip(names,heads):
        with (p/name).open("rb") as f: raw=f.read(MAX_RECORD+1)
        if len(raw)>MAX_RECORD or seal(raw)!=h: raise ValueError("indexed record mismatch")
        last=raw
    prior=EMPTY if last is None else bytes.fromhex(json.loads(last)["execution"]["mirrored"]["snapshot"])
    return heads,prior
def append(directory,head,index,expected,initial,orders,coordinate,*,binary=None):
    p=Path(directory);lock=p/"writer.lock";stage=p/"staged"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False
    try:
        heads,prior=verify(p,head,index,expected,locked=True)
        if len(heads)>=CAPACITY: raise ValueError("index capacity")
        raw,_=prepare(len(heads)+1,head,prior,initial,orders,coordinate,binary=binary)
        successor=seal(raw);new=pack(heads+[successor])
        target=p/f"{len(heads)+1:04d}.mirror"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("indexed readback")
        stage.unlink();sync_dir(p);staged=False
        return successor,new,digest(new)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
