"""I-E-011: signed local custody chain using enrolled Ed25519 public DER."""
import hashlib,os,subprocess,tempfile
from pathlib import Path
from ie_custody import pack as custody_pack,RECORD_SIZE
from ie_checkpoint import qualify,continue_from,decode,commitment
from ie_journal import GENESIS,CAPACITY,sync_dir
MAGIC=b"IESIGN11"
SIZE=8+32+RECORD_SIZE+64
DOMAIN=b"SOA/IE/011/SIGN\x00"
def seal(raw):
    return hashlib.sha256(b"SOA/IE/011/SEAL\x00"+raw).hexdigest()
def authority(public_der,expected):
    if len(public_der)!=44 or public_der[:12]!=bytes.fromhex("302a300506032b6570032100"):
        raise ValueError("Ed25519 public DER")
    h=hashlib.sha256(public_der).hexdigest()
    if h!=expected: raise ValueError("authority enrollment")
    return bytes.fromhex(h)
def crypto(message,public_der,signature=None,private=None):
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)
        (p/"message").write_bytes(message)
        (p/"public").write_bytes(public_der)
        if private is not None:
            args=["openssl","pkeyutl","-sign","-rawin","-inkey",str(private),"-in",str(p/"message")]
            r=subprocess.run(args,capture_output=True,timeout=10)
            if r.returncode or len(r.stdout)!=64: raise ValueError("signing failed")
            return r.stdout
        (p/"signature").write_bytes(signature)
        args=["openssl","pkeyutl","-verify","-rawin","-pubin","-keyform","DER","-inkey",str(p/"public"),"-in",str(p/"message"),"-sigfile",str(p/"signature")]
        r=subprocess.run(args,capture_output=True,timeout=10)
        if r.returncode: raise ValueError("signature verification")
def verify(raw,public_der,enrolled,generation,prior):
    identity=authority(public_der,enrolled)
    if len(raw)!=SIZE or raw[:40]!=MAGIC+identity: raise ValueError("signed record identity")
    body=raw[40:40+RECORD_SIZE]
    checkpoint=body[42:]
    if body!=custody_pack(generation,prior,checkpoint): raise ValueError("signed ancestry")
    crypto(DOMAIN+raw[:-64],public_der,signature=raw[-64:])
    return checkpoint
def inspect(directory,expected_head,public_der,enrolled,*,locked=False):
    authority(public_der,enrolled)
    p=Path(directory);names=sorted(x.name for x in p.iterdir())
    if locked:
        if "writer.lock" not in names: raise ValueError("lock absent")
        names.remove("writer.lock")
    if len(names)>CAPACITY: raise ValueError("capacity")
    tip=GENESIS;previous=None;ordinal=0
    for i,name in enumerate(names,1):
        if name!=f"{i:04d}.signed": raise ValueError("inventory")
        with (p/name).open("rb") as f: raw=f.read(SIZE+1)
        previous=verify(raw,public_der,enrolled,i,tip)
        count,*_=decode(previous,commitment(previous))
        if count<=ordinal: raise ValueError("nonadvancing checkpoint")
        ordinal=count;tip=seal(raw)
    if tip!=expected_head: raise ValueError("retained signed head")
    return len(names),previous
def append(directory,source,expected_head,source_head,public_der,enrolled,private,*,binary=None):
    identity=authority(public_der,enrolled)
    p=Path(directory);source=Path(source)
    if p.resolve()==source.resolve(): raise ValueError("separate directories")
    lock=p/"writer.lock";fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    staged=False;stage=p/"staged"
    try:
        generation,previous=inspect(p,expected_head,public_der,enrolled,locked=True)
        if previous is None:
            checkpoint,_=qualify(source,source_head,binary=binary)
        else:
            checkpoint,_=continue_from(source,previous,commitment(previous),source_head,binary=binary)
            if decode(checkpoint,commitment(checkpoint))[0]<=decode(previous,commitment(previous))[0]:
                raise ValueError("nonadvancing checkpoint")
        unsigned=MAGIC+identity+custody_pack(generation+1,expected_head,checkpoint)
        raw=unsigned+crypto(DOMAIN+unsigned,public_der,private=private)
        verify(raw,public_der,enrolled,generation+1,expected_head)
        target=p/f"{generation+1:04d}.signed"
        with stage.open("xb") as f:
            staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
        sync_dir(p);os.link(stage,target);sync_dir(p)
        if target.read_bytes()!=raw: raise ValueError("readback")
        stage.unlink();sync_dir(p);staged=False
        return seal(raw)
    finally:
        if not staged:
            lock.unlink();sync_dir(p)
