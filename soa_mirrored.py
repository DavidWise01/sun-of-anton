"""MATRIX-004: I-13 constructors to native mirrored Tensor, exact successor readback."""
import hashlib,struct,subprocess
from pathlib import Path
from soa_engine import execute,ENVELOPE
RADICES=(1,2,3,4,5,6,7,8,9,9,8,7,6,5,4,3,2,1)
EMPTY=b"MIRROR03"+bytes(2)
def execute_mirrored(initial,orders,coordinate,prior,expected_sha,*,binary=None):
    if not isinstance(prior,bytes) or not 10<=len(prior)<=9226 or prior[:8]!=b"MIRROR03" or hashlib.sha256(prior).hexdigest()!=expected_sha:
        raise ValueError("mirrored predecessor")
    count=int.from_bytes(prior[8:10],"big")
    if count>=1024 or len(prior)!=10+9*count: raise ValueError("mirrored capacity")
    rows=[prior[i:i+9] for i in range(10,len(prior),9)]
    keys=[r[:8] for r in rows]
    if keys!=sorted(set(keys)) or any(int.from_bytes(r[:8],"big")>=131681894400 or r[8] not in (0,1,255) for r in rows): raise ValueError("mirrored canonical state")
    if not isinstance(coordinate,(list,tuple)) or len(coordinate)!=18 or any(type(x) is not int or not 0<=x<r for x,r in zip(coordinate,RADICES)): raise ValueError("mirrored coordinate")
    address=0
    for x,r in zip(coordinate,RADICES): address=address*r+x
    key=address.to_bytes(8,"big")
    if key in keys: raise ValueError("occupied coordinate")
    result=execute(ENVELOPE,initial,orders,9,list(coordinate)+[0]*30)
    value=result["result"];sign=(value>0)-(value<0)
    request=b"MIRJIT04"+struct.pack(">I",len(prior))+bytes.fromhex(expected_sha)+prior+bytes(coordinate)+struct.pack(">i",value)
    path=Path(binary) if binary is not None else Path(__file__).resolve().parent/"target/debug/ie_mirrored"
    actual=subprocess.run([str(path.resolve())],input=request,capture_output=True,check=True,timeout=10).stdout
    expected=b"MIRROR03"+struct.pack(">H",count+1)+b"".join(sorted(rows+[key+struct.pack(">b",sign)]))
    if actual!=expected: raise ValueError("mirrored native readback")
    digest=hashlib.sha256(actual).hexdigest()
    result["mirrored"]={"coordinate":list(coordinate),"address":address,"snapshot":actual.hex(),"sha256":digest,"prior_sha256":expected_sha,"element":sign}
    result["mirrored_head"]=hashlib.sha256(b"SOA/MATRIX/004\x00"+bytes.fromhex(expected_sha)+bytes.fromhex(result["head"])+bytes.fromhex(digest)).hexdigest()
    return result
