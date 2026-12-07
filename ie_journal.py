"""I-E-004: append-only, atomic publication of a replayable admission record.
POSIX local filesystem; one cooperating writer, no automatic lock recovery.
"""
import hashlib
import json
import os
from pathlib import Path
from soa_engine import execute_matrix, inherit_matrix

MAX_RECORD=524288
CAPACITY=1024
GENESIS="0"*64

def canonical(obj):
    return json.dumps(obj,sort_keys=True,separators=(",",":"),allow_nan=False).encode("utf-8")

def digest(raw):
    return hashlib.sha256(b"SOA/IE/004\x00"+raw).hexdigest()

def sync_dir(path):
    fd=os.open(path,os.O_RDONLY|os.O_DIRECTORY)
    try: os.fsync(fd)
    finally: os.close(fd)

def prepare(initial,orders,n,coordinate,previous=None,*,binary=None):
    if previous is None:
        ordinal=1
        prior=GENESIS
        result=execute_matrix(initial,orders,n,coordinate,binary=binary)
    else:
        ordinal=previous["ordinal"]+1
        if ordinal>CAPACITY: raise ValueError("journal capacity")
        prior=digest(canonical(previous))
        m=previous["execution"]["matrix"]
        result=inherit_matrix(initial,orders,n,coordinate,bytes.fromhex(m["snapshot"]),m["sha256"],binary=binary)
    # The ancestral fold carries a wall-clock date. Exclude only that metadata
    # from this deterministic replay record; retain every proof and result.
    for receipt in result["receipts"]:
        receipt["fold"].pop("sealed",None)
    record={"version":4,"ordinal":ordinal,"prior":prior,"request":{"initial":initial,"orders":orders,"n":n,"coordinate":list(coordinate)},"execution":result}
    raw=canonical(record)
    if len(raw)>MAX_RECORD: raise ValueError("record capacity")
    return record

def read_bounded(path):
    with path.open("rb") as f: raw=f.read(MAX_RECORD+1)
    if len(raw)>MAX_RECORD: raise ValueError("record capacity")
    return raw

def replay(directory,expected_head,*,binary=None,locked=False,collect=None):
    directory=Path(directory)
    names=sorted(p.name for p in directory.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("journal capacity")
    previous=None
    head=GENESIS
    for ordinal,name in enumerate(names,1):
        if name!=f"{ordinal:04d}.json": raise ValueError("unexpected entry or gap")
        raw=read_bounded(directory/name)
        doc=json.loads(raw)
        if canonical(doc)!=raw: raise ValueError("noncanonical record")
        expected=prepare(**doc["request"],previous=previous,binary=binary)
        if canonical(expected)!=raw: raise ValueError("historical replay mismatch")
        previous=doc
        head=digest(raw)
        if collect is not None: collect.append(head)
    if head!=expected_head: raise ValueError("retained head mismatch")
    return previous

def append(directory,expected_head,initial,orders,n,coordinate,*,binary=None,index=None,index_sha=None):
    directory=Path(directory)
    lock=directory/"writer.lock"
    fd=os.open(lock,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    os.close(fd)
    staged=False
    stage=directory/"staged"
    try:
        if index is None:
            if index_sha is not None: raise ValueError('index absent')
            previous=replay(directory,expected_head,binary=binary,locked=True)
        else:
            previous=verify_index(directory,index,index_sha,expected_head,locked=True)
        record=prepare(initial,orders,n,coordinate,previous,binary=binary)
        raw=canonical(record)
        target=directory/f"{record['ordinal']:04d}.json"
        with stage.open("xb") as f:
            staged=True
            f.write(raw)
            f.flush()
            os.fsync(f.fileno())
        sync_dir(directory)
        os.link(stage,target)
        sync_dir(directory)
        if read_bounded(target)!=raw: raise ValueError("publication readback")
        stage.unlink()
        sync_dir(directory)
        staged=False
        return digest(raw)
    finally:
        # Preserve interruption evidence. A stage or stale lock is a HOLD.
        if not staged:
            lock.unlink()
            sync_dir(directory)

INDEX_MAGIC=b"IEINDEX5"
MAX_INDEX=10+32*CAPACITY
def index_digest(raw):
    return hashlib.sha256(b"SOA/IE/005\x00"+raw).hexdigest()

def encode_index(heads):
    if len(heads)>CAPACITY: raise ValueError("index capacity")
    return INDEX_MAGIC+len(heads).to_bytes(2,"big")+b"".join(bytes.fromhex(h) for h in heads)

def decode_index(raw,expected_sha,expected_head):
    if not isinstance(raw,bytes) or not 10<=len(raw)<=MAX_INDEX or raw[:8]!=INDEX_MAGIC:
        raise ValueError("index format")
    if index_digest(raw)!=expected_sha: raise ValueError("index commitment")
    n=int.from_bytes(raw[8:10],"big")
    if n>CAPACITY or len(raw)!=10+32*n: raise ValueError("index length")
    heads=[raw[i:i+32].hex() for i in range(10,len(raw),32)]
    if (heads[-1] if heads else GENESIS)!=expected_head: raise ValueError("index tip")
    return heads

def qualify_index(directory,expected_head,*,binary=None):
    heads=[]
    replay(directory,expected_head,binary=binary,collect=heads)
    raw=encode_index(heads)
    return raw,index_digest(raw)

def verify_index(directory,index,index_sha,expected_head,*,locked=False):
    heads=decode_index(index,index_sha,expected_head)
    directory=Path(directory)
    names=sorted(p.name for p in directory.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if names!=[f"{i:04d}.json" for i in range(1,len(heads)+1)]:
        raise ValueError("index inventory mismatch")
    previous=None
    for i,h in enumerate(heads,1):
        raw=read_bounded(directory/f"{i:04d}.json")
        if digest(raw)!=h: raise ValueError("indexed bytes mismatch")
        if i==len(heads):
            previous=json.loads(raw)
            if previous["ordinal"]!=i: raise ValueError("indexed ordinal")
    return previous

def append_indexed(directory,expected_head,index,index_sha,initial,orders,n,coordinate,*,binary=None):
    heads=decode_index(index,index_sha,expected_head)
    head=append(directory,expected_head,initial,orders,n,coordinate,binary=binary,index=index,index_sha=index_sha)
    raw=encode_index(heads+[head])
    return head,raw,index_digest(raw)
