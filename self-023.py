#!/usr/bin/env python3
"""SELF-023 minimal reproducible authority-separation reference. The full 42-assertion execution harness is a separate conversation artifact."""
import json
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
def canon(obj):return json.dumps(obj,sort_keys=True,separators=(",",":")).encode()
def valid(key,signature,payload):
    try:key.verify(signature,canon(payload));return True
    except InvalidSignature:return False
def main():
    origin=Ed25519PrivateKey.generate()
    witness=Ed25519PrivateKey.generate()
    decisions={'i':'ENGAGE','id':'REFUSE','sid':'HOLD'}
    count=0
    for body,vote in decisions.items():
        decision={'domain':'SOA/SELF-023/DECISION','body':body,'vote':vote,'sequence':0}
        signature=origin.sign(canon(decision))
        assert valid(origin.public_key(),signature,decision);count+=1
        assert not valid(witness.public_key(),signature,decision);count+=1
        forged=dict(decision,vote='ENGAGE' if vote!='ENGAGE' else 'REFUSE')
        witness_signature=witness.sign(canon(forged))
        assert valid(witness.public_key(),witness_signature,forged);count+=1
        assert not valid(origin.public_key(),witness_signature,forged);count+=1
        assert not valid(origin.public_key(),signature,forged);count+=1
    print(f"SELF-023 minimal reference: {count} PASS; independent custody HOLD")
if __name__=='__main__':main()
