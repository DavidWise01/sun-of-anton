#!/usr/bin/env python3
"""SELF-028 compact executable reference; full 58-assertion harness separately downloadable."""
import json,hashlib,secrets
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives import serialization
from cryptography.exceptions import InvalidSignature
enc=lambda x:json.dumps(x,sort_keys=True,separators=(",",":")).encode()
sha=lambda x:hashlib.sha256(enc(x)).hexdigest()
def chain(body,votes):
 out=[];last="0"*64
 for i,v in enumerate(votes):
  r=dict(body=body,sequence=i,vote=v,prev=last);r["hash"]=sha(r);last=r["hash"];out.append(r)
 return out
def verify(public,anchor,body,history,statement,signature,nonce):
 if not history or (body,len(history),history[-1]["hash"]) not in anchor:return False
 if statement!=dict(domain="SOA/SELF-028/WITNESS-V1",body=body,count=len(history),tip=history[-1]["hash"],challenge=nonce):return False
 last="0"*64
 for i,r in enumerate(history):
  if r.get("body")!=body or r.get("sequence")!=i or r.get("prev")!=last or r.get("hash")!=sha({k:v for k,v in r.items() if k!="hash"}):return False
  last=r["hash"]
 try:public.verify(signature,enc(statement));return True
 except (InvalidSignature,ValueError):return False
def main():
 key=Ed25519PrivateKey.generate();checks=0
 originals={b:chain(b,("ENGAGE","REFUSE","HOLD")) for b in ("i","id","sid")}
 anchor={(b,len(h),h[-1]["hash"]) for b,h in originals.items()}
 for b,h in originals.items():
  nonce=secrets.token_hex(24)
  st=dict(domain="SOA/SELF-028/WITNESS-V1",body=b,count=len(h),tip=h[-1]["hash"],challenge=nonce)
  sig=key.sign(enc(st))
  assert verify(key.public_key(),anchor,b,h,st,sig,nonce);checks+=1
  competing=chain(b,("ENGAGE","ENGAGE","HOLD"))
  rogue_st=dict(st,tip=competing[-1]["hash"])
  assert not verify(key.public_key(),anchor,b,competing,rogue_st,key.sign(enc(rogue_st)),nonce);checks+=1
  assert not verify(key.public_key(),anchor,b,h,st,sig,"replay-nonce");checks+=1
  rogue=Ed25519PrivateKey.generate()
  rogue_anchor=(anchor-{(b,len(h),h[-1]["hash"])})|{(b,len(competing),competing[-1]["hash"])}
  assert verify(rogue.public_key(),rogue_anchor,b,competing,rogue_st,rogue.sign(enc(rogue_st)),nonce);checks+=1
 print(json.dumps({"reference_assertions":checks,"failed":0,"external_custody":"HOLD"}))
if __name__=="__main__":main()
