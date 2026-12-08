"""MATRIX-005: immutable mirrored execution journal, full deterministic replay."""
import hashlib,json,os
from pathlib import Path
from ie_journal import GENESIS,sync_dir
from soa_mirrored import EMPTY,execute_mirrored
CAPACITY=1024
MAX_RECORD=524288
def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def seal(raw):
    return hashlib.sha256(b"SOA/MATRIX/005\x00"+raw).hexdigest()
def prepare(ordinal,head,prior,initial,orders,coordinate,*,binary=None):
    result=execute_mirrored(initial,orders,coordinate,prior,hashlib.sha256(prior).hexdigest(),binary=binary)
    for receipt in result["receipts"]: receipt["fold"].pop("sealed",None)
    record={"version":5,"ordinal":ordinal,"prior":head,"request":{"initial":initial,"orders":orders,"coordinate":list(coordinate)},"execution":result}
    raw=canonical(record)
    if len(raw)>MAX_RECORD: raise ValueError("mirrored record capacity")
    return raw,bytes.fromhex(result["mirrored"]["snapshot"])
def inspect(directory,expected,*,binary=None,locked=False):
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("mirrored journal capacity")
    head=GENESIS;prior=EMPTY
    for ordinal,name in enumerate(names,1):
        if name!=f"{ordinal:04d}.mirror": raise ValueError("mirrored inventory")
        with (p/name).open("rb") as f: raw=f.read(MAX_RECORD+1)
        if len(raw)>MAX_RECORD: raise ValueError("mirrored record bound")
        try:
            obj=json.loads(raw)
            req=obj["request"]
            actual,prior=prepare(ordinal,head,prior,req["initial"],req["orders"],req["coordinate"],binary=binary)
        except (KeyError,TypeError,UnicodeError) as e: raise ValueError("mirrored record format") from e
        if actual!=raw: raise ValueError("mirrored replay mismatch")
        head=seal(raw)
    if head!=expected: raise ValueError("mirrored retained head")
    return len(names),prior
def append(directory,expected,initial,orders,coordinate,*,binary=None):
    p=Path(directory);lock=p/"writer.lock";stage=p/"staged"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False
    try:
        count,prior=inspect(p,expected,binary=binary,locked=True)
        if count>=CAPACITY: raise ValueError("mirrored journal capacity")
        raw,_=prepare(count+1,expected,prior,initial,orders,coordinate,binary=binary)
        target=p/f"{count+1:04d}.mirror"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("mirrored journal readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
