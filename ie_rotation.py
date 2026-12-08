"""I-E-012: dual-signed authority epochs; separate immutable transition archive."""
import hashlib,os
from pathlib import Path
from ie_signed import authority,crypto
from ie_journal import GENESIS,CAPACITY,sync_dir
MAGIC=b"IEROT012"
SIZE=290
DOMAIN=b"SOA/IE/012/ROTATE\x00"
def seal(raw):
    return hashlib.sha256(b"SOA/IE/012/SEAL\x00"+raw).hexdigest()
def verify(raw,epoch,prior,old_pub,expected_custody):
    if not 1<=epoch<=CAPACITY or len(raw)!=SIZE or raw[:8]!=MAGIC:
        raise ValueError("rotation format")
    if raw[8:10]!=epoch.to_bytes(2,"big") or raw[10:42].hex()!=prior or raw[42:74].hex()!=expected_custody:
        raise ValueError("rotation ancestry")
    old,new=raw[74:118],raw[118:162]
    if old!=old_pub or old==new: raise ValueError("authority transition")
    for key in (old,new): authority(key,hashlib.sha256(key).hexdigest())
    crypto(DOMAIN+raw[:162],old,signature=raw[162:226])
    crypto(DOMAIN+raw[:162],new,signature=raw[226:290])
    return new
def inspect(directory,root_pub,enrolled,expected_head,*,locked=False):
    authority(root_pub,enrolled)
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("capacity")
    pub=root_pub;tip=GENESIS;seen={pub};anchors=[]
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.rotation": raise ValueError("inventory")
        with (p/name).open("rb") as f: raw=f.read(SIZE+1)
        anchor=raw[42:74].hex()
        pub=verify(raw,i,tip,pub,anchor)
        if pub in seen: raise ValueError("reused authority")
        seen.add(pub);anchors.append(anchor);tip=seal(raw)
    if tip!=expected_head: raise ValueError("retained rotation head")
    return len(names),pub,seen,anchors
def rotate(directory,root_pub,enrolled,expected_head,custody_head,new_pub,old_private,new_private):
    p=Path(directory);lock=p/"writer.lock"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False;stage=p/"staged"
    try:
        count,old,seen,_=inspect(p,root_pub,enrolled,expected_head,locked=True)
        if count>=CAPACITY or new_pub in seen: raise ValueError("rotation capacity or reused key")
        if len(custody_head)!=64 or custody_head==GENESIS: raise ValueError("custody anchor")
        authority(new_pub,hashlib.sha256(new_pub).hexdigest())
        msg=MAGIC+(count+1).to_bytes(2,"big")+bytes.fromhex(expected_head)+bytes.fromhex(custody_head)+old+new_pub
        raw=msg+crypto(DOMAIN+msg,old,private=old_private)+crypto(DOMAIN+msg,new_pub,private=new_private)
        verify(raw,count+1,expected_head,old,custody_head)
        target=p/f"{count+1:04d}.rotation"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
