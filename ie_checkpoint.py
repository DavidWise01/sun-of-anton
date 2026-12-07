"""I-E-009: caller-retained checkpoint for qualified rolling prefixes."""
import hashlib,json
from pathlib import Path
from ie_rolling import inspect,read,seal,unpack,GENESIS,ROLL_GENESIS
from ie_journal import CAPACITY,canonical,digest,prepare
MAGIC=b"IECHECK9"
SIZE=138
def commitment(raw):
    return hashlib.sha256(b"SOA/IE/009\x00"+raw).hexdigest()
def pack(count,tip,record,rolling,matrix):
    if not 1<=count<=CAPACITY: raise ValueError("checkpoint ordinal")
    raw=MAGIC+count.to_bytes(2,"big")+b"".join(bytes.fromhex(x) for x in (tip,record,rolling,matrix))
    if len(raw)!=SIZE: raise ValueError("checkpoint size")
    return raw
def qualify(directory,head,*,binary=None):
    record,count,rolling=inspect(directory,head,full=True,binary=binary)
    if record is None: raise ValueError("empty archive")
    raw=pack(count,head,digest(canonical(record)),rolling,record["execution"]["matrix"]["sha256"])
    return raw,commitment(raw)
def decode(raw,expected_sha):
    if not isinstance(raw,bytes) or len(raw)!=SIZE or raw[:8]!=MAGIC or commitment(raw)!=expected_sha:
        raise ValueError("checkpoint identity")
    count=int.from_bytes(raw[8:10],"big")
    if not 1<=count<=CAPACITY: raise ValueError("checkpoint ordinal")
    return count,*(raw[i:i+32].hex() for i in range(10,SIZE,32))
def continue_from(directory,checkpoint,expected_sha,expected_head,*,binary=None):
    count,tip,prior,rolling,matrix=decode(checkpoint,expected_sha)
    directory=Path(directory)
    names=sorted(p.name for p in directory.iterdir())
    if not count<=len(names)<=CAPACITY or names!=[f"{i:04d}.rolling" for i in range(1,len(names)+1)]:
        raise ValueError("checkpoint inventory")
    raw=read(directory/names[count-1])
    if seal(raw)!=tip: raise ValueError("anchor envelope")
    previous=json.loads(raw[112:])
    if (canonical(previous)!=raw[112:] or previous["ordinal"]!=count
        or digest(raw[112:])!=prior or raw[48:80].hex()!=rolling
        or previous["execution"]["matrix"]["sha256"]!=matrix):
        raise ValueError("anchor identity")
    for name in names[count:]:
        raw=read(directory/name)
        record,h,next_rolling=unpack(raw,count,rolling,prior,tip)
        if canonical(prepare(**record["request"],previous=previous,binary=binary))!=canonical(record):
            raise ValueError("suffix replay mismatch")
        count+=1;tip=seal(raw);prior=h;rolling=next_rolling;previous=record
    if tip!=expected_head: raise ValueError("retained successor head")
    successor=pack(count,tip,prior,rolling,previous["execution"]["matrix"]["sha256"])
    return successor,commitment(successor)
