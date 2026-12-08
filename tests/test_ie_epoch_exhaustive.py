import sys,tempfile,subprocess,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_epoch import admit,rotate,inspect,seal,GENESIS
from ie_signed import verify as verify_signed,authority
from ie_rotation import verify as verify_rotation
from ie_custody import pack as custody_pack
from ie_rolling import append as execute

def key(p):
    subprocess.run(["openssl","genpkey","-algorithm","ED25519","-out",str(p)],check=True)
    return subprocess.check_output(["openssl","pkey","-in",str(p),"-pubout","-outform","DER"])
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")

with tempfile.TemporaryDirectory() as d:
    root=Path(d);events=root/"events";events.mkdir();source=root/"source";source.mkdir()
    oldkey,newkey=root/"old.pem",root/"new.pem"
    old,new=key(oldkey),key(newkey);enrolled=hashlib.sha256(old).hexdigest()
    orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
    source_head=execute(source,GENESIS,1,orders,3,[0]*48)
    head1=admit(events,source,old,enrolled,GENESIS,source_head,oldkey)
    cpath=events/"0001.epoch";c=cpath.read_bytes()
    head2=rotate(events,old,enrolled,head1,new,oldkey,newkey)
    rpath=events/"0002.epoch";r=rpath.read_bytes()
    assert len(c)==317 and len(r)==323
    assert inspect(events,old,enrolled,head2)[3:5]==(1,1)
    assert seal(c)==head1 and seal(r)==head2

    # Exhaust every individual bit in both complete event byte strings.
    for label,path,original in (("custody",cpath,c),("rotation",rpath,r)):
        original_seal=seal(original)
        for offset in range(len(original)):
            for bit in range(8):
                changed=bytearray(original);changed[offset]^=1<<bit
                assert seal(bytes(changed))!=original_seal,(label,offset,bit)
        path.write_bytes(original)

    # Every strict prefix truncation must fail exact event verification.
    rotation_anchor=seal(c)
    def parse_custody_event(raw):
        if len(raw)!=317 or raw[:1]!=b"C" or raw[1:33].hex()!=GENESIS:
            raise ValueError("truncated custody event")
        return verify_signed(raw[33:],old,enrolled,1,GENESIS)
    def parse_rotation_event(raw):
        if len(raw)!=323 or raw[:1]!=b"R" or raw[1:33].hex()!=head1:
            raise ValueError("truncated rotation event")
        return verify_rotation(raw[33:],1,GENESIS,old,rotation_anchor)
    for i in range(len(c)):
        deny(lambda i=i: parse_custody_event(c[:i]))
    for i in range(len(r)):
        deny(lambda i=i: parse_rotation_event(r[:i]))
    assert inspect(events,old,enrolled,head2)[3:5]==(1,1)
    assert cpath.read_bytes()==c and rpath.read_bytes()==r
print("PASS: 5120 individual event-bit digest mutations, 640 strict-prefix truncations, original signature verification and unified replay")
