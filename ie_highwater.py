"""I-E-017: retained dual-witness highwater with exact historical anchor readback."""
import hashlib,os
from pathlib import Path
from ie_quorum import verify as quorum,seal as quorum_seal
from ie_witness import seal as witness_seal,SIZE as WSIZE
from ie_epoch import seal as epoch_seal
from ie_journal import GENESIS,sync_dir
MAGIC=b"IEHIGH17"
SIZE=8+2+2+2+2+32*8
def seal(raw):
    return hashlib.sha256(b"SOA/IE/017/HIGHWATER\x00"+raw).hexdigest()
def decode(raw,expected):
    if len(raw)!=SIZE or raw[:8]!=MAGIC or seal(raw)!=expected:
        raise ValueError("highwater identity")
    nums=tuple(int.from_bytes(raw[i:i+2],"big") for i in range(8,16,2))
    if not all(1<=n<=2048 for n in nums) or nums[1]>1024:
        raise ValueError("highwater bounds")
    return nums,tuple(raw[i:i+32].hex() for i in range(16,SIZE,32))
def anchor(directory,ordinal,suffix,expected,hasher,limit):
    with (Path(directory)/f"{ordinal:04d}.{suffix}").open("rb") as f:
        raw=f.read(limit+1)
    if len(raw)>limit or hasher(raw)!=expected: raise ValueError("historical anchor conflict")
def advance(primary,root,root_id,source_head,wa,ha,pa,ea,wb,hb,pb,eb,previous=None,expected=GENESIS):
    if len({Path(x).resolve() for x in (primary,wa,wb)})!=3:
        raise ValueError("distinct archive directories")
    cert,cd=quorum(primary,source_head,root,root_id,source_head,wa,ha,pa,ea,wb,hb,pb,eb)
    from ie_witness import inspect
    ga=inspect(wa,ha,pa,ea)[0];gb=inspect(wb,hb,pb,eb)[0]
    n=int.from_bytes(cert[8:10],"big");c=int.from_bytes(cert[10:12],"big")
    nums=(n,c,ga,gb)
    if previous is None:
        if expected!=GENESIS: raise ValueError("missing retained highwater")
    else:
        old,heads=decode(previous,expected)
        if any(a<=b for a,b in zip(nums,old)): raise ValueError("nonadvancing highwater")
        if heads[4:7]!=(root_id,ea,eb): raise ValueError("enrollment substitution")
        anchor(primary,old[0],"epoch",heads[0],epoch_seal,323)
        anchor(wa,old[2],"witness",heads[1],witness_seal,WSIZE)
        anchor(wb,old[3],"witness",heads[2],witness_seal,WSIZE)
    raw=MAGIC+b"".join(n.to_bytes(2,"big") for n in nums)+b"".join(bytes.fromhex(h) for h in (source_head,ha,hb,cd,root_id,ea,eb,expected))
    decode(raw,seal(raw))
    return raw,seal(raw)
def retain(directory,raw,expected):
    nums,heads=decode(raw,expected)
    p=Path(directory)
    target=p/f"{nums[0]:04d}.highwater"
    with target.open("xb") as f:
        f.write(raw);f.flush();os.fsync(f.fileno())
    sync_dir(p)
    if target.read_bytes()!=raw: raise ValueError("highwater readback")
    return target
