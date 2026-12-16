#!/usr/bin/env python3
"""SELF-027 small runnable reference. For the exact 63-assertion harness use the conversation download."""
import json,hashlib,secrets
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
def enc(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def sha(x):return hashlib.sha256(enc(x)).hexdigest()
def history(body,votes):
 p='0'*64;out=[]
 for n,v in enumerate(votes):
  r=dict(body=body,seq=n,vote=v,prev=p);r['hash']=sha(r);p=r['hash'];out.append(r)
 return out
def valid(body,rows):
 if not rows:return False
 p='0'*64
 for n,r in enumerate(rows):
  if r.get('body')!=body or r.get('seq')!=n or r.get('prev')!=p or r.get('hash')!=sha({k:v for k,v in r.items() if k!='hash'}):return False
  p=r['hash']
 return True
def main():
 key=Ed25519PrivateKey.generate();pins={};count=0
 for b in ('i','id','sid'):
  original=history(b,('ENGAGE','REFUSE','HOLD'))
  pins[b]=(len(original),original[-1]['hash'])
  nonce=secrets.token_hex(16)
  statement=dict(body=b,count=len(original),tip=original[-1]['hash'],nonce=nonce)
  signature=key.sign(enc(statement))
  key.public_key().verify(signature,enc(statement));count+=1
  assert valid(b,original) and (len(original),original[-1]['hash'])==pins[b];count+=1
  competing=history(b,('ENGAGE','ENGAGE','HOLD'))
  assert valid(b,competing) and (len(competing),competing[-1]['hash'])!=pins[b];count+=1
  assert valid(b,original[:-1]) and (len(original[:-1]),original[-2]['hash'])!=pins[b];count+=1
  try:
   key.public_key().verify(signature,enc(dict(statement,nonce=secrets.token_hex(16))))
   raise AssertionError('replay accepted')
  except InvalidSignature:count+=1
 print('SELF-027 reference',count,'PASS; off-host custody HOLD')
if __name__=='__main__':main()
