"""MATRIX-008: caller-retained checkpoint over qualified mirrored rolling history."""
import hashlib,json
from pathlib import Path
from soa_mirror_rolling import inspect,unpack,seal,HEADER,MAGIC as ENVELOPE_MAGIC
from soa_mirror_journal import CAPACITY,MAX_RECORD,canonical,prepare,seal as record_seal
MAGIC=b"MIRCHK08"
SIZE=138
def commitment(raw): return hashlib.sha256(b"SOA/MATRIX/008\x00"+raw).hexdigest()
def pack(n,tip,record,rolling,matrix):
    if not 1<=n<=CAPACITY: raise ValueError("checkpoint ordinal")
    raw=MAGIC+n.to_bytes(2,"big")+b"".join(bytes.fromhex(x) for x in (tip,record,rolling,matrix))
    if len(raw)!=SIZE: raise ValueError("checkpoint size")
    return raw
def decode(raw,expected):
    if not isinstance(raw,bytes) or len(raw)!=SIZE or raw[:8]!=MAGIC or commitment(raw)!=expected: raise ValueError("checkpoint identity")
    n=int.from_bytes(raw[8:10],"big")
    if not 1<=n<=CAPACITY: raise ValueError("checkpoint ordinal")
    return n,*(raw[i:i+32].hex() for i in range(10,SIZE,32))
def qualify(directory,head,*,binary=None):
    n,snapshot,record,rolling=inspect(directory,head,binary=binary,full=True)
    raw=pack(n,head,record,rolling,hashlib.sha256(snapshot).hexdigest())
    return raw,commitment(raw)
def read(path):
    with path.open("rb") as f: raw=f.read(HEADER+MAX_RECORD+1)
    if not HEADER<len(raw)<=HEADER+MAX_RECORD: raise ValueError("checkpoint envelope bound")
    return raw
def continue_from(directory,checkpoint,expected,head,*,binary=None):
    n,tip,record,rolling,matrix=decode(checkpoint,expected)
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if not n<=len(names)<=CAPACITY or names!=[f"{i:04d}.mroll" for i in range(1,len(names)+1)]: raise ValueError("checkpoint inventory")
    env=read(p/names[n-1]);raw=env[HEADER:]
    if seal(env)!=tip or env[:8]!=ENVELOPE_MAGIC or int.from_bytes(env[8:12],"big")!=len(raw) or int.from_bytes(env[12:14],"big")!=n or env[14:16]!=bytes(2) or env[48:80].hex()!=rolling or env[80:112].hex()!=record or record_seal(raw)!=record: raise ValueError("checkpoint anchor")
    obj=json.loads(raw)
    snapshot=bytes.fromhex(obj["execution"]["mirrored"]["snapshot"])
    if canonical(obj)!=raw or obj["ordinal"]!=n or hashlib.sha256(snapshot).hexdigest()!=matrix or obj["execution"]["mirrored"]["sha256"]!=matrix: raise ValueError("checkpoint matrix")
    for name in names[n:]:
        env=read(p/name)
        obj,raw,h,r=unpack(env,n+1,tip,rolling,record)
        req=obj["request"]
        actual,snapshot=prepare(n+1,record,snapshot,req["initial"],req["orders"],req["coordinate"],binary=binary)
        if actual!=raw: raise ValueError("checkpoint suffix replay")
        n+=1;tip=seal(env);record=h;rolling=r
    if tip!=head: raise ValueError("checkpoint successor head")
    result=pack(n,tip,record,rolling,hashlib.sha256(snapshot).hexdigest())
    return result,commitment(result)
