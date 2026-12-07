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

def replay(directory,expected_head,*,binary=None,locked=False):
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
    if head!=expected_head: raise ValueError("retained head mismatch")
    return previous

def append(directory,expected_head,initial,orders,n,coordinate,*,binary=None):
    directory=Path(directory)
    lock=directory/"writer.lock"
    fd=os.open(lock,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    os.close(fd)
    staged=False
    stage=directory/"staged"
    try:
        previous=replay(directory,expected_head,binary=binary,locked=True)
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
