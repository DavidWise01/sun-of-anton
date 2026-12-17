import sqlite3, multiprocessing as mp, tempfile, os, json
from pathlib import Path

def contender(path, name, stage, gate):
    gate.wait()
    if stage=='before': os._exit(10)
    db=sqlite3.connect(path,timeout=15)
    db.execute('BEGIN IMMEDIATE')
    if stage=='begin': os._exit(11)
    r=db.execute('UPDATE authority SET tip=?, epoch=25 WHERE tip=\'W24\'',(name,))
    if not r.rowcount:
        db.rollback(); return
    db.execute('INSERT INTO history VALUES (?,?)',('W24',name))
    if stage=='write': os._exit(12)
    db.commit()
    if stage=='commit': os._exit(13)
    db.close()

def run():
    scenarios=[('before','before','W24'),('write','normal','B'),('normal','write','A'),('commit','before','A'),('before','commit','B'),('normal','normal',None),('begin','normal','B'),('normal','normal',None)]
    results=[]
    for i,(a,b,expected) in enumerate(scenarios):
        for j in range(8):
            with tempfile.TemporaryDirectory() as d:
                p=str(Path(d)/'db'); db=sqlite3.connect(p)
                db.executescript("PRAGMA journal_mode=WAL; CREATE TABLE authority(tip TEXT,epoch INTEGER,refusal TEXT); INSERT INTO authority VALUES('W24',24,'retained'); CREATE TABLE history(parent TEXT UNIQUE,successor TEXT); CREATE TABLE origin(value TEXT); INSERT INTO origin VALUES('W24');")
                db.close(); gate=mp.Event(); ps=[mp.Process(target=contender,args=(p,n,s,gate)) for n,s in [('A',a),('B',b)]]
                for x in ps:x.start()
                gate.set()
                for x in ps:x.join(20); assert not x.is_alive()
                db=sqlite3.connect(p); state=db.execute('SELECT * FROM authority').fetchone(); h=db.execute('SELECT * FROM history').fetchall(); tip,epoch,ref=state
                checks=[db.execute('SELECT value FROM origin').fetchone()==('W24',),len(h)<=1,all(x[0]=='W24' for x in h),epoch in (24,25),epoch==24+len(h),ref=='retained',tip==(h[0][1] if h else 'W24'),tip==expected if expected else tip in ('A','B'),db.execute('PRAGMA integrity_check').fetchone()==('ok',),all(x.exitcode in (0,10,11,12,13) for x in ps)]
                db.close()
                if h:
                    gate=mp.Event();gate.set(); x=mp.Process(target=contender,args=(p,'replay','normal',gate));x.start();x.join(20); assert not x.is_alive()
                db=sqlite3.connect(p);checks.extend([db.execute('SELECT * FROM authority').fetchone()==state,db.execute('SELECT * FROM history').fetchall()==h]);db.close()
                assert all(checks),(i,j,checks)
                results.append(dict(scenario=i+1,trial=j+1,tip=tip,checks=sum(checks)))
    return results
if __name__=='__main__':
    r=run(); Path('/mnt/data/self048-results.json').write_text(json.dumps(r,indent=2));print(len(r),sum(x['checks'] for x in r))
