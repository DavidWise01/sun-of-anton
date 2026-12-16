#!/usr/bin/env python3
"""SELF-030 compact runnable reference; 49-check qualification harness is downloadable separately."""
import json, sqlite3, tempfile
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey,Ed25519PublicKey
from cryptography.hazmat.primitives import serialization
from cryptography.exceptions import InvalidSignature

def enc(x): return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def pub(k): return k.public_key().public_bytes(serialization.Encoding.Raw,serialization.PublicFormat.Raw).hex()
def valid(key,body,sig):
    try: Ed25519PublicKey.from_public_bytes(bytes.fromhex(key)).verify(bytes.fromhex(sig),enc(body));return True
    except (ValueError,InvalidSignature,TypeError):return False

def open_db(path):
    db=sqlite3.connect(path,isolation_level=None)
    db.execute('PRAGMA journal_mode=WAL')
    db.execute('PRAGMA synchronous=FULL')
    db.execute('CREATE TABLE IF NOT EXISTS state (id INTEGER PRIMARY KEY, epoch INTEGER, active TEXT, prepared TEXT)')
    return db

def main():
    old,new,rogue=(Ed25519PrivateKey.generate() for _ in range(3))
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/'witness.db'; db=open_db(p);checks=0
        db.execute('INSERT INTO state VALUES (1,0,?,NULL)',(pub(old),))
        body={'domain':'SOA/SELF-030','epoch':1,'old':pub(old),'new':pub(new),'highwater':{'i':'A','id':'B','sid':'C'}}
        sig=old.sign(enc(body)).hex()
        assert valid(pub(old),body,sig);checks+=1
        assert not valid(pub(rogue),body,sig);checks+=1
        db.execute('UPDATE state SET prepared=? WHERE id=1',(json.dumps({'body':body,'sig':sig}),))
        db.close();db=open_db(p)
        row=db.execute('SELECT epoch,active,prepared FROM state WHERE id=1').fetchone()
        assert row[0]==0 and row[1]==pub(old) and row[2] is not None;checks+=1
        db.execute('BEGIN IMMEDIATE')
        db.execute('UPDATE state SET epoch=1,active=?,prepared=NULL WHERE id=1',(pub(new),))
        db.execute('ROLLBACK')
        row=db.execute('SELECT epoch,active,prepared FROM state WHERE id=1').fetchone()
        assert row[0]==0 and row[1]==pub(old) and row[2] is not None;checks+=1
        db.execute('BEGIN IMMEDIATE')
        db.execute('UPDATE state SET epoch=1,active=?,prepared=NULL WHERE id=1',(pub(new),))
        db.execute('COMMIT')
        db.close();db=open_db(p)
        row=db.execute('SELECT epoch,active,prepared FROM state WHERE id=1').fetchone()
        assert row==(1,pub(new),None);checks+=1
        assert not valid(pub(new),body,sig);checks+=1
        db.close()
    print(json.dumps({'reference_assertions':checks,'failed':0,'external_finality':'HOLD'}))

if __name__=='__main__':main()
