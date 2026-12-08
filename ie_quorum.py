"""I-E-016: two separately enrolled witnesses must attest one identical source head."""
import hashlib
from pathlib import Path
from ie_epoch import inspect as inspect_epoch
from ie_witness import inspect as inspect_witness
from ie_signed import authority
from ie_journal import GENESIS,CAPACITY,canonical
MAGIC=b"IEQUOR16"
SIZE=268
def seal(raw):
    return hashlib.sha256(b"SOA/IE/016/QUORUM\x00"+raw).hexdigest()
def fields(raw):
    if len(raw)!=268 or raw[:8]!=b"IEWIT015": raise ValueError("witness record format")
    return {"source_ordinal":int.from_bytes(raw[8:10],"big"),
            "checkpoint_ordinal":int.from_bytes(raw[10:12],"big"),
            "source_head":raw[12:44].hex(),"custody_head":raw[44:76].hex(),
            "active":raw[76:108].hex(),"matrix":raw[108:140].hex(),
            "prior_witness":raw[140:172].hex(),"witness_id":raw[172:204].hex()}
def pack(a,b):
    x=fields(a);y=fields(b)
    shared=("source_ordinal","checkpoint_ordinal","source_head","custody_head","active","matrix")
    if any(x[k]!=y[k] for k in shared): raise ValueError("witness disagreement")
    if x["witness_id"]==y["witness_id"]: raise ValueError("witness identities must differ")
    return (MAGIC+x["source_ordinal"].to_bytes(2,"big")+x["checkpoint_ordinal"].to_bytes(2,"big")
            +b"".join(bytes.fromhex(v) for v in (x["source_head"],x["custody_head"],x["active"],x["matrix"],
                hashlib.sha256(a).hexdigest(),hashlib.sha256(b).hexdigest(),x["witness_id"],y["witness_id"])))
def verify(directory,source_head,primary_root,primary_enrolled,primary_head,
           witness_a,head_a,pub_a,enrolled_a,witness_b,head_b,pub_b,enrolled_b,certificate=None):
    id_a=authority(pub_a,enrolled_a);id_b=authority(pub_b,enrolled_b)
    if id_a==id_b or pub_a==pub_b: raise ValueError("independent witness keys required")
    state=inspect_epoch(directory,primary_root,primary_enrolled,primary_head)
    event_count,active,_,_,count,checkpoint,custody=state
    if checkpoint is None: raise ValueError("primary checkpoint absent")
    if bytes.fromhex(source_head)!=bytes.fromhex(primary_head): raise ValueError("source head mismatch")
    if id_a==hashlib.sha256(active).digest() or id_b==hashlib.sha256(active).digest():
        raise ValueError("witness cannot be active primary authority")
    sa=inspect_witness(witness_a,head_a,pub_a,enrolled_a)
    sb=inspect_witness(witness_b,head_b,pub_b,enrolled_b)
    if sa[1] is None or sb[1] is None: raise ValueError("both witnesses required")
    a,b=sa[1],sb[1]
    proof=pack(a,b)
    x=fields(a)
    if x["source_head"]!=primary_head or x["source_ordinal"]!=event_count or x["custody_head"]!=custody:
        raise ValueError("witness not bound to current primary history")
    if x["active"]!=hashlib.sha256(active).hexdigest():
        raise ValueError("active authority disagreement")
    if x["checkpoint_ordinal"]!=count: raise ValueError("checkpoint ordinal disagreement")
    if certificate is not None and certificate!=proof: raise ValueError("quorum certificate mismatch")
    return proof,seal(proof)
