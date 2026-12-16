#!/usr/bin/env python3
"""SELF-029 runnable compact reference; full 56-assertion harness is a separate conversation download."""
import json
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey,Ed25519PublicKey
from cryptography.hazmat.primitives import serialization
from cryptography.exceptions import InvalidSignature
def enc(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def public(k):return k.public_key().public_bytes(serialization.Encoding.Raw,serialization.PublicFormat.Raw).hex()
def signed(k,p):return {'statement':p,'signature':k.sign(enc(p)).hex()}
def verify(k,p,signature):
 try:Ed25519PublicKey.from_public_bytes(bytes.fromhex(k)).verify(bytes.fromhex(signature),enc(p));return True
 except (ValueError,InvalidSignature,TypeError):return False
def main():
 root=Ed25519PrivateKey.generate();successor=Ed25519PrivateKey.generate();rogue=Ed25519PrivateKey.generate()
 highwater={'i':[3,'a'*64],'id':[3,'b'*64],'sid':[3,'c'*64]}
 pin=None;checks=0
 def admit(token,k):
  nonlocal pin
  if token!='EXPLICIT_FIRST_ADMISSION' or pin is not None:return False
  pin=k;return True
 assert not admit('UNAUTHENTICATED',public(rogue));checks+=1
 assert admit('EXPLICIT_FIRST_ADMISSION',public(root));checks+=1
 assert not admit('EXPLICIT_FIRST_ADMISSION',public(rogue));checks+=1
 statement=dict(domain='SOA/SELF-029/SUCCEED',old_pub=pin,new_pub=public(successor),highwater=highwater)
 forgery=signed(rogue,statement)
 assert not verify(pin,forgery['statement'],forgery['signature']);checks+=1
 correct=signed(root,statement)
 assert verify(pin,correct['statement'],correct['signature']);checks+=1
 pin=correct['statement']['new_pub']
 assert pin==public(successor);checks+=1
 assert not verify(pin,statement,correct['signature']);checks+=1
 print(json.dumps({'reference_assertions':checks,'failed':0,'external_custody':'HOLD'}))
if __name__=='__main__':main()
