"""I-E-016: two separately enrolled witnesses must attest one identical source head."""
import hashlib
from pathlib import Path
from ie_epoch import inspect as inspect_epoch
from ie_witness import inspect as inspect_witness, SIZE as WSIZE, MAGIC as WMAGIC
from ie_checkpoint import decode,commitment
from ie_signed import authority
from ie_journal import GENESIS,CAPACITY,canonical
MAGIC=b"IEQUO16R"
SIZE=268
def seal(raw):
    return hashlib.sha256(b"SOA/IE/016R/QUORUM\x00"+raw).hexdigest()
def fields(raw):
    if len(raw)!=WSIZE or raw[:8]!=WMAGIC: raise ValueError("witness record format")
    return {"source_ordinal":int.from_bytes(raw[10:12],"big"),
            "checkpoint_ordinal":int.from_bytes(raw[12:14],"big"),
            "source_head":raw[14:46].hex(),"custody_head":raw[46:78].hex(),
            "active":raw[78:110].hex(),"matrix":raw[110:142].hex(),
            "prior_witness":raw[142:174].hex(),"witness_id":raw[174:206].hex()}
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
    event_count,active,seen,_,count,checkpoint,custody=state
    if checkpoint is None: raise ValueError("primary checkpoint absent")
    if bytes.fromhex(source_head)!=bytes.fromhex(primary_head): raise ValueError("source head mismatch")
    if pub_a in seen or pub_b in seen:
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
    ordinal,_,_,_,matrix=decode(checkpoint,commitment(checkpoint))
    if x["checkpoint_ordinal"]!=ordinal or x["matrix"]!=matrix: raise ValueError("checkpoint ordinal disagreement")
    if certificate is not None and certificate!=proof: raise ValueError("quorum certificate mismatch")
    return proof,seal(proof)
