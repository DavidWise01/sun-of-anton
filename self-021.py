#!/usr/bin/env python3
"""SELF-021 reference implementation: same-host durable witness (not external custody).
The 59-assertion qualification was executed using the separately provided full test harness.
"""
import hashlib, json, sqlite3, secrets, sys
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives import serialization
DOMAIN="SOA/SELF-021"
BODIES=("i","id","sid")
def enc(v): return json.dumps(v,sort_keys=True,separators=(",",":")).encode()
def hash_obj(v): return hashlib.sha256(enc(v)).hexdigest()
def chain_valid(body,records):
    if body not in BODIES or not isinstance(records,list) or not records:return False
    prev="0"*64
    for seq,record in enumerate(records):
        if not isinstance(record,dict) or set(record)!={"body","sequence","vote","prev","hash"}:return False
        if record["body"]!=body or type(record["sequence"]) is not int or record["sequence"]!=seq or record["prev"]!=prev or record["vote"] not in ("ENGAGE","HOLD","REFUSE"):return False
        if record["hash"]!=hash_obj({k:v for k,v in record.items() if k!="hash"}):return False
        prev=record["hash"]
    return True
class Witness:
    def __init__(self,path):
        self.db=sqlite3.connect(path)
        self.db.execute("PRAGMA journal_mode=WAL")
        self.db.execute("PRAGMA synchronous=FULL")
        self.db.execute("CREATE TABLE IF NOT EXISTS signing (id INTEGER PRIMARY KEY, secret BLOB NOT NULL)")
        self.db.execute("CREATE TABLE IF NOT EXISTS highwater (body TEXT PRIMARY KEY, count INTEGER, tip TEXT)")
        self.db.execute("CREATE TABLE IF NOT EXISTS consumed (nonce TEXT PRIMARY KEY)")
        with self.db:
            if not self.db.execute("SELECT 1 FROM signing").fetchone():
                k=Ed25519PrivateKey.generate()
                raw=k.private_bytes(serialization.Encoding.Raw,serialization.PrivateFormat.Raw,serialization.NoEncryption())
                self.db.execute("INSERT INTO signing VALUES (1,?)",(raw,))
        self.key=Ed25519PrivateKey.from_private_bytes(self.db.execute("SELECT secret FROM signing WHERE id=1").fetchone()[0])
    def pub(self):
        return self.key.public_key().public_bytes(serialization.Encoding.Raw,serialization.PublicFormat.Raw).hex()
    def enroll(self,body,records):
        if not chain_valid(body,records):return False
        try:
            with self.db:self.db.execute("INSERT INTO highwater VALUES (?,?,?)",(body,len(records),records[-1]["hash"]))
            return True
        except sqlite3.IntegrityError:return False
    def attest(self,body,records,nonce):
        if not isinstance(nonce,str) or len(nonce)<16 or not chain_valid(body,records):return None
        pin=self.db.execute("SELECT count,tip FROM highwater WHERE body=?",(body,)).fetchone()
        if pin!=(len(records),records[-1]["hash"]):return None
        try:
            with self.db:self.db.execute("INSERT INTO consumed VALUES (?)",(nonce,))
        except sqlite3.IntegrityError:return None
        statement=dict(domain=DOMAIN,body=body,count=pin[0],tip=pin[1],nonce=nonce)
        return dict(statement=statement,signature=self.key.sign(enc(statement)).hex())
    def close(self):self.db.close()
def demo():
    from tempfile import TemporaryDirectory
    from pathlib import Path
    with TemporaryDirectory() as tmp:
        p=Path(tmp)/"witness.db"
        records=[];prev="0"*64
        for i,vote in enumerate(("ENGAGE","REFUSE","HOLD")):
            item=dict(body="i",sequence=i,vote=vote,prev=prev)
            item["hash"]=hash_obj(item);records.append(item);prev=item["hash"]
        a=Witness(p);public=a.pub()
        assert a.enroll("i",records)
        a.close()
        b=Witness(p);assert b.pub()==public
        nonce=secrets.token_hex(16);ticket=b.attest("i",records,nonce);assert ticket
        Ed25519PublicKey.from_public_bytes(bytes.fromhex(public)).verify(bytes.fromhex(ticket["signature"]),enc(ticket["statement"]))
        assert b.attest("i",records,nonce) is None
        assert b.attest("i",records[:-1],secrets.token_hex(16)) is None
        b.close()
        c=Witness(p);assert c.pub()==public
        assert c.attest("i",records,nonce) is None
        c.close()
        print("SELF-021 reference demo PASS; external custody HOLD")
if __name__=="__main__":demo()
