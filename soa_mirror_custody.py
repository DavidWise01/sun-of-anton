"""MATRIX-009: immutable local mirrored checkpoint custody generations."""
import hashlib,os
from pathlib import Path
from soa_mirror_checkpoint import qualify,continue_from,decode,commitment,SIZE
from ie_journal import GENESIS,CAPACITY,sync_dir
MAGIC=b"MIRCUS09"
RECORD_SIZE=8+2+32+SIZE
def seal(raw):
    return hashlib.sha256(b"SOA/MATRIX/009\x00"+raw).hexdigest()
def pack(generation,prior,checkpoint):
    decode(checkpoint,commitment(checkpoint))
    if not 1<=generation<=CAPACITY: raise ValueError("generation")
    raw=MAGIC+generation.to_bytes(2,"big")+bytes.fromhex(prior)+checkpoint
    if len(raw)!=RECORD_SIZE: raise ValueError("record size")
    return raw
def inspect(directory,expected_head,*,locked=False):
    p=Path(directory)
    names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("capacity")
    prior=GENESIS;previous=None;ordinal=0
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.mcustody": raise ValueError("inventory")
        with (p/name).open("rb") as f: raw=f.read(RECORD_SIZE+1)
        checkpoint=raw[42:]
        if len(raw)!=RECORD_SIZE or raw!=pack(i,prior,checkpoint):
            raise ValueError("custody identity")
        count,*_=decode(checkpoint,commitment(checkpoint))
        if count<=ordinal: raise ValueError("nonadvancing checkpoint")
        ordinal=count;previous=checkpoint;prior=seal(raw)
    if prior!=expected_head: raise ValueError("retained custody head")
    return len(names),previous
def append(directory,source,expected_custody_head,expected_source_head,*,binary=None):
    p=Path(directory);source=Path(source)
    if p.resolve()==source.resolve(): raise ValueError("separate directories required")
    lock=p/"writer.lock"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False;stage=p/"staged"
    try:
        generation,previous=inspect(p,expected_custody_head,locked=True)
        if previous is None:
            checkpoint,_=qualify(source,expected_source_head,binary=binary)
        else:
            checkpoint,_=continue_from(source,previous,commitment(previous),expected_source_head,binary=binary)
            if decode(checkpoint,commitment(checkpoint))[0]<=decode(previous,commitment(previous))[0]:
                raise ValueError("nonadvancing checkpoint")
        raw=pack(generation+1,expected_custody_head,checkpoint)
        target=p/f"{generation+1:04d}.mcustody"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
