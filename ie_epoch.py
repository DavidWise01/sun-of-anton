"""I-E-013: unified signed custody and authority rotation event journal."""
import hashlib,os
from pathlib import Path
from ie_signed import authority,crypto,verify as verify_custody,MAGIC as SMAGIC
from ie_signed import DOMAIN as SDOMAIN,SIZE as SSIZE
from ie_custody import pack as custody_pack
from ie_rotation import verify as verify_rotation,MAGIC as RMAGIC,DOMAIN as RDOMAIN,SIZE as RSIZE
from ie_checkpoint import qualify,continue_from,decode,commitment
from ie_journal import GENESIS,CAPACITY,sync_dir
LIMIT=2048
def seal(raw):
    return hashlib.sha256(b"SOA/IE/013/SEAL\x00"+raw).hexdigest()
def inspect(directory,root,enrolled,expected_head,*,locked=False):
    authority(root,enrolled)
    names=sorted(x.name for x in Path(directory).iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>LIMIT: raise ValueError("event capacity")
    pub=root;seen={root};tip=GENESIS;custody=GENESIS;rotation=GENESIS
    epoch=0;count=0;checkpoint=None;ordinal=0
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.epoch": raise ValueError("inventory")
        with (Path(directory)/name).open("rb") as f: raw=f.read(1+32+max(SSIZE,RSIZE)+1)
        if len(raw)<33 or raw[1:33].hex()!=tip: raise ValueError("event ancestry")
        body=raw[33:]
        if raw[:1]==b"C":
            if count>=CAPACITY: raise ValueError("custody capacity")
            cp=verify_custody(body,pub,hashlib.sha256(pub).hexdigest(),count+1,tip)
            n=decode(cp,commitment(cp))[0]
            if n<=ordinal: raise ValueError("nonadvancing checkpoint")
            checkpoint=cp;ordinal=n;count+=1;custody=seal(raw)
        elif raw[:1]==b"R":
            if epoch>=CAPACITY or custody==GENESIS: raise ValueError("rotation capacity or anchor")
            new=verify_rotation(body,epoch+1,tip,pub,custody)
            if new in seen: raise ValueError("reused authority")
            seen.add(new);pub=new;epoch+=1;rotation=seal(raw)
        else: raise ValueError("event kind")
        tip=seal(raw)
    if tip!=expected_head: raise ValueError("retained unified head")
    return len(names),pub,seen,epoch,count,checkpoint,custody
def publish(directory,root,enrolled,expected_head,build):
    p=Path(directory);lock=p/"writer.lock"
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False;stage=p/"staged"
    try:
        state=inspect(p,root,enrolled,expected_head,locked=True)
        if state[0]>=LIMIT: raise ValueError("event capacity")
        raw=build(state)
        target=p/f"{state[0]+1:04d}.epoch"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
def admit(directory,source,root,enrolled,expected_head,source_head,private,*,binary=None):
    if Path(directory).resolve()==Path(source).resolve(): raise ValueError("separate directories")
    def build(state):
        _,pub,_,_,count,previous,_=state
        if count>=CAPACITY: raise ValueError("custody capacity")
        if previous is None: cp,_=qualify(source,source_head,binary=binary)
        else:
            cp,_=continue_from(source,previous,commitment(previous),source_head,binary=binary)
            if decode(cp,commitment(cp))[0]<=decode(previous,commitment(previous))[0]: raise ValueError("nonadvancing checkpoint")
        identity=hashlib.sha256(pub).digest()
        msg=SMAGIC+identity+custody_pack(count+1,expected_head,cp)
        body=msg+crypto(SDOMAIN+msg,pub,private=private)
        verify_custody(body,pub,identity.hex(),count+1,expected_head)
        return b"C"+bytes.fromhex(expected_head)+body
    return publish(directory,root,enrolled,expected_head,build)
def rotate(directory,root,enrolled,expected_head,new,old_private,new_private):
    def build(state):
        _,pub,seen,epoch,_,_,custody=state
        if epoch>=CAPACITY or custody==GENESIS or new in seen: raise ValueError("rotation admission")
        authority(new,hashlib.sha256(new).hexdigest())
        msg=RMAGIC+(epoch+1).to_bytes(2,"big")+bytes.fromhex(expected_head)+bytes.fromhex(custody)+pub+new
        body=msg+crypto(RDOMAIN+msg,pub,private=old_private)+crypto(RDOMAIN+msg,new,private=new_private)
        verify_rotation(body,epoch+1,expected_head,pub,custody)
        return b"R"+bytes.fromhex(expected_head)+body
    return publish(directory,root,enrolled,expected_head,build)
