"""I-E-015: independently enrolled witness attestations over unified authority events."""
import hashlib,os,subprocess,tempfile
from pathlib import Path
from ie_epoch import inspect as inspect_epoch
from ie_signed import authority,crypto
from ie_checkpoint import decode,commitment
from ie_journal import GENESIS,CAPACITY,sync_dir
MAGIC=b"IEWIT015"
DOMAIN=b"SOA/IE/015/ATTEST\x00"
SIZE=268
def seal(raw):
    return hashlib.sha256(b"SOA/IE/015/SEAL\x00"+raw).hexdigest()
def record(ordinal,checkpoint_ordinal,source_head,custody_head,active,matrix,prior,witness_id):
    if not 1<=ordinal<=2048 or not 1<=checkpoint_ordinal<=CAPACITY: raise ValueError("witness ordinal")
    return (MAGIC+ordinal.to_bytes(2,"big")+checkpoint_ordinal.to_bytes(2,"big")
            +b"".join(bytes.fromhex(x) for x in (source_head,custody_head,active,matrix,prior,witness_id)))
def verify(raw,ordinal,prior,witness_pub,enrolled):
    identity=authority(witness_pub,enrolled)
    if len(raw)!=SIZE or raw[:8]!=MAGIC or int.from_bytes(raw[8:10],"big")!=ordinal:
        raise ValueError("witness record identity")
    if raw[140:172].hex()!=prior or raw[172:204]!=identity: raise ValueError("witness ancestry")
    crypto(DOMAIN+raw[:-64],witness_pub,signature=raw[-64:])
    return raw[10:42].hex(),raw[42:74].hex(),raw[74:106].hex(),raw[106:138].hex(),int.from_bytes(raw[10:12],"big")
def inspect(directory,expected_head,witness_pub,enrolled,*,locked=False):
    authority(witness_pub,enrolled)
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>2048: raise ValueError("witness capacity")
    tip=GENESIS;last_source=0;last_checkpoint=0;previous=None
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.witness": raise ValueError("witness inventory")
        with (p/name).open("rb") as f: raw=f.read(SIZE+1)
        if len(raw)!=SIZE: raise ValueError("witness truncation")
        verify(raw,i,tip,witness_pub,enrolled)
        source_ordinal=int.from_bytes(raw[8:10],"big")
        checkpoint_ordinal=int.from_bytes(raw[10:12],"big")
        if source_ordinal<=last_source or checkpoint_ordinal<=last_checkpoint:
            raise ValueError("nonadvancing witness")
        last_source=source_ordinal;last_checkpoint=checkpoint_ordinal
        previous=raw;tip=seal(raw)
    if tip!=expected_head: raise ValueError("retained witness head")
    return len(names),previous,last_source,last_checkpoint
def attest(directory,source,root_pub,root_enrolled,source_head,witness_pub,witness_enrolled,witness_private):
    p=Path(directory);source=Path(source)
    if p.resolve()==source.resolve(): raise ValueError("independent directories required")
    identity=authority(witness_pub,witness_enrolled)
    if witness_pub==root_pub: raise ValueError("witness authority must differ from root")
    state=inspect_epoch(source,root_pub,root_enrolled,source_head)
    event_count,active,_,_,custody_count,checkpoint,custody_head=state
    if checkpoint is None: raise ValueError("no qualified custody checkpoint")
    checkpoint_ordinal,_,_,_,matrix=decode(checkpoint,commitment(checkpoint))
    if witness_pub==active: raise ValueError("witness must be distinct from active authority")
    lock=p/"writer.lock";fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False;stage=p/"staged"
    try:
        generation,previous,last_source,last_checkpoint=inspect(p,GENESIS if not any(p.iterdir()) or set(x.name for x in p.iterdir())=={"writer.lock"} else inspect_tip(p,witness_pub,witness_enrolled),witness_pub,witness_enrolled,locked=True)
        if event_count<=last_source or checkpoint_ordinal<=last_checkpoint:
            raise ValueError("source head did not advance")
        prior=seal(previous) if previous is not None else GENESIS
        unsigned=record(event_count,checkpoint_ordinal,source_head,custody_head,hashlib.sha256(active).hexdigest(),matrix,prior,identity.hex())
        signature=crypto(DOMAIN+unsigned,witness_pub,private=witness_private)
        raw=unsigned+signature
        verify(raw,generation+1,prior,witness_pub,witness_enrolled)
        target=p/f"{generation+1:04d}.witness"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("witness readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
def inspect_tip(directory,witness_pub,enrolled):
    p=Path(directory);tip=GENESIS
    for i in range(1,2049):
        path=p/f"{i:04d}.witness"
        if not path.exists(): break
        raw=path.read_bytes()
        verify(raw,i,tip,witness_pub,enrolled);tip=seal(raw)
    return tip
