"""MATRIX-007: atomic rolling envelopes over canonical mirrored executions."""
import hashlib,json,os
from pathlib import Path
from soa_mirror_journal import GENESIS,CAPACITY,MAX_RECORD,seal as record_seal,prepare,canonical,sync_dir
from soa_mirrored import EMPTY
MAGIC=b"MIRROL07"
HEADER=112
ROLL_GENESIS=hashlib.sha256(b"SOA/MATRIX/007/GENESIS").hexdigest()
def seal(raw): return hashlib.sha256(b"SOA/MATRIX/007/ENVELOPE\x00"+raw).hexdigest()
def advance(rolling,record_head,n):
    if not 1<=n<=CAPACITY: raise ValueError("rolling ordinal")
    return hashlib.sha256(b"SOA/MATRIX/007/STEP\x00"+bytes.fromhex(rolling)+n.to_bytes(2,"big")+bytes.fromhex(record_head)).hexdigest()
def pack(raw,n,previous,rolling):
    if not 1<=n<=CAPACITY or not 1<=len(raw)<=MAX_RECORD: raise ValueError("envelope bound")
    h=record_seal(raw);r=advance(rolling,h,n)
    return MAGIC+len(raw).to_bytes(4,"big")+n.to_bytes(2,"big")+bytes(2)+bytes.fromhex(previous+r+h)+raw
def unpack(envelope,n,previous,rolling,prior_record):
    if not HEADER<len(envelope)<=HEADER+MAX_RECORD: raise ValueError("envelope length")
    raw=envelope[HEADER:]
    if pack(raw,n,previous,rolling)!=envelope: raise ValueError("envelope identity")
    obj=json.loads(raw)
    if canonical(obj)!=raw or obj["ordinal"]!=n or obj["prior"]!=prior_record: raise ValueError("record ancestry")
    return obj,raw,record_seal(raw),envelope[48:80].hex()
def inspect(directory,expected,*,binary=None,locked=False,full=False):
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("rolling capacity")
    previous=GENESIS;head=GENESIS;rolling=ROLL_GENESIS;snapshot=EMPTY
    for n,name in enumerate(names,1):
        if name!=f"{n:04d}.mroll": raise ValueError("rolling inventory")
        with (p/name).open("rb") as f: env=f.read(HEADER+MAX_RECORD+1)
        obj,raw,h,r=unpack(env,n,previous,rolling,head)
        if full:
            req=obj["request"]
            actual,_=prepare(n,head,snapshot,req["initial"],req["orders"],req["coordinate"],binary=binary)
            if actual!=raw: raise ValueError("rolling execution replay")
        snapshot=bytes.fromhex(obj["execution"]["mirrored"]["snapshot"])
        previous=seal(env);head=h;rolling=r
    if previous!=expected: raise ValueError("retained rolling head")
    return len(names),snapshot,head,rolling
def append(directory,expected,initial,orders,coordinate,*,binary=None):
    p=Path(directory);lock=p/"writer.lock";stage=p/"staged"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False
    try:
        count,prior,head,rolling=inspect(p,expected,binary=binary,locked=True)
        if count>=CAPACITY: raise ValueError("rolling capacity")
        raw,_=prepare(count+1,head,prior,initial,orders,coordinate,binary=binary)
        env=pack(raw,count+1,expected,rolling)
        target=p/f"{count+1:04d}.mroll"
        with stage.open("xb") as f:
            staged=True;f.write(env);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=env: raise ValueError("rolling readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(env)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
