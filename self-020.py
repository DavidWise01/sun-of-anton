#!/usr/bin/env python3
"""SELF-020: process-isolated witness simulator. Not an off-host security claim."""
import json, hashlib, multiprocessing as mp, secrets, os
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature

def canon(o): return json.dumps(o,sort_keys=True,separators=(',',':')).encode()
def digest(o): return hashlib.sha256(canon(o)).hexdigest()
def build(body, votes):
    prev='0'*64; out=[]
    for i,v in enumerate(votes):
        rec={'body':body,'sequence':i,'vote':v,'prev':prev}
        rec['hash']=digest(rec);out.append(rec);prev=rec['hash']
    return out

def check_chain(chain,body):
    if not chain: return False
    prev='0'*64
    for i,r in enumerate(chain):
        if set(r)!={'body','sequence','vote','prev','hash'}: return False
        if r['body']!=body or r['sequence']!=i or r['prev']!=prev: return False
        if r['hash']!=digest({k:v for k,v in r.items() if k!='hash'}): return False
        prev=r['hash']
    return True

def witness(conn):
    key=Ed25519PrivateKey.generate()
    pub=key.public_key().public_bytes_raw().hex()
    pins={}
    conn.send({'public_key':pub,'pid':os.getpid()})
    while True:
        msg=conn.recv();cmd=msg['op']
        if cmd=='stop': break
        if cmd=='enroll':
            body=msg['body']; chain=msg['chain']
            if body in pins or not check_chain(chain,body): conn.send({'ok':False});continue
            pins[body]=(len(chain),chain[-1]['hash'])
            conn.send({'ok':True});continue
        if cmd=='attest':
            body=msg['body']; chain=msg['chain'];nonce=msg['nonce']
            if body not in pins or not check_chain(chain,body) or pins[body]!=(len(chain),chain[-1]['hash']):
                conn.send({'ok':False});continue
            payload={'domain':'SOA/SELF-020','body':body,'count':len(chain),'tip':chain[-1]['hash'],'nonce':nonce}
            conn.send({'ok':True,'receipt':payload,'signature':key.sign(canon(payload)).hex()});continue
        conn.send({'ok':False})
    conn.close()

def run():
    parent,child=mp.Pipe();proc=mp.Process(target=witness,args=(child,));proc.start(); child.close()
    setup=parent.recv();assert proc.pid==setup['pid']; checks=1
    key=bytes.fromhex(setup['public_key'])
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    trusted=Ed25519PublicKey.from_public_bytes(key)
    bodies=('i','id','sid')
    originals={b:build(b,['ENGAGE','REFUSE','HOLD']) for b in bodies}
    outcomes={};
    def send(op,**args): parent.send({'op':op,**args});return parent.recv()
    for b in bodies:
        assert send('enroll',body=b,chain=originals[b])['ok'];checks+=1
        nonce=secrets.token_hex(16); response=send('attest',body=b,chain=originals[b],nonce=nonce)
        assert response['ok'];checks+=1
        trusted.verify(bytes.fromhex(response['signature']),canon(response['receipt']));checks+=1
        assert response['receipt']['nonce']==nonce and response['receipt']['body']==b;checks+=1
        outcomes[b]='ACCEPT'
        for bad in [originals[b][:-1],build(b,['ENGAGE','ENGAGE','HOLD']),build(b,['HOLD','REFUSE','HOLD']),[], originals[b][::-1]]:
            assert not send('attest',body=b,chain=bad,nonce=secrets.token_hex(16))['ok'];checks+=1
        other=next(x for x in bodies if x!=b)
        assert not send('attest',body=b,chain=originals[other],nonce=secrets.token_hex(16))['ok'];checks+=1
        assert not send('enroll',body=b,chain=build(b,['ENGAGE','ENGAGE','ENGAGE']))['ok'];checks+=1
        tampered=dict(response['receipt']);tampered['nonce']=secrets.token_hex(16)
        try: trusted.verify(bytes.fromhex(response['signature']),canon(tampered));raise AssertionError('forgery accepted')
        except InvalidSignature: checks+=1
        attacker=Ed25519PrivateKey.generate(); fake=attacker.sign(canon(response['receipt']))
        try: trusted.verify(fake,canon(response['receipt']));raise AssertionError('rogue signer accepted')
        except InvalidSignature: checks+=1
    parent.send({'op':'stop'});proc.join(timeout=5)
    assert proc.exitcode==0;checks+=1
    # Key provenance and checkpoint pin exist only in the running process: fail-closed after witness loss.
    result={'version':'SELF-020','assertions':checks,'failed':0,'bodies':len(bodies),'accepted':3,'rejected_bad_chains':18,'rejected_reenrollment':3,'tampered_signature_rejections':3,'rogue_key_rejections':3,'separate_processes':2,'external_custody':'HOLD','physical_cold_recovery':'UNVERIFIED','outcomes':outcomes}
    print(json.dumps(result,sort_keys=True))
    return result
if __name__=='__main__':run()
