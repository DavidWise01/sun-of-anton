"""I-E-007: compact atomic envelope journal. Separate directory from legacy archives."""
import os
import json
import hashlib
from pathlib import Path
from ie_journal import (CAPACITY,MAX_RECORD,MAX_INDEX,GENESIS,canonical,digest,
                        encode_index,index_digest,prepare,sync_dir)
MAGIC=b"IEATOM07"
MAX_ENVELOPE=112+MAX_RECORD
def seal(raw):
    return hashlib.sha256(b"SOA/IE/007\x00"+raw).hexdigest()
def pack(record,heads,prior_envelope):
    body=canonical(record)
    if len(body)>MAX_RECORD or len(heads)>=CAPACITY: raise ValueError("record capacity")
    h=digest(body)
    index=encode_index(heads+[h])
    return (MAGIC+len(body).to_bytes(4,"big")+(len(heads)+1).to_bytes(2,"big")+b"\x00\x00"
            +bytes.fromhex(prior_envelope)+bytes.fromhex(index_digest(index))+bytes.fromhex(h)+body)
def unpack(raw,heads,prior_envelope):
    if len(raw)<112 or len(raw)>MAX_ENVELOPE or raw[:8]!=MAGIC:
        raise ValueError("envelope format")
    a=int.from_bytes(raw[8:12],"big")
    if a>MAX_RECORD or len(raw)!=112+a:
        raise ValueError("envelope length")
    body=raw[112:]
    record=json.loads(body)
    if canonical(record)!=body or pack(record,heads,prior_envelope)!=raw:
        raise ValueError("envelope identity")
    if record["ordinal"]!=len(heads)+1 or record["prior"]!=(heads[-1] if heads else GENESIS):
        raise ValueError("record ancestry")
    return record,digest(body)
def read(path):
    with path.open("rb") as f: raw=f.read(MAX_ENVELOPE+1)
    if len(raw)>MAX_ENVELOPE: raise ValueError("envelope capacity")
    return raw
def inspect(directory,expected_head,*,locked=False,binary=None,full=False):
    directory=Path(directory)
    names=sorted(p.name for p in directory.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("capacity")
    heads=[];tip=GENESIS;previous=None
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.compact": raise ValueError("unexpected inventory")
        raw=read(directory/name)
        record,h=unpack(raw,heads,tip)
        if full and canonical(prepare(**record["request"],previous=previous,binary=binary))!=canonical(record):
            raise ValueError("execution replay mismatch")
        heads.append(h);tip=seal(raw);previous=record
    if tip!=expected_head: raise ValueError("retained envelope head mismatch")
    return previous,heads
def append(directory,expected_head,initial,orders,n,coordinate,*,binary=None):
    directory=Path(directory)
    lock=directory/"writer.lock"
    fd=os.open(lock,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    os.close(fd)
    staged=False;stage=directory/"staged"
    try:
        previous,heads=inspect(directory,expected_head,locked=True)
        record=prepare(initial,orders,n,coordinate,previous,binary=binary)
        raw=pack(record,heads,expected_head)
        target=directory/f"{record['ordinal']:04d}.compact"
        with stage.open("xb") as f:
            staged=True
            f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(directory)
        os.link(stage,target);sync_dir(directory)
        if read(target)!=raw: raise ValueError("readback mismatch")
        stage.unlink();sync_dir(directory);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(directory)
