"""Read-only local issuer enrollment fixture; independently pinned enrollment bytes."""
from pathlib import Path
from hashlib import sha256
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
import tempfile, json, subprocess, sys
TAG=b'RSI136/enrollment\0'

def load(path,domain,pin):
    if pin is None: return 'HOLD_PIN',None
    if type(pin) is not bytes or len(pin)!=32: return 'REJECT_PIN',None
    try:
        with open(path,'rb') as f: data=f.read(len(TAG)+65)
    except OSError: return 'HOLD_FILE',None
    if len(data)!=len(TAG)+64 or not data.startswith(TAG+domain): return 'REJECT_FORMAT',None
    if sha256(data).digest()!=pin: return 'REJECT_PIN',None
    return 'ENROLLED',Ed25519PublicKey.from_public_bytes(data[-32:])

def run():
    counts={}
    def check(ok,label):
        assert ok,label
        counts[label]=counts.get(label,0)+1
    with tempfile.TemporaryDirectory() as t:
        for n in range(3):
            domain=sha256(bytes([n])).digest(); key=Ed25519PrivateKey.generate().public_key().public_bytes_raw()
            path=Path(t)/str(n); data=TAG+domain+key; path.write_bytes(data); pin=sha256(data).digest()
            state,pub=load(path,domain,pin); check(state=='ENROLLED' and pub.public_bytes_raw()==key,'enrolled')
            output=subprocess.check_output([sys.executable,__file__,'read',str(path),domain.hex(),pin.hex()],text=True).strip()
            check(output==key.hex(),'fresh_process')
            check(load(path,domain,None)[0]=='HOLD_PIN','missing_pin')
            check(load(path,bytes(32),pin)[0]=='REJECT_FORMAT','wrong_domain')
            path.write_bytes(data[:-1]); check(load(path,domain,pin)[0]=='REJECT_FORMAT','truncated')
            path.write_bytes(TAG+domain+Ed25519PrivateKey.generate().public_key().public_bytes_raw()); check(load(path,domain,pin)[0]=='REJECT_PIN','substituted')
            path.write_bytes(data); check(load(path,domain,pin)[0]=='ENROLLED' and path.read_bytes()==data,'preserved')
            path.unlink(); check(load(path,domain,pin)[0]=='HOLD_FILE','missing_file')
    return dict(checks=sum(counts.values()),counts=counts)
if __name__=='__main__':
    if len(sys.argv)>1:
        state,key=load(sys.argv[2],bytes.fromhex(sys.argv[3]),bytes.fromhex(sys.argv[4])); print(key.public_bytes_raw().hex() if key else state)
    else: print(json.dumps(run(),sort_keys=True))
