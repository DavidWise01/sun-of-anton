import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from ie_compact import append,inspect,GENESIS,unpack,MAX_ENVELOPE
orders=[{"e1":{"op":"add","arg":0},"e2":{"op":"mul","arg":1}}]
def deny(fn):
    try: fn()
    except (ValueError,FileExistsError): return
    raise AssertionError("unexpected acceptance")
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    h1=append(p,GENESIS,-1,orders,3,[0]*48)
    b1=(p/"0001.compact").read_bytes()
    h2=append(p,h1,1,orders,3,[2]*48)
    b2=(p/"0002.compact").read_bytes()
    record,heads=inspect(p,h2,full=True)
    assert record["ordinal"]==2 and len(heads)==2
    assert inspect(p,h2)==(record,heads)
    deny(lambda:inspect(p,h1))
    deny(lambda:append(p,h2,0,orders,3,[0]*48))
    for i in range(112):
        for bit in range(8):
            bad=bytearray(b2);bad[i]^=1<<bit
            deny(lambda:unpack(bytes(bad),heads[:1],h1))
    for i in range(112):
        deny(lambda:unpack(b2[:i],heads[:1],h1))
    (p/"0001.compact").write_bytes(b1[:-1])
    deny(lambda:inspect(p,h2))
    (p/"0001.compact").write_bytes(b1)
    (p/"staged").write_bytes(b2)
    deny(lambda:append(p,h2,0,orders,3,[1]*48))
    (p/"staged").unlink()
    h3=append(p,h2,0,orders,3,[1]*48)
    assert inspect(p,h3,full=True)[0]["ordinal"]==3
    assert (p/"0001.compact").read_bytes()==b1 and (p/"0002.compact").read_bytes()==b2
    assert MAX_ENVELOPE==524400
    from ie_journal import encode_index,index_digest
    from ie_atomic import pack as full_pack, unpack as full_unpack, seal as full_seal
    compact_record,compact_heads=inspect(p,h3,full=True)
    heads=[];tip=GENESIS
    for i in range(1,4):
        import json
        body=(p/f"{i:04d}.compact").read_bytes()[112:]
        record=json.loads(body)
        full=full_pack(record,heads,tip)
        restored,h=full_unpack(full,heads,tip)
        assert restored==record
        heads.append(h);tip=full_seal(full)
        assert (p/f"{i:04d}.compact").read_bytes()[48:80].hex()==index_digest(encode_index(heads))
    assert heads==compact_heads
print("PASS: atomic index succession, 896 header mutations, 112 truncations, replay and interruption rejection")
